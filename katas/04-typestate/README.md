# Kata 04 — Typestate

**~1–1.5 hrs. The most "Rust-flavored" pattern in the set.**

## The smell

The session's protocol (connect → auth → query) is enforced by runtime
`assert!`s. The compiler will cheerfully accept `query()` on a fresh
session; the *user* finds out. State machines checked at runtime are
promises; state machines checked at compile time are facts.

## Your mission

Refactor so that the state lives **in the type**, not in a field:

1. `Session<Disconnected>`, `Session<Connected>`, `Session<Authenticated>`
   (zero-sized marker types + one generic struct — or three separate
   structs; try the generic version, it generalizes better).
2. Each transition **consumes** the old state and returns the new one:
   - `Session<Disconnected>::connect(self) -> Session<Connected>`
   - `authenticate(self, ...) -> ???` — careful: auth can *fail*, and a
     failed auth should give you back the `Connected` session so the
     caller can retry. What type says "either advanced, or here's your
     old state back"?
3. `query` exists **only** on `Session<Authenticated>`.
4. Both `#[should_panic]` trap tests should become *uncompilable* — delete
   them and replace with `compile_fail` doc-tests (see Kata 01's solution)
   so the guarantee is enforced forever.
5. Every `assert!` about state should be gone. Not moved — gone. There is
   nothing left to assert.

Keep: `queries_run` counting across the session's life, and `disconnect`
from any state (a method available in *every* state — where does it go?).

## Hints

<details><summary>Hint 1 — the skeleton</summary>

```rust
pub struct Disconnected;
pub struct Connected;
pub struct Authenticated { user: String }

pub struct Session<S> {
    addr: String,
    queries_run: u32,
    state: S,
}
```
Note `Authenticated` *carrying* the username — states can own state-specific
data, which also kills the `user: Option<String>` smell ("Option that's
only Some sometimes, trust me").
</details>

<details><summary>Hint 2 — fallible transition</summary>

```rust
impl Session<Connected> {
    pub fn authenticate(self, user: &str, pw: &str)
        -> Result<Session<Authenticated>, Session<Connected>>
}
```
`Result` where the Err side is the *old state*. The caller cannot ignore
the failure and pretend to be authenticated — there's no path to
`Session<Authenticated>` except the Ok arm.
</details>

<details><summary>Hint 3 — shared methods</summary>
`impl<S> Session<S> { pub fn disconnect(self) -> Session<Disconnected> { ... } }`
— a generic impl block gives a method to every state.
</details>
