# Field Guide: Rust Types That Model Domains *and* Respect the Machine

Keep this open while you work. It's the compressed version of everything
the katas teach — heuristics, not laws. Every rule here has a "stop, this
is overkill" clause, and knowing when to invoke it is the actual skill.

## The one mental model

**Richness at the boundary, layout in the core.**

Programs have edges (files, networks, users, other crates) and cores (the
loops and logic that do the work). The type strategy differs by zone:

- **At the boundary:** parse hard, once. Turn strings and bytes into types
  that carry proof — newtypes with real constructors, enums that make
  illegal states unrepresentable. Errors are loud and happen here.
- **In the core:** trust the types, and choose *representations* for how
  the data is accessed — arenas, typed indices, SoA columns. Domain
  distinctions survive as index newtypes and module-guarded invariants.

Domain modeling and data-oriented design are not rivals. DoD without types
is C with extra steps; types without layout awareness is how you end up
with `Rc<RefCell<>>` soup. The synthesis: **flatten the representation,
keep the distinctions.**

## Decision tables

### bool vs enum (Kata 01)
| Signal | Verdict |
|---|---|
| bool parameter — meaning invisible at call site | two-variant enum |
| two+ bools where some combos are invalid | one enum of the valid states |
| a flag that changes what other data is required | enum variant *carrying* that data |
| bool return value, or purely local flag | bool is fine |

### enum vs separate functions (Kata 01)
Enums are for **data** (values that flow and get stored); functions are for
**operations** (verbs). If the caller decides *at runtime* which case
applies → enum parameter. If every call site statically knows which one it
means → two well-named methods, which usually construct the variants
internally.

### newtype or not (Katas 01, 02, 05)
| Signal | Verdict |
|---|---|
| two same-typed params could be swapped (String/String, u64/u64) | newtype |
| a primitive with an invariant (nonempty, in-range, parsed) | newtype, **private field**, constructor returns Result |
| an index into a specific arena/collection | newtype ID (`Copy`, `Eq`, `Hash`) |
| a value that never leaves one function | bare primitive, move on |

Check std first: `NonZeroU32`, `u16`-as-port, `PathBuf`, `Duration`,
`Ipv4Addr` are newtypes someone already wrote and tested.

### validate vs parse (Kata 02)
If a check returns `bool`/`Vec<Error>` and hands back the same untrusted
data — that's validation, and every downstream `unwrap` is a promise.
Return a *new type* whose existence is the proof. One choke-point
constructor per boundary. All `expect("checked earlier")`s should die.

### enum vs trait object (Kata 03)
| Signal | Verdict |
|---|---|
| this crate knows the full set of cases | enum (exhaustive `match` = compiler-guided change) |
| stored/serialized/replayed uniformly | enum |
| downstream crates must add cases | trait |
| cases are mostly behavior, not data | trait |

Frameworks lean open (traits); applications lean closed (enums). Be stingy
with `_ => {}` — every wildcard arm is a place changes go to hide.

### runtime state field vs typestate (Kata 04)
| Signal | Verdict |
|---|---|
| linear protocol, few states, exposed as API, misuse is expensive | typestate: `Machine<State>`, transitions consume `self`, fallible ones return `Result<Next, Old>` |
| large/cyclic/dynamic machine, or internal-only | enum field + match; typestate would be ceremony |

Typestate is ownership doing the work: consuming `self` is what makes old
states unusable. If you can't consume (long-lived `&mut self` interfaces),
prefer the enum.

### references/Rc vs arena+IDs (Kata 05)
| Signal | Verdict |
|---|---|
| tree/graph with parent pointers, cycles, or many-owner shape | arena: one `Vec`, `Copy` ID newtypes |
| `Rc<RefCell<...>>` appearing "because the borrow checker" | almost always: arena |
| genuinely shared, dynamically-scoped ownership (caches, config fanout) | `Rc`/`Arc` is legitimately the tool |

IDs are data, not borrows: no lifetimes, storable anywhere. Costs you take
on: stale IDs (escalation path: don't store across mutations → tombstone →
generational index) and out-of-bounds policy (panic internally, `Option`
at boundaries). One typed ID per arena — `MeshId` into meshes, `NodeId`
into nodes — so cross-arena mixups don't compile.

### AoS vs SoA vs hot/cold (Kata 06)
| Signal | Verdict |
|---|---|
| hot loop touches few fields of many items | SoA for those fields |
| random access to whole items | AoS |
| small hot subset + fat cold rest (Strings, debug data) | hot/cold split |
| < thousands of items or not perf-relevant | `Vec<Struct>`; don't pre-pessimize your ergonomics |

Multi-Vec invariants ("all columns same length") can't be typed — they're
guarded by **privacy**: private fields, all mutation through methods, the
module is the proof boundary. Keep a rich per-item struct at the API edge
if callers want one; explode/reassemble at the boundary.

## Smells → moves, quick reference

| Smell | Move | Kata |
|---|---|---|
| `fn f(a: String, b: String, x: bool, y: bool)` | newtypes + enums | 01 |
| field valid "only when" another field is set | merge into enum variant with data | 01, 02 |
| `validate() -> bool` + downstream `unwrap()` | parse into proof-carrying type | 02 |
| `match kind.as_str()` + `HashMap<String, String>` payloads | data-carrying enum, parse at boundary | 03 |
| `assert!(self.state == ...)` before methods | typestate (or at least a state enum) | 04 |
| `Rc<RefCell<Node>>`, `Weak` parents, runtime borrow panics | arena + ID newtypes | 05 |
| `usize` indices into multiple collections | one ID newtype per collection | 05 |
| hot loop striding over fat structs / Strings | SoA + hot/cold split, privacy-guarded | 06 |
| `Option<T>` that's "always Some by the time we get here" | restructure so the type doesn't lie (often: move field into the state/variant where it exists) | 02, 04 |

## Ergonomics: making the safe types pleasant

People route around annoying types. Do the chores:
- `#[derive(Debug, Clone, PartialEq, Eq)]` liberally; `Copy` + `Hash` on IDs.
- `Display` and `AsRef<str>`/`Deref` (judiciously) on string newtypes.
- `TryFrom`/`FromStr` for parsing constructors; error enums, not `String`s.
- Keep the `.0`/`as usize` escape hatch in one private place (`impl Index`).
- `compile_fail` doc-tests to pin "this misuse must not compile" forever.

## When to STOP adding types

- The invariant is checked in one function and the value never escapes it.
- The newtype would have one constructor call site, ever.
- You're typestate-ing a two-state internal flag.
- The SoA split is for a Vec that peaks at 200 elements.
- Prototype code you'll throw away this week (but: parse the boundary
  anyway; it's the cheap one with the compounding payoff).

Types are a budget. Spend where mistakes are likely or expensive:
boundaries, public APIs, indices, protocols, money, units. Let scratch
code be scratch.
