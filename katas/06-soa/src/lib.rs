//! Kata 06 — AoS → SoA: Layout Is a Type Decision
//!
//! A particle system. `Particle` is a perfectly nice domain type — and a
//! terrible unit of memory layout. The simulation loop touches 20 bytes
//! of each particle; the struct is ~100+ bytes wide (two heap Strings!),
//! so the cache spends its life hauling debug labels through the hot loop.
//!
//! Bevy's ECS made this decision for you (components stored per-type).
//! Here you make it yourself, and keep the API honest while doing it.

/// One particle, "object-oriented" style: everything about a particle
/// in one place. Lovely to read. Hostile to iterate.
#[derive(Debug, Clone)]
pub struct Particle {
    // --- hot: read/written every tick ---
    pub pos: (f32, f32),
    pub vel: (f32, f32),
    pub lifetime: f32,
    // --- cold: read ~never, only for debugging/spawning bookkeeping ---
    pub label: String,
    pub spawned_by: String,
    pub debug_color: [u8; 4],
    pub spawn_tick: u64,
}

#[derive(Default)]
pub struct ParticleSystem {
    pub particles: Vec<Particle>,
    pub tick: u64,
}

impl ParticleSystem {
    pub fn spawn(
        &mut self,
        pos: (f32, f32),
        vel: (f32, f32),
        lifetime: f32,
        label: &str,
        spawned_by: &str,
    ) {
        self.particles.push(Particle {
            pos,
            vel,
            lifetime,
            label: label.to_string(),
            spawned_by: spawned_by.to_string(),
            debug_color: [255, 255, 255, 255],
            spawn_tick: self.tick,
        });
    }

    /// THE HOT LOOP. Touches pos/vel/lifetime only — but strides over the
    /// entire struct, Strings and all, every iteration.
    pub fn update(&mut self, dt: f32) {
        self.tick += 1;
        for p in &mut self.particles {
            p.pos.0 += p.vel.0 * dt;
            p.pos.1 += p.vel.1 * dt;
            p.vel.1 -= 9.8 * dt; // gravity
            p.lifetime -= dt;
        }
        // Remove the dead. swap_remove via retain-style compaction.
        self.particles.retain(|p| p.lifetime > 0.0);
    }

    pub fn len(&self) -> usize {
        self.particles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.particles.is_empty()
    }

    /// Cold-path query: only ever called from debug UI.
    pub fn describe(&self, index: usize) -> String {
        let p = &self.particles[index];
        format!(
            "{} (from {}) at ({:.1}, {:.1}), {:.1}s left",
            p.label, p.spawned_by, p.pos.0, p.pos.1, p.lifetime
        )
    }

    pub fn center_of_mass(&self) -> (f32, f32) {
        if self.particles.is_empty() {
            return (0.0, 0.0);
        }
        let n = self.particles.len() as f32;
        let (sx, sy) = self
            .particles
            .iter()
            .fold((0.0, 0.0), |(ax, ay), p| (ax + p.pos.0, ay + p.pos.1));
        (sx / n, sy / n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4
    }

    #[test]
    fn particles_move_and_fall() {
        let mut sys = ParticleSystem::default();
        sys.spawn((0.0, 0.0), (1.0, 0.0), 10.0, "spark", "emitter_a");
        sys.update(1.0);
        assert!(approx(sys.particles[0].pos, (1.0, 0.0)));
        assert!(approx(sys.particles[0].vel, (1.0, -9.8)));
    }

    #[test]
    fn dead_particles_are_removed() {
        let mut sys = ParticleSystem::default();
        sys.spawn((0.0, 0.0), (0.0, 0.0), 0.5, "short", "emitter_a");
        sys.spawn((0.0, 0.0), (0.0, 0.0), 5.0, "long", "emitter_a");
        sys.update(1.0);
        assert_eq!(sys.len(), 1);
        assert!(sys.describe(0).contains("long"));
    }

    #[test]
    fn center_of_mass_averages_positions() {
        let mut sys = ParticleSystem::default();
        sys.spawn((0.0, 0.0), (0.0, 0.0), 10.0, "a", "e");
        sys.spawn((2.0, 4.0), (0.0, 0.0), 10.0, "b", "e");
        assert!(approx(sys.center_of_mass(), (1.0, 2.0)));
    }
}
