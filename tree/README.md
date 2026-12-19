# wisp_tree

A dependency-free Rust 2024 depth-26 commitment tree for local note lookup and Merkle proofs. The same library runs natively and in WASM. All measurements use public, synthetic field elements. No services, private files or live pool data are needed.

**For a wallet with a small known set of notes, use compact storage with chunked workers.** At one million leaves and 16 watches it owns 36.02 MB including lookup. The chunked Chromium build took 8.24 s with eight workers. Its main linear memory reached 37.62 MB at build time, with another 12.06 MB across workers. Full storage costs 68 MB and makes more sense when the set of notes changes frequently. Snapshot work can use much more memory than the resident tree. See the separate WASM table before choosing a device budget.

**Correctness.** All six fixture sizes matched the JS root. For each layout native and WASM checks compared 95 complete proofs, including all 26 siblings and directions. At a million leaves both reference hosts agreed with the builds at every worker count. Snapshot plus append gave the same roots as independent full rebuilds at 1,001,000 and 1,020,000 leaves.

**Chromium at one million.** With eight workers the standard compact build took 7.81 s against 249.26 s for the JS reference. A compact snapshot loaded in 370 ms. Adding 1,000 or 20,000 leaves took 99 ms or 1.10 s, including watch updates. JS took 4.80 s or 93.82 s with repeated insert. One cached path took 5.76 µs through the WASM interface and 0.64 µs in JS. Looking up the last commitment took 2.93 µs through WASM and 13.28 ms in JS.

## Use from Rust

```rust
use wisp_tree::{Fr, Mode, Tree, matches_root};
let mut tree = Tree::build(Mode::Compact, vec![Fr::ONE, Fr::from_u64(2)], &[0]).unwrap();
tree.append(&[Fr::from_u64(3)], &[2]).unwrap();
let i = tree.index_of(Fr::ONE).unwrap();
let proof = tree.cached_path(i).unwrap();
assert!(proof.verify(Fr::ONE, tree.root()));
let snapshot = tree.save().unwrap();
let loaded = Tree::load(&snapshot).unwrap();
assert!(matches_root(loaded.root(), &[tree.root()])); // local round trip only
```

- Input is the populated prefix in insertion order, at most 67,108,864 entries subject to address space and memory. Parse canonical 32-byte little-endian scalars with `Fr::from_le_bytes`. Convert other external encodings explicitly. Field values are four Montgomery limbs in memory. The copied Poseidon modules and parameter scripts come from the poseidon lane.
- Empty leaves are field zero. Each empty parent is `hash2(z, z)` for the zero one level below. The empty root is `8163447297445169709687354538480474434591144168767135863541048304198280615192`. The reference constructor uses this default at depth 26. Parents hash left then right. Rust `elements` and `indices` correspond to JS `pathElements` and `pathIndices`. Both contain 26 items in ascending level order. Bit j of the zero-based index is direction j, with 1 placing the current node on the right. Verification rejects nonbinary bits. Check that the directions encode the intended index when accepting a proof.
- Supply watches sorted, strictly increasing. Rust append takes **absolute** positions in the new batch. Invalid positions and capacity errors are rejected before mutation. The full tree accepts valid watch inputs and makes every populated position available. `index_of` returns the first equal commitment or `None`. Use `leaf` to read the commitment and `root` to read the cached root.
- For a known sync window call `reserve_append(extra_leaves, extra_watches)` in advance. It may move large buffers. The native measurements include an option to reserve 20,000 leaves and one new watch before either append. An ordinary append asks only for the extra capacity it needs.

## Storage and work

**Lookup** uses one u32 per leaf, stored as a permutation in consecutive runs of at most 65,536 indices. Each run sorts by the complete field representation with original position as a tie breaker. A lower-bound binary search per run visits at most 16 runs for one million leaves. Worst-case work scales as ceil(N / 65536) binary searches, up to 1,024 runs at protocol capacity. There is no scan through the commitment list or reliance on truncated keys. An append re-sorts the old partial run and any new runs, leaving earlier runs intact. Batch small updates to amortize this and vector growth.

