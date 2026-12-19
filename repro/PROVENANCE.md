# Provenance of prover.wasm

**Exact match.** The supplied file, `../site/dist/prover.wasm` and this clean
build compare equal over all 141,679 bytes. SHA-256 is
`1e5c596f95d3ab1b6078990b52ceef96d95f4d764c1bf4296abbf1c1a6f2dd46`.
The adapter alongside the supplied file matches [wasm/prover.mjs](wasm/prover.mjs)
and the site copy, SHA-256
`608070d02efe399c5d5c865879792e3e1dd9037a36e971af972e7b793270d4c4`.

## Source evidence

The last public commit touching `groth16/` was
`6252dccbf6cac298c7f8ecc758b7a2a727b3010a`. Its Git tree for that directory is
`5dcddd33a90bdb046a7bbb2adaafacab98e98fc8`, also present at the observed
public HEAD `0c37d2ca8bdba29cc1fd7f61906635703e2747c7`.
This folder itself has no Git metadata. [tests/origin.sh](tests/origin.sh) checks
the Git blobs, the files here and local copies for every entry in
[SOURCE.sha256](SOURCE.sha256), including both manifests, both locks, the Rust
code and adapter. It also checks the original build script.
The SHA-256 of the input manifest is
`bccde85eaa99f2d09b6e96e086e93378d82781d622d6c4fd4b687d0ec7b0fa33`.

| Candidate | Evidence |
|---|---|
| `../groth16` | The release dependency file points here. A fresh build at this source location with the original flags matches the cached raw release, SHA-256 `33f40d11ddd3ed59c334841563f1feacaa9756a6cf3881292c557ad93fc85ec5`. |
| `../race` | `tools/serve.mjs` serves that raw sibling release and adapter. There is no separate prover build here. |
| `../site` | `tools/build.mjs` reads the same raw file and rewrites path prefixes. The replay, distribution, manifest and wallet hash all agree. |
| `../e2e` | Separate `e2e_wasm` host and `wisp_e2e` dependency. Release SHA-256 `1ac30a0b241d65d7549a051303fc0201fc391b861a46805a217907f0dbf2f2a0`. |
| `../faster` | Same JS adapter but different field, MSM, transform, prover and wrapper sources. Default radix29 release SHA-256 `67c820f9a9936029222853348ecb56ec5f5d948c8c197f53ec2ce2f53f35ba67`. |

This establishes a reproducible source and build chain. Identical copies or
changes to dead code can produce identical bytes. The module does not attest
to a unique historical checkout, builder identity or review approval. Pin the
reviewed recipe and source manifest independently in the release process.

## Reproduction

Run `./build.sh` and `./verify.sh path/to/prover.wasm` with the installed
prerequisites in [README.md](README.md). The default path uses only Bash,
GNU utilities and the local Rust toolchain. It does not read the historical
build, the site, Git or a candidate during compilation.

```text
rustc 1.98.1 (48a229cea 2026-09-01)
binary: rustc
commit-hash: 48a229ceaefd4985c50990b14116b6d856af0985
commit-date: 2026-09-01
host: x86_64-unknown-linux-gnu
release: 1.98.1
LLVM version: 22.1.8

cargo 1.98.1 (797e8a9bc 2026-08-05)
commit-hash: 797e8a9bca276c1c9f9f738d2a20f484fa4eea9d
```

[Toolchain checksums](measurements/toolchain.sha256) cover the installed
compiler, driver, Cargo, rust-lld and target rlibs. They can be checked with
`sha256sum -c` from the installed toolchain root using the manifest path.
The original `tools/build_wasm.sh` runs the following from the Groth16 root.

```sh
cargo build --manifest-path wasm/Cargo.toml --release --target wasm32-unknown-unknown
```

The release fingerprint has no extra rustflags and no enabled features.
Rust 2024, default 32-bit field path, no `wasm-u128`. Both crates use
`-C opt-level=3 -C panic=abort -C codegen-units=1 -C strip=debuginfo`.
The library gets `-C linker-plugin-lto` and the cdylib gets `-C lto`.
No additional wasm-opt, wasm-bindgen, symbol stripping or other transform
is needed. The site script SHA-256 is
`791356139810c98fc614ddf90da7be1f3545dfba633fc3613df0d2827e5790ee`.

