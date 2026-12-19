#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/../$1"
export CARGO_BUILD_JOBS=3
# needs Node 24 on PATH
export NODE_PATH="${NODE_PATH:-node_modules}"
options=()
package=wisp_${1/faster/groth16}
if [[ $1 == radix29 ]]; then
    options+=(--features radix29)
    package=wisp_groth16
fi
cargo test --offline --quiet "${options[@]}" -- --test-threads=2
cargo build --offline --quiet --release --bin "$package" "${options[@]}"
