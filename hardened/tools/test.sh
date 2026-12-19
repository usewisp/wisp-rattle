#!/bin/bash
set -euo pipefail
mkdir -p measurements
suffix=
if [[ ${1:-} == --release ]]; then suffix=-release; fi
for d in groth16 poseidon scan; do
    (cd "$d" && cargo test --offline --quiet "$@" -- --test-threads=1) | tee "measurements/test-$d$suffix.txt"
done
