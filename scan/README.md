# wisp_scan

Finds a wallet's own notes among a privacy pool's encrypted outputs (trial decryption of every output, both envelope
versions), rebuilds each note and computes its commitment and nullifier. Dependency-free Rust in Rattle's Rust dialect, no
`unsafe` in the library, with a WebAssembly build and a four-worker scanner. Checked output for output against the reference
SDK on synthetic pools: same owned set, same amounts, commitments and nullifiers, no false positives.

## Findings

**Four persistent WASM workers won both batch sizes.** For 100,000 outputs, the median of paired scan-plus-hash times fell from 1,579.91 to 47.22 ms in Node and from 4,175.60 to 36.10 ms in Chromium. Native Rust on one thread took 64.67 ms. The independent phase medians below need not sum to the median of their sums. WebCrypto lost to single-instance WASM on both hosts. Each short V2 record needs an individual IV, tag rearrangement, asynchronous call and usually a rejected promise.

These are local compute times on synthetic records. A restore must also receive the data, check positions and account state and save checkpoints. The timing excludes those steps, Merkle service latency, proof generation and worker startup.

### 10,000 outputs

| Host | Implementation | Outputs/s | Scan ms | Hash ms | Peak MiB |
|---|---|---:|---:|---:|---:|
| Node | SDK + codec | 79,329 | 126.057 | 20.193 | 384.977 |
| Node | WASM | 1,361,154 | 7.347 | 1.866 | 72.039 |
| Node | 4 workers | 2,425,116 | 4.124 | 0.892 | 116.145 |
| Node | WebCrypto hybrid | 43,588 | 229.419 | 1.682 | 71.691 |
| Linux | native Rust | 2,032,786 | 4.919 | 0.499 | 3.277 |
| Chromium | SDK + codec | 19,782 | 505.500 | 15.900 | 614.922 |
| Chromium | WASM | 1,388,889 | 7.200 | 1.800 | 140.141 |
| Chromium | 4 workers | 3,030,303 | 3.300 | 0.900 | 141.883 |
| Chromium | WebCrypto hybrid | 103,413 | 96.700 | 1.800 | 216.031 |

### 100,000 outputs

| Host | Implementation | Outputs/s | Scan ms | Hash ms | Peak MiB |
|---|---|---:|---:|---:|---:|
| Node | SDK + codec | 66,142 | 1511.909 | 60.234 | 503.465 |
| Node | WASM | 1,161,660 | 86.084 | 8.537 | 104.145 |
| Node | 4 workers | 2,322,174 | 43.063 | 3.814 | 172.246 |
| Node | WebCrypto hybrid | 37,159 | 2691.133 | 7.146 | 108.188 |
| Linux | native Rust | 1,621,195 | 61.683 | 2.294 | 12.063 |
| Chromium | SDK + codec | 24,358 | 4105.400 | 51.000 | 677.133 |
| Chromium | WASM | 1,479,290 | 67.600 | 6.400 | 170.371 |
| Chromium | 4 workers | 3,039,514 | 32.900 | 3.100 | 220.527 |
| Chromium | WebCrypto hybrid | 91,083 | 1097.900 | 6.400 | 590.367 |

### Interpretation and method

