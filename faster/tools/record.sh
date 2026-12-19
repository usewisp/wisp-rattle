#!/bin/bash
set -euo pipefail
mkdir -p run measurements
node tools/make_witness.mjs circuit2.wasm run/test.wtns
bash tools/profile.sh
bash tools/check.sh
bash tools/matrix.sh snarkjs previous default small default-sab shift shift-sab
bash tools/variants.sh
for layout in 1 2 4 12 22; do
 MODULE=run/tables.wasm node tools/lab.mjs trial tables "$layout" 3
done
bash tools/extra.sh
bash tools/with_glv.sh
bash tools/recheck.sh
node tools/summary.mjs
