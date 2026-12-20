// The candidate prover's own worker: asset checks, witness, proving and verification all happen here, so the supervisor in
// the wallet's engine worker can end a stalled proof by terminating this worker. A Web Worker; under Node (tests) it runs on
// the same Web Worker shim snarkjs uses.
import { wispProve } from './wisp-prover.mjs';
import { codeOf } from './prover-policy.mjs';
const post = message => self.postMessage(message);
self.addEventListener('message', async ({ data }) => {
  const id = data?.id;
  try { const timings = {}; const { proof, publicSignals } = await wispProve(data.input, data.keyBasePath, timings); post({ id, proof, publicSignals, workers: timings.workers, poolFailed: timings.poolFailed, proveMs: Math.round(timings.prove) }); }
  catch (error) { post({ id, code: codeOf(error) }); }
});
post({ ready: true });
