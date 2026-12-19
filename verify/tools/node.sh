#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
mkdir -p target/tmp
export TMPDIR="$PWD/target/tmp"
export NODE_PATH="${NODE_PATH:-node_modules}"
exec node "$@"
