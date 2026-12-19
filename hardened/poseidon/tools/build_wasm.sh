set -eu
variant=${1:-scalar}
set --
features="-simd128,-bulk-memory"
case "$variant" in
    scalar) ;;
    simd) features="+simd128,+bulk-memory" ;;
    wide) set -- --features wide-mul ;;
    *) exit 2 ;;
esac
RUSTFLAGS="-C target-feature=$features" cargo build --offline --release \
  --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown "$@"
cp wasm/target/wasm32-unknown-unknown/release/wisp_poseidon_wasm.wasm "wasm/target/$variant.wasm"
