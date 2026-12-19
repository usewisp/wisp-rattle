# Wallet arithmetic and scanner hardening

Three standalone Rust 2024 copies live in [groth16](groth16/), [poseidon](poseidon/) and [scan](scan/). Each library forbids unsafe code, has no third-party dependencies, and runs serially. Node and Wasm hosts, CLI binaries and test tools sit outside that boundary. Treat this as experimental code. See [limitations](RESULT.md), [reporting](SECURITY.md), [panic bounds](PANICS.md) and [machine-readable results](measurements/summary.json).

## Secret handling by design

**Required** means the source should do the same work at the same addresses for a fixed public shape. **Public** means the caller explicitly allows that input or output to be observed. **Unknown** means the implementation cannot establish the property. This table documents the intended boundaries of the changed code. No independent audit, compiled-code constant-time guarantee or statistical leakage result is claimed.

| Crate and operation | Class | Implementation and assumptions |
|---|---|---|
| All field additions, products, squares, subtraction, negation and equality | Required | Compute carry and borrow on all four words. Select reduced and unreduced values with masks. Equality ORs all XOR differences. Fr and Fq expose select and conditional swap. Fq2 compares both components. |
| All powers and inversions | Required | Always 256 rounds of square and multiply with masked selection. Fermat exponent is p−2. Use `inverse_or_zero` internally, including for infinity. The compatibility `inverse` returns a final Option disclosing zero. |
| Groth16 witness bytes | Required | Length and format are public, element values are private. Accumulate canonicality across all entries and check the mandatory public constant one. Release only the aggregate verdict for a correctly framed witness. |
| Groth16 key, evaluation and NTT | Public schedule | Trusted circuit dimensions, matrix IDs, term indices, point tables, bit reversal, domain size, direction and twiddle indices determine memory accesses. Values in the evaluation, coset and H arrays stay private. |
| Groth16 A, B1, B2, C and H MSMs | Required | A, B1 and B2 mix public and private wires. C uses the private tail. H is witness-derived. All five use 64 four-bit windows for every point, including zero, one, infinity and public wires. Each selection reads all 16 projective multiples. No digit-indexed buckets. Sequential evaluation reuses one table per base. Independent worker calls rebuild it per window. |
| Groth16 blinding and point operations | Required | Delta1 times r, s and −rs, Delta2 times s, A times s and B1 times r use the same fixed window lookup. Group addition computes ordinary, double and identity candidates and masks exceptional cases. Normalization maps z = 0 to affine zero. |
| Groth16 JSON | Public | Minimal decimal strings, identity formatting and string lengths depend on the released proof and public signals. Never use this formatter for witness values. Blinder sampling in the CLI is outside the library and uses rejection sampling. |
| Poseidon and scan permutations, notes and nullifiers | Required | Hash arity is public. Dense and sparse constants depend on round and matrix indices. Amount, blinding, key and signature remain field values. Mint conversion computes both native and token cases and selects by a full 32-byte comparison. |
| Poseidon and scan text | Required for private values, public for compatibility strings | Prefer raw 32-byte fields or `decimal_fixed()` with 77 digits. Parsing reads every byte at the supplied length. Compact decimal output trims leading zeros and allocates to length. String input length and validation results are observable. The libraries have no hex formatter. CLI and JS text conversion is for synthetic or public data only. |
| Poseidon and scan Merkle code | Required for verification, public for tree lookup | Verification uses 26 masked swaps and accumulates validity. Tree size, missing siblings and the index passed to `MerkleTree::path` are public. Fetching a secret leaf position from this tree is outside the guarantee. |
| Scanner key setup, AES, GHASH, HMAC, Keccak | Required | AES already used a bitsliced Boolean S-box. Key length, version and ciphertext length are public. GHASH indexes precomputed rows only by public lengths and ciphertext nibbles. Its long path uses 128 fixed steps per product. Digest padding depends on message length. Tag comparison covers all 16 bytes. CTR always runs for supported lengths and masks the keystream on rejection. |
| Scanner plaintext and ownership | Required | `trial_padded` runs numeric and base58 accumulators at each public byte offset. It also decodes the binary layout from a padded 155-byte array and selects the result. Lengths outside the supported envelope depend only on framing. Unusable payload fields are masked. |
| Scanner collection, encoding and balances | Required for padded slots, public only by explicit release for compact output | Both scan modes count and validate public frames before allocation. Padded mode pushes exactly one slot per frame. Compact mode branches on matches and errors. It exposes hit positions, count and encode size. Balance checks all previous commitments and masks amount inclusion. Index order, evidence lengths and final duplicate error are observable. |
| Compiled code, foreign hosts, debug printing, memory | Unknown | Optimizers, processor arithmetic latency and Wasm JITs can change behavior. Worker copies, cache effects, host scheduling and allocation are outside the source argument. Never log secret field or point Debug output. |

