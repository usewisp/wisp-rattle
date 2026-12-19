#!/bin/bash
set -euo pipefail
cd "$(dirname -- "$0")/.."
export RUSTUP_HOME=${RUSTUP_HOME:-$HOME/.rustup}
work=$(mktemp -d "$PWD/.test.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
a="$work/a"
b="$work/a different checkout"
for dir in "$a" "$b"; do
    mkdir -p "$dir/home"
    cp -R Cargo.* src wasm tools build.sh verify.sh SOURCE.sha256 rust-toolchain.toml "$dir/"
    (
        cd "$dir"
        export HOME="$dir/home" RUSTFLAGS='--cfg should_be_ignored' CARGO_PROFILE_RELEASE_OPT_LEVEL=0
        ./build.sh
        ./build.sh --relative
    )
done
cmp "$a/prover.wasm" "$b/prover.wasm"
cmp "$a/prover.relative.wasm" "$b/prover.relative.wasm"
"$a/verify.sh" "$b/prover.wasm"
"$b/verify.sh" --relative "$a/prover.relative.wasm"
# The candidate may itself be the normal output path. Never overwrite it.
printf '\000' >> "$a/prover.wasm"
if "$a/verify.sh" "$a/prover.wasm"; then exit 1; fi
test "$(wc -c < "$a/prover.wasm")" = 141680
printf '\n' >> "$b/src/lib.rs"
if "$b/verify.sh" "$b/prover.wasm"; then exit 1; fi
echo 'PASS  two checkouts and homes, both profiles, altered candidate and source rejected'
