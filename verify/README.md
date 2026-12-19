# wisp_verify

A dependency-free, single-threaded BN254 Groth16 verifier for public data. The same Rust 2024 library and native benchmark build with stable rustc and the final Rattle compiler. The browser adapter loads a local Wasm module and needs no snarkjs at runtime. The library has no unsafe code. The separate [Wasm adapter](tools/wasm.rs) uses Rust 2024 export attributes and a thread-local buffer outside the Rattle build.

## Wallet use

Pass an authenticated verification key for the intended circuit. The caller still needs to check that the public signals describe the intended transaction and are in the circuit's order.

```js
import { createVerifier } from "./tools/verify.mjs"

const verify = await createVerifier(wasmBytes, verificationKey)
if (!verify(publicSignals, proof)) throw new Error("Proof rejected")
```

Here `wasmBytes` is the contents of `target/verify.wasm`. Supply ordinary parsed snarkjs objects. Keys and proofs must have protocol `groth16` and curve `bn128`. Scalars and coordinates use unsigned canonical decimal strings or BigInt. The count is a JSON number. Only affine triples with Z equal to 1 or [1,0] are supported. A malformed key fails initialization. The returned synchronous function rejects malformed statements. Keep it for subsequent proofs. Set `{prepared:false}` as the third argument to omit line precomputation.

```rust
use wisp_verify::{VerificationKey, verify};

fn check(key: &[u8], signals: &[u8], proof: &[u8]) -> bool {
    let Some(vk) = VerificationKey::parse(key) else { return false };
    verify(&vk, signals, proof)
}
```

[pack](tools/verify.mjs) returns exactly these three byte arrays. All field values are ordinary 32-byte little-endian integers. Each G1 is x then y. Each G2 is x.real, x.imaginary, y.real, y.imaginary in snarkjs order. No Z is carried in the bytes.

| Input | Layout | Bytes |
|---|---|---:|
| Key | u32 LE nPublic, alpha1, beta2, gamma2, delta2, IC[0] through IC[n] | 516 + 64n |
| Signals | n scalars in Fr | 32n |
| Proof | A in G1, B in G2, C in G1 | 256 |

## Checks and limits

* Parsing enforces exact lengths, unreduced coordinates below q, scalars below r, finite points and curve equations. G1 has cofactor one. G2 uses the twist coefficient 3/(9+i) and must satisfy [r]Q = infinity. These rules also apply to every consumed key point. Even an identity IC entry is rejected. A computed identity for the public linear combination is allowed. The optional snarkjs precomputed pairing field and extra metadata are ignored.
* The equation is `e(-A,B) e(IC[0] + Σ sᵢ IC[i+1],gamma) e(C,delta) e(alpha,beta) = 1`. The four terms share an optimal ate Miller loop and one final exponentiation. The tower uses i² = −1, v³ = 9+i and w² = v. Projective lines use sparse Fq12 products. The loop runs on 6u+2 and adds the two twisted Frobenius terms. The final exponent uses inversion, Frobenius maps, cyclotomic squaring and a decomposition checked in [constants.py](tools/constants.py).
* `vk.prepare()` copies the IC points, caches the fixed alpha/beta Miller value and stores gamma/delta line tables. Call `prepared.verify(signals, proof)`. Each table contains 102 triples of Fq2 coefficients. The two tables occupy 39,168 bytes before allocator overhead. Proof B is checked afresh every time.
* `verify_batch(&vk, items)` checks a nonempty same-key batch using n+3 Miller terms and one final exponentiation. It combines the common G2 terms by weighted G1 addition. Each `BatchItem` holds byte slices and a nonzero u128 weight. **The verifier must independently sample fresh uniform nonzero weights with a cryptographic RNG after fixing the entire batch.** The library has no entropy source. Predictable weights can let invalid equations cancel. With independent weights, fixing all but one weight on an invalid equation leaves at most one accepting value out of 2¹²⁸−1. Batch verification is probabilistic and returns a single verdict. It retains one B line table per proof. Limit batch sizes to available memory. The deterministic test weights are only for testing.
* **Variable-time.** Input rejection, scalar multiplication, exceptional points and reductions can branch on data. Do not use this code for secret inputs. Rattle ran with `--unproved`. There is no formal proof, independent audit or constant-time guarantee. This lane does not integrate into a wallet, perform a chain submission or check chain-specific serialization, transaction semantics, key provenance or ceremony integrity. No production proving keys or wallets are required.

