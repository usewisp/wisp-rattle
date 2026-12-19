# Browser Groth16 performance on circuit2

The default build took **866 ms at four workers** in headless Chromium, down from 1,018 ms in the copied prover, a 1.18× speedup. Peak renderer RSS dropped from 423 to 387 MiB. The best result without isolation for eight workers was 469 ms. **The next 2× was not reached.** The fastest four-worker result used isolated transport, at 744 ms and 355 MiB.

Use the ordinary pool for throughput at eight workers. For one or two workers, the optional GLV build gave the lowest times in this sweep. Use `small: true` when keeping multiple copies of the query points would be a problem. Neither setting builds shifted point tables by default. Their one-time cost was substantial and the proof savings were inconsistent.

## Measurements

Each cell gives median proof milliseconds / peak MiB. These are fresh runs of the supplied code on this machine. The 2,383 ms value in the prior lane README came from Node. This comparison runs the old and new WASM and snarkjs in Chromium. The browser table includes all renderer overhead visible to Linux during the run.

| Workers | snarkjs 0.7.6 | Previous WASM | Default | Small | Default isolated |
|---:|---:|---:|---:|---:|---:|
| 1 | 7153 / 394 | 3413 / 195 | 2904 / 200 | 2742 / 202 | 2458 / 196 |
| 2 | 3771 / 505 | 1870 / 291 | 1698 / 280 | 1593 / 278 | 1470 / 280 |
| 4 | 2429 / 711 | 1018 / 423 | 866 / 387 | 992 / 353 | 744 / 355 |
| 8 | 1728 / 998 | 687 / 687 | 469 / 629 | 696 / 504 | 430 / 490 |

The isolated one-worker case has no inter-worker traffic. Its difference from the ordinary case illustrates timing variability. Do not attribute all the difference between columns to the transport. CPU load varied considerably on this shared host, including during the shifted-table runs. Some shift trials overlapped compilation and correctness checks. Treat small gaps as inconclusive.

| Native threads | Median ms | Peak process MiB |
|---:|---:|---:|
| 1 | 1200.9 | 48.6 |
| 2 | 593.2 | 50.2 |
| 4 | 293.9 | 53.4 |
| 8 | 195.5 | 60.1 |

**Phone budget.** At four workers the summed WASM linear memories were 157.56 MiB default and 88.81 MiB small. The small configuration at 1, 2 and 8 workers used 35, 57.63 and 135.81 MiB respectively. These numbers exclude JS, original inputs and browser overhead. For a phone I would start at one small worker with no extra point tables, then test two if the device has room. No measured configuration meets a 150 MiB **total renderer** cap here. No phone was tested.

### Protocol

- AMD Ryzen 9 5950X, 16 physical cores, 32 logical CPUs, Linux, rustc 1.98.1, Node 24.24.0 and Chromium 153.0.8010.12. Stable wasm32-unknown-unknown, release LTO, one codegen unit.
- One offline disposable deposit witness from circuit2.wasm, 33,862 variables, 65,536 domain points and 32,474 sparse coefficients. Each config has its own browser process, one warm-up and three timed random proofs. The harness fulfills requests from local files through Playwright routing. The page sets hardwareConcurrency and checks the snarkjs pool size.
- Timers start at the proof call with in-memory zkey and WTNS bytes available and end when a proof returns. Compilation and initial pool setup are separate. Default and small retain parsed keys. The previous pool reparses per proof. The raw JSON reports parse times and warm-up. snarkjs includes its internal key handling. WASM includes witness staging, worker communication, blinding and JSON output. Witness generation, file fetch, verification and writing results are outside the stopwatch.
- Peak memory is the largest renderer VmHWM from /proc for that fresh browser, including startup, staging and warm-up. Workers run in the page renderer. The browser process, other processes and Node are excluded. The native binary measures its own VmHWM and times five proofs after one warm-up, excluding parsing and formatting.
- [summary.json](measurements/summary.json) records additional **fixed-base** table MiB across the pool. Zero means no extra shifted points, null means unmeasured in snarkjs. The original query arrays, temporary buckets and NTT twiddles count toward real peak memory. The per-configuration JSON files include the raw samples and each worker's linear memory.
- For each browser prover configuration the warm-up checks the exact proof and public-signal JSON bytes against snarkjs with fixed r = 123456789 and s = −987654321 in Fr. snarkjs verifies the last randomized proof per configuration. Both inputs and blinders for this byte oracle are test-only. The native differential covers 1 through 8 threads, and the original Node worker protocol covers 1, 2, 4 and 8.

## Profile before changes

[First run](measurements/first-profile.json) identified H as the largest query. A [second profile](measurements/profile.json) separated the affine point arithmetic from the bucket bookkeeping. Median milliseconds by stage in that second run follow. These are separate instrumented single-instance runs. The phase harness reconstructs query descriptors at each MSM boundary and at finish, so the sum differs from an ordinary proof.

