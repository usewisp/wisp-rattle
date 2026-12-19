#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
target=wasm32-unknown-unknown
cargo build --lib --offline --release --target "$target" --features radix29
rustc --edition=2024 --target "$target" -C opt-level=3 -C lto -C panic=abort --crate-type cdylib \
    --extern wisp_verify="target/$target/release/libwisp_verify.rlib" tools/wasm.rs -o target/verify.wasm
