# WiSP Groth16 in Chromium

Open [race3/index.html](race3/index.html) directly in Chromium and click **Run race**. Keep the files in `race3/` together. The page works offline from a file URL. It creates its own circuit, witness and synthetic parameters in the tab. The first run spends several minutes in setup. Subsequent races reuse those bytes until reload.

[Status](RESULT.md) · [Original note and serial controls](LEGACY.md) · [Compiler survey](FINDINGS.md) · [Native differential test](out/fuzz.json)

## Measured results

The AMD Ryzen 9 5950X in a Linux VM ran headless Chromium 153.0.8010.12 through Node 24.24.0 with `node tools/race3.cjs`. Values are median milliseconds per proof. The browser-default row uses 32 snarkjs workers and eight per Wasm lane. All 90 proofs, including warm-ups, verified and matched byte for byte. Setup took 160.1 seconds outside the timer.

| Workers | snarkjs | rustc Wasm | Rattle translated | Rattle / rustc |
|---|---:|---:|---:|---:|
| 1 | 7,844.5 | 3,709.7 | 4,458.9 | 1.20× |
| 2 | 4,188.5 | 1,960.2 | 2,311.3 | 1.18× |
| 4 | 2,522.6 | 1,159.6 | 1,435.8 | 1.24× |
| 8 | 1,557.9 | 809.7 | 910.9 | 1.12× |
| default | 1,131.4 | 789.7 | 955.8 | 1.21× |