**Full** holds the leaf vector and one flat vector for each populated parent level. At height h the row length is ceil(N / 2^h). On append it keeps floor(old_count / 2^h) parents, then rehashes the suffix through the new right edge. Space is about 64 bytes per leaf plus four for the index. A path reads one sibling per level or the corresponding zero.

**Compact** stores 32 bytes per leaf, the four-byte index, zeros, root, a 26-slot frontier, and 26 sibling values plus a position per watch. Shared siblings between watches can be repeated. A set bit h of the count identifies a completed subtree of width 2^h on the frontier. A left-first traversal of the changed range takes wholly old left children from that frontier and wholly empty right children from the zeros. It updates the frontier as each split returns and assigns the opposite child's value to the watches on each side. Updates touch no completed subtree internally. For k positive the work at height h is exactly ceil((old_count + k) / 2^h) − floor(old_count / 2^h) hashes. Across the tree that is fewer than k + 52 hashes, plus O(26 W) watch handling for W watches. Neither extracting cached paths nor updating them requires additional hashes. The compact lookup for a cached path scans only the small watch list.

**Late discovery.** `cached_path` returns `None` for an unwatched compact leaf. `path` can answer any occupied index and does one O(N) traversal with bounded stack for a cold compact request. `watch` pays that cost once and caches the result. Installing one late watch at index 500,000 in a million-leaf compact tree took 17.66 s on one native thread and added 840 bytes. The resulting proof still verified after another 1,000 leaves. For many late watches, rebuild once with the union. These modes retain all leaves so the lookup and late recovery stay local. With a permanently fixed watch set one could discard every completed subtree's raw leaves except watched commitments and required sibling values, keeping the frontier, count, root and proof records. Even a one-leaf frontier subtree must keep its field value. Dropping leaves also eliminates the exact general lookup backed by them. A subsequently discovered note then requires replaying the missing commitments or sourcing and checking the missing witness. This pruning variant is not implemented or measured.

**Parallel builds.** Native full builds split each sufficiently large parent row into disjoint slices for scoped threads. Rows under 256 parents finish serially. Native compact builds and both WASM layouts use aligned 4,096-leaf blocks. A short last block uses level-specific padding. For full storage each worker returns occupied lower rows including the block root. For compact storage it returns a root, the lower 12 frontier slots for the partial block and 12 siblings per local watch. The main instance assembles in block order, computes levels 13 through 26 and builds the lookup. Worker output is trusted local intermediate state. The default worker pool sends contiguous groups of blocks by transferable ArrayBuffer. The chunked variant dispatches one block per available worker and feeds the main copy in bounded writes. Each worker owns a WASM instance. Neither variant needs SharedArrayBuffer or cross-origin isolation.

## Integrity at the wallet boundary

1. Identify the correct deployed program, cluster and mint. Read the program-owned Merkle tree account at a trusted finalized Solana slot. Check the PDA, owner, account discriminator and layout version. In privacycash 1.2.3 the SOL account seed is `merkle_tree`. SPL adds the mint public key bytes. See `dist/deposit.js` in `checkDepositLimit` and `dist/depositSPL.js` for the PDA and next-index / root-index reads. Decode the valid root history entries and current cursor using the deployed program's account layout. Exclude unused entries. No service is contacted here.
2. Check the ordered, gap-free prefix, exact count, canonical values and any pool-specific restrictions. For current state compare next index and **current** root at the same slot. For a proof using an older prefix, call `matches_root(computed, valid_history)` on canonical field values and confirm the prefix belongs to that pool. An accepted historical root alone cannot establish freshness. In particular a padded zero and an explicit zero have identical leaf hashes, so check the count separately.
3. Verify each proposed path against the accepted root, expected commitment and index before use. Recheck history near submission if the window may have moved. A mismatch can indicate missing, reordered, corrupt or fabricated leaves, a wrong pool or encoding, stale history or a fork. Stop using the tree for proofs, recheck the slot and pool, then resync from a trusted checkpoint or rebuild. An old root that has aged out needs refresh.
4. Treat a snapshot as local cached state. Protect it against tampering and disclosure, since watch indices reveal wallet activity. A checksum and header root cannot authenticate arbitrary stored lower nodes. For untrusted snapshots rebuild from the leaves and compare with chain state. For a trusted restore still recheck the accepted root and every proof used.

