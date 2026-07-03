# Kata 02 — Parse, Don't Validate

**~1–1.5 hrs. The single highest-leverage idea in this whole workspace.**

## The smell

`validate()` inspects the data and returns... complaints. The data itself
stays exactly as untrusted as before. So every downstream function
re-parses, `expect()`s, and trusts that *someone, somewhere* validated.
The type system knows nothing, guarantees nothing.

**Validation** checks and discards the proof.
**Parsing** checks and *keeps the proof in the type*.

## Your mission

1. Keep a raw type for the boundary (`RawConfig`, all strings — the outside
   world really is stringly-typed; that part is honest).
2. Create a **parsed** `Config` whose fields make bad states unrepresentable:
   - a port that *cannot* be 0 or 700000 or `"eight thousand"`,
   - a host that *cannot* be empty,
   - TLS that *cannot* be "enabled but missing a cert" — and where
     "disabled but cert paths floating around" isn't a thing either,
   - a max_connections that *cannot* be zero or negative.
3. One choke point: `Config::try_from(raw) -> Result<Config, ConfigError>`
   (or a `parse` constructor). It should still report **all** errors, not
   just the first — keep that behavior.
4. Rewrite `bind_address`, `tls_summary`, `connection_pool_size` to take
   the parsed type. **Every `expect`/`unwrap` and every re-parse should
   disappear.** They have nothing left to check.
5. The "forgot to validate" trap test should become uncompilable — you
   simply cannot hand `bind_address` an unparsed config anymore.

## Hints

<details><summary>Hint 1 — the port</summary>
`u16` cannot be 700000. `NonZeroU16` cannot be 0 either. The standard
library is full of parse-don't-validate types; use them before writing
your own. `struct Port(NonZeroU16)` if you want the name too.
</details>

<details><summary>Hint 2 — TLS</summary>
`use_tls: bool` + two `Option<String>` = 1 bool × 2 × 2 options = 8 shapes,
~2 meaningful. What single enum has exactly the two?
</details>

<details><summary>Hint 3 — collecting all errors</summary>
Parse each field to its own `Result`, collect error messages into a Vec as
you go, and only construct `Config` if the Vec is empty. (Crates like
`itertools`/`validator` have fancier tools; hand-rolling is fine and
instructive.)
</details>

<details><summary>Hint 4 — keeping newtypes honest</summary>
The field inside `Port` must be private, in a real crate. If anyone can do
`Port(whatever)`, the proof is forgeable. Constructor is the only door.
</details>
