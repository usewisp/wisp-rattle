#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="$PWD/out/target"
export RUSTFLAGS="--remap-path-prefix=$HOME=~"
for name in poseidon groth16; do
    cargo build --offline --locked --manifest-path "../$name/wasm/Cargo.toml" --release --target wasm32-unknown-unknown
done
cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/wisp_poseidon_wasm.wasm" out/rust-poseidon.wasm
cp "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/wisp_wasm.wasm" out/rust-groth16.wasm
cargo build --offline --release --bin bench
cp "$CARGO_TARGET_DIR/release/bench" out/rust-native
cargo clean --offline --manifest-path ../poseidon/wasm/Cargo.toml --target-dir "$CARGO_TARGET_DIR"