* **Extrapolation only.** Four-worker scan cost stayed within 5% across sizes in Node (0.412 to 0.431 µs/output) and Chromium (0.330 to 0.329 µs/output). Multiplying the 100k medians by ten gives about 431 ms and 329 ms respectively for one million outputs, for scan alone with the same mix and already running workers. No million-output measurement. Other configurations moved by more than 5% per output. Hit count, memory and network behavior need separate measurements.
* Ran on Linux, AMD Ryzen 9 5950X, 31 GiB guest RAM, rustc 1.98.1, Node v24.24.0, Playwright 1.58.2, headless Chromium 153.0.8010.12. Shared host with varying load. One warmup and three timed repetitions per configuration. Tables use phase medians and N divided by median scan seconds. Millisecond values retain three decimals for comparison, though page timers have coarser resolution. [Raw runs](measurements/raw.json) include warmup first. [Summary](measurements/summary.json) compares each host to its own reference. Native runs once outside both JS hosts, compared with each baseline.
* tools/pool.mjs signs with two fresh random identities. The smaller pool is a prefix. The SDK's V1 test writer made 1,001 and 10,006 envelopes respectively, with V2 for the rest. The mix is synthetic. Of 12 and 48 owned outputs, each group of 12 includes three V1, both legacy binary layouts, a non-native mint, a zero amount and a long decimal blinding. Other users' records use the second identity. Actual positions differ from encrypted predictions. No live data or key files are needed.
* **Scan** covers all outputs through owned note reconstruction. Reference is the sequential decryptUtxo loop with WiSP's own note codec and a shared Light hasher, starting from already available hex strings. Node uses built-in crypto. Chromium bundles SDK source with esbuild, node-stdlib-browser, crypto-browserify 3.12.1 and top-level buffer 6.0.3 for readBigUInt64LE. This is a browser build choice. The scan excludes page bookkeeping, SDK status objects and re-decryptions during checkpointing. Reference public-key Poseidon is included on every hit. Rust prepares both public keys at initialization. No configuration times initial signature derivation, compilation or input generation.
* Rust starts with packed bytes, so host conversion from a JSON hex feed to packed bytes is extra. WASM includes copying to linear memory. Worker timing includes the frame walk, splitting, copying transferable slices and messaging. Four Node worker_threads or four browser Web Workers each hold one instance. No SharedArrayBuffer. Hybrid issues up to 128 WebCrypto GCM operations per group with one imported key, then sends V1 records and authenticated V2 hits through the pure scanner, including reauthentication of those sparse hits. Key derivation and note processing are in WASM.
* **Hash** covers both hashes for every owned record including zero and SPL, plus result packing and worker collection. The reference calls getCommitment then getNullifier, including the latter's internal rehash. This isolates a common workload across hosts. The actual SOL integration separately reports SPL and skips zero amounts when building the spendable set.
* **Peak** is process high-water RSS across setup and all passes, including fixture buffers, runtime and allocator overhead. Node uses process.resourceUsage().maxRSS, Linux uses VmHWM, Chromium uses the largest renderer VmHWM from CDP process IDs, including page workers. This excludes other browser processes and the driver. Each row uses a fresh process or browser. Treat it as total resident footprint in this harness.
* Every repetition must yield the same bytes. The driver compares all records of the ordered hit list to the Node oracle and every index to the known placements. That checks absence of extra results as well as amount, blinding, prediction, version, decoded mint, commitment and nullifier. The balance and path test uses a separate 37-leaf pool with a full reference commitment list, injected account responses and actual sdk-recovery.mjs pagination. It checks both PDA slots, the resulting SOL balance and all 26 siblings and directions for each match.

## Library and ABI

The dependency-free library takes the existing 64-byte signature. Signing stays in the caller. Scanner::new expands the AES keys, compresses both HMAC pads, prepares GCM hash powers and caches the two note keypairs. Scanner::scan takes a concatenation of records. Each has a little-endian u32 position, little-endian u32 byte count and that many raw envelope bytes. Positions must increase strictly within the depth-26 tree. Empty slots are misses. A bad frame fails the batch. An authenticated but undecodable record produces InvalidOwned(position). A failed tag is a miss. The trial path uses fixed storage, with vector growth only for returned hits.

Keep feed position separate from the encrypted prediction. Confirm each insertion index against the feed before using hashes for spent checks. Scanner::hashes uses hit.index, computes C once and reuses it for N. The benchmark uses known fixture positions. For balance, pass ordered hits, matching hash pairs, checked account-existence pairs and the desired raw mint to balance. Either true flag excludes a note. The helper rejects duplicate positive commitments and sums in u128. Callers must validate the account owner, evidence order and position agreement. MerkleTree::new takes the complete public leaf prefix, path(i) obtains a proof and MerklePath::verify checks a root. When accepting supplied proofs also compare directions against the confirmed index and use an independently trusted root.

