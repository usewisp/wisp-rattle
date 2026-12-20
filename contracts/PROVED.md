# Checked contracts

A focused trial checks the named function against the contracts of its callees. The proved Rattle functions passed their focused checks and full builds. Supporting AnTT theorems are checked as part of their library. Linking the proved binary adds whole-program checks. See the [verification record](RESULT.md) for artifacts and limitations.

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

## Sparse permutation

`tools/check-bazel build //sparse:sparse` passed with the unchanged width bounds and all-lanes specification.

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `optimized::step` | For widths 2–5 and a valid partial round, apply the fifth power and folded key on lane zero, then the compressed row and column to every lane | proved | `CRATE=optimized tools/trial step` | [Rejected](checks/optimized-step.log) previous column coefficient |
| `optimized::block` | Iterate that step for every partial round in order | proved | `CRATE=optimized tools/trial block` | [Rejected](checks/optimized-block.log) repeat round zero |
| `full` | Add dense round constants and take fifth powers for a full round | proved | `CRATE=sparse tools/trial full` | [Rejected](checks/sparse-full.log) repeat first constant |
| `adjust` | Add the corresponding folded offset to each lane | proved | `CRATE=sparse tools/trial adjust` | [Rejected](checks/sparse-adjust.log) reuse first offset |
| `powers` | Raise each lane to its fifth power | proved | `CRATE=sparse tools/trial powers` | [Rejected](checks/sparse-powers.log) apply fifth twice |
| `sparse` | Every output lane equals dense plain for every state of width 2–5 | proved | `CRATE=sparse tools/trial sparse` | [Rejected](checks/sparse-sparse.log) repeat round 2 instead of round 3 |

### Supporting theorems

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `sound` | Matching slopes and constant terms certify equal affine outputs for all coordinates | proved | `tools/check-bazel build //optimized` | [Rejected](checks/optimized-sound.log) zero the first variable’s slope |
| `simulate` (AnTT lemma) | One sparse step takes the transformed dense state to the next transformed dense state if the affine identity `Compatible` holds | conditional theorem only | `tools/check-bazel build //optimized` | [Rejected](checks/optimized-simulate.log) advance sparse round index |
| `simulate_block` (AnTT lemma) | Under the same identity, any prefix of n partial steps corresponds to dense rounds through 4+n | conditional theorem only | `tools/check-bazel build //optimized` | [Rejected](checks/optimized-simulate_block.log) 5+n |
| `compatible2` | Actual matrix and offset identity at width 2, all partial rounds | proved | `tools/check-bazel build //optimized` | [Rejected](checks/optimized-compatible2.log) zero first offset |
| `compatible3` | Actual matrix and offset identity at width 3, all partial rounds | proved | `tools/check-bazel build //optimized` | [Rejected](checks/optimized-compatible3.log) zero first offset |
| `compatible4` | Actual matrix and offset identity at width 4, all partial rounds | proved | `tools/check-bazel build //optimized` | [Rejected](checks/optimized-compatible4.log) zero first offset |
| `compatible5` | Actual matrix and offset identity at width 5, all partial rounds | proved | `tools/check-bazel build //optimized` | [Rejected](checks/optimized-compatible5.log) zero first offset |
| `bridge` | From the fourth nonlinear layer, applying folded offsets, the entry matrix and all sparse steps yields the dense state plus the next full round constants | proved | `tools/check-bazel build //optimized` | [Rejected](checks/optimized-bridge.log) shift output one round later |

The [simulation proof](optimized/specs/Lemmas/Simulation.antt) discharges the conditional lemmas' premises for the actual tables. Run `tools/check-lemmas` to replay the supporting theorem mutations.

## Notes

H denotes the dense hash with a zero capacity lane. `tools/check-bazel build //notes` passed.

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `commitment` | H(amount, public, blinding, mint) | proved | `CRATE=notes tools/trial commitment` | [Rejected](checks/notes-commitment.log) swap amount and public |
| `nullifier` | H(digest, index, H(private, digest, index)) | proved | `CRATE=notes tools/trial nullifier` | [Rejected](checks/notes-nullifier.log) swap inner private and digest |
| `note_nullifier` | Same with digest = H(amount, H(private), blinding, mint) | proved | `CRATE=notes tools/trial note_nullifier` | [Rejected](checks/notes-note_nullifier.log) derive public from mint |

## Merkle paths

`tools/check-bazel build //merkle` passed.

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `root` | Fold H over 26 siblings from the leaf up, sibling first for a set bit | proved | `CRATE=merkle tools/trial root` | [Rejected](checks/merkle-root.log) put sibling last on a set bit |
| `verify` | True exactly when that fold equals the supplied root | proved | `CRATE=merkle tools/trial verify` | [Rejected](checks/merkle-verify.log) compare against leaf |

## Linked path example

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `transfer::main` | Exit with the low byte of the depth-26 fold from H(11,22,33,44), all siblings 7, position 33 | proved | `tools/check-bazel build //transfer` | [Rejected](checks/transfer-main.log) move bit 5 to bit 4 |

## Prover arithmetic

