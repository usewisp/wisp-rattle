#!/bin/bash
set -euo pipefail
bash tools/build_wasm.sh --features split
for n in 4 8; do
 node tools/lab.mjs matrix split "$n" 3
done
node tools/verify_matrix.mjs circuit2.zkey run/split-{4,8} | tee measurements/split-verified.jsonl
bash tools/build_wasm.sh
node tools/lab.mjs paired ablation
