# wisp_poseidon

Dependency-free BN254 scalar arithmetic, circom-compatible Poseidon for one to four inputs, and privacycash 1.2.3 notes and Merkle trees. The Rust 2024 library uses Rattle's Rust dialect, forbids unsafe code and does no I/O. A separate stable Rust Wasm harness exports the browser API without wasm-bindgen.

## Build and test

Run from this directory with stable Rust, the `wasm32-unknown-unknown` target and Node 24. The fixtures and parameter tables are local.

```sh
cargo test --offline -- --test-threads=1
cargo build --offline --release --bin bench
for variant in wide simd scalar; do
    bash tools/build_wasm.sh "$variant"
    WASM_FILE="wasm/target/$variant.wasm" node tools/test_wasm.mjs
done
```

All three builds use `opt-level = 3`, full LTO and one codegen unit. The script saves a named module for each build. The ordinary Cargo output holds the last build, which `node tools/test_wasm.mjs` uses when `WASM_FILE` is unset.

| Module | Target feature flags | Multiply-add |
|---|---|---|
| scalar | `-simd128,-bulk-memory` | Four 32-bit partial products |
| simd | `+simd128,+bulk-memory` | Same source, compiler vectorization allowed |
| wide | `-simd128,-bulk-memory` | `u128` control via feature `wide-mul` |

For reference runs or regeneration set `NODE_PATH` to the installed reference `node_modules` directory. The scripts use `@lightprotocol/hasher.rs` 0.2.1, `privacycash` 1.2.3 and their installed dependencies including `bn.js` and `@solana/web3.js`.

```sh
node tools/params.mjs
node tools/vectors.mjs
```

The first script extracts 973 original parameters from the package's SIMD module, checks the distribution and a BigInt permutation at each width, and calls [sparse.mjs](tools/sparse.mjs) to derive the optimized tables. It writes 2,655 Montgomery literals in total. Extraction depends on the packaged binary layout. The second script recreates six text fixtures with deterministic SHAKE256 rejection sampling and synthetic note inputs. Never use these inputs for funds.

## Library

```rust
use wisp_poseidon::{Fr, poseidon::{hash2, poseidon_hash_string}, note::MerkleTree};

let digest = hash2(Fr::ONE, Fr::from_u64(2));
assert_eq!(poseidon_hash_string(&["1", "2"]), Some(digest.to_decimal()));
let tree = MerkleTree::new(vec![digest]).unwrap();
assert!(tree.path(0).unwrap().verify(digest, tree.root()));
```

- `Fr` stores four little-endian 64-bit Montgomery limbs. `from_le_bytes` and `to_le_bytes` exchange 32 canonical bytes. `from_decimal` accepts unsigned decimal strings, leading zeros, an optional plus, and underscores after the first digit. Both canonical parsers reject values at or above the modulus. `from_be_bytes_mod_order` reduces a 32-byte big-endian integer for a note secret. Exponents use four little-endian words. Zero has no inverse.
- `poseidon::hash1` through `hash4` and `hash(&[Fr])` use a zero capacity element, four full rounds on each side of 56, 57, 56 or 60 partial rounds and the fifth power. `poseidon::hash_plain` is the dense specification. `hash_decimal_into` and `Fr::write_decimal` return a slice of a caller-owned 77-byte buffer. Field operations, buffered and raw hashing, note hashes and path verification allocate nothing on the heap. Owned strings and stored tree layers allocate.
- `note::mint_from_address` decodes base58. `mint_field` takes 32 decoded bytes. The native sentinel `11111111111111111111111111111112` is interpreted as decimal. Other mints use their first 31 bytes in big-endian order. With H denoting Poseidon, public key = H(private), commitment = H(amount, public key, blinding, mint field), signature = H(private, commitment, index), nullifier = H(commitment, index, signature). The index is the leaf number. Supply a reduced scalar to `Utxo::nullifier`.
- `MerkleTree::new` consumes the populated leaf prefix of a height-26 tree, up to 2^26 leaves subject to available memory. Level zero starts at field zero and each empty parent hashes two copies of the previous zero. Empty root = `8163447297445169709687354538480474434591144168767135863541048304198280615192`. `path` returns 26 siblings and direction bits from leaf to root. A one puts the current node on the right. `verify` rejects non-binary directions.

## Wasm API

Use the instance's exported `memory` only between calls. Each binary field slot is a canonical 32-byte little-endian integer. Recreate views after memory growth. See [wasm.mjs](tools/wasm.mjs) and [test_wasm.mjs](tools/test_wasm.mjs) for examples.

| Export | Operation |
|---|---|
| `buffer()` | Returns the offset of a fixed 1,024-byte exchange area. |
| `hash_raw(n)` | Hash the first 1–4 binary slots and write the result to slot 0. Returns 1 on success and 0 for invalid arity or a noncanonical input. |
| `hash_decimal(n)` | Each of 1–4 inputs occupies 128 bytes, a length byte then up to 127 ASCII bytes. Returns the output length at offset zero, or 0 for rejection. The Rust API has no input length cap. |
| `batch_buffer(fields)` | Resize a separate reusable area to this many field slots. Returns an offset, or 0 for excessive size or allocation failure. Reacquire after resizing. |
| `hash_pairs(pairs)` | Read adjacent pairs from the batch area. Write one digest per pair into the same area's prefix in order. |
| `merkle_level(fields, level)` | Hash one populated prefix in place, producing ceil(fields / 2) parents. Leaves are at level 0. Levels 0–25 are valid. An odd last node uses the zero for its level, cached on first use. |

The last two calls return 1 on success. They accept empty prefixes and reject oversized counts and noncanonical inputs with 0. Discard the output prefix on failure. The older tree, note and proof harness calls assume trusted, well-formed slots.

