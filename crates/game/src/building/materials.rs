//! Building materials with infection resistance properties.
//!
//! Defines materials used for constructing infection-resistant
//! structures and their properties against various strain types.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Types of building materials available for construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildingMaterial {
    /// Wood treated to resist basic infection.
    TreatedWood,
    /// Stone purified of fungal contamination.
    PurifiedStone,
    /// Alloyed metal with enhanced resistance.
    MetalAlloy,
    /// Transparent but fragile material.
    Glass,
    /// Specialized material that absorbs spores.
    SporeWall,
}

impl fmt::Display for BuildingMaterial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TreatedWood => write!(f, "Treated Wood"),
            Self::PurifiedStone => write!(f, "Purified Stone"),
            Self::MetalAlloy => write!(f, "Metal Alloy"),
            Self::Glass => write!(f, "Glass"),
            Self::SporeWall => write!(f, "Spore Wall"),
        }
    }
}

/// Properties defining material resistance and durability.
#[derive(Debug, Clone, Copy)]
pub struct MaterialProperties {
    /// The material type.
    pub material: BuildingMaterial,
    /// Resistance to general infection (0.0-1.0).
    pub infection_resistance: f32,
    /// Resistance to rust blight strain (0.0-1.0).
    pub rust_blight_resistance: f32,
    /// Resistance to creeping mold strain (0.0-1.0).
    pub creeping_mold_resistance: f32,
    /// Hit points / durability.
    pub hp: u32,
    /// Resistance to explosive damage (0.0-1.0).
    pub blast_resistance: f32,
}

impl BuildingMaterial {
    /// Get the properties for this material type.
    #[must_use]
    pub fn properties(&self) -> MaterialProperties {
        match self {
            Self::TreatedWood => MaterialProperties {
                material: *self,
                infection_resistance: 0.5,
                rust_blight_resistance: 0.3,
                creeping_mold_resistance: 0.4,
                hp: 100,
                blast_resistance: 0.3,
            },
            Self::PurifiedStone => MaterialProperties {
                material: *self,
                infection_resistance: 0.6,
                rust_blight_resistance: 0.8,
                creeping_mold_resistance: 0.5,
                hp: 200,
                blast_resistance: 0.7,
            },
            Self::MetalAlloy => MaterialProperties {
                material: *self,
                infection_resistance: 0.7,
                rust_blight_resistance: 0.2,
                creeping_mold_resistance: 0.7,
                hp: 300,
                blast_resistance: 0.9,
            },
            Self::Glass => MaterialProperties {
                material: *self,
                infection_resistance: 1.0,
                rust_blight_resistance: 1.0,
                creeping_mold_resistance: 1.0,
                hp: 10,
                blast_resistance: 0.0,
            },
            Self::SporeWall => MaterialProperties {
                material: *self,
                infection_resistance: 0.9,
                rust_blight_resistance: 0.9,
                creeping_mold_resistance: 0.9,
                hp: 100,
                blast_resistance: 0.2,
            },
        }
    }
}

/// State of a spore wall block that absorbs infection.
#[derive(Debug, Clone)]
pub struct SporeWallState {
    /// Current hit points (0.0-100.0).
    hp: f32,
    /// Number of spores absorbed.
    spores_absorbed: u32,
}

impl Default for SporeWallState {
    fn default() -> Self {
        Self::new()
    }
}

impl SporeWallState {
    /// Maximum HP for a spore wall.
    pub const MAX_HP: f32 = 100.0;

    /// HP lost per spore absorbed.
    const HP_PER_SPORE: f32 = 1.0;

    /// Create a new spore wall at full HP.
    #[must_use]
    pub fn new() -> Self {
        Self {
            hp: Self::MAX_HP,
            spores_absorbed: 0,
        }
    }

    /// Attempt to absorb a spore.
    ///
    /// Returns `true` if the spore was absorbed, `false` if HP is depleted.
    pub fn absorb_spore(&mut self) -> bool {
        if self.hp <= 0.0 {
            return false;
        }

        self.hp = (self.hp - Self::HP_PER_SPORE).max(0.0);
        self.spores_absorbed += 1;
        true
    }

    /// Get the remaining effectiveness as a ratio (0.0-1.0).
    #[must_use]
    pub fn remaining_effectiveness(&self) -> f32 {
        self.hp / Self::MAX_HP
    }

    /// Get the current HP.
    #[must_use]
    pub fn hp(&self) -> f32 {
        self.hp
    }

