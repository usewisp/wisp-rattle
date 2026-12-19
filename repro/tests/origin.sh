#!/bin/bash
# Optional comparison against the local published Git objects and historical builds.
set -euo pipefail
cd "$(dirname -- "$0")/.."
public=../../public
commit=6252dccbf6cac298c7f8ecc758b7a2a727b3010a
tree=5dcddd33a90bdb046a7bbb2adaafacab98e98fc8
test "$(git -C "$public" rev-parse "$commit:groth16")" = "$tree"
sha256sum --quiet --strict -c SOURCE.sha256
while read -r digest file; do
    git -C "$public" cat-file blob "$commit:groth16/$file" | cmp - "$file"
    cmp "../groth16/$file" "$file"
done < SOURCE.sha256
git -C "$public" cat-file blob "$commit:groth16/tools/build_wasm.sh" | cmp - ../groth16/tools/build_wasm.sh
cmp wasm/prover.mjs ../site/dist/prover.mjs
echo "PASS  source inputs match Git tree $tree and this folder"
work=$(mktemp -d "$PWD/.origin.XXXXXXXX")
trap 'rm -rf -- "$work"' EXIT
mkdir "$work/home" "$work/tmp"
tc=${RUSTUP_HOME:-$HOME/.rustup}/toolchains/1.98.1-x86_64-unknown-linux-gnu
env -i PATH="$tc/bin:/usr/bin:/bin" HOME="$work/home" TMPDIR="$work/tmp" \
    "$tc/bin/cargo" build --manifest-path ../groth16/wasm/Cargo.toml --release \
    --target wasm32-unknown-unknown --target-dir "$work/target" --frozen -v 2>"$work/build.log" \
    || { cat "$work/build.log" >&2; exit 1; }
grep -q -- '-C metadata=59da39f2802d6202' "$work/build.log"
grep -q -- '-C metadata=9390e066ed690453' "$work/build.log"
release=wasm32-unknown-unknown/release/wisp_wasm.wasm
cmp "$work/target/$release" "../groth16/wasm/target/$release"
echo 'PASS  clean build at original source location matches raw release and metadata IDs'
node --input-type=module <<'JS'
import { readFileSync } from 'node:fs'
import { resolve } from 'node:path'
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
const bytes = readFileSync('../groth16/wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm')
const sha = b => createHash('sha256').update(b).digest('hex')
assert.equal(sha(bytes), '33f40d11ddd3ed59c334841563f1feacaa9756a6cf3881292c557ad93fc85ec5')
// Replay only releaseModule's prover substitution. No site build or disk writes.
const prefix = Buffer.from(resolve('..') + '/')
const positions = []
for (let pos = bytes.indexOf(prefix); pos !== -1; pos = bytes.indexOf(prefix, pos + prefix.length)) {
  assert.equal(bytes.toString('ascii', pos + prefix.length, pos + prefix.length + 7), 'groth16')
  positions.push(pos)
  bytes.write('./'.padStart(prefix.length), pos)
}
assert.deepEqual(positions, [127216, 127279, 127601, 127741])
assert(WebAssembly.validate(bytes))
assert(bytes.equals(readFileSync('../site/dist/prover.wasm')))
assert(bytes.equals(readFileSync('prover.wasm')))
assert.equal(sha(bytes), '1e5c596f95d3ab1b6078990b52ceef96d95f4d764c1bf4296abbf1c1a6f2dd46')
console.log('PASS  raw release + four site substitutions = site = clean rebuild')
JS
