# Verification record

The [latest combined build](checks/all-jacobian.log) passed for all 17 targets. See the [Jacobian results](#jacobian-pass), [rejection records](PROVED.md#jacobian-pass) and [remaining work](#open-goals).

The [prover arithmetic pass](#prover-arithmetic) adds 47 checked function contracts and a test driver. The [combined build](checks/prover-build.log) passed for all 17 targets. The later [Jacobian pass](#jacobian-pass) proves the corresponding group and MSM statements.

All 51 earlier contracted Rattle functions in [PROVED.md](PROVED.md) passed, including the 39 from the earlier pass. The table links 59 distinct rejection logs covering those functions and eight supporting theorems. This covers the two earlier passes.

## Earlier pass

Field proved. `tools/check-bazel build //field:field` exited 0 (51 actions, 132.164s). Outputs include bazel-bin/field/field.theorem, field.tests.theorem and field.typing. No axioms printed. Dense Poseidon and the linked program passed. The [sparse target](checks/sparse-build.log) now passes with its original contract.

Use tools/check-bazel in place of bazel for the sandbox. It runs Bazelisk using the outside test's pinned 9.3.1, a local output root and the existing repository cache with downloads disabled. Seeded registry hashes from the compiler checkout's lock file for offline resolution. The default cache was read-only and the first escalation failed.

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

The following task statements are retained verbatim to distinguish the proved algorithms from the remaining implementation and protocol work. There are no open generated obligations in the accepted builds.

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