    /// Get the number of spores absorbed.
    #[must_use]
    pub fn spores_absorbed(&self) -> u32 {
        self.spores_absorbed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_treated_wood_properties() {
        let props = BuildingMaterial::TreatedWood.properties();
        assert!((props.infection_resistance - 0.5).abs() < f32::EPSILON);
        assert!((props.rust_blight_resistance - 0.3).abs() < f32::EPSILON);
        assert!((props.creeping_mold_resistance - 0.4).abs() < f32::EPSILON);
        assert_eq!(props.hp, 100);
        assert!((props.blast_resistance - 0.3).abs() < f32::EPSILON);
    }

    #[test]
    fn test_purified_stone_properties() {
        let props = BuildingMaterial::PurifiedStone.properties();
        assert!((props.infection_resistance - 0.6).abs() < f32::EPSILON);
        assert!((props.rust_blight_resistance - 0.8).abs() < f32::EPSILON);
        assert!((props.creeping_mold_resistance - 0.5).abs() < f32::EPSILON);
        assert_eq!(props.hp, 200);
        assert!((props.blast_resistance - 0.7).abs() < f32::EPSILON);
    }

    #[test]
    fn test_metal_alloy_properties() {
        let props = BuildingMaterial::MetalAlloy.properties();
        assert!((props.infection_resistance - 0.7).abs() < f32::EPSILON);
        assert!((props.rust_blight_resistance - 0.2).abs() < f32::EPSILON);
        assert!((props.creeping_mold_resistance - 0.7).abs() < f32::EPSILON);
        assert_eq!(props.hp, 300);
        assert!((props.blast_resistance - 0.9).abs() < f32::EPSILON);
    }

    #[test]
    fn test_glass_properties() {
        let props = BuildingMaterial::Glass.properties();
        assert!((props.infection_resistance - 1.0).abs() < f32::EPSILON);
        assert!((props.rust_blight_resistance - 1.0).abs() < f32::EPSILON);
        assert!((props.creeping_mold_resistance - 1.0).abs() < f32::EPSILON);
        assert_eq!(props.hp, 10);
        assert!((props.blast_resistance - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_spore_wall_properties() {
        let props = BuildingMaterial::SporeWall.properties();
        assert!((props.infection_resistance - 0.9).abs() < f32::EPSILON);
        assert!((props.rust_blight_resistance - 0.9).abs() < f32::EPSILON);
        assert!((props.creeping_mold_resistance - 0.9).abs() < f32::EPSILON);
        assert_eq!(props.hp, 100);
        assert!((props.blast_resistance - 0.2).abs() < f32::EPSILON);
    }

    #[test]
    fn test_glass_fully_resistant_but_low_hp() {
        let props = BuildingMaterial::Glass.properties();
        assert!((props.infection_resistance - 1.0).abs() < f32::EPSILON);
        assert!((props.rust_blight_resistance - 1.0).abs() < f32::EPSILON);
        assert!((props.creeping_mold_resistance - 1.0).abs() < f32::EPSILON);
        assert_eq!(props.hp, 10);

        // Glass has lowest HP of all materials
        let all_hp = [
            BuildingMaterial::TreatedWood.properties().hp,
            BuildingMaterial::PurifiedStone.properties().hp,
            BuildingMaterial::MetalAlloy.properties().hp,
            BuildingMaterial::Glass.properties().hp,
            BuildingMaterial::SporeWall.properties().hp,
        ];
        assert!(props.hp == *all_hp.iter().min().unwrap());
    }

    #[test]
    fn test_spore_wall_absorbs_spores() {
        let mut wall = SporeWallState::new();
        assert_eq!(wall.spores_absorbed(), 0);
        assert!((wall.hp() - 100.0).abs() < f32::EPSILON);

        let absorbed = wall.absorb_spore();
        assert!(absorbed);
        assert_eq!(wall.spores_absorbed(), 1);
        assert!((wall.hp() - 99.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_spore_wall_depletes() {
        let mut wall = SporeWallState::new();

        // Absorb 100 spores to deplete
        for _ in 0..100 {
            wall.absorb_spore();
        }

        assert!((wall.hp() - 0.0).abs() < f32::EPSILON);
        assert!((wall.remaining_effectiveness() - 0.0).abs() < f32::EPSILON);

        // Cannot absorb more when depleted
        let absorbed = wall.absorb_spore();
        assert!(!absorbed);
    }

    #[test]
    fn test_display_formats() {
        assert_eq!(format!("{}", BuildingMaterial::TreatedWood), "Treated Wood");
        assert_eq!(
            format!("{}", BuildingMaterial::PurifiedStone),
            "Purified Stone"
        );
        assert_eq!(format!("{}", BuildingMaterial::MetalAlloy), "Metal Alloy");
        assert_eq!(format!("{}", BuildingMaterial::Glass), "Glass");
        assert_eq!(format!("{}", BuildingMaterial::SporeWall), "Spore Wall");
    }

    #[test]
    fn test_metal_alloy_low_rust_resistance() {
        let props = BuildingMaterial::MetalAlloy.properties();

        // MetalAlloy should have lower rust resistance than other materials
        let treated_rust = BuildingMaterial::TreatedWood.properties().rust_blight_resistance;
        let stone_rust = BuildingMaterial::PurifiedStone.properties().rust_blight_resistance;
        let glass_rust = BuildingMaterial::Glass.properties().rust_blight_resistance;
        let spore_rust = BuildingMaterial::SporeWall.properties().rust_blight_resistance;

        assert!(props.rust_blight_resistance < treated_rust);
        assert!(props.rust_blight_resistance < stone_rust);
        assert!(props.rust_blight_resistance < glass_rust);
        assert!(props.rust_blight_resistance < spore_rust);
    }
}
