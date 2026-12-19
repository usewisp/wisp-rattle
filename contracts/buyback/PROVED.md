# Proved: the buyback rules

Checked on 19 December 2026 with the Rattle compiler built from Anthropic's 17 December release
(`build/rattle`, SHA-256 `f33002fbf311d44a0c1d4df229dbcbed5bdb06e401a992fb12f615fdc35747e0`, our own bootstrap) and its AnTT
checker, through Rattle's Bazel rules:

```sh
bazel build //buyback:buyback
# INFO: 70 processes ... Build completed successfully, 70 total actions   (356 s, including Rattle's logic and standard library)
```

A proved build fails unless every proof obligation of the crate checks. For [`src/lib.rt`](src/lib.rt) that means, **for
every possible input, not a sample**:

| Function | What is proved |
|---|---|
| `buyback_share(fee)` | the result is exactly `fee * 30 / 100` rounded down, and never more than the fee |
| `buy_size(spendable, pool_sol)` | never more than the balance; never more than 1,000,000,000 lamports (1 SOL); never more than 1% of the pool's SOL; and either 0 or at least 20,000,000 lamports (0.02 SOL) |
| `minimum_out(quoted)` | exactly `quoted * 9900 / 10000` rounded down: never less than 99% of the quote, to the unit |
| all three (`#![total]`) | no arithmetic overflow, no panic, always terminates |

One goal needed a written proof ([`proofs/Lib.antt`](proofs/Lib.antt): the two cases of the threshold); the default tactic
closed the rest. No axioms.

## The checker says no when it should

The same build, with one thing wrong ([`rejected/`](rejected)):

- **The contract claims a cap of 999,999,999 while the code allows 1,000,000,000.** Rejected, with the counterexample:
  `the goal fails, where it asks for result ≤ 999999999, at result = 1000000000`.
- **The code takes 31% while the contract says 30%.** Rejected twice over: the overflow precondition no longer covers
  `fee * 31`, and `(fee * 31) / 100 ≡ share fee` does not follow.

## What this does and does not mean

- It is a proved library. Rattle's guarantee for an executable comes from a verified program that uses it; that is the next
  step, together with the Rattle-compiled benchmark in [`../../rattle`](../../rattle).
- These are the rules as rewritten for Rattle. WiSP's production buyback still runs the JavaScript version of the same
  rules; swapping it is a separate, reviewed change.
- Rattle is a research preview and lists known holes in its own trusted base. "Proved" means: accepted by that checker.