See [open goals](RESULT.md#open-goals).

### Fq

[Build passed](checks/fq-build.log) with p from [Fq](fq/specs/Lib.antt).

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `zero` | Decoded value is 0 | proved | `CRATE=fq tools/trial zero` | [Rejected](checks/fq-zero.log) `Words(0 -> Words(1` |
| `one` | Decoded value is 1 | proved | `CRATE=fq tools/trial one` | [Rejected](checks/fq-one.log) `c58f0d9d -> c58f0d9e` |
| `equal` | True exactly when decoded values agree | proved | `CRATE=fq tools/trial equal` | [Rejected](checks/fq-equal.log) `== b.raw.3 -> != b.raw.3` |
| `split` | Low + B times high equals the input | proved | `CRATE=fq tools/trial split` | [Rejected](checks/fq-split.log) `x % BASE -> x / BASE` |
| `adc` | For a carry bit, exact digit sum with an outgoing carry bit | proved | `CRATE=fq tools/trial adc` | [Rejected](checks/fq-adc.log) `+ carry as u128 -> + 0` |
| `sbb` | Exact digit difference with incoming and outgoing borrow bits | proved | `CRATE=fq tools/trial sbb` | [Rejected](checks/fq-sbb.log) `1 - high -> high` |
| `sum` | Exact packed sum when it fits in 256 bits | proved | `CRATE=fq tools/trial sum` | [Rejected](checks/fq-sum.log) `b.3, c3 -> b.3, 0` |
| `difference` | Packed difference plus borrow correction modulo R, with exact borrow | proved | `CRATE=fq tools/trial difference` | [Rejected](checks/fq-difference.log) `b.3, b3 -> b.3, 0` |
| `reduce_once` | Canonical residue modulo p for an input below 2p | proved | `CRATE=fq tools/trial reduce_once` | [Rejected](checks/fq-reduce_once.log) `borrow == 1 -> borrow == 0` |
| `add` | Decoded sum modulo p | proved | `CRATE=fq tools/trial add` | [Rejected](checks/fq-add.log) `specs.plus a b -> specs.plus a a` |
| `sub` | Decoded difference modulo p | proved | `CRATE=fq tools/trial sub` | [Rejected](checks/fq-sub.log) `padded, b.raw -> b.raw, padded` |
| `neg` | Additive inverse modulo p | proved | `CRATE=fq tools/trial neg` | [Rejected](checks/fq-neg.log) `zero(), a -> a, zero()` |
| `from_montgomery` | Decode an already reduced Montgomery word | proved | `CRATE=fq tools/trial from_montgomery` | [Rejected](checks/fq-from_montgomery.log) `specs.decode raw -> raw` |
| `from_words_mod_order` | Any four limbs reduced modulo p | proved | `CRATE=fq tools/trial from_words_mod_order` | [Rejected](checks/fq-from_words_mod_order.log) `words % specs.p -> (words + 1) % specs.p` |
| `from_u64` | Unsigned integer modulo p | proved | `CRATE=fq tools/trial from_u64` | [Rejected](checks/fq-from_u64.log) `Words(x, 0 -> Words(0, x` |
| `to_words` | Canonical limbs of the decoded value | proved | `CRATE=fq tools/trial to_words` | [Rejected](checks/fq-to_words.log) `Words(1 -> Words(2` |
| `from_le_bytes` | Accept exactly canonical little-endian inputs, yielding their value | proved | `CRATE=fq tools/trial from_le_bytes` | [Rejected](checks/fq-from_le_bytes.log) `Some(from_words_mod_order(words)) -> Some(zero())` |
| `from_be_bytes_mod_order` | Big-endian input modulo p | proved | `CRATE=fq tools/trial from_be_bytes_mod_order` | [Rejected](checks/fq-from_be_bytes_mod_order.log) `[a,b,c,d,e,f,g,h] -> [b,a,c,d,e,f,g,h]` |
| `to_le_bytes` | Canonical little-endian encoding | proved | `CRATE=fq tools/trial to_le_bytes` | [Rejected](checks/fq-to_le_bytes.log) `[a0,a1,a2,a3,a4,a5,a6,a7,b0 -> [a1,a0,a2,a3,a4,a5,a6,a7,b0` |
| `mac` | Exact x·y + z + carry in two digits | proved | `CRATE=fq tools/trial mac` | [Rejected](checks/fq-mac.log) `+ carry as u128 -> + 0` |
| `step` | For t below 2p and a below p, next below 2p and B·next = t + a·digit + p·correction | proved | `CRATE=fq tools/trial step` | [Rejected](checks/fq-step.log) `v3, d3 -> v3, d2` |
| `montgomery` | Canonical a·b·R⁻¹ modulo p for a below p and any 256-bit b | proved | `CRATE=fq tools/trial montgomery` | [Rejected](checks/fq-montgomery.log) `t3, a, b.3 -> t3, a, b.2` |
| `mul` | Decoded product modulo p | proved | `CRATE=fq tools/trial mul` | [Rejected](checks/fq-mul.log) `specs.times a b -> specs.times a a` |
| `square` | Decoded square modulo p | proved | `CRATE=fq tools/trial square` | [Rejected](checks/fq-square.log) `mul(a, a) -> mul(a, zero())` |

### G1 reference

[Build passed](checks/g1-build.log). The model for a Jacobian triple is its [affine interpretation](g1/specs/Lib.antt) using the specified power for reciprocals. The code normalizes before arithmetic. These results cover the formulas. The [Jacobian pass](#jacobian-pass) discharges the inverse premise, proves closure and relates the inversion-free formulas to this model.

| Function | Proved contract | Rejected mutation |
|---|---|---|
| pow_bits | x to the represented 254-bit exponent modulo q | [square instead of multiplying by x](checks/g1-pow_bits.log) |
| fermat | x to the power q−2 modulo q | [constant base](checks/g1-fermat.log) |
| identity | affine infinity (0,0) | [nonzero Z](checks/g1-identity.log) |
| is_identity | true exactly for (0,0) | [either coordinate](checks/g1-is_identity.log) |
| on_curve | infinity or y² = x³ + 3 | [change constant](checks/g1-on_curve.log) |
| jacobian | preserve affine value | [force Z to zero](checks/g1-jacobian.log) |
| to_affine | infinity at Z=0, direct at Z=1, otherwise (Xi²,Yi³) for i=Z^(q−2) mod q | [omit factor of i](checks/g1-to_affine.log) |
| line | x′=s²−x−bx and y′=s(x−x′)−y | [reverse difference](checks/g1-line.log) |
| double | tangent with slope 3x²·inv(2y), infinity at y=0 | [change numerator](checks/g1-double.log) |
| add_mixed | affine chord, both identities, equal-point tangent and same-x distinct-y infinity | [drop doubling](checks/g1-add_mixed.log) |
| add | same for two Jacobian inputs | [reuse first input](checks/g1-add.log) |

#### Curve lemmas

The [curve proofs](g1/proofs/Curve.antt) check the following statements in the [combined build](checks/prover-build.log). The last three are implications. Each requires that the indicated denominator d satisfies d·inv(d) = 1 modulo q. No axiom supplies that premise. On denotes the finite curve equation. The coordinates of finite inputs are canonical.

| Statement | Scope | Rejected mutation |
|---|---|---|
| exceptions | Both identity laws, self-add equals tangent, and adding (x,−y) gives infinity for canonical y | [remove negation](checks/g1-exceptions.log) |
| normalize | For d=Z, the affine coordinates times Z² and Z³ recover X and Y | [use y in x equation](checks/g1-normalize.log) |
| tangent_closed | For d=2y and On(x,y), the tangent result satisfies the curve predicate | [transpose input](checks/g1-tangent_closed.log) |
| chord_closed | For d=bx−x and both points on the curve, the sum satisfies the curve predicate | [transpose second input](checks/g1-chord_closed.log) |

### Forward NTT

[Build passed](checks/ntt-build.log). The [specification](ntt/specs/Lib.antt) evaluates in coefficient order by splitting even and odd powers at each point. The output list visits the powers of the indicated root in order, starting at exponent zero.

| Function | Proved contract | Rejected mutation |
|---|---|---|
| butterfly | u ± vw, including the equivalent negative twiddle expression | [reverse subtraction](checks/ntt-butterfly.log) |
| root8 | exact root w with w⁴ = −1 and w⁸ = 1 | [change low limb](checks/ntt-root8.log) |
| fft2 | both evaluations using w⁴ | [swap lanes](checks/ntt-fft2.log) |
| fft4 | four evaluations using w² | [wrong even input](checks/ntt-fft4.log) |
| fft8 | eight evaluations using w | [wrong twiddle](checks/ntt-fft8.log) |

### Linked arithmetic

[Build passed](checks/arithmetic-build.log). [main](arithmetic/src/main.rt) returns the low byte of the sum of the affine double's x coordinate at (1,2) and the evaluation of 3 + 5x + 7x² + 11x³ at w₄. [Changing the lane](checks/arithmetic-main.log) failed.

### Scalar multiplication and MSM

[Build passed](checks/scalar_mul-build.log). The [binary definition](g1/specs/Lib.antt) uses the affine sum for both copies of the half multiple and one extra summand on odd inputs. The implementation calls double instead of adding the two copies, justified by the checked equality in [Lib.antt](scalar_mul/proofs/Lib.antt).

| Function | Proved contract | Rejected mutation |
|---|---|---|
| half | floor of packed integer divided by two | [wrong carry bit](checks/scalar_mul-half.log) |
| scan | binary multiple on the low depth bits | [swap parity](checks/scalar_mul-scan.log) |
| scalar_mul | all 256 bits of decoded Fr | [omit one bit](checks/scalar_mul-scalar_mul.log) |
| msm | ordered left fold from infinity of the N binary multiples, including N=0 | [repeat first scalar](checks/scalar_mul-msm.log) |

### General radix-2 transform

[Build passed](checks/radix-build.log). The [domain](radix/specs/Lib.antt) requires a slice of length 2^k, with w^(n/2) = −1 modulo Fr for k > 0. At k=0 the only evaluation is the constant coefficient. At every larger k the proof derives the corresponding root condition for both recursive calls.

| Function | Proved contract | Rejected mutation |
|---|---|---|
| layer | all n evaluations for the strided coefficient sequence | [advance by the squared root](checks/radix-layer.log) |
| fft | output length n and output j equals P(w^j) for every j < n | [start with squared root](checks/radix-fft.log) |


### Supporting checks

These links record additional rejected changes to individual lemma statements. The proofs of generated obligations, including loop preservation, are covered by the mutations of the corresponding functions above. [Replay instructions](BUILDING.md#prover-arithmetic) include the scripts for each group.

* **Montgomery arithmetic**  [inverse](checks/fq-inverse.log), [decode_encode](checks/fq-decode_encode.log), [decode_add](checks/fq-decode_add.log), [decode_sub](checks/fq-decode_sub.log), [mac_bound](checks/fq-mac_bound.log), [split_chain](checks/fq-split_chain.log), [correction_inverse](checks/fq-correction_inverse.log), [cancels](checks/fq-cancels.log), [column](checks/fq-column.log), [carry_chain](checks/fq-carry_chain.log), [step_bound](checks/fq-step_bound.log), [high_bound](checks/fq-high_bound.log), [telescope](checks/fq-telescope.log), [redc](checks/fq-redc.log), [decode_product](checks/fq-decode_product.log), [import_words](checks/fq-import_words.log)
* **Byte imports**  [collect_id](checks/fq-collect_id.log), [expand](checks/fq-expand.log)
* **Exponent loop**  [base](checks/g1-base.log), [twice](checks/g1-twice.log), [more](checks/g1-more.log), [next](checks/g1-next.log), [advance](checks/g1-advance.log)
* **Curve algebra**  [lift](checks/g1-lift.log), [residual](checks/g1-residual.log), [closed](checks/g1-closed.log), [divide](checks/g1-divide.log), [cancel](checks/g1-cancel.log), [chord_balance](checks/g1-chord_balance.log)
* **Butterfly**  [negative](checks/ntt-negative.log)
* **Recursive transform**  [square_pow](checks/radix-square_pow.log), [even](checks/radix-even.log), [pair](checks/radix-pair.log), [write_pair](checks/radix-write_pair.log)
* **Binary multiples and fold**  [twice](checks/scalar_mul-twice.log), [base](checks/scalar_mul-base.log), [step](checks/scalar_mul-step.log), [next](checks/scalar_mul-next.log)

The test driver's [16-point precondition](compare/proofs/Lib.antt) rejected a [changed root](checks/compare-main.log). The driver makes no functional claim about the IO protocol.

## Jacobian pass

The [combined build](checks/all-jacobian.log) passed for all 17 targets. This section records 187 distinct rejected mutations. See [scope and remaining work](RESULT.md#jacobian-pass).

[First integrated G1 build](checks/jacobian-first.log) passed. The [raw formulas](g1/src/lib.rt) have exact triple contracts and normalized equality clauses. [Law](g1/proofs/Law.antt) uses [Scale](g1/proofs/Scale.antt) and the [inverse law](g1/proofs/Curve.antt).

[Integrated build](checks/jacobian-radix.log) including the closure corollary passed. Each link below records a rejected change. The functions have exact raw contracts for all triples. The normalized clauses use Ready for Jacobian inputs and canonical coordinates for affine inputs.

| Function | Checked result | Rejected change |
|---|---|---|
| fast_identity | (0,1,0) | [zero Y](checks/g1-fast_identity.log) |
| fast_double | normalized tangent, including Z=0 and Y=0 | [change Z](checks/g1-fast_double.log) |
| combine | common denominator formula, H=0 double or infinity according to R | [reverse R](checks/g1-combine.log) |
| fast_mixed | normalized affine sum | [use second y for x](checks/g1-fast_mixed.log) |
| fast_add | normalized affine sum with two Jacobian inputs | [square Z instead of multiplying](checks/g1-fast_add.log) |
| fermat | retains the power postcondition and proves the inverse equation for every nonzero canonical input | [inverse equation](checks/g1-fermat-inverse.log) |

**Normalized group law**

* [add_law](checks/g1-law-add_law.log)
* [chord](checks/g1-law-chord.log)
* [doubling](checks/g1-law-doubling.log)
* [fast_closed](checks/g1-law-fast_closed.log)
* [join](checks/g1-law-join.log)
* [mixed_law](checks/g1-law-mixed_law.log)

**Coordinate scaling**

* [chord_slope](checks/g1-scale-chord_slope.log)
* [dbl_values](checks/g1-scale-dbl_values.log)
* [extend](checks/g1-scale-extend.log)
* [project](checks/g1-scale-project.log)
* [recover](checks/g1-scale-recover.log)
* [scaled](checks/g1-scale-scaled.log)
* [tangent_slope](checks/g1-scale-tangent_slope.log)
* [unique](checks/g1-scale-unique.log)
* [unpack](checks/g1-scale-unpack.log)

**Unconditional inversion and closure**

* [addition_curve](checks/g1-curve-addition_curve.log)
* [double_curve](checks/g1-curve-double_curve.log)
* [inverse](checks/g1-curve-inverse.log)
* [product](checks/g1-curve-product.log)
* [sum_valid](checks/g1-curve-sum_valid.log)
* [tangent_valid](checks/g1-curve-tangent_valid.log)

**Order and coverage**

* [add](checks/g1-order-add.log)
* [base](checks/g1-order-base.log)
* [bound](checks/g1-order-bound.log)
* [certify](checks/g1-order-certify.log)
* [check](checks/g1-order-check.log)
* [compute](checks/g1-order-compute.log)
* [cover](checks/g1-order-cover.log)
* [go](checks/g1-order-go.log)
* [iter](checks/g1-order-iter.log)
* [last](checks/g1-order-last.log)
* [peel](checks/g1-order-peel.log)
* [period](checks/g1-order-period.log)
* [unit](checks/g1-order-unit.log)

**Checked certificate nodes**

* [field109](checks/g1-certificate-field109.log)
* [field11](checks/g1-certificate-field11.log)
* [field11003](checks/g1-certificate-field11003.log)
* [field11465965001](checks/g1-certificate-field11465965001.log)
* [field1231](checks/g1-certificate-field1231.log)
* [field1263766531](checks/g1-certificate-field1263766531.log)
* [field127](checks/g1-certificate-field127.log)
* [field13](checks/g1-certificate-field13.log)
* [field13327](checks/g1-certificate-field13327.log)
* [field13427688667394608761327070753331941386769](checks/g1-certificate-field13427688667394608761327070753331941386769.log)
* [field17](checks/g1-certificate-field17.log)
* [field173171039](checks/g1-certificate-field173171039.log)
* [field1853641](checks/g1-certificate-field1853641.log)
* [field19](checks/g1-certificate-field19.log)
* [field21888242871839275222246405745257275088696311157297823662689037894645226208583](checks/g1-certificate-field21888242871839275222246405745257275088696311157297823662689037894645226208583.log)
* [field2221](checks/g1-certificate-field2221.log)
* [field229](checks/g1-certificate-field229.log)
* [field233](checks/g1-certificate-field233.log)
* [field2480874801745591](checks/g1-certificate-field2480874801745591.log)
* [field271](checks/g1-certificate-field271.log)
* [field29](checks/g1-certificate-field29.log)
* [field3](checks/g1-certificate-field3.log)
* [field31](checks/g1-certificate-field31.log)
* [field311](checks/g1-certificate-field311.log)
* [field327599](checks/g1-certificate-field327599.log)
* [field35385462869](checks/g1-certificate-field35385462869.log)
* [field3557](checks/g1-certificate-field3557.log)
* [field3691](checks/g1-certificate-field3691.log)
* [field37](checks/g1-certificate-field37.log)
* [field405928799](checks/g1-certificate-field405928799.log)
* [field41](checks/g1-certificate-field41.log)
* [field4562087](checks/g1-certificate-field4562087.log)
* [field491](checks/g1-certificate-field491.log)
* [field4999](checks/g1-certificate-field4999.log)
* [field5](checks/g1-certificate-field5.log)
* [field5501](checks/g1-certificate-field5501.log)
* [field67](checks/g1-certificate-field67.log)
* [field7](checks/g1-certificate-field7.log)
* [field73](checks/g1-certificate-field73.log)
* [field89](checks/g1-certificate-field89.log)
* [field911](checks/g1-certificate-field911.log)
* [field983](checks/g1-certificate-field983.log)
* [fq](checks/g1-certificate-fq.log)
* [two](checks/g1-certificate-two.log)

### Inverse and coset

[Integrated build](checks/jacobian-radix.log) passed. See [specifications](radix/specs/Lib.antt).

| Function | Contract | Rejected change |
|---|---|---|
| inverse | Every inverse-root evaluation scaled by the reciprocal length | [scale by inverse root](checks/radix-inverse.log) |
| twist | Multiply coefficient j by inc^j | [square factor](checks/radix-twist.log) |
| odd_coset | Evaluate the specified inverse coefficients at inc times each forward root power | [wrong shift](checks/radix-odd_coset.log) |

Supporting rejections cover [prefix extension](checks/radix-write_one.log), [distribution](checks/radix-shift_step.log), [strided substitution](checks/radix-shift_eval.log) and [evaluation bound](checks/radix-reduced_eval.log).
The 16-point call rejected changed values for the [reciprocal root](checks/compare-reciprocal.log), [reciprocal length](checks/compare-scale.log) and [coset offset](checks/compare-offset.log).

### Signed windows

[First integrated build](checks/windows-first.log) and [combined build](checks/all-jacobian.log) passed. [Group](g1/proofs/Group.antt) proves associativity, commutativity and cancellation for valid affine inputs. [Window](g1/proofs/Window.antt) proves the following statements. All use the original affine sum and binary fold, now [defined in G1](g1/specs/Lib.antt) and [re-exported by scalar_mul](scalar_mul/specs/Lib.antt).

| Statement | Scope |
|---|---|
| binary | Binary nP agrees with a unary fold when n fits the depth |
| buckets | Descending suffix sums give the digit-weighted sum of signed bases for magnitudes at most h |
| recode | Radix times the carried high part plus the signed digit gives the full multiple, including incoming carry |
| width_three, small | The signed algorithm with 4 positive buckets, 3 doublings per window and 86 windows agrees with fold |
| general, window_msm | Any positive half radix h and count k with (2h)^k ≥ 2^257, with 2^w = 2h for the repeated doublings |
| schedules | The prover's formula k = 256 / w + 1 satisfies the bounds at widths 3, 5, 7, 9, 10, 11, 12 and 13 |
| refinement | Normalizing the Jacobian algorithm msm_xyz gives fold for valid G1 bases and arbitrary unsigned 256-bit scalars, on every certified schedule |

The last theorem uses the exact fast formulas from the Rattle contracts, including the Z=1 mixed suffix optimization. For any prefix of length n it reads bases and scalars by index with infinity and zero defaults, as fold does. See [scope](RESULT.md#jacobian-pass) for the difference between the verified algorithm and Cargo.

**Preservation of the Jacobian representation**

* [double_ready](checks/g1-law-double_ready.log)
* [mixed_ready](checks/g1-law-mixed_ready.log)
* [common_ready](checks/g1-law-common_ready.log)
* [add_ready](checks/g1-law-add_ready.log)

**Group laws**

* [assoc](checks/g1-group-assoc.log)
* [cancel_pair](checks/g1-group-cancel_pair.log)
* [choose](checks/g1-group-choose.log)
* [commute](checks/g1-group-commute.log)
* [crossing](checks/g1-group-crossing.log)
* [draw](checks/g1-group-draw.log)
* [evaluate](checks/g1-group-evaluate.log)
* [finite](checks/g1-group-finite.log)
* [flip](checks/g1-group-flip.log)
* [horizontal](checks/g1-group-horizontal.log)
* [meet](checks/g1-group-meet.log)
* [next_edge](checks/g1-group-next_edge.log)
* [not_inf](checks/g1-group-not_inf.log)
* [oblique](checks/g1-group-oblique.log)
* [resolve](checks/g1-group-resolve.log)
* [rotate](checks/g1-group-rotate.log)
* [secant](checks/g1-group-secant.log)
* [straight](checks/g1-group-straight.log)
* [triangle](checks/g1-group-triangle.log)
* [undo](checks/g1-group-undo.log)
* [vertical](checks/g1-group-vertical.log)
* [vertical_sum](checks/g1-group-vertical_sum.log)
* [zero_sum](checks/g1-group-zero_sum.log)
* [local valid](checks/g1-group-valid.log)
* [local elim_right](checks/g1-group-elim_right.log)

**Window algorithm**

* [all_windows](checks/g1-window-all_windows.log)
* [append](checks/g1-window-append.log)
* [bin_step](checks/g1-window-bin_step.log)
* [binary](checks/g1-window-binary.log)
* [buckets](checks/g1-window-buckets.log)
* [closed](checks/g1-window-closed.log)
* [column](checks/g1-window-column.log)
* [combine_eq](checks/g1-window-combine_eq.log)
* [distribute](checks/g1-window-distribute.log)
* [double_eq](checks/g1-window-double_eq.log)
* [drain_eq](checks/g1-window-drain_eq.log)
* [empty](checks/g1-window-empty.log)
* [entries](checks/g1-window-entries.log)
* [fold_step](checks/g1-window-fold_step.log)
* [general](checks/g1-window-general.log)
* [good](checks/g1-window-good.log)
* [group](checks/g1-window-group.log)
* [initial](checks/g1-window-initial.log)
* [insert](checks/g1-window-insert.log)
* [left](checks/g1-window-left.log)
* [limits](checks/g1-window-limits.log)
* [linear](checks/g1-window-linear.log)
* [negative](checks/g1-window-negative.log)
* [ones_eq](checks/g1-window-ones_eq.log)
* [ones_good](checks/g1-window-ones_good.log)
* [plus](checks/g1-window-plus.log)
* [recode](checks/g1-window-recode.log)
* [refinement](checks/g1-window-refinement.log)
* [repeat_eq](checks/g1-window-repeat_eq.log)
* [restore](checks/g1-window-restore.log)
* [right](checks/g1-window-right.log)
* [scatter_eq](checks/g1-window-scatter_eq.log)
* [schedules](checks/g1-window-schedules.log)
* [shuffle](checks/g1-window-shuffle.log)
* [small](checks/g1-window-small.log)
* [smaller](checks/g1-window-smaller.log)
* [suffix_step](checks/g1-window-suffix_step.log)
* [swap](checks/g1-window-swap.log)
* [swept](checks/g1-window-swept.log)
* [times](checks/g1-window-times.log)
* [vacant](checks/g1-window-vacant.log)
* [valid_total](checks/g1-window-valid_total.log)
* [walk_eq](checks/g1-window-walk_eq.log)
* [weight](checks/g1-window-weight.log)
* [width_three](checks/g1-window-width_three.log)
* [window_msm](checks/g1-window-window_msm.log)
* [windows_eq](checks/g1-window-windows_eq.log)
* [zero_copies](checks/g1-window-zero_copies.log)
* [zeros](checks/g1-window-zeros.log)

### Reference proof elements

The [reference function](scalar_mul/src/lib.rt) proves [Equation](scalar_mul/specs/Lib.antt) using five specified folds. The [combined build](checks/all-jacobian.log) passed. The G2 contracts use affine arithmetic over ordered pairs of Fq values, with i² = −1 and conjugation divided by the norm using the specified power. These are formula contracts.

| Function | Contract | Rejected change |
|---|---|---|
| eq2 | Compare both components | [either component](checks/scalar_mul-eq2.log) |
| sub2 | Component differences | [reverse imaginary difference](checks/scalar_mul-sub2.log) |
| mul2 | Complex product modulo q | [wrong factor](checks/scalar_mul-mul2.log) |
| reciprocal | Conjugate scaled by the reciprocal norm power | [omit conjugation](checks/scalar_mul-reciprocal.log) |
| origin | Affine infinity | [nonzero y](checks/scalar_mul-origin.log) |
| line2 | Affine line result | [reverse difference](checks/scalar_mul-line2.log) |
| double2 | Tangent or infinity | [wrong numerator](checks/scalar_mul-double2.log) |
| add2 | Affine sum including exceptional cases | [reverse slope numerator](checks/scalar_mul-add2.log) |
| scan2 | Binary scalar multiple | [wrong parity](checks/scalar_mul-scan2.log) |
| msm2 | Ordered G2 fold | [repeat scalar zero](checks/scalar_mul-msm2.log) |
| reference | The A, B and C equations in terms of the specified query folds and Fr randomizers | [A](checks/scalar_mul-reference-a.log), [B](checks/scalar_mul-reference-b.log), [C](checks/scalar_mul-reference.log) |

The G2 [binary step](checks/scalar_mul-step2.log) and [fold step](checks/scalar_mul-next2.log) also rejected changed statements.

## Prover and verifier extensions

[Batch build](checks/gap-batch.log) passed. The [batch function](g1/src/lib.rt) proves each of N results is zero for a skipped zero denominator and the individual inverse otherwise. The forward invariant proves the product stays nonzero. The reverse invariant describes both the unconsumed prefixes and the finished suffix. Rejected [backward update](checks/g1-batch.log) and [inverse recovery](checks/g1-recover_inverse.log). Replay with `tools/check-batch`.

[Packed build](checks/gap-packed.log). [chunk](checks/packed-chunk.log) combines two neighboring little-endian limbs with zero extension. [digit](checks/packed-digit.log) reads bits 0 through 256 at widths through 13. [signed](checks/packed-signed.log) returns the magnitude and negative flag with the sibling's tie rule, including negative zero. [trim](checks/packed-trim.log) discards distant limbs, [high](checks/packed-high.log) identifies the carry, [balance](checks/packed-balance.log) proves one step and [partial_sum](checks/packed-partial_sum.log) tracks the remainder. [recompose](checks/packed-recompose.log) proves that the weighted positive columns equal the scalar plus the weighted negative columns for any positive width, count 256 / width + 1. Links are rejected changes. Replay with `tools/check-packed`.

[Iterative transform](radix/proofs/Lib.antt) and [address proofs](radix/proofs/Iter.antt) passed the [build](checks/gap-fft.log). The inplace contract states the same pointwise evaluation as fft, through log size 28. The model theorem iterative_fft uses Domain alone. Replay the following rejected changes with `tools/check-iter`.
* [reverse](checks/radix-reverse.log) `i / 2 -> i / 3`
* [inplace](checks/radix-inplace.log) `t[j * s] -> t[j]`
* [range](checks/radix-range.log) `rev k i < 2 ^ k -> rev k i < 2 ^ k - 1`
* [top](checks/radix-top.log) `2 * rev k i + b -> 2 * rev k i + i`
* [involution](checks/radix-involution.log) `rev k (rev k i) ≡ i -> rev k (rev k i) ≡ k`
* [permutation](checks/radix-permutation.log) `swaps m k a x ≡ -> swaps m k a m ≡`
* [powers](checks/radix-powers.log) `tab w j ≡ w ^ j -> tab w j ≡ w ^ w`
* [frame](checks/radix-frame.log) `row m o h s t a x ≡ a x -> row m o h s t a x ≡ a o`
* [lanes](checks/radix-lanes.log) `plus u v -> plus v v`
* [tail](checks/radix-tail.log) `blocks m h s t a x ≡ a x -> blocks m h s t a x ≡ a h`
* [block](checks/radix-block.log) `≡ row h o h s t -> ≡ row h o h h t`
* [butterfly_at](checks/radix-butterfly_at.log) `plus u (times v w) -> plus u (times u w)`
* [layout](checks/radix-layout.log) `values a m (rev r b) (2 ^ r) w j -> values a m (rev r b) (2 ^ r) w b`
* [iterative_fft](checks/radix-iterative_fft.log) `iterative k w a j ≡ -> iterative k w a k ≡`
* [write_two](checks/radix-write_two.log) `(store (store f i u) j v) -> (store (store f i v) j u)`

[Witness through proof elements](checks/gap-prover.log) passed. The [specification](prover/specs/Lib.antt) uses both matrix products and all three Coset predicates to determine the H scalars. The M private inputs are the witness suffix. The result satisfies Equation on these five query folds. Rejected changes cover [dot](checks/prover-dot.log), [evaluate](checks/prover-evaluate.log), [products](checks/prover-products.log), [residual](checks/prover-residual.log), [private](checks/prover-private.log), [prove](checks/prover-prove.log) and [write_one](checks/prover-write_one.log). Replay with `tools/check-path`.

[Verifier arithmetic](checks/gap-tower.log) passed. [Contracts](tower/src/lib.rt) check complex operations, cubic and quadratic convolution in the [tower basis](tower/specs/Lib.antt), raw point and line formulas, and multiplication by an evaluated line. The following changes were rejected by `tools/check-tower`.
* [add2](checks/tower-add2.log) `x.1,y.1 -> x.0,y.1`
* [sub2](checks/tower-sub2.log) `x.1,y.1 -> y.1,x.1`
* [mul2](checks/tower-mul2.log) `sub(c,a) -> sub(c,b)`
* [square2](checks/tower-square2.log) `add(d,d) -> sub(d,d)`
* [xi](checks/tower-xi.log) `add2(four,four) -> add2(four,two)`
* [cross](checks/tower-cross.log) `a),b) -> b),b)`
* [add6](checks/tower-add6.log) `x.2,y.2 -> x.1,y.2`
* [shift](checks/tower-shift.log) `x.0,x.1 -> x.1,x.0`
* [mul6](checks/tower-mul6.log) `xi(c) -> xi(b)`
* [square6](checks/tower-square6.log) `ac,ac -> ac,ab`
* [mul12](checks/tower-mul12.log) `x.0,y.1 -> x.1,y.1`
* [square12](checks/tower-square12.log) `ab,ab -> ab,square6(x.1)`
* [is_zero](checks/tower-is_zero.log) `&& -> ||`
* [identity](checks/tower-identity.log) `Ext(one(),zero()) -> Ext(zero(),one())`
* [tangent](checks/tower-tangent.log) `mul2(nz,zz) -> mul2(nz,z)`
* [double](checks/tower-double.log) `is_zero(t.1) -> is_zero(t.0)`
* [join](checks/tower-join.log) `mul2(y,cube) -> mul2(y,hh)`
* [chord](checks/tower-chord.log) `mul2(nz,q.y) -> mul2(nz,q.x)`
* [sum](checks/tower-sum.log) `mul2(t.2,q.2) -> mul2(t.2,t.2)`
* [scale](checks/tower-scale.log) `mul(e.1,n) -> mul(e.0,n)`
* [line](checks/tower-line.log) `scale(l.0,y) -> scale(l.0,x)`
* [step](checks/tower-step.log) `line(l,x,y) -> line(l,y,x)`
* [comm2](checks/tower-comm2.log) `m2 x y ≡ m2 y x -> m2 x y ≡ m2 y y`
* [comm6](checks/tower-comm6.log) `m6 x y ≡ m6 y x -> m6 x y ≡ m6 y y`

[Sample](sample/src/main.rt) returns the [specified byte](sample/specs/Lib.antt) from batch inversion, crossing signed digit, iterative FFT and a squared tangent line evaluation. [Wrong inverse slot](checks/sample-main.log) rejected. The IO driver verifies call domains only. Changes to its [width](checks/exercise-windows.log), [root](checks/exercise-transforms.log) and [scale](checks/exercise-equation.log) failed. Replay with `tools/check-linked`.

Fq2 inversion passed the [G1](checks/gap-batch.log) and [tower](checks/gap-tower.log) builds. The strengthened Fq batch also gives the unit product for nonzero reduced inputs. Changes were rejected for [contradict](checks/g1-contradict.log), [no_root](checks/g1-no_root.log), [norm_zero](checks/g1-norm_zero.log), [norm2](checks/g1-norm2.log), [conjugate](checks/tower-conjugate.log) and [batch2](checks/tower-batch2.log). Replay with `tools/check-norm` and `tools/check-tower`.

[Pairing arithmetic](checks/gap-pairing.log) passed. The [spec](pairing/specs/Lib.antt) gives one-term Miller state by the low 64 bits of 6u+2, followed by two extra chords. Binary powering checks all 2,790 bits of (q¹²−1)/r and the exact exponent and loop bounds. Rejected [unit](checks/pairing-unit.log), [psi](checks/pairing-psi.log), [extra](checks/pairing-extra.log), [advance](checks/pairing-advance.log), [miller](checks/pairing-miller.log), [final_power](checks/pairing-final_power.log), [at_bit](checks/pairing-at_bit.log), [next](checks/pairing-next.log) and [step](checks/pairing-step.log). Replay with `tools/check-pairing`. The [stream driver](checks/gap-paircheck.log) has no functional IO contract.

[Live G1 batch round](checks/gap-buckets.log) passed. [denominator](checks/g1-denominator.log) marks skipped slots, [complete](checks/g1-complete.log) uses the individual inverse to recover the affine sum, and [batch_add](checks/g1-batch_add.log) proves all N pairs at once by applying batch to the denominator array. The links record rejected changes. Replay with `tools/check-batch`. The [window driver](buckets/src/main.rt) has no functional IO or scheduling contract.

[Combined verification](checks/all-gaps.log) passed all 25 targets. This section links 78 distinct rejected mutations. The stream drivers for pairing and bucket rounds use Rust dialect IO without functional claims. The checked libraries and sample use total contracts. See [build and replay instructions](BUILDING.md#prover-and-verifier-extensions).

## Wallet arithmetic

[Combined build](checks/money-build.log) and [replay commands](BUILDING.md#wallet-arithmetic). Each row covers the total Rattle function on its stated types and preconditions. Each link records a separate false variant and the checker diagnostic. [Findings](FINDINGS.md) gives the input representations and the outstanding JavaScript cases. A zero refusal sentinel is distinct from a valid positive amount. All rates are per 10,000 unless specified.

### [fees](fees/src/lib.rt)

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `withdrawal` | Negative safe external amount, nonnegative safe fee, and priority price from zero through 200,000 | proved | `CRATE=fees tools/trial withdrawal` | [Rejected](checks/fees-withdrawal.log) `price <= 200_000 -> price < 200_000` |
| `band` | Accept 1, 25 and 50, plus 10, 15, 30 and 40 for tiers or historic settlement | proved | `CRATE=fees tools/trial band` | [Rejected](checks/fees-band.log) `bps == 50 -> bps == 51` |
| `basis` | Only a positive safe basis and a payer distinct from both recipients | proved | `CRATE=fees tools/trial basis` | [Rejected](checks/fees-basis.log) `value > 0 -> value > 1` |
| `charge` | Floor of amount times bps divided by 10,000, at most the amount through 100% | proved | `CRATE=fees tools/trial charge` | [Rejected](checks/fees-charge.log) `/ 10_000 -> / 10_001` |
| `split` | Buyback gets 30% rounded down, and treasury plus buyback is exactly the fee | proved | `CRATE=fees tools/trial split` | [Rejected](checks/fees-split.log) `u128 * 30 / -> u128 * 29 /` |
| `transfers` | Treasury first, buyback second only when positive, with the exact split of the total | proved | `CRATE=fees tools/trial transfers` | [Rejected](checks/fees-transfers.log) `b == 0 -> b == 1` |
| `capacity` | A safe balance plus this share must cover positive safe rent | proved | `CRATE=fees tools/trial capacity` | [Rejected](checks/fees-capacity.log) `>= minimum as -> > minimum as` |
| `tier` | Lowest rate at the inclusive held and locked USD thresholds, never above 50 | proved | `CRATE=fees tools/trial tier` | [Rejected](checks/fees-tier.log) `locked >= 250  -> locked > 250` |
| `upgrade` | Increasing either or both holdings cannot raise the tier rate | proved | `CRATE=fees tools/trial upgrade` | [Rejected](checks/fees-upgrade.log) `tier(more_h, more_l) -> tier(h, more_l)` |
| `choice` | Promo before expiry, otherwise the lower of tier and the applicable 30-day invite rate | proved | `CRATE=fees tools/trial choice` | [Rejected](checks/fees-choice.log) `now < 1_795 -> now <= 1_795` |
| `vest` | Exact escrow total and unlocked amount through the cliff and capped whole periods, never above total | proved | `CRATE=fees tools/trial vest` | [Rejected](checks/fees-vest.log) `now < cliff -> now <= cliff` |
| `locked` | Remaining after the greater of claimed and unlocked, floored at zero and capped by the vault | proved | `CRATE=fees tools/trial locked` | [Rejected](checks/fees-locked.log) `left as u64 -> 0` |
| `eligible` | Positive locked balance, safe positive creation, at most one hour early, start by cliff, cliff at least 90 days after creation | proved | `CRATE=fees tools/trial eligible` | [Rejected](checks/fees-eligible.log) `3_600 -> 3_599` |
| `change` | Exact next cliff or period boundary strictly in the future, zero if none | proved | `CRATE=fees tools/trial change` | [Rejected](checks/fees-change.log) `if now < cliff -> if now <= cliff` |
| `budget` | Floor of total × 10,000 / (10,000 + bps), with input plus rounded fee within total | proved | `CRATE=fees tools/trial budget` | [Rejected](checks/fees-budget.log) `* 10_000 -> * 9_999` |
| `sized` | After reserves, speed, rent and extra rent, the capped size fits including its fee, or fails below a million | proved | `CRATE=fees tools/trial sized` | [Rejected](checks/fees-sized.log) `5_250_000u128 -> 5_250_001u128` |
| `priority` | Smallest lamport charge covering units times micro-lamport price | proved | `CRATE=fees tools/trial priority` | [Rejected](checks/fees-priority.log) `999_999 -> 999_998` |
| `speed` | Clip the estimate or fallback 1 to preset and remaining room, refuse when even 1 cannot fit | proved | `CRATE=fees tools/trial speed` | [Rejected](checks/fees-speed.log) `45_000_000_000 -> 44_000_000_000` |
| `compute` | Direct limit is ceiling of 6/5 of units through 400,000, zero for missing or excessive use | proved | `CRATE=fees tools/trial compute` | [Rejected](checks/fees-compute.log) `(units * 6 + 4 -> (units * 6 + 3` |
| `debit` | Direct maximum includes buy input only on buys, fee on input or sell minimum, rent, tip and the greater network ceiling | proved | `CRATE=fees tools/trial debit` | [Rejected](checks/fees-debit.log) `5_000u128 -> 5_001u128` |
| `routed` | Exact maximum debit and nonnegative post-swap balance floor, counting intermediate rent | proved | `CRATE=fees tools/trial routed` | [Rejected](checks/fees-routed.log) `2_750_000 -> 2_750_001` |
| `reviewed` | Safe gross and independent ceilings of 3,500,000 billionths and 6,000,000 lamports | proved | `CRATE=fees tools/trial reviewed` | [Rejected](checks/fees-reviewed.log) `rate <= 3_500_000 -> rate < 3_500_000` |
| `provider` | Rent plus floor of gross times rate in billionths | proved | `CRATE=fees tools/trial provider` | [Rejected](checks/fees-provider.log) `+ rent as u64 -> + 0` |
| `gross` | Closed-form least gross delivering exactly the positive need, with its predecessor insufficient | proved | `CRATE=fees tools/trial gross` | [Rejected](checks/fees-gross.log) `(q + 1) as u64 -> (q + 2) as u64` |
| `needed` | Pay the debt or one above the pool minimum, whichever is greater | proved | `CRATE=fees tools/trial needed` | [Rejected](checks/fees-needed.log) `owed > least -> owed >= least` |
| `quote` | Exact gross or refusal by desired amount, safe combined capacity and fee ceiling before the SDK veto | proved | `CRATE=fees tools/trial quote` | [Rejected](checks/fees-quote.log) `size - desired > ceiling -> size - desired >= ceiling` |

### [triggers](triggers/src/lib.rt)

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `valid` | At least one exit, only one TP type, exact share menu and inclusive gain, loss, SOL and slippage bounds | proved | `CRATE=triggers tools/trial valid` | [Rejected](checks/triggers-valid.log) `tp < 500 -> tp <= 500` |
| `wide` | Two limbs represent the exact product of a 128-bit number and a 32-bit factor | proved | `CRATE=triggers tools/trial wide` | [Rejected](checks/triggers-wide.log) `low % b -> low % 1` |
| `exits` | Positive token count and inclusive entry-relative TP and SL comparisons, mutually exclusive at positive cost | proved | `CRATE=triggers tools/trial exits` | [Rejected](checks/triggers-exits.log) `b >= d -> b > d` |
| `net_hint` | Quote hint only for positive token count and display value times share reaching the SOL target | proved | `CRATE=triggers tools/trial net_hint` | [Rejected](checks/triggers-net_hint.log) `>= target -> > target` |
| `net` | Exact worst-case debit including venue, intermediate, speed and network costs, with target met exactly when covered | proved | `CRATE=triggers tools/trial net` | [Rejected](checks/triggers-net.log) `+ 250_000 -> + 250_001` |
| `pick` | Stop wins any overlap, otherwise take-profit wins a hit, otherwise neither | proved | `CRATE=triggers tools/trial pick` | [Rejected](checks/triggers-pick.log) `if stop -> if take` |
| `hit` | Positive inputs and outputs meet an inclusive below or above ratio by cross multiplication | proved | `CRATE=triggers tools/trial hit` | [Rejected](checks/triggers-hit.log) `a <= b -> a < b` |
| `divisor` | Positive greatest common divisor for a positive first argument | proved | `CRATE=triggers tools/trial divisor` | [Rejected](checks/triggers-divisor.log) `{ a } else -> { 1 } else` |
| `cap` | Below keeps the ratio, above returns the exact reduced ratio raised by slippage | proved | `CRATE=triggers tools/trial cap` | [Rejected](checks/triggers-cap.log) `10_000 + slip -> 10_001 + slip` |
| `moved` | Reduced price from the initial quote times the signed move factor | proved | `CRATE=triggers tools/trial moved` | [Rejected](checks/triggers-moved.log) `* 10_000 -> * 10_001` |
| `floor` | Least positive output meeting the cap, with one unit less insufficient | proved | `CRATE=triggers tools/trial floor` | [Rejected](checks/triggers-floor.log) `l as u128 - 1 -> l as u128 - 0` |
| `approved` | Exact budget and submitted floor, minimum at least the floor | proved | `CRATE=triggers tools/trial approved` | [Rejected](checks/triggers-approved.log) `minimum >= floor -> minimum > floor` |
| `market` | Reduced cents × 10¹³ over micro-dollar SOL price times raw supply | proved | `CRATE=triggers tools/trial market` | [Rejected](checks/triggers-market.log) `10_000_000_000_000 -> 10_000_000_000_001` |
| `cents` | Inverse display in cents rounded to nearest, halves up, for 32-bit micro-price and 64-bit supply | proved | `CRATE=triggers tools/trial cents` | [Rejected](checks/triggers-cents.log) `lo * m + d / 2 -> lo * m + d / 3` |

### [amounts](amounts/src/lib.rt)

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `minimum` | Floor of quote times retained bps, never above quote, zero denotes refusal | proved | `CRATE=amounts tools/trial minimum` | [Rejected](checks/amounts-minimum.log) `slip > 1_000 -> slip >= 1_000` |
| `limited` | Raise the slippage result to the floor, reject over-quote floors or excess slippage | proved | `CRATE=amounts tools/trial limited` | [Rejected](checks/amounts-limited.log) `limit > quote -> limit >= quote` |
| `within` | Largest allowed route slippage still meeting the floor, 1001 for a miss | proved | `CRATE=amounts tools/trial within` | [Rejected](checks/amounts-within.log) `limit > quote -> limit >= quote` |
| `sale` | Floor of held units times share, at most the holding, reject zero at the caller | proved | `CRATE=amounts tools/trial sale` | [Rejected](checks/amounts-sale.log) `/ 10_000 -> / 10_001` |
| `scale` | Exact floor of a units conversion with a positive denominator, in either direction | proved | `CRATE=amounts tools/trial scale` | [Rejected](checks/amounts-scale.log) `scaled ->     q` |
| `precision` | After splitting valid digit fields, check nonzero, lengths and decimal policy | proved | `CRATE=amounts tools/trial precision` | [Rejected](checks/amounts-precision.log) `whole <= 20 -> whole < 20` |
| `parse` | Whole plus padded fractional units combine exactly and recover both parts | proved | `CRATE=amounts tools/trial parse` | [Rejected](checks/amounts-parse.log) `+ fraction as u128 -> + 0` |
| `format` | Quotient and remainder are exact and recombine to the input | proved | `CRATE=amounts tools/trial format` | [Rejected](checks/amounts-format.log) `raw % unit as u128 -> raw % 1u128` |
| `trade` | Only positive amounts through safe SOL or unsigned 64-bit token maximum | proved | `CRATE=amounts tools/trial trade` | [Rejected](checks/amounts-trade.log) `raw > 0 -> raw > 1` |
| `display` | Truncate at the display cut or round up to the least covering amount | proved | `CRATE=amounts tools/trial display` | [Rejected](checks/amounts-display.log) `q + 1 -> q + 0` |
| `lamports` | Exact nine-place amount, zero for zero or above the safe maximum | proved | `CRATE=amounts tools/trial lamports` | [Rejected](checks/amounts-lamports.log) `raw < 9_007 -> raw <= 9_007` |

### [schedule](schedule/src/lib.rt)

| Function | Contract | Status | Command | Mutation |
|---|---|---|---|---|
| `terms` | Distinct-mint count, mode, five cadences, 2–30 rounds, two per token minimum and positive 20-digit input of at least 0.01 SOL | proved | `CRATE=schedule tools/trial terms` | [Rejected](checks/schedule-terms.log) `count <= 30 -> count < 30` |
| `rounds` | Earlier legs receive the extra rounds, each has at least two, and prefix counts reach exactly the requested count | proved | `CRATE=schedule tools/trial rounds` | [Rejected](checks/schedule-rounds.log) `i < count % -> i <= count %` |
| `leg` | Exact deposit, fee floor and 30 million reserve, prefix costs telescope to count times each, first leg is largest | proved | `CRATE=schedule tools/trial leg` | [Rejected](checks/schedule-leg.log) `30_000_000 -> 30_000_001` |
| `cap` | Gross private funding cap equals one rung per mint | proved | `CRATE=schedule tools/trial cap` | [Rejected](checks/schedule-cap.log) `* k as u128 -> * 1` |
| `fits` | Largest leg with fee and reserve fits, implying total buy input at most the combined net funding | proved | `CRATE=schedule tools/trial fits` | [Rejected](checks/schedule-fits.log) `required <= net -> required < net` |
| `timing` | Offset, interval and round time agree with the interleaved schedule | proved | `CRATE=schedule tools/trial timing` | [Rejected](checks/schedule-timing.log) `j as u64 * step -> i as u64 * step` |
| `deadline` | Half-interval setup grace with a 15-minute minimum, explicit first fill only beyond 60 seconds | proved | `CRATE=schedule tools/trial deadline` | [Rejected](checks/schedule-deadline.log) `begin > now -> begin >= now` |