| Stage | ms | Signed windows |
|---|---:|---:|
| A | 370.6 | 24 |
| B1 | 266.3 | 24 |
| B2 | 671.2 | 24 |
| C | 705.9 | 22 |
| H | 1251.2 | 20 |
| Inverse, twist and forward NTTs for A, B, C | 142.5 + 139.1 + 133.3 | |
| Sparse evaluations, H arithmetic, combine and blind | 12.2 + 12.7 + 8.5 | |

Chromium CPU sampling at 150 µs requested intervals over the five MSM stages gave 16,767 leaf samples. Montgomery multiplication including squaring accounted for 11,937 (71.2%), other point and extension-field work 1,885 (11.2%), bucket setup, indexing and traversal 2,846 (17.0%), visible allocator frames 4 (0.02%) and other work 95 (0.6%). The sampling build prevents inlining at key boundaries. These are exclusive sample shares, with the point row excluding Montgomery work. Inlined initialization and copies can appear under bucket handling. The allocator count alone does not measure all memory traffic.

## Fixed bases

The initial browser sweep used the original 32-bit arithmetic and one instance. Each extra plane stores the same points shifted by a power of two. H uses width 13, with 130-bit spacing for two planes and 65 for four. The entire 256-bit signed digit stream is recoded before grouping by window position, preserving carries at the boundaries. Batch affine doubling uses one inversion per block. A proof reuses the points and folds fewer window sums, but still processes roughly the same number of nonzero digits. Larger arrays add memory traffic.

| Layout | Extra MiB | Build ms | Reload ms | Proof ms |
|---|---:|---:|---:|---:|
| 1, original points | 0 | — | — | 3278 |
| 2, H twice | 4 | 6242 | 16.7 | 3258 |
| 4, H four times | 12 | 9062 | 29.6 | 3307 |
| 12, H and B2 twice | 8.13 | 9311 | 21.5 | 3555 |
| 22, all five twice | 14.33 | 15633 | 43.6 | 3661 |

Reload is an immediate read of a just-written origin-private file, including copy into WASM and decoding, with a freshly parsed original key. OS cache hits are likely. Disk caching avoids seconds of recomputation for anyone opting into these tables. The default avoids both costs. The raw extra coordinates carry no metadata. Only load trusted bytes tied to the exact zkey, layout and format version.

The following runs enable layout 2 in the new build. Each worker builds and retains its own shifted H array. SAB shares source data, WTNS and H scalar transport on cross-origin isolated pages. Each WASM instance still owns all parsed points and its own allocator.

| Workers | Table MiB total | Ordinary ms / MiB | Isolated ms / MiB |
|---:|---:|---:|---:|
| 1 | 4 | 2571 / 204 | 3092 / 200 |
| 2 | 8 | 1599 / 287 | 1381 / 294 |
| 4 | 16 | 834 / 402 | 828 / 370 |
| 8 | 32 | 526 / 639 | 429 / 503 |

## Arithmetic and GLV

[Interleaved measurements](measurements/ablation-1.json) used the same Chromium page, one fresh instance per variant per round, a warm-up sweep and three further sweeps in alternating order. Each field column is median ns per operation over a dependent chain of 500,000 operations. Proof timing is a complete fixed-blinder computation after parsing. All outputs matched the oracle. These trials use a single instance in the page, separate from the worker matrix.

| Variant | Fq mul | Fq square | Fr mul | Proof ms |
|---|---:|---:|---:|---:|
| 32-bit control | 64.6 | 73.8 | 69.2 | 2829.0 |
| 30-bit | 48.4 | 42.6 | 52.6 | 2292.3 |
| 29-bit | 50.2 | 38.2 | 47.8 | 2250.8 |
| 30-bit plus special square | 49.6 | 41.0 | 51.8 | 2276.6 |
| 32-bit plus lazy differences | 76.8 | 60.8 | 56.4 | 2889.0 |
| 32-bit plus mixed shortcut | 73.4 | 72.2 | 66.8 | 2992.7 |
| 29-bit plus fused plan | 51.2 | 41.2 | 48.6 | 2308.2 |
| 29-bit plus fused plan and GLV | 49.4 | 37.6 | 51.0 | 2137.9 |

29-bit cut proof time by 20% against the control. The specialized square moved the 30-bit proof by less than 1%. The lazy and mixed changes only affect point formulas, so changes in their pure field timings illustrate measurement noise. Building the fused plan on every call added 57 ms in this comparison. The pool builds it only at key load in the default path. GLV cut another 170 ms relative to the on-demand plan but expands temporary point and scalar storage.

