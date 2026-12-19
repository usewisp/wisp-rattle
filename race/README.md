# Groth16 proof race

This page compares snarkjs 0.7.6 with the adjacent WASM prover on the real circuit2. **All 36 benchmark proofs verified**, including the six warm-ups. The new prover had a lower median in all three configurations.

| Configuration | Workers, legacy / new | Legacy median ms | New median ms | Legacy / new time | Renderer MiB during legacy | Renderer MiB during new |
|---|---:|---:|---:|---:|---:|---:|
| reported | 32 / 8 | 1,218.0 | 584.2 | 2.08× | 3,243.578 | 2,085.117 |
| forced-2 | 2 / 2 | 3,081.8 | 1,438.1 | 2.14× | 657.512 | 500.133 |
| forced-4 | 4 / 4 | 1,911.5 | 902.4 | 2.12× | 940.563 | 790.301 |

Measured without cross-origin isolation on an AMD Ryzen 9 5950X with 16 cores and 32 logical CPUs, Linux, headless Chromium 153.0.8010.12, Playwright 1.58.2 and Node v24.24.0. [Summary](measurements/summary.json) and [individual samples](measurements/samples.jsonl) include the results of one complete run. Both worker pools stay resident, so the memory columns describe **whole-renderer usage** during each side's turn. They cannot establish the memory footprint of either prover in isolation.

## Run locally

From this directory, use the existing Node installation and reference packages. The server expects both sibling release builds to be present. It serves only the listed assets over loopback, using the two circuit paths supplied on the command line. The server prints the URL with an automatically assigned port.

```sh
export NODE_PATH=/path/to/node_modules   # snarkjs 0.7.6, ffjavascript, @lightprotocol/hasher.rs 0.2.1, playwright
node tools/serve.mjs circuit2.wasm circuit2.zkey
```

Open the printed URL and press **Start**. Each column shows cumulative proving time, a completed proof count, and a tick for each successful verification. Start runs five proofs on each side concurrently across columns. The two sides compete for resources during the demo. The benchmark below alternates sides to avoid that contention.

- Append `?workers=4` to the URL to override the new pool only. The range is 1–8. The default is `Math.min(navigator.hardwareConcurrency, 8)` with a one-worker fallback.
- Add `--isolated` to serve with COOP same-origin and COEP require-corp. Both modes use the same transfer and copy path.
- The server resolves `snarkjs/build/snarkjs.min.js` from the installed package and reads the existing `../groth16/wasm/prover.mjs` adapter. It uses `wisp_wasm.wasm` and `wisp_poseidon_wasm.wasm` from the corresponding sibling `wasm/target/wasm32-unknown-unknown/release/` directories. No install or bundling step is needed.

## Browser API

All proving and worker logic lives in [race.js](race.js). [ui.js](ui.js) imports it, draws the page and consumes the public API. A replacement UI can use the same import after loading the snarkjs script.

```js
const {workers} = await window.race.ready;
window.addEventListener('race:progress', ({detail}) => console.log(detail));
const legacy = await window.race.runLegacy(2);
const next = await window.race.runNew(2);
console.log(legacy.ms, next.ms, next.verified);
console.log(await window.race.verify(next.proof, next.publicSignals));
```

Each run takes a positive integer, proves sequentially, and returns `{ms, verified, proof, publicSignals}`. The two arrays contain one entry per proof. The proof object and public signal array are the last result. Overlapping runs on the same side reject. Each proof is checked with snarkjs before the next starts. A false verification emits `failed` and rejects the run.

The window event is a `CustomEvent` with `detail = {side, index, total, phase, elapsedMs}`. Side is `legacy` or `new`. The one-based index restarts on each call. `proving` starts at zero. `verifying` and `verified` carry the same elapsed proving time in milliseconds. The UI animates between events using the browser clock.

Each page load fetches the circuit and zkey once. The Poseidon decimal interface builds the same offline deposit as the sibling witness tool, with two dummy spends, depth-26 zero paths, one funded output, and fresh random inputs. The circuit runs once through `snarkjs.wtns.calculate` with sanity checks. The in-memory WTNS and zkey are reused for both sides. The verification key is exported from those zkey bytes once. This demo uses disposable data and never sends a transaction or writes a witness file.

## Measurements and checks

The following commands start their own servers and launch the existing Chromium build under `~/.cache/ms-playwright/chromium-1243/chrome-linux64/chrome`. Use the exports above. The first command produced the table.

```sh
node tools/measure.mjs circuit2.wasm circuit2.zkey
node tests/browser.mjs circuit2.wasm circuit2.zkey
```

The benchmark launches a fresh browser and page per configuration. It performs one legacy/new warm-up pair followed by five measured legacy/new pairs. Every proof is verified after stopping the timer, and public signals must match across all twelve proofs on the page. It prints one JSON line per configuration and replaces both measurement files after the matrix succeeds.

- Legacy calls `snarkjs.groth16.prove(zkey, witness)` with no options or logger. The reported configuration leaves the browser untouched. For 2 and 4, Playwright's `page.addInitScript` defines an own `navigator.hardwareConcurrency` value before any page scripts run. The bundled ffjavascript reads it when creating the cached curve during verification key export. The harness checks `window.curve_bn128.tm.workers.length`, passes the same count through `?workers=` and checks the number of new module workers. These are worker limits. CPU affinity stays unchanged.
- The page uses `performance.now()` around each prove call. Setup, witness generation, initial staging, progress dispatch and verification are outside timing. The new prover reparses its inputs on every proof, samples fresh independent blinders using Web Crypto and rejection sampling, runs the scheduler and decodes both JSON outputs inside timing.
- Each sample records `performance.memory.usedJSHeapSize` just before verification with Chromium's precise memory flag. This is a page heap snapshot with limited visibility into workers and WASM. The summary's memory fields use the largest sampled renderer RSS in MiB over the five measured calls per side. CDP `SystemInfo.getProcessInfo` supplies renderer PIDs. The harness reads Linux `/proc/<pid>/status` VmRSS at the start, every 50 ms and at the end of each call, including verification. It takes the largest renderer to handle spare processes. Sampling can miss short peaks. Unavailable readings are null.
- The browser test checks one fetch per circuit asset, progress order and timings, the concurrent Start flow without isolation, and repeated API calls plus explicit re-verification in isolated mode.

## Worker transfer costs

Each worker instantiates the same compiled module with private WASM memory. The page clones the zkey (16,461,496 bytes) and WTNS (1,083,660 bytes) once per worker at startup. Each worker then copies these into WASM. The message copies add about 16.73 MiB per worker during staging. Parsed inputs and WASM storage also scale with the pool size.

With two or more workers, three coset outputs transfer to the page and then to worker zero to assemble H. The H buffer is 2 MiB on this circuit. The page clones it for all but the last worker and transfers ownership to the last. This adds 2, 6 or 14 MiB of message copies per proof at 2, 4 or 8 workers, plus each worker's copy into WASM. Strided window results transfer back for ordering in 193-byte records. Worker zero receives the ordered records and blinders for finalization. One worker uses the adapter's direct compute path. The timings include the per-proof communication. No separate time penalty was measured against shared memory.
