# WiSP in Rattle

WiSP is moving its zero-knowledge code to [Rattle](https://github.com/anthropics/rattle), the verified, Rust-like language
Anthropic released on 17 December 2026. This repository is that work, in the open, as it happens.

WiSP's private balance runs on zero-knowledge proofs made on your own device. Today that code is a mix of JavaScript and
WebAssembly from several libraries. We are rewriting it as one small, dependency-free code base in Rattle's Rust dialect:
first to make it faster and lighter, then to prove it correct with Rattle's contracts.

## What is here

| Folder | What it is | State |
|---|---|---|
| [`groth16/`](groth16) | A Groth16 prover over BN254 that reads snarkjs proving keys and witnesses. About 1,000 lines, no dependencies, no `unsafe`. | Proofs for WiSP's live circuit verify with snarkjs and match it byte for byte when the randomness is fixed. |
| [`poseidon/`](poseidon) | Note hashing: BN254 field arithmetic, circom-compatible Poseidon, note commitments, nullifiers and Merkle paths. No dependencies, no `unsafe`. | Matches the libraries WiSP ships today on 40,000 random hashes, 33 notes and 125 Merkle paths. |

## First benchmarks

Same inputs, same outputs, on one machine (AMD Ryzen 9 5950X). "Before" is what WiSP ships today.

| | Before | New code | |
|---|---:|---:|---:|
| Proof generation, one thread | 4,476 ms | 1,014 ms | **4.4x faster** |
| Proof generation, memory, one thread | 272 MB | 46 MB | **5.9x less** |
| Note hash | 132 µs | 18.6 µs | **7.1x faster** |
| Merkle tree, 4,096 leaves | 538 ms | 73 ms | **7.4x faster** |

How these were measured: the new code is written in Rattle's Rust dialect, which is also valid Rust, and these first numbers
come from building it with stable Rust while our Rattle toolchain finishes bootstrapping (Rattle builds from source in
several hours). Numbers from Rattle's own compiler replace them here as soon as that build is done. Each folder's README has
the exact commands, the raw samples and how to reproduce them.

Read the comparison fairly: with every core of a 32-core desktop, today's prover takes 625 ms (and 2.9 GB of memory), which
is still ahead of our single thread. Threads are the next step below.

## What we are working on now

1. **Threads and a browser build of the prover.** Users prove on laptops and phones with 4 to 8 cores. The target is a
   prover that is faster than today's on those machines while using a small fraction of the memory.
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
