#!/bin/bash
set -euo pipefail
# Run correctness checks independent of timings and reject duplicate proofs.
node tools/verify_matrix.mjs circuit2.zkey run/{snarkjs,previous,default,small,small-glv,default-sab,shift,shift-sab,native}-{1,2,4,8} run/split-{4,8} | tee measurements/verified.jsonl
cargo test
cargo test --features radix29,split
cargo test --features radix29,glv
cargo test --features columns,special-square,lazy,mixed
cargo clippy --all-targets --all-features -- -D warnings
cargo clippy --manifest-path wasm/Cargo.toml --release --target wasm32-unknown-unknown --all-features -- -D warnings
node tools/summary.mjs
