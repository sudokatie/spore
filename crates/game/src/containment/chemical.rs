//! Chemical treatment system for the Spore game.
//!
//! Provides fungicide types, resistance tracking, and
//! chemical application methods for combating infection.

use std::collections::HashMap;
use std::fmt;

use serde::{Deserialize, Serialize};

/// Types of fungicide available for treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FungicideType {
    /// General purpose fungicide effective against all strains.
    BroadSpectrum,
    /// Specialized for creeping fungus.
    AntiCreeping,
    /// Specialized for rust fungus.
    AntiRust,
    /// Specialized for spore storm fungus.
    AntiSpore,
}

impl fmt::Display for FungicideType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

impl FungicideType {
    /// Returns the effectiveness values for this fungicide type.
    #[must_use]
    pub fn effectiveness(&self) -> FungicideEffectiveness {
        match self {
            Self::BroadSpectrum => FungicideEffectiveness {
                fungicide: *self,
                effectiveness_against_creeping: 0.5,
                effectiveness_against_rust: 0.5,
                effectiveness_against_spore_storm: 0.5,
            },
            Self::AntiCreeping => FungicideEffectiveness {
                fungicide: *self,
                effectiveness_against_creeping: 0.9,
                effectiveness_against_rust: 0.1,
                effectiveness_against_spore_storm: 0.1,
            },
            Self::AntiRust => FungicideEffectiveness {
                fungicide: *self,
                effectiveness_against_creeping: 0.1,
                effectiveness_against_rust: 0.9,
                effectiveness_against_spore_storm: 0.1,
            },
            Self::AntiSpore => FungicideEffectiveness {
                fungicide: *self,
                effectiveness_against_creeping: 0.1,
                effectiveness_against_rust: 0.1,
                effectiveness_against_spore_storm: 0.9,
            },
        }
    }

    /// Returns the crafting cost for this fungicide type.
    #[must_use]
    pub fn cost(&self) -> u32 {
        match self {
            Self::BroadSpectrum => 5,
            Self::AntiCreeping | Self::AntiRust | Self::AntiSpore => 8,
        }
    }

    /// Returns the human-readable display name.
    #[must_use]
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::BroadSpectrum => "Broad Spectrum",
            Self::AntiCreeping => "Anti-Creeping",
            Self::AntiRust => "Anti-Rust",
            Self::AntiSpore => "Anti-Spore",
        }
    }
}

/// Effectiveness values for a fungicide against different strains.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FungicideEffectiveness {
    /// The fungicide type these values apply to.
    pub fungicide: FungicideType,
    /// Effectiveness against creeping fungus (0.0-1.0).
    pub effectiveness_against_creeping: f32,
    /// Effectiveness against rust fungus (0.0-1.0).
    pub effectiveness_against_rust: f32,
    /// Effectiveness against spore storm fungus (0.0-1.0).
    pub effectiveness_against_spore_storm: f32,
}

/// Tracks fungicide usage and calculates resistance buildup.
#[derive(Debug, Clone)]
pub struct ResistanceTracker {
    /// Number of times each fungicide has been used.
    usage_counts: HashMap<FungicideType, u32>,
    /// Minimum effectiveness after maximum resistance.
    effectiveness_floor: f32,
}

impl ResistanceTracker {
    /// Creates a new resistance tracker with default floor of 0.1.
    #[must_use]
    pub fn new() -> Self {
        Self {
            usage_counts: HashMap::new(),
            effectiveness_floor: 0.1,
        }
    }

    /// Records a usage of the specified fungicide.
    pub fn record_usage(&mut self, fungicide: FungicideType) {
        *self.usage_counts.entry(fungicide).or_insert(0) += 1;
    }

    /// Gets the current effectiveness multiplier for a fungicide.
    ///
    /// Starts at 1.0 and decreases by 0.05 per use, down to the floor.
    #[must_use]
    pub fn get_effectiveness(&self, fungicide: FungicideType) -> f32 {
        let usage = self.usage_counts.get(&fungicide).copied().unwrap_or(0);
        let reduction = usage as f32 * 0.05;
        (1.0 - reduction).max(self.effectiveness_floor)
    }

