# wisp_poseidon

Dependency-free BN254 scalar arithmetic, circom-compatible Poseidon for one to four inputs, and privacycash 1.2.3 note and Merkle computations. The library uses Rust 2024 in the Rattle Rust dialect. It forbids unsafe code and does no I/O. The separate stable Rust Wasm harness exports C functions without wasm-bindgen.

## Run

Use stable Rust, with the `wasm32-unknown-unknown` target for the browser stand-in. The checked-in fixtures let both suites run offline. Node 24 is sufficient for the Wasm suite.

```sh
cargo test --offline -- --test-threads=1
cargo build --offline --release --manifest-path wasm/Cargo.toml --target wasm32-unknown-unknown
node tools/test_wasm.mjs
```

For the reference benchmark or regeneration, set `NODE_PATH` to the reference `node_modules` directory or link it as `./node_modules`. The scripts use `createRequire` so an ESM package search path is unnecessary. The reference packages are `@lightprotocol/hasher.rs` 0.2.1 and `privacycash` 1.2.3, with their installed dependencies including `bn.js` and `@solana/web3.js`.

```sh
node tools/params.mjs
node tools/vectors.mjs
```

The first script reads the paired 128-bit constants in the packaged SIMD Wasm, checks the package version and literal count, and tests each extracted parameter set with a plain BigInt permutation against the package. It writes 973 Montgomery literals to `src/params.rs`. The extraction pattern is specific to this distribution. The second script recreates all six text fixtures using deterministic SHAKE256 rejection sampling and synthetic note inputs. Never use those inputs for funds.

## Library

```rust
use wisp_poseidon::{Fr, poseidon::{hash2, poseidon_hash_string}, note::MerkleTree};

let digest = hash2(Fr::ONE, Fr::from_u64(2));
assert_eq!(poseidon_hash_string(&["1", "2"]), Some(digest.to_decimal()));
let tree = MerkleTree::new(vec![digest]).unwrap();
assert!(tree.path(0).unwrap().verify(digest, tree.root()));
```

- `Fr` stores four little-endian 64-bit Montgomery limbs. `from_le_bytes` and `to_le_bytes` exchange 32 canonical bytes. `from_decimal` accepts unsigned decimal strings including leading zeros, an optional plus, and underscores after the first digit. Both canonical parsers reject values at or above the modulus. `from_be_bytes_mod_order` explicitly reduces a 32-byte big-endian integer for the private scalar. Exponents use four little-endian words. Zero has no inverse.
- `poseidon::hash1` through `hash4` and `hash(&[Fr])` use a zero capacity element, four full rounds on each side of 56, 57, 56 or 60 partial rounds, the fifth power and dense row-major MDS multiplication. There is no optimized partial-round transformation. `hash_decimal_into` and `Fr::write_decimal` return a slice of a caller-owned 77-byte buffer. Arithmetic, raw hashes, buffered decimal hashes, note hashes and path verification allocate nothing on the heap. Owned string results and the stored tree allocate.
- `note::mint_from_address` decodes base58 and `mint_field` takes 32 decoded bytes. The native sentinel `11111111111111111111111111111112` is interpreted as decimal. Other mints use their first 31 bytes in big-endian order. With H denoting Poseidon, public key = H(private), commitment = H(amount, public key, blinding, mint field), signature = H(private, commitment, index), nullifier = H(commitment, index, signature). The index is the leaf number. Supply a reduced scalar to `Utxo::nullifier`.
- `MerkleTree::new` consumes the populated leaf prefix of a height-26 tree, up to 2^26 leaves subject to available memory. Level zero starts at field zero and each empty parent hashes two copies of the previous zero. Empty root = `8163447297445169709687354538480474434591144168767135863541048304198280615192`. `path` returns 26 siblings and direction bits from leaf to root. A one puts the current node on the right. `verify` rejects non-binary directions.
- `wasm/src/lib.rs` exposes one 1,024-byte exchange buffer per instance. The Node driver in `tools/wasm.mjs` demonstrates the slot layout and refreshes views after memory growth. The decimal test bridge caps each input at 127 ASCII bytes. The Rust parser has no such length cap. The harness assumes trusted callers and well-formed note and proof slots.

## Measurements

AMD Ryzen 9 5950X, x86-64 Linux, stable rustc 1.98.1, Node v24.24.0. Each entry is one timed run. Numbers are elapsed nanoseconds. Small differences between individual runs can reflect host load and JIT warmup.

```sh
cargo build --release --offline --bin bench
target/release/bench 200000 12
node tools/bench_reference.mjs 200000 12
node tools/bench_wasm.mjs 200000 12
```

| Implementation | Decimal per hash | Raw Fr per hash | Tree build | One verification |
|---|---:|---:|---:|---:|
| Native | 18,584 | 18,821 | 72,714,751 | 448,196 |
| Stable Rust Wasm in Node | 103,319 | 109,366 | 400,399,205 | 2,595,286 |
| hasher.rs and privacycash in Node | 132,177 | unavailable | 537,959,657 | 3,336,047 |

Each chain warms up with 2,000 hashes against 7, resets to 1 and iterates `a = H(a, i)` for `i = 0..N-1`. The native decimal loop uses the buffered string API. The Wasm decimal column includes one Node call per hash. Running the same buffered loop entirely inside Wasm took 106,670 ns/hash. The raw loops keep the accumulator in Montgomery form. The reference exposes a BN wrapper that still serializes arguments, measured separately at 131,697 ns/hash. The unchanged supplied baseline took 145,844 ns/hash in a separate run using `node --input-type=module - 200000 < ../../bench/base_poseidon.mjs` from a directory with reference dependencies in scope (adjust the relative path from a nested directory).

Tree timings use leaves 1 through 4,096 prepared before timing. Construction includes all zero hashes, building the occupied layers and obtaining the root. The path for index 4,095 is extracted before timing one verification. The scripts print one JSON line to stdout. The reference package also emits an initialization warning to stderr.

Every chain returned `2284553526613241244239316057626307722616356487223426625395063388310341590738`. All three tree builds returned `17464237156004165800489586113893769087921536755190879007258976397339743313381` and all three paths verified. See [the recorded JSON](measurements/) and run `node tools/check_measurements.mjs` to compare those files.

See [RESULT.md](RESULT.md) for test coverage and verification limits.
