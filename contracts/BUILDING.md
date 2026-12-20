# Building from the module root

Use x86-64 Linux with AVX2, GCC and Bazelisk as `bazel`. The version comes from Rattle's outside-module test. Keep the sibling AnTT and x86-model checkouts in the layout expected by Rattle. The only checkout setting here is the line marked `RATTLE_CHECKOUT` in `MODULE.bazel`. Run from this directory in Bash.

```bash
checkout=$(awk -F'"' '/# RATTLE_CHECKOUT/ {print $2}' MODULE.bazel)
test -x "$checkout/build/rattle"
```

## Verification

Run from the lane root. The offline wrapper uses Bazelisk 9.3.1, the populated local repository cache and a private output root in .build/. A normal writable setup can use `~/.local/bin/bazel` directly instead of `tools/check-bazel`. Use one command at a time.

```bash
tools/check-bazel build //buyback:buyback
tools/check-bazel build //field:field
tools/check-bazel build //poseidon:poseidon
tools/check-bazel build //example:example
tools/check-bazel build //sparse:sparse //optimized //notes //merkle //transfer
python3 -B tools/check-example.py
python3 -B tools/check-transfer.py
python3 -B tools/check-sparse.py
```

The example's exit status carries a byte of the hash. The test computes the byte separately from the static constants and compares it with the process status. The direct executable returns 151 on success for this input.

The transfer program returns 168 for a fixed path at position 33. The Python check reads the parameter words and uses integer dense hashes for the four-input commitment and all 26 parent hashes. The Python sparse check independently recomputes the witnesses and checks their matrix and offset coefficients. The library proof checks those same witnesses in AnTT.

## Random differential check

Use Cargo with Rust 2024 support. These commands keep Cargo output in this lane. The test compiles the sibling library as a path dependency, starts the linked Rattle executable and compares complete field outputs and booleans on 1,024 reproducible cases. The Rattle driver also compares all dense and sparse lanes for widths 2 through 5. Only synthetic values pass through the pipe.

```bash
tools/check-bazel build //differential
cargo run --manifest-path tools/differential/Cargo.toml --target-dir .build/diff --offline --locked --release -- bazel-bin/differential/differential
```

## Focused checks

Prepare each development target once before using the corresponding shortcuts in [PROVED.md](PROVED.md). Rebuild it when adding files or changing dependencies.

```bash
tools/check-bazel run //field:field.dev -- --only add
tools/check-bazel run //poseidon:poseidon.dev -- --only plain
tools/check-bazel run //buyback:buyback.dev -- --only buy_size
tools/check-bazel run //example:example.dev -- --only main
tools/check-bazel build //sparse:sparse.dev //optimized:optimized.dev //notes:notes.dev //merkle:merkle.dev //transfer:transfer.dev
tools/trial mul
CRATE=poseidon tools/trial hash4
CRATE=sparse tools/trial sparse
```

The shortcut runs Bazel's own development script in its runfiles. A trial can also check callees. Always use a build for the final verdict.

To replay a mutation, use the two strings on the first line of its log. The script changes the first occurrence in the specified function, runs a focused trial and restores the source. Run it alone and inspect the log to confirm a proof failure.

```bash
python3 tools/mutate.py step 'v3, d3' 'v3, d2'
CRATE=poseidon python3 tools/mutate.py plain 'r < 4' 'r < 3'
CRATE=sparse python3 -B tools/mutate.py sparse 'full(state, 3)' 'full(state, 2)'
tools/check-lemmas
```

The optimized partial rounds and affine proofs live in `//optimized`. The caller in `//sparse` proves the complete permutation. The lemma script runs eight substitutions in the affine proof, simulation and witnesses and then checks the restored source. Run mutation commands one at a time with no other builds running.

## Historical benchmarks

This lane contains the earlier buyback benchmark only. Benchmark builds are outside the proof and unnecessary for the checks above.

## Independent checks

```bash
python3 -B tools/check.py
```

This reads the sibling vectors, checks the constants, recomputes the parameter file in memory and compares Python arithmetic with the expected values. To refresh the checked-in tables after changing the sibling constants, run `python3 -B tools/parameters.py` and repeat the checks. The parameter generator writes only `poseidon/src/params.rt`. To recompute the affine witnesses, run `python3 -B tools/check-sparse.py --write` and rebuild `//sparse:sparse`. The checker verifies every witness against the original dense and compressed tables.

## Prover arithmetic

The Fq source specializes the existing Fr source, preserving the limb API. Check it with `python3 -B tools/fq.py`. To refresh from Fr, use `python3 -B tools/fq.py --write`. To regenerate the public exponent bits use `python3 -B tools/exponent.py`. The proofs check the constants.

Run these sequentially from the module root.

```bash
tools/check-bazel build //field //buyback //poseidon //example //optimized //sparse //notes //merkle //transfer //differential //fq //g1 //ntt //radix //scalar_mul //arithmetic //compare
python3 -B tools/check-arithmetic.py
cargo run --manifest-path tools/prover/Cargo.toml --target-dir .build/prover --offline --locked --release -- bazel-bin/compare/compare
```

The fixed program returns an exit byte. The Python check uses independent modular inversion and evaluates the cubic directly. The random test sends 1,024 cases to the linked Rattle driver, reads 108 field values per case, and checks every byte against the sibling prover. Inputs are generated in memory. An optional final count argument changes the size for debugging.

For focused checks and replay, run the following with no other build running. The scripts change one source at a time, restore it and write diagnostics to checks/. Run a normal build again after replay.

