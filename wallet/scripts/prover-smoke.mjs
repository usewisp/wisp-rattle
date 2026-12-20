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
const problems = [], PROOFS = 3; let candidateStarted = 0, candidateCompleted = 0;
const expectStats = (label, candidate, fallback, reason) => { const s = proverStats(); const r = JSON.stringify(s.reasons);
  if (s.candidate !== candidate || s.fallback !== fallback || (reason ? r !== JSON.stringify({ [reason]: fallback }) : r !== '{}')) problems.push(`${label}: candidate ${s.candidate}/${candidate}, fallback ${s.fallback}/${fallback}, reasons ${r}`); resetProverStats(); };

const supervised = createSupervisedProver();
enableNewProver(async (input, keyBasePath) => {            // supervised candidate + differential against snarkjs on the identical inputs
  candidateStarted++; const out = await supervised(input, keyBasePath); candidateCompleted++;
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
try { witnessPublics(new Uint8Array(40)); problems.push('malformed witness accepted'); } catch (e) { if (e.code !== 'witness-format') problems.push('malformed witness: wrong error ' + e.code); }
const same = (a, b) => JSON.stringify(Object.keys(a).sort()) === JSON.stringify(Object.keys(b).sort());
for (const r of [fresh, forced, stalled]) if (!same(r.result, standard.result)) problems.push('result shape differs between provers');
console.log(JSON.stringify({ roundTripMs: { supervisedNewProverPlusDifferential: fresh.ms, sdkProver: standard.ms, forcedFallback: forced.ms, stalledWorkerThenFallback: stalled.ms }, problems }, null, 1));
await globalThis.curve_bn128?.terminate?.();
process.exit(problems.length ? 1 : 0);
