#!/usr/bin/env bash
set -euo pipefail
z=${1:?expected zkey and witness}
w=${2:?expected zkey and witness}
mkdir -p measurements run target
if [[ ${3:-} != --reuse-reference ]]; then
  for n in 1 2 4 8 single; do
    node tools/bench_reference.mjs "$z" "$w" "$n" | tee "measurements/ref-$n.jsonl"
  done
fi
cargo build --release --bins
for n in 1 2 4 8; do
  target/release/bench "$z" "$w" "run/native-$n" "$n" | tee "measurements/native-$n.jsonl"
done
bash tools/build_wasm.sh --features wasm-u128
cp wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm target/wide.wasm
node tools/bench_wasm.mjs "$z" "$w" run/wasm-wide 1 target/wide.wasm | tee measurements/wasm-wide.jsonl
bash tools/build_wasm.sh
for n in 1 2 4 8; do
  node tools/bench_wasm.mjs "$z" "$w" "run/wasm-$n" "$n" | tee "measurements/wasm-$n.jsonl"
done
node tools/compare.mjs "$z" "$w" --wasm --wide | tee measurements/fixed.txt
node tools/verify_matrix.mjs "$z" run/{native,wasm}-{1,2,4,8} run/wasm-wide | tee measurements/verified.jsonl
node tools/summary.mjs
