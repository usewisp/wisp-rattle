# Rattle stage 2 on the wallet workloads

The stage 2 compiler built all five original libraries as Rust dialect source. No library edits were needed. The executables are unproved. Their output checks and the separate buyback proof have different scopes.

## Runtime results

Milliseconds per workload, median of five fresh processes. Lower is faster. The ratio divides O3 time by Cargo release time. The host was a Ryzen 9 5950X, Linux VM, 32 logical CPUs, 31 GiB available to Linux, with other builds running. Timings include contention and are not isolated CPU measurements. The Rust compiler reported 1.98.1 (48a229cea 2026-09-01).

| Workload | rustc release | Stage 2 dev | Stage 2 O3 | O3 / rustc |
|---|---:|---:|---:|---:|
| encode 24 hits | 0.9563 | 2.4874 | 1.2852 | 1.34× |
| faster 1000 squares 1T | 67.9457 | 156.4152 | 77.9913 | 1.15× |
| faster 1000 squares 4T | 18.8165 | 42.9730 | 21.7438 | 1.16× |
| groth16 1000 squares 1T | 67.1307 | 157.5560 | 78.7890 | 1.17× |
| groth16 1000 squares 4T | 18.4605 | 43.0565 | 21.3680 | 1.16× |
| poseidon 4096 leaves | 42.6891 | 102.0852 | 58.0572 | 1.36× |
| poseidon decimal chain | 2,138.8000 | 5,153.0000 | 2,916.4000 | 1.36× |
| poseidon raw chain | 2,074.4000 | 4,977.4000 | 2,791.2000 | 1.35× |
| radix29 1000 squares 1T | 171.1532 | 436.3152 | 210.0789 | 1.23× |
| radix29 1000 squares 4T | 55.2434 | 139.8008 | 60.2079 | 1.09× |
| scan 37 records | 0.0639 | 0.1400 | 0.0869 | 1.36× |
| tree compact 100000 | 1,197.1371 | 2,777.6863 | 1,170.0638 | 0.98× |
| tree full 100000 | 1,109.1610 | 2,627.8793 | 1,171.4437 | 1.06× |

O3 was faster than dev for all 13 workloads. Its median exceeded rustc's on 12. The small compact-tree lead is within the variation between runs. The 29-bit implementation was slower than native u128 for both compilers here. For the scanner, the Cargo column comes from the dev comparison. The additional Cargo run on the O3 batch measured 0.0694 ms scanning and 1.0355 ms encoding. Its samples are in [the O3 transcript](out/o3-run.log).

The [summary](measurements/summary.json) records equality checks with the medians. Raw sample files are alongside it. These are execution times. Single build wall times, where collected, appear in `out/*.log`.

## Source and checks

- **Poseidon** uses an exact copy of `src/bin/bench.rs` as `src/main.rs` with `src/workloads` linked to the existing module. Each chain gets its original 2,000 warmup hashes. The decimal and raw chains agree internally, and the runner compares the digest, Merkle root, commitment and nullifier to Cargo. The original bench rounds each ns/hash to the nearest integer. The table multiplies that measurement by 200,000 and converts to ms. The tree timer includes construction and reading the root. It excludes leaf creation and path verification.
- **Groth16** uses a new driver for each crate. Both use `fs::read` for parameters and witness, call `prove_with_threads`, then write the original proof JSON to stdout with no trailing newline and the public JSON to a path. Only the proof call is timed, in ns on stderr. The original library already contains its scheduler. The faster crate's driver links `src/parallel.rs` to `src/bin/common/parallel.rs` so it uses that crate's existing scheduler. Both use scoped threads and joins. One thread is the serial path. Four includes the caller.
- **Field arithmetic** in the faster crate defaults to native u128 on this host. The separate radix29 Cargo package links to the same sources, tests and tools with its own target directory. It selects the alternate arithmetic used by the faster crate's Wasm default. Rattle needs both `--feature wisp_groth16/columns` and `--feature wisp_groth16/radix29` since it does not resolve Cargo feature dependencies.
- **Scanner** runs the original bench copied to main.rs. The checked-in `recovery.mjs` creates a fresh randomized synthetic fixture, so the runner shares one in-memory batch with Cargo and Rattle in each comparison. It compares every byte of the 24 encoded hits, including commitments and nullifiers. The recorded intervals are the fourth scan and fourth encode per process. The digest in each sample file identifies the output within that comparison. Fixtures vary between runs. No signature, ciphertext or decoded notes are persisted.
- **Tree** uses the reference test as main.rs, reading the path from argv, emitting all roots on one JSON line and timing only the 100,000-leaf builds on stderr. Both layouts run at 1, 2, 3, 33, 4,097 and 100,000 leaves. The driver checks every fixture sibling and direction, verifies paths, rejects corrupted paths and exercises the append assertions. The original Cargo benchmark remains available. Its allocation meter uses unsupported global allocator hooks and is outside this driver. No allocation counts are claimed.

Cargo test passed 9 Poseidon, 8 Groth16, 11 faster, 11 radix29, 3 scanner and 6 tree tests. Two more tests in each prover package are ignored by default. All Rattle builds of these sources succeeded on the first attempt. There were no compiler errors to work around and no fallback messages. The shared dialect files and original tests are retained. The drivers use Rattle's working Instant clock. No timer requires process startup subtraction. The original bench binaries are separate Cargo targets. No library functionality was removed.

At N = 200,000 the decimal and raw chains end at `2284553526613241244239316057626307722616356487223426625395063388310341590738`. The 4,096-leaf root is `17464237156004165800489586113893769087921536755190879007258976397339743313381`. The separate tree fixture roots are in [roots.json](measurements/roots.json).

