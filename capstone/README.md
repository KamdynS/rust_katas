# Capstone — One Domain, Two Layouts

**Do this after the katas. This is where the two halves fuse. ~an evening,
or several.**

## The domain

A small roguelike-ish combat simulation (no rendering, no I/O — pure
logic + tests). Requirements:

- Entities: goblins/heroes/etc. with position, health, faction.
- Items: weapons (damage), potions (healing). Entities carry inventories;
  a wielded weapon affects attacks.
- Status effects: poison (damage over time, N turns), shield (blocks the
  next M damage). Effects expire.
- A turn loop: each living entity acts (move toward nearest enemy /
  attack in range / drink potion when hurt — keep the AI dumb), then
  effects tick, then the dead are removed.
- Combat rules: attack = weapon damage; shield absorbs first; poison
  stacks refresh duration, not damage. (Or invent your own — the point is
  having *rules with edge cases*.)

## Phase 1 — Domain-first

Model it the katas-01-through-04 way, ignoring layout entirely:
newtypes (`Health`, `Damage`, `EntityName`), enums (`Faction`,
`Item`, `StatusEffect`, `Action`), parse-don't-validate constructors
(`Health::new` rejects 0? can healing overflow max? decide, encode).
Make illegal states unrepresentable: dead-with-positive-health,
wielding-a-potion, negative-duration poison.

Write the turn loop against these types plus a healthy test suite,
including the edge cases (shield+poison ordering, death mid-turn,
last-enemy-dies).

Checkpoint questions: What did the types catch while you wrote the logic?
Where did you fight them?

## Phase 2 — DoD refactor, tests green

Now the katas-05/06 move: **same rules, same tests** (update construction
sites only), new core:

- Entities into an arena: `EntityId(u32)`, positions/health/faction as
  columns (SoA) or a hot struct — your call, justify it.
- Inventories and status effects: these are one-to-many. Options: a
  `Vec<(EntityId, StatusEffect)>` side table, per-entity `Vec` columns,
  or a slotmap. Try one; note what iteration each makes cheap.
- Targeting ("nearest enemy") should become a tight loop over positions.
- Keep the rich enums (`Item`, `StatusEffect`, `Action`) — notice they
  survive the refactor untouched. Layout changed; *vocabulary* didn't.

Checkpoint questions — write actual answers, this is the deliverable:

1. Which Phase-1 types crossed into Phase 2 unchanged? (Prediction:
   the enums and the value newtypes. Why those?)
2. Which invariants moved from *type-enforced* to *module-enforced*
   (privacy + methods)? What did you lose, what did you gain?
3. Where's the boundary in your final design — the line with parsing and
   rich construction on one side, columns and IDs on the other?
4. If entities could be spawned mid-turn by effects (summon spell), what
   breaks? (Stale-ID reasoning from Kata 05 — would you reach for
   generational indices?)

## Phase 3 (optional) — compare against Bevy

Sketch (or build) the same sim as Bevy ECS: components for Position,
Health, StatusEffects; systems for the turn phases. Notice what Bevy's
`Entity`, component storage, and queries correspond to in your Phase 2 —
you've now built the mental model the framework assumes you have.
