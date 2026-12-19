#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
R=${R:?set R to a Rattle checkout}
mkdir -p target
libs=()
for spec in core os,core access,core,os global,core alloc,core,global heap,core,access,os std,core,access,alloc,global,heap,os; do
    name=${spec%%,*}
    libs+=("$name=$R/library/$name/src/lib.rt${spec#"$name"}")
done
exec "$R/build/rattle" build --unproved --threads 4 -O3 --crate-name driver --output target/bench-rattle \
    --library-crates core,os,access,heap,global,alloc,std "${libs[@]}" \
    "wisp_verify=src/lib.rs,core,std" "driver=src/bin/bench.rs,core,std,wisp_verify"
