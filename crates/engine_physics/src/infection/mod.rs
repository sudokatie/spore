//! Cellular automata infection system.
//!
//! Simulates infection spread through voxel blocks with configurable parameters.

mod automata;
mod strain;

pub use automata::{BlockChange, InfectionBlock, InfectionEngine, InfectionState};
pub use strain::{StrainProperties, StrainRegistry, StrainType};
