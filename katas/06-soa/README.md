# Kata 06 — AoS → SoA: Layout Is a Type Decision

**~1.5–2 hrs (plus optional benchmarking rabbit hole).**

## The smell

`Particle` mixes 20 bytes of hot data (pos, vel, lifetime) with ~80+ bytes
of cold data (two `String`s, colors, bookkeeping). `update()` runs every
frame over every particle and strides across all of it. `size_of::<Particle>()`
is your cache line budget, and most of it is debug labels.

There's no correctness bug here. That's the point of this kata: **layout
is a design dimension of its own**, and types are how you change it
without losing your domain.

## Your mission

1. Print `std::mem::size_of::<Particle>()`. Look at it. That's per-particle
   hot-loop traffic.
2. Restructure `ParticleSystem` as **struct-of-arrays with a hot/cold
   split**:
   - hot: `positions: Vec<(f32, f32)>`, `velocities: Vec<(f32, f32)>`,
     `lifetimes: Vec<f32>` (or one `Vec<Hot>` with a small `#[derive(Clone, Copy)]`
     struct — try both, form an opinion),
   - cold: one `Vec<ColdData>` with label / spawned_by / color / spawn_tick,
   - invariant: all Vecs same length, index i = one particle.
3. Keep every public behavior working: spawn, update, len, describe,
   center_of_mass. **All existing test assertions must still pass**
   (update construction syntax as needed; direct field pokes like
   `sys.particles[0].pos` become accessor calls — add
   `pos(&self, ParticleIndex) -> (f32, f32)`).
4. Type the index: `ParticleIndex(u32)` (Kata 05's move — third time now;
   it should be reflex by the end of this kata).
5. The invariant "all columns same length" is now yours to defend. Make the
   fields **private** and route all mutation through methods — the module
   boundary is the type-system tool that guards multi-field invariants.
6. Careful with removal: `retain` on four Vecs in lockstep is easy to get
   wrong. Consider index-based `swap_remove` across all columns instead —
   and note what that does to stored `ParticleIndex`es (Kata 05's stale-ID
   discussion is back).

## Optional: see the speedup

Add a `main.rs`/bench that spawns ~1M particles and times 1000 `update`s
before vs after (build with `--release`; time with `std::time::Instant`).
On most machines the SoA hot loop wins substantially — and the win grows
if you make `update` only touch `positions`/`velocities`/`lifetimes`.

## Hints

<details><summary>Hint 1 — the shape</summary>

```rust
#[derive(Default)]
pub struct ParticleSystem {
    positions: Vec<(f32, f32)>,
    velocities: Vec<(f32, f32)>,
    lifetimes: Vec<f32>,
    cold: Vec<ColdData>,
    tick: u64,
}
```
</details>

<details><summary>Hint 2 — update loop over columns</summary>
`for (pos, vel) in self.positions.iter_mut().zip(self.velocities.iter_mut())`
— zips over exactly the columns you touch. The lifetimes pass can even be
its own loop; two tight loops over two arrays often beat one loop over
both (and the optimizer can vectorize each).
</details>

<details><summary>Hint 3 — lockstep removal</summary>
Walk `i` from the end: if `lifetimes[i] <= 0.0`, then `swap_remove(i)` on
*every* column. Iterating backward means the swapped-in element (from the
end) is one you've already processed.
</details>
