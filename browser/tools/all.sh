#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
for name in poseidon groth16; do
    bash tools/build.sh "$name"
    python3 tools/lift.py "$name"
done
bash tools/reference.sh
node tools/run.cjs
node tests/results.cjs