    /// Resets all tracking data.
    pub fn reset(&mut self) {
        self.usage_counts.clear();
    }
}

impl Default for ResistanceTracker {
    fn default() -> Self {
        Self::new()
    }
}

/// Method of applying chemical treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChemicalApplication {
    /// Direct spray application with small radius.
    Spray,
    /// Grenade-based application with medium radius.
    Grenade,
    /// Aerial application with large radius.
    Aerial,
}

/// A chemical treatment combining fungicide and application method.
#[derive(Debug, Clone)]
pub struct ChemicalTreatment {
    /// The type of fungicide used.
    pub fungicide: FungicideType,
    /// The method of application.
    pub application: ChemicalApplication,
    /// Radius of effect in world units.
    pub radius: f32,
    /// Duration the treatment remains effective in seconds.
    pub duration: f32,
}

impl ChemicalTreatment {
    /// Creates a new chemical treatment with the given fungicide and application method.
    #[must_use]
    pub fn new(fungicide: FungicideType, application: ChemicalApplication) -> Self {
        let radius = match application {
            ChemicalApplication::Spray => 1.0,
            ChemicalApplication::Grenade => 5.0,
            ChemicalApplication::Aerial => 15.0,
        };

        Self {
            fungicide,
            application,
            radius,
            duration: 30.0,
        }
    }

