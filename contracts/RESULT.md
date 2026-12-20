# Verification record

The [wallet arithmetic pass](#wallet-arithmetic) adds 58 checked functions and a linked comparison driver. The [30-target build](checks/money-build.log) includes all earlier targets.

The [combined build](checks/all-gaps.log) passed all 25 targets, including the original 17. All 25 theorem files were nonempty. The nine binaries matched their verdicts byte for byte. No axioms were reported or verdict axiom files emitted. The four independent exit checks returned 151, 168, 145 and 89. The [extension record](#prover-and-verifier-extensions) describes the new contracts, [78 rejected changes](PROVED.md#prover-and-verifier-extensions) and three differential runs. See [remaining scope](#remaining-scope) for the current boundaries and [BUILDING.md](BUILDING.md#prover-and-verifier-extensions) for reproduction.

The [previous combined build](checks/all-jacobian.log) passed for all 17 targets. See the [Jacobian results](#jacobian-pass), [rejection records](PROVED.md#jacobian-pass) and [remaining work](#open-goals).

The [prover arithmetic pass](#prover-arithmetic) adds 47 checked function contracts and a test driver. The [combined build](checks/prover-build.log) passed for all 17 targets. The later [Jacobian pass](#jacobian-pass) proves the corresponding group and MSM statements.

All 51 earlier contracted Rattle functions in [PROVED.md](PROVED.md) passed, including the 39 from the earlier pass. The table links 59 distinct rejection logs covering those functions and eight supporting theorems. This covers the two earlier passes.

## Earlier pass

Field proved. `tools/check-bazel build //field:field` exited 0 (51 actions, 132.164s). Outputs include bazel-bin/field/field.theorem, field.tests.theorem and field.typing. No axioms printed. Dense Poseidon and the linked program passed. The [sparse target](checks/sparse-build.log) now passes with its original contract.

Use tools/check-bazel in place of bazel for the sandbox. It runs Bazelisk using the outside test's pinned 9.3.1, a lane-local output root and the existing repository cache with downloads disabled. Seeded registry hashes from the compiler checkout's lock file for offline resolution. The default cache was read-only and the first escalation failed.

The first run of `tools/check-bazel run //field:field.dev -- --only zero` reached AnTT. Source syntax, endian imports and generated names resolved. In import_words the second residue must be removed with mul-mod-mod in the forward direction. Removed the three explicit question-mark declarations so the checker generates open obligations for step and montgomery without blocking all focused trials. No contract changed.

Added one from R mod p and equal by limb comparison (contract on decoded field values). The default tactic accepted both and zero. Three corresponding return mutations failed. For iteration, `tools/trial NAME` executes the actual Bazel-built field.dev in its runfiles with `--only NAME`. Each `checks/field-NAME.log` begins with the replacement inside NAME and records the rejected run. Source is restored by tools/mutate.py.

Focused trials and false variants completed through neg (including split, adc, sbb, sum, difference, reduce_once, add, sub), plus from_montgomery. Repeated the add and sub mutations with both operands still used so that the handwritten proofs failed on arithmetic instead of missing projections. Checking from_words_mod_order also visits step and initially failed there.

mac passed with mac_bound and failed without carry. For step, applied cancels to the low correction word, lifted the representation equation through multiplication by the digit and used grind_qf to combine columns (omega alone failed). step_bound proves the output range. The default tactic discharged high addition and the entire montgomery trial. The step mutation used the previous column's carry and failed in the combined equation.

All 24 field functions passed individually. For the two byte imports, collect_id and expand expose the 32 input bytes via get_or. The standard library's get_elem?-eq-get_or then identifies each destructured variable for the endian fold. The LE branch inversion exhausted grind's limit on the false variant. The BE swap left a goal. These diagnostics indicate proof failure. They give no checked counterexample. No axiom added.

## Poseidon

The original names and loop invariant types elaborated. Removed four question-mark answers to expose individual obligations. coefficient now instantiates Valid at the requested index and connects the element reads with get_or. For table, checked folds over groups of four limbs and valid proves this implies the original quantified property. all_checked computes all four static cases using refl. Focused table, partials, coefficient, fifth and dot passed.

mix passed using tabulate length and indexing plus a lemma for extending an array prefix. plain passed using that prefix proof, preservation of the untouched suffix, and the zero and successor equations of rounds. The checker rejected a repeated matrix row and one fewer early full round. The optimized sparse algorithm initially had an open equivalence goal, so it now has its own proved-mode target //sparse:sparse with the same contract imported from poseidon and public dense helpers. The extension below closes this earlier goal.

The four fixed-arity hash functions each prepend the zero capacity lane and return lane zero after plain. Each passed and rejected a changed lane or input. `tools/check-bazel build //poseidon:poseidon` exited 0 (9 actions, 8.542s). Outputs include bazel-bin/poseidon/poseidon.theorem, poseidon.tests.theorem and poseidon.typing. No axioms printed. The proof uses the checked-in static tables as data. It covers their lengths, bounds and use. Their provenance is outside the proof.

## Linked program

`tools/check-bazel run //example:example.dev -- --only main` passed. Changing the fee from 200 to 100 failed the return proof. `tools/check-bazel build //example:example` succeeded in 8.727s. The process status is the low byte of hash2(59, 0). Its arguments are the 99% floor of the 30% share of 200, and the only trade size allowed by the spendable bound and threshold. `python3 -B tools/check-example.py` printed `expected 151, process returned 151`. The independent computation uses the same static data. No axiom printed and no .verdict.axioms was emitted.

Bazel wrote `bazel-bin/example/example.theorem`, `example.tests.theorem`, `example.verdict`, and `example.verdict.cache/` including `Program.oantt` and quoted buyback, field and poseidon modules. The published `bazel-bin/example/example` matched `example.verdict` byte for byte (186440 bytes). This checks a linked program using the three libraries, including hash2. The proofs of other entry points such as hash4 are library results. The program makes no claim about the unproved benchmark.

The earlier [combined build](checks/build.log) of buyback, field, poseidon and example succeeded. Each of the 39 functions in those targets has a rejected mutation in [PROVED.md](PROVED.md). Rechecked the three existing buyback proofs and their mutations here. A second mutation of from_le_bytes that returns zero on every accepted input failed its proof without reaching the work limit. The [earlier branch inversion](checks/field-from_le_bytes-branch.log) remains recorded separately.

## Sparse equivalence

`tools/check-bazel build //sparse:sparse` [passed](checks/sparse-build.log). For every input state of width 2 through 5, the result equals `specs.plain state`, including every output lane. The only precondition bounds the width. The [earlier open goal](checks/sparse-open.log) is historical.

1. The [optimized library](checks/optimized-build.log) implements the sparse step and its loop. The proofs track the first row dot product, the updated column and the number of completed rounds.
2. At partial round r, shift the dense state by the dense round constants. Keep the first coordinate and apply an affine transformation to the remaining coordinates. The [simulation proof](optimized/specs/Lemmas/Simulation.antt) checks that applying the sparse matrix with its folded key gives the next basis applied to the dense matrix result. This identity holds for an arbitrary first scalar, so the proof can substitute the fifth power and induct over the partial rounds.
3. [Affine.antt](optimized/specs/Lemmas/Affine.antt) proves that comparing coefficients and offsets suffices for equality on every input. For each width the checker evaluates the comparisons for every round, plus the entry and exit identities. The [witness data](optimized/specs/Lemmas/Witness.antt) can be recomputed with [check-sparse.py](tools/check-sparse.py). AnTT checks the data against the actual table expressions independently of the script. No matrix relation is assumed.
4. The [caller proof](sparse/proofs/Lib.antt) tracks the first three and last three dense rounds. The fourth layer, compressed offsets, entry matrix, partial block and first trailing full round connect via `bridge` and `resume`. The caller uses the proved compressed implementation.

No remaining Rattle or AnTT blocker. The default search reached its step limit when asked to connect the whole block at once. A separate equality for the input to the block and an explicit application of the iteration function closed that goal. Some rejected mutations also reached tactic limits. They record failed checks, without claiming counterexamples.

## Notes

[Build passed](checks/notes-build.log) and each of the three input substitutions left an open return goal. The API mirrors the sibling's commitment, free nullifier and Utxo nullifier. Values are field elements except for the u32 index. Mint encoding and secret generation are outside these contracts.

## Merkle paths

[Build passed](checks/merkle-build.log). The loop invariant equates node to the fold of the first i levels. The [proof](merkle/proofs/Lib.antt) uses both in-bounds reads and the fold successor equation. Reversing a set bit failed preservation and comparing the recomputed root with the leaf failed the return goal. Paths use [bool; 26] so invalid byte directions cannot be represented. There is no assertion that a path came from a particular tree.

## Linked path example

The [transfer build](checks/transfer-build.log) passed with a verdict. Setting bit 4 instead of 5 failed the contract. `python3 -B tools/check-transfer.py` printed `expected 168, process returned 168`. This example recomputes a synthetic path. It performs no insertion and makes no claim about an actual pool root.

## Differential run

The [Rattle test driver](checks/differential-final.log) built with the ordinary binary rule and linked the same .rt libraries. The offline Cargo test built wisp_poseidon as a path dependency, sampled canonical field elements by rejection, used random u32 indices with their low 26 bits for directions, and compared all 32 bytes of each field plus the boolean. The negative candidate was the reference root plus one in the field. The [run](checks/differential.log) printed

```text
1024 cases matched for commitment, nullifier, note_nullifier, root and verify (512 true, 512 false)
```

The Rattle driver also compared every output lane of sparse and dense permutations at all four widths for each case. Its generic helper checks the width bounds before calling either library. The deterministic test uses no external input files. The comparison protocol and reference implementation are outside the functional proofs.

## Final checks

The [combined build](checks/combined.log) of all ten targets passed with no axioms reported. All ten have nonempty .theorem files. The published binaries for example, transfer and differential matched their respective verdicts byte for byte. None emitted a .verdict.axioms file. The independent exit checks returned 151 for example and 168 for transfer. `python3 -B tools/check.py` also passed with 512 field vectors, six field boundaries, 32 permutation vectors per width and a nonzero capacity case for each width.

## Prover arithmetic

The [proof index](PROVED.md#prover-arithmetic) links the rejected mutations. See [BUILDING.md](BUILDING.md#prover-arithmetic) for reproduction.

1. **Fq proved** in the [full build](checks/fq-build.log) with all 24 [mutations](PROVED.md#fq) rejected. [Specialization](tools/fq.py) shares source with Fr, including the proof text. Both the correction equation and the tactic's arithmetic rely on concrete numerals. The targets are separately checked instances, with no generic theorem over arbitrary moduli.
2. **G1 formulas proved** against the power-based affine specification, with separate conditional closure results.
3. **Forward NTT proved** for arbitrary k, given the length and root conditions below.
4. **Reference scalar multiplication and MSM proved** against binary multiples and an ordered fold.
5. [Linked example](PROVED.md#linked-arithmetic) proved. `python3 -B tools/check-arithmetic.py` printed `expected 145, process returned 145`. The Python check uses modular division and direct polynomial evaluation with a root derived from 5.

### G1 scope

[All 11 reference contracts](PROVED.md#g1-reference) passed and rejected their mutations. The affine specification uses inv(x) = x^(q−2) mod q. The loop proof uses exponent addition and reduction, and the fixed bits check against q−2. These function contracts need no premise about inversion or primality. [Separate lemmas](PROVED.md#curve-lemmas) prove identity, inverse-point cancellation and doubling inside addition. The coordinate recovery and closure lemmas require d·inv(d) = 1 for the relevant denominator d. They use modular polynomial equalities, including elimination of the line equation from the cubic. The [later inverse theorem](#jacobian-pass) supplies that premise for every nonzero canonical denominator. The reference handles every input triple by its affine model, with (0,0) for infinity.

### NTT scope

[Five contracts](PROVED.md#forward-ntt) passed including the false variants' rejection. The butterfly proof covers arbitrary Fr inputs. The fixed forward transforms at k = 1, 2, 3 check every lane at its root power. The specification takes k as an argument. [The general transform](PROVED.md#general-radix-2-transform) subsequently passed for arbitrary k on the stated domain. It uses recursive even and odd vectors, with a paired prefix invariant for the low and high outputs. The proof checks the domain at the 16-point test call.

### Scalar scope

[All four contracts](PROVED.md#scalar-multiplication-and-msm) passed with rejected mutations. The binary definition counts two copies of the half multiple plus one base when odd. The theorem covers the entire decoded Fr, with no precondition on its bits. The MSM fold covers any const length. The [window proof](g1/proofs/Window.antt) subsequently established equivalence with unary repetition and signed windows.

### Prover differential run

The [Rattle driver](compare/src/main.rt) linked the five new proved libraries and the [offline Cargo test](tools/prover/src/main.rs) built the sibling as a path dependency. The [extended run](checks/prover-radix.log) printed

```text
1024 cases matched for Fq, G1, scalar_mul, two-term MSM, butterfly and FFT 2/4/8/16 (53 full field values per case)
```

Each test generated fresh synthetic field elements by rejection sampling and random multiples of (1,2). Every block of 16 also exercised left and right identity, a repeated point normalized on one side, and an inverse pair. Both scalars came from the entire canonical range. The reference cross-checked its windowed sum against independent scaling and addition. The test compares canonical bytes and checks curve membership at runtime. The comparison protocol has no functional proof.

### Final prover checks

The [combined build](checks/prover-build.log) succeeded. All 17 theorem files are nonempty. The five executables match their verdicts byte for byte, with no verdict axiom files and no axioms reported. Independent exit checks matched 145 for arithmetic, 151 for example and 168 for transfer. The final differential rerun matched the extended result above. The [index](PROVED.md#prover-arithmetic) links 90 distinct rejected changes covering 47 functional contracts, 42 supporting statements and the test driver's root obligation. Rejection records a failed check, with no claim of a checked counterexample.

### Earlier goals

These goals from the previous pass are retained verbatim. The [Jacobian pass](#jacobian-pass) addresses both.

2. `g1`: points in Jacobian or projective form as the prover uses them; prove `double` and `add` (and mixed add if used) correct against an affine specification of the curve group law on y^2 = x^3 + 3, including the exceptional cases (identity, doubling inside add, inverses); prove `to_affine`.

4. `scalar_mul` (double-and-add) against "n times P" in the specification, then a statement for the multi-scalar sum as a fold, proved for the simple reference algorithm; relating the windowed/Pippenger variant to it is a stretch goal.

## Jacobian pass

The [combined build](checks/all-jacobian.log) passed. All 17 targets have nonempty theorem files. All five executables matched their verdicts byte for byte. No axioms were reported and no verdict axiom files were present. The independent exit checks returned 145 for arithmetic, 151 for example and 168 for transfer. See [reproduction](BUILDING.md#jacobian-inverse-transform-and-coset-checks) and the [proof index](PROVED.md#jacobian-pass). The index links 187 distinct rejected changes from this pass. A rejected mutation is a failed proof check. The diagnostic alone does not certify a counterexample.

### Normalization, inversion and closure

The [Rattle code](g1/src/lib.rt) follows the operation order and exceptional branches in the sibling G1 routines. Its contracts give exact output triples for every input, and compare their normalized values to the same tangent and sum as the affine functions. The [scaling proof](g1/proofs/Scale.antt) shows that the line equations after multiplying by Z² and Z³ determine the normalized result uniquely. The inputs for addition have canonical coordinates and reserve the affine sentinel (0,0) for infinity. All canonical triples with Z=0 qualify. Without this distinction (0,0,1) would mean infinity in the reference and a finite point in the fast branches. The [doubling theorem](g1/proofs/Law.antt) needs only canonical coordinates.

The [order proof](g1/proofs/Order.antt) eliminates factors of q−1 from any proposed smaller period of 3. Each factor uses a smaller [certificate](g1/proofs/Certificate.antt), down to 2. The full period, distinct nonzero powers and a finite coverage argument give d·d^(q−2) = 1 modulo q for every 0 < d < q. Modular exponentiation is checked against the power specification. The generator supplies witnesses only. The strengthened fermat contract retains its original power result. [Curve closure](g1/proofs/Curve.antt) now has no reciprocal premise. [Law](g1/proofs/Law.antt) also proves that each fast operation preserves the representation invariant on curve points.

### Signed windows

[Group](g1/proofs/Group.antt) proves associativity, commutativity and cancellation including collinear, tangent, vertical and identity cases. [Window](g1/proofs/Window.antt) proves agreement of binary multiples with unary repetition, then the signed digit identity with an incoming carry, bucket weights via descending suffixes, and the high-to-low combination. It handles the separate sum for scalar one. The definitions of multiple and fold moved unchanged to [G1](g1/specs/Lib.antt) and are re-exported by scalar_mul.

The final theorem `refinement` proves `norm (msm_xyz w n ps ns) ≡ fold n ps ns` for valid bases and any unsigned 256-bit scalars. It uses the fast formulas, including the Z=1 suffix branch. The checked schedules include width three with 86 windows and all seven larger widths selected by the sibling. The theorem takes w as a parameter. Every schedule must have enough windows for the top carry. Zero and identity contributions are inert. The model computes the ordinary signed buckets at every width, including empty windows.

### Transform values

The [inverse contract](radix/specs/Lib.antt) specifies the evaluation at each reciprocal-root power followed by reciprocal-length scaling. The [coset proof](radix/proofs/Lib.antt) shows directly that the output evaluates those coefficients at inc times each forward root power. The caller supplies a checked plan with the two root conditions and both reciprocal identities. The offset squares to the forward root below log size 28, with −1 at log size zero, and equals 25 at log size 28. The 16-point call checks concrete constants. This specifies the inverse DFT values independently of a forward-then-inverse round trip theorem.

### Reference proof elements

[reference](scalar_mul/src/lib.rt) computes five folds from supplied query arrays. The [contract](scalar_mul/specs/Lib.antt) uses G1 and G2 affine specifications. Write Qa, Qb1 and Qb2 for the witness folds, Qc for the private fold and Qh for the H fold. Brackets mean binary scalar multiplication. The last scalar uses Fr negation after multiplication.

```text
A  = (Qa  + alpha) + [r]delta1
B1 = (Qb1 + beta1) + [s]delta1
B  = (Qb2 + beta2) + [s]delta2
C  = (((Qc + Qh) + [s]A) + [r]B1) + [−(r·s)]delta1
```

The implementation returns affine A, B and C. It accepts arbitrary const lengths for the three witness queries together, the private query and the H query. G2 arithmetic uses ordered Fq pairs and the power-based reciprocal of the norm. This is an equation in the specified arithmetic, with no assumption that a verifier accepts it.

### Differential checks

The [extended comparison](checks/equation-differential.log) matched 1,024 cases with 108 full field values each. It checks raw X,Y,Z and normalized x,y for all three fast operations, all 16 lanes of inverse and odd coset, and all eight base-field components of A, B and C. It retains the previous tests. The first 100-output run compared different output orders at field 18. Aligning the two drivers fixed that [comparison](checks/jacobian-differential.log). The final executable matched the tested binary byte for byte.

The test uses synthetic data, full-range Fr randomizers and one-term queries with 16-bit witness, private and H scalars. The G2 generator is checked against the twist equation. Cargo forms the same elements with the sibling MSM, point operations and paired normalization. No proof file or external proving material is needed. The separate [window test](checks/windows-differential.log) matched each signed window and the combined result for 1,024 cases each at widths three and five. It also checked a 256-bit binary fold at width three. The first width-five fixture sometimes had only 31 active inputs after filtering. The corrected fixture keeps at least 33 and checks the selected window count.

### Open goals

This section records the state before the [extensions](#prover-and-verifier-extensions). The following task statements are retained verbatim to distinguish the proved algorithms from the remaining implementation and protocol work. There are no open generated obligations in the accepted builds.

> The windowed multi-scalar multiplication as the prover uses it (bucket/window method in `../groth16/src`): prove it equal to the proved reference fold for a fixed small window first, then general window size if feasible.

The algorithm theorem covers signed Jacobian buckets at the stated schedules. A source-level proof for Cargo would also have to relate packed limb extraction, active-index filtering and dynamic width selection to those digits, show that skipping every window on an empty active list agrees with the model, and verify the batch inversion and linked-list implementation used at widths 10 and above. The two Cargo test drivers are outside the proofs.

> The prover's inverse transform and coset evaluation as used for the quotient polynomial, against the proved NTT specification.

The verified path uses the proved radix transform. The sibling's mutable bit reversal, twiddle table construction, runtime derivation of roots and scale at all sizes and error handling remain outside it. To connect H to a circuit, prove interpolation, the coset product-minus-third-evaluation construction, and the relation between the vanishing polynomial and the H query convention.

> If 1-4 land: a contract for the proof's A, B and C elements in terms of the specifications (the Groth16 prover equation), for the reference path; state precisely what a full "the prover is correct" theorem would still need.

Beyond the checked equations, a full theorem would have to establish all of the following.

* Decode and validate the proving material and witness, including dimensions, subgroup membership, query order, private-slice boundaries and public-signal extraction.
* Relate the supplied witness to the circuit constraints and the five queries to the same setup and quotient. Establish the required root, field and scalar-order facts.
* Verify the G2 extension-field and twist group laws, subgroup arithmetic, paired normalization and the remaining optimized paths. Connect both groups to the pairing and prove the verifier equation for a satisfying witness and consistent setup.
* Relate execution of the actual prover, including parallel window scheduling, failures and serialization, to the reference values and the verifier's input encoding. The existing arithmetic proofs say nothing about randomizer generation, zero knowledge or soundness.

## Prover and verifier extensions

The [Fq batch proof](PROVED.md#prover-and-verifier-extensions) passed for arbitrary const lengths including empty and all-zero input. The sibling skips identity and vertical cases before building the pending list. The checked routine represents skipped slots by zero and returns zero there. Its one inversion also runs on product one for an empty list. The proof covers the arithmetic of the pending list, leaving bucket scheduling and linked indices open. The extension-field instance below uses norms.

[Packed signed extraction](packed/src/lib.rt) uses a u128 limb pair and power-of-two division and remainder. [Recomposition](packed/proofs/Lib.antt) includes the carry into an extra window, for arbitrary unsigned 256-bit inputs. The symbolic width theorem includes all the sibling schedules. The executable covers widths 1 through 13. This does not check Cargo's individual bitwise instructions or its active index list.

[Iterative FFT build](checks/gap-fft.log) passed. The [implementation](radix/src/lib.rt) mutates a by-value array and returns it. It uses recursive bit reversal of the low k bits, swaps only increasing pairs, fills the first N/2 entries of an N-slot twiddle array and visits blocks in ascending order. The proof checks bounds, termination and every output for the original Domain with k ≤ 28. Supplying the inverse root gives the unscaled inverse transform. The earlier inverse contract covers reciprocal-length scaling. Runtime plan derivation and error returns in Cargo remain outside the proof.

[Reference path build](checks/gap-prover.log) passed. [prove](prover/src/lib.rt) takes two decoded dense matrices, query arrays, setup points, randomizers and the witness. It derives A and B row evaluations, C as their pointwise product, all three odd cosets, their product-minus-third residual, and the private suffix. [Path](prover/specs/Lib.antt) specifies these values and the previous Equation in one contract.

The arithmetic postcondition has the following input requirements.

* Array types enforce N witness signals, N points for each witness query, M private-query points, H rows of length N for both matrices and H quotient-query points. The private suffix requires M ≤ N.
* Plan requires H = 2^k. For positive k both w and iw raised to H/2 equal −1 in Fr. It also requires w·iw = 1 and H·scale = 1 in Fr.
* Offset requires k ≤ 28, inc = −1 at k = 0, inc² = w for k < 28 and inc = 25 for k = 28. Randomizers u and v are arbitrary Fr inputs.

The reference path uses the previously proved recursive transform and binary MSM folds. The iterative transform and signed-window results are separate refinements. In particular no witness satisfaction, pairing law, setup relation, subgroup assumption or assumed H vector enters the proof. For interpretation as a well-formed prover input, the caller must supply the correctly decoded, ordered and dimensioned tables and points, M = N − 1 − public count, the actual roots, inverses and offset, and the intended witness including the leading one. The dense rows represent the accumulated sparse coefficients. The conversion from sparse terms is unchecked. The result does not establish the quotient divisibility argument, constraint satisfaction, setup validity or verifier acceptance.

[Tower build](checks/gap-tower.log) passed. [Fq2, Fq6 and Fq12](tower/specs/Lib.antt) use i² = −1, v³ = 9+i, w² = v. Complex and cubic multiplication check the three-product and six-product formulas against convolution. The reference squares use symmetry, and the quadratic extension uses four cubic products. The sibling uses other optimizations, including fused sums and specialized squares. [Point](tower/src/lib.rt) checks the exact Jacobian update equations with identity, doubling and same-x exceptions. The pairing tangent and chord contracts preserve the raw updates without exceptional branches. The line contract puts the scaled coefficients at powers 0, 1 and 3, and step multiplies the accumulator by that element. The caller handles infinity.

These formulas do not prove the G2 affine group law, subgroup membership, geometric line correctness, irreducibility, cancellation of vertical factors, or the pairing identity. The single-term loop and direct exponentiation below use these formulas.

[Linked sample](checks/gap-sample.log) passed and [independent calculation](tools/check-sample.py) printed `expected 89, process returned 89`. [Comparison driver](checks/gap-exercise.log) built and a four-case smoke run matched.

The [full differential run](checks/gap-differential.log) matched 1,026 cases, 11,996 bytes each. [Cargo](tools/prover/gaps.rs) links the prover crate and compiles sibling verifier sources and the private MSM digit routines with test-only wrappers. It checks all 128 inverse slots against per-element Fq inverses, with zero mixtures and all-zero input. Two fixed scalar patterns precede 1,024 random 256-bit scalars. All windows at widths 1 through 13 include the negative flag, magnitude and raw bits. The driver compares forward and scaled inverse size 16. The two-row, two-signal equation check uses random matrix coefficients, a leading one, one 16-bit private witness, full range randomizers and synthetic points. Cargo computes odd cosets, H scalars and the MSM equations separately. Verifier checks use random component values including identity, doubling, inverse and zero-Y branches. No external proving data is used. The IO protocol is outside the functional proofs.

The [norm proof](g1/proofs/Curve.antt) and [extended tower build](checks/gap-tower.log) passed. The Fq2 norm is zero only at (0,0) for canonical components. A nonzero square root of −1 contradicts the certified Fermat identity since (q−1)/2 is odd. The checked Fq2 batch computes Fq norms, applies the Fq batch, then scales conjugates. Each output is the individual formula, zero at zero and a multiplicative inverse for nonzero canonical inputs. This covers the extension-field arithmetic with one Fq inversion. The generic Cargo batch multiplies prefixes directly in its coordinate field.

[Single-term pairing arithmetic](checks/gap-pairing.log) passed. The loop starts at Q with accumulator one. It checks the 64 lower bits of 6u+2, each tangent, conditional chord and line multiplication, then the chords at ψ(Q) and −ψ²(Q). G1 infinity returns one. The [proof](pairing/proofs/Lib.antt) verifies both bit tables against their integer definitions. The final power is direct binary powering in the specified tower. The exponent times r plus one equals q¹². The check covers the supplied twist constants as literals, without proving their Frobenius interpretation or proving the efficient Cargo addition chain. It gives a value at zero where Cargo returns None.

[Pair comparison](checks/gap-pair-differential.log) matched 1,026 cases of Fq2 batches, the entire unfinalized Miller output and the final power. The test compares all components against the sibling modules. For the 1,009 finite G1 cases it also checks the public Cargo pairing API on random generator multiples. The other 17 inputs use G1 infinity. These are tests, with no pairing law assumed.

[Live bucket round](checks/gap-buckets.log) verifies one affine addition per slot with a shared inversion. It skips slopes for identity, vertical and zero-Y cases and handles the tangent denominator at equal points. The [large-window run](checks/gap-bucket-differential.log) matched the first width-10 window on 1,026 cases. Each has 4,096 active inputs, random choices between two random G1 bases with signs, and eight rounds of 512 live buckets. The Cargo plan constructs its linked lists. The Rattle test supplies the same pop order directly and compares the normalized weighted sum. The linked list operations remain unverified.

### Remaining scope

The following requests are preserved verbatim. The accepted builds have no open generated obligations.

> The gaps RESULT.md lists against `../groth16/src`: large-window batch inversion (prove Montgomery's batch-inversion trick equal to per-element inversion, including zeros as the code handles them), packed digit extraction for the signed windows (digits recompose to the scalar), and the in-place iterative FFT as the prover runs it (bit reversal plus butterflies) equal to the proved recursive/spec transform.

These are proved at the Rattle arithmetic level. Cargo bitwise instructions, heap and slice operations, filtering, width selection, sparse tails, parallel execution, table derivation and the connection between those routines and a complete executable MSM remain outside the proof.

> With those: one theorem for the prover's reference path from witness and key to A, B, C that names every assumption left (list them; aim for the list to be only "the key is well-formed" and "the witness satisfies the constraints").

The Path contract starts from decoded dense arrays with the requirements above. A theorem of verifier acceptance would additionally need a relation between the setup and the circuit, a satisfying witness, a proof connecting the coset residual to the intended quotient, and the group and pairing laws. No such premise is counted as proved.

> The verifier in `../verify/src` (pairing-based Groth16 check): start with Fq2 arithmetic (reuse the proved Fq), then Fq6/Fq12 tower multiplication and squaring against their algebraic specifications, G2 point doubling/addition, and line evaluations. The Miller loop and final exponentiation are stretch goals: state precisely what was proved and what was not.

The checked scope ends at the equations, single-term recurrence and binary exponentiation above. A complete verifier would still need validated decoding, curve and subgroup checks, the affine interpretation of the twist updates, the line and pairing laws, simultaneous multi-term scheduling and the Groth16 acceptance equation. The optimized Cargo final exponentiation is tested against the direct power. No security, soundness or zero-knowledge result follows.

## Wallet arithmetic

[All 30 targets passed](checks/money-build.log), including the previous 25. Each theorem file is nonempty. All ten executables match their verdicts byte for byte with no verdict axiom files. The four exit checks still return 151, 168, 145 and 89. No old proof or rule was changed. [Replay](BUILDING.md#wallet-arithmetic).

| Library | Total checked functions | Scope |
|---|---:|---|
| [fees](fees/src/lib.rt) | 26 | Rates, splits, transfers, balances, buy sizing, speed, vesting and withdrawals |
| [triggers](triggers/src/lib.rt) | 14 | Exit selection and net, limit prices, exact caps, floors and approval checks |
| [amounts](amounts/src/lib.rt) | 11 | Decimal arithmetic, scale, minimum output and route slippage |
| [schedule](schedule/src/lib.rt) | 7 | Terms, allocation, reserves, funding, timing and setup deadlines |

[The index](PROVED.md#wallet-arithmetic) links a rejected mutation for each function. These contracts are total on the stated types and preconditions, including arithmetic and cast safety. The [GCD proof](triggers/proofs/Lib.antt) uses divisibility in both directions. The exit comparison uses a wide product so full u64 input pairs can be multiplied by the basis point factors. The [schedule prefix](schedule/specs/Lib.antt) starts at zero, advances by each leg's count and ends at the requested count. The largest-leg check bounds aggregate input by net funding across the basket. The proofs have no unfinished generated goals.

[Node comparison](checks/money-differential.log) matched all 58 functions on 100,000 pseudorandom rows plus 2,048 boundary rows per function. The test uses seed 0x57d2b4a1. Each row sends inputs to [the linked Rattle binary](moneycheck/src/main.rs) and compares all selected output fields to [the installed JS or runtime source slices](tools/money/reference.mjs). Boundary cases include the safe-integer and u64 transitions, all band rates and tier edges, zero and tiny amounts, quote misses, exact trigger equality, expiry cutoffs, decimal lengths and basket limits. These rows exercise representative combinations, not an exhaustive product. The [counterexample run](checks/money-findings.log) is separate from the matched domain.

### Open goals and scope

The original goals below remain open outside the stated scopes. No unproved part is included in the function count.

> Write it in a new proved Rattle crate (group them sensibly: `fees`, `triggers`, `amounts`, `schedule`), with the same inputs, outputs and rounding as the JavaScript, including its behaviour at the boundaries (zero, maximum, the exact band or tier edges, BigInt versus Number precision: where the JavaScript uses floating point or `Number` on values that can exceed 2^53, record that as a finding with the file and line, and model what the code actually does or state why it cannot be modelled).

> nothing overflows for every input the JavaScript accepts.

* The proofs cover unsigned fixed-width numeric models. JS permits unbounded signed BigInts in several low-level helpers. Platform fees and exit and limit operands generally use u64. The exit record allows 30 digits and limit ratios allow 40. Cap and floor results can be u128 but a component wider than u64 cannot be passed back into those comparisons. The cents display accepts u32 micro-price and u64 raw supply. It divides a numerator of up to 160 bits in stages with base-65,536 digits. Order creation in cents uses u64 operands. DCA leg sizing covers the full 20-digit input and rung ranges. Clock arithmetic agrees on exact integer timestamps and sums. Values beyond these ranges, malformed JS objects, coercions and non-finite numbers do not have a general equivalence proof.
* The rate proof starts at whole USD values and the tier result is the rate, without key or reason. Feed aggregation, freshness, category and address checks are outside the proof. Fee instructions are represented by two amounts and a count for a validated band and payer. Provider costs start at decoded nine-place integers and the quote starts with combined two-note capacity. Binary64 parsing, raw prices and balances, minimum conversion, SDK fee comparison, loop convergence and rejection behavior for unusual inputs have no language-level equivalence theorem. The direct compute proof uses rational headroom. JS uses floating point. Number to fraction decoding for share multipliers is outside the proof.
* The withdrawal model checks numeric terms. Serialization, account binding, guard presence, signing, dispatch, keeper activity, receipt checks and settlement are outside the proof. The Rust dialect IO driver is built with verification enabled. It has no functional contract for the wire format.

> a stop-loss fires if and only if price <= trigger, a take-profit if and only if price >= trigger, and never both

The comparison clauses hold for the percentage quote with both legs and reference present and positive token count. Exclusivity requires positive cost. The general claim has counterexamples for zero entry and net targets. A quote hit is one input to dispatch.

> a limit order's fill never spends more than its budget or accepts less than its minimum

Proved at the level of the arithmetic checks on a plan with canonical amounts. Actual fills and proof of composition through all JS paths remain open.

> the sum of all DCA buys never exceeds the budget and the last buy takes the remainder

The budget bound holds for admitted legs in the checked funding model. The last-buy rule is absent. The wallet assigns whole extra rounds to earlier legs instead.

> parsing then formatting an amount returns the same amount

Proved for the numeric components after splitting and padding, before grouping, scale changes or display cuts. Digit scanning, punctuation and text generation remain outside the proof. A formatted display string need not parse.

> A differential test outside the proof for every function: the Rattle-compiled code against the wallet's own JavaScript function (import the real module from the path above in a Node script; do not copy its logic) on at least 100,000 random inputs plus every boundary, with identical results required.

The comparisons cover each modeled function. Exhaustive JS boundary coverage beyond those domains remains open. In particular, the tests supply parsed components, synthetic state and canonical plan strings. They do not run the entire browser or an on-chain transaction.
