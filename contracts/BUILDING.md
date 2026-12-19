# Building from the module root

Use x86-64 Linux with AVX2, GCC and Bazelisk as `bazel`. The version comes from Rattle's outside-module test. Keep the sibling AnTT and x86-model checkouts in the layout expected by Rattle. The only checkout setting here is the line marked `RATTLE_CHECKOUT` in `MODULE.bazel`. Run from this directory in Bash.

```bash
checkout=$(awk -F'"' '/# RATTLE_CHECKOUT/ {print $2}' MODULE.bazel)
test -x "$checkout/build/rattle"
```

## Verification

Run from this folder. The offline wrapper uses Bazelisk 9.3.1, the populated local repository cache and a private output root in .build/. A normal writable setup can use `~/.local/bin/bazel` directly instead of `tools/check-bazel`. Use one command at a time.

```bash
tools/check-bazel build //buyback:buyback
tools/check-bazel build //field:field
tools/check-bazel build //poseidon:poseidon
tools/check-bazel build //example:example
python3 -B tools/check-example.py
```

The example's exit status carries a byte of the hash. The test computes the byte separately from the static constants and compares it with the process status. The direct executable returns 151 on success for this input.

## Focused checks

Prepare each development target once before using the corresponding shortcuts in [PROVED.md](PROVED.md). Rebuild it when adding files or changing dependencies.

```bash
tools/check-bazel run //field:field.dev -- --only add
tools/check-bazel run //poseidon:poseidon.dev -- --only plain
tools/check-bazel run //buyback:buyback.dev -- --only buy_size
tools/check-bazel run //example:example.dev -- --only main
tools/trial mul
CRATE=poseidon tools/trial hash4
```

The shortcut runs Bazel's own development script in its runfiles. A trial can also check callees. Always use a build for the final verdict.

To replay a mutation, use the two strings on the first line of its log. The script changes the first occurrence in the specified function, runs a focused trial and restores the source. Run it alone and inspect the log to confirm a proof failure.

```bash
python3 tools/mutate.py step 'v3, d3' 'v3, d2'
CRATE=poseidon python3 tools/mutate.py plain 'r < 4' 'r < 3'
```

The independent optimized implementation moved to `sparse::sparse`. Its contract remains open. Reproduce that failure with `tools/check-bazel run //sparse:sparse.dev -- --only sparse`. A wildcard build includes this open target.

## Unproved O3 binaries

The following are historical benchmark notes. Only buyback_bench is present as a benchmark target in this folder. Each binary sets `proved = False` and `o3 = True`. Rattle's Bazel rule invokes `build --unproved -O3` for that combination. These builds provide no safety or correctness guarantee.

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
