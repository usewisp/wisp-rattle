#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
export PYTHONDONTWRITEBYTECODE=1
bash tools/all.sh >&2
bash tools/build.sh staged
python3 tests/reject.py
variants=(baseline flags stack calls product vectors)
for variant in "${variants[@]}"; do
    python3 tools/lift.py staged "$variant"
done
node tests/fuzz.cjs "${variants[@]}" >&2
node tools/assets.cjs
node tools/pack.cjs
node tools/race3.cjs --experiments
node tests/race3.cjs --experiments
