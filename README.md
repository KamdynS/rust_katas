# Rust Type Katas

Six refactoring katas for writing types that model domains honestly *and*
respect data-oriented design. Each kata is a small crate of working,
tested, deliberately smelly code. Your job is never to write from scratch —
it's to **migrate the types out from under passing tests**, with the
compiler as your pair.

Built for: someone who reaches for newtypes/enums by instinct but wants
the *decision rules* — and who's used Bevy's ECS and wants to understand
the layout ideas underneath it.

## How to work a kata

1. `cd katas/NN-name && cargo test` — green. Read `src/lib.rs`; find the
   trap tests (they demonstrate bugs the types currently permit).
2. Read `README.md` for the mission. Refactor. Behavioral tests keep
   passing (you may update how they *construct* values); trap tests should
   become **uncompilable** — replace them with `compile_fail` doc-tests.
3. Only then read `SOLUTION.md`. Each one ends with the decision
   heuristics the kata exists to teach. Compare choices, not syntax.
4. Skim the matching section of `../../FIELD_GUIDE.md` to consolidate.

Rules of engagement: std only, no crates; don't peek at solutions while
stuck < 20 minutes (compiler errors are the curriculum); do the katas in
order — they reuse each other's moves deliberately.

## The katas

| # | Kata | Teaches | Time |
|---|---|---|---|
| 01 | boolean-blindness | newtypes, bool→enum, enum-vs-params rule | 30–45m |
| 02 | parse-dont-validate | proof-carrying types, illegal states, error enums | 1–1.5h |
| 03 | stringly-events | data-carrying enums, exhaustiveness, enum-vs-trait rule | 45m–1h |
| 04 | typestate | compile-time protocols, ownership as state machine | 1–1.5h |
| 05 | arena | pointer graph → arena, typed indices, generational IDs | ~2h |
| 06 | soa | AoS→SoA, hot/cold split, privacy-guarded invariants | 1.5–2h |

Arc: 01–03 are domain modeling. 04 is the bridge (types as machines).
05–06 are data-oriented design *with* the type safety of 01–03 intact.
The thesis of the whole set: **flatten the representation, keep the
distinctions.**

## Then: the capstone

See `capstone/README.md` — one domain, designed twice (domain-first, then
DoD-refactored), to feel the boundary between the two styles instead of
just reading about it.

## Workspace commands

```sh
cargo test                        # everything
cargo test -p kata01_boolean_blindness   # one kata
```
