//! Infection rendering system.
//!
//! Provides visual effects for infection states, spore particles, and atmospheric effects.

mod atmospheric;
mod block_renderer;
mod spore_particles;

pub use atmospheric::AtmosphericEffect;
pub use block_renderer::InfectionBlockRenderer;
pub use spore_particles::SporeParticleRenderer;