### Which scanner API to use

For private ownership use `Scanner::scan_padded`. Keep every slot private, including both flags. A set `invalid_owned` means the owner must handle an authenticated decoding error. Use the hit only when `matched` is set. The checked index and envelope version are public. For Wasm, `scanPadded` returns one 151-byte record per frame, with those two one-byte flags and a 149-byte compact result masked to zeros for unusable slots. It hashes every frame. The original `scan` and `finish` APIs still serve callers that accept exposing the match pattern. V1 has an untagged IV, so an unrecognized prefix remains a legacy candidate and must authenticate.

### Lifetime and compatibility

* Best-effort clearing covers prover scalar, evaluation and MSM scratch arrays, rejected witnesses, AES schedules and pads, GHASH tables, HMAC states, scanner secrets, hit payloads and decrypted scratch. The adapters export `clear()` for live host buffers and retained state. Use it when the session ends and clear caller-owned copies separately.
* Ordinary stores, Drop and `black_box` do **not** guarantee physical erasure. Safe standard Rust under these restrictions provides no dependable zeroization primitive for all copies. Stack temporaries, registers, moved values, allocator history, worker messages and browser memory may survive. Abort paths may bypass destructors.
* A positive `prove_with_threads` budget now runs serially as required by the shared library rules. Zero returns an error. Wasm workers remain separate hosts. `Queries::run` and `Msm::window_sum` return Option and `Msm::combine` returns Result. External Coordinate implementations now need select and inverse_or_zero. Hit has a destructor. Framed scans validate the entire public structure first, so a later framing error can precede an earlier owned-note error. Balance validates indices before releasing duplicate status.

## Reproduce

Run from this directory on a host with Rust 2024, the wasm32-unknown-unknown target, Python 3, GNU timeout, Node 24 and the shared read-only integration packages. Set `NODE_PATH` to that node_modules directory. The scanner recovery tests also use the adjacent integration source modules. No package installation, network, real key, witness or wallet file is needed. The before and intermediate builds use copies from the three sibling inputs.

```sh
bash tools/test.sh
CARGO_BUILD_JOBS=2 bash tools/test.sh --release
bash tools/prepare-cost.sh
bash tools/wasm.sh
node tools/host-cost.mjs > measurements/hosts.json
taskset -c 6 python3 tools/cost.py
bash tools/volume.sh 600
python3 tools/inventory.py
python3 tools/summary.py
python3 tools/check.py
```

The volume script starts seven small native processes with separate elapsed-time budgets. The reported scanner count uses a separate 600-second rerun after adding the padded API. The other six suites use the original run. To run them sequentially, prepare `target/field.bin` with `python3 tools/vectors.py > target/field.bin`, then use `target/after/volume SUITE SECONDS` for each suite. A zero-second budget runs a single iteration. Fixed seed 724539 reproduces the sequence. Counts depend on host load. The parser watchdog gives each parse two seconds and the outer timeout adds 30 seconds to the suite budget.

## What was checked

