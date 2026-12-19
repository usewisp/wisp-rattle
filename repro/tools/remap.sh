#!/bin/bash
set -euo pipefail
# Cargo probes rustc before compiling. Only rewrite the two release crate invocations.
if [[ ${2-} != --crate-name ]]; then exec "$@"; fi
case "$3" in
    wisp_groth16) id=59da39f2802d6202 ;;
    wisp_wasm)    id=9390e066ed690453 ;;
    *) exec "$@" ;;
esac
args=("$@")
for i in "${!args[@]}"; do
    if [[ ${args[i]} == metadata=* && ${args[i-1]} == -C ]]; then
        args[i]="metadata=$id"
        # The site's relative prefix was padded to 41 bytes, including "./".
        exec "${args[@]}" "--remap-path-prefix=$SOURCE_ROOT=$(printf '%39s' '')./groth16"
    fi
done
echo 'Missing Cargo metadata flag' >&2
exit 1
