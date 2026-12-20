# The new prover inside the WiSP wallet

These are the files that put the prover from [`../groth16`](../groth16) behind the wallet's existing proving call. They are copied
from the wallet's source as they stand on its development branch. **The switch is off in every build users can install.** It is
on only in an internal lab build, where it has been through four rounds of independent review.

## How it is wired

- **`scripts/prover-hook.mjs`**: the wallet's privacy SDK calls one function to make a proof. The build rewrites that one file so
  the call goes through a dispatcher. The rewrite refuses to run unless the SDK file is byte for byte the reviewed one, and the
  SDK's own function is kept intact as the fallback.
- **`src/wisp-prover-dispatch.mjs`**: off by default. One proving operation at a time, fallback included. Once the switch has been used in a
  worker, every proof waits its turn, including calls the new prover is not eligible for. Any failure of the new
  prover is counted under a closed list of codes and the SDK's own prover makes the proof instead. Switching the prover off
  retires anything queued or running.
- **`src/prover-supervisor.mjs`**: the new prover runs in its own worker under a deadline held outside it. A stalled or failed
  worker is terminated; after two failures it stays off for the session. An answer that is not what was approved (the wrong
  binary or key, public signals that differ from the witness, a proof the verifier rejects) turns it off at once.
- **`src/wisp-prover.mjs`**: what must be true before a proof is handed back: the prover binary and the verification key match
  pinned hashes; the seven public signals are read from the witness the circuit itself computed, not taken from the prover; and
  snarkjs's verifier accepts the proof for exactly those signals.
- **`src/rattle/pool.mjs`**, **`src/rattle/prover-stage-worker.mjs`**: the multi-worker proving pool of the public race page, kept
  alive between proofs. After every proof each worker moves the proving key into a fresh WebAssembly instance and zeroes the old
  one's memory, and must say so within three seconds; a pool that cannot show its cleanup, or in which any stage fails, is
  terminated and rebuilt.
- **`src/prover-switch.mjs`**: a build-time switch honoured in lab builds only. A build without it contains none of these workers.

## What has been checked

- A Node test runs the SDK's real deposit and withdrawal flows four ways: the supervised new prover, the SDK's prover, a prover
  that always fails, and a worker that never answers. Every serialized proof is verified independently and a tampered amount is
  rejected. For each proof the new prover's public signals are compared with snarkjs's on identical inputs.
- In headless Chromium, on the built lab page: 9 of 9 proofs made by the new prover on four workers, no fallbacks, no page
  errors, no requests leaving the site. One proof took 755 ms on this machine, cleanup included. The test fails unless the pool
  reports its full size and the browser really started the stage workers.
- The supervisor's edge cases each have a test: two jobs at once, close during start-up, a late error from a retired worker, a
  malformed or sparse answer, a failed pool construction, a failed or silent cleanup, a failed stage, a discrepancy.
- The prover binary rebuilds byte for byte from this repository: [`../repro`](../repro).

## What is not done

Not in any customer build. Still to do before it can be: release-gate checks so a switched-on build cannot ship by accident;
bounded, authenticated loading of the key and prover files inside the new worker; tying install and removal to the wallet
session; tests for USDC flows and failure recovery in real browsers; phone measurements; and a shadow mode in which the SDK's
prover stays authoritative while the new one runs alongside. The lab page's own baseline runs the SDK's prover on one thread, so
its round-trip times are not a customer speed claim.
