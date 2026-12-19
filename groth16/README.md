# wisp_groth16

A dependency-free, single-threaded BN254 Groth16 prover for snarkjs proving keys and witnesses. Tested with privacycash transaction2, snarkjs 0.7.6 and the supplied circuit2 files. The circuit WASM still computes the witness. The library uses safe Rust 2024 and performs no I/O.

## Run a proof

Run from this directory on Linux with stable Rust and Node 24. The Node tools need `snarkjs` 0.7.6, `ffjavascript` and `@lightprotocol/hasher.rs` 0.2.1 in `./node_modules` (or on `NODE_PATH`). Rust builds and ordinary tests need no JavaScript packages. `circuit2.wasm` and `circuit2.zkey` are the Privacy Cash `transaction2` circuit files; copy them next to this README.

```sh
mkdir -p run
node tools/make_witness.mjs circuit2.wasm run/test.wtns
cargo build --release --bins
target/release/prove circuit2.zkey run/test.wtns run
node tools/verify.mjs circuit2.zkey run
node node_modules/snarkjs/build/cli.cjs groth16 verify run/verification_key.json run/public.json run/proof.json
```

The witness tool makes a fresh offline deposit with two zero inputs, depth-26 zero paths, a locally computed empty-tree root, one funded output and one zero output. It computes Poseidon commitments, signatures and nullifiers using a disposable secret and independent random blindings. It supplies a random field element for the external data hash. This exercises the circuit without building or submitting a transaction. The witness contains the private inputs. Keep it local.

The prover writes proof.json and public.json in the selected directory. The verifier exports verification_key.json from the zkey. Repeated runs overwrite these outputs. The proof changes on each run because the binary samples independent r and s by rejection from /dev/urandom.

## Library

```rust
use wisp_groth16::{fr::Fr, prove::prove, wtns, zkey};

fn produce(z: &[u8], w: &[u8], r: Fr, s: Fr) -> Result<(String, String), &'static str> {
    let key = zkey::parse(z)?;
    let witness = wtns::parse(w)?;
    let proof = prove(&key, &witness, r, s)?;
    Ok((proof.proof_json(), proof.public_json()))
}
```

Reuse the parsed key across calls. Supply **fresh, independent, uniform r and s for each proof**. The library is deterministic for its inputs. It assumes a trusted proving key and a satisfying witness. The parsers check lengths, moduli, canonical field encodings and indices. They do not authenticate the setup, validate point subgroups or check circuit satisfaction. Arithmetic and bucket accesses are variable-time. This implementation has no security audit or formal verification.

Coordinates use four little-endian Montgomery limbs. Header points and the IC, A, B1, B2, C and H sections contain affine Montgomery coordinates. Section 4 stores coefficients multiplied by R². The parser removes one R. WTNS stores canonical integers. The prover builds A and B evaluations from the sparse terms, takes their pointwise product for C and interpolates each on the odd coset. The H query takes the canonical A·B−C values there directly. The output keeps snarkjs Fq2 component order.

## Tests

```sh
cargo test
cargo test --test formats -- --ignored
node tools/compare.mjs circuit2.zkey run/test.wtns
cargo clippy --all-targets -- -D warnings
```

The two tests skipped by ordinary cargo test run separately above. Set CIRCUIT_ZKEY to override the real-key test path. Use only disposable data for the comparison. It patches the two random draws in memory with Node's module loader, then checks every byte of both one-space-indented JSON files against snarkjs. The reference sources stay unchanged.

Run `node tools/vectors.mjs` to refresh the small ffjavascript fixtures in tests/vectors. Run `python3 tools/constants.py` to print the field literals and FFT exponent.

## Benchmarks

Measured on Linux, AMD Ryzen 9 5950X, 32 logical CPUs, rustc 1.98.1 release build and Node v24.24.0. Each process ran one warm-up followed by five timed iterations using the same loaded files. Times are medians in milliseconds. Peak resident memory covers the whole process including warm-up. See [measurements](measurements/) for individual samples.

| Implementation | Parse and setup ms | Prove ms | Peak RSS KiB |
|---|---:|---:|---:|
| Rust before tuning, 1 thread | 10.636 | 1,344.456 | 46,992 |
| Rust final, 1 thread | 10.584 | 1,014.328 | 47,012 |
| snarkjs default, 32 workers | 4.623 | 624.654 | 2,968,304 |
| snarkjs singleThread | 123.248 | 4,476.458 | 278,672 |

```sh
/usr/bin/time -f 'peak %M KiB' target/release/bench circuit2.zkey run/test.wtns run
node tools/verify.mjs circuit2.zkey run
node tools/bench_reference.mjs circuit2.zkey run/test.wtns default
node tools/bench_reference.mjs circuit2.zkey run/test.wtns single
```

Each benchmark prints one JSON line. External time reports peak RSS on stderr. Rust uses VmHWM and Node uses process.resourceUsage().maxRSS. The Rust benchmark writes the last randomized proof. Both timers exclude file loading, witness generation, output file writes and verification.

Rust reparses the loaded bytes each iteration and times proving separately, including blinder sampling. snarkjs interleaves section reads with proving. The reference script uses logger events to time entry through “Building ABC” and each query read through the first matching MSM start. It subtracts those intervals per iteration and also reports the unadjusted median total. This split includes curve initialization in setup, which repeats for singleThread and is cached for default workers. snarkjs also converts proof coordinates to decimal strings within its prove call, while Rust formats JSON after the timer. These differences limit direct comparisons of parse times.
