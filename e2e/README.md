# Circuit2 from button press to chain bytes

The final four-worker median fell from **2,214.4 to 1,027.3 ms cold** and **2,169.7 to 825.8 ms warm**. At browser defaults it fell from **1,751.3 to 877.1 ms cold** and **1,625.4 to 521.5 ms warm**. All 48 proofs in that comparison verified with snarkjs after decoding the chain bytes. Both paths produced the same binary witness for the same inputs.

## Final comparison

Each cell is **wallet / new** in milliseconds. The default worker counts were **32 / 8**, following the browser and the race harness. The four-worker comparison gives both sides the same worker budget.

| Stage | 4 cold | 4 warm | Default cold | Default warm |
|---|---:|---:|---:|---:|
| Circuit fetch and read | 25.2 / 53.8 | 20.5 / 0.0 | 25.2 / 75.9 | 22.0 / 0.0 |
| Circuit calculator setup | 7.4 / 44.3 | 17.3 / 0.0 | 8.0 / 41.3 | 7.8 / 0.0 |
| Witness work after setup | 74.0 / 70.6 | 32.0 / 20.4 | 76.3 / 68.7 | 67.3 / 21.3 |
| **Witness including setup, excluding fetch** | **81.1 / 113.3** | **48.4 / 20.4** | **84.5 / 109.6** | **71.6 / 21.3** |
| Key fetch and read | 104.9 / 102.7 | 96.2 / 0.0 | 98.0 / 121.4 | 109.0 / 0.0 |
| Other startup on key path | 0.0 / 12.2 | 0.0 / 0.0 | 0.0 / 12.7 | 0.0 / 0.0 |
| Parsing and worker staging | 112.7 / 93.5 | 11.7 / 6.1 | 193.9 / 140.8 | 13.5 / 10.0 |
| **Key ready including fetch** | **221.9 / 196.5** | **108.6 / 0.0** | **291.3 / 265.9** | **125.4 / 0.0** |
| Combined setup and witness | 325.3 / 208.7 | 175.9 / 26.6 | 396.9 / 277.6 | 238.9 / 32.0 |
| Proving | 1,888.8 / 826.0 | 1,989.4 / 800.8 | 1,355.0 / 599.0 | 1,421.4 / 486.0 |
| Wallet serialization | 0.3 / 0.4 | 0.1 / 0.2 | 0.4 / 0.5 | 0.2 / 0.2 |
| **Total** | **2,214.4 / 1,027.3** | **2,169.7 / 825.8** | **1,751.3 / 877.1** | **1,625.4 / 521.5** |

Read the last four rows for the elapsed breakdown. The earlier rows include overlapping measurements and subtotals. Each median comes from five individual samples. Adding independent medians can give a different answer from the median total.

- **Wallet.** The server uses the installed privacycash 1.2.3 function bodies and ffjavascript utilities. The timed call stringifies inputs and calls snarkjs 0.7.6 `groth16.fullProve` with the two URLs and the wallet's three undefined optional arguments. After the witness, snarkjs fetches the entire zkey into memory. Its key time sums the fetch, section directory, header and curve setup, and reads of sections 4–9 interleaved with proving. There is no single ready instant for this path. Header time alone was 101.0 / 182.2 ms cold and 0.1 / 0.2 ms warm at four / default workers. Proving is the remaining time through returned proof JSON, including input conversions and WTNS parsing.
- **New.** Circuit, prover module and compact key load concurrently. Circuit setup and fetching took longer on this busy cold path. The key ready interval runs from startup through digest checks and all workers acknowledging their parsed tables. Other startup is the portion outside key fetch and worker loading, including waiting for concurrent setup. Parsing includes the cold worker load (81.6 / 130.5 ms at four / default) and the per-call witness copy and parse (10.9 / 10.7 ms cold, 6.1 / 10.0 ms warm). The circuit runs while workers load the key. Proving includes fresh Web Crypto rejection-sampled blinders, worker messages, computation and proof JSON decoding.
- **Both.** Serialization runs the wallet's uncompressed `parseProofToBytesArray` and `parseToBytesArray`. Time stops with chain bytes in hand. Verification, witness digest comparison and preparation of the disposable deposit input are outside the timer. Application JS and the manifest are loaded before the button. The worker scripts and prover WASM are loaded inside the new call. There is no transaction submission.

## What determined the work

