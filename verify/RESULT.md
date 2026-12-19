# Verification status

* All 1,570 snarkjs 0.7.6 verdicts matched under release rustc, final Rattle -O3 --unproved, Node Wasm and Chromium Wasm. 754 accepted, 816 rejected. Each synthetic circuit contributed 250 independent random proofs and 250 random invalid cases plus targeted mutations. Also ran the seven-signal public fixture.
* The final build also matched every prepared verdict in all four environments. Both native executables passed 84 batch assertions each. Native five-sample timings and full replay counts are in measurements/native.json.
* cargo test --offline --release passed 5/5 including bilinearity, non-degeneracy, optimized exponent equivalence, boundary rejection, subgroup checks and batch behavior.
* No known unsupported dialect feature used in the library. No proofs or audit. Variable-time. The external Wasm adapter is rustc-only.
* The JS adapter passed Node boundary tests and a Chromium integration check.

## Measurements complete

[README](README.md) contains reproduction commands, full tables and measurement boundaries. The [summary](measurements/summary.json) and raw [host](measurements/hosts.json) and [native](measurements/native.json) files include all four signal counts.

For the seven-signal public proof the native medians were 1.936 ms under rustc and 2.170 ms under Rattle. Prepared verification took 1.584 and 1.776 ms respectively. Chromium Wasm took 10.40 ms including module load and the first key parse and check, 4.50 ms warm and 3.70 ms prepared. Chromium snarkjs took 192.30 ms cold and 12.20 ms warm. Warm Node Wasm took 4.50 ms and prepared Node Wasm took 3.58 ms. Node snarkjs took 291.77 ms cold and 10.63 ms warm.

No known failing checks. This lane stops at a standalone verifier and adapter. No wallet or chain integration, independent audit, formal proofs, timing-leak testing, mobile tests or Wasm batch measurements. Batch soundness requires fresh, unpredictable caller-supplied verifier weights. The external Wasm export attributes and thread-local host buffer are outside the Rattle crate. Rattle compiled the same native driver and library as rustc with no workarounds for unsupported syntax.
