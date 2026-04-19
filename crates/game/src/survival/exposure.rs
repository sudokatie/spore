//! Spore exposure health system.
//!
//! Tracks player exposure to fungal spores, mask protection,
//! and resulting health effects.

use serde::{Deserialize, Serialize};

/// Default recovery rate in fresh air (per second).
pub const DEFAULT_RECOVERY_RATE: f32 = 0.5;

/// Default exposure rate near biomass (per second).
pub const DEFAULT_EXPOSURE_RATE: f32 = 2.0;

/// Mask durability degradation rate when exposed (per second).
pub const MASK_DEGRADATION_RATE: f32 = 0.1;

/// Maximum mask filter effectiveness (95% block rate).
pub const MAX_MASK_FILTER: f32 = 0.95;

/// Decontamination mask durability restore amount.
pub const DECONTAMINATION_DURABILITY_RESTORE: f32 = 50.0;

/// Exposure effect thresholds.
pub const THRESHOLD_COUGHING: f32 = 30.0;
pub const THRESHOLD_HALLUCINATIONS: f32 = 60.0;
pub const THRESHOLD_CRITICAL: f32 = 90.0;
pub const THRESHOLD_DEATH: f32 = 100.0;

/// Effects caused by spore exposure levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExposureEffect {
    /// No significant effect (0-30).
    None,
    /// Coughing, minor impairment (30-60).
    Coughing,
    /// Visual hallucinations, major impairment (60-90).
    Hallucinations,
    /// Critical condition, severe impairment (90-100).
    Critical,
    /// Fatal exposure level (>=100).
    Death,
}

/// Spore exposure tracking for players.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SporeExposure {
    /// Current exposure level (0.0-100.0).
    level: f32,
    /// Mask filter effectiveness (0.0-0.95, percentage blocked).
    mask_filter: f32,
    /// Mask durability (0.0-100.0, degrades with exposure).
    mask_durability: f32,
    /// Recovery rate in fresh air (per second).
    recovery_rate: f32,
    /// Exposure rate near biomass (per second).
    exposure_rate: f32,
}

impl SporeExposure {
    /// Create a new spore exposure tracker with default values.
    #[must_use]
    pub fn new() -> Self {
        Self {
            level: 0.0,
            mask_filter: 0.0,
            mask_durability: 0.0,
            recovery_rate: DEFAULT_RECOVERY_RATE,
            exposure_rate: DEFAULT_EXPOSURE_RATE,
        }
    }

    /// Get current exposure level.
    #[must_use]
    pub fn level(&self) -> f32 {
        self.level
    }

    /// Get mask filter effectiveness.
    #[must_use]
    pub fn mask_filter(&self) -> f32 {
        self.mask_filter
    }

    /// Get mask durability.
    #[must_use]
    pub fn mask_durability(&self) -> f32 {
        self.mask_durability
    }

    /// Get recovery rate.
    #[must_use]
    pub fn recovery_rate(&self) -> f32 {
        self.recovery_rate
    }

    /// Get exposure rate.
    #[must_use]
    pub fn exposure_rate(&self) -> f32 {
        self.exposure_rate
    }

    /// Update exposure state each frame.
    ///
    /// Call every frame with environmental conditions.
    /// Returns the current exposure effect.
    pub fn update(&mut self, dt: f32, nearby_biomass: bool, spore_density: f32) -> ExposureEffect {
        // Check for broken mask at start of update
        if self.mask_durability <= 0.0 {
            self.mask_filter = 0.0;
        }

        if nearby_biomass || spore_density > 0.0 {
            // Increase exposure based on density and mask protection
            let effective_exposure = self.exposure_rate * spore_density * (1.0 - self.mask_filter) * dt;
            self.level = (self.level + effective_exposure).min(THRESHOLD_DEATH);

            // Degrade mask durability when exposed
            if self.level > 0.0 && self.mask_durability > 0.0 {
                self.mask_durability = (self.mask_durability - MASK_DEGRADATION_RATE * dt).max(0.0);

                // Broken mask provides no protection
                if self.mask_durability <= 0.0 {
                    self.mask_filter = 0.0;
                }
            }
        } else {
            // Recover in fresh air
            self.level = (self.level - self.recovery_rate * dt).max(0.0);
        }

        self.current_effect()
    }