* All 28 enabled native tests passed in the test and release profiles, including new bounds, malformed input, scalar and padded-output cases. The two pre-existing real-file tests stayed ignored under the input rules.
* An eight-variable synthetic format fixture carries one public signal and an eight-point domain. Its proof JSON and public JSON match the original native prover and snarkjs 0.7.6 at fixed **test-only** blinders. The Node harness checks scalar and wide Wasm plus 2, 4 and 8 workers. There is no real trusted setup in this fixture. These checks establish byte interoperability on these inputs only.
* The Poseidon suites use the existing reference vectors. Scalar, wide and SIMD Wasm runs each cover 40,000 hashes across four arities, 48 edges, 512 arithmetic vectors, 33 notes, 27 zero nodes, 125 paths, 10,000 pairs and nine level trees. The scanner checks 4,096 Node cryptography vectors, synthetic SDK recovery, worker boundaries, invalid notes and session reset.
* Native volume counts include repetitions. Field iterations cycle through 8,192 Python vector pairs and add fresh algebraic checks. Curves alternate groups and check associativity, doubling, linearity and the curve equation relative to the reference generator. MSM uses independent binary double-and-add with zero, one, r−1, repeated bases, infinity, singleton and mixed cases. NTT sizes cycle through powers of two from 1 to 2,048, with an existing 65,536-point comparison separately.
* Format checks alternate synthetic zkey and wtns records. They use truncated prefixes, trailing bytes, invalid magic bits, maximal lengths and counts, and noncanonical high bits. Canonical data changes can represent another valid file. The parser deliberately accepts those, as demonstrated by a regression case. Scanner cases cover length disagreement, both truncated tags, unrecognized prefixes and unauthenticated frames. Poseidon pairs one stored edge verdict with one fresh dense-versus-sparse comparison.

## Measurements

AMD Ryzen 9 5950X 16-Core Processor, x86_64 Linux, rustc 1.98.1 (48a229cea 2026-09-01), Node v24.24.0. The host was shared with other jobs. Small differences may be scheduler or frequency noise. These numbers measure throughput only. There are no Welch t-values. A statistical result would still fall short of a proof.

### Native costs

`tools/cost.rs` uses rustc -O, with overflow checks enabled for scan as in its release profile. CPU 6, one warm-up, median of seven timed batches per process, then median of three process runs in different stage orders. Values are **nanoseconds per operation**, except the multiply row which is per 100 dependent products. [Batch medians](measurements/cost-runs.json) include all stages.

| Workload | Before | After | After / before |
|---|---:|---:|---:|
| 100 Fr multiplies | 2,265 | 3,043 | 1.34× |
| Fr inversion | 10,011 | 15,274 | 1.53× |
| G1 scalar multiply | 100,056 | 133,207 | 1.33× |
| G1 MSM, 128 terms | 1,418,983 | 9,910,511 | 6.98× |
| Witness parse | 322 | 250 | 0.78× |
| Proving table parse | 839 | 1,224 | 1.46× |
| Eight-wire proof | 1,863,767 | 5,691,235 | 3.05× |
| Poseidon hash2 | 15,483 | 17,471 | 1.13× |
| 26-level path root | 404,425 | 400,911 | 0.99× |
| Decimal parse | 162 | 440 | 2.72× |
| Decimal formatting | 230 | 805 | 3.50× |
| AES-256 block | 711 | 655 | 0.92× |
| Legacy text note | 3,022 | 4,473 | 1.48× |
| V2 trial, 116-byte envelope | 562 | 7,752 | 13.79× |
| Scanner setup and drop | 27,990 | 47,628 | 1.70× |

### Incremental costs

Each row compares the named stage with the preceding build on the **same** workload. Changes within a stage are measured together. The unfiltered intermediate retains the original window algorithm to isolate the zero/one input shortcut. Its 128 public test scalars contain 32 zeros, 32 ones and 64 sequence values. The final MSM has no such shortcut, even on public wires.

