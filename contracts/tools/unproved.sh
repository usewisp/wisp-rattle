#!/usr/bin/env bash
# Run from the module root. Only Bazel supplies the standard library.
set -euo pipefail
checkout=$(awk -F'"' '/# RATTLE_CHECKOUT/ {print $2}' MODULE.bazel)
compiler="$checkout/build/rattle"
test -x "$compiler" || { echo "Missing $compiler" >&2; exit 1; }

case "${1:-}" in
    buyback)
        crates=(buyback=buyback/src/lib.rt,core,std
                buyback_bench=buyback/src/main.rt,core,buyback,std) ;;
    field)
        crates=(field=field/src/lib.rt,core,std
                field_bench=bench/src/field.rt,core,field,std) ;;
    poseidon)
        crates=(field=field/src/lib.rt,core,std
                poseidon=poseidon/src/lib.rt,core,field,std
                poseidon_bench=bench/src/poseidon.rt,core,field,poseidon,std) ;;
    *) echo "Usage: bash tools/unproved.sh {buyback|field|poseidon}" >&2; exit 2 ;;
esac

bazel build --output_groups=code @rattle//library/{core,os,access,heap,global,alloc,std}
bin=$(bazel info bazel-bin)
shopt -s nullglob
libraries=("$bin"/external/rattle*/library/core/core.rti)
if (( ${#libraries[@]} != 1 )); then
    echo "Expected one external Rattle library under $bin. Use the Bazel binary targets instead." >&2
    exit 1
fi
library=${libraries[0]%/core/core.rti}
interfaces=()
for name in core os access heap global alloc std; do
    interfaces+=("$name=$library/$name/$name.rti")
done
mkdir -p out
"$compiler" build --unproved -O3 --crate-name "${1}_bench" --output "out/${1}_bench" \
    --library-crates core,os,access,heap,global,alloc,std "${interfaces[@]}" "${crates[@]}"
