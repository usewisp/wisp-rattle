#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
: "${NODE_PATH:?Set NODE_PATH to the integration node_modules directory}"
node -e 'if(process.versions.node.split(".")[0]!=="24")throw Error("Node 24 required")'
cargo test --offline -- --test-threads=1
cargo build --offline --release
cargo build --offline --manifest-path wasm/Cargo.toml --release --target wasm32-unknown-unknown
node tools/check-wasm.mjs
rustc --edition=2024 -O --extern wisp_scan=target/release/libwisp_scan.rlib tools/aes-cost.rs -o target/aes-cost
target/aes-cost > measurements/aes-ns.txt
node tools/measure.mjs
node tools/report.mjs
