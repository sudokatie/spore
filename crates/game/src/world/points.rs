//! Points of interest system.
//!
//! Defines POI types and their effects on the world, including loot,
//! infection acceleration, and purification zones.

use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};

use glam::IVec3;
use serde::{Deserialize, Serialize};

/// Types of points of interest in the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PointOfInterestType {
    /// Crashed vehicle or craft with high-value salvage.
    CrashSite,
    /// Abandoned research facility with recipes and tech.
    ResearchStation,
    /// Fungal growth tower that accelerates infection.
    SporeTower,
    /// Sacred site that repels infection.
    PurificationShrine,
    /// Natural terrain feature serving as strategic boundary.
    NaturalBarrier,
}

impl fmt::Display for PointOfInterestType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CrashSite => write!(f, "Crash Site"),
            Self::ResearchStation => write!(f, "Research Station"),
            Self::SporeTower => write!(f, "Spore Tower"),
            Self::PurificationShrine => write!(f, "Purification Shrine"),
            Self::NaturalBarrier => write!(f, "Natural Barrier"),
        }
    }
}

/// A loot entry defining an item drop.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LootEntry {
    /// Name of the item.
    pub item_name: String,
    /// Quantity to drop.
    pub quantity: u32,
    /// Rarity factor (0.0-1.0, higher = rarer).
    pub rarity: f32,
}

impl LootEntry {
    /// Creates a new loot entry.
    #[must_use]
    pub fn new(item_name: impl Into<String>, quantity: u32, rarity: f32) -> Self {
        Self {
            item_name: item_name.into(),
            quantity,
            rarity: rarity.clamp(0.0, 1.0),
        }
    }
}

/// A point of interest in the world.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointOfInterest {
    /// Type of this POI.
    pub poi_type: PointOfInterestType,
    /// World position.
    pub position: IVec3,
    /// Effect radius.
    pub radius: f32,
    /// Whether this POI has been discovered by the player.
    pub discovered: bool,
    /// Items that can be looted here.
    pub loot_table: Vec<LootEntry>,
    /// Danger level (0.0-1.0).
    pub danger_level: f32,
}

impl PointOfInterest {
    /// Creates a new POI with default properties for its type.
    #[must_use]
    pub fn new(poi_type: PointOfInterestType, position: IVec3) -> Self {
        let (radius, danger_level) = match poi_type {
            PointOfInterestType::CrashSite => (10.0, 0.9),
            PointOfInterestType::ResearchStation => (5.0, 0.3),
            PointOfInterestType::SporeTower => (32.0, 1.0),
            PointOfInterestType::PurificationShrine => (8.0, 0.0),
            PointOfInterestType::NaturalBarrier => (0.0, 0.1),
        };

        Self {
            poi_type,
            position,
            radius,
            discovered: false,
            loot_table: Self::generate_default_loot_for_type(poi_type),
            danger_level,
        }
    }

    /// Marks this POI as discovered.
    pub fn discover(&mut self) {
        self.discovered = true;
    }

    /// Checks if a position is within this POI's effect radius (2D xz distance).
    #[must_use]
    pub fn is_in_range(&self, pos: IVec3) -> bool {
        if self.radius <= 0.0 {
            return false;
        }
        let dx = (pos.x - self.position.x) as f32;
        let dz = (pos.z - self.position.z) as f32;
        let distance_sq = dx * dx + dz * dz;
        distance_sq <= self.radius * self.radius
    }

    /// Generates default loot for this POI's type.
    #[must_use]
    pub fn generate_default_loot(&self) -> Vec<LootEntry> {
        Self::generate_default_loot_for_type(self.poi_type)
    }

