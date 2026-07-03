# Kata 06 — Solution walkthrough

## The numbers first

`size_of::<Particle>()` ≈ 96 bytes on 64-bit (two 24-byte `String` headers,
5 f32s, [u8;4], u64, padding). Hot fields: 20 bytes. So the AoS update loop
drags ~5× the necessary memory through cache — before counting the heap
allocations the `String`s point at (which at least aren't *read*, but
bloat the stride).

## The shape

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParticleIndex(u32);

struct ColdData {
    label: String,
    spawned_by: String,
    debug_color: [u8; 4],
    spawn_tick: u64,
}

#[derive(Default)]
pub struct ParticleSystem {
    positions: Vec<(f32, f32)>,
    velocities: Vec<(f32, f32)>,
    lifetimes: Vec<f32>,
    cold: Vec<ColdData>,
    tick: u64,
}
```

All fields private. That's not tidiness — it's the enforcement mechanism
for the invariant *the types can't express*: `positions.len() ==
velocities.len() == lifetimes.len() == cold.len()`. Rust's answer to
"invariants spanning multiple fields" is the **module boundary**: the only
code that can break the invariant is the code in this module, which is
small enough to audit. (Same principle as Kata 02's private newtype
fields — the constructor/methods are the only door.)

A `debug_assert!` of the lengths at the top of each method is cheap
insurance while developing.

## The hot loop

```rust
pub fn update(&mut self, dt: f32) {
    self.tick += 1;
    for (pos, vel) in self.positions.iter_mut().zip(self.velocities.iter_mut()) {
        pos.0 += vel.0 * dt;
        pos.1 += vel.1 * dt;
        vel.1 -= 9.8 * dt;
    }
    for life in &mut self.lifetimes {
        *life -= dt;
    }
    // lockstep removal, back to front
    let mut i = self.lifetimes.len();
    while i > 0 {
        i -= 1;
        if self.lifetimes[i] <= 0.0 {
            self.positions.swap_remove(i);
            self.velocities.swap_remove(i);
            self.lifetimes.swap_remove(i);
            self.cold.swap_remove(i);
        }
    }
}
```

Contiguous f32 pairs, predictable stride, no Strings in sight — this is
the loop shape LLVM auto-vectorizes. And note: `swap_remove` invalidates
any stored `ParticleIndex` (the last element moved). Same ABA disease as
Kata 05, same escalation path (don't store indices across frames →
tombstones → generational indices). Particle systems usually pick "don't
store indices across frames," which is why `describe(index)` being a
debug-only, this-frame query is fine.

## AoS vs SoA vs hot/cold — the actual decision

| Access pattern | Layout |
|---|---|
| Iterate everything, touch a few fields (sim loops, render prep) | SoA for the touched fields |
| Random access, touch most fields of one item (entity inspector, editor) | AoS |
| A few fields hot, many cold | Hot/cold split: SoA (or compact AoS) hot side, one cold Vec or side table |
| Fewer than ~thousands of items, or not in a loop that matters | AoS. Stop. `Vec<Particle>` was *fine* until it was hot. |

Two deeper points:

1. **SoA is the arena idea iterated once more.** Kata 05: many allocations
   → one Vec. Kata 06: one Vec of wide structs → several Vecs of narrow
   columns. Both times, object identity moved out of pointers and into an
   index — and the *index newtype* is what kept it type-safe. Bevy's
   archetype tables are exactly this, generalized: components are columns,
   `Entity` is the generational index. You have now hand-built the core of
   the ECS you've been using.
2. **The domain model doesn't die — it moves to the boundary.** Nothing
   stops you from keeping `pub struct Particle {...}` as the *API* type:
   `spawn(p: Particle)` explodes it into columns, `get(i) -> ParticleView`
   reassembles a view for inspection. Rich types at the edge, columns in
   the core: the same boundary law as Kata 02, applied to performance
   instead of validation. That's the synthesis this whole workspace has
   been driving at.
