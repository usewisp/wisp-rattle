#!/bin/bash
set -euo pipefail
for name in "$@";do
 for n in 1 2 4 8;do
    node tools/lab.mjs matrix "$name" "$n" "${RUNS:-3}"
 done
 node tools/verify_matrix.mjs circuit2.zkey run/"$name"-{1,2,4,8} | tee "measurements/$name-verified.jsonl"
done
