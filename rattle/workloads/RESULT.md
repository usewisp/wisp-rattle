# Stage 2 run log

Read the shared rules and dialect references. Using local copies and unproved builds with at most four compiler threads. Started with the unmodified Poseidon library and original bench as a driver. No correctness claim yet.

## Poseidon

The original bench and library built on the first attempt, with only the unproved-build notice. `./build.sh poseidon dev bin/bench.rs` took 19.773 s wall. The 500-iteration smoke test verified the path. Copied the bench to main.rs with a workloads symlink. Instant works. Running tests and five full samples.

Nine Cargo tests passed. First full run matched the Cargo digest, root, commitment and nullifier. The raw chain matched the decimal chain internally. Full results go in measurements/*.jsonl. Public Groth16 parameter file permission is pending because the shared rules prohibit key files.

Five pairs completed. Median decimal chain was 5153.0 ms dev vs 2138.8 ms release, raw 4977.4 vs 2074.4 ms, Merkle build 102.085 vs 42.689 ms. All equal. Started testing both prover copies. Rattle std has fs::read and the Rust dialect's thread::scope.

## Groth16

Both libraries compiled unchanged with a new fs::read driver. Cargo passed 19 tests across the two crates with four input-dependent tests ignored. To avoid opening existing key files, tools/synthetic.cjs constructed a fresh 1,000-squaring R1CS with snarkjs in memory, streamed public proving parameters over a pipe, and wrote an ordinary test witness. Fixed outputs match Cargo byte for byte, including public signals. The other blinder pair verified in snarkjs, with 1 and 4 threads. This measures the actual prover on a different circuit from circuit2. Starting scanner and tree.

## Scanner and tree

Both libraries and their drivers compiled unchanged on the first attempt. Scanner passed 3 Cargo tests. Both executables decoded the same ephemeral recovery fixture (37 records) into 24 hits and the entire 3576-byte encoding matched on each run. Tree passed 6 Cargo tests. Measuring all reference cases in the tree driver. tree/tools/meter.rs belongs only to the original Cargo bench and uses unsupported allocator hooks. The new driver checks the reference fixture without memory instrumentation.

All five runs matched across both tree layouts and all six sizes, including the 100000-leaf case, path elements and directions. Started stage 2 build -O3, without a profile, and rerunning the same checks. See out/*-O3.log for fallback notes.

## O3

Poseidon O3 passed all five checks. Decimal 2916.4 ms, raw 2791.2 ms and Merkle 58.057 ms, still slower than release. The faster crate uses the same native field multiplication by default, so added a separate radix29 build with both columns and radix29 enabled for the alternate implementation. Dev compiled on its first try.

Groth16, faster, radix29 and scanner O3 all passed. The 29-bit variant produced identical proof bytes but took longer here than native u128. A run of the scanner's Node fixture emitted the existing Wasm initialization deprecation warning and returned success. No Rattle fallback notices. Validated that the computed logic manifest begins with the 37 library entries stamped into the compiler. The proof script includes the extra four libraries named by the checked_logic rule.

## Buyback

O3 tree completed. Started library checks with a separate logic cache in out/check. Exact invocations, output and exit status are in measurements/check.log.

Stage 2 checked all 41 logic libraries (exit 0, 12.16 s) and wrote the core interface (exit 0, 23.26 s). Core contracts running. All 39 benchmark rows validated, covering 13 workloads at three compiler settings. The fixed proofs are identical across all three prover configurations and compiler settings, and so are the second proofs with their distinct blinder pair.

Core contracts passed after 136.56 s. First proof succeeded. All three original functions with the original specifications and proofs passed together using just core. The contracts step exited 0 after 3.77 s, theorem exited 0 after 4.69 s, typing exited 0 after 1.34 s. No open goal, no added axiom, no trial or selection filter. Full command lines are in measurements/core-only.log. Continuing with the original std dependency as well.

os, access, global, alloc and heap contracts passed. The std interface passed and its contracts are running. tests/results.py verified the 39 saved medians against their raw inputs and the README table, checked all 12 ELF outputs, rechecked the fixture roots and compared the recorded JSON for both blinder pairs across all builds.

## Final status

Success with the original dependency list too. The std contracts completed in 128.76 s. Buyback contracts, theorem and typing all exited 0 (6.49, 7.98, 1.89 s). All 18 steps in measurements/check.log exited 0. The checker accepted buyback_share, buy_size and minimum_out together without source or proof edits. This is library checking only. No verdict was requested for the supplied unproved benchmark main.

All 12 unproved binaries passed the comparisons described in README.md. The Groth16 checks used fresh in-memory test parameters for a synthetic circuit. The original circuit2 fixture remains unmeasured. O3 beat dev in each median and trailed Cargo release in 12 of 13 rows. The compact tree was slightly faster with O3 in this run. All requested files and supporting logs are in this folder.