## Snapshot v1

All integers and canonical 32-byte fields are little endian. The byte offsets are fixed.

| Offset | Length | Value |
|---:|---:|---|
| 0 | 4 | ASCII WISP |
| 4 | 4 | Version 1, depth 26, layout 0 full or 1 compact, reserved 0 |
| 8 | 4 | u32 leaf count N |
| 12 | 4 | u32 watch count W, zero for full |
| 16 | 32 | Root |
| 48 | 32 N | Occupied leaves in insertion order |
| 48 + 32 N | variable | Layout payload |
| Last 8 | 8 | FNV-1a-64 of all preceding bytes |

Full payload is occupied rows 1 through 25 in ascending height, left to right. The root is checked by hashing the top pair, using a zero when needed. Compact payload contains 26 frontier fields in ascending height, inactive slots zeroed, followed by W records in increasing order, each a u32 position then 26 siblings. Directions derive from position. The loader folds the frontier back to the root and verifies each watched proof. At exactly 2^26 leaves the completed tree has no lower frontier, so the compact header is the sole stored root, additionally checked through any watches. Both loaders check version, mode, count, length, checksum and field canonicality. The lookup permutation is rebuilt from the leaves. Save and load are in-memory serialization timings and exclude disk or IndexedDB.

## Measurements

AMD Ryzen 9 5950X, 16 cores / 32 logical CPUs, Linux, rustc 1.98.1, Node v24.24.0 and offline Playwright Chromium 153.0.8010.12. MB is decimal. Single observations on a shared host with overlapping jobs, including reference and new runs. Load varied between observations, so small timing differences have limited significance. No handset was measured.

- Leaf i is (i + 1) × (2^224 + 1), prepared before timing as a field, packed bytes or decimal text. Native single-thread builds consume the prepared vector. WASM includes input copying, decoding, dispatch, merge, lookup, obtaining the root and initiating worker shutdown. Compilation and pool startup are excluded. The WASM 1 column uses one worker. JS uses the installed MerkleTree and hasher.rs directly. JS timing includes its zeros and root. The JS reference has no worker pool.
- Tree bytes are the Rust object plus owned vector capacities, excluding allocator metadata, stack, executable and caller input. JS heap is the difference after explicit garbage collection, including the prepared strings. This is a runtime estimate with a different accounting boundary. WASM linear memory is measured separately from memory.buffer.byteLength after build, summed across workers before termination, and for the main instance after the save, two restores and appends. JS buffers, runtime overhead and process RSS are outside those figures. The synthetic host retains 32 × (N + 20,000) input bytes. Snapshot copies, growth and allocator reuse can raise the high-water mark. Linear memory stays allocated until the instance is released.
- Queries use 10,000 path extractions and 10,000 last-leaf lookups, reported as means per call. JS lookup uses 20 repetitions. JS paths use sampled indices and return references to decimal strings. Rust and WASM cycle 16 evenly spaced indices including both ends. WASM copies a canonical 858-byte path to the host. Verification runs separately. Full and compact query, persistence and sync rows use the native serial or WASM eight-worker build. Sync itself runs on one thread.
- Each append starts from the same restored snapshot. The 16 old watches and one new final watch are checked after each append. JS times consecutive insert calls, recording the first 1,000 and the cumulative 20,000. At 100k it also times bulkInsert on a separate copy. Dashes denote unmeasured operations. Native allocation counters cover only append. A separate instrumented WASM run counts the entire adapter append, including exchange buffer resizing, decoding the batch and watches, and returning the root. It excludes JS allocations. Requested bytes count the entire new allocation size at each realloc, even if in place. Net growth is the change in tree capacity. Headroom for a reserved 20k batch and one watch adds 1,360,000 bytes full or 720,840 compact.
- The reference reached one million leaves. Even at 100k, rebuilding on the main thread blocks interaction for seconds. At one million its Node build exceeded three minutes, lookup scanned the leaf list, and 20k insertions took over two minutes. The measured limit here is latency and memory pressure. No crash threshold is claimed. Reading a path from an already built JS tree is cheap.

