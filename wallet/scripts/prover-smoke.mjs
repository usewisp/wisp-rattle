// The SDK's real deposit and withdrawal flows (fixture RPC and indexer, nothing broadcast) through the dispatcher, four ways:
// the supervised new prover in its own worker; the SDK's own prover; a candidate that always fails; and a candidate worker that
// accepts each job and never answers (the supervisor's deadline must end it and the flow must still complete). sdkRoundTrip
// independently verifies each serialized proof against the pinned key and checks a tampered amount is rejected. This script also
// counts, per proof, which prover started and finished, and compares the new prover's seven public signals with those snarkjs
// produces from identical inputs. The SDK is redirected by the wallet's own SDK hardening (scripts/sdk-hardening.mjs, loaded by scripts/node-compat.mjs).
const dispatchUrl = new URL('../src/wisp-prover-dispatch.mjs', import.meta.url).href;   // the same module the hardened SDK imports (scripts/sdk-hardening.mjs)
const { sdkRoundTrip } = await import('../src/sdk-proof.mjs');
const { witnessPublics } = await import('../src/wisp-prover.mjs');
const { createSupervisedProver } = await import('../src/prover-supervisor.mjs');
const { enableNewProver, proverStats, resetProverStats, __testAllowSingleThreadEnvironment } = await import(dispatchUrl);
const { groth16 } = await import('snarkjs'); const { utils } = await import('ffjavascript');
const phrase = 'abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about';
globalThis.Deno = { wispSingleThreadHarness: true }; // same single-thread snarkjs setting as proof-smoke.mjs, for a like-for-like baseline
__testAllowSingleThreadEnvironment(true);            // the dispatcher otherwise keeps this environment on the SDK's prover
const base = new URL('../public/circuit2', import.meta.url).pathname;
const run = async () => { const t = performance.now(); const result = await sdkRoundTrip(phrase, base, () => {}); return { ms: Math.round(performance.now() - t), result }; };
const problems = [], PROOFS = 3; let candidateStarted = 0, candidateCompleted = 0, capturedInput = null;
const expectStats = (label, candidate, fallback, reason) => { const s = proverStats(); const r = JSON.stringify(s.reasons);
  if (s.candidate !== candidate || s.fallback !== fallback || (reason ? r !== JSON.stringify({ [reason]: fallback }) : r !== '{}')) problems.push(`${label}: candidate ${s.candidate}/${candidate}, fallback ${s.fallback}/${fallback}, reasons ${r}`); resetProverStats(); };

