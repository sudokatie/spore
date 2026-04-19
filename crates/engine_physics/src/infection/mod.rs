//! Cellular automata infection system.
//!
//! Simulates infection spread through voxel blocks with configurable parameters.

mod automata;

pub use automata::{BlockChange, InfectionBlock, InfectionEngine, InfectionState, StrainType};
