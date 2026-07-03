# Kata 03 — Stringly-Typed Events

**~45 min–1 hr.**

## The smell

An event is `("some string", {"some": "strings"})`. The dispatcher matches
on string literals and fishes fields out of a map with `unwrap_or_default`.
Three kinds of typo — event name, field name, field value — all fail
*silently*. And when you add a fourth event kind, the compiler has no idea
which match statements across your codebase need a new arm.

## Your mission

1. Replace `Event` with an enum where **each variant carries exactly its
   own payload**, already typed:
   ```
   PlayerJoined → a player name
   Damage       → a target + a numeric amount
   Chat         → who + what
   ```
2. `process` becomes an exhaustive `match`. No `_ => {}` arm — that arm is
   where events go to die.
3. Reuse Kata 01: is a bare `String` the right type for a player name here,
   or do you already own something better? Is `i64` right for damage
   (can damage be negative)?
4. The trap test should not survive: there should be no way to construct a
   misspelled event, a misspelled field, or a non-numeric amount.
5. Then, to *feel* the payoff: add a new `Healed { target, amount }` event.
   Notice how the compiler walks you to every site that must handle it.

## But wait — should this even be an enum?

You've used Bevy, where events are separate *types* registered with the
app, not one giant enum. That's not an accident, and it's not a
contradiction. Work the kata, then read SOLUTION.md — the closed-vs-open
distinction there is the second decision rule you came for.

## Hints

<details><summary>Hint 1</summary>
`enum Event { PlayerJoined { name: PlayerName }, Damage { target: PlayerName, amount: u32 }, Chat { from: PlayerName, text: String } }`
— struct-style variants with named fields keep call sites readable.
</details>

<details><summary>Hint 2</summary>
Where do strings-from-the-outside-world become `Event`s? That's a
boundary. Kata 02's move applies: one `parse` function turns raw wire
data into `Result<Event, ParseError>`, and typos die there, loudly,
instead of inside game logic, silently.
</details>