<!-- tables -->
### Retained memory and persistence

| Host, layout, N | Tree MB | Snapshot MB | Save ms | Load ms |
|---|---:|---:|---:|---:|
| native full 100k | 6.803 | 6.401 | 15.10 | 35.27 |
| native compact 100k | 3.615 | 3.214 | 7.79 | 28.03 |
| native full 1M | 68.003 | 64.000 | 144.76 | 324.45 |
| native compact 1M | 36.015 | 32.014 | 75.22 | 227.80 |
| node compact 100k | 3.615 | 3.214 | 18.27 | 45.08 |
| node full 100k | 6.803 | 6.401 | 38.72 | 50.46 |
| node compact 1M | 36.015 | 32.014 | 190.16 | 362.80 |
| node full 1M | 68.003 | 64.000 | 423.07 | 566.89 |
| chromium compact 100k | 3.615 | 3.214 | 22.50 | 58.70 |
| chromium full 100k | 6.803 | 6.401 | 52.90 | 61.20 |
| chromium compact 1M | 36.015 | 32.014 | 196.90 | 369.70 |
| chromium full 1M | 68.003 | 64.000 | 437.90 | 877.90 |

### Build time in seconds

| Host, layout, N | JS | 1 | 2 | 4 | 8 | 8 startup ms |
|---|---:|---:|---:|---:|---:|---:|
| native full 100k | — | 1.829 | 0.956 | 0.512 | 0.479 | — |
| native compact 100k | — | 1.744 | 0.911 | 0.511 | 0.344 | — |
| native full 1M | — | 16.897 | 8.511 | 4.537 | 2.768 | — |
| native compact 1M | — | 16.751 | 8.929 | 5.047 | 3.201 | — |
| node compact 100k | 17.565 | 5.000 | 2.514 | 1.424 | 0.880 | 74.42 |
| node full 100k | 17.565 | 4.748 | 2.556 | 1.358 | 0.842 | 46.19 |
| node compact 1M | 212.982 | 52.668 | 26.912 | 13.705 | 7.753 | 69.73 |
| node full 1M | 212.982 | 50.142 | 28.238 | 15.390 | 10.149 | 93.36 |
| chromium compact 100k | 23.788 | 5.236 | 2.675 | 1.464 | 0.899 | 27.40 |
| chromium full 100k | 23.788 | 5.107 | 2.568 | 1.506 | 1.293 | 22.20 |
| chromium compact 1M | 249.259 | 47.797 | 24.452 | 14.054 | 7.811 | 22.80 |
| chromium full 1M | 249.259 | 51.593 | 27.610 | 14.675 | 8.288 | 61.00 |

### WASM linear memory with eight workers

