#!/bin/sh
set -eu
cargo build --manifest-path wasm/Cargo.toml --release --target wasm32-unknown-unknown "$@"
