# Release check passed

The supplied wallet WASM rebuilt byte for byte from the published Groth16
source. The exact output is 141,679 bytes with SHA-256
`1e5c596f95d3ab1b6078990b52ceef96d95f4d764c1bf4296abbf1c1a6f2dd46`.
The supplied JS adapter also matched. See [PROVENANCE.md](PROVENANCE.md)
for evidence, all exports, diagnostics, memory and reproduction details.

| Check | Result |
|---|---|
| `tests/origin.sh` | All 22 manifest entries match this folder and Git objects under `6252dccbf6cac298c7f8ecc758b7a2a727b3010a`. Clean raw build plus four path replacements matches site and portable build. |
| `./build.sh` and `./verify.sh` against supplied file | Passed offline with Rust 1.98.1. Remapping alone had failed. Fixing both Cargo metadata IDs restored exact bytes. |
| `tests/rebuild.sh` | Both profiles passed in two checkouts with separate homes under one user. Changed binary and source rejected. |
| `cargo test --frozen -j 1 -- --test-threads=1` | All seven native vector tests passed. |
| `node tests/equivalence.cjs` with reference packages | Both fixed native proof hashes matched after accounting for the reference CLI's negated second blinder. 200 distinct random witnesses matched. All 202 common results verified with snarkjs. |
| `node tools/inspect.mjs` | 11 functions, memory, no imports, no host randomness or clock. |
| `node tools/memory.mjs` | Synthetic live dimensions reached 44.375 MiB direct and 103.1875 MiB across two instances. No declared maximum. |

The exact module retains six virtual Rust library locations. The optional
`--relative` output changes only their leading slashes and has SHA-256
`4eb4fc242496e14603b25b9c6f8d03c0081de4c50ffab38334f3344044fbd7fa`.
It requires its own explicit verification mode. The wallet file is unchanged.

No live key or wallet data was used. Memory peaks are measurements on
dimension-matched synthetic data. The historical builder cannot be uniquely
identified from the bytes. The snapshot is unchanged Rust 2024. There is no
new library code or Rattle verification claim. The separate cdylib uses
`#[unsafe(no_mangle)]`, a C ABI, thread-local state and host access to raw
buffer pointers. Rattle's reference excludes a verified foreign-call boundary.
Cargo and the native test harness run outside that proof model.