    /// Generates default loot for a POI type.
    #[must_use]
    fn generate_default_loot_for_type(poi_type: PointOfInterestType) -> Vec<LootEntry> {
        match poi_type {
            PointOfInterestType::CrashSite => vec![
                LootEntry::new("Rare Alloy", 2, 0.9),
                LootEntry::new("Advanced Components", 5, 0.7),
                LootEntry::new("Emergency Supplies", 10, 0.3),
            ],
            PointOfInterestType::ResearchStation => vec![
                LootEntry::new("Research Notes", 3, 0.5),
                LootEntry::new("Tech Blueprint", 1, 0.8),
                LootEntry::new("Lab Equipment", 4, 0.4),
            ],
            PointOfInterestType::SporeTower => vec![
                LootEntry::new("Spore Core", 1, 0.95),
                LootEntry::new("Infected Tissue", 8, 0.6),
                LootEntry::new("Fungal Extract", 5, 0.4),
            ],
            PointOfInterestType::PurificationShrine => vec![
                LootEntry::new("Purified Water", 5, 0.2),
                LootEntry::new("Cleansed Stone", 3, 0.3),
            ],
            PointOfInterestType::NaturalBarrier => vec![],
        }
    }

    /// Returns true if this POI accelerates infection spread.
    #[must_use]
    pub fn accelerates_infection(&self) -> bool {
        self.poi_type == PointOfInterestType::SporeTower
    }

    /// Returns true if this POI repels infection.
    #[must_use]
    pub fn repels_infection(&self) -> bool {
        self.poi_type == PointOfInterestType::PurificationShrine
    }
}

/// Generator for points of interest across chunks.
#[derive(Debug, Clone)]
pub struct POIGenerator {
    /// All generated POIs.
    pois: Vec<PointOfInterest>,
    /// Seed for deterministic generation.
    seed: u64,
}

