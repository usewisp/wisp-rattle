#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
for exe; do
  path=measurements/$(basename "$exe").jsonl
  for i in {1..5}; do "$exe" 200000 12; done >"$path"
done
python3 tools/summary.py
