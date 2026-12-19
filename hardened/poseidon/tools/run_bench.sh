# Run from the crate root. Optional argument selects a single implementation.
set -eu
mkdir -p measurements/runs
for name in ${1:-reference native scalar simd}; do
    case "$name" in
        reference) set -- node tools/bench_reference.mjs ;;
        native) set -- target/release/bench ;;
        scalar|simd) export WASM_FILE="wasm/target/$name.wasm"
                     set -- node tools/bench_wasm.mjs ;;
        *) exit 2 ;;
    esac
    for i in 1 2 3 4 5; do
        "$@" 200000 12 > "measurements/runs/$name-$i.json"
        cat "measurements/runs/$name-$i.json"
    done
done
