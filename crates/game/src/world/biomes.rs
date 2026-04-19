//! Biome system with infection parameters.
//!
//! Defines biome types and their effects on infection spread,
//! fire effectiveness, and resource availability.

use std::collections::HashMap;
use std::fmt;
use std::hash::{Hash, Hasher};

use engine_physics::infection::StrainType;
use glam::IVec3;
use serde::{Deserialize, Serialize};

/// Infection-affected biome types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InfectionBiome {
    /// Damp overgrowth teeming with infection.
    FungalForest,
    /// Dry expanses where fire thrives.
    AridWasteland,
    /// Cold preserves, infection lies dormant.
    FrozenTundra,
    /// Mineral veins channel the blight.
    CrystalCaverns,
    /// Water slows but doesn't stop the spread.
    CoastalMarsh,
    /// Burned clean, barren and quiet.
    Ashlands,
}

impl fmt::Display for InfectionBiome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.properties().display_name)
    }
}

/// Properties defining biome behavior and infection parameters.
#[derive(Debug, Clone, Copy)]
pub struct BiomeProperties {
    /// Multiplier for infection spread rate in this biome.
    pub infection_rate_modifier: f32,
    /// Base moisture level (0.0-1.0).
    pub base_moisture: f32,
    /// Default strain type for this biome, if any.
    pub default_strain: Option<StrainType>,
    /// Multiplier for resource availability.
    pub resource_multiplier: f32,
    /// Fire effectiveness in this biome (0.0-1.0).
    pub fire_effectiveness: f32,
    /// Human-readable name for display.
    pub display_name: &'static str,
    /// Biome description.
    pub description: &'static str,
}

impl InfectionBiome {
    /// Returns the properties for this biome type.
    #[must_use]
    pub fn properties(&self) -> BiomeProperties {
        match self {
            Self::FungalForest => BiomeProperties {
                infection_rate_modifier: 1.5,
                base_moisture: 0.8,
                default_strain: Some(StrainType::CreepingMold),
                resource_multiplier: 1.2,
                fire_effectiveness: 0.3,
                display_name: "Fungal Forest",
                description: "Damp overgrowth teeming with infection",
            },
            Self::AridWasteland => BiomeProperties {
                infection_rate_modifier: 0.5,
                base_moisture: 0.1,
                default_strain: Some(StrainType::RustBlight),
                resource_multiplier: 0.6,
                fire_effectiveness: 0.9,
                display_name: "Arid Wasteland",
                description: "Dry expanses where fire thrives",
            },
            Self::FrozenTundra => BiomeProperties {
                infection_rate_modifier: 0.2,
                base_moisture: 0.3,
                default_strain: Some(StrainType::SporeStorm),
                resource_multiplier: 0.8,
                fire_effectiveness: 0.4,
                display_name: "Frozen Tundra",
                description: "Cold preserves, infection lies dormant",
            },
            Self::CrystalCaverns => BiomeProperties {
                infection_rate_modifier: 0.8,
                base_moisture: 0.5,
                default_strain: Some(StrainType::RustBlight),
                resource_multiplier: 1.0,
                fire_effectiveness: 0.5,
                display_name: "Crystal Caverns",
                description: "Mineral veins channel the blight",
            },
            Self::CoastalMarsh => BiomeProperties {
                infection_rate_modifier: 0.7,
                base_moisture: 0.9,
                default_strain: Some(StrainType::CreepingMold),
                resource_multiplier: 1.1,
                fire_effectiveness: 0.2,
                display_name: "Coastal Marsh",
                description: "Water slows but doesn't stop the spread",
            },
            Self::Ashlands => BiomeProperties {
                infection_rate_modifier: 0.1,
                base_moisture: 0.0,
                default_strain: None,
                resource_multiplier: 0.3,
                fire_effectiveness: 0.1,
                display_name: "Ashlands",
                description: "Burned clean, barren and quiet",
            },
        }
    }
}