impl POIGenerator {
    /// Creates a new POI generator with the given seed.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            pois: Vec::new(),
            seed,
        }
    }

    /// Generates POIs for a chunk position (rare spawns).
    #[must_use]
    pub fn generate_for_chunk(&self, chunk_pos: IVec3) -> Vec<PointOfInterest> {
        let hash = self.hash_position(chunk_pos);

        // Only ~5% of chunks get a POI
        if hash % 20 != 0 {
            return Vec::new();
        }

        let poi_type = match (hash / 20) % 5 {
            0 => PointOfInterestType::CrashSite,
            1 => PointOfInterestType::ResearchStation,
            2 => PointOfInterestType::SporeTower,
            3 => PointOfInterestType::PurificationShrine,
            _ => PointOfInterestType::NaturalBarrier,
        };

        // Position within chunk (assuming 16x16 chunks)
        let local_x = ((hash >> 8) % 16) as i32;
        let local_z = ((hash >> 16) % 16) as i32;
        let world_pos = IVec3::new(
            chunk_pos.x * 16 + local_x,
            chunk_pos.y,
            chunk_pos.z * 16 + local_z,
        );

        vec![PointOfInterest::new(poi_type, world_pos)]
    }

    /// Adds a POI to the generator's collection.
    pub fn add_poi(&mut self, poi: PointOfInterest) {
        self.pois.push(poi);
    }

    /// Finds POIs within a maximum distance from a position (2D xz).
    #[must_use]
    pub fn find_nearby(&self, pos: IVec3, max_distance: f32) -> Vec<&PointOfInterest> {
        let max_distance_sq = max_distance * max_distance;
        self.pois
            .iter()
            .filter(|poi| {
                let dx = (poi.position.x - pos.x) as f32;
                let dz = (poi.position.z - pos.z) as f32;
                dx * dx + dz * dz <= max_distance_sq
            })
            .collect()
    }

    /// Returns the total number of POIs.
    #[must_use]
    pub fn poi_count(&self) -> usize {
        self.pois.len()
    }

    /// Returns the number of undiscovered POIs.
    #[must_use]
    pub fn undiscovered_count(&self) -> usize {
        self.pois.iter().filter(|poi| !poi.discovered).count()
    }

    /// Hashes a chunk position with the generator seed.
    fn hash_position(&self, pos: IVec3) -> u64 {
        let mut hasher = DefaultHasher::new();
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
    fn test_crash_site_properties() {
        let poi = PointOfInterest::new(PointOfInterestType::CrashSite, IVec3::ZERO);
        assert!((poi.radius - 10.0).abs() < f32::EPSILON);
        assert!((poi.danger_level - 0.9).abs() < f32::EPSILON);
        assert!(!poi.loot_table.is_empty());
    }

    #[test]
    fn test_research_station_properties() {
        let poi = PointOfInterest::new(PointOfInterestType::ResearchStation, IVec3::ZERO);
        assert!((poi.radius - 5.0).abs() < f32::EPSILON);
        assert!((poi.danger_level - 0.3).abs() < f32::EPSILON);
    }

    #[test]
    fn test_spore_tower_properties() {
        let poi = PointOfInterest::new(PointOfInterestType::SporeTower, IVec3::ZERO);
        assert!((poi.radius - 32.0).abs() < f32::EPSILON);
        assert!((poi.danger_level - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_purification_shrine_properties() {
        let poi = PointOfInterest::new(PointOfInterestType::PurificationShrine, IVec3::ZERO);
        assert!((poi.radius - 8.0).abs() < f32::EPSILON);
        assert!((poi.danger_level - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_natural_barrier_properties() {
        let poi = PointOfInterest::new(PointOfInterestType::NaturalBarrier, IVec3::ZERO);
        assert!((poi.radius - 0.0).abs() < f32::EPSILON);
        assert!((poi.danger_level - 0.1).abs() < f32::EPSILON);
        assert!(poi.loot_table.is_empty());
    }

    #[test]
    fn test_crash_site_has_high_danger() {
        let poi = PointOfInterest::new(PointOfInterestType::CrashSite, IVec3::ZERO);
        assert!(poi.danger_level >= 0.8, "CrashSite should have high danger");
    }

    #[test]
    fn test_spore_tower_accelerates_infection() {
        let poi = PointOfInterest::new(PointOfInterestType::SporeTower, IVec3::ZERO);
        assert!(poi.accelerates_infection());

        let other = PointOfInterest::new(PointOfInterestType::CrashSite, IVec3::ZERO);
        assert!(!other.accelerates_infection());
    }

    #[test]
    fn test_purification_shrine_repels_infection() {
        let poi = PointOfInterest::new(PointOfInterestType::PurificationShrine, IVec3::ZERO);
        assert!(poi.repels_infection());

        let other = PointOfInterest::new(PointOfInterestType::SporeTower, IVec3::ZERO);
        assert!(!other.repels_infection());
    }

    #[test]
    fn test_discover_marks_poi_as_discovered() {
        let mut poi = PointOfInterest::new(PointOfInterestType::CrashSite, IVec3::ZERO);
        assert!(!poi.discovered);
        poi.discover();
        assert!(poi.discovered);
    }

    #[test]
    fn test_is_in_range_works_correctly() {
        let poi = PointOfInterest::new(PointOfInterestType::CrashSite, IVec3::new(100, 50, 100));
        // radius is 10.0

        // Exactly at POI position
        assert!(poi.is_in_range(IVec3::new(100, 50, 100)));

        // Within radius (2D distance)
        assert!(poi.is_in_range(IVec3::new(105, 0, 100))); // 5 units away in x
        assert!(poi.is_in_range(IVec3::new(100, 999, 105))); // y ignored, 5 in z

        // At edge of radius
        assert!(poi.is_in_range(IVec3::new(110, 50, 100))); // exactly 10 away

        // Outside radius
        assert!(!poi.is_in_range(IVec3::new(111, 50, 100))); // 11 away
        assert!(!poi.is_in_range(IVec3::new(108, 50, 108))); // diagonal > 10
    }

    #[test]
    fn test_default_loot_generated_per_type() {
        let crash = PointOfInterest::new(PointOfInterestType::CrashSite, IVec3::ZERO);
        assert!(!crash.loot_table.is_empty());
        assert!(crash.loot_table.iter().any(|l| l.rarity >= 0.7));

        let research = PointOfInterest::new(PointOfInterestType::ResearchStation, IVec3::ZERO);
        assert!(!research.loot_table.is_empty());
        assert!(research.loot_table.iter().any(|l| l.item_name.contains("Blueprint")));

        let spore = PointOfInterest::new(PointOfInterestType::SporeTower, IVec3::ZERO);
        assert!(spore.loot_table.iter().any(|l| l.item_name == "Spore Core"));

        let shrine = PointOfInterest::new(PointOfInterestType::PurificationShrine, IVec3::ZERO);
        assert!(!shrine.loot_table.is_empty());

        let barrier = PointOfInterest::new(PointOfInterestType::NaturalBarrier, IVec3::ZERO);
        assert!(barrier.loot_table.is_empty());
    }

    #[test]
    fn test_generator_creates_pois_from_seed() {
        let generator1 = POIGenerator::new(12345);
        let generator2 = POIGenerator::new(12345);

        let chunk = IVec3::new(5, 0, 10);
        let pois1 = generator1.generate_for_chunk(chunk);
        let pois2 = generator2.generate_for_chunk(chunk);

        assert_eq!(pois1.len(), pois2.len());
        if !pois1.is_empty() {
            assert_eq!(pois1[0].poi_type, pois2[0].poi_type);
            assert_eq!(pois1[0].position, pois2[0].position);
        }

        // Different seed should potentially produce different results
        let generator3 = POIGenerator::new(99999);
        let _pois3 = generator3.generate_for_chunk(chunk);
        // Results may differ, but this tests the function works
    }

    #[test]
    fn test_find_nearby_returns_correct_pois() {
        let mut generator = POIGenerator::new(42);

        let poi1 = PointOfInterest::new(PointOfInterestType::CrashSite, IVec3::new(0, 0, 0));
        let poi2 = PointOfInterest::new(PointOfInterestType::SporeTower, IVec3::new(50, 0, 0));
        let poi3 = PointOfInterest::new(PointOfInterestType::ResearchStation, IVec3::new(200, 0, 0));

        generator.add_poi(poi1);
        generator.add_poi(poi2);
        generator.add_poi(poi3);

        let nearby = generator.find_nearby(IVec3::new(0, 0, 0), 100.0);
        assert_eq!(nearby.len(), 2);
        assert!(nearby.iter().any(|p| p.poi_type == PointOfInterestType::CrashSite));
        assert!(nearby.iter().any(|p| p.poi_type == PointOfInterestType::SporeTower));

        let far = generator.find_nearby(IVec3::new(0, 0, 0), 10.0);
        assert_eq!(far.len(), 1);
    }

    #[test]
    fn test_natural_barrier_has_no_effect_radius() {
        let poi = PointOfInterest::new(PointOfInterestType::NaturalBarrier, IVec3::new(50, 0, 50));
        assert!((poi.radius - 0.0).abs() < f32::EPSILON);

        // With 0 radius, nothing should be in range
        assert!(!poi.is_in_range(IVec3::new(50, 0, 50)));
        assert!(!poi.is_in_range(IVec3::new(51, 0, 50)));
    }

    #[test]
    fn test_poi_count_and_undiscovered_count() {
        let mut generator = POIGenerator::new(42);
        assert_eq!(generator.poi_count(), 0);
        assert_eq!(generator.undiscovered_count(), 0);

        let mut poi1 = PointOfInterest::new(PointOfInterestType::CrashSite, IVec3::ZERO);
        let poi2 = PointOfInterest::new(PointOfInterestType::SporeTower, IVec3::ZERO);

        poi1.discover();
        generator.add_poi(poi1);
        generator.add_poi(poi2);

        assert_eq!(generator.poi_count(), 2);
        assert_eq!(generator.undiscovered_count(), 1);
    }

    #[test]
    fn test_display_formats_poi_types() {
        assert_eq!(format!("{}", PointOfInterestType::CrashSite), "Crash Site");
        assert_eq!(format!("{}", PointOfInterestType::ResearchStation), "Research Station");
        assert_eq!(format!("{}", PointOfInterestType::SporeTower), "Spore Tower");
        assert_eq!(format!("{}", PointOfInterestType::PurificationShrine), "Purification Shrine");
        assert_eq!(format!("{}", PointOfInterestType::NaturalBarrier), "Natural Barrier");
    }
}
