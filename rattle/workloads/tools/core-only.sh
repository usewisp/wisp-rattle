#!/usr/bin/env bash
# Reuse only the completed generic logic and core inputs for this library.
set -eu
cd "$(dirname "$0")/.."
test -s out/check/core.contracts
mkdir -p out/core-only
for input in out/check/{logic,core.rti,core.rtc,core.contracts,core.contracts.below,core.contracts.layouts,core.contracts.records}; do
    target="out/core-only/${input##*/}"
    if [[ ! -e "$target" ]]; then ln -s "../check/${input##*/}" "$target"; fi
done
python3 tools/check.py --core-only
