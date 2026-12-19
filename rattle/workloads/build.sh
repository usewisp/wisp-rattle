#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
R=${R:-/path/to/rattle}
program=$1
mode=${2:-dev}
lib=wisp_${program/faster/groth16}
driver=${3:-main.rs}
args=()
case $mode in
  dev) ;;
  O3) args=(-O3) ;;
  *) exit 2 ;;
esac
if [[ $program == radix29 ]]; then
    lib=wisp_groth16
    args+=(--feature "$lib/columns" --feature "$lib/radix29")
fi
mkdir -p out
libs=()
for spec in core os,core access,core,os global,core alloc,core,global heap,core,access,os std,core,access,alloc,global,heap,os; do
    name=${spec%%,*}
    libs+=("$name=$R/library/$name/src/lib.rt${spec#"$name"}")
done
exec "$R/build/stage2/rattle" build --unproved --threads 4 "${args[@]}" --crate-name driver --output "out/$program-$mode" \
    --library-crates core,os,access,heap,global,alloc,std "${libs[@]}" \
    "$lib=$program/src/lib.rs,core,std" "driver=$program/src/$driver,core,std,$lib"