## Prover fixture

This run did not open the real proving key (the real circuit2 run is in [../README.md](../README.md)). The measurements here use an in-memory snarkjs 0.7.6 setup for 1,000 successive squarings starting at 7, with a 1,024-point domain. This runs the actual prover on a smaller circuit. It gives no circuit2 timing or correctness result. The harness streams public test parameters through a pipe at `/dev/stdin` and reads the ordinary WTNS witness from the lane. The setup and blinders are deterministic test data, unsuitable for real proofs.

The baseline is the original Groth16 release executable with one thread, r = 123456789 and s = −987654321 in Fr. The harness checks its public result against the independently computed last square and verifies the proof. Every measured invocation must reproduce both JSON byte strings. For each configuration r = 424242 and s = −777777 must give different proof bytes, unchanged public signals and successful snarkjs verification. The two Cargo tests requiring existing circuit data stay ignored in each prover package.

## Reproduce

Run from this directory. The scripts use the supplied toolchain, sibling test tools and installed Node packages. No build or package operation runs in the compiler checkout.

```bash
export R=../../../rattle/src/rattle
NODE="node"
./tools/compile.sh poseidon dev
./tools/poseidon.sh poseidon/target/release/wisp_poseidon out/poseidon-dev
./tools/compile.sh groth16 dev
./tools/compile.sh faster dev
"$NODE" tools/synthetic.cjs dev groth16 faster
./tools/compile.sh scan dev
python3 tools/fixtures.py scan dev
./tools/compile.sh tree dev
python3 tools/fixtures.py tree dev
./tools/o3.sh
./tools/radix29.sh
python3 tools/summary.py
python3 tools/table.py
```

[build.sh](build.sh) adapts the provided example and lists every standard library root and dependency. Each invocation uses four threads. The default is dev. Adding `-O3` requests the release passes, as in the build rule with `o3 = True`. The separate `object` step accepts the same flag with serialized bodies. No profile data or whole-program flag was supplied. The compiler's own bootstrap level is independent of these flags. [tools/cargo.sh](tools/cargo.sh) runs offline tests and a release build of the same driver, keeping each original Cargo profile. The first Poseidon run interleaved the two executables over five pairs. The reproduction helper groups samples by executable.

## Checking buyback as a library

**All three contracts passed with the declared dependencies.** The complete run had 18 successful steps. The final three commands used the original library, specifications and proof file. The compiler emitted no diagnostics. [Full commands and output](measurements/check.log) are recorded with the dependency checks.

| Step | Wall seconds | Exit | Artifact |
|---|---:|---:|---|
| contracts | 6.49 | 0 | `out/check/buyback.contracts` |
| theorem | 7.98 | 0 | `out/check/buyback.theorem` |
| typing | 1.89 | 0 | `out/check/buyback.typing` |

```bash
export R=../../../rattle/src/rattle
python3 tools/check.py
```

The [checker script](tools/check.py) works from this folder. It reads the ordered logic definitions in `bazel/BUILD.bazel` and uses `bazel/hash_library.sh` on the sorted modules, including the existing bootstrap call table. The first 37 entries match the compiler's embedded manifest. The next four supply the remainder of the checked logic. It sets `ANTT_CACHE_DIR=out/check/antt` and puts the supplied AnTT release directory on PATH. The stage 2 driver checks proofs itself and keeps the logic and per-step caches inside `out/check`. The [command transcript](measurements/check.log) includes the expanded argument lists, diagnostics, exit codes and times. Successful silent steps have only an exit line.

The script reuses completed dependency outputs on a retry. Use a fresh `out/check` when changing the compiler or dependencies. It builds interfaces, layouts and contracts for the standard library dependencies, then checks the local buyback library with its own specifications and proofs. The `--untracked` flag matches the build rule for contract and theorem steps. The script passes no `--axiom` or `--unproved-module` flag. The benchmark main in the supplied package is marked unproved. A linked executable verdict would require a proved main and dependency theorems.

A second run checks the exact same source and proof files with only the core dependency, which supplies everything these integer functions use. After the core inputs exist, run `./tools/core-only.sh`. The [shorter transcript](measurements/core-only.log) shows the three successful commands. Contracts took 3.77 s, theorem 4.69 s and typing 1.34 s. The proof covers the original three functions together, with no selection filters.

| Function | Checked claim |
|---|---|
| `buyback_share` | When fee × 30 fits in u64, return floor(fee × 30 / 100), bounded by the fee. |
| `buy_size` | Bound the result by spendable funds, 1,000,000,000 and 1% of the pool. It must be zero or at least 20,000,000. |
| `minimum_out` | Return floor(quoted × 9,900 / 10,000). |

All three retain the crate's totality requirement. The compiler reported no goals to repair.

## Recheck saved results

Run `python3 tests/results.py` to compare saved medians with raw samples, the README table, tree fixture roots, scan fingerprints and the two sets of proof bytes. It checks the saved verification flags. Running `tools/synthetic.cjs` as above performs a fresh verification in memory. The original source trees compare cleanly with the copies except for the additional main files and module links.

For reproducing the exact Poseidon sampling order used here, after building both binaries, run this in a fresh measurements directory.

```bash
for i in {1..5}; do
  for exe in poseidon/target/release/wisp_poseidon out/poseidon-dev; do
    "$exe" 200000 12 >>"measurements/$(basename "$exe").jsonl"
  done
done
python3 tools/summary.py
```

The two Groth16 mains take positional arguments for parameter path, witness path, thread count, r, the positive magnitude of −s, and public output path. The unused `tools/prover.py` harness is for a separately authorized public fixture and was excluded from this run.
