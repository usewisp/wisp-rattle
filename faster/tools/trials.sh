#!/bin/bash
set -eu
for flags in "$@"; do
 bash tools/build_wasm.sh --no-default-features --features "$flags"
 cp wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm "run/$flags.wasm"
done
for flags in "$@"; do
 MODULE="run/$flags.wasm" node tools/lab.mjs trial "$flags" 1 3
done