const supervised = createSupervisedProver();
enableNewProver(async (input, keyBasePath) => {            // supervised candidate + differential against snarkjs on the identical inputs
  candidateStarted++; capturedInput ??= utils.stringifyBigInts(input); const out = await supervised(input, keyBasePath); candidateCompleted++;
  const ref = await groth16.fullProve(utils.stringifyBigInts(input), `${keyBasePath}.wasm`, `${keyBasePath}.zkey`, undefined, { singleThread: true }, { singleThread: true });
  if (ref.publicSignals.length !== 7 || ref.publicSignals.some((v, i) => v !== out.publicSignals[i])) problems.push('public signals differ from snarkjs on the same inputs');
  return out;
});
const fresh = await run(); expectStats('supervised new prover', PROOFS, 0);
if (candidateStarted !== PROOFS || candidateCompleted !== PROOFS) problems.push(`candidate started ${candidateStarted}, completed ${candidateCompleted}, expected ${PROOFS}`);
if (supervised.state().proved !== PROOFS || supervised.state().strikes !== 0) problems.push('supervisor state after success: ' + JSON.stringify(supervised.state()));
supervised.close();
enableNewProver(null);
const standard = await run(); expectStats('sdk prover', 0, 0);
enableNewProver(async () => { throw Object.assign(new Error('forced'), { code: 'forced' }); });
const forced = await run(); expectStats('forced fallback', 0, PROOFS, 'forced');
// A candidate worker that never answers: the first two jobs time out (two strikes), the third is refused as retired.
const silent = async () => ({ post() {}, listen() {}, end() {} });   // a worker that starts and never answers
const hung = createSupervisedProver({ firstProofMs: 400, proofMs: 400, spawn: silent }); enableNewProver(hung);
const stalled = await run(); { const s = proverStats(); if (s.candidate !== 0 || s.fallback !== PROOFS || s.reasons.timeout !== 2 || s.reasons.retired !== 1) problems.push('stalled worker: ' + JSON.stringify(s)); resetProverStats(); }
if (hung.state().alive || hung.state().busy) problems.push('stalled worker not terminated: ' + JSON.stringify(hung.state()));
hung.close(); enableNewProver(null);
// Supervisor lifecycle, with controlled workers (review r3): admission is reserved synchronously; close during startup
// never leaves a live worker; a late error from a retired worker cannot touch its replacement; a malformed answer is refused.
{ const sig = ['1', '2', '3', '4', '5', '6', '7'], pf = { pi_a: ['1', '2', '1'], pi_b: [['1', '2'], ['3', '4'], ['1', '0']], pi_c: ['1', '2', '1'] };
  const made = []; const fake = answer => async () => { const w = { ended: false, on: null, err: null, post(m) { setTimeout(() => { if (!w.ended) w.on?.(answer(m)); }, 30); }, listen(a, b) { w.on = a; w.err = b; }, end() { w.ended = true; } }; made.push(w); return w; };
  const good = createSupervisedProver({ spawn: fake(m => ({ id: m.id, proof: pf, publicSignals: sig })) });
  const [a, b] = await Promise.allSettled([good({ x: 1n }, 'k'), good({ x: 2n }, 'k')]);
  if (a.status !== 'fulfilled' || b.status !== 'rejected' || b.reason.code !== 'internal' || made.length !== 1 || good.state().busy) problems.push('admission: ' + JSON.stringify([a.status, b.status, b.reason?.code, made.length, good.state()]));
  good.close(); if (!made[0].ended || good.state().alive) problems.push('close did not end the worker');
  made.length = 0; const slow = createSupervisedProver({ spawn: async () => { await new Promise(r => setTimeout(r, 60)); return (await fake(m => ({ id: m.id, proof: pf, publicSignals: sig }))()); } });
  const pending = slow({}, 'k'); slow.close(); const r = await pending.then(() => 'resolved', e => e.code); await new Promise(res => setTimeout(res, 150));
  if (r !== 'retired' || slow.state().alive || (made[0] && !made[0].ended)) problems.push('close during startup: ' + JSON.stringify([r, slow.state(), made.map(w => w.ended)]));
  made.length = 0; const two = createSupervisedProver({ firstProofMs: 60, proofMs: 60, maxStrikes: 5, spawn: async () => { const w = await fake(m => made.length === 1 ? { id: -1 } : { id: m.id, proof: pf, publicSignals: sig })(); return w; } });
  const first = await two({}, 'k').then(() => 'resolved', e => e.code); const old = made[0]; const second = two({}, 'k'); await new Promise(res => setTimeout(res, 5)); old.err?.();   // a late error from the retired worker
  const sr = await second.then(() => 'resolved', e => e.code); if (first !== 'timeout' || sr !== 'resolved' || two.state().strikes !== 1) problems.push('stale error: ' + JSON.stringify([first, sr, two.state()]));
  two.close(); const bad = createSupervisedProver({ spawn: fake(m => ({ id: m.id, proof: pf, publicSignals: ['1'] })) }); const br = await bad({}, 'k').then(() => 'resolved', e => e.code); if (br !== 'worker-error') problems.push('malformed answer accepted: ' + br); bad.close(); }
// Review r4. A sparse answer is refused; a reason from the worker costs a strike; a discrepancy ends the new prover at once.
{ const sig = ['1', '2', '3', '4', '5', '6', '7'], pf = { pi_a: ['1', '2', '1'], pi_b: [['1', '2'], ['3', '4'], ['1', '0']], pi_c: ['1', '2', '1'] };
  const ended = []; const fake = answer => async () => { const w = { ended: false, on: null, post(m) { setTimeout(() => { if (!w.ended) w.on?.(answer(m)); }, 10); }, listen(a) { w.on = a; }, end() { w.ended = true; } }; ended.push(w); return w; };
  const holes = new Array(7); holes[0] = '1';
  const sparse = createSupervisedProver({ spawn: fake(m => ({ id: m.id, proof: pf, publicSignals: holes })) }); const sr = await sparse({}, 'k').then(() => 'resolved', e => e.code);
  if (sr !== 'worker-error' || sparse.state().proved !== 0) problems.push('sparse public signals accepted: ' + sr); sparse.close();
  const coded = createSupervisedProver({ spawn: fake(m => ({ id: m.id, code: 'key-load' })) }); const c1 = await coded({}, 'k').catch(e => e.code), c2 = await coded({}, 'k').catch(e => e.code), c3 = await coded({}, 'k').catch(e => e.code);
  if (c1 !== 'key-load' || c2 !== 'key-load' || c3 !== 'retired' || !coded.state().refusing || coded.state().discrepancy) problems.push('coded failures: ' + JSON.stringify([c1, c2, c3, coded.state()])); coded.close();
  ended.length = 0; const wrong = createSupervisedProver({ maxStrikes: 5, spawn: fake(m => ({ id: m.id, code: 'verify-rejected' })) }); const w1 = await wrong({}, 'k').catch(e => e.code), w2 = await wrong({}, 'k').catch(e => e.code);
  if (w1 !== 'verify-rejected' || w2 !== 'retired' || wrong.state().discrepancy !== 'verify-rejected' || !wrong.state().closed || !ended[0].ended || ended.length !== 1) problems.push('discrepancy: ' + JSON.stringify([w1, w2, wrong.state(), ended.map(w => w.ended)])); }
