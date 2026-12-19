# Compiled by Rattle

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