The initial measurement used [the original race scheduling approach](../race/race.js), snarkjs witness calculation and the original WASM zkey reader. It stages the key once per page and passes a newly calculated WTNS on each proof. This table was collected before the optimizations. Times are again wallet / new in ms.

| Initial stage | 4 cold | 4 warm | Default cold | Default warm |
|---|---:|---:|---:|---:|
| Circuit read | 23.0 / 24.0 | 17.6 / 17.3 | 23.3 / 24.3 | 17.2 / 15.8 |
| Calculator setup | 7.4 / 6.6 | 14.8 / 6.9 | 6.6 / 7.1 | 7.0 / 4.4 |
| Witness after setup | 68.0 / 67.5 | 31.2 / 33.9 | 75.7 / 76.0 | 63.1 / 32.7 |
| Key read | 82.4 / 88.8 | 82.6 / 0.0 | 89.0 / 97.8 | 94.0 / 0.0 |
| Prover setup and key staging | 0.0 / 92.5 | 0.0 / 0.0 | 0.0 / 178.5 | 0.0 / 0.0 |
| Parsing | 108.6 / 38.2 | 10.9 / 15.2 | 172.2 / 46.4 | 10.3 / 25.1 |
| Proving | 1,793.3 / 1,004.9 | 1,726.9 / 727.0 | 1,195.9 / 679.3 | 1,160.1 / 531.6 |
| Serialization | 0.3 / 0.5 | 0.1 / 0.1 | 0.4 / 0.6 | 0.1 / 0.2 |
| **Total** | **2,065.3 / 1,318.6** | **1,878.3 / 798.7** | **1,545.4 / 1,121.5** | **1,375.4 / 608.6** |

1. Proving dominated. The new queue starts B2, C, A and B1 windows while three workers transform the evaluations. It prioritizes H once ready, sends H at most once to each participating worker and restores the original window order for finalization.
2. Cold key startup and repeated parsing were visible. A single immutable Blob fans out the compact file. Each worker keeps its decoded tables and accepts a fresh WTNS for each call. The independent source and verification-key checks, bitmap format, dictionary and limits are in [FORMAT.md](FORMAT.md).
3. The new calculator reuses the compiled Circom 2 module and instance, calls `init(1)` on every input and reads each witness value as eight words from shared circuit memory. Direct WTNS readout took 5.4 / 6.2 ms cold and 2.9 / 3.3 ms warm at four / default workers. This retains the original circuit and sanity checks. No witness is reused.
4. Serialization stayed below 1 ms in every median. Both sides retain the original wallet functions.

## Asset measurements

Encoded response body bytes checked in Chromium against the HTTP server's lengths. Raw means identity encoding. Gzip used level 9 and Brotli quality 6. HTTP headers, application JS and worker JS are outside these byte counts.

| File | Raw | Gzip | Brotli |
|---|---:|---:|---:|
| circuit2.wasm | 3,208,099 | 1,091,359 | 956,890 |
| circuit2.zkey | 16,461,496 | 9,679,655 | 9,414,094 |
| circuit2.wkey | 9,640,577 | 9,548,680 | 9,478,463 |
| Original prover WASM | 141,679 | 48,406 | 41,784 |
| New prover WASM | 157,955 | 53,153 | 45,958 |

The raw key saves 6,820,919 bytes. Gzip saves 130,975 bytes and Brotli **adds 64,369 bytes**. The old file's long zero runs and repeated coefficients already compress well. In the gzip end-to-end run, Chromium reported a cached circuit and another zkey transfer for every measured warm wallet call. The new warm path made no circuit or proving asset requests.

| Isolated asset, ms | Raw load / setup / ready | Gzip load / setup / ready | Brotli load / setup / ready |
|---|---:|---:|---:|
| Circuit | 31.8 / 4.3 / 36.4 | 25.4 / 4.0 / 29.1 | 28.3 / 3.8 / 32.1 |
| Original key | 150.8 / 26.9 / 177.2 | 285.1 / 21.9 / 307.0 | 144.9 / 26.1 / 171.0 |
| Compact key | 69.3 / 16.9 / 87.2 | 75.2 / 17.4 / 94.5 | 82.7 / 17.2 / 100.1 |

