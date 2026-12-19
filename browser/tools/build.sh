#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
R=${R:-../../../rattle/src/rattle}
mkdir -p out
driver=tools/$1.rs
lib=$1
if [[ $1 == staged ]]; then lib=groth16; fi
if [[ $1 == poseidon ]]; then driver=src/bin/bench.rs; fi
libs=()
for spec in core os,core access,core,os global,core alloc,core,global heap,core,access,os std,core,access,alloc,global,heap,os; do
    name=${spec%%,*}
    libs+=("$name=$R/library/$name/src/lib.rt${spec#"$name"}")
done
"$R/build/rattle" build --unproved --threads 4 -O3 --crate-name driver --output "out/$1" \
    --library-crates core,os,access,heap,global,alloc,std "${libs[@]}" \
    "wisp_$lib=../$lib/src/lib.rs,core,std" "driver=$driver,core,std,wisp_$lib"