```js
// packed contains one or more canonical leaves, 32 bytes each.
function rootFromLeaves(wasm, packed) {
  let count = packed.length / 32
  if (!Number.isInteger(count) || count < 1 || count > 2**26) throw Error('bad leaf count')
  const offset = wasm.batch_buffer(count)
  if (!offset) throw Error('allocation failed')
  new Uint8Array(wasm.memory.buffer, offset, packed.length).set(packed)
  for (let level = 0; level < 26; level++) {
    if (!wasm.merkle_level(count, level)) throw Error('invalid level')
    count = Math.ceil(count / 2)
  }
  return new Uint8Array(wasm.memory.buffer, offset, 32).slice()
}
```

## Optimization

The dense specification applies constants, fifth powers and the row-major MDS matrix M each round. In the optimized version [the derivation](tools/sparse.mjs) works backwards on column vectors. Multiplying the next offset by the inverse of M lets every coordinate except the first move past the partial fifth power. The first offset stays after that power. At each step the current matrix A factors as S D. The lower-right block of S is the identity, and D leaves the first coordinate untouched. This lets D move through the partial round and combine with the preceding M. The result is one dense transition and one sparse matrix per partial round. A width-three sparse mix uses five coefficient products instead of nine.

Field multiplication uses four-limb integrated Montgomery cancellation. Each matrix row shares a reduction across its products. Squaring doubles the off-diagonal terms and adds the four diagonals. [RESULT.md](RESULT.md) gives the profile, intermediate timings and verification limits.

## Measurements

Median of five runs. The default Wasm build is scalar. SIMD plus bulk memory was slightly slower for the hosted chain, raw chain and full tree. Its small wins on paths and notes varied with load.

| Workload | Reference | Native | Wasm scalar | Wasm SIMD + bulk |
|---|---:|---:|---:|---:|
| Decimal chain, µs/hash | 144.141 | 13.612 | 36.636 | 37.805 |
| Raw chain, µs/hash (reference BN proxy) | 144.104 | 12.177 | 33.928 | 34.515 |
| Build 4,096 leaves at depth 26, ms | 559.629 | 71.749 | 130.656 | 131.597 |
| Verify one path, µs | 3,354.448 | 465.361 | 888.294 | 883.653 |
| Commitment and nullifier, µs | 744.992 | 85.760 | 213.118 | 209.799 |

The original single-run decimal figures were 18.584 µs native and 103.319 µs Wasm. The new medians correspond to 1.37× and 2.82× speedups. The scalar tree took 130.656 ms against the earlier 400.399 ms. Native tree samples varied from 42.799 to 74.076 ms and verification from 261.610 to 470.846 µs. The native verification median was slightly slower than the earlier single 448.196 µs measurement. Decimal chaining entirely inside Wasm measured 37.795 µs/hash scalar and 34.649 µs/hash with SIMD and bulk memory.

### Reproduction

AMD Ryzen 9 5950X, x86-64 Linux, stable rustc 1.98.1, Node v24.24.0. Run after building all three variants and setting the reference package path. The benchmark binaries each emit one JSON line. The reference package also logs an initialization warning on stderr.

```sh
bash tools/profile.sh
bash tools/run_bench.sh reference
taskset -c 8 bash tools/run_bench.sh native
taskset -c 8 bash tools/run_bench.sh scalar
taskset -c 8 bash tools/run_bench.sh simd
node tools/check_measurements.mjs --write
taskset -c 16 node tools/compare_wasm.mjs > measurements/variants.json
node tools/check_measurements.mjs
```

CPU affinity is optional. Some reference and Wasm samples overlapped other work on this shared host. The reported native batch ran separately. The [first native batch](measurements/native-overlap.jsonl) overlapped reference work and had medians of 13.690 µs decimal, 12.563 µs raw and 47.406 ms per tree. The scripts use five fresh process runs per implementation. [Raw samples](measurements/runs/) preserve every timing. The checker compares all digests and computes each column's median independently. Use [summary.json](measurements/summary.json) for the portable comparison.

- Each chain warms up for 2,000 hashes against 7, resets to 1 and iterates `a = H(a, i)` for i from 0 to 199,999. Native decimal uses the buffered API. Wasm decimal includes one Node call per hash. Raw chains keep the accumulator in Montgomery form. The reference has no raw input API. Its numeric measurement uses the BN wrapper, which still serializes inputs.
- Tree timing starts with prepared leaves 1 through 4,096. It includes computing zero nodes, storing occupied layers and obtaining the depth-26 root. One path for leaf index 4,095 is extracted before timing one verification.
- One synthetic note includes the public key, commitment, signature and nullifier. The scalar, amount and index are 1, the blinding is 42 and the mint is native SOL. The reference runs four hasher.rs calls on prepared decimal inputs. Native and Wasm include scalar reduction and mint mapping, with Wasm also reading and writing the exchange slots.

### Wasm arithmetic and crossings

In a second Node comparison, each of five samples interleaved ten blocks of 4,096 raw hashes per build. The scalar split-word build took 39.547 µs/hash against 66.129 µs with `u128`. The matching binaries were 175,148 and 177,319 bytes. The 171,403-byte SIMD and bulk-memory build took 36.632 µs/hash in this shorter test. The split path is selected only for wasm32. Native keeps `u128`.

The scalar byte chain took 34.578 µs/hash with one call per step. For 2,048 independent pairs the median per hash was 33.730 µs with separate calls and 34.267 µs with one batch call on preloaded memory. Batching reduces crossings to one. These timings showed no latency win. Building just the root in place took 138.249 ms over 26 level calls with cached empty nodes. The full tree benchmark also stores paths and computes the empty nodes. See [variants.json](measurements/variants.json) for the individual samples.
