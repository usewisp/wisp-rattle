# WiSP prover race

Serve [dist/](dist/) at `/rattle/` or another directory with a trailing slash. The page is static and uses relative URLs. **Start the race** runs Today first and New second. Each makes five proofs on the same WiSP private-transfer circuit with the same disposable witness. The current snarkjs verifier checks each one before the next begins. Run again reuses the downloads, witness and worker pools. No transaction, proof, witness or timing is uploaded. The GitHub link navigates away only when followed.

## Build and check

Run from this folder with Node 24. The build uses Node built-ins. It reads the existing snarkjs 0.7.6 browser bundle as data. The browser test uses the installed Playwright and Chromium 1243. Package lookup supports local packages, `NODE_PATH` and the shared reference installation.

```sh
node tools/build.mjs > manifest.json
node tools/test.mjs
node tools/serve.mjs 8080
```

Open `http://127.0.0.1:8080/rattle/`. Omit the port for a free loopback port. The test starts its own instance of the same server. It writes [measurements.json](measurements.json) and [screenshots](shots/). The [manifest](manifest.json) records bytes and SHA-256 for every deployed file. A rebuild overwrites the known outputs and rejects unexpected files in the output directory.

The build takes the approved CSS, fonts and marks from `../../race-ui`, adds [the page and responsive rules](page/), and replaces only the download helper in `../race/race.js`. The local Groth16 adapter and both sibling release WASM files come from `../groth16/wasm` and `../poseidon/wasm`. The build makes checkout paths in panic messages relative, retaining the byte offsets, then validates the modules. It copies the public circuit artifacts in `../../ref` unchanged.

## Deployment

Keep the files together. Use JavaScript MIME types for both .js and .mjs, application/wasm for .wasm and application/octet-stream for .zkey. Apply this response header to the document and workers, as in [tools/serve.mjs](tools/serve.mjs).

```http
Content-Security-Policy: default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
```

The pinned snarkjs bundle contains two identical ffjavascript worker strings. Its original loaders use Blob URLs with a data URL fallback. The build checks the bundle hash and extracts one classic script, `snark-worker.js`, replacing both factories and forwarding worker failures. New uses `race.js` as a module worker. All workers run from files. WebAssembly compiles from bytes. This works without inline code, JavaScript evaluation, blob permissions, SharedArrayBuffer, COOP or COEP.

Set `circuitBase` in [page/config.js](page/config.js) before building, or edit the deployed config.js and refresh the recorded hashes. The default `./` serves the included files. A path like `../shared/` reuses identical copies of `circuit2.wasm` and `circuit2.zkey` on the same origin. Use a directory ending in a slash without redirects. Progress uses decoded bytes against the build sizes and rejects incomplete or oversized responses. Deploy matching versions together.

The race uses the engine defaults. Today uses snarkjs's browser pool and New uses up to eight workers. Both pools remain resident. The worker counts come from the initialized pools. The segment animation indicates activity. Only verified proofs receive checks. Timers sum the engine's proving intervals and exclude setup, witness calculation, downloads and verification. With reduced motion, the timers update at proof boundaries.

## Browser results

**34 of 34 proofs verified.** Measured with `node tools/test.mjs` in headless Chromium 153.0.8010.12, Playwright 1.58.2 and Node v24.24.0. The AMD Ryzen 9 5950X reported 32 logical cores. Today used 32 workers and New used 8. These are single runs on the same desktop CPU at different viewport sizes. The first five rows use `?n=2`. Times are sums in milliseconds.

| Viewport | Proofs per side | Today | New | Today / New |
|---|---:|---:|---:|---:|
| 360×740 | 2 | 2392.4 | 1330.7 | 1.8× |
| 390×844 | 2 | 2286.1 | 1282.1 | 1.8× |
| 768×1024 | 2 | 2258.7 | 1418.6 | 1.6× |
| 1366×768 | 2 | 2379.4 | 1432.8 | 1.7× |
| 1920×1080 | 2 | 2353.3 | 1279.2 | 1.8× |
| 360×740, Run again | 2 | 2467.9 | 1191.6 | 2.1× |
| 360×740, default | 5 | 5995.0 | 3094.1 | 1.9× |

Each cold load served **20,953,430 bytes** of uncompressed response bodies including repeated worker requests, excluding HTTP headers. Unique requested assets totaled 20,748,700 bytes. The complete folder is 20,783,830 bytes including COPYING. The circuit and proving key accounted for 3,208,099 and 16,461,496 bytes respectively, fetched once per page.

The five viewports passed without cross-origin isolation, console errors, CSP violations, off-origin requests or horizontal overflow. Tests checked worker URLs, increasing download counts, one-based event order, timer totals, the multiple, keyboard activation, duplicate clicks and reruns. The 390×844 check used reduced motion. I inspected the screenshots for clipping and overlap. The [default run](shots/default-finished.png) shows the entire phone page. Separate checks covered a [delayed download](shots/loading.png) from an alternate same-origin directory, missing Worker support, a truncated download followed by a successful Retry, and an injected allocation failure.

## Release choices and limits

The default ships both circuit files. Point config.js at existing copies if production already serves them. No CSP exception is needed. The package includes the snarkjs license in [COPYING](dist/COPYING). Confirm where the corresponding upstream source and packaging changes will be published with the release. The supplied GitHub URL is a navigation link and was not visited.

Viewport tests do not establish performance or available memory on physical phones. Browser-reported allocation failures can show Retry. A browser or OS that kills the entire tab cannot display an in-page error. Test representative low-memory phones before deciding whether to adjust the engine's worker defaults.