    /// Applies the treatment and returns actual effectiveness after resistance.
    ///
    /// Uses the base effectiveness of the fungicide multiplied by the
    /// resistance tracker's effectiveness modifier.
    #[must_use]
    pub fn apply(&self, resistance: &ResistanceTracker) -> f32 {
        let base = self.fungicide.effectiveness();
        let modifier = resistance.get_effectiveness(self.fungicide);

        // Return average effectiveness across all strains, modified by resistance
        let avg_base = (base.effectiveness_against_creeping
            + base.effectiveness_against_rust
            + base.effectiveness_against_spore_storm)
            / 3.0;

        avg_base * modifier
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_each_fungicide_type_has_correct_effectiveness_values() {
        let broad = FungicideType::BroadSpectrum.effectiveness();
        assert!((broad.effectiveness_against_creeping - 0.5).abs() < f32::EPSILON);
        assert!((broad.effectiveness_against_rust - 0.5).abs() < f32::EPSILON);
        assert!((broad.effectiveness_against_spore_storm - 0.5).abs() < f32::EPSILON);

        let creeping = FungicideType::AntiCreeping.effectiveness();
        assert!((creeping.effectiveness_against_creeping - 0.9).abs() < f32::EPSILON);
        assert!((creeping.effectiveness_against_rust - 0.1).abs() < f32::EPSILON);
        assert!((creeping.effectiveness_against_spore_storm - 0.1).abs() < f32::EPSILON);

        let rust = FungicideType::AntiRust.effectiveness();
        assert!((rust.effectiveness_against_creeping - 0.1).abs() < f32::EPSILON);
        assert!((rust.effectiveness_against_rust - 0.9).abs() < f32::EPSILON);
        assert!((rust.effectiveness_against_spore_storm - 0.1).abs() < f32::EPSILON);

        let spore = FungicideType::AntiSpore.effectiveness();
        assert!((spore.effectiveness_against_creeping - 0.1).abs() < f32::EPSILON);
        assert!((spore.effectiveness_against_rust - 0.1).abs() < f32::EPSILON);
        assert!((spore.effectiveness_against_spore_storm - 0.9).abs() < f32::EPSILON);
    }

    #[test]
    fn test_broad_spectrum_equally_effective_against_all_strains() {
        let eff = FungicideType::BroadSpectrum.effectiveness();

        assert!((eff.effectiveness_against_creeping - eff.effectiveness_against_rust).abs() < f32::EPSILON);
        assert!((eff.effectiveness_against_rust - eff.effectiveness_against_spore_storm).abs() < f32::EPSILON);
    }

    #[test]
    fn test_specific_fungicides_more_effective_than_broad() {
        let broad = FungicideType::BroadSpectrum.effectiveness();
        let creeping = FungicideType::AntiCreeping.effectiveness();
        let rust = FungicideType::AntiRust.effectiveness();
        let spore = FungicideType::AntiSpore.effectiveness();

        assert!(creeping.effectiveness_against_creeping > broad.effectiveness_against_creeping);
        assert!(rust.effectiveness_against_rust > broad.effectiveness_against_rust);
        assert!(spore.effectiveness_against_spore_storm > broad.effectiveness_against_spore_storm);
    }

    #[test]
    fn test_wrong_strain_fungicide_has_low_effectiveness() {
        let creeping = FungicideType::AntiCreeping.effectiveness();

        // AntiCreeping should be weak against rust and spore
        assert!(creeping.effectiveness_against_rust < 0.5);
        assert!(creeping.effectiveness_against_spore_storm < 0.5);

        let rust = FungicideType::AntiRust.effectiveness();

        // AntiRust should be weak against creeping and spore
        assert!(rust.effectiveness_against_creeping < 0.5);
        assert!(rust.effectiveness_against_spore_storm < 0.5);
    }

    #[test]
    fn test_resistance_builds_with_repeated_use() {
        let mut tracker = ResistanceTracker::new();

        let initial = tracker.get_effectiveness(FungicideType::BroadSpectrum);
        assert!((initial - 1.0).abs() < f32::EPSILON);

        tracker.record_usage(FungicideType::BroadSpectrum);
        let after_one = tracker.get_effectiveness(FungicideType::BroadSpectrum);
        assert!((after_one - 0.95).abs() < f32::EPSILON);

        tracker.record_usage(FungicideType::BroadSpectrum);
        let after_two = tracker.get_effectiveness(FungicideType::BroadSpectrum);
        assert!((after_two - 0.90).abs() < f32::EPSILON);
    }

    #[test]
    fn test_effectiveness_never_drops_below_floor() {
        let mut tracker = ResistanceTracker::new();

        // Use 100 times - should hit the floor
        for _ in 0..100 {
            tracker.record_usage(FungicideType::AntiCreeping);
        }

        let eff = tracker.get_effectiveness(FungicideType::AntiCreeping);
        assert!((eff - 0.1).abs() < f32::EPSILON);
    }

    #[test]
    fn test_resistance_tracker_reset_clears_history() {
        let mut tracker = ResistanceTracker::new();

        for _ in 0..10 {
            tracker.record_usage(FungicideType::BroadSpectrum);
        }

        let before_reset = tracker.get_effectiveness(FungicideType::BroadSpectrum);
        assert!(before_reset < 1.0);

        tracker.reset();

        let after_reset = tracker.get_effectiveness(FungicideType::BroadSpectrum);
        assert!((after_reset - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_chemical_application_determines_radius() {
        let spray = ChemicalTreatment::new(FungicideType::BroadSpectrum, ChemicalApplication::Spray);
        assert!((spray.radius - 1.0).abs() < f32::EPSILON);

        let grenade = ChemicalTreatment::new(FungicideType::BroadSpectrum, ChemicalApplication::Grenade);
        assert!((grenade.radius - 5.0).abs() < f32::EPSILON);

        let aerial = ChemicalTreatment::new(FungicideType::BroadSpectrum, ChemicalApplication::Aerial);
        assert!((aerial.radius - 15.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_apply_considers_resistance() {
        let mut tracker = ResistanceTracker::new();
        let treatment = ChemicalTreatment::new(FungicideType::BroadSpectrum, ChemicalApplication::Spray);

        let initial_eff = treatment.apply(&tracker);

        // Use the fungicide several times
        for _ in 0..5 {
            tracker.record_usage(FungicideType::BroadSpectrum);
        }

        let reduced_eff = treatment.apply(&tracker);

        assert!(reduced_eff < initial_eff);
    }

    #[test]
    fn test_display_formats_correctly() {
        assert_eq!(FungicideType::BroadSpectrum.to_string(), "Broad Spectrum");
        assert_eq!(FungicideType::AntiCreeping.to_string(), "Anti-Creeping");
        assert_eq!(FungicideType::AntiRust.to_string(), "Anti-Rust");
        assert_eq!(FungicideType::AntiSpore.to_string(), "Anti-Spore");

        assert_eq!(FungicideType::BroadSpectrum.display_name(), "Broad Spectrum");
    }
}
