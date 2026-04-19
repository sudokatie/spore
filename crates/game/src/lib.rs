//! Lattice survival game client.
//!
//! Core game logic including ECS components, systems, and entity management.

pub mod ai;
pub mod audio;
pub mod building;
pub mod containment;
pub mod creatures;
pub mod crafting;
pub mod ecs;
pub mod entities;
pub mod equipment;
pub mod fire;
pub mod infection;
pub mod inventory;
pub mod networking;
pub mod survival;
pub mod world;

#[cfg(test)]
mod integration_tests;
