#!/bin/bash
set -euo pipefail
mkdir -p measurements target
for variant in wide default; do
    args=()
    if [ "$variant" = wide ]; then args=(--features wasm-u128); fi
    (cd groth16 && bash tools/build_wasm.sh --offline "${args[@]}")
    cp groth16/wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm "target/$variant.wasm"
done
node tools/proof.mjs > measurements/proof.json
(
 cd scan
 cargo build --release --offline --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
 node tools/check-wasm.mjs | tee ../measurements/test-scan-wasm.txt
)
(
 cd poseidon
 for mode in scalar wide simd; do
    bash tools/build_wasm.sh "$mode"
    WASM_FILE=wasm/target/$mode.wasm node tools/test_wasm.mjs > "../measurements/poseidon-$mode.json"
 done
)
