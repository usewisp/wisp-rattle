#!/bin/bash
set -euo pipefail
relative=no
if [[ ${1-} == --relative ]]; then relative=yes; shift; fi
if (( $# )); then echo "Usage: $0 [--relative]" >&2; exit 2; fi
source "$(dirname -- "$0")/tools/rebuild.sh"
chmod 644 "$artifact"
mv -fT -- "$artifact" "$root/$output"
(cd "$root" && sha256sum "$output")
