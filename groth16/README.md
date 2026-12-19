# wisp_groth16

A dependency-free, parallel BN254 Groth16 prover for snarkjs proving keys and witnesses. Tested with privacycash transaction2, snarkjs 0.7.6 and the supplied circuit2 files. The circuit WASM still computes the witness. The library uses safe Rust 2024 and performs no I/O.

## Run a proof

Run from this directory on Linux with stable Rust and Node 24. The Node tools need `snarkjs` 0.7.6, `ffjavascript` and `@lightprotocol/hasher.rs` 0.2.1 in `./node_modules` (or on `NODE_PATH`). Rust builds and ordinary tests need no JavaScript packages. `circuit2.wasm` and `circuit2.zkey` are the Privacy Cash `transaction2` circuit files; copy them next to this README.

```sh
mkdir -p run
node tools/make_witness.mjs circuit2.wasm run/test.wtns
cargo build --release --bins
target/release/prove circuit2.zkey run/test.wtns run 4
node tools/verify.mjs circuit2.zkey run
node node_modules/snarkjs/build/cli.cjs groth16 verify run/verification_key.json run/public.json run/proof.json
```

The witness tool makes a fresh offline deposit with two zero inputs, depth-26 zero paths, a locally computed empty-tree root, one funded output and one zero output. It computes Poseidon commitments, signatures and nullifiers using a disposable secret and independent random blindings. It supplies a random field element for the external data hash. This exercises the circuit without building or submitting a transaction. The witness contains the private inputs. Keep it local.

The prover writes proof.json and public.json in the selected directory. The verifier exports verification_key.json from the zkey. Repeated runs overwrite these outputs. The proof changes on each run because the binary samples independent r and s by rejection from /dev/urandom.

## Library

```rust
use wisp_groth16::{fr::Fr, prove::prove_with_threads, wtns, zkey};

fn produce(z: &[u8], w: &[u8], r: Fr, s: Fr) -> Result<(String, String), &'static str> {
    let key = zkey::parse(z)?;
    let witness = wtns::parse(w)?;
    let proof = prove_with_threads(&key, &witness, r, s, 4)?;
    Ok((proof.proof_json(), proof.public_json()))
}
```

Reuse the parsed key across calls. Supply **fresh, independent, uniform r and s for each proof**. The library is deterministic for its inputs. It assumes a trusted proving key and a satisfying witness. The parsers check lengths, moduli, canonical field encodings and indices. They do not authenticate the setup, validate point subgroups or check circuit satisfaction. Arithmetic and bucket accesses are variable-time. This implementation has no security audit or formal verification.

Coordinates use four little-endian Montgomery limbs. Header points and the IC, A, B1, B2, C and H sections contain affine Montgomery coordinates. Section 4 stores coefficients multiplied by R². The parser removes one R. WTNS stores canonical integers. The prover builds A and B evaluations from the sparse terms, takes their pointwise product for C and interpolates each on the odd coset. The H query takes the canonical A·B−C values there directly. The output keeps snarkjs Fq2 component order.

The final CLI argument is the maximum number of native threads, including the caller. Both binaries default to one. The existing four-argument `prove` function still selects one, and `prove_with_threads` rejects zero. The three coset transforms run in parallel when the budget allows. After their join, workers take individual windows from the H, B2, C, A and B1 queries. Each worker owns its bucket storage. The caller recombines windows in scalar order.

## WebAssembly

Use stable Rust with the `wasm32-unknown-unknown` target installed. The separate cdylib in [wasm](wasm/) uses plain C exports, opt-level 3, LTO and one codegen unit. It requires no imports or wasm-bindgen. Build the default 32-bit limb implementation with `bash tools/build_wasm.sh`. The optional `--features wasm-u128` build uses the native field routines. Rebuild without the flag to restore the default.

The browser-compatible single-instance adapter accepts four byte arrays. Pass the original file contents and two canonical 32-byte little-endian Fr encodings. The returned proof and public signals are separate UTF-8 JSON byte arrays. Run this synchronous computation in a Web Worker to keep the UI responsive.

```js
import {Prover} from './wasm/prover.mjs';

const url = './wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm';
const module = await WebAssembly.compile(await (await fetch(url)).arrayBuffer());
const prover = new Prover(module);
const {proof, publicSignals} = prover.prove(zkeyBytes, wtnsBytes, rBytes, sBytes);
```

At the ABI boundary, `reserve(slot, length)` returns a writable offset. Reacquire the memory view after each allocation. Fill slots 0 through 3 in argument order and call `prove(0,1,2,3)`. A zero return indicates an input error. Otherwise copy `output_len()` bytes from the returned offset and `public_len()` bytes from `public_ptr()` before the next call. Use only valid slot IDs and allocated ranges. Instances retain buffers and parsed inputs. Keep them isolated from untrusted code. The library has no FFI or unsafe code.