## Results

All timings are milliseconds. Each native cell is a median of five calls on prepared inputs. Key parsing includes validation. Verify takes a validated key. Prepare is additional one-time work, and prepared verification excludes it. Batch time covers four proofs together. The seven-signal batch repeats the single available public proof.

<!-- timings -->
| Compiler | Signals | Parse key | Verify | Prepare | Prepared verify | Batch of four |
|---|---:|---:|---:|---:|---:|---:|
| rustc | 1 | 0.543 | 1.605 | 0.445 | 1.246 | 3.758 |
| rustc | 2 | 0.538 | 1.517 | 0.440 | 1.159 | 3.854 |
| rustc | 4 | 0.549 | 1.729 | 0.442 | 1.383 | 4.515 |
| rustc | 7 | 0.558 | 1.936 | 0.447 | 1.584 | 4.605 |
| rattle | 1 | 0.606 | 1.792 | 0.502 | 1.401 | 4.193 |
| rattle | 2 | 0.606 | 1.716 | 0.502 | 1.326 | 4.342 |
| rattle | 4 | 0.605 | 1.970 | 0.502 | 1.571 | 5.072 |
| rattle | 7 | 0.632 | 2.170 | 0.513 | 1.776 | 5.108 |

| Host | Signals | Wasm load | Wasm first incl. parse | Wasm warm | Prepare | Prepared | snarkjs cold | snarkjs warm | Wasm RSS MiB | snarkjs RSS MiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| node | 1 | 0.70 | 7.68 | 4.04 | 1.22 | 2.75 | 299.95 | 10.79 | 67.9 | 478.5 |
| node | 2 | 0.67 | 7.47 | 3.41 | 1.25 | 2.56 | 306.95 | 9.95 | 68.0 | 477.5 |
| node | 4 | 0.79 | 8.98 | 4.14 | 1.17 | 3.15 | 308.12 | 10.40 | 68.2 | 478.2 |
| node | 7 | 0.76 | 10.22 | 4.50 | 1.17 | 3.58 | 291.77 | 10.63 | 68.3 | 478.9 |
| chromium | 1 | 1.20 | 8.80 | 3.80 | 1.20 | 3.10 | 218.10 | 10.70 | 137.7 | 242.2 |
| chromium | 2 | 1.30 | 8.00 | 3.50 | 1.20 | 2.60 | 268.20 | 15.70 | 137.4 | 242.1 |
| chromium | 4 | 1.20 | 8.80 | 4.10 | 1.10 | 3.10 | 208.00 | 12.10 | 138.8 | 244.6 |
| chromium | 7 | 1.00 | 9.20 | 4.50 | 1.30 | 3.70 | 192.30 | 12.20 | 141.3 | 246.8 |
<!-- timings -->

On the seven-signal example, Chromium took **10.40 ms** to load Wasm, parse the key and check the first proof without preparation. The equivalent Node measurement was **12.79 ms**. These are medians of sums within each run. With a reusable key in Chromium, preparation cost 1.30 ms and reduced warm verification from 4.50 to 3.70 ms. For this workload the savings cover preparation by the second warm check. The wrapper defaults to preparation for reuse. Its end-to-end JS packing and prepared startup time were not measured.

The Wasm module is 189,897 bytes. The single-key host tests used 1,245,184 bytes of linear memory for wisp_verify and 1,638,400 bytes for the main snarkjs instance, excluding worker instances. Native peak RSS measured with GNU time was 7,460 KiB under rustc and 6,928 KiB under Rattle. Both Wasm hosts reached 1,310,720 linear bytes in the full correctness replay, which reused one instance across all keys.

### Measurement scope

