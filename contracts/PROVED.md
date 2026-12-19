# Checked contracts

A focused trial checks the named function against the contracts of its callees. Each proved row passed its focused check and the full build. Linking the proved binary adds whole-program checks. See the [verification record](RESULT.md) for artifacts and limitations.

## Field

`tools/check-bazel build //field:field` passed.

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `zero` | Decoded value is 0 | proved | `tools/trial zero` | [Rejected](checks/field-zero.log) `Words(0 -> Words(1` |
| `one` | Decoded value is 1 | proved | `tools/trial one` | [Rejected](checks/field-one.log) `4ffffffb -> 4ffffffc` |
| `equal` | True exactly when decoded values agree | proved | `tools/trial equal` | [Rejected](checks/field-equal.log) `== b.raw.3 -> != b.raw.3` |
| `split` | Low + B times high equals the input | proved | `tools/trial split` | [Rejected](checks/field-split.log) `x % BASE -> x / BASE` |
| `adc` | For a carry bit, exact digit sum with an outgoing carry bit | proved | `tools/trial adc` | [Rejected](checks/field-adc.log) `+ carry as u128 -> + 0` |
| `sbb` | Exact digit difference with incoming and outgoing borrow bits | proved | `tools/trial sbb` | [Rejected](checks/field-sbb.log) `1 - high -> high` |
| `sum` | Exact packed sum when it fits in 256 bits | proved | `tools/trial sum` | [Rejected](checks/field-sum.log) `b.3, c3 -> b.3, 0` |
| `difference` | Packed difference plus borrow correction modulo R, with exact borrow | proved | `tools/trial difference` | [Rejected](checks/field-difference.log) `b.3, b3 -> b.3, 0` |
| `reduce_once` | Canonical residue modulo p for an input below 2p | proved | `tools/trial reduce_once` | [Rejected](checks/field-reduce_once.log) `borrow == 1 -> borrow == 0` |
| `add` | Decoded sum modulo p | proved | `tools/trial add` | [Rejected](checks/field-add.log) `specs.plus a b -> specs.plus a a` |
| `sub` | Decoded difference modulo p | proved | `tools/trial sub` | [Rejected](checks/field-sub.log) `padded, b.raw -> b.raw, padded` |
| `neg` | Additive inverse modulo p | proved | `tools/trial neg` | [Rejected](checks/field-neg.log) `zero(), a -> a, zero()` |
| `from_montgomery` | Decode an already reduced Montgomery word | proved | `tools/trial from_montgomery` | [Rejected](checks/field-from_montgomery.log) `specs.decode raw -> raw` |
| `from_words_mod_order` | Any four limbs reduced modulo p | proved | `tools/trial from_words_mod_order` | [Rejected](checks/field-from_words_mod_order.log) `words % specs.p -> (words + 1) % specs.p` |
| `from_u64` | Unsigned integer modulo p | proved | `tools/trial from_u64` | [Rejected](checks/field-from_u64.log) `Words(x, 0 -> Words(0, x` |
| `to_words` | Canonical limbs of the decoded value | proved | `tools/trial to_words` | [Rejected](checks/field-to_words.log) `Words(1 -> Words(2` |
| `from_le_bytes` | Accept exactly canonical little-endian inputs, yielding their value | proved | `tools/trial from_le_bytes` | [Rejected](checks/field-from_le_bytes.log) `Some(from_words_mod_order(words)) -> Some(zero())` |
| `from_be_bytes_mod_order` | Big-endian input modulo p | proved | `tools/trial from_be_bytes_mod_order` | [Rejected](checks/field-from_be_bytes_mod_order.log) `[a,b,c,d,e,f,g,h] -> [b,a,c,d,e,f,g,h]` |
| `to_le_bytes` | Canonical little-endian encoding | proved | `tools/trial to_le_bytes` | [Rejected](checks/field-to_le_bytes.log) `[a0,a1,a2,a3,a4,a5,a6,a7,b0 -> [a1,a0,a2,a3,a4,a5,a6,a7,b0` |
| `mac` | Exact x·y + z + carry in two digits | proved | `tools/trial mac` | [Rejected](checks/field-mac.log) `+ carry as u128 -> + 0` |
| `step` | For t below 2p and a below p, next below 2p and B·next = t + a·digit + p·correction | proved | `tools/trial step` | [Rejected](checks/field-step.log) `v3, d3 -> v3, d2` |
| `montgomery` | Canonical a·b·R⁻¹ modulo p for a below p and any 256-bit b | proved | `tools/trial montgomery` | [Rejected](checks/field-montgomery.log) `t3, a, b.3 -> t3, a, b.2` |
| `mul` | Decoded product modulo p | proved | `tools/trial mul` | [Rejected](checks/field-mul.log) `specs.times a b -> specs.times a a` |
| `square` | Decoded square modulo p | proved | `tools/trial square` | [Rejected](checks/field-square.log) `mul(a, a) -> mul(a, zero())` |

