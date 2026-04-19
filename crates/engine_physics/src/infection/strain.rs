//! Infection strain types and properties.

use std::collections::HashSet;
use std::fmt;

use serde::{Deserialize, Serialize};

/// Types of infection strains with distinct behaviors and resistances.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StrainType {
    /// Slow-spreading but highly fire-resistant mold.
    CreepingMold,
    /// Fast-spreading blight with low water resistance.
    RustBlight,
    /// Aggressive strain with high spore emission.
    SporeStorm,
}

impl fmt::Display for StrainType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.properties().display_name)
    }
}

/// Properties defining strain behavior and appearance.
#[derive(Debug, Clone, Copy)]
pub struct StrainProperties {
    /// Ticks required for Exposed -> Infected transition.
    pub incubation_ticks: u32,
    /// Ticks required for Infected -> Biomass transition.
    pub colonization_ticks: u32,
    /// Base probability for infection spread (0.0-1.0).
    pub spread_probability: f32,
    /// Fire resistance factor (0.0-1.0), reduces fire damage.
    pub fire_resistance: f32,
    /// Water resistance factor (0.0-1.0), reduces water-based attack effectiveness.
    pub water_resistance: f32,
    /// Red color component for visual identification.
    pub color_r: f32,
    /// Green color component for visual identification.
    pub color_g: f32,
    /// Blue color component for visual identification.
    pub color_b: f32,
    /// Rate at which biomass emits spores.
    pub spore_emission_rate: f32,
    /// Human-readable name for display.
    pub display_name: &'static str,
}

impl StrainType {
    /// Returns the properties for this strain type.
    #[must_use]
    pub fn properties(&self) -> StrainProperties {
        match self {
            Self::CreepingMold => StrainProperties {
                incubation_ticks: 20,
                colonization_ticks: 30,
                spread_probability: 0.2,
                fire_resistance: 0.7,
                water_resistance: 0.3,
                color_r: 0.4,
                color_g: 0.6,
                color_b: 0.2,
                spore_emission_rate: 0.1,
                display_name: "Creeping Mold",
            },
            Self::RustBlight => StrainProperties {
                incubation_ticks: 10,
                colonization_ticks: 20,
                spread_probability: 0.4,
                fire_resistance: 0.4,
                water_resistance: 0.1,
                color_r: 0.8,
                color_g: 0.4,
                color_b: 0.1,
                spore_emission_rate: 0.3,
                display_name: "Rust Blight",
            },
            Self::SporeStorm => StrainProperties {
                incubation_ticks: 5,
                colonization_ticks: 15,
                spread_probability: 0.6,
                fire_resistance: 0.2,
                water_resistance: 0.5,
                color_r: 0.6,
                color_g: 0.3,
                color_b: 0.7,
                spore_emission_rate: 0.5,
                display_name: "Spore Storm",
            },
        }
    }
}

/// Registry for managing active infection strains.
#[derive(Debug, Clone)]
pub struct StrainRegistry {
    /// All registered strain types.
    strains: Vec<StrainType>,
    /// Currently active strains.
    active_strains: HashSet<StrainType>,
}

