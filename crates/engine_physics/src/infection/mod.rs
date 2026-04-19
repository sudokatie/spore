//! Cellular automata infection system.
//!
//! Simulates infection spread through voxel blocks with configurable parameters.

mod automata;
mod spore_transport;
mod strain;

pub use automata::{BlockChange, InfectionBlock, InfectionEngine, InfectionState};
pub use spore_transport::{SporeLanding, SporeParticle, SporeTransport};
pub use strain::{StrainProperties, StrainRegistry, StrainType};
