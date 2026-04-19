//! World generation and biome systems.
//!
//! Provides biome definitions, points of interest, and world generation utilities.

pub mod biomes;
pub mod points;

pub use biomes::{BiomeMap, BiomeProperties, InfectionBiome};
pub use points::{LootEntry, POIGenerator, PointOfInterest, PointOfInterestType};
