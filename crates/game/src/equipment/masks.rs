//! Spore mask protection system for the Spore game.
//!
//! Defines protective masks that reduce spore exposure, with varying
//! effectiveness and durability based on tier.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Tiers of spore protection masks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SporeMaskTier {
    /// Basic cloth mask with charcoal filter.
    Basic,
    /// Standard mask with sulfur-based filtration.
    Standard,
    /// Military-grade mask with replaceable cartridge.
    Military,
    /// Hazmat-level protection with bio-filter.
    Hazard,
}

impl fmt::Display for SporeMaskTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Basic => write!(f, "Basic"),
            Self::Standard => write!(f, "Standard"),
            Self::Military => write!(f, "Military"),
            Self::Hazard => write!(f, "Hazard"),
        }
    }
}

impl SporeMaskTier {
    /// Get the filter percentage for this tier (0.0-1.0).
    #[must_use]
    pub fn filter_percentage(&self) -> f32 {
        match self {
            Self::Basic => 0.50,
            Self::Standard => 0.75,
            Self::Military => 0.90,
            Self::Hazard => 0.95,
        }
    }

    /// Get the crafting components required for this tier.
    #[must_use]
    pub fn crafting_components(&self) -> Vec<&'static str> {
        match self {
            Self::Basic => vec!["cloth", "charcoal"],
            Self::Standard => vec!["cloth", "sulfur"],
            Self::Military => vec!["metal", "filter_cartridge"],
            Self::Hazard => vec!["alloy", "bio_filter"],
        }
    }
}

/// A protective mask that filters spore exposure.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SporeMask {
    /// The tier of this mask.
    pub tier: SporeMaskTier,
    /// Filter percentage when undamaged (0.0-1.0).
    filter_percentage: f32,
    /// Current durability (0.0-100.0).
    durability: f32,
    /// Maximum durability.
    max_durability: f32,
}

impl SporeMask {
    /// Create a new mask of the specified tier.
    #[must_use]
    pub fn new(tier: SporeMaskTier) -> Self {
        Self {
            tier,
            filter_percentage: tier.filter_percentage(),
            durability: 100.0,
            max_durability: 100.0,
        }
    }

    /// Check if the mask is broken (durability <= 0).
    #[must_use]
    pub fn is_broken(&self) -> bool {
        self.durability <= 0.0
    }

    /// Get the effective filter percentage.
    ///
    /// Returns 0.0 if the mask is broken, otherwise returns the filter percentage.
    #[must_use]
    pub fn effective_filter(&self) -> f32 {
        if self.is_broken() {
            0.0
        } else {
            self.filter_percentage
        }
    }

    /// Degrade the mask based on spore exposure over time.
    ///
    /// Formula: durability -= 0.1 * exposure * dt
    pub fn degrade(&mut self, exposure: f32, dt: f32) {
        self.durability = (self.durability - 0.1 * exposure * dt).max(0.0);
    }

    /// Repair the mask by the specified amount.
    ///
    /// Durability is capped at max_durability.
    pub fn repair(&mut self, amount: f32) {
        self.durability = (self.durability + amount).min(self.max_durability);
    }

    /// Get the crafting components required for this mask.
    #[must_use]
    pub fn crafting_components(&self) -> Vec<&'static str> {
        self.tier.crafting_components()
    }

    /// Get current durability.
    #[must_use]
    pub fn durability(&self) -> f32 {
        self.durability
    }

    /// Get maximum durability.
    #[must_use]
    pub fn max_durability(&self) -> f32 {
        self.max_durability
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_tier_filter_percentage() {
        let mask = SporeMask::new(SporeMaskTier::Basic);
        assert_eq!(mask.effective_filter(), 0.50);
    }

    #[test]
    fn test_standard_tier_filter_percentage() {
        let mask = SporeMask::new(SporeMaskTier::Standard);
        assert_eq!(mask.effective_filter(), 0.75);
    }

    #[test]
    fn test_military_tier_filter_percentage() {
        let mask = SporeMask::new(SporeMaskTier::Military);
        assert_eq!(mask.effective_filter(), 0.90);
    }

    #[test]
    fn test_hazard_tier_filter_percentage() {
        let mask = SporeMask::new(SporeMaskTier::Hazard);
        assert_eq!(mask.effective_filter(), 0.95);
    }

    #[test]
    fn test_broken_mask_no_protection() {
        let mut mask = SporeMask::new(SporeMaskTier::Military);
        mask.degrade(10000.0, 1.0);
        assert!(mask.is_broken());
        assert_eq!(mask.effective_filter(), 0.0);
    }

    #[test]
    fn test_degrade_reduces_durability() {
        let mut mask = SporeMask::new(SporeMaskTier::Standard);
        let initial = mask.durability();
        mask.degrade(50.0, 2.0);
        assert!(mask.durability() < initial);
        assert_eq!(mask.durability(), 100.0 - 0.1 * 50.0 * 2.0);
    }

    #[test]
    fn test_repair_restores_durability() {
        let mut mask = SporeMask::new(SporeMaskTier::Basic);
        mask.degrade(100.0, 5.0);
        let damaged = mask.durability();
        mask.repair(25.0);
        assert!(mask.durability() > damaged);
        assert_eq!(mask.durability(), damaged + 25.0);
    }

    #[test]
    fn test_crafting_components_correct() {
        assert_eq!(
            SporeMask::new(SporeMaskTier::Basic).crafting_components(),
            vec!["cloth", "charcoal"]
        );
        assert_eq!(
            SporeMask::new(SporeMaskTier::Standard).crafting_components(),
            vec!["cloth", "sulfur"]
        );
        assert_eq!(
            SporeMask::new(SporeMaskTier::Military).crafting_components(),
            vec!["metal", "filter_cartridge"]
        );
        assert_eq!(
            SporeMask::new(SporeMaskTier::Hazard).crafting_components(),
            vec!["alloy", "bio_filter"]
        );
    }

    #[test]
    fn test_basic_tier_lowest_filter() {
        let basic = SporeMaskTier::Basic.filter_percentage();
        let standard = SporeMaskTier::Standard.filter_percentage();
        let military = SporeMaskTier::Military.filter_percentage();
        let hazard = SporeMaskTier::Hazard.filter_percentage();

        assert!(basic < standard);
        assert!(basic < military);
        assert!(basic < hazard);
    }

    #[test]
    fn test_hazard_tier_highest_filter() {
        let basic = SporeMaskTier::Basic.filter_percentage();
        let standard = SporeMaskTier::Standard.filter_percentage();
        let military = SporeMaskTier::Military.filter_percentage();
        let hazard = SporeMaskTier::Hazard.filter_percentage();

        assert!(hazard > basic);
        assert!(hazard > standard);
        assert!(hazard > military);
    }
}