The raw file differs at 160 bytes, entirely in the data section. The site
replaces four 41-byte prefixes with 39 spaces then `./`. Zero-based file
offsets are 127216, 127279, 127601 and 127741 for binary.rs, ntt.rs, msm.rs
and prove.rs. This preserves lengths and pointers. Raw data payload SHA-256
is `37f20d412ad05e9521d2ccb5f178724a72e4b26c15fc1527b5728f683f2e6a76`.
See the [complete section dump](measurements/sections.txt) for the final hashes.

Relocation exposed two independent path effects.

1. [tools/remap.sh](tools/remap.sh) passes a single
   `--remap-path-prefix=<staged root>=<39 spaces>./groth16` argument to
   rustc. This emits the site's padded strings directly.
2. Cargo derives crate metadata from the package locations. With remapping
   alone in this checkout the observed IDs were `1e38162fe681bdff` and
   `cd7164ec741496bf`. That trial produced
   `a61c751047138cb0b240acb55ccfac109e35d886a0d777138abfd28009457ef9`.
   Its first difference was at offset 195. Function, element, code and name
   payloads differed in 11, 5, 2,797 and 1,746 bytes respectively. All lengths,
   data, producers, target features, exports and remaining sections matched.
   The wrapper replaces Cargo's `-C metadata` with the values observed
   in a fresh verbose original-location build, `59da39f2802d6202` for
   wisp_groth16 and `9390e066ed690453` for wisp_wasm. The result is byte-exact
   directly from the linker. No executable bytes are patched.

[tools/rebuild.sh](tools/rebuild.sh) stages only hash-checked files, uses
fresh HOME, TMPDIR and target directories, a clean environment, UTC, epoch
zero, incremental compilation off and Cargo `--frozen` (locked and offline).
There are no registry dependencies. The exact build contains no machine
checkout path or build timestamp. The date in producers identifies rustc.
[tests/rebuild.sh](tests/rebuild.sh) tested different path lengths including
spaces, separate homes under the same OS user, conflicting ambient settings
and both digest checks. An appended byte and a changed source were rejected.

## Virtual paths and functional checks

The wallet file includes five virtual `/rustc/<commit>/library/...` locations
and one `/rust/deps/dlmalloc-0.2.13/...` from precompiled Rust libraries.
They are independent of the host. A literal ban on rooted strings conflicts
with exact wallet bytes. `./build.sh --relative` produces a separate
`prover.relative.wasm` with SHA-256
`4eb4fc242496e14603b25b9c6f8d03c0081de4c50ffab38334f3344044fbd7fa`.
[tools/relative.mjs](tools/relative.mjs) replaces just those six leading
slashes with spaces at 127339, 127412, 127507, 127661, 127803 and 127884.
Only the data payload differs in the [second dump](measurements/relative.txt).
Raw memory readers can see those six changes. Both builds retain the same
126,376-byte code payload, types, exports and zero imports.

[tests/equivalence.cjs](tests/equivalence.cjs) ran the supplied, exact and
relative modules side by side. It reproduced the in-memory setup and circuit
in `../rattle/tools/synthetic.cjs` using the same beacon and 1,000 successive
squarings starting at 7. The native CLI negates its second scalar argument.
With (123456789, −987654321) and (424242, −777777) in Fr, both direct and
worker paths matched each other and the proof and public JSON hashes from
`../rattle/measurements/squares-groth16-1-release.json`. A further 200 distinct
random inputs to eight squarings used new random test blinders per witness.
Proof and public-signal bytes matched for every case. snarkjs 0.7.6 verified
each of the 202 common results once. See [measurements](measurements/equivalence.jsonl).
These checks exercise functional compatibility. The disposable setup and
fixed test scalars are unsuitable for production.

## Complete browser interface

All function arguments and results are wasm32 i32 values. Each function is a
same-named Rust `extern "C"` export in [wasm/src/lib.rs](wasm/src/lib.rs) or
[wasm/src/worker.rs](wasm/src/worker.rs). Slots are buffer indices and returned
pointers are byte offsets. Copy results before the next call.

