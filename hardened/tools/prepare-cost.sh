#!/bin/bash
set -eu
for stage in before fields group unfiltered msm auth after; do
    bash tools/build.sh "$stage"
    if [ "$stage" != before ]; then
        cmp <(target/before/cost fixture) <(target/"$stage"/cost fixture)
    fi
done
for d in groth16 poseidon scan; do
    dest=target/before/$d
    mkdir -p "$dest/wasm"
    cp "../$d/Cargo.toml" "../$d/Cargo.lock" "$dest/"
    cp -R "../$d/wasm/src" "../$d/wasm/Cargo.toml" "../$d/wasm/Cargo.lock" "$dest/wasm/"
    cargo build --offline --release --manifest-path "$dest/wasm/Cargo.toml" --target wasm32-unknown-unknown
done
for d in poseidon scan; do
    cargo build --offline --release --manifest-path "target/before/$d/Cargo.toml" --bin bench
    cargo build --offline --release --manifest-path "$d/Cargo.toml" --bin bench
done
