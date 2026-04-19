//! Infection progression system for the Spore game.
//!
//! Manages how the fungal infection evolves over time based on world age,
//! including stage progression, event generation, and strain activation.

mod progression;

pub use progression::{
    InfectionEvent, InfectionEventType, InfectionStage, ProgressionManager, StageProperties,
};
