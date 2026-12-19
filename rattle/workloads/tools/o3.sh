#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
for p in poseidon groth16 faster scan tree; do
  ./tools/compile.sh "$p" O3
  case "$p" in
    poseidon) ./tools/poseidon.sh out/poseidon-O3 ;;
    faster) "node" tools/synthetic.cjs O3 groth16 faster ;;
    scan|tree) python3 tools/fixtures.py "$p" O3 ;;
  esac
done
