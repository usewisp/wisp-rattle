# WiSP browser result

**Pass on the synthetic workload.** The [standalone page](race3/index.html) ran in offline headless Chromium 153. All 90 race proofs, including warm-ups, passed snarkjs verification. All proof and public signal JSON bytes matched the rustc Wasm reference. The two optimization comparisons contributed another 54 checked proofs.

Medians of five in milliseconds, AMD Ryzen 9 5950X, Linux VM. The default row uses 32 snarkjs workers and eight workers per Wasm lane. Explicit counts apply to every lane.

| Workers | snarkjs | rustc Wasm | Rattle translated | Rattle / rustc |
|---|---:|---:|---:|---:|
| 1 | 7,844.5 | 3,709.7 | 4,458.9 | 1.20× |
| 2 | 4,188.5 | 1,960.2 | 2,311.3 | 1.18× |
| 4 | 2,522.6 | 1,159.6 | 1,435.8 | 1.24× |
| 8 | 1,557.9 | 809.7 | 910.9 | 1.12× |
| default | 1,131.4 | 789.7 | 955.8 | 1.21× |

The translated prover took 1.24× rustc Wasm time at four workers and 1.21× at defaults. From one to eight workers it sped up 4.90×. The two eight-worker Wasm measurements came from separate runs. Their differences illustrate the timing variation.

[Samples and artifact digests](out/race3.json) · [Four workers](out/race3-4.png) · [Defaults](out/race3-default.png) · [Reproduction and profiling](README.md)

The fixture has 33,862 variables, seven outputs, 67,728 coefficients and a 65,536-point domain. Setup ran in the browser in 160.1 seconds and used no existing key or wallet files. Deterministic setup and fixed blinders are for synthetic tests only.

All six translation variants passed the [native differential test](out/fuzz.json) with 100,000 field operations and 100,000 G1/G2 operations per build. The largest measured improvement came from specializing the field leaf calling convention. See the [first comparison](out/variants.json) and [vector comparison](out/vectors.json). The translator rejects unknown instructions and calls in selected functions. It assumes trusted buffers and this compiler's ABI. Rattle built the Rust-dialect driver under `--unproved` without unsupported language features. The static translator and resulting Wasm have no correctness theorem.

The [original experiment](LEGACY.md) passed a fresh `bash tools/all.sh` run. All 1,024 commitments matched in every batch. The translated note measured 80.47 µs versus 50.29 µs for rustc. The 1,000-square proof measured 311.8 ms versus 210.3 ms. The serial proof and signal equal the previous saved values and snarkjs verification passed.

## Stage medians in milliseconds

| Workers | Lane | Parse | Cosets | H | Windows | Finish |
|---|---|---:|---:|---:|---:|---:|
| 1 | rustc | 10.3 | 319.1 | 12.4 | 3,340.9 | 7.0 |
| 1 | Rattle | 21.1 | 434.8 | 14.9 | 3,980.5 | 7.6 |
| 2 | rustc | 11.1 | 215.1 | 12.1 | 1,718.9 | 6.7 |
| 2 | Rattle | 21.6 | 288.3 | 15.9 | 1,974.9 | 7.5 |
| 4 | rustc | 16.4 | 111.2 | 13.1 | 1,013.7 | 7.3 |
| 4 | Rattle | 22.6 | 180.0 | 15.0 | 1,210.3 | 7.4 |
| 8 | rustc | 23.7 | 113.9 | 13.3 | 648.0 | 6.8 |
| 8 | Rattle | 24.7 | 147.9 | 14.9 | 715.7 | 7.5 |
| default | rustc | 24.7 | 113.5 | 12.0 | 574.2 | 7.3 |
| default | Rattle | 26.2 | 148.1 | 15.1 | 734.8 | 7.3 |

The medians are independent and do not sum to the median proof time. At four workers, the largest stage difference was 196.6 ms for windows, followed by 68.8 ms for cosets. At most three coset jobs run concurrently. The first worker computes H and handles finish. The raw memory arrays record the arena end after the last translated call or current rustc memory size. Peak resident memory was not measured.
