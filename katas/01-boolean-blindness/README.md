# Kata 01 — Boolean Blindness & Primitive Obsession

**Warm-up. ~30–45 min.**

## The smell

`register("ada@example.com".into(), "Ada".into(), false, true)` compiles.
Which bool is which? Are the strings in the right order? The compiler has
no opinion, because to it everything here is just `String, String, bool, bool`.

Meanwhile `active: bool` + `banned: bool` means four states exist,
and only three mean anything.

## Your mission

Refactor `lib.rs` so that, **with no behavior change**:

1. Swapping `name` and `email` at a call site is a **compile error**.
2. The `is_admin` / `email_verified` bools at the `register` call site are
   **impossible to confuse** — make them distinct types.
3. "Active and banned simultaneously" is **unrepresentable**.
4. "Banned with no reason" is **unrepresentable** (a ban *has* a reason —
   make the data carry it).

Tests marked as TRAPS should stop compiling; the behavioral tests should
still pass (you may update how they *construct* values, not what they assert).

## Hints (escalating — stop reading when you have traction)

<details><summary>Hint 1</summary>
Newtypes: `struct Username(String);` `struct Email(String);` — don't add
validation yet, that's Kata 02. The win here is just *distinctness*.
</details>

<details><summary>Hint 2</summary>
When two bools travel together and some combinations are meaningless,
that's one enum, not two bools. What are the actual states of an account?
</details>

<details><summary>Hint 3</summary>
`enum Status { Active, Deactivated, Banned { reason: String } }` —
the reason lives *inside* the variant. It cannot exist without a ban,
and a ban cannot exist without it.
</details>

## The question you came here to answer

> "When should a type be an enum vs. two function params?"

Work the kata, then read SOLUTION.md — it ends with a decision table for
exactly this.