| Export | Rust item or origin | Meaning |
|---|---|---|
| memory | linker-defined memory 0 | Private linear memory, exported to JS |
| compute(r,s) | wisp_wasm::compute | Use the parsed inputs and two blinder slots, return proof pointer |
| coset(index) | wisp_wasm::worker::coset | Transform A, B or C and return Montgomery bytes |
| finish() | wisp_wasm::worker::finish | Combine records with H and blinders, return proof pointer |
| make_h() | wisp_wasm::worker::make_h | Read slots 4–6 and return H scalars |
| output_len() | wisp_wasm::output_len | Length of last proof or worker output |
| prepare(z,w) | wisp_wasm::prepare | Parse two slots, return 1 on success and 0 on failure |
| prove(z,w,r,s) | wisp_wasm::prove | Prepare and compute in one call |
| public_len() | wisp_wasm::public_len | Public-signal JSON length |
| public_ptr() | wisp_wasm::public_ptr | Public-signal JSON pointer |
| reserve(slot,len) | wisp_wasm::reserve | Resize one of eight input vectors and return its pointer |
| windows(id,count) | wisp_wasm::worker::windows | Return strided partial sums in 193-byte records |

There is no import or start section. The JS engine reports an empty import
list and instantiates without an import object. The compiled library and
wrapper have no host clock or random source. The caller supplies fresh
independent blinders as 32-byte canonical little-endian Fr values. The native
bench's clock and randomness belong only to the native binary.

### Review findings

- The direct JS adapter leaves `coset`, `make_h`, `windows` and `finish` unused.
  The race worker scheduler uses all four, with `prepare` and `compute` in
  place of the one-shot `prove` entry. There are no other exports. A direct-only
  release could omit the worker interface after a separate ABI review.
- The custom name payload is 11,280 bytes including Rust symbols, module and
  stack names. Producers and target_features are 77 and 148 bytes. There is
  no DWARF. Dropping these sections would change the pinned digest.
- Static diagnostics include invalid window, window bounds, borrow conflicts,
  capacity overflow, a failed Option unwrap, division by zero, thread-local
  and allocator assertions. The parser also retains fixed error strings.
  The MSM inverse unwrap has no operand text. The length assertion in
  `src/msm.rs` and generic index and slice checks can carry counts or indices
  on failure. Window counts can depend on witness sparsity. No explicit
  formatting of private scalars, witness contents or blinders into a panic was
  found. Panics abort with a trap. There is no imported log sink. Avoid sharing
  memory dumps or exposing worker intermediates. The exported memory holds
  inputs and scratch space without guaranteed zeroization. A trap, timing or
  memory growth can still be observable. This review makes no constant-time claim.

## Memory limits and measured growth

Memory section bytes `01 00 11` define one unshared memory32, initially 17
64 KiB pages (1,114,112 bytes), **without a declared maximum**. The memory32
address-space ceiling is 65,536 pages (4 GiB) per instance. Engines and
allocation limits can fail earlier. Rust's dlmalloc requests more linear
memory via memory.grow. Dropping vectors permits allocator reuse. Linear
memory stays at its high-water mark for the instance, so the adapter obtains
fresh views after calls that may grow memory.

[tools/memory.mjs](tools/memory.mjs) measures memory.buffer.byteLength after
each phase on the exact module. The workload matches the dimensions recorded
in `../groth16/tests/formats.rs` and file sizes in `../race/README.md`. It builds
synthetic parser-compatible buffers in RAM with 33,862 wires, 7 public signals,
32,474 coefficients, 65,536 domain entries, 16,461,496 input bytes in slot 0
and 1,083,660 in slot 1. Dense placeholder coordinates exercise table
allocations. No real key or wallet input was read. This workload measures
storage only. The independent squares tests check valid proofs.

| Phase | Pages | MiB |
|---|---:|---:|
| Initial | 17 | 1.0625 |
| After slot 0 | 269 | 16.8125 |
| Both input slots | 286 | 17.875 |
| Parsed | 561 | 35.0625 |
| Direct compute and three further one-shot calls | 710 | 44.375 |
| Worker 0 peak during H assembly | 875 | 54.6875 |
| Worker 1 peak on second iteration | 776 | 48.5 |
| Two instances together, three runs | 1,651 | 103.1875 |

[Raw trace](measurements/memory.jsonl). The staged bytes persist alongside
decoded tables and witness. A, B and C take 2 MiB each, a transform's
twiddles take 1 MiB and H takes 2 MiB. The direct path drops A/B/C before
MSM. Worker zero additionally stages the three cosets. Workers each have
private heaps. The two-instance schedule was executed serially with the
race slot order. Measurements exclude JS buffers, engine overhead and RSS.

The dimensions alone do not impose a hard maximum. The host can reserve
more bytes, input sections can differ in size, and live MSM tables, retained
capacities and fragmentation depend on inputs and call history. The observed
peaks apply to this workload. A lower enforceable cap would require a separate
release with a declared maximum or an embedding that enforces a limit.
