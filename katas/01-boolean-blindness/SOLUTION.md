# Kata 01 — Solution walkthrough

## Step 1: newtypes for the strings

```rust
pub struct Username(pub String);
pub struct Email(pub String);
```

That's it. No validation, no methods. `register(Email(..), Username(..))`
now fails to compile when swapped. This is the cheapest safety Rust sells:
a zero-cost wrapper (same size, same runtime representation as `String`)
that makes *meaning* part of the signature.

Idiomatic touches once you have them:
- Private field + constructor when you add validation later (Kata 02).
- `impl AsRef<str>`, or `Display`, instead of reaching for `.0` everywhere.
- `#[derive(Debug, Clone, PartialEq, Eq)]` — newtypes should be as
  ergonomic as what they wrap, or people route around them.

## Step 2: bools at the call site → enums

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role { Member, Admin }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailStatus { Unverified, Verified }

pub fn register(name: Username, email: Email, role: Role, email_status: EmailStatus) -> User
```

`register(name, email, Role::Member, EmailStatus::Verified)` reads like a
sentence. The two-bool swap trap is now a type error.

Note these are still two-variant "bool-shaped" enums — that's fine. The
crime of `bool` isn't having two values, it's being *anonymous* at the
call site and *interchangeable* with every other bool.

## Step 3: dependent bools → one enum with data

`active`/`banned`/`ban_reason` were three fields pretending to be
independent. They're one state machine:

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Active,
    Deactivated,
    Banned { reason: String },
}
```

- Active-and-banned: gone (an enum is exactly one variant at a time).
- Banned-without-reason: gone (the variant *owns* the reason).
- `describe` becomes a `match` — and if you ever add
  `Status::Suspended { until }`, the compiler lists every place
  that must handle it. That's the real payoff: **enums turn future
  changes into compiler-guided todo lists.**

`set_status(active, banned, reason)` collapses into
`fn set_status(&mut self, status: Status)` — or better, intent-revealing
methods: `fn ban(&mut self, reason: String)`, `fn deactivate(&mut self)`.

## The decision table you came for

| Situation | Reach for |
|---|---|
| A `bool` parameter whose meaning is invisible at the call site | Two-variant enum |
| Two+ bools where some combinations are invalid | One enum enumerating the *valid* states |
| A flag that changes *which other data is required* (`banned` ⇒ needs `reason`) | Enum variant carrying that data |
| A `bool` that's purely local, or genuinely just a yes/no with no risk of confusion (`is_empty()` return value) | `bool` is fine — don't ceremony it |
| Two `String`s (or two `u64`s...) that could be swapped at a call site | Newtypes |
| "Should this be an enum or two functions?" | If the *caller* decides at runtime → enum param. If the caller always knows statically which one they mean → two well-named functions (`ban()` / `deactivate()`) are often clearer than `set_status(Status::…)` |

That last row is the subtle one: enums are for **data** (state you store,
values that flow), separate functions are for **operations** (verbs the
caller chooses). `Status` is data — enum. "Ban this user" is an operation —
method. Often you want both, and the method constructs the variant.

## Bonus: prove the trap is dead

Rust can *test* that misuse doesn't compile, via doc-tests:

```rust
/// Swapping name and email must not compile:
/// ```compile_fail
/// use kata01_boolean_blindness::*;
/// register(Email("a@b.c".into()), Username("Ada".into()),
///          Role::Member, EmailStatus::Verified);
/// ```
pub fn _compile_fail_guard() {}
```

`cargo test` will fail if that snippet ever *starts* compiling. You've
turned "please don't misuse this" into an enforced contract.
