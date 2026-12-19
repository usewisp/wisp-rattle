#!/bin/bash
set -eu
seconds=${1:-600}
out=${2:-measurements}
mkdir -p "$out" target
python3 tools/vectors.py >target/field.bin
bash tools/build.sh after
jobs=()
for suite in field curve msm ntt formats scan poseidon; do
    timeout "$((seconds+30))" target/after/volume "$suite" "$seconds" > "$out/$suite.json" &
    jobs+=("$!")
done
failed=0
for pid in "${jobs[@]}"; do wait "$pid" || failed=1; done
exit "$failed"
