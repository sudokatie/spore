//! Block placement and breaking systems.

mod firebreak;
mod materials;
mod placement;

pub use firebreak::FirebreakTrench;
pub use materials::{BuildingMaterial, MaterialProperties, SporeWallState};
pub use placement::BlockInteraction;
