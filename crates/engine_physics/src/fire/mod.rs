//! Fire propagation system.
//!
//! Simulates fire spread through voxel blocks with wind and rain effects.

mod propagation;

pub use propagation::{
    fire_damage_to_infection, FireBlock, FireChange, FireEngine, FireState,
};
