//! Game mechanics for Spore - fungal infection containment survival game.

pub mod building;
pub mod fire;

pub use building::FirebreakTrench;
pub use fire::{ControlledBurn, ControlledBurnResult};