The default uses nine unsaturated 29-bit digits in WASM. The last cancellation digit is short so the Montgomery radix stays 2^256. [tools/limbs.py](tools/limbs.py) checks the maximum column carry with integer arithmetic and emits the straight-line Rust source. Native retains four 64-bit limbs with u128 intermediates. The experimental square collects off-diagonal products once. The lazy variant feeds a difference x+p−y directly into the next product. The mixed variant specializes Jacobian Z = 1. Stable Rust rejected the portable SIMD probe with [E0658](measurements/simd.txt). No explicit SIMD or architecture intrinsics were added.

The G1 GLV experiment uses two signed 127-bit magnitudes. The code rounds high products with 320-bit reciprocal scaling, applies the matching cube root to x and negates y for negative components. [tools/glv.py](tools/glv.py) reproduces the constants. [tests/glv.rs](tests/glv.rs) covers zero, ±1, −2, powers of two, their neighbors and negatives and 4,096 pseudorandom scalars. It compares against plain Pippenger and individual point scaling. Halving scalar length also increases the number of points. The GLV feature is an opt-in experiment for single instances and scalar shards and uses temporary expanded vectors.

With `bash tools/build_wasm.sh --features glv` and `small: true`, workers use GLV on each G1 shard and plain Pippenger on B2. This also selects GLV at one worker. Shifted tables and the multiworker window queue use the standard path. GLV improved every measured shard count, though the machine was less busy for this later sweep. Its one-worker linear memory increased from 35 to 43.69 MiB. The default remains the smaller one-worker build.

| Workers | Small plus GLV ms | Peak renderer MiB | Sum of WASM memories MiB |
|---:|---:|---:|---:|
| 1 | 2105.2 | 200.6 | 43.69 |
| 2 | 1215.2 | 281.6 | 59.94 |
| 4 | 815.5 | 356.8 | 90.88 |
| 8 | 576.5 | 511.0 | 135.13 |

## Transforms and scheduling

Inverse decimation in frequency emits bit-reversed coefficients. The forward decimation-in-time transform consumes that order directly. Folding the coset shift into the inverse twiddles removes a separate twist pass. Early sparse butterflies skip arithmetic on zero pairs. A plan holds two stage-ordered arrays, 4 MiB total on circuit2, shared by all three transforms within one instance and by native threads. The default pool caches one per transform worker, at most three. The small pool uses the original per-transform routine in multiworker mode and rebuilds the plan per proof with one worker.

The default pool starts B2, C, A and B1 window jobs as workers become available. H gets priority after its three cosets arrive. Window records are reassembled in scalar order. Small mode partitions the original point sections before sending them to workers. Each computes five partial sums for its own contiguous scalar ranges. Worker zero adds the partials and blinds once. Repeating bucket reductions per shard costs time, most visibly at eight workers.

The optional split build distributes the two halves of each transform after one outer inverse layer and rejoins them for the last forward layer. At four workers it measured 771 ms / 471 MiB and at eight 522 ms / 668 MiB. The eight-worker median time to H readiness fell from 141 ms to 107 ms, but extra transfers and synchronization delayed other jobs. The normal queue keeps full transforms on separate workers.

## Run

From this folder, with the Node packages (snarkjs 0.7.6, ffjavascript, playwright) on NODE_PATH and the stable WASM target installed, run the following commands. They use only disposable local test data. The full run rewrites the measurement files.

```sh
mkdir -p run measurements
node tools/make_witness.mjs circuit2.wasm run/test.wtns
bash tools/check.sh
node tools/lab.mjs matrix default 4 3
node tools/verify_matrix.mjs circuit2.zkey run/default-4
# Complete profile, tests, browser matrix, ablations and summary
bash tools/record.sh
```

For a browser serve the release file from `wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm` and the pool.mjs and prover.mjs modules in e2e/browser. Use a fresh pool per circuit and serialize calls. The API returns UTF-8 JSON bytes. Cross-origin isolation is optional.

```js
import {pool} from './e2e/browser/pool.mjs';
const module = await WebAssembly.compileStreaming(fetch('./wisp_wasm.wasm'));
const run = await pool(module, zkeyBytes, 4, {
  small: false, shared: crossOriginIsolated
});
try {
  const {proof, publicSignals} = await run({}, witnessBytes);
} finally {
  run.close();
}
```

The library is deterministic. Callers of the Rust API must supply fresh independent uniform r and s for every proof. The browser pool samples them by rejection with Web Crypto. Use trusted setup data and a satisfying witness. The arithmetic and bucket accesses are variable-time. The host, worker messages and optional caches are trusted. The prover does not authenticate keys, check subgroup membership or validate circuit satisfaction. Native thread orchestration lives in the binaries so the library stays single-threaded.
