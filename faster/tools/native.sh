#!/bin/bash
set -euo pipefail
z=circuit2.zkey
w=run/test.wtns
cargo build --release --bins
for n in 1 2 4 8; do
 target/release/bench "$z" "$w" "run/native-$n" "$n" | tee "measurements/native-$n.jsonl"
done
node tools/verify_matrix.mjs "$z" run/native-{1,2,4,8} | tee measurements/native-verified.jsonl
