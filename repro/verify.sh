#!/bin/bash
set -euo pipefail
relative=no
if [[ ${1-} == --relative ]]; then relative=yes; shift; fi
if (( $# != 1 )); then echo "Usage: $0 [--relative] <path-to-wasm>" >&2; exit 2; fi
if [[ ! -f $1 ]]; then echo "Expected a regular WASM file" >&2; exit 2; fi
source "$(dirname -- "$0")/tools/rebuild.sh"
if ! cmp -- "$artifact" "$1"; then
    echo "FAIL: candidate differs from clean build ($expected)" >&2
    sha256sum -- "$1" >&2
    exit 1
fi
echo "PASS  $expected  byte-identical to clean build"