Here B = 2^64, R = B^4 and p is the BN254 scalar modulus in field/specs/Lib.antt. A packed word is little-endian. A reduced raw word represents raw·R⁻¹ modulo p. For difference, the exact equation is result + b = a + R·borrow.

[Arithmetic.antt](field/proofs/Arithmetic.antt) proves the return clauses of add, sub, mul, from_words_mod_order, step and both byte imports. [Montgomery.antt](field/proofs/Montgomery.antt) supplies the modular identities and bounds. The [default tactic](field/proofs/Lib.antt) handles remaining goals, including high-word overflow and montgomery. Its mac rules include mac_bound.

## Dense Poseidon

`tools/check-bazel build //poseidon:poseidon` passed.

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `table` | For widths 2 through 5, exact table and length, all coefficients below p | proved | `CRATE=poseidon tools/trial table` | [Rejected](checks/poseidon-table.log) `2 => &params::T2 -> 2 => &params::T3` |
| `partials` | 57 partial rounds at width 3, 60 at width 5, otherwise 56 | proved | `CRATE=poseidon tools/trial partials` | [Rejected](checks/poseidon-partials.log) `{ 57 } -> { 56 }` |
| `coefficient` | Decode an in-bounds coefficient from a valid table | proved | `CRATE=poseidon tools/trial coefficient` | [Rejected](checks/poseidon-coefficient.log) `ws[k + 3] -> ws[k + 2]` |
| `fifth` | Fifth power modulo p | proved | `CRATE=poseidon tools/trial fifth` | [Rejected](checks/poseidon-fifth.log) `square(square(x)) -> square(x)` |
| `dot` | Dot product with a valid in-bounds table segment | proved | `CRATE=poseidon tools/trial dot` | [Rejected](checks/poseidon-dot.log) `base + j -> base` |
| `mix` | Matrix product for a valid in-bounds square matrix | proved | `CRATE=poseidon tools/trial mix` | [Rejected](checks/poseidon-mix.log) `base + row * T -> base` |
| `plain` | Every output lane agrees with the dense rounds at widths 2 through 5 | proved | `CRATE=poseidon tools/trial plain` | [Rejected](checks/poseidon-plain.log) `r < 4 -> r < 3` |
| `hash1` | Lane zero after permuting [0, a] | proved | `CRATE=poseidon tools/trial hash1` | [Rejected](checks/poseidon-hash1.log) `)[0] -> )[1]` |
| `hash2` | Lane zero after permuting [0, a, b] | proved | `CRATE=poseidon tools/trial hash2` | [Rejected](checks/poseidon-hash2.log) `a, b] -> b, a]` |
| `hash3` | Lane zero after permuting [0, a, b, c] | proved | `CRATE=poseidon tools/trial hash3` | [Rejected](checks/poseidon-hash3.log) `a, b, c] -> a, c, b]` |
| `hash4` | Lane zero after permuting [0, a, b, c, d] | proved | `CRATE=poseidon tools/trial hash4` | [Rejected](checks/poseidon-hash4.log) `a, b, c, d] -> a, b, c, c]` |
| `sparse` | Every lane agrees with the same dense rounds | open | `tools/check-bazel run //sparse:sparse.dev -- --only sparse` | [Open return goal](checks/sparse-open.log) |

[Loop invariants](poseidon/proofs/Invariants.antt) track the partial dot product, completed rows, round count and partially transformed state. [Lib.antt](poseidon/proofs/Lib.antt) supplies the table certificate, coefficient bound, row and round proofs. The default tactic checks the other goals including the four hashes. All 11 dense functions are checked against the [specification](poseidon/specs/Lib.antt).

## Buyback

`tools/check-bazel build //buyback:buyback` passed.

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `buyback_share` | Floor of 30% of fee, bounded by fee, when 30 times fee fits | proved | `CRATE=buyback tools/trial buyback_share` | [Rejected](checks/buyback-buyback_share.log) `fee * 30 / 100 -> fee * 31 / 100` |
| `buy_size` | At most spendable, one billion and 1% of pool, either zero or at least 20 million | proved | `CRATE=buyback tools/trial buy_size` | [Rejected](checks/buyback-buy_size.log) `result ≤ 1000000000 -> result ≤ 999999999` |
| `minimum_out` | Floor of 99% of quote | proved | `CRATE=buyback tools/trial minimum_out` | [Rejected](checks/buyback-minimum_out.log) `9_900 -> 9_901` |

## Linked program

`tools/check-bazel build //example:example` passed.

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `main` | Exit byte equals the low byte of hash2(59, 0) | proved | `tools/check-bazel run //example:example.dev -- --only main` | [Rejected](checks/example-main.log) `share(200) -> share(100)` |

The program calls all three buyback functions. The [buyback proof](buyback/proofs/Lib.antt) splits the threshold branch explicitly. The other buyback goals and main use the default tactic.

Each mutation link gives the exact local substitution followed by the checker diagnostic. Rejected means the false variant failed proof checking. Some tactics leave an open goal without producing a counterexample. [Building and rerunning checks](BUILDING.md) describes the trial commands.
