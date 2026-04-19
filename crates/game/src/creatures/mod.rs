//! Creature systems for the Spore game.

pub mod hostile;
pub mod passive;

pub use hostile::{CreatureStats, DeathEffect, HostileCreature, HostileCreatureType};
pub use passive::{PassiveCreature, PassiveCreatureType, PassiveStats};