* AMD Ryzen 9 5950X, Linux VM, 32 logical CPUs, 31 GiB RAM, shared load. rustc 1.98.1 release, Rattle final compiler with `-O3 --unproved`, Node 24.24.0, headless Chromium 153.0.8010.12 through Playwright, snarkjs 0.7.6. The Wasm build uses the copied radix-29 Montgomery columns. Native builds use u128. The optimized field and Jacobian code comes from the sibling faster lane.
* Each host and implementation gets five fresh Node processes or five fresh browser launches per circuit. Inputs and code bytes are available before the timers. Wasm load measures compile and instantiate. First use measures key parsing plus verification after loading. Warm Wasm reuses the validated key. Prepare measures line preparation after plain verification. Prepared measurements reuse those tables. JSON packing and host-to-Wasm copies are excluded. snarkjs receives its ordinary parsed objects. Its cold timer covers the first `groth16.verify`, including curve and worker startup. Its internal conversions remain timed. Imports, script loading and process launch are excluded. The baseline used 32 workers in both hosts. For each warm column, take the median of five calls after two untimed calls, then the median across five fresh hosts. Browser clock granularity and contention affect the results.
* RSS columns give the median Linux VmHWM for the Node process or the largest renderer in that browser run. They include the runtime, workers in the process and harness. Browser and GPU processes are excluded. Linear memory counts allocated bytes in the main Wasm instance only. These metrics measure different things and cannot be added. Native peak RSS covers the full correctness and timing process including input frames, prepared tables and the large batch.
* [Raw native samples](measurements/native.json) store nanoseconds in parse, verify, prepare, prepared verify and batch order. [Host samples](measurements/hosts.json) include per-process timings, linear bytes and peak RSS. [Medians](measurements/summary.json) include Wasm load plus first use computed per run.

## Correctness coverage

The in-memory generator adapts `../rattle/tools/synthetic.cjs`. It uses snarkjs 0.7.6 for a test-only beacon setup, key export and proving. The one-signal circuit computes 1,000 successive squares starting at 7. The two-signal circuit exposes a square and its input. The four-signal circuit exposes (x+y)z and its three inputs. The fourth fixture is the supplied seven-signal public proof. Synthetic setup material is unsuitable for production. Only measurements are saved.

| Public signals | Cases | Accepted | Rejected |
|---:|---:|---:|---:|
| 1 | 515 | 251 | 264 |
| 2 | 516 | 251 | 265 |
| 4 | 518 | 251 | 267 |
| 7 | 21 | 1 | 20 |
| Total | 1,570 | 754 | 816 |

For every fixture the harness checks the valid proof, increments each of eight affine coordinates separately, increments each signal separately, swaps A/C, negates A and tries proofs from all other keys. For each generated circuit it additionally produces 250 fresh proofs with randomized witnesses and blinders and 250 random signal or coordinate mutations. Each verdict is checked against snarkjs. Projective markers and malformed shapes are tested separately in JS. Strict rejection of malformed encodings is a local policy. No claim of snarkjs equivalence on arbitrary malformed inputs is intended.

The ordinary and prepared paths matched all 1,570 verdicts under rustc, Rattle, Node Wasm and Chromium Wasm. Each native driver also passed one all-valid batch and 20 mixed batches per key. The [JS boundary tests](tests/adapter.mjs) check invalid key fields, unreduced aliases, bad encodings and reuse after rejection. The Rust tests compare the optimized exponent to direct powering, check Frobenius and inversion, exercise generator order, bilinearity and non-degeneracy, and cover noncanonical values, length errors, an on-curve point outside the twist subgroup, a zero public combination and batch edge cases. These tests do not compare serialized target-field values to an external pairing implementation. No exhaustive fuzzing, mobile tests, other browsers or Wasm batch tests were run.

## Reproduce

Run in this directory with the supplied toolchains and reference packages. No installation or network access is needed. Scripts use the supplied Node and Chromium locations relative to HOME. Override NODE_PATH for another copy of the packages or R for another compiler root. Build outputs stay in target. The driver expects trusted framed fixture bytes on stdin and prints one JSON line. The check script supplies those frames through a pipe.

```bash
cargo test --offline --release
cargo build --offline --release
bash tools/rattle.sh
bash tools/wasm.sh
bash tools/node.sh tests/adapter.mjs
bash tools/node.sh tools/check.cjs
bash tools/node.sh tools/hosts.cjs
python3 tools/summary.py
```

For a shorter smoke run use `bash tools/node.sh tools/check.cjs 3`. It leaves the full measurements intact. To regenerate the arithmetic constants, test exponents, twist sample and Wasm column code, run `python3 tools/constants.py`, `python3 tools/limbs.py` and `cargo fmt` before building. The tests use fresh randomness, so proof bytes and timings vary by run.
