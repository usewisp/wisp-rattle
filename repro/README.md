# Browser prover release gate

This directory contains a self-contained Rust source snapshot and the recipe for
the 141,679-byte wallet module. See [PROVENANCE.md](PROVENANCE.md) for the Git
identity, compiler flags, section differences, full export list and memory report.

Use Bash and GNU coreutils on x86-64 Linux with rustup's **1.98.1** toolchain
and **wasm32-unknown-unknown** standard library already installed. If using
a separate home, set `RUSTUP_HOME` to the absolute directory containing
`toolchains/`. The build uses installed binaries directly and never runs rustup.
Run from a trusted checkout with no inherited project Cargo configuration.
The checkout must be writable for temporary build directories.

```sh
./build.sh
./verify.sh prover.wasm
./verify.sh ../site/dist/prover.wasm
```

In CI run `./verify.sh "$candidate"` directly against the file being shipped.
It works without a prebuilt reference. It builds in a fresh directory, checks
the reviewed source manifest and pinned output digest, then runs `cmp` against
the supplied file. Any failure returns nonzero. It leaves the candidate untouched,
even if it is this directory's `prover.wasm`. Only `build.sh` installs an output.
The gate covers WASM. To check the external adapter too, run
`cmp wasm/prover.mjs "$adapter"` against the reviewed copy.

For a policy excluding even the virtual Rust library paths, use Node 24 and
the separate opt-in commands below. The exact wallet gate never accepts this
second digest.

```sh
./build.sh --relative
./verify.sh --relative prover.relative.wasm
```

## Checks

Run these sequentially after building both outputs. The release gate itself
needs neither the sibling directories nor any JavaScript dependencies.

```sh
tests/rebuild.sh
node tools/inspect.mjs prover.wasm
node tools/memory.mjs
cargo test --frozen -j 1 -- --test-threads=1
```

The relocation test deliberately prints failures for two negative cases
before its final PASS. The inspection and memory tools use only built-in Node
modules. The native Rust tests exercise field, group, MSM and transform vectors.
The original native bench and CLI are included for source identity. Neither
is linked into the browser module.

Two additional checks use local reference material. `tests/origin.sh` needs the
original directory layout, published Git repository and raw build. The proof
test takes the original WASM path, uses Node 24 with the installed snarkjs
0.7.6, ffjavascript and r1csfile packages, and creates disposable inputs in RAM.

```sh
tests/origin.sh
NODE_PATH=../groth16/node_modules node tests/equivalence.cjs ../site/dist/prover.wasm
```

On Linux x86-64, AMD Ryzen 9 5950X, Node v24.24.0, the direct memory workload
reached 710 pages (44.375 MiB) and two private instances reached 1,651 pages
combined (103.1875 MiB). Both fixed fixtures and 200 random witnesses matched.
[RESULT.md](RESULT.md) summarizes the checks and limitations.