| Stage | Workload | Previous ns | Stage ns | Change |
|---|---|---:|---:|---:|
| Masked fields and fixed power loop | 100 Fr multiplies | 2,265 | 2,541 | +12.2% |
| Masked fields and fixed power loop | Fr inversion | 10,011 | 13,865 | +38.5% |
| Masked fields and fixed power loop | Poseidon hash2 | 15,483 | 16,137 | +4.2% |
| Decimal conversion | Decimal parse | 162 | 492 | +203.7% |
| Decimal conversion | Decimal formatting | 230 | 791 | +243.9% |
| Point exceptions and scalar windows | G1 scalar multiply | 113,059 | 145,046 | +28.3% |
| Point exceptions and scalar windows | G1 MSM, 128 terms | 1,579,901 | 3,659,787 | +131.6% |
| Remove input shortcuts | G1 MSM, 128 terms | 3,659,787 | 4,149,420 | +13.4% |
| Full-table MSM, checked prover, serial scratch clearing | G1 MSM, 128 terms | 4,149,420 | 8,583,320 | +106.9% |
| Full-table MSM, checked prover, serial scratch clearing | Eight-wire proof | 6,783,604 | 5,893,687 | -13.1% |
| Full-table MSM, checked prover, serial scratch clearing | Witness parse | 310 | 291 | -6.1% |
| Full-table MSM, checked prover, serial scratch clearing | Proving table parse | 1,257 | 1,325 | +5.4% |
| Masked Merkle and mint operations | 26-level path root | 387,975 | 429,991 | +10.8% |
| Masked CTR, key-state cleanup | V2 trial, 116-byte envelope | 792 | 4,279 | +440.3% |
| Masked CTR, key-state cleanup | Scanner setup and drop | 35,653 | 42,715 | +19.8% |
| Full decoding, padded result and cleanup | V2 trial, 116-byte envelope | 4,279 | 7,752 | +81.2% |
| Full decoding, padded result and cleanup | Legacy text note | 3,627 | 4,473 | +23.3% |

### Node and end-to-end measurements

[Host runs](measurements/hosts.json) used the same synthetic inputs on both implementations. The eight-wire Wasm prover, including result copying and serialization after preparation, took 7.52 ms before and 20.05 ms after, median of nine runs. The native microbenchmark excludes JSON formatting. No extrapolation to the production circuit was made.

Poseidon uses 5,000 chained hashes and 1,024 leaves. Each host runs one timed chain after a warm-up. Chain digest, tree root, commitment and nullifier agree with the reference.

| Host | Raw before ns/hash | Raw after | Decimal before ns/hash | Decimal after |
|---|---:|---:|---:|---:|
| native | 18,101 | 17,269 | 18,242 | 16,956 |
| wasm | 49,020 | 48,298 | 55,007 | 57,114 |

Compact scanner times are median **milliseconds** over three warm runs following one cold run. All encoded hits agreed byte for byte with the SDK, including the worker and hybrid runs.

| Frames | Hits | Host | Scan before | Scan after | Hash before | Hash after |
|---:|---:|---|---:|---:|---:|---:|
| 10,000 | 12 | native | 10.86 | 66.75 | 0.89 | 1.03 |
| 10,000 | 12 | wasm | 13.60 | 139.08 | 2.73 | 3.71 |
| 100,000 | 48 | native | 92.24 | 604.42 | 3.42 | 3.44 |
| 100,000 | 48 | wasm | 126.06 | 1201.93 | 10.93 | 12.33 |

The new padded Wasm path scanned, hashed and copied 10,000 slots in 2792.37 ms, median of three warm runs. Its selected records matched the compact result. There was no padded baseline.

### Native functional volume

Each iteration completed with its assertions enabled. No observed mismatch, panic, parser deadline expiry or false hit. The counts are executed cases, including repeated fixtures.

| Suite | Seconds | Iterations |
|---|---:|---:|
| field | 600.000 | 12,975,193 |
| curve | 600.000 | 470,930 |
| msm | 600.001 | 295,079 |
| ntt | 600.000 | 2,562,960 |
| formats | 600.000 | 1,740,163,353 |
| poseidon | 600.000 | 8,270,509 |
| scan | 600.000 | 144,559,538 |
