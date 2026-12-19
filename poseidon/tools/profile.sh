set -eu
mkdir -p target
rustc --edition=2024 -O tools/profile.rs -o target/profile
target/profile
rustc --edition=2024 -O --target wasm32-unknown-unknown --crate-type cdylib tools/profile.rs -o target/profile.wasm
node tools/profile.mjs
