# Kata 03 — Solution walkthrough

## The refactor

```rust
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerName(String);   // Kata 01's move, reused

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    PlayerJoined { name: PlayerName },
    Damage { target: PlayerName, amount: u32 },
    Chat { from: PlayerName, text: String },
}
```

Notice `amount: u32`, not `i64`: the old code could represent negative
damage (secret healing!). Choosing the numeric type *is* domain modeling.

```rust
pub fn process(state: &mut GameState, event: &Event) {
    match event {
        Event::PlayerJoined { name } => { ... }
        Event::Damage { target, amount } => { ... }
        Event::Chat { from, text } => { ... }
    }
}
```

No `_` arm. When you add `Healed`, this match — and every other match on
`Event` in the codebase — becomes a compile error until handled. This is
the enum superpower: **exhaustiveness turns "did I update everything?"
from a code review question into a compiler question.**

(Corollary: be stingy with `_ => {}` arms and with `#[non_exhaustive]`.
Every wildcard arm re-opens the "silently ignored" hole you just closed.)

If events still arrive as strings from a network/file, that conversion is
one boundary function — `fn parse_event(kind: &str, data: &Map) ->
Result<Event, EventParseError>` — and all three typo-bugs become loud
errors in exactly one place.

## Closed vs. open: enum or trait?

The decision rule:

**Enum** = *closed* set. You (this crate) know every variant. Adding a
variant is easy (compiler guides you); adding a new *operation* over all
variants is easy too (just write another `match`). Data is inspectable,
`Copy`-able if small, serializable, storable in a `Vec<Event>`.

**Trait objects / generics** = *open* set. Downstream crates or distant
modules can add new kinds without touching your code. But: you can't
match on them exhaustively, and each becomes a separate type that needs
dynamic dispatch (`Box<dyn ...>`) or type-erased storage to live in one
collection.

| Question | If yes → |
|---|---|
| Is the full set of kinds known to this crate, here, now? | enum |
| Do you need to store many of them uniformly, serialize, replay, log? | enum |
| Must *other* crates/plugins add kinds you can't foresee? | trait |
| Is each kind mostly *behavior* (do a thing) rather than *data* (be a thing)? | trait |

Bevy events are separate types because Bevy is a *framework*: it cannot
enumerate your game's events, so the set must be open, and its ECS gives
each event type its own storage anyway. Your game's *own* damage system,
where you know all five damage sources? Enum. Inside frameworks, open;
inside applications, closed is usually right — and much easier to reason
about.

A hybrid worth knowing: a closed enum with one `Custom(Box<dyn ...>)` or
`Other { kind: String, .. }` variant — a typed core with an escape hatch.
Use sparingly; every escape hatch is a small return of the `_ => {}` arm.
