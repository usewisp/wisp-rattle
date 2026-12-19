# Building from the module root

Use x86-64 Linux with AVX2, GCC and Bazelisk as `bazel`. The version comes from Rattle's outside-module test. Keep the sibling AnTT and x86-model checkouts in the layout expected by Rattle. The only checkout setting here is the line marked `RATTLE_CHECKOUT` in `MODULE.bazel`. Run from this directory in Bash.

```bash
checkout=$(awk -F'"' '/# RATTLE_CHECKOUT/ {print $2}' MODULE.bazel)
test -x "$checkout/build/rattle"
```

Wait for the bootstrap if this exits nonzero. For an offline build, Bazel and its dependencies must already be cached. It checks the logic and standard library in this module. Run the builds one at a time.

## 1. Buyback

```bash
bazel build //buyback:buyback
bazel run //buyback:buyback.dev -- --only buy_size
bazel run //buyback:buyback.dev
```

A successful proved build should return zero, usually with no proof messages. The target is a library. An open goal prints the required proposition with the facts in scope. Check the generated name of the threshold branch and its two cases first if the explicit answer fails. Each incremental command runs once and reuses its previous cache. On success expect `buyback passes its trial` with a reminder that only a build gives a verdict. After editing, rerun the full `bazel build` command.

## 2. Field

```bash
bazel run //field:field.dev -- --only add
bazel run //field:field.dev -- --only sub
bazel run //field:field.dev -- --only neg
bazel run //field:field.dev -- --only step
bazel run //field:field.dev -- --only montgomery
bazel run //field:field.dev
bazel build //field:field
```

Expect open goals, at least for the three explicit holes. A prefix narrows the functions being checked. Shared AnTT declarations can still prevent a focused check. Compare emitted goals with `field/proofs/Arithmetic.antt` and use the lemmas in `Montgomery.antt`. Finish with a successful whole-library build before attempting a proved dependent.

## 3. Poseidon

```bash
bazel run //poseidon:poseidon.dev -- --only dot
bazel run //poseidon:poseidon.dev -- --only plain
bazel run //poseidon:poseidon.dev -- --only sparse
bazel run //poseidon:poseidon.dev
bazel build //poseidon:poseidon
```

Expect a dependency failure while field proofs remain open. Then expect table, loop and permutation goals. No target admits a hole or adds an axiom. Use exit status to judge each full build. Old outputs can survive failures.

## Unproved O3 binaries

These targets are independent of proof progress. Each binary sets `proved = False` and `o3 = True`. Rattle's Bazel rule invokes `build --unproved -O3` for that combination. These builds provide no safety or correctness guarantee.

```bash
bazel build //buyback:buyback_bench && bazel-bin/buyback/buyback_bench 1000
bazel-bin/buyback/buyback_bench 10000000
bazel build //bench:field_bench && bazel-bin/bench/field_bench
bazel build //bench:poseidon_bench && bazel-bin/bench/poseidon_bench
```

For the explicit compiler command, the script builds the seven standard library interfaces with Bazel, locates them under the external repository in `bazel-bin`, then passes the source roots to `build --unproved -O3`.

```bash
bash tools/unproved.sh buyback && out/buyback_bench 10000000
bash tools/unproved.sh field && out/field_bench
bash tools/unproved.sh poseidon && out/poseidon_bench
```

Expect one JSON line with numeric `n`, string `checksum` and numeric `ns_per_iteration`. These checksum predictions come from Python. No timing has been measured.

| Driver | Iterations | Expected checksum |
|---|---:|---:|
| buyback_bench | 1,000 | 740330646306677129 |
| buyback_bench | 10,000,000 (default) | 12912906802303933703 |
| field_bench | 100,000 | 9631797186971656690 |
| poseidon_bench | 1,000 | 12245689821922308028 |

Buyback reproduces the supplied xorshift workload. Field iterates `17*(x+17)^2+17` in Fr starting at 3. Poseidon compares all three lanes for one dense and sparse permutation of `[0,1,2]`, then times repeated sparse permutations from that state. The last two drivers print the low canonical limb of the field result or first lane.

## Independent checks

```bash
python3 -B tools/check.py
```

This reads the sibling vectors, checks the constants, recomputes the parameter file in memory and compares Python arithmetic with the expected values. To refresh the checked-in tables after changing the sibling constants, run `python3 -B tools/parameters.py` and repeat the checks. The generator writes only `poseidon/src/params.rt`.
