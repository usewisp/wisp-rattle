#!/usr/bin/env bash
set -euo pipefail
: "${NODE_PATH:?set NODE_PATH to the reference integration node_modules directory}"
cargo test --offline
cargo run --release --offline --bin bench > measurements/native.json
cargo build --offline --manifest-path wasm/Cargo.toml --release --target wasm32-unknown-unknown
node tests/faults.mjs
node tools/fixture.mjs
node tools/ranges.mjs
: > measurements/raw.jsonl
unset FIRST
for host in node chromium; do
  for kind in sdk sync; do
    for n in 10000 100000 1000000; do
      node tools/measure.mjs run "$host" "$kind" "$n" 5
    done
    node tools/measure.mjs run "$host" "$kind" 10000 5 paced
  done
done
node tools/report.mjs
