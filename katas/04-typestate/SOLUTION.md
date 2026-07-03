# Kata 04 — Solution walkthrough

## Core mechanics

```rust
pub struct Disconnected;
pub struct Connected;
pub struct Authenticated { user: String }

pub struct Session<S> {
    addr: String,
    queries_run: u32,
    state: S,
}

impl Session<Disconnected> {
    pub fn new(addr: &str) -> Self {
        Session { addr: addr.into(), queries_run: 0, state: Disconnected }
    }
    pub fn connect(self) -> Session<Connected> {
        Session { addr: self.addr, queries_run: self.queries_run, state: Connected }
    }
}

impl Session<Connected> {
    pub fn authenticate(self, user: &str, pw: &str)
        -> Result<Session<Authenticated>, Session<Connected>>
    {
        if pw == "hunter2" {
            Ok(Session {
                addr: self.addr,
                queries_run: self.queries_run,
                state: Authenticated { user: user.into() },
            })
        } else {
            Err(self)
        }
    }
}

impl Session<Authenticated> {
    pub fn query(&mut self, sql: &str) -> String {
        self.queries_run += 1;
        format!("[{} as {}] rows for: {}", self.addr, self.state.user, sql)
    }
}

impl<S> Session<S> {
    pub fn queries_run(&self) -> u32 { self.queries_run }
    pub fn disconnect(self) -> Session<Disconnected> {
        Session { addr: self.addr, queries_run: self.queries_run, state: Disconnected }
    }
}
```

Things worth noticing:

- **Transitions take `self` by value.** Ownership is what makes this work:
  after `let s = s.connect();` the old disconnected session is *gone* —
  you can't accidentally keep using it. Typestate is an ownership pattern
  wearing a generics costume; this is why it feels so native in Rust and
  so awkward in most other languages.
- **`Result<NextState, OldState>`** makes failure un-ignorable. Compare
  with the old `-> bool`, which callers could (and would) forget to check.
- **State-specific data lives in the state type.** `user` exists only when
  `Authenticated` exists. The `Option<String>` + "trust me it's Some" smell
  from the original is gone as a side effect.
- **No asserts remain.** Every `assert!` in the old code was documentation
  of an invariant the types couldn't hold. Now they can.
- If a state carries no data and you want `Session<S>` to stay zero-cost,
  markers can also be `PhantomData<S>` — same idea, no field. The version
  above is simpler and the empty structs are zero-sized anyway.

## Locking it in

```rust
/// ```compile_fail
/// let mut s = kata04_typestate::Session::new("db:5432").connect();
/// s.query("SELECT 1"); // no such method on Session<Connected>
/// ```
pub fn _query_requires_auth() {}
```

## When typestate is worth it (and when it isn't)

Costs: more types, more impl blocks, `self`-consuming APIs are awkward
behind `&mut self` interfaces (you can't easily store a typestate machine
in a struct field and transition it in place — the `Option::take` dance —
and trait objects over different states don't work directly).

Worth it when:
- misuse is **expensive** (corruption, security, hardware damage — embedded
  Rust uses typestate for GPIO pins for exactly this reason),
- the protocol is **linear-ish** with few states,
- the API is a **library boundary** used by people who don't know its guts.

Skip it when the state machine is large, cyclic, dynamic (state chosen at
runtime from data — then Kata 03's plain enum + `match` is the right tool),
or purely internal where an enum field is honestly fine. Rule of thumb:
**enum-state for machines you *interpret*, typestate for protocols you
*expose*.**
