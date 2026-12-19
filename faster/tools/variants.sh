#!/bin/bash
# Keep ablations isolated from the main build.
set -eu
mkdir -p run/ablation/wasm
cp -r src Cargo.* run/ablation/
cp -r wasm/src wasm/Cargo.* run/ablation/wasm/
build(){
 cargo build --manifest-path run/ablation/wasm/Cargo.toml --target wasm32-unknown-unknown --release --no-default-features --features "$2"
 cp run/ablation/wasm/target/wasm32-unknown-unknown/release/wisp_wasm.wasm "run/$1.wasm"
}
build plan-radix29 radix29
build plan-radix29,glv radix29,glv
# Restore the original transform for arithmetic-only comparisons.
sed -i 's/let plan = CosetPlan::new(key.domain_size())?;/let plan = ();/;s/plan: \&CosetPlan,/_plan: \&(),/;s/plan.transform(v)?/crate::ntt::odd_coset(v)?/;/^    ntt::CosetPlan,/d' run/ablation/src/prove.rs
sed -i 's/prove::planned(key, witness, r, s, plan)/prove::prove(key, witness, r, s)/;s/if let Some(plan) = \&state.plan/if state.plan.is_some()/' run/ablation/wasm/src/lib.rs
build tables ''
for flags in columns radix29 special-square lazy mixed; do build "$flags" "$flags"; done
