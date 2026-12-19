#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
mode=${2:-dev}
mkdir -p out
if [[ $mode = dev ]]; then
    ./tools/cargo.sh "$1" >"out/$1-test.log" 2>&1 || { tail -60 "out/$1-test.log"; exit 1; }
fi
/usr/bin/time -f 'wall %e s, max RSS %M KiB' ./build.sh "$1" "$mode" >"out/$1-$mode.log" 2>&1 || { head -60 "out/$1-$mode.log"; exit 1; }
tail -4 "out/$1-$mode.log"
