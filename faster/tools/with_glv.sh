#!/bin/bash
set -euo pipefail
bash tools/build_wasm.sh --features glv
cp wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm run/glv.wasm
bash tools/build_wasm.sh
MODULE=run/glv.wasm bash tools/matrix.sh small-glv
