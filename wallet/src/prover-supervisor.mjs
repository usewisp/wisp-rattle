// Runs the candidate prover in its own worker under a deadline held here, outside the thread doing the computation.
// One job at a time, reserved synchronously before anything is awaited. Every timer, message and error is tied to the worker
// and the job it belongs to, so a late answer or a late error from a retired worker can touch nothing. A job that misses its
// deadline, or whose worker errors or answers with a malformed result, is retired: the worker is terminated and the caller
// gets a coded error (the dispatcher then uses the SDK's own prover). After `maxStrikes` such failures, or after close(), the
// supervisor refuses further work for the rest of the session.
import { utils } from 'ffjavascript';
import { fail, codeOf, isDiscrepancy, DEADLINES } from './prover-policy.mjs';
const node = typeof process !== 'undefined' && !!process.versions?.node && typeof self === 'undefined' && typeof window === 'undefined';

async function spawnWorker() {
  const url = new URL('./prover-candidate-worker.mjs', import.meta.url);
  // Node (tests only): the Web Worker shim that snarkjs's own thread pool already depends on. A bare worker_threads worker
  // cannot host it (the shim takes over any worker thread it is imported in).
  if (node) { const Shim = (await import(/* @vite-ignore */ 'web-' + 'worker')).default; return wrap(new Shim(url, { type: 'module' })); }
  // The literal form below is what the bundler recognises to emit the worker as its own chunk.
  return wrap(new Worker(new URL('./prover-candidate-worker.mjs', import.meta.url), { type: 'module', name: 'wisp-prover-candidate' }));
}
function wrap(w) {
  let onM = null, onE = null;
  const m = e => onM?.(e.data), e = ev => { try { ev?.preventDefault?.(); } catch { /* not cancelable */ } onE?.(); };   // handled here: must not reach the engine worker's owner
  return { post: msg => w.postMessage(msg),
    listen(onMessage, onError) { onM = onMessage; onE = onError; w.addEventListener('message', m); w.addEventListener('error', e); w.addEventListener('messageerror', e); },
    // The error listeners stay attached after the end: an error reported late by a terminated worker is still cancelled here
    // and reaches nobody (review r4). Only the callbacks are dropped.
    end() { onM = onE = null; try { w.removeEventListener('message', m); } catch { /* shim */ } w.terminate(); } };
}
const dec = v => typeof v === 'string' && /^(0|[1-9]\d{0,77})$/.test(v);
// Exactly n own elements, each passing f: Array.prototype.every skips holes, so a sparse array is refused here.
const list = (v, n, f) => { if (!Array.isArray(v) || v.length !== n) return false; for (let i = 0; i < n; i++) if (!Object.hasOwn(v, i) || !f(v[i])) return false; return true; };
const wellFormed = m => !!m && typeof m === 'object' && list(m.publicSignals, 7, dec) && !!m.proof && typeof m.proof === 'object'
  && list(m.proof.pi_a, 3, dec) && list(m.proof.pi_c, 3, dec) && list(m.proof.pi_b, 3, r => list(r, 2, dec));

export function createSupervisedProver({ firstProofMs = DEADLINES.firstProofMs, proofMs = DEADLINES.proofMs, maxStrikes = 2, spawn = spawnWorker } = {}) {
  let closed = false, strikes = 0, proved = 0, nextId = 1, slot = null, current = null, last = null, discrepancy = null;
  const dispose = s => { if (!s || s.dead) return; s.dead = true; if (slot === s) slot = null; try { s.worker?.end(); } catch { /* already gone */ } };
  const finish = (job, fn) => { if (current !== job) return; current = null; clearTimeout(job.timer); fn(); };
  function onMessage(s, message) {
    if (s.dead || message?.ready) return;
    const job = current; if (!job || job.slot !== s || message?.id !== job.id) return;
    if (typeof message.code === 'string') {   // the worker gave up with a reason: a strike; a discrepancy ends the new prover for the session
      const code = codeOf(message); last = null; strikes++;
      if (isDiscrepancy(code)) { discrepancy = code; closed = true; dispose(s); }
      finish(job, () => job.reject(fail(code))); return;
    }
    if (!wellFormed(message)) { dispose(s); strikes++; last = null; finish(job, () => job.reject(fail('worker-error'))); return; }
    s.proofs++; proved++; last = { workers: message.workers | 0, poolFailed: message.poolFailed === true, proveMs: message.proveMs | 0 }; finish(job, () => job.resolve({ proof: message.proof, publicSignals: message.publicSignals }));
  }
  function onError(s) { if (s.dead) return; const job = current?.slot === s ? current : null; dispose(s); strikes++; last = null; if (job) finish(job, () => job.reject(fail('worker-error'))); }
  function start() {
    const s = { dead: false, worker: null, proofs: 0 };
    s.ready = (async () => {
      let w; try { w = await spawn(); } catch { throw fail('worker-start'); }
      if (s.dead || closed) { try { w.end(); } catch { /* gone */ } throw fail('retired'); }   // closed while starting: never becomes live
      s.worker = w; w.listen(message => onMessage(s, message), () => onError(s));
    })();
    s.ready.catch(() => {}); return s;
  }
  function prove(input, keyBasePath) {
    if (closed || strikes >= maxStrikes) return Promise.reject(fail('retired'));
    if (current) return Promise.reject(fail('internal'));                 // the dispatcher admits one job at a time
    const s = slot && !slot.dead ? slot : (slot = start()), id = nextId++;
    return new Promise((resolve, reject) => {
      const job = { id, slot: s, resolve, reject, timer: null }; current = job;   // reserved before any await
      job.timer = setTimeout(() => { if (current !== job) return; dispose(s); strikes++; last = null; finish(job, () => reject(fail('timeout'))); }, s.proofs ? proofMs : firstProofMs);
      let plain; try { plain = utils.stringifyBigInts(input); } catch { finish(job, () => reject(fail('internal'))); return; }   // structured-clone-safe copy of the circuit inputs
      s.ready.then(() => { if (current !== job) return; try { s.worker.post({ id, input: plain, keyBasePath }); } catch { dispose(s); strikes++; finish(job, () => reject(fail('worker-error'))); } },
        error => { dispose(s); if (current === job) { if (codeOf(error) !== 'retired') strikes++; finish(job, () => reject(fail(codeOf(error)))); } });
    });
  }
  prove.close = () => { closed = true; const job = current, s = slot; dispose(s); if (job) finish(job, () => job.reject(fail('retired'))); };
  prove.state = () => ({ proved, strikes, busy: !!current, alive: !!slot && !slot.dead && !!slot.worker, closed, refusing: closed || strikes >= maxStrikes, discrepancy, last });
  return prove;
}
