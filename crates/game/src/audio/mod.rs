//! Audio systems for infection and environment sounds.

mod environment;
mod infection;

pub use environment::EnvironmentAudio;
pub use infection::{InfectionAudio, InfectionAudioZone};
