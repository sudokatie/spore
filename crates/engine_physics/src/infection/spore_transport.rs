//! Spore particle transport mechanics.
//!
//! Simulates spore particles traveling through air with wind and gravity effects.

use glam::Vec3;
use rand::Rng;

use super::strain::StrainType;

/// A single spore particle in the transport system.
#[derive(Debug, Clone)]
pub struct SporeParticle {
    /// World position of the particle.
    pub position: Vec3,
    /// Current velocity vector.
    pub velocity: Vec3,
    /// Seconds remaining before the particle dies.
    pub lifetime: f32,
    /// The infection strain this spore carries.
    pub strain: StrainType,
    /// Time since emission in seconds.
    pub age: f32,
}

/// Result of a spore landing on the ground.
#[derive(Debug, Clone)]
pub struct SporeLanding {
    /// Position where the spore landed (y = 0).
    pub position: Vec3,
    /// The strain type of the landed spore.
    pub strain: StrainType,
}

/// Manages spore particle transport simulation.
#[derive(Debug)]
pub struct SporeTransport {
    /// Active particles in the system.
    particles: Vec<SporeParticle>,
    /// Normalized wind direction.
    wind_direction: Vec3,
    /// Wind speed in units per second.
    wind_speed: f32,
    /// Gravity acceleration (negative for downward).
    gravity: f32,
    /// Maximum number of particles allowed.
    max_particles: usize,
}

impl Default for SporeTransport {
    fn default() -> Self {
        Self::new()
    }
}

