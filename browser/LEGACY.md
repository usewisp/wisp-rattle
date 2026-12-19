# Original note commitment and serial proof controls

**Yes, via static translation.** The final Rattle compiler wrote x86-64 Linux executables. We took the disassembled code for two kernels, translated it to LLVM IR locally and compiled that IR to WebAssembly. Chromium ran both kernels offline. [FINDINGS.md](FINDINGS.md) covers the target survey and runtime dependencies.

[Page capture](out/results.png) · [Individual samples, proof and artifact hashes](out/results.json) · [Status](RESULT.md)

## Measured results

The table uses the combined `bash tools/all.sh` run on an AMD Ryzen 9 5950X, Linux VM, Chromium 153.0.8010.12, Node 24.24.0. Each value is a median of five after a full warm-up.

| Implementation | µs per note commitment | ms per 1,000-square proof |
|---|---:|---:|
| Light 0.2.1 browser JS API with Wasm | 291.89 | — |
| rustc release Wasm | 50.29 | 210.30 |
| Translated Rattle O3 in Chromium | 80.47 | 311.80 |
| Native Rattle O3 control | 19.51 | — |
| Native rustc release control | 16.65 | — |

The browser route added **30.18 µs/hash** over rustc Wasm (1.60× total time) and took **4.12×** native Rattle time. The latter includes differences in execution engine, Wasm lowering, JS calls and buffer copies. It does not isolate translator overhead. The translated prover took **1.48×** rustc Wasm time. These measurements are specific to this machine, API and input set.

The [prior saved run](out/previous-results.json) and [current rerun](out/results.json) agree on the proof, public signal, first and last note outputs, native binaries, constants, rustc modules and translated note module. The translated serial prover grew by 98 bytes after adding explicit division checks and a model for the long byte comparison helper. Its output is unchanged.

## Reproduce offline

Run from this directory. The supplied setup has GNU binutils 2.42, Python 3.12, `libLLVM.so.20.1` with its WebAssembly target, rustc 1.98.1 with `wasm32-unknown-unknown` and rust-lld, plus the sibling source trees. Use the existing Node packages and browser.

```bash
# Node 24 on PATH
export NODE_PATH=/path/to/node_modules   # playwright, snarkjs, @lightprotocol/hasher.rs
export CHROME="$HOME/.cache/ms-playwright/chromium-1243/chrome-linux64/chrome"
export R=../../../rattle/src/rattle
bash tools/all.sh
```

The script builds each ELF with `$R/build/rattle build --unproved -O3`, translates it, builds the sibling rustc Wasm harnesses and the native control offline, runs Chromium and checks the saved results. It prints one JSON line on stdout. Its disposable Cargo target directory is `out/target`. The local Cargo manifest reuses the original Poseidon library root for the native control. No compiler patch, extra toolchain or browser download is required.

With artifacts already built, these commands can be run separately.

```bash
node tools/run.cjs --hash-only
node tools/run.cjs
node tests/results.cjs
```

The first run writes `out/hash-only.{json,png}`. The combined run writes `out/results.{json,png}`. The test checks saved medians, SHA-256 digests, empty Wasm import tables and the independently computed final square. The combined run itself performs fresh proof verification. [index.html](index.html) and [page.js](page.js) load through Playwright request interception on a dummy origin in an offline context. The runner supplies local scripts, Wasm, constants, test inputs and native comparison bytes from memory. Opening the HTML alone lacks those routes.

## Which bytes ran

1. [build.sh](tools/build.sh) uses the final compiler (SHA-256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`) and the standard library roots from the sibling Rattle recipe. Rattle produced the complete [hash ELF](out/poseidon) and [prover ELF](out/groth16), including the x86-64 instructions and read-only tables. Both run natively as test oracles.
2. [disasm.py](tools/disasm.py) calls GNU objdump on the linked ELF. [lift.py](tools/lift.py) is a custom translator for these instruction forms. It reads disassembly and ELF data only. It emits LLVM IR for registers, flags, memory, branches and direct calls. Each `out/*.map` lists selected functions by original address, which also names the corresponding function in `out/*.ll`. Each `out/*.data` holds the ELF's .rodata with zero padding up to its address.
3. [llvm.py](tools/llvm.py) uses LLVM's C API, O2 and the wasm32 backend, then rust-lld in Wasm mode. The installed compiler-builtins archive supplies the prover’s requested `__multi3` helper. No Rust library source is recompiled for this route. Rattle emitted **zero Wasm bytes**. The resulting hash module is 56,516 bytes plus 67,504 bytes of padded constants. The prover is 336,258 plus 38,144 bytes. Chromium instantiates them without host imports. No browser code executes the ELF as a Linux process.
4. The guest regions are 8 MiB for Poseidon and 16 MiB for the prover. The stack grows down from 4 MiB, input starts at 4 MiB and the prover arena starts at 8 MiB. The translator replaces heap allocation and vector growth with aligned bump allocation and copying, skips deallocation of these plain buffers and resets the arena per invocation. The fixture used 2,814,720 arena bytes. This is a narrow experiment with trusted inputs. Changed code generation or other inputs may require additional translation work.

## Measurement and checks

**Note commitment.** [The driver](src/bin/bench.rs) calls `Utxo::commitment` for amount, public field, blinding and mint. This is one four-input Poseidon hash. It excludes public-key derivation, nullifier, mint decoding and Merkle operations. The runner prepares 1,024 independent notes before timing, including zero, one, modulus minus one, the decimal SOL mint and deterministic SHAKE256-derived field elements. The two Wasm paths copy 128 canonical little-endian input bytes into their buffers and save 32 output bytes per call. The rustc path calls the existing `hash_raw(4)` export. Light uses `@lightprotocol/hasher.rs`'s browser UMD bundle, default Wasm selection (SIMD available), and `poseidonHashString` with precomputed decimal inputs. Its internal conversion cost is included.

The browser rotates engine order and times batches with `performance.now()`. Output comparison, input generation, Wasm instantiation and native execution are outside the timer. Every result, including warm-up, is compared to the rustc Wasm reference. Native controls time only the in-place kernel loop with Instant and compare each batch to warm-up. The runner checks both native byte streams against each other and the page checks those bytes against rustc Wasm.

**Proof.** [fixture.cjs](tools/fixture.cjs) adapts the setup from `../rattle/tools/synthetic.cjs` with both parameters and witness entirely in memory. It starts at 7, performs 1,000 squarings in Fr and uses a 1,024-point domain. The [serial driver](tools/groth16.rs) calls the existing parser, evaluations, odd cosets, scalar conversion, query windows and finish stages in the order of `prove_with_threads(..., 1)`. Fixed r = 123456789 and s = −987654321 and deterministic setup are **test only**.

The page alternates engine order and times parsing, proving and output encoding. Host input copies and checking are excluded. The sibling rustc Wasm `prove` export formats JSON. The translated entry writes eight affine coordinates and one public signal as 288 bytes. This encoding difference is part of the timing. Every run checks the bytes against native Rattle and the values against rustc Wasm, including the expected projective unit components. The runner checks the final square and verifies the proof reconstructed from the translated output with snarkjs. The result covers only this synthetic circuit and single-thread path.