    /// Apply decontamination treatment.
    ///
    /// Resets exposure level to 0 and restores mask durability by 50.
    pub fn apply_decontamination(&mut self) {
        self.level = 0.0;
        self.mask_durability = (self.mask_durability + DECONTAMINATION_DURABILITY_RESTORE).min(100.0);
    }

    /// Apply medication to reduce exposure.
    ///
    /// Reduces exposure level by the boost amount.
    pub fn apply_medication(&mut self, boost: f32) {
        if boost > 0.0 {
            self.level = (self.level - boost).max(0.0);
        }
    }

    /// Equip a new mask with specified filter effectiveness.
    ///
    /// Sets mask filter (clamped to 0.0-0.95) and restores durability to 100.
    pub fn equip_mask(&mut self, filter: f32) {
        self.mask_filter = filter.clamp(0.0, MAX_MASK_FILTER);
        self.mask_durability = 100.0;
    }

    /// Get the current exposure effect based on level.
    #[must_use]
    pub fn current_effect(&self) -> ExposureEffect {
        if self.level >= THRESHOLD_DEATH {
            ExposureEffect::Death
        } else if self.level >= THRESHOLD_CRITICAL {
            ExposureEffect::Critical
        } else if self.level >= THRESHOLD_HALLUCINATIONS {
            ExposureEffect::Hallucinations
        } else if self.level >= THRESHOLD_COUGHING {
            ExposureEffect::Coughing
        } else {
            ExposureEffect::None
        }
    }

    /// Get stamina modifier based on current effect.
    ///
    /// Returns a multiplier for stamina/movement speed.
    #[must_use]
    pub fn stamina_modifier(&self) -> f32 {
        match self.current_effect() {
            ExposureEffect::None => 1.0,
            ExposureEffect::Coughing => 0.8,
            ExposureEffect::Hallucinations => 0.5,
            ExposureEffect::Critical => 0.2,
            ExposureEffect::Death => 0.0,
        }
    }

    /// Get visibility modifier based on current effect.
    ///
    /// Returns a multiplier for view distance/clarity.
    #[must_use]
    pub fn visibility_modifier(&self) -> f32 {
        match self.current_effect() {
            ExposureEffect::None => 1.0,
            ExposureEffect::Coughing => 0.9,
            ExposureEffect::Hallucinations => 0.6,
            ExposureEffect::Critical => 0.3,
            ExposureEffect::Death => 0.0,
        }
    }
}

impl Default for SporeExposure {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exposure_starts_at_zero() {
        let exposure = SporeExposure::new();
        assert_eq!(exposure.level(), 0.0);
        assert_eq!(exposure.current_effect(), ExposureEffect::None);
    }

    #[test]
    fn test_exposure_increases_near_biomass() {
        let mut exposure = SporeExposure::new();
        let initial = exposure.level();

        exposure.update(1.0, true, 1.0);
        assert!(exposure.level() > initial, "Exposure should increase near biomass");
    }

    #[test]
    fn test_exposure_increases_with_spore_density() {
        let mut exposure1 = SporeExposure::new();
        let mut exposure2 = SporeExposure::new();

        // Low density
        exposure1.update(1.0, false, 0.5);
        // High density
        exposure2.update(1.0, false, 2.0);

        assert!(
            exposure2.level() > exposure1.level(),
            "Higher density should cause more exposure"
        );
    }

    #[test]
    fn test_threshold_effects_trigger_correctly() {
        let mut exposure = SporeExposure::new();

        // Below coughing
        exposure.level = 25.0;
        assert_eq!(exposure.current_effect(), ExposureEffect::None);

        // Coughing threshold
        exposure.level = 30.0;
        assert_eq!(exposure.current_effect(), ExposureEffect::Coughing);

        // Hallucinations threshold
        exposure.level = 60.0;
        assert_eq!(exposure.current_effect(), ExposureEffect::Hallucinations);

        // Critical threshold
        exposure.level = 90.0;
        assert_eq!(exposure.current_effect(), ExposureEffect::Critical);

        // Death threshold
        exposure.level = 100.0;
        assert_eq!(exposure.current_effect(), ExposureEffect::Death);
    }