The text parser accepts canonical unsigned digits with the wallet's length limits, a u64 amount, canonical Fr blinding, up to ten prediction digits and a valid 32-byte base58 mint. Values outside the typed amount or field range fail explicitly even if a text regex alone would accept them. Binary layouts follow the integration's safe-integer and tree limits. SDK-only permissive numeric spellings are outside this interface.

The small wasm crate uses one session per instance. Copy the signature to memory at buffer(64), call init(), copy the frame bytes to buffer(length), then scan() for the count and finish() for the result byte length. Read at results() before reusing the instance. Refresh views after calls that could grow memory. Negative scan returns mean bad frame/session (-1) or an unreadable authenticated note (-2 minus position). Discard failed batches. Each 149-byte result contains, in order, LE position (4), envelope version (1), LE prediction (8), LE amount (8), LE blinding (32), raw mint (32), LE commitment (32), LE nullifier (32). Convert the nullifier to big-endian for PDA derivation. Only the hybrid uses derive() to import viewing material.

The reusable worker entry point takes a compiled WASM module, the signature and the source of the standalone instance wrapper. Each scan must be followed by finish before the next scan. Close the pool after failures.

```js
import {engine} from './tools/runtime.mjs'
import {workerPool} from './tools/workers.mjs'

const pool = await workerPool(await WebAssembly.compile(wasmBytes), signature, engine.toString())
try {
  const count = await pool.scan(packed)
  const rows = await pool.finish()
  if (rows.length !== count * 149) throw Error('invalid batch')
} finally {
  await pool.close()
}
```

## Timing properties

AES key expansion and rounds avoid key-indexed tables. A Boyar–Peralta Boolean S-box operates on eight bit planes across 16 bytes. ShiftRows and MixColumns use fixed masks, rotations and XOR. A serial native chain of 200,000 blocks measured **375 ns per AES-128 block and 486 ns per AES-256 block** (median of five after warmup, setup excluded, [samples](measurements/aes-ns.txt)). One V2 miss uses one AES block. Most of the payload never needs a counter stream. V1 misses use no AES.

GHASH uses the polynomial expansion in powers of H. Each session stores eleven powers expanded into nibble contributions (88 KiB). Only public lengths and ciphertext nibbles select entries. A rolling secret-dependent accumulator never selects an address. Longer inputs use fixed-step masked multiplication. The signature-derived hashes, HMAC and AES schedules have fixed work for the relevant key lengths. Both tags are compared in full before branching on validity.

This is a source-level design, without a constant-time guarantee for optimized code or JS engines. Authentication success, result count and positions affect execution. Parsing, mint decoding and balance accounting vary with owned data. The field reduction on the hash path uses a mask in this copy. Other field utilities such as inversion and decimal formatting can be variable-time. Worker copies, the hybrid import and linear memory contain sensitive data. There is no guarantee of erasure. Keep the host and workers trusted. The browser reference uses state-indexed AES tables in browserify-aes/aes.js 41–54.

## Reproduce offline

The reference comparison needs the privacycash package and WiSP's own note codec (not in this repository; the Rust tests run from checked-in fixtures). With those, Node 24, Rust with wasm32-unknown-unknown and the installed Chromium build 1243. From this folder run the following.

```sh
export NODE_PATH=/path/to/node_modules   # privacycash 1.2.3, @lightprotocol/hasher.rs 0.2.1, playwright, esbuild
bash tools/run.sh
```

The script runs cargo test offline, builds both release targets, checks the WASM interface, times native AES and runs node tools/measure.mjs followed by node tools/report.mjs. The page loads from a file in an offline browser context. The driver pipes a fresh synthetic signature followed by frames to target/release/bench, which emits one JSON line with timings, memory and packed synthetic results. Keep that harness restricted to fixtures. Use node tools/measure.mjs --quick for the 10k smoke test after building. Use node tools/report.mjs to regenerate summary.json and print the tables from saved samples. Poseidon parameter regeneration uses node tools/params.mjs with the pinned Light package.
