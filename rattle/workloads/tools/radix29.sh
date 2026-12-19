#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
for mode in dev O3; do
  ./tools/compile.sh radix29 "$mode"
  "node" tools/synthetic.cjs "$mode" radix29
done
