# WiSP in Rattle

WiSP is moving its zero-knowledge code to [Rattle](https://github.com/anthropics/rattle), the verified, Rust-like language
Anthropic released on 17 December 2026. This repository is that work, in the open, as it happens.

WiSP's private balance runs on zero-knowledge proofs made on your own device. Today that code is a mix of JavaScript and
WebAssembly from several libraries. We are rewriting it as one small, dependency-free code base in Rattle's Rust dialect:
first to make it faster and lighter, then to prove it correct with Rattle's contracts.

## What is here

| Folder | What it is | State |
|---|---|---|
| [`groth16/`](groth16) | A Groth16 prover over BN254 that reads snarkjs proving keys and witnesses. Multi-threaded, with a WebAssembly build. No dependencies, no `unsafe`. | Proofs for WiSP's live circuit verify with snarkjs and match it byte for byte when the randomness is fixed. |
| [`poseidon/`](poseidon) | Note hashing: BN254 field arithmetic, circom-compatible Poseidon, note commitments, nullifiers and Merkle paths. No dependencies, no `unsafe`. | Matches the libraries WiSP ships today on 40,000 random hashes, 33 notes and 125 Merkle paths. |

## Benchmarks

Same inputs, same outputs, on one machine (AMD Ryzen 9 5950X), median of five runs. "Today" is what WiSP ships now
(snarkjs 0.7.6 and hasher.rs). Every proof is checked with snarkjs's own verifier, and with the randomness fixed the proof
bytes are identical.

**Proof generation for WiSP's live circuit (milliseconds, lower is better)**

| Threads | Today | New, browser build (WebAssembly) | New, native |
|---:|---:|---:|---:|
| 1 | 4,642 | 2,383 | 833 |
| 2 | 2,480 | 1,272 | 435 |
| 4 | 1,447 | 798 | 255 |
| 8 | 933 | 481 | 139 |

At 8 threads the browser build is 1.9x faster than today's prover and uses a third less memory (672 MB against 1,003 MB).
Native, the form a phone or desktop app can ship, is 6.7x faster at 8 threads and peaks at 56 MB.

**Note hashing (lower is better)**

| | Today | New, browser build | New, native |
|---|---:|---:|---:|
| One hash | 144 µs | 36.6 µs | 13.6 µs |
| Merkle tree, 4,096 leaves | 560 ms | 131 ms | 72 ms |
| Verify one Merkle path | 3,354 µs | 888 µs | 465 µs |
| Note commitment and nullifier | 745 µs | 213 µs | 86 µs |

How these were measured: the new code is written in Rattle's Rust dialect, which is also valid Rust, and these numbers come
from building it with stable Rust (native and `wasm32`) and running under Node 24, while our Rattle toolchain finishes
bootstrapping. Numbers from Rattle's own compiler, and from real browsers and phones, replace them here as they land. Each
folder's README has the exact commands and the raw samples.

## What we are working on now

1. **The prover inside WiSP's browser and phone builds**, measured on real laptops and phones.
2. **Compiling everything with Rattle's own compiler** and publishing those numbers.
3. **Contracts and proofs.** Rattle lets a function state what it guarantees and has the compiler check it. First targets:
   the field arithmetic and the note hash, proved equal to their specifications.
4. **Shipping it in WiSP**, on the website, the extension and the phone apps, after review.

## Where this is going

A small, fast, proved Groth16 prover is not only useful to WiSP. Every privacy product on Solana that proves in the browser
uses the same handful of JavaScript libraries. The goal is a prover any of them can drop in.

## Status and limits

Work in progress. Not audited. The arithmetic is not constant-time yet. Nothing here is in WiSP's production path today.
Do not use it to protect funds until this section says otherwise.

## License

Apache-2.0. See [LICENSE](LICENSE).
