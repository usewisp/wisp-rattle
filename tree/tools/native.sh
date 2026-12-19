#!/bin/bash
set -eu
cargo build --offline --release --bin bench
for n in 100000 1000000; do
  for mode in full compact; do
    for w in 1 2 4 8; do
      target/release/bench "$n" "$w" "$mode"
    done
  done
  for k in 1000 20000; do
    target/release/bench "$((n+k))" 8 full
  done
done
for mode in full compact; do
  target/release/bench 1000000 8 "$mode" reserve
done > measurements/reserved.jsonl
target/release/bench 1000000 1 compact late > measurements/late.jsonl