| Host, layout, N | Build s | Main MB | Workers MB | Main after sync MB |
|---|---:|---:|---:|---:|
| node compact 100k | 0.880 | 8.061 | 16.253 | 15.204 |
| node full 100k | 0.842 | 17.564 | 18.940 | 23.986 |
| node compact 1M | 7.753 | 69.272 | 73.925 | 134.021 |
| node full 1M | 10.149 | 165.151 | 76.546 | 229.179 |
| chromium compact 100k | 0.899 | 8.061 | 16.253 | 15.204 |
| chromium full 100k | 1.293 | 17.564 | 18.940 | 23.986 |
| chromium compact 1M | 7.811 | 69.272 | 73.925 | 134.021 |
| chromium full 1M | 8.288 | 165.151 | 76.546 | 229.179 |
| node compact 100k chunked | 1.093 | 5.177 | 12.059 | 15.598 |
| chromium compact 100k chunked | 0.893 | 5.177 | 12.059 | 15.598 |
| node compact 1M chunked | 8.681 | 37.618 | 12.059 | 134.414 |
| chromium compact 1M chunked | 8.243 | 37.618 | 12.059 | 134.414 |

### JS reference

| Host, N | Heap MB | Build s | Path µs | Lookup µs | 1k bulk s | 1k insert s | 20k insert s |
|---|---:|---:|---:|---:|---:|---:|---:|
| node JS 100k | 23.168 | 17.565 | 0.568 | 455.90 | 19.350 | 5.180 | — |
| node JS 1M | 236.088 | 212.982 | 0.376 | 16253.41 | — | 6.739 | 130.125 |
| chromium JS 100k | 20.232 | 23.788 | 0.570 | 1195.00 | 24.227 | 6.639 | — |
| chromium JS 1M | 194.883 | 249.259 | 0.640 | 13275.00 | — | 4.800 | 93.818 |

### Queries and incremental sync

| Host, layout, N | Path µs | Lookup µs | +1k ms | +20k ms | +1k bytes | +20k bytes |
|---|---:|---:|---:|---:|---:|---:|
| native full 100k | 0.100 | 0.071 | 18.45 | 353.95 | 68064 | 1359936 |
| native compact 100k | 0.048 | 0.066 | 22.84 | 362.96 | 36840 | 720840 |
| native full 1M | 0.115 | 0.576 | 21.70 | 347.14 | 68032 | 1360000 |
| native compact 1M | 0.044 | 0.547 | 21.22 | 344.09 | 36840 | 720840 |
| node compact 100k | 4.310 | 0.460 | 57.33 | 917.44 | 36840 | 720840 |
| node full 100k | 4.847 | 0.698 | 45.19 | 953.99 | 68064 | 1359936 |
| node compact 1M | 4.639 | 2.717 | 79.61 | 1049.77 | 36840 | 720840 |
| node full 1M | 5.913 | 3.606 | 66.58 | 998.89 | 68032 | 1360000 |
| chromium compact 100k | 6.140 | 0.600 | 62.80 | 952.10 | 36840 | 720840 |
| chromium full 100k | 6.350 | 1.430 | 74.20 | 1272.10 | 68064 | 1359936 |
| chromium compact 1M | 5.760 | 2.930 | 99.00 | 1104.20 | 36840 | 720840 |
| chromium full 1M | 6.590 | 2.830 | 91.10 | 1105.60 | 68032 | 1360000 |

### Native allocations from one million leaves

| Layout | Batch | alloc | realloc | Total requested bytes | Reserve ms | Reserved append ms | Calls in reserved append |
|---|---:|---:|---:|---:|---:|---:|---:|
| full | 1000 | 0 | 12 | 68036864 | 1.17 | 20.02 | 0 |
| full | 20000 | 0 | 17 | 69359232 | 0.66 | 303.78 | 0 |
| compact | 1000 | 0 | 3 | 36050280 | 0.68 | 21.21 | 0 |
| compact | 20000 | 0 | 3 | 36734280 | 0.48 | 369.80 | 0 |

### WASM allocations from one million leaves

