# Compiled by Rattle

## The prover, compiled by Rattle, on WiSP's live circuit

The Groth16 prover in [`../groth16`](../groth16), built unchanged by Rattle's own compiler at `-O3`, proving WiSP's live
transfer circuit (33,862 wires, 16 MB proving key). Median of five runs, proof time only, on an idle AMD Ryzen 9 5950X.

| Threads | Today (snarkjs 0.7.6, Node 24) | Compiled by Rattle | | Same source, rustc 1.98 |
|---|---:|---:|---:|---:|
| 1 | 4,154 ms | 891 ms | 4.7x | 749 ms |
| 4 | 1,375 ms | 240 ms | 5.7x | 218 ms |
| 8 | 902 ms | 155 ms | 5.8x | 127 ms |

With the randomness fixed, the Rattle build and the rustc build write the same proof, byte for byte, at every thread
count, and snarkjs's verifier accepts it. These builds are `--unproved`: compiled by Rattle, not yet checked against
contracts. What is proved so far is in [`../contracts`](../contracts/PROVED.md).

All five libraries (note hashing, prover, faster prover, scanner, tree) compiled with Rattle without a source change;
12 executables match the rustc builds on every output. Timings, drivers and scripts: [`workloads/`](workloads).
Rattle at `-O3` runs these between 0.98x and 1.36x the time of rustc.

## The first code compiled by Rattle

The first WiSP code built by Rattle's own compiler, not by rustc.

`buyback/` holds the three integer rules behind WiSP's fee buyback (the share of each fee, the size of each buy, the least
it will accept for a quote). `bench/` runs them over 100,000,000 pseudo-random inputs and prints a checksum.

| Build | Checksum | Time for 100,000,000 evaluations |
|---|---|---:|
| Today's code (JavaScript BigInt, Node 24) | 14814520035280605705 | 7.99 s |
| Rattle (`rattle build --unproved`, stage-2 compiler) | 14814520035280605705 | 0.64 s |
| rustc 1.98 `--release`, same source | 14814520035280605705 | 0.62 s |

Same answers on every input, 12.5x faster than what runs today, and level with rustc on this code.

What this is and is not: the compiler is the full Rattle compiler from our own bootstrap of the 17 December release, at
its second stage (the later optimised stages were still building). The build is `--unproved`: no contract has been checked
for it yet. The contracts for these same three functions are in [`../contracts/buyback`](../contracts/buyback); checking
them is the next step. The prover, note hashing, scanner and tree are being compiled the same way now.

Reproduce: build Rattle from source (`rattle/bootstrap.sh` in Anthropic's repository), then

```sh
L=/path/to/rattle/rattle/library
rattle build --unproved --crate-name bench --output bench.bin \
  --library-crates core,os,access,heap,global,alloc,std \
  core=$L/core/src/lib.rt os=$L/os/src/lib.rt,core access=$L/access/src/lib.rt,core,os global=$L/global/src/lib.rt,core \
  alloc=$L/alloc/src/lib.rt,core,global heap=$L/heap/src/lib.rt,core,access,os std=$L/std/src/lib.rt,core,access,alloc,global,heap,os \
  buyback=buyback/src/lib.rs,core,std bench=bench/src/main.rs,core,std,buyback
time ./bench.bin
```