[Samples, proof and digests](out/race3.json) · [Stage timings](RESULT.md#stage-medians-in-milliseconds) · [Four-worker page](out/race3-4.png) · [Default page](out/race3-default.png)

## What runs

The page exercises the complete proving computation of the sibling Groth16 library on a **synthetic circuit**. The [fixture builder](race3/setup.js) encodes a version 1 R1CS and version 2 witness. Starting at 7 in Fr, it performs 33,860 squarings, with the last seven numbered as public wires 1 through 7. The constant and private input bring the total to 33,862 wires. It runs snarkjs powers of tau, a deterministic test beacon, phase two preparation, Groth16 setup and verification parameter export in memory. No existing parameters, wallet data or network are needed.

This matches the domain, wire count and public count reported in the [sibling results](../groth16/RESULT.md). There are 67,728 A/B coefficients here versus 32,474 there. The distribution of nonzero bases and scalar values also matters to window selection. These timings do not predict an actual transaction. There is no wallet integration, circuit compilation, live witness generation or production setup.

| Lane | Bytes executed by Chromium |
|---|---|
| snarkjs | Local browser bundle 0.7.6 and its embedded Wasm. [Packaging script](tools/assets.cjs) changes the two Groth16 blinders and adds an optional worker limit in the local copy. The installed package is unchanged. |
| rustc | Release wasm32 build of [the existing harness](../groth16/wasm/src/lib.rs), 141,623 bytes. |
| Rattle | [O3 Linux ELF](out/staged), 352,728 bytes, statically translated into [400,179 bytes of Wasm](out/staged.wasm) plus [38,336 bytes of padded constants](out/staged.data). |

Rattle emitted the linked x86-64 instructions and read-only data. It emitted zero Wasm bytes. [The driver](tools/staged.rs) links the same sibling library as the rustc wrapper. [The translator](tools/lift.py) lifts objdump disassembly to [LLVM IR](out/staged.ll) and extracts the ELF data by section address. [LLVM and rust-lld](tools/llvm.py) optimize, lower and link the result with compiler builtins available. Each of the 80 functions in the [map](out/staged.map) has an IR name derived from its original address. The staged module has no imports. JavaScript handles scheduling, transport and JSON formatting for the translated output. It does no prover field arithmetic for that lane.

**Test only.** All three use r = 123456789 and s = −987654321 in Fr. The fixed blinders and public setup are unsuitable for private proofs. Never use this copy of snarkjs for real inputs.

## What is timed

[One worker coordinator](race3/pool.js) drives both Wasm lanes, including at one worker. Workers have separate module instances and heaps. A pool receives the parameters and witness once. For each timed proof all workers parse those bytes again. Three cosets are assigned cyclically. The first worker makes H, then each worker processes every Nth query window across H, B2, C, A and B1. The coordinator reorders the 193-byte records and the first worker finishes. This includes the cost of stage messages, transfers, copies, redundant evaluations and query construction. No Wasm shared memory or native Linux threads are used.

The translated ABI exports `prepare(offset, size)` and `run(offset, size)`. The latter dispatches on a four-byte header containing command, index, worker count and padding. Wrappers expose the same operations to both pools.

| Command | Input | Output |
|---|---|---|
| 1 · coset | Index 0–2 | 65,536 Fr values in Montgomery form |
| 2 · make H | Three cosets | 65,536 canonical little-endian scalars |
| 3 · windows | H, worker index and stride | Tagged G1 or G2 Jacobian records in Montgomery form |
| 4 · finish | H and all records in window order | Eight affine coordinates and seven signals, each 32 bytes little-endian |

The translated adapter encodes one-space-indented JSON from these 480 bytes, including fixed projective unit coordinates. It rejects identities in this fixture. The rustc harness returns JSON directly. [The race](race3/measure.js) compares both UTF-8 byte streams with rustc, including whitespace and the full public array. snarkjs returns objects, which are encoded identically for checking. The page also compares the signals to the last seven squares and calls snarkjs verification on **each** warm-up and sample. It stops on any failure.

Medians use five timed proofs after one warm-up per lane. The page rotates the order and runs lanes sequentially. Timing includes decoding Wasm JSON. It excludes setup, worker initialization, checks and verification. Browser defaults follow the sibling race, capping the two Wasm pools at eight each and leaving snarkjs at its own default. A numeric selection applies to all three.

## Reproduction

Use the supplied Linux toolchains and reference packages. See [legacy prerequisites](LEGACY.md#reproduce-offline) for versions. From this directory run the following in Bash.

```bash
# Node 24 on PATH
export NODE_PATH=/path/to/node_modules   # playwright, snarkjs, @lightprotocol/hasher.rs
export CHROME="$HOME/.cache/ms-playwright/chromium-1243/chrome-linux64/chrome"
export R=../../../rattle/src/rattle
bash tools/full.sh
```

This starts with the original `bash tools/all.sh` regression. It then builds the staged ELF and six translation variants, runs rejection and differential tests, packages the standalone assets and launches the page in offline headless Chromium. The last steps sample Wasm CPU profiles, rerun the ablations and check the saved results. No setup parameters are persisted. With the built artifacts present, these steps also work individually.

```bash
python3 tests/reject.py
node tests/fuzz.cjs baseline flags stack calls product vectors
node tools/race3.cjs
node tests/race3.cjs
```

Run `node tools/summary.cjs` to print the measured tables. Add `--experiments` to the race runner and its results test for the profiling and variant comparisons. To rebuild only the chosen translator configuration use `python3 tools/lift.py staged` followed by `node tools/pack.cjs`. Variant builds also overwrite the current staged module, so build `vectors` last when comparing them.

## Translation boundaries

The staged guest reserves 256 MiB per instance. Padded constants start at zero. The parsed state sits at 512 KiB, with the guest stack between 1 and 4 MiB. The immutable input begins at 4 MiB, message storage at 28 MiB and the aligned bump arena at 40 MiB. A fresh prepare resets the arena and records a mark after parsing. Each stage starts from that mark. Only trusted buffers of the tested sizes are supported. Addresses are truncated to 32 bits. Allocation, vector growth and byte equality use explicit runtime models. Plain deallocations are deferred until reset.

[Validation](tools/check.py) checks instruction forms, control-flow flag dependencies and vector liveness. Unknown opcodes, unsupported forms, indirect branches, unknown calls, unmodelled live flags and unrecognized dead instructions fail translation. Known panic and overflow paths trap. Division checks a zero upper word and a nonzero divisor. Leaf specialization relies on this Rattle calling convention and nonescaping spill slots. This is a build-specific translator without an ELF loader, generic Linux ABI, arbitrary input support or correctness theorem. The driver compiled in Rattle’s Rust dialect with `--unproved`. No missing language feature was needed. The rustc harness has its own Wasm ABI and was never compiled by Rattle.

[The differential test](tests/fuzz.cjs) sends the same deterministic SHAKE256 stream to the native executable on stdin and to its translated `fuzz` entry in Node. Five batches of 10,000 rows each compute an Fr operation, an Fq operation and one step each of G1 and G2 walks from infinity. Random choices cover add, subtract, multiply, square, doubling, mixed addition and Jacobian addition. Each batch also includes boundary operands. The comparison includes every intermediate Jacobian coordinate. This tests translation equivalence, with snarkjs providing a separate proof-level check.

## Where the time went

Chromium CPU sampling at 500 µs intervals used one local instance with the same stages on the page thread, so the profiler saw the Wasm frames. These profiles include startup and are separate from the worker timings. Aggregating self samples across call sites in the [baseline profile](out/profile-baseline.json), Fq multiplication accounted for 4,569 of 10,031 samples (45.5%). Fq sum multiplication used 10.8%, Fq square 8.6% and Fr multiplication 6.7%. The [rustc profile](out/profile-rust.json) put 32.1% in Fq multiplication and 24.4% in Fq2 multiplication. Inlining and function boundaries differ. These samples identify hot functions. They do not isolate the causes of the slowdown.

Four workers per lane, milliseconds per proof, one warm-up then median of five. Each row changes the preceding configuration except where indicated. [First comparison](out/variants.json) · [Vector comparison](out/vectors.json)

| Change | Before | After | Interpretation |
|---|---:|---:|---|
| Materialize only live flags in local slots | 1,636.8 | 1,631.7 | Small relative to run variation |
| Map leaf spills to private LLVM stack slots | 1,631.7 | 1,603.0 | Removes aliases with guest data |
| Pass leaf arguments directly, keep scratch registers local, return the first limb directly | 1,603.0 | 1,275.9 | Largest improvement, about 20% |
| Reuse partial products to assemble the low word | 1,275.9 | 1,691.8 | Rejected, retained a direct low multiply |
| Keep AVX registers local and clear only live upper halves, starting again from the direct-call build | 1,414.2 | 1,372.7 | Separate run, module shrank from 484,684 to 400,179 bytes |

Rustc medians were 1,104.4 and 1,109.1 ms respectively. Timing noise was visible even in the repeated direct-call control. Small changes are inconclusive. The final configuration keeps the vector change for the code size saving. The first comparison's median window time fell from 1,375.4 to 1,078.8 ms with the first three changes. The rustc control spent 961.6 ms there.

The remaining gap includes a fundamental code-generation difference. The Wasm-specific rustc source uses eight 32-bit digits for field products. Rattle compiled the native four-limb path using 64×64 → 128 products. The translator must reconstruct the high word with several 32-bit partial products and preserve the carry chains. It still models general registers and most stack traffic in linear memory outside the nine specialized leaves. No hand-written field or curve implementation replaces the translated instructions.