| Host and layout | Batch | alloc | realloc | Total requested bytes |
|---|---:|---:|---:|---:|
| node compact | 1000 | 3 | 4 | 36114320 |
| node compact | 20000 | 3 | 4 | 38014320 |
| node full | 1000 | 3 | 13 | 68100904 |
| node full | 20000 | 3 | 18 | 70639272 |
| chromium compact | 1000 | 3 | 4 | 36114320 |
| chromium compact | 20000 | 3 | 4 | 38014320 |
| chromium full | 1000 | 3 | 13 | 68100904 |
| chromium full | 20000 | 3 | 18 | 70639272 |

<!-- end tables -->

## Reproduce offline

Use the installed Rust wasm32-unknown-unknown target, Node 24 and the reference packages. Set NODE_PATH to the integration node_modules directory containing privacycash 1.2.3, @lightprotocol/hasher.rs 0.2.1, playwright, esbuild, buffer and node-stdlib-browser. Set CHROME if the Chromium binary is outside Playwright's chromium-1243 cache. All commands run from this folder. The JS measurement scripts append one JSON line per case. Start fresh as shown below to replace the raw measurements.

```sh
# Optional table and reference fixture refresh
node tools/params.mjs
node --expose-gc tools/js.mjs vectors

cargo test --offline -- --test-threads=1
cargo build --offline --manifest-path wasm/Cargo.toml --release --target wasm32-unknown-unknown
node tools/check-wasm.mjs
bash tools/native.sh > measurements/native.jsonl
: > measurements/js.jsonl
: > measurements/wasm.jsonl
: > measurements/chunked.jsonl
for host in node chromium; do
  node --expose-gc tools/js.mjs "$host"
  node tools/wasm.mjs "$host"
  for n in 100000 1000000; do
    node tools/wasm.mjs "$host" "$n" 8 chunked
  done
done
cargo build --offline --manifest-path wasm/Cargo.toml --release --features measure-alloc --target-dir wasm/target/meter --target wasm32-unknown-unknown
: > measurements/meter.jsonl
for host in node chromium; do
  WASM_FILE=wasm/target/meter/wasm32-unknown-unknown/release/wisp_tree_wasm.wasm node tools/wasm.mjs "$host" 1000000 8
done
node tools/report.mjs
```

`target/release/bench 1000000 1 compact` prints one JSON line. Arguments are leaf count, thread count and layout. Optional fourth argument `reserve` measures preallocation. The report checks roots across implementations and against independent full builds after sync, writes [summary.json](measurements/summary.json), and refreshes the tables. Raw logs also include early 4,097-leaf smoke runs excluded from the tables. Summary `today` is the corresponding JS operation on the same host, null for native or unavailable comparisons. No timings are extrapolated.

## WASM interface

`tools/pool.mjs` exports the instance wrapper and pool. Supply a compiled WebAssembly.Module and either browser Worker or Node worker_threads.Worker. Use a Uint8Array of canonical leaves. The following runs inside an ES module.

```js
import {engine, pool, workerMain} from './tools/pool.mjs'
const main = engine(module)
const workers = await pool(module, 4, Worker, engine, workerMain)
try {
  const {root} = await workers.chunked(main, leaves, watched)
  // Compare root with the trusted pool state before using proofs.
} finally {
  workers.close()
}
```

`main.enter(0, compact, leaves, watched)` builds directly. `enter(3, compact, batch, relativeWatches)` appends and returns the new root. In this adapter watches are relative to the supplied input. The wrapper converts batch offsets to absolute positions. `main.call(14, 0, extra, newWatches)` reserves headroom. For raw operations borrow `main.view(length)` only between calls. Reacquire it after any possible memory growth. `call(6, 0, index)` writes 26 fields and 26 direction bytes, returning 858. `call(8, 0, index)` checks those bytes against the local leaf and root. Install a late watch with operation 10. Write one field for lookup 7, which returns index plus one. Operation 4 writes a snapshot and returns its length. Write a snapshot before calling 5 to restore. Operation 9 releases tree and exchange buffers. Raw `api.run` returns zero on failure or missing lookup and `call` converts that to an exception. See [check-wasm.mjs](tools/check-wasm.mjs) for tests.
