# Browser result

**Pass.** Both kernels from the final Rattle compiler ran in headless Chromium 153 after static x86-64 to WebAssembly translation. The compiler checkout and sibling sources are unchanged. There is no direct Rattle Wasm target in this checkout.

| Median of five | Rattle translated | rustc Wasm | Light 0.2.1 |
|---|---:|---:|---:|
| Note commitment, µs/hash | 78.03 | 50.29 | 285.55 |
| Synthetic 1,000 squares, ms/proof | 303.00 | 199.40 | — |

All 1,024 commitments in each batch matched, including the warm-up. Native Rattle measured 19.17 µs/hash on the same inputs. The translated browser route took 4.07× that time and 1.55× the rustc Wasm time. Light includes decimal serialization. Each synthetic proof matched native Rattle and rustc Wasm in all eight coordinates and the single public signal. snarkjs verified the reconstructed proof. The translated prover took 1.52× the rustc Wasm time.

The supported scope is the tested single-thread kernels and synthetic inputs. Rattle built both Rust-dialect drivers without language workarounds. The serial driver calls the library's stages directly to exclude the thread branch. The translator supplies stack and allocation behavior, implements a subset of x86 and traps on unsupported external paths. There is no general program loader, correctness theorem or production-prover claim. Fixed blinders and deterministic setup are for tests only.

[Raw run](out/results.json) · [Page capture](out/results.png) · [Reproduction](README.md) · [Compiler survey](FINDINGS.md)