impl Default for StrainRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl StrainRegistry {
    /// Creates an empty strain registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            strains: Vec::new(),
            active_strains: HashSet::new(),
        }
    }

    /// Registers a new strain type.
    pub fn register(&mut self, strain: StrainType) {
        if !self.strains.contains(&strain) {
            self.strains.push(strain);
        }
    }

    /// Returns the properties for a strain type.
    #[must_use]
    pub fn get_properties(&self, strain: StrainType) -> StrainProperties {
        strain.properties()
    }

    /// Checks if a strain is currently active.
    #[must_use]
    pub fn is_active(&self, strain: StrainType) -> bool {
        self.active_strains.contains(&strain)
    }

    /// Activates a strain.
    pub fn activate(&mut self, strain: StrainType) {
        self.active_strains.insert(strain);
    }

    /// Deactivates a strain.
    pub fn deactivate(&mut self, strain: StrainType) {
        self.active_strains.remove(&strain);
    }

    /// Returns the number of currently active strains.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.active_strains.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_creeping_mold_properties() {
        let props = StrainType::CreepingMold.properties();
        assert_eq!(props.incubation_ticks, 20);
        assert_eq!(props.colonization_ticks, 30);
        assert!((props.spread_probability - 0.2).abs() < f32::EPSILON);
        assert!((props.fire_resistance - 0.7).abs() < f32::EPSILON);
        assert!((props.water_resistance - 0.3).abs() < f32::EPSILON);
        assert!((props.color_r - 0.4).abs() < f32::EPSILON);
        assert!((props.color_g - 0.6).abs() < f32::EPSILON);
        assert!((props.color_b - 0.2).abs() < f32::EPSILON);
        assert!((props.spore_emission_rate - 0.1).abs() < f32::EPSILON);
        assert_eq!(props.display_name, "Creeping Mold");
    }

    #[test]
    fn test_rust_blight_properties() {
        let props = StrainType::RustBlight.properties();
        assert_eq!(props.incubation_ticks, 10);
        assert_eq!(props.colonization_ticks, 20);
        assert!((props.spread_probability - 0.4).abs() < f32::EPSILON);
        assert!((props.fire_resistance - 0.4).abs() < f32::EPSILON);
        assert!((props.water_resistance - 0.1).abs() < f32::EPSILON);
        assert!((props.color_r - 0.8).abs() < f32::EPSILON);
        assert!((props.color_g - 0.4).abs() < f32::EPSILON);
        assert!((props.color_b - 0.1).abs() < f32::EPSILON);
        assert!((props.spore_emission_rate - 0.3).abs() < f32::EPSILON);
        assert_eq!(props.display_name, "Rust Blight");
    }

    #[test]
    fn test_spore_storm_properties() {
        let props = StrainType::SporeStorm.properties();
        assert_eq!(props.incubation_ticks, 5);
        assert_eq!(props.colonization_ticks, 15);
        assert!((props.spread_probability - 0.6).abs() < f32::EPSILON);
        assert!((props.fire_resistance - 0.2).abs() < f32::EPSILON);
        assert!((props.water_resistance - 0.5).abs() < f32::EPSILON);
        assert!((props.color_r - 0.6).abs() < f32::EPSILON);
        assert!((props.color_g - 0.3).abs() < f32::EPSILON);
        assert!((props.color_b - 0.7).abs() < f32::EPSILON);
        assert!((props.spore_emission_rate - 0.5).abs() < f32::EPSILON);
        assert_eq!(props.display_name, "Spore Storm");
    }

    #[test]
    fn test_creeping_mold_highest_fire_resistance() {
        let creeping = StrainType::CreepingMold.properties().fire_resistance;
        let rust = StrainType::RustBlight.properties().fire_resistance;
        let spore = StrainType::SporeStorm.properties().fire_resistance;

        assert!(creeping > rust);
        assert!(creeping > spore);
    }

    #[test]
    fn test_spore_storm_fastest_incubation() {
        let creeping = StrainType::CreepingMold.properties().incubation_ticks;
        let rust = StrainType::RustBlight.properties().incubation_ticks;
        let spore = StrainType::SporeStorm.properties().incubation_ticks;

        assert!(spore < creeping);
        assert!(spore < rust);
    }

    #[test]
    fn test_rust_blight_lowest_water_resistance() {
        let creeping = StrainType::CreepingMold.properties().water_resistance;
        let rust = StrainType::RustBlight.properties().water_resistance;
        let spore = StrainType::SporeStorm.properties().water_resistance;

        assert!(rust < creeping);
        assert!(rust < spore);
    }

    #[test]
    fn test_strain_type_display() {
        assert_eq!(format!("{}", StrainType::CreepingMold), "Creeping Mold");
        assert_eq!(format!("{}", StrainType::RustBlight), "Rust Blight");
        assert_eq!(format!("{}", StrainType::SporeStorm), "Spore Storm");
    }

    #[test]
    fn test_registry_tracks_active_strains() {
        let mut registry = StrainRegistry::new();

        assert!(!registry.is_active(StrainType::CreepingMold));

        registry.activate(StrainType::CreepingMold);

        assert!(registry.is_active(StrainType::CreepingMold));
        assert!(!registry.is_active(StrainType::RustBlight));
    }

    #[test]
    fn test_registry_activate_deactivate() {
        let mut registry = StrainRegistry::new();

        registry.activate(StrainType::RustBlight);
        assert!(registry.is_active(StrainType::RustBlight));
        assert_eq!(registry.active_count(), 1);

        registry.deactivate(StrainType::RustBlight);
        assert!(!registry.is_active(StrainType::RustBlight));
        assert_eq!(registry.active_count(), 0);
    }

    #[test]
    fn test_multiple_strains_active_simultaneously() {
        let mut registry = StrainRegistry::new();

        registry.activate(StrainType::CreepingMold);
        registry.activate(StrainType::RustBlight);
        registry.activate(StrainType::SporeStorm);

        assert!(registry.is_active(StrainType::CreepingMold));
        assert!(registry.is_active(StrainType::RustBlight));
        assert!(registry.is_active(StrainType::SporeStorm));
        assert_eq!(registry.active_count(), 3);
    }

    #[test]
    fn test_registry_get_properties() {
        let registry = StrainRegistry::new();

        let props = registry.get_properties(StrainType::SporeStorm);
        assert_eq!(props.display_name, "Spore Storm");
        assert_eq!(props.incubation_ticks, 5);
    }

    #[test]
    fn test_registry_starts_empty() {
        let registry = StrainRegistry::new();

        assert_eq!(registry.active_count(), 0);
        assert!(!registry.is_active(StrainType::CreepingMold));
        assert!(!registry.is_active(StrainType::RustBlight));
        assert!(!registry.is_active(StrainType::SporeStorm));
    }
}