    #[test]
    fn test_recovery_in_fresh_air() {
        let mut exposure = SporeExposure::new();
        exposure.level = 50.0;

        // Update in fresh air (no biomass, no spores)
        exposure.update(1.0, false, 0.0);

        assert!(
            exposure.level() < 50.0,
            "Exposure should decrease in fresh air"
        );
    }

    #[test]
    fn test_decontamination_resets_exposure() {
        let mut exposure = SporeExposure::new();
        exposure.level = 75.0;
        exposure.mask_durability = 25.0;

        exposure.apply_decontamination();

        assert_eq!(exposure.level(), 0.0, "Exposure should reset to 0");
        assert_eq!(
            exposure.mask_durability(),
            75.0,
            "Mask durability should increase by 50"
        );
    }

    #[test]
    fn test_medication_reduces_exposure() {
        let mut exposure = SporeExposure::new();
        exposure.level = 50.0;

        exposure.apply_medication(20.0);

        assert_eq!(exposure.level(), 30.0, "Medication should reduce exposure");

        // Test clamping at 0
        exposure.apply_medication(100.0);
        assert_eq!(exposure.level(), 0.0, "Exposure should not go below 0");
    }

    #[test]
    fn test_mask_reduces_exposure_rate() {
        let mut exposure_no_mask = SporeExposure::new();
        let mut exposure_with_mask = SporeExposure::new();

        exposure_with_mask.equip_mask(0.8); // 80% filter

        // Both exposed to same conditions
        exposure_no_mask.update(1.0, true, 1.0);
        exposure_with_mask.update(1.0, true, 1.0);

        assert!(
            exposure_with_mask.level() < exposure_no_mask.level(),
            "Mask should reduce exposure rate"
        );
    }

    #[test]
    fn test_broken_mask_provides_no_protection() {
        let mut exposure = SporeExposure::new();
        exposure.equip_mask(0.9);
        exposure.mask_durability = 0.0;

        // Manually trigger mask break check
        exposure.update(0.01, true, 1.0);

        assert_eq!(
            exposure.mask_filter(),
            0.0,
            "Broken mask should have 0 filter"
        );

        // Now test that a broken mask provides no protection
        let mut exposure_broken = SporeExposure::new();
        exposure_broken.mask_filter = 0.0;
        exposure_broken.mask_durability = 0.0;

        let mut exposure_none = SporeExposure::new();

        exposure_broken.update(1.0, true, 1.0);
        exposure_none.update(1.0, true, 1.0);

        assert!(
            (exposure_broken.level() - exposure_none.level()).abs() < f32::EPSILON,
            "Broken mask should provide no protection"
        );
    }

    #[test]
    fn test_stamina_and_visibility_modifiers() {
        let mut exposure = SporeExposure::new();

        // None
        exposure.level = 0.0;
        assert!((exposure.stamina_modifier() - 1.0).abs() < f32::EPSILON);
        assert!((exposure.visibility_modifier() - 1.0).abs() < f32::EPSILON);

        // Coughing
        exposure.level = 30.0;
        assert!((exposure.stamina_modifier() - 0.8).abs() < f32::EPSILON);
        assert!((exposure.visibility_modifier() - 0.9).abs() < f32::EPSILON);

        // Hallucinations
        exposure.level = 60.0;
        assert!((exposure.stamina_modifier() - 0.5).abs() < f32::EPSILON);
        assert!((exposure.visibility_modifier() - 0.6).abs() < f32::EPSILON);

        // Critical
        exposure.level = 90.0;
        assert!((exposure.stamina_modifier() - 0.2).abs() < f32::EPSILON);
        assert!((exposure.visibility_modifier() - 0.3).abs() < f32::EPSILON);
    }
}
