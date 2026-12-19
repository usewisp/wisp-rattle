#!/bin/bash
set -euo pipefail
z=circuit2.zkey
w=run/test.wtns
cargo test
cargo test --test formats -- --ignored
cargo test --features radix29,split
cargo test --features columns,special-square,lazy,mixed
cargo clippy --all-targets --all-features -- -D warnings
cargo clippy --manifest-path wasm/Cargo.toml --release --target wasm32-unknown-unknown --all-features -- -D warnings
bash tools/build_wasm.sh
node tools/compare.mjs "$z" "$w" --wasm --save
bash tools/native.sh
