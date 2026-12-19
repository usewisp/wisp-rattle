# Sourced by build.sh and verify.sh. Leave the clean build in $artifact
# for the caller and remove it on exit. Never read the installed artifact.
root=$(cd -- "$(dirname -- "$0")" && pwd -P)
manifest=bccde85eaa99f2d09b6e96e086e93378d82781d622d6c4fd4b687d0ec7b0fa33
(cd "$root" && printf '%s  SOURCE.sha256\n' "$manifest" | sha256sum --quiet --strict -c -)
work=$(mktemp -d "$root/.rebuild.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
source_dir="$work/groth16"
mkdir -p "$work/home" "$work/tmp" "$source_dir"

version=$(sed -n 's/^channel = "\(.*\)"/\1/p' "$root/rust-toolchain.toml")
tc=${RUSTUP_HOME:-$HOME/.rustup}/toolchains/$version-x86_64-unknown-linux-gnu
if [[ ! -x $tc/bin/rustc || ! -x $tc/bin/cargo || ! -d $tc/lib/rustlib/wasm32-unknown-unknown/lib ]]; then
    echo "Preinstall Rust $version for x86_64-unknown-linux-gnu with wasm32-unknown-unknown in RUSTUP_HOME" >&2
    exit 1
fi
if [[ $("$tc/bin/rustc" -V) != 'rustc 1.98.1 (48a229cea 2026-09-01)' ||
      $("$tc/bin/cargo" -V) != 'cargo 1.98.1 (797e8a9bc 2026-08-05)' ]]; then
    echo 'Unexpected compiler or Cargo version' >&2
    exit 1
fi
(
    cd "$root"
    # Only these reviewed files enter the build. Even an untracked build.rs
    # in the checkout must not be picked up by Cargo.
    while read -r digest file; do
        cp --parents -- "$file" "$source_dir/"
    done < SOURCE.sha256
    cd "$source_dir"
    sha256sum --quiet --strict -c "$root/SOURCE.sha256"
    # Use the installed binaries directly. No rustup sync, registry, user
    # Cargo config, injected compiler flags or shared target directory.
    env -i PATH="$tc/bin:/usr/bin:/bin" HOME="$work/home" TMPDIR="$work/tmp" \
        LC_ALL=C TZ=UTC SOURCE_DATE_EPOCH=0 CARGO_INCREMENTAL=0 \
        RUSTC_WRAPPER="$root/tools/remap.sh" SOURCE_ROOT="$source_dir" \
        "$tc/bin/cargo" build --manifest-path wasm/Cargo.toml --release \
        --target wasm32-unknown-unknown --target-dir "$work/target" --frozen
)
artifact="$work/target/wasm32-unknown-unknown/release/wisp_wasm.wasm"
expected=1e5c596f95d3ab1b6078990b52ceef96d95f4d764c1bf4296abbf1c1a6f2dd46
actual=$(sha256sum < "$artifact")
if [[ ${actual%% *} != "$expected" ]]; then
    echo "Unexpected rebuild hash ${actual%% *}, expected $expected" >&2
    exit 1
fi
output=prover.wasm
if [[ $relative == yes ]]; then
    node "$root/tools/relative.mjs" "$artifact"
    expected=4eb4fc242496e14603b25b9c6f8d03c0081de4c50ffab38334f3344044fbd7fa
    output=prover.relative.wasm
fi
