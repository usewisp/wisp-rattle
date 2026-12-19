#!/bin/bash
set -eu
stage=$1
dir=target/$stage
mkdir -p "$dir"
args=()
if [ "$stage" != after ]; then python3 tools/stages.py "$stage"; fi
for d in groth16 poseidon scan; do
  src=$d/src/lib.rs
  if [ "$stage" != after ]; then src=$dir/$src; fi
  name=wisp_$d
  overflow=no
  if [ "$d" = scan ]; then overflow=yes; fi
  rustc --edition 2024 -C overflow-checks=$overflow -O --crate-type rlib --crate-name "$name" "$src" -o "$dir/lib$name.rlib"
  args+=(--extern "$name=$dir/lib$name.rlib")
done
rustc --edition 2024 -O tools/cost.rs "${args[@]}" -o "$dir/cost"
if [ "$stage" = after ]; then
  rustc --edition 2024 -O -C overflow-checks=yes tools/volume.rs "${args[@]}" -o "$dir/volume"
fi
