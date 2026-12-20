# WiSP in Rattle

**[usewisp.trade](https://usewisp.trade)** · private trading on Solana

**$WiSP** `USEu5qroduzuvrSZfvs3xM1MwyU83joapQF5LMyWiSP`

X [@WiSPzk](https://x.com/WiSPzk)

**Try it yourself: [usewisp.trade/rattle](https://usewisp.trade/rattle)** races today's prover against the new one in your browser.

WiSP's zero-knowledge code is being rewritten for [Rattle](https://github.com/anthropics/rattle), the verified, Rust-like language
Anthropic released on 17 December 2026. This repository is that work, in the open, as it happens.

WiSP's private balance runs on zero-knowledge proofs made on your own device. Today that code is a mix of JavaScript and
WebAssembly from several libraries. We are rewriting it as one small, dependency-free code base in Rattle's Rust dialect:
first to make it faster and lighter, then to prove it correct with Rattle's contracts.

## What is here

| Folder | What it is | State |
|---|---|---|
| [`groth16/`](groth16) | A Groth16 prover over BN254 that reads snarkjs proving keys and witnesses. Multi-threaded, with a WebAssembly build. No dependencies, no `unsafe`. | Proofs for WiSP's live circuit verify with snarkjs and match it byte for byte when the randomness is fixed. |
| [`race/`](race) and [`page/`](page) | The prover race: today's prover against the new one, in your browser, on WiSP's live circuit. | Live at [usewisp.trade/rattle](https://usewisp.trade/rattle/); every proof on both sides is checked by snarkjs. In real Chromium the new prover is 2.1x faster at 2, 4 and default worker counts. |
| [`contracts/`](contracts) | The Rattle side: `.rt` sources with `requires`/`ensures` contracts and AnTT specifications for the buyback rules, the BN254 field and Poseidon. | **221 functions proved** by Rattle's checker, no axioms. What a transfer hashes: BN254 scalar-field arithmetic, the Poseidon note hash (plain and optimised, proved equal), commitments, nullifiers, the depth-26 Merkle root. What a proof is built from: base-field arithmetic, the curve's point doubling and addition with their exceptional cases, the radix-2 transform, scalar multiplication and the multi-scalar sum, each against a mathematical specification. **The wallet's own money rules** (58 functions: platform fee and its split, fee tiers, the buy budget, withdrawal fee and its inverse, take-profit, stop-loss and limit triggers, recurring-buy schedules, amount conversion), each matched against the wallet's JavaScript on 100,000 random inputs and every boundary. Plus the buyback rules and three linked programs whose `main` is proved. Every one has a wrong version on record that the checker rejects. The prover's fast code is tied to them: the Jacobian doubling and addition are proved equal to the group law, the signed-window multi-scalar multiplication to the plain sum, the inverse and coset transforms to the specification, and the proof's A, B and C to the Groth16 prover equations for the reference path. Batch inversion, packed signed-digit extraction and the in-place FFT (to size 2^28) are proved too. The verifier's side has started: the Fq2, Fq6 and Fq12 tower, G2 formulas, line evaluations, a single-term Miller loop and the final exponentiation. Open: key decoding, setup consistency, quotient correctness, the pairing's algebraic laws and a full "the verifier accepts" statement. [What is proved](contracts/PROVED.md). |
| [`contracts/buyback`](contracts/buyback/PROVED.md) | **Proved by Rattle.** The three rules behind the $WiSP buyback, with contracts, checked by Rattle's proof checker. | Accepted: for every possible input the buy never exceeds the balance, 1 SOL or 1% of the pool, the share is exactly 30% rounded down, and nothing overflows or panics. Two deliberately wrong versions are rejected with counterexamples. |
| [`rattle/`](rattle) | **Compiled by Rattle.** The first WiSP code built by Rattle's own compiler: the buyback rules, with the exact command. | The prover, note hashing, scanner and tree all compile with Rattle unchanged and match the rustc builds on every output. **The prover compiled by Rattle proves WiSP's live circuit in 891 ms on one thread against 4,154 ms today, 155 ms against 902 ms on eight**, and snarkjs accepts the proof. |
| [`browser/`](browser) | **The whole prover, compiled by Rattle, in a browser.** Rattle only targets x86-64 Linux, so the machine code its compiler emits is translated to WebAssembly and driven by the same worker pool as our Rust build. A three-lane race page is in `browser/race3`. | On a test circuit the size of the live one (65,536-point domain, 33,862 wires), every proof verifies with snarkjs and matches the rustc build byte for byte. Chromium, 4 workers: 1,460 ms against 2,602 ms for snarkjs (1.8x) and 1,181 ms for the rustc build. A 200,000-operation differential fuzz of the translator passes. The translator is not verified and covers this prover only. |
| [`sync/`](sync) | **One sync engine**: from the pool's raw outputs to a spendable balance with Merkle paths computed locally, resumable and incremental. Measured against the wallet's shipped restore path on the same synthetic pools, counting every request. | One million outputs, Chromium, ready to spend: 12.5 s against 63.5 s. Requests: 32 against 15,642. Requests that name one of the wallet's own notes: 0 against 16. 1,000 new outputs: 66 ms. 14 fault runs, including a killed process, end in the same state or a clear error. Local measurements; needs a range-download feed to ship. |
| [`verify/`](verify) | **A Groth16 verifier** for BN254: pairing, subgroup checks, prepared keys, batch verification. No dependencies, compiles with Rattle. | Same verdict as snarkjs on 1,570 valid and invalid cases in four builds. In Chromium: 4.5 ms warm against 12.2 ms; cold, 10.4 ms against 192 ms. Not constant-time; unproved build. |
| [`wallet/`](wallet) | **The new prover inside the WiSP wallet.** The dispatcher, supervisor, adapter and worker pool that put it behind the wallet's existing proving call, with the SDK's own prover as the fallback. | Off in every build users can install. In an internal lab build in Chromium: 9 of 9 real deposit and withdrawal proofs by the new prover on four workers, no fallbacks; one proof in 722 ms. Three rounds of independent review so far; the list of what is left is in the folder. |
| [`repro/`](repro) | **Reproducible build of the browser prover.** A pinned toolchain and build script that rebuild `prover.wasm` byte for byte from this repository's source, and a script that checks any copy against it. | The 141,679-byte binary served at usewisp.trade/rattle rebuilds exactly (SHA-256 `1e5c596f…f2dd46`) from commit `6252dcc`, offline, in two directories with separate homes. No imports, no host randomness or clock. |
| [`tree/`](tree) | A Merkle tree the wallet keeps itself: the pool's depth-26 tree in a compact form, with a lookup from commitment to position, incremental appends, snapshots. | Matches the reference tree on every size tested. One million leaves in Chromium: built in 7.8 s against 249 s, held in 36 MB against 195 MB. |
| [`faster/`](faster) | The next round on the browser prover: 29-bit Montgomery arithmetic, optional precomputed tables, GLV. | 866 ms against 1,018 ms before (4 workers, Chromium), with less memory. We aimed for 2x and got 15%; the write-up says what did not work. |
| [`hardened/`](hardened) | Copies of the prover, hashing and scanner rewritten so that work does not depend on secret values, with fuzzing, a panic inventory and a security note. | All tests pass, 10 minutes of fuzzing per suite with no mismatch or panic. Costs 3x on a proof. Not audited, and constant-time behaviour of the compiled code is not yet measured. |
| [`e2e/`](e2e) | The whole wait for a private transfer, from pressing the button to the bytes the chain needs: circuit and key loading, witness, proving, encoding. One browser entry point, `prove(inputs)`, and a compact proving-key format. | In Chromium, every proof verified by snarkjs: 2.0x faster cold and 3.1x warm at browser defaults; 2.2x and 2.6x with 4 workers a side. |
| [`scan/`](scan) | Finding your own notes among the pool's encrypted outputs, and rebuilding them: the wait before a private balance appears. No dependencies, no `unsafe`, WebAssembly build with a four-worker scanner. | Matches the reference SDK output for output on synthetic pools of 10,000 and 100,000, with no false positives. In Chromium: 100,000 outputs scanned in 33 ms against 4,105 ms today. |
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

**Button to proof, in Chromium (milliseconds, lower is better)**

| | Today | New | |
|---|---:|---:|---:|
| First proof after opening the page, 4 workers | 2,214 | 1,027 | 2.2x |
| Later proofs, 4 workers | 2,170 | 826 | 2.6x |
| First proof, browser defaults | 1,751 | 877 | 2.0x |
| Later proofs, browser defaults | 1,625 | 522 | 3.1x |

What did not pay off: the compact key is 9.6 MB against 16.5 MB raw, but the original compresses to about the same size in
transit, so it saves parsing and memory, not download. Point compression cost more time than the bytes it saved.

**Holding the pool's Merkle tree in the wallet (one million leaves, in Chromium)**

| | Reference tree (JavaScript) | New |
|---|---:|---:|
| Build | 249 s | 7.8 s |
| Memory held | 195 MB | 36 MB |
| Find a commitment's position | 13 ms | 3 µs |
| Append the next 20,000 leaves | 94 s | 1.1 s |
| Load a saved snapshot (32 MB) | | 0.37 s |

A wallet that holds the tree can find where its notes are and build their Merkle paths without asking a service about
specific notes.

**Finding your notes (scanning 100,000 encrypted pool outputs, lower is better)**

| | Today | New, browser build (4 workers) | New, native (1 thread) |
|---|---:|---:|---:|
| Scan, in Chromium | 4,105 ms | 33 ms | |
| Scan, in Node | 1,512 ms | 43 ms | 62 ms |
| Peak memory, in Chromium | 677 MB | 221 MB | |

That is compute only, on synthetic pools built with the reference SDK: a real restore also downloads the outputs and checks
which notes are spent.

How these were measured: the new code is written in Rattle's Rust dialect, which is also valid Rust, and the numbers in
these tables come from building it with stable Rust (native and `wasm32`). The first Rattle-compiled result is in
[`rattle/`](rattle); the rest follow as each crate goes through Rattle's compiler. Numbers from Rattle's own compiler, and from real browsers and phones, replace them here as they land. Each
folder's README has the exact commands and the raw samples.

## Log

- **19 Dec, 14:30 UTC.** First version: prover and note hashing, tests against the live circuit and libraries.
- **19 Dec, 14:50 UTC.** Prover: threads and a WebAssembly build. Note hashing: 3.9x faster than today's in WebAssembly.
- **19 Dec, 15:30 UTC.** The race page: both provers in a real browser, 2.1x. Contracts drafted for the Rattle compiler.
- **19 Dec, 16:10 UTC.** Note scanning: 100,000 pool outputs in 33 ms in the browser, against 4.1 s today.
- **19 Dec, 16:25 UTC.** Button to proof: the whole wait measured stage by stage, 2.0x to 3.1x end to end.
- **19 Dec, 16:27 UTC.** The race is live at usewisp.trade/rattle.
- **19 Dec, 17:10 UTC.** First code compiled by Rattle itself: same answers, 12.5x faster than today's. A Merkle tree the wallet keeps itself (a million leaves in 7.8 s, 36 MB). A hardened variant of everything, with fuzzing. Prover arithmetic +15%.
- **19 Dec, 17:19 UTC.** Our Rattle toolchain finished building, and the first WiSP code is **proved**: the buyback rules, checked by Rattle's proof checker.
- **19 Dec, 20:45 UTC.** **The note hash and its field arithmetic are proved**: 39 functions accepted by Rattle's checker with no axioms, each with a rejected wrong version on record. **The prover compiled by Rattle** proves WiSP's live circuit 4.7x to 5.8x faster than today's, same proof bytes as the rustc build.
- **19 Dec, 20:55 UTC.** Code compiled by Rattle runs in a browser: the note hash and a test-circuit proof, translated from Rattle's x86-64 output to WebAssembly, every output matching.
- **19 Dec, 21:00 UTC.** Proofs now cover what a private transfer hashes: the optimised Poseidon is proved equal to the plain one, and note commitments, nullifiers and depth-26 Merkle paths are proved against their specifications. 51 functions.
- **19 Dec, 22:34 UTC.** Proofs reach the prover's arithmetic: base field, curve doubling and addition, the transform, scalar multiplication. 98 functions. A verifier of our own (cold check in a browser 10 ms against 192 ms). One sync engine: a million-output pool ready to spend in 12.5 s against 63.5 s, with no request that names the wallet's own notes.
- **19 Dec, 22:59 UTC.** The whole prover compiled by Rattle runs in a browser with workers: 1.8x faster than snarkjs at 4 workers, 24% behind our Rust build.
- **19 Dec, 23:01 UTC.** The prover's fast curve and multi-scalar code is proved equal to the reference, and the proof's A, B and C to the prover equations. 117 functions, no axioms.
- **19 Dec, 23:25 UTC.** 163 functions proved: the last gaps in the prover's arithmetic (batch inversion, digit extraction, in-place FFT) and the first of the verifier's (the extension-field tower, G2, line evaluations).
- **19 Dec, 23:37 UTC.** The browser prover binary now rebuilds byte for byte from this repository (`repro/`).
- **20 Dec, 02:08 UTC.** The new prover runs inside the wallet's own proving path in an internal build: supervised, with fallback, on four workers (`wallet/`). Not in any release yet.
- **20 Dec, 02:32 UTC.** The wallet's fee maths and order triggers are proved: 58 functions, each compared with the wallet's own JavaScript on 100,000 random inputs. 221 functions in all.
- **In progress.** The prover's optimised code against its proved reference, and wiring the prover into WiSP behind a switch.

## What we are working on now

1. **The prover inside WiSP's browser and phone builds**, measured on real laptops and phones.
2. **Contracts and proofs, outward from the note hash.** The field arithmetic and the note hash are proved equal to their
   specifications. The optimised Poseidon, commitments, nullifiers and Merkle paths followed. Next: the prover's arithmetic (curve operations, the FFT).
3. **A Rattle build that runs in the browser.** Rattle targets x86-64 Linux today; the browser builds here still go through rustc.
4. **Shipping it in WiSP**, on the website, the extension and the phone apps, after review.

## Where this is going

A small, fast, proved Groth16 prover is not only useful to WiSP. Every privacy product on Solana that proves in the browser
uses the same handful of JavaScript libraries. The goal is a prover any of them can drop in.

## Status and limits

Work in progress. Not audited. The arithmetic is not constant-time yet. Nothing here is in WiSP's production path today.
Do not use it to protect funds until this section says otherwise.

## License

Apache-2.0. See [LICENSE](LICENSE).
