// The closed vocabulary of reasons the new prover may give for not producing a proof, and the development deadlines.
// Nothing outside this list is ever stored or reported: anything else becomes 'internal'.
export const CODES = Object.freeze(['key-load', 'prover-load', 'prover-identity', 'key-export', 'key-identity', 'prover-compile', 'witness', 'witness-format',
  'witness-range', 'prove', 'signals-mismatch', 'verify-error', 'verify-rejected', 'timeout', 'worker-error', 'worker-start', 'retired', 'forced', 'internal']);
const known = new Set(CODES);
export const codeOf = error => (typeof error?.code === 'string' && known.has(error.code)) ? error.code : 'internal';
export const fail = code => Object.assign(new Error('new prover: ' + (known.has(code) ? code : 'internal')), { code: known.has(code) ? code : 'internal' });
// Provisional engineering limits (review r2 §3b); to be replaced by 3x the measured p99 per platform before any rollout.
export const DEADLINES = Object.freeze({ firstProofMs: 60_000, proofMs: 30_000 });