// The pool's contract, with controlled stage workers: a failed construction terminates what it created; a failed or silent
// cleanup terminates the pool (the proof is still returned) within the cleanup bound; a stage failure terminates the pool.
{ const { createPool } = await import('../src/rattle/pool.mjs');
  const stage = behave => { const made = []; const make = id => { if (behave.failMake === id) throw new Error('no worker'); const L = {}; const w = { id, terminated: false, addEventListener(n, f) { L[n] = f; }, terminate() { w.terminated = true; },
      postMessage({ name }) { const reply = behave[name]?.(id); if (reply === undefined) return; setTimeout(() => { if (!w.terminated) L.message({ data: reply }); }, 2); } }; made.push(w); return w; }; return { made, make }; };
  const ok = { init: () => ({ result: undefined }), witness: () => ({ result: undefined }), compute: () => ({ result: 'proof' }), forget: () => ({ result: 'forgotten' }),
    coset: () => ({ result: new Uint8Array(1) }), makeH: () => ({ result: new Uint8Array(1) }), windows: () => ({ result: new Uint8Array(193) }), finish: () => ({ result: 'proof' }) };
  let s = stage({ ...ok, failMake: 2 }); const built = await createPool(null, null, 3, { make: s.make }).then(() => 'built', () => 'failed');
  if (built !== 'failed' || s.made.length !== 2 || !s.made.every(w => w.terminated)) problems.push('pool: partial construction left workers: ' + JSON.stringify([built, s.made.map(w => w.terminated)]));
  s = stage(ok); let pool = await createPool(null, null, 2, { make: s.make }); const r1 = await pool.prove(new Uint8Array(4), new Uint8Array(32), new Uint8Array(32)), r2 = await pool.prove(new Uint8Array(4), new Uint8Array(32), new Uint8Array(32));
  if (r1 !== 'proof' || r2 !== 'proof' || !pool.alive() || s.made.some(w => w.terminated)) problems.push('pool: healthy pool not reusable'); pool.close(); if (!s.made.every(w => w.terminated)) problems.push('pool: close left workers');
  s = stage({ ...ok, forget: id => (id === 1 ? { error: true } : { result: 'forgotten' }) }); pool = await createPool(null, null, 2, { make: s.make }); const r3 = await pool.prove(new Uint8Array(4), new Uint8Array(32), new Uint8Array(32));
  const again = await pool.prove(new Uint8Array(4), new Uint8Array(32), new Uint8Array(32)).then(() => 'proved', () => 'refused');
  if (r3 !== 'proof' || pool.alive() || !s.made.every(w => w.terminated) || again !== 'refused') problems.push('pool: failed cleanup kept the pool: ' + JSON.stringify([r3, pool.alive(), again]));
  s = stage({ ...ok, forget: id => (id === 0 ? undefined : { result: 'forgotten' }) }); pool = await createPool(null, null, 2, { make: s.make, cleanupMs: 80 }); const t = performance.now(); const r4 = await pool.prove(new Uint8Array(4), new Uint8Array(32), new Uint8Array(32)); const took = performance.now() - t;
  if (r4 !== 'proof' || pool.alive() || !s.made.every(w => w.terminated) || took > 1000) problems.push('pool: silent cleanup: ' + JSON.stringify([r4, pool.alive(), Math.round(took)]));
  s = stage({ ...ok, forget: () => ({ result: undefined }) }); pool = await createPool(null, null, 2, { make: s.make }); await pool.prove(new Uint8Array(4), new Uint8Array(32), new Uint8Array(32)); if (pool.alive()) problems.push('pool: unacknowledged cleanup accepted');
  s = stage({ ...ok, windows: id => (id === 1 ? { error: true } : { result: new Uint8Array(193) }) }); pool = await createPool(null, null, 2, { make: s.make }); const r5 = await pool.prove(new Uint8Array(4), new Uint8Array(32), new Uint8Array(32)).then(() => 'proved', () => 'failed');
  if (r5 !== 'failed' || pool.alive() || !s.made.every(w => w.terminated)) problems.push('pool: stage failure kept the pool: ' + JSON.stringify([r5, pool.alive()])); }