```bash
tools/check-bazel build //fq:fq.dev //g1:g1.dev //ntt:ntt.dev //radix:radix.dev //scalar_mul:scalar_mul.dev //arithmetic:arithmetic.dev //compare:compare.dev
CRATE=g1 tools/trial double
python3 -B tools/check-prover-mutations.py
tools/check-fq-lemmas
tools/check-prover-lemmas
CRATE=compare python3 -B tools/mutate.py main b11509c6e306460b b11509c6e306460a
```

The function mutation script accepts crate names to limit the replay. The lemma scripts cover individual mathematical statements. `compare` uses Rust dialect IO. Its manual proof checks the 16-point root precondition. Functional correctness of the test harness and the external Cargo library is outside the proof.

## Jacobian, inverse transform and coset checks

Build and run the same combined command and Cargo test as above. Run the following checks separately, with no concurrent builds. The certificate generator uses the local factor utility on public modulus-minus-one values. It rewrites only the certificate source. AnTT checks all the witnesses.

```bash
python3 -B tools/certificate.py
tools/check-bazel build //g1:g1.dev //radix:radix.dev
python3 -B tools/jacobian-mutations.py
tools/check-coset
tools/check-bazel build //g1 //radix //compare
```

The signed-window proofs are checked in the G1 target. The same mutation script covers the group and bucket proofs. Pass `group window` to replay just those two modules. The separate Cargo example checks each window against the sibling. It exercises full 256-bit patterns including all ones. The main comparison uses canonical Fr values for both randomizers.

```bash
tools/check-bazel build //scalar_mul:scalar_mul.dev //compare:compare.dev
tools/check-equation
tools/check-plan
tools/check-bazel build //scalar_mul //compare
cargo run --manifest-path tools/prover/Cargo.toml --target-dir .build/prover --offline --locked --release --example windows
cargo run --manifest-path tools/prover/Cargo.toml --target-dir .build/prover --offline --locked --release -- bazel-bin/compare/compare
```

## Prover and verifier extensions

Run from the module root. Each line below runs to completion before the next one starts. The first command builds the original 17 targets and all eight additions in one invocation, checks the theorem files and binary verdicts and runs the four independent exit checks.

```bash
tools/check-all-gaps
cargo run --offline --locked --release --manifest-path tools/prover/Cargo.toml --target-dir .build/prover --example gaps -- bazel-bin/exercise/exercise 1026
cargo run --offline --locked --release --manifest-path tools/prover/Cargo.toml --target-dir .build/prover --example gaps -- bazel-bin/buckets/buckets 1026 buckets
cargo run --offline --locked --release --manifest-path tools/prover/Cargo.toml --target-dir .build/prover --example gaps -- bazel-bin/paircheck/paircheck 1026 pair
```

The Cargo example reads only synthetic inputs. It uses both Cargo libraries and compiles the sibling sources inside test modules to expose private digit extraction, lines and the raw Miller loop. Keep the siblings in the layout shown in [Cargo.toml](tools/prover/Cargo.toml). The optional count defaults to 1,024. The recorded runs use 1,026 to include two fixed patterns in addition to 1,024 random scalars. The linked sample runs separately with `python3 -B tools/check-sample.py`.

To refresh only the public pairing constants, run `python3 -B tools/pairing-constants.py`. It writes the scan bits and the two ψ multipliers in pairing/. The proof checks the scan bits and exact integer bounds. The multiplier values belong to the specification.

To replay mutations, first prepare all development targets. The scripts run sequentially and restore the files after each substitution. Run the builds again after restoring. The norm script includes the batch script.

```bash
tools/check-bazel build //g1:g1.dev //radix:radix.dev //packed:packed.dev //prover:prover.dev //tower:tower.dev //pairing:pairing.dev //exercise:exercise.dev //sample:sample.dev
tools/check-norm
tools/check-packed
tools/check-iter
tools/check-path
tools/check-tower
tools/check-pairing
tools/check-linked
tools/check-all-gaps
```

## Wallet arithmetic

Use the same module root, wrapper and offline cache. Set `INTEGRATION` to the installed integration directory with its existing node_modules and `NODE` to the Node 24 executable. The comparison reads public source modules and sends synthetic values to a local binary. It needs neither a running service nor a funded account.

```bash
tools/check-money
"$NODE" tools/money/diff.mjs "$INTEGRATION"
```

[check-money](tools/check-money) requests the existing 25 targets and five additions in one build. It checks 30 theorem files, the ten linked verdicts and four exit checks. The test protocol uses little-endian 128-bit fields. Errors in the JS oracle are accepted only at specified refusal sites and converted to the matching sentinel. A mismatch stops the run. The optional second script argument replaces the random count for smoke tests. Boundary rows run first.

[reference.mjs](tools/money/reference.mjs) reads exact ranges from this checkout. The line ranges must be reviewed if the upstream modules move. The hook replaces only the identity module body during the platform import, to exclude unrelated key and wallet dependencies. Other source extractions are described in [FINDINGS.md](FINDINGS.md). The test never loads the full controller.

To replay mutations, run each line to completion before the next. The mutation tool edits a single function, runs its trial and restores the file before it checks the diagnostic. Optional crate or function arguments select a subset.

```bash
tools/check-bazel build //fees:fees.dev //triggers:triggers.dev //amounts:amounts.dev //schedule:schedule.dev
python3 -B tools/money-mutations.py
tools/check-money
```

After saving differential stdout to `checks/money-differential.log`, run `python3 -B tools/money/audit.py` to cross-check function names, the mutation manifest and diagnostics, the proof index and the recorded comparison list.