impl SporeTransport {
    /// Creates a new spore transport system with default parameters.
    #[must_use]
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            wind_direction: Vec3::X,
            wind_speed: 2.0,
            gravity: -0.5,
            max_particles: 10000,
        }
    }

    /// Emits spore particles at the given origin position.
    ///
    /// Creates `count` particles with random initial velocities and adds
    /// wind contribution. Respects the max_particles limit.
    pub fn emit(&mut self, origin: Vec3, strain: StrainType, count: usize) {
        let mut rng = rand::thread_rng();

        for _ in 0..count {
            if self.particles.len() >= self.max_particles {
                break;
            }

            // Random direction on unit sphere
            let theta = rng.gen_range(0.0..std::f32::consts::TAU);
            let phi = rng.gen_range(0.0..std::f32::consts::PI);
            let direction = Vec3::new(
                phi.sin() * theta.cos(),
                phi.sin() * theta.sin(),
                phi.cos(),
            )
            .normalize();

            // Random magnitude between 1.0 and 3.0
            let magnitude = rng.gen_range(1.0..3.0);
            let mut velocity = direction * magnitude;

            // Add wind contribution
            velocity += self.wind_direction * self.wind_speed;

            let particle = SporeParticle {
                position: origin,
                velocity,
                lifetime: rng.gen_range(5.0..15.0),
                strain,
                age: 0.0,
            };

            self.particles.push(particle);
        }
    }

    /// Advances all particles by the given time step.
    ///
    /// Returns a list of landings for particles that hit the ground (y <= 0).
    pub fn update(&mut self, dt: f32) -> Vec<SporeLanding> {
        let mut landings = Vec::new();

        for particle in &mut self.particles {
            // Apply gravity
            particle.velocity.y += self.gravity * dt;

            // Apply wind drift
            particle.velocity += self.wind_direction * self.wind_speed * 0.1 * dt;

            // Update position
            particle.position += particle.velocity * dt;

            // Update lifetime and age
            particle.lifetime -= dt;
            particle.age += dt;
        }

        // Collect landings and remove grounded/dead particles
        self.particles.retain(|particle| {
            if particle.position.y <= 0.0 {
                landings.push(SporeLanding {
                    position: Vec3::new(particle.position.x, 0.0, particle.position.z),
                    strain: particle.strain,
                });
                false
            } else if particle.lifetime <= 0.0 {
                false
            } else {
                true
            }
        });

        landings
    }

    /// Sets the wind direction and speed.
    ///
    /// The direction will be normalized internally.
    pub fn set_wind(&mut self, direction: Vec3, speed: f32) {
        self.wind_direction = direction.normalize_or_zero();
        self.wind_speed = speed;
    }

    /// Returns the current number of active particles.
    #[must_use]
    pub fn particle_count(&self) -> usize {
        self.particles.len()
    }

    /// Removes all particles from the system.
    pub fn clear(&mut self) {
        self.particles.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emit_creates_correct_number_of_particles() {
        let mut transport = SporeTransport::new();

        transport.emit(Vec3::new(0.0, 10.0, 0.0), StrainType::CreepingMold, 50);

        assert_eq!(transport.particle_count(), 50);
    }

    #[test]
    fn test_particles_move_with_velocity() {
        let mut transport = SporeTransport::new();
        transport.set_wind(Vec3::ZERO, 0.0);

        // Manually add a particle with known velocity
        transport.particles.push(SporeParticle {
            position: Vec3::new(0.0, 10.0, 0.0),
            velocity: Vec3::new(1.0, 0.0, 0.0),
            lifetime: 10.0,
            strain: StrainType::CreepingMold,
            age: 0.0,
        });

        let initial_x = transport.particles[0].position.x;
        transport.update(1.0);

        // Position should have moved in x direction
        // (accounting for gravity effect on y)
        assert!(
            transport.particles[0].position.x > initial_x,
            "Particle should move in velocity direction"
        );
    }

    #[test]
    fn test_gravity_pulls_particles_down() {
        let mut transport = SporeTransport::new();
        transport.set_wind(Vec3::ZERO, 0.0);

        transport.particles.push(SporeParticle {
            position: Vec3::new(0.0, 100.0, 0.0),
            velocity: Vec3::ZERO,
            lifetime: 10.0,
            strain: StrainType::RustBlight,
            age: 0.0,
        });

        let initial_y = transport.particles[0].position.y;
        transport.update(1.0);

        assert!(
            transport.particles[0].position.y < initial_y,
            "Gravity should pull particle down"
        );
        assert!(
            transport.particles[0].velocity.y < 0.0,
            "Velocity should become negative from gravity"
        );
    }

    #[test]
    fn test_wind_affects_particle_direction() {
        let mut transport = SporeTransport::new();
        transport.set_wind(Vec3::new(1.0, 0.0, 0.0), 10.0);

        transport.particles.push(SporeParticle {
            position: Vec3::new(0.0, 100.0, 0.0),
            velocity: Vec3::ZERO,
            lifetime: 10.0,
            strain: StrainType::SporeStorm,
            age: 0.0,
        });

        transport.update(1.0);

        // Wind should push particle in +X direction
        assert!(
            transport.particles[0].position.x > 0.0,
            "Wind should push particle in wind direction"
        );
    }

    #[test]
    fn test_particles_expire_after_lifetime() {
        let mut transport = SporeTransport::new();

        transport.particles.push(SporeParticle {
            position: Vec3::new(0.0, 100.0, 0.0),
            velocity: Vec3::ZERO,
            lifetime: 0.5,
            strain: StrainType::CreepingMold,
            age: 0.0,
        });

        assert_eq!(transport.particle_count(), 1);

        // Update past lifetime
        transport.update(1.0);

        assert_eq!(
            transport.particle_count(),
            0,
            "Expired particles should be removed"
        );
    }

    #[test]
    fn test_landing_detected_when_y_below_zero() {
        let mut transport = SporeTransport::new();
        transport.set_wind(Vec3::ZERO, 0.0);

        transport.particles.push(SporeParticle {
            position: Vec3::new(5.0, 0.5, 3.0),
            velocity: Vec3::new(0.0, -1.0, 0.0),
            lifetime: 10.0,
            strain: StrainType::RustBlight,
            age: 0.0,
        });

        let landings = transport.update(1.0);

        assert_eq!(landings.len(), 1, "Should detect one landing");
        assert_eq!(landings[0].strain, StrainType::RustBlight);
        assert!((landings[0].position.x - 5.0).abs() < 0.1);
        assert_eq!(landings[0].position.y, 0.0);
        assert!((landings[0].position.z - 3.0).abs() < 0.1);
        assert_eq!(transport.particle_count(), 0, "Landed particle should be removed");
    }

    #[test]
    fn test_clear_removes_all_particles() {
        let mut transport = SporeTransport::new();

        transport.emit(Vec3::new(0.0, 10.0, 0.0), StrainType::SporeStorm, 100);
        assert_eq!(transport.particle_count(), 100);

        transport.clear();

        assert_eq!(transport.particle_count(), 0);
    }

    #[test]
    fn test_max_particles_limit_enforced() {
        let mut transport = SporeTransport::new();
        // Default max is 10000

        transport.emit(Vec3::new(0.0, 10.0, 0.0), StrainType::CreepingMold, 15000);

        assert_eq!(
            transport.particle_count(),
            10000,
            "Should not exceed max_particles limit"
        );
    }

    #[test]
    fn test_update_returns_landings_for_grounded_particles() {
        let mut transport = SporeTransport::new();
        transport.set_wind(Vec3::ZERO, 0.0);

        // Add multiple particles at different heights
        transport.particles.push(SporeParticle {
            position: Vec3::new(0.0, 0.1, 0.0),
            velocity: Vec3::new(0.0, -1.0, 0.0),
            lifetime: 10.0,
            strain: StrainType::CreepingMold,
            age: 0.0,
        });
        transport.particles.push(SporeParticle {
            position: Vec3::new(1.0, 0.1, 1.0),
            velocity: Vec3::new(0.0, -1.0, 0.0),
            lifetime: 10.0,
            strain: StrainType::RustBlight,
            age: 0.0,
        });
        transport.particles.push(SporeParticle {
            position: Vec3::new(2.0, 100.0, 2.0),
            velocity: Vec3::ZERO,
            lifetime: 10.0,
            strain: StrainType::SporeStorm,
            age: 0.0,
        });

        let landings = transport.update(1.0);

        assert_eq!(landings.len(), 2, "Should have two landings");
        assert_eq!(transport.particle_count(), 1, "One particle should remain airborne");
    }

    #[test]
    fn test_strain_type_preserved_through_emission_and_landing() {
        let mut transport = SporeTransport::new();
        transport.set_wind(Vec3::ZERO, 0.0);

        // Emit each strain type
        transport.particles.push(SporeParticle {
            position: Vec3::new(0.0, 0.1, 0.0),
            velocity: Vec3::new(0.0, -1.0, 0.0),
            lifetime: 10.0,
            strain: StrainType::CreepingMold,
            age: 0.0,
        });
        transport.particles.push(SporeParticle {
            position: Vec3::new(1.0, 0.1, 0.0),
            velocity: Vec3::new(0.0, -1.0, 0.0),
            lifetime: 10.0,
            strain: StrainType::RustBlight,
            age: 0.0,
        });
        transport.particles.push(SporeParticle {
            position: Vec3::new(2.0, 0.1, 0.0),
            velocity: Vec3::new(0.0, -1.0, 0.0),
            lifetime: 10.0,
            strain: StrainType::SporeStorm,
            age: 0.0,
        });

        let landings = transport.update(1.0);

        assert_eq!(landings.len(), 3);

        let strains: Vec<StrainType> = landings.iter().map(|l| l.strain).collect();
        assert!(strains.contains(&StrainType::CreepingMold));
        assert!(strains.contains(&StrainType::RustBlight));
        assert!(strains.contains(&StrainType::SporeStorm));
    }
}
