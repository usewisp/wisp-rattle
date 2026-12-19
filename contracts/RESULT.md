# Verification record

Field proved. `tools/check-bazel build //field:field` exited 0 (51 actions, 132.164s). Outputs include bazel-bin/field/field.theorem, field.tests.theorem and field.typing. No axioms printed. Dense Poseidon and the linked program passed. Sparse equivalence remains open.

Use tools/check-bazel in place of bazel for the sandbox. It runs Bazelisk using the outside test's pinned 9.3.1, a local output root and the existing repository cache with downloads disabled. Seeded registry hashes from the compiler checkout's lock file for offline resolution. The default cache was read-only and the first escalation failed.

The first run of `tools/check-bazel run //field:field.dev -- --only zero` reached AnTT. Source syntax, endian imports and generated names resolved. In import_words the second residue must be removed with mul-mod-mod in the forward direction. Removed the three explicit question-mark declarations so the checker generates open obligations for step and montgomery without blocking all focused trials. No contract changed.

Added one from R mod p and equal by limb comparison (contract on decoded field values). The default tactic accepted both and zero. Three corresponding return mutations failed. For iteration, `tools/trial NAME` executes the actual Bazel-built field.dev in its runfiles with `--only NAME`. Each `checks/field-NAME.log` begins with the replacement inside NAME and records the rejected run. Source is restored by tools/mutate.py.

Focused trials and false variants completed through neg (including split, adc, sbb, sum, difference, reduce_once, add, sub), plus from_montgomery. Repeated the add and sub mutations with both operands still used so that the handwritten proofs failed on arithmetic instead of missing projections. Checking from_words_mod_order also visits step and initially failed there.

mac passed with mac_bound and failed without carry. For step, applied cancels to the low correction word, lifted the representation equation through multiplication by the digit and used grind_qf to combine columns (omega alone failed). step_bound proves the output range. The default tactic discharged high addition and the entire montgomery trial. The step mutation used the previous column's carry and failed in the combined equation.

All 24 field functions passed individually. For the two byte imports, collect_id and expand expose the 32 input bytes via get_or. The standard library's get_elem?-eq-get_or then identifies each destructured variable for the endian fold. The LE branch inversion exhausted grind's limit on the false variant. The BE swap left a goal. These diagnostics indicate proof failure. They give no checked counterexample. No axiom added.

## Poseidon

The original names and loop invariant types elaborated. Removed four question-mark answers to expose individual obligations. coefficient now instantiates Valid at the requested index and connects the element reads with get_or. For table, checked folds over groups of four limbs and valid proves this implies the original quantified property. all_checked computes all four static cases using refl. Focused table, partials, coefficient, fifth and dot passed.

mix passed using tabulate length and indexing plus a lemma for extending an array prefix. plain passed using that prefix proof, preservation of the untouched suffix, and the zero and successor equations of rounds. The checker rejected a repeated matrix row and one fewer early full round. The existing optimized sparse algorithm has an open equivalence goal, so it now has its own proved-mode target //sparse:sparse with the same contract imported from poseidon and public dense helpers. No sparse proof is claimed.

The four fixed-arity hash functions each prepend the zero capacity lane and return lane zero after plain. Each passed and rejected a changed lane or input. `tools/check-bazel build //poseidon:poseidon` exited 0 (9 actions, 8.542s). Outputs include bazel-bin/poseidon/poseidon.theorem, poseidon.tests.theorem and poseidon.typing. No axioms printed. The proof uses the checked-in static tables as data. It covers their lengths, bounds and use. Their provenance is outside the proof.

## Linked program

`tools/check-bazel run //example:example.dev -- --only main` passed. Changing the fee from 200 to 100 failed the return proof. `tools/check-bazel build //example:example` succeeded in 8.727s. The process status is the low byte of hash2(59, 0). Its arguments are the 99% floor of the 30% share of 200, and the only trade size allowed by the spendable bound and threshold. `python3 -B tools/check-example.py` printed `expected 151, process returned 151`. The independent computation uses the same static data. No axiom printed and no .verdict.axioms was emitted.

Bazel wrote `bazel-bin/example/example.theorem`, `example.tests.theorem`, `example.verdict`, and `example.verdict.cache/` including `Program.oantt` and quoted buyback, field and poseidon modules. The published `bazel-bin/example/example` matched `example.verdict` byte for byte (186440 bytes). This checks a linked program using the three libraries, including hash2. The proofs of other entry points such as hash4 are library results. The program makes no claim about the unproved benchmark.

The final [combined build](checks/build.log) of buyback, field, poseidon and example succeeded. Each of the 39 functions in those targets has a rejected mutation in [PROVED.md](PROVED.md). Rechecked the three existing buyback proofs and their mutations here. A second mutation of from_le_bytes that returns zero on every accepted input failed its proof without reaching the work limit. The [earlier branch inversion](checks/field-from_le_bytes-branch.log) remains recorded separately.

## Open goal

`tools/check-bazel run //sparse:sparse.dev -- --only sparse` exited 1. The [full checker context](checks/sparse-open.log) includes the six loop records. The sole printed goal was

```text
    goal returns, line 44 : ⟦result ≡ specs.plain state⟧ where state = args.state, result = loop-r-3.state
```

The optimized rounds use folded constants and different matrices. Their equivalence needs additional invariants relating the transformed state to dense rounds and identities for the compressed parameters. The existing dense prefix invariants do not establish that relation. No compiler feature blocked the requested dense implementation. No Mathlib translation, classical axiom, assumption or proof bypass was needed.
