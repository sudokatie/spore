//! Strain indicator HUD display.
//!
//! Shows active infection strains in the area.

use engine_physics::infection::StrainType;

/// Strain indicator display state.
#[derive(Debug, Clone, Default)]
pub struct StrainIndicatorDisplay {
    /// Currently active strains in the area.
    active_strains: Vec<StrainType>,
}

impl StrainIndicatorDisplay {
    /// Creates a new strain indicator display.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the display with active strains.
    pub fn update(&mut self, strains: Vec<StrainType>) {
        self.active_strains = strains;
    }

    /// Gets the dominant strain (most dangerous/prevalent).
    ///
    /// Priority: SporeStorm > RustBlight > CreepingMold
    #[must_use]
    pub fn dominant_strain(&self) -> Option<StrainType> {
        if self.active_strains.contains(&StrainType::SporeStorm) {
            Some(StrainType::SporeStorm)
        } else if self.active_strains.contains(&StrainType::RustBlight) {
            Some(StrainType::RustBlight)
        } else if self.active_strains.contains(&StrainType::CreepingMold) {
            Some(StrainType::CreepingMold)
        } else {
            None
        }
    }

    /// Gets all active strains.
    #[must_use]
    pub fn get_strains(&self) -> &[StrainType] {
        &self.active_strains
    }

    /// Gets the number of active strains.
    #[must_use]
    pub fn strain_count(&self) -> usize {
        self.active_strains.len()
    }

    /// Whether multiple strains are active (compound infection).
    #[must_use]
    pub fn is_compound_infection(&self) -> bool {
        self.active_strains.len() > 1
    }

    /// Gets the display color for a strain.
    #[must_use]
    pub fn get_strain_color(strain: StrainType) -> [f32; 3] {
        match strain {
            StrainType::CreepingMold => [0.4, 0.6, 0.2],
            StrainType::RustBlight => [0.8, 0.4, 0.1],
            StrainType::SporeStorm => [0.6, 0.3, 0.7],
        }
    }

    /// Gets the warning label for the current strain situation.
    #[must_use]
    pub fn get_warning_label(&self) -> &'static str {
        match self.active_strains.len() {
            0 => "CLEAR",
            1 => "SINGLE STRAIN",
            2 => "DUAL INFECTION",
            _ => "COMPOUND OUTBREAK",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_display_empty() {
        let display = StrainIndicatorDisplay::new();

        assert_eq!(display.strain_count(), 0);
        assert!(display.dominant_strain().is_none());
    }

    #[test]
    fn test_update_strains() {
        let mut display = StrainIndicatorDisplay::new();
        display.update(vec![StrainType::CreepingMold, StrainType::RustBlight]);

        assert_eq!(display.strain_count(), 2);
    }

    #[test]
    fn test_dominant_priority_spore_storm() {
        let mut display = StrainIndicatorDisplay::new();
        display.update(vec![
            StrainType::CreepingMold,
            StrainType::SporeStorm,
            StrainType::RustBlight,
        ]);

        assert_eq!(display.dominant_strain(), Some(StrainType::SporeStorm));
    }

    #[test]
    fn test_dominant_priority_rust_blight() {
        let mut display = StrainIndicatorDisplay::new();
        display.update(vec![StrainType::CreepingMold, StrainType::RustBlight]);

        assert_eq!(display.dominant_strain(), Some(StrainType::RustBlight));
    }

    #[test]
    fn test_dominant_creeping_mold_alone() {
        let mut display = StrainIndicatorDisplay::new();
        display.update(vec![StrainType::CreepingMold]);

        assert_eq!(display.dominant_strain(), Some(StrainType::CreepingMold));
    }

    #[test]
    fn test_compound_infection() {
        let mut display = StrainIndicatorDisplay::new();

        display.update(vec![StrainType::CreepingMold]);
        assert!(!display.is_compound_infection());

        display.update(vec![StrainType::CreepingMold, StrainType::RustBlight]);
        assert!(display.is_compound_infection());
    }

    #[test]
    fn test_strain_colors_distinct() {
        let mold = StrainIndicatorDisplay::get_strain_color(StrainType::CreepingMold);
        let rust = StrainIndicatorDisplay::get_strain_color(StrainType::RustBlight);
        let spore = StrainIndicatorDisplay::get_strain_color(StrainType::SporeStorm);

        assert_ne!(mold, rust);
        assert_ne!(rust, spore);
    }

    #[test]
    fn test_warning_labels() {
        let mut display = StrainIndicatorDisplay::new();

        display.update(vec![]);
        assert_eq!(display.get_warning_label(), "CLEAR");

        display.update(vec![StrainType::CreepingMold]);
        assert_eq!(display.get_warning_label(), "SINGLE STRAIN");

        display.update(vec![StrainType::CreepingMold, StrainType::RustBlight]);
        assert_eq!(display.get_warning_label(), "DUAL INFECTION");

        display.update(vec![
            StrainType::CreepingMold,
            StrainType::RustBlight,
            StrainType::SporeStorm,
        ]);
        assert_eq!(display.get_warning_label(), "COMPOUND OUTBREAK");
    }

    #[test]
    fn test_get_strains_returns_all() {
        let mut display = StrainIndicatorDisplay::new();
        display.update(vec![StrainType::RustBlight, StrainType::SporeStorm]);

        let strains = display.get_strains();
        assert_eq!(strains.len(), 2);
        assert!(strains.contains(&StrainType::RustBlight));
        assert!(strains.contains(&StrainType::SporeStorm));
    }
}