[tools/workers.mjs](tools/workers.mjs) is the Node 24 scheduler. It shares one compiled module and uses SharedArrayBuffer for the source files and H scalars. Each worker has a private WASM memory, allocator, parsed key and witness. Workers compute the three cosets, worker zero assembles H, then all workers take strided windows across the five queries. Worker zero receives the ordered results and blinders for finalization. The coordinator performs no field arithmetic. Reconstructing evaluations per coset and copying data into each instance cost time and memory. A browser port of this scheduler needs Web Worker messaging and cross-origin isolation for shared buffers.

## Benchmarks

Measured on Linux  with rustc 1.98.1 and Node v24.24.0. `/proc/cpuinfo` reports AMD Ryzen 9 5950X 16-Core Processor, 16 physical cores and 32 logical CPUs. These are worker limits on a desktop CPU. Neither phone nor laptop hardware was measured. Each configuration used its own process, one warm-up and five timed proofs on the same circuit2 witness. The table reports medians and process peak RSS including warm-up, input buffers, runtimes and workers.

| Configuration | Prove ms | Peak RSS MiB |
|---|---:|---:|
| snarkjs 1 worker | 4,641.801 | 314.637 |
| snarkjs 2 workers | 2,480.023 | 432.520 |
| snarkjs 4 workers | 1,446.560 | 626.918 |
| snarkjs 8 workers | 933.182 | 1,003.238 |
| snarkjs singleThread | 4,598.012 | 271.328 |
| native 1 thread | 833.237 | 44.910 |
| native 2 threads | 434.726 | 46.109 |
| native 4 threads | 255.067 | 49.512 |
| native 8 threads | 138.896 | 55.516 |
| wasm 1 thread | 2,383.027 | 116.313 |
| wasm 2 workers | 1,272.193 | 341.777 |
| wasm 4 workers | 797.633 | 451.723 |
| wasm 8 workers | 481.229 | 672.121 |
| wasm 1 thread u128 | 3,891.580 | 117.883 |

The primary data are in [summary.json](measurements/summary.json). Raw samples and setup measurements are in [measurements](measurements/). Node reports `process.resourceUsage().maxRSS` and the native binary reads Linux VmHWM, both converted from KiB to MiB. All timers exclude file loading, witness generation, writing files and verification. WASM compilation, worker startup and initial input staging are outside the measured iterations.

- Native and WASM reparse inputs each iteration. Proving includes fresh blinder sampling. WASM includes output serialization, copying and inter-worker communication. Native formats JSON after timing.
- snarkjs 0.7.6 uses ffjavascript 0.3.1. In Node its thread manager reads `os.cpus().length`. For each numeric mode the reference script replaces the process-local `os.cpus` with a function returning the first N entries before curve creation. It asserts the resulting worker array length. No packages or system settings change. The separate `single` mode passes `{singleThread:true}` as the fourth argument to `groth16.prove`, with no pool.
- snarkjs interleaves parsing and proving. The logger measures entry to “Building ABC” plus the five point-table reads up to the corresponding MSM starts. The script subtracts those six intervals per sample and also records the unadjusted total. Single-thread curve setup repeats, while pooled curves are cached. snarkjs includes decimal conversion. The setup split is approximate.

Run the complete matrix from this directory with the same paths used above. This rewrites the benchmark files. The script runs configurations sequentially and checks both proof bytes and random proofs before updating the summary.

```sh
bash tools/measure.sh circuit2.zkey run/test.wtns
```

For individual configurations, build the native binaries and default WASM module first. Each benchmark prints a single JSON line.

```sh
node tools/bench_reference.mjs circuit2.zkey run/test.wtns 4
node tools/bench_reference.mjs circuit2.zkey run/test.wtns single
target/release/bench circuit2.zkey run/test.wtns run/native-4 4
node tools/bench_wasm.mjs circuit2.zkey run/test.wtns run/wasm-4 4
```

## Tests

```sh
cargo test
cargo test --test formats -- --ignored
cargo clippy --all-targets -- -D warnings
cargo clippy --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown --release -- -D warnings
bash tools/build_wasm.sh
node tools/compare.mjs circuit2.zkey run/test.wtns --wasm
node tools/verify_matrix.mjs circuit2.zkey run/{native,wasm}-{1,2,4,8}
```

The last command reads randomized proofs from the full benchmark run. Use only disposable data for fixed comparisons. The test patches two random draws in memory via Node's module loader and compares every byte of both one-space-indented JSON files. Omit `--wasm` for native alone. The full script also passes `--wide` after saving the alternative build to `target/wide.wasm`.

Set CIRCUIT_ZKEY to override the real-key test path. Run `node tools/vectors.mjs` to refresh the small ffjavascript fixtures in tests/vectors. Run `python3 tools/constants.py` to print the field literals and FFT exponent.
