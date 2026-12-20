// The only way the SDK's prove() reaches the new prover. Module-private state: nothing on globalThis, so only code that
// imports this module inside the same worker can switch it. Off by default.
// One proving operation at a time, fallback included: the candidate and the SDK's own prover never overlap. Switching the
// prover (or switching it off) retires anything queued or running under the old setting: its result is discarded and the
// SDK's own prover produces the proof. Failures are counted under a closed list of codes (src/prover-policy.mjs).
import { codeOf } from './prover-policy.mjs';
let impl = null, generation = 0, tail = Promise.resolve();
const stats = { candidate: 0, fallback: 0, reasons: {} };

export function enableNewProver(prove) { if (prove !== null && typeof prove !== 'function') throw new TypeError('prover must be a function or null'); impl = prove; generation++; }
export function proverStats() { return { candidate: stats.candidate, fallback: stats.fallback, reasons: { ...stats.reasons } }; }
export function resetProverStats() { stats.candidate = 0; stats.fallback = 0; stats.reasons = {}; }
let allowSingleThreadForTests = false;
export function __testAllowSingleThreadEnvironment(flag) { allowSingleThreadForTests = flag === true; }   // test builds only; see scripts/prover-smoke.mjs

// Environments the SDK itself treats specially (it forces single-thread snarkjs there) stay on the original path.
const unsupported = () => typeof globalThis.Deno !== 'undefined' || typeof globalThis.Bun !== 'undefined';

export function dispatchProve(input, keyBasePath, options, original) {
  if (!impl || options !== undefined || (unsupported() && !allowSingleThreadForTests)) return original();
  const gen = generation;
  const job = tail.then(async () => {
    const prove = impl;
    if (gen !== generation || !prove) return original();                    // switched while queued
    let out, code = null;
    try { out = await prove(input, keyBasePath); } catch (error) { code = codeOf(error); }
    if (code === null && gen !== generation) code = 'retired';               // switched while running: discard the result
    if (code === null) { stats.candidate++; return out; }
    stats.fallback++; stats.reasons[code] = (stats.reasons[code] ?? 0) + 1;
    return original();
  });
  tail = job.then(() => {}, () => {});
  return job;
}