This separate cache-disabled CDP test times fetch through decoded bytes and then compilation for the circuit or instantiation, copying and parsing for **one WASM instance** using the same binary for both key formats. Ready is measured from fetch start. It excludes full-file hashing, multiworker fan-out and witness work. CDP network inspection, browser cache behavior and machine load differed from the end-to-end run. Use the first table for wallet performance. In particular, the 285.1 ms gzip read was much slower here. Native parsing alone measured 9.42 ms for zkey and 8.34 ms for wkey.

The G1 compression trial checked both possible signs of the recovered root against all 126,151 finite G1 query points. One WASM instance took **2,909.9 ms**. Transferring the maximum 4,036,832 bytes saved by dropping one 32-byte coordinate per point took **3,278.5 ms at 10 Mbit/s** and **701.1 ms at 50 Mbit/s**. These are observed fetch times for an identity-encoded body under CDP throughput limits with zero added latency. Even before sign handling and G2, the candidate failed the faster-link criterion. The shipped format keeps both coordinates.

## Reproduce

Measured on an AMD Ryzen 9 5950X, 16 cores and 32 logical CPUs, Linux, headless Chromium 153.0.8010.12 via Playwright 1.58.2, Node 24.24.0 and stable Rust 1.98.1. Use the existing sibling WASM releases, Node packages and Chromium installation. Run from this lane, one command at a time.

```sh
export NODE_PATH=/path/to/node_modules   # snarkjs 0.7.6, ffjavascript, privacycash 1.2.3, playwright
cargo test
cargo build --manifest-path wasm/Cargo.toml --release --target wasm32-unknown-unknown
node tools/wkey.mjs circuit2.zkey circuit2.wasm > measurements/native.json
cmp target/circuit2.wkey.json browser/manifest.json
node tests/differential.mjs
node tests/browser.mjs
node tools/measure.mjs
node tools/assets.mjs
node tools/measure.mjs --final
node tools/schedule.mjs
node tools/summary.mjs
```

The converter calls the Rust encoder and writes `target/circuit2.wkey` by default. An optional third argument changes its output path. To benchmark just the two native readers, run `cargo run --release --bin bench -- circuit2.zkey`. This prints one JSON line. Use the converter for an artifact with real source and verification-key IDs.

The end-to-end harness launches Chromium using the race tool. Each command runs its own allowlisted loopback server. Both paths receive the same random, disposable deposit per matrix. The server serves gzip circuit and key responses with a one-hour immutable cache policy. There is no bandwidth cap in the main run. A cold sample is the first proof in a fresh browser context and page. A warm sample repeats the call on the same page after a warm-up proof. For each worker setting and temperature, iteration zero is discarded, followed by five timed pairs in wallet then new order, one proof at a time. The verifier runs in another page. The harness checks worker counts, WTNS SHA-256 equality and public signals. It records timestamps around calls inside a served copy of the installed browser bundle. No reference package changes are required.

[Summary](measurements/summary.json) contains `stages` and `sizes`. [Final samples](measurements/final.json) include transfer sizes and the snarkjs section timings. Chromium's transfer size includes a header allowance. Encoded body size is used for the asset table. [Initial samples](measurements/baseline.json), [isolated assets](measurements/assets.json), [scheduler comparison](measurements/schedule.json) and [an intermediate run](measurements/serial-setup.json) retain the warm-ups. See [RESULT.md](RESULT.md) for variability and limitations.

## Browser entry point

Run `node tools/serve.mjs` and open the printed URL. The server maps the module imports to the adjacent prover adapter, the installed wallet utility functions, ffjavascript and the local WASM build. It serves the uninstrumented entry point by default. Call it from an application on the same origin.

```js
const {prove} = await import('./prove.mjs');
const {proofBytes, publicSignals} = await prove(inputs);
```

The inputs are the named circuit signals. Use decimal strings, BigInts or safe integers, including nested arrays. The return value uses the wallet's chain representation. `proofBytes` contains `proofA`, `proofB` and `proofC` arrays of 64, 128 and 64 bytes. `publicSignals` is an array of seven 32-byte big-endian arrays. B uses the wallet's reversed Fq2 component order. [The test decoder](tools/harness.mjs) converts this representation to snarkjs JSON for verification.

One proof may be active per page. The worker count defaults to `Math.min(navigator.hardwareConcurrency || 1, 8)`. The module requires a secure context such as localhost, module workers and WASM. It does not require cross-origin isolation. Use the timing harness only with disposable data. The production entry point does not expose a WTNS to the caller. Reused WASM memories can retain prior inputs, witnesses and intermediates until overwritten or the page is destroyed.