// The stage worker's cleanup moves the proving key into a fresh instance from the old one's memory: the key bytes must be
// exactly what was loaded after a proof has run on them, and a proof on the moved key must verify.
{ const { readFile } = await import('node:fs/promises'); const { Prover } = await import('../src/rattle/prover.mjs'); const { wtns, zKey } = await import('snarkjs');
  const zkey = new Uint8Array(await readFile(base + '.zkey')), module = await WebAssembly.compile(await readFile(new URL('../src/rattle/prover.wasm', import.meta.url)));
  const input = capturedInput;   // the circuit inputs of the first proof of the supervised run above (test vault, memory only)
  if (!input) problems.push('key move: no circuit input was captured');
  else { const witness = { type: 'mem' }; await wtns.calculate(input, base + '.wasm', witness); const rnd = () => { const b = crypto.getRandomValues(new Uint8Array(32)); b[31] &= 15; return b; };
    const a = new Prover(module), at = a.api.reserve(0, zkey.length); new Uint8Array(a.api.memory.buffer, at, zkey.length).set(zkey); a.put(1, witness.data); a.prepare(); a.compute(rnd(), rnd());
    const moved = new Uint8Array(a.api.memory.buffer, at, zkey.length); if (moved.length !== zkey.length || moved.some((v, i) => v !== zkey[i])) problems.push('key move: proving changed the key bytes in place');
    const b = new Prover(module), bt = b.api.reserve(0, zkey.length); new Uint8Array(b.api.memory.buffer, bt, zkey.length).set(moved); new Uint8Array(a.api.memory.buffer).fill(0);
    b.put(1, witness.data); b.prepare(); const out = b.compute(rnd(), rnd()), dec = new TextDecoder();
    const okv = await groth16.verify(await zKey.exportVerificationKey(zkey), JSON.parse(dec.decode(out.publicSignals)), JSON.parse(dec.decode(out.proof))); if (!okv) problems.push('key move: proof on the moved key does not verify'); } }
// A call that is not eligible for the new prover (it carries SDK options) still waits behind a running operation and its fallback.
{ const { dispatchProve } = await import(dispatchUrl); const log = []; let release; const gate = new Promise(r => { release = r; });
  enableNewProver(async () => { log.push('candidate'); await gate; throw Object.assign(new Error('x'), { code: 'forced' }); });
  const a = dispatchProve({}, 'k', undefined, async () => { log.push('fallback-start'); await new Promise(r => setTimeout(r, 40)); log.push('fallback-end'); return 'a'; });
  const b = dispatchProve({}, 'k', { some: 'option' }, async () => { log.push('direct'); return 'b'; });
  await new Promise(r => setTimeout(r, 20)); release(); const got = await Promise.all([a, b]);
  if (JSON.stringify(log) !== JSON.stringify(['candidate', 'fallback-start', 'fallback-end', 'direct']) || got.join() !== 'a,b') problems.push('dispatcher overlap: ' + JSON.stringify([log, got]));
  enableNewProver(null); resetProverStats(); }
try { witnessPublics(new Uint8Array(40)); problems.push('malformed witness accepted'); } catch (e) { if (e.code !== 'witness-format') problems.push('malformed witness: wrong error ' + e.code); }
const same = (a, b) => JSON.stringify(Object.keys(a).sort()) === JSON.stringify(Object.keys(b).sort());
for (const r of [fresh, forced, stalled]) if (!same(r.result, standard.result)) problems.push('result shape differs between provers');
console.log(JSON.stringify({ roundTripMs: { supervisedNewProverPlusDifferential: fresh.ms, sdkProver: standard.ms, forcedFallback: forced.ms, stalledWorkerThenFallback: stalled.ms }, problems }, null, 1));
await globalThis.curve_bn128?.terminate?.();
process.exit(problems.length ? 1 : 0);