/// Chunk-based biome assignment map.
#[derive(Debug, Clone)]
pub struct BiomeMap {
    /// Cached biome assignments per chunk.
    biomes: HashMap<IVec3, InfectionBiome>,
    /// Seed for deterministic biome generation.
    seed: u64,
}

impl BiomeMap {
    /// Creates a new biome map with the given seed.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            biomes: HashMap::new(),
            seed,
        }
    }

    /// Returns the seed used for biome generation.
    #[must_use]
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Gets the biome for a chunk position, generating if needed.
    #[must_use]
    pub fn get_biome(&mut self, chunk_pos: IVec3) -> InfectionBiome {
        if let Some(&biome) = self.biomes.get(&chunk_pos) {
            return biome;
        }

        let biome = self.generate_chunk_biome(chunk_pos);
        self.biomes.insert(chunk_pos, biome);
        biome
    }

    /// Generates a biome for a chunk position using hash-based selection.
    #[must_use]
    pub fn generate_chunk_biome(&self, chunk_pos: IVec3) -> InfectionBiome {
        let hash = self.hash_position(chunk_pos);
        let biome_index = (hash % 6) as usize;

        match biome_index {
            0 => InfectionBiome::FungalForest,
            1 => InfectionBiome::AridWasteland,
            2 => InfectionBiome::FrozenTundra,
            3 => InfectionBiome::CrystalCaverns,
            4 => InfectionBiome::CoastalMarsh,
            _ => InfectionBiome::Ashlands,
        }
    }

    /// Hashes a chunk position with the map seed for deterministic selection.
    fn hash_position(&self, pos: IVec3) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.seed.hash(&mut hasher);
        pos.x.hash(&mut hasher);
        pos.y.hash(&mut hasher);
        pos.z.hash(&mut hasher);
        hasher.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fungal_forest_properties() {
        let props = InfectionBiome::FungalForest.properties();
        assert!((props.infection_rate_modifier - 1.5).abs() < f32::EPSILON);
        assert!((props.base_moisture - 0.8).abs() < f32::EPSILON);
        assert_eq!(props.default_strain, Some(StrainType::CreepingMold));
        assert!((props.resource_multiplier - 1.2).abs() < f32::EPSILON);
        assert!((props.fire_effectiveness - 0.3).abs() < f32::EPSILON);
        assert_eq!(props.display_name, "Fungal Forest");
        assert_eq!(props.description, "Damp overgrowth teeming with infection");
    }

    #[test]
    fn test_arid_wasteland_properties() {
        let props = InfectionBiome::AridWasteland.properties();
        assert!((props.infection_rate_modifier - 0.5).abs() < f32::EPSILON);
        assert!((props.base_moisture - 0.1).abs() < f32::EPSILON);
        assert_eq!(props.default_strain, Some(StrainType::RustBlight));
        assert!((props.resource_multiplier - 0.6).abs() < f32::EPSILON);
        assert!((props.fire_effectiveness - 0.9).abs() < f32::EPSILON);
        assert_eq!(props.display_name, "Arid Wasteland");
        assert_eq!(props.description, "Dry expanses where fire thrives");
    }

    #[test]
    fn test_frozen_tundra_properties() {
        let props = InfectionBiome::FrozenTundra.properties();
        assert!((props.infection_rate_modifier - 0.2).abs() < f32::EPSILON);
        assert!((props.base_moisture - 0.3).abs() < f32::EPSILON);
        assert_eq!(props.default_strain, Some(StrainType::SporeStorm));
        assert!((props.resource_multiplier - 0.8).abs() < f32::EPSILON);
        assert!((props.fire_effectiveness - 0.4).abs() < f32::EPSILON);
        assert_eq!(props.display_name, "Frozen Tundra");
        assert_eq!(props.description, "Cold preserves, infection lies dormant");
    }

    #[test]
    fn test_crystal_caverns_properties() {
        let props = InfectionBiome::CrystalCaverns.properties();
        assert!((props.infection_rate_modifier - 0.8).abs() < f32::EPSILON);
        assert!((props.base_moisture - 0.5).abs() < f32::EPSILON);
        assert_eq!(props.default_strain, Some(StrainType::RustBlight));
        assert!((props.resource_multiplier - 1.0).abs() < f32::EPSILON);
        assert!((props.fire_effectiveness - 0.5).abs() < f32::EPSILON);
        assert_eq!(props.display_name, "Crystal Caverns");
        assert_eq!(props.description, "Mineral veins channel the blight");
    }

    #[test]
    fn test_coastal_marsh_properties() {
        let props = InfectionBiome::CoastalMarsh.properties();
        assert!((props.infection_rate_modifier - 0.7).abs() < f32::EPSILON);
        assert!((props.base_moisture - 0.9).abs() < f32::EPSILON);
        assert_eq!(props.default_strain, Some(StrainType::CreepingMold));
        assert!((props.resource_multiplier - 1.1).abs() < f32::EPSILON);
        assert!((props.fire_effectiveness - 0.2).abs() < f32::EPSILON);
        assert_eq!(props.display_name, "Coastal Marsh");
        assert_eq!(props.description, "Water slows but doesn't stop the spread");
    }

    #[test]
    fn test_ashlands_properties() {
        let props = InfectionBiome::Ashlands.properties();
        assert!((props.infection_rate_modifier - 0.1).abs() < f32::EPSILON);
        assert!((props.base_moisture - 0.0).abs() < f32::EPSILON);
        assert_eq!(props.default_strain, None);
        assert!((props.resource_multiplier - 0.3).abs() < f32::EPSILON);
        assert!((props.fire_effectiveness - 0.1).abs() < f32::EPSILON);
        assert_eq!(props.display_name, "Ashlands");
        assert_eq!(props.description, "Burned clean, barren and quiet");
    }

    #[test]
    fn test_fungal_forest_has_highest_infection_rate() {
        let fungal = InfectionBiome::FungalForest.properties().infection_rate_modifier;
        let arid = InfectionBiome::AridWasteland.properties().infection_rate_modifier;
        let frozen = InfectionBiome::FrozenTundra.properties().infection_rate_modifier;
        let crystal = InfectionBiome::CrystalCaverns.properties().infection_rate_modifier;
        let coastal = InfectionBiome::CoastalMarsh.properties().infection_rate_modifier;
        let ashlands = InfectionBiome::Ashlands.properties().infection_rate_modifier;

        assert!(fungal > arid);
        assert!(fungal > frozen);
        assert!(fungal > crystal);
        assert!(fungal > coastal);
        assert!(fungal > ashlands);
    }

    #[test]
    fn test_ashlands_has_lowest_infection_rate() {
        let fungal = InfectionBiome::FungalForest.properties().infection_rate_modifier;
        let arid = InfectionBiome::AridWasteland.properties().infection_rate_modifier;
        let frozen = InfectionBiome::FrozenTundra.properties().infection_rate_modifier;
        let crystal = InfectionBiome::CrystalCaverns.properties().infection_rate_modifier;
        let coastal = InfectionBiome::CoastalMarsh.properties().infection_rate_modifier;
        let ashlands = InfectionBiome::Ashlands.properties().infection_rate_modifier;

        assert!(ashlands < fungal);
        assert!(ashlands < arid);
        assert!(ashlands < frozen);
        assert!(ashlands < crystal);
        assert!(ashlands < coastal);
    }

    #[test]
    fn test_frozen_tundra_default_strain_is_spore_storm() {
        let props = InfectionBiome::FrozenTundra.properties();
        assert_eq!(props.default_strain, Some(StrainType::SporeStorm));
    }

    #[test]
    fn test_arid_wasteland_has_best_fire_effectiveness() {
        let fungal = InfectionBiome::FungalForest.properties().fire_effectiveness;
        let arid = InfectionBiome::AridWasteland.properties().fire_effectiveness;
        let frozen = InfectionBiome::FrozenTundra.properties().fire_effectiveness;
        let crystal = InfectionBiome::CrystalCaverns.properties().fire_effectiveness;
        let coastal = InfectionBiome::CoastalMarsh.properties().fire_effectiveness;
        let ashlands = InfectionBiome::Ashlands.properties().fire_effectiveness;

        assert!(arid > fungal);
        assert!(arid > frozen);
        assert!(arid > crystal);
        assert!(arid > coastal);
        assert!(arid > ashlands);
    }

    #[test]
    fn test_biome_map_generates_consistent_biomes_for_same_seed() {
        let map1 = BiomeMap::new(12345);
        let map2 = BiomeMap::new(12345);

        let pos = IVec3::new(10, 5, 20);

        let biome1 = map1.generate_chunk_biome(pos);
        let biome2 = map2.generate_chunk_biome(pos);

        assert_eq!(biome1, biome2, "Same seed should produce same biome");
    }

    #[test]
    fn test_biome_map_returns_different_biomes_for_different_positions() {
        let map = BiomeMap::new(42);

        // Test multiple positions - at least some should differ
        let positions = [
            IVec3::new(0, 0, 0),
            IVec3::new(100, 0, 0),
            IVec3::new(0, 100, 0),
            IVec3::new(0, 0, 100),
            IVec3::new(50, 50, 50),
            IVec3::new(-100, -100, -100),
        ];

        let biomes: Vec<InfectionBiome> = positions
            .iter()
            .map(|&pos| map.generate_chunk_biome(pos))
            .collect();

        // Check that not all biomes are the same
        let first = biomes[0];
        let all_same = biomes.iter().all(|&b| b == first);
        assert!(!all_same, "Different positions should produce varied biomes");
    }

    #[test]
    fn test_display_formats_biome_names_correctly() {
        assert_eq!(format!("{}", InfectionBiome::FungalForest), "Fungal Forest");
        assert_eq!(format!("{}", InfectionBiome::AridWasteland), "Arid Wasteland");
        assert_eq!(format!("{}", InfectionBiome::FrozenTundra), "Frozen Tundra");
        assert_eq!(format!("{}", InfectionBiome::CrystalCaverns), "Crystal Caverns");
        assert_eq!(format!("{}", InfectionBiome::CoastalMarsh), "Coastal Marsh");
        assert_eq!(format!("{}", InfectionBiome::Ashlands), "Ashlands");
    }

    #[test]
    fn test_coastal_marsh_has_highest_moisture() {
        let fungal = InfectionBiome::FungalForest.properties().base_moisture;
        let arid = InfectionBiome::AridWasteland.properties().base_moisture;
        let frozen = InfectionBiome::FrozenTundra.properties().base_moisture;
        let crystal = InfectionBiome::CrystalCaverns.properties().base_moisture;
        let coastal = InfectionBiome::CoastalMarsh.properties().base_moisture;
        let ashlands = InfectionBiome::Ashlands.properties().base_moisture;

        assert!(coastal > fungal);
        assert!(coastal > arid);
        assert!(coastal > frozen);
        assert!(coastal > crystal);
        assert!(coastal > ashlands);
    }

    #[test]
    fn test_resource_multiplier_ranges_are_valid() {
        let biomes = [
            InfectionBiome::FungalForest,
            InfectionBiome::AridWasteland,
            InfectionBiome::FrozenTundra,
            InfectionBiome::CrystalCaverns,
            InfectionBiome::CoastalMarsh,
            InfectionBiome::Ashlands,
        ];

        for biome in biomes {
            let multiplier = biome.properties().resource_multiplier;
            assert!(
                multiplier >= 0.0 && multiplier <= 2.0,
                "Resource multiplier for {:?} should be in range 0.0-2.0, got {}",
                biome,
                multiplier
            );
        }
    }
}
