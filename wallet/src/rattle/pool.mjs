// The proving pool of the public race page, kept alive between proofs: `count` workers share the stages of one Groth16 proof.
// Each worker holds its own copy of the proving key. The pool's contract (review r4):
//   - construction either returns a working pool or terminates every worker it created;
//   - any stage failure terminates the whole pool and rejects the proof in progress;
//   - after every proof each worker must acknowledge, within `cleanupMs`, that it replaced its WebAssembly instance and zeroed
//     the old one's memory; a pool that cannot show that is terminated (the proof already computed is still returned);
//   - a terminated pool reports alive() === false and refuses further work: the caller builds a new one.
// Browser only (the bundler emits the stage worker from the literal below); tests pass their own `make`.
const spawnStage = id => new Worker(new URL('./prover-stage-worker.mjs', import.meta.url), { type: 'module', name: 'wisp-prover-stage-' + id });
function client(worker) {
  let pending = null, broken = false;
  const failAll = ev => { try { ev?.preventDefault?.(); } catch { /* not cancelable */ } broken = true; const p = pending; pending = null; p?.reject(new Error('stage worker failed')); };
  worker.addEventListener('error', failAll); worker.addEventListener('messageerror', failAll);
  worker.addEventListener('message', ({ data }) => { const p = pending; pending = null; if (!p) return; if (data?.error) p.reject(new Error('stage failed')); else p.resolve(data.result); });
  const call = (name, data, transfer = []) => new Promise((resolve, reject) => {
    if (broken) { reject(new Error('stage worker failed')); return; }
    if (pending) { reject(new Error('concurrent stage call')); return; }
    pending = { resolve, reject }; worker.postMessage({ name, data }, transfer);
  });
  call.end = () => { broken = true; const p = pending; pending = null; p?.reject(new Error('pool closed')); worker.terminate(); };   // the error listeners stay: a late error is still cancelled
  return call;
}
export async function createPool(module, zkey, count, { make = spawnStage, cleanupMs = 3000 } = {}) {
  const workers = []; let closed = false;
  const close = () => { closed = true; for (const w of workers) { try { w.end(); } catch { /* already gone */ } } };
  try {
    for (let id = 0; id < count; id++) workers.push(client(make(id)));
    await Promise.all(workers.map((call, id) => call('init', { module, zkey, id, count })));
  } catch (error) { close(); throw error; }
  const first = workers[0];
  async function forget() {
    let timer; const late = new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('cleanup timeout')), cleanupMs); });
    try { const acks = await Promise.race([Promise.all(workers.map(call => call('forget'))), late]); if (acks.length !== count || acks.some(a => a !== 'forgotten')) throw new Error('cleanup'); }
    catch { close(); } finally { clearTimeout(timer); }
  }
  async function prove(witness, r, s) {
    if (closed) throw new Error('pool closed');
    try {
      await Promise.all(workers.map(call => call('witness', witness)));
      if (count === 1) return await first('compute', { r, s });
      const abc = [];
      await Promise.all(workers.map(async (call, id) => { for (let i = id; i < 3; i += count) abc[i] = await call('coset', i); }));
      const h = await first('makeH', abc, abc.map(v => v.buffer));
      const parts = await Promise.all(workers.map((call, id) => call('windows', h, id === count - 1 ? [h.buffer] : [])));
      // Undo striding. Each record is a tag and six 32-byte coordinates.
      const size = 193, records = new Uint8Array(parts.reduce((sum, v) => sum + v.length, 0));
      parts.forEach((v, id) => { for (let j = 0; j < v.length; j += size) records.set(v.subarray(j, j + size), id * size + j * count); });
      return await first('finish', { r, s, records }, [records.buffer]);
    } catch (error) { close(); throw error; }
    finally { if (!closed) await forget(); }
  }
  return { count, prove, close, alive: () => !closed };
}
