//! Equipment systems for the Spore game.
//!
//! Includes protective gear and anti-infection weapons for
//! surviving the fungal apocalypse.

pub mod masks;
pub mod weapons;

pub use masks::{SporeMask, SporeMaskTier};
pub use weapons::{InfectionWeapon, InfectionWeaponType, WeaponEffect, WeaponStats};
