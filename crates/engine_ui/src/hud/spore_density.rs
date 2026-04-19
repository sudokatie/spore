//! Spore density HUD display.
//!
//! Shows current atmospheric spore concentration.

/// Spore density display state.
#[derive(Debug, Clone, Default)]
pub struct SporeDensityDisplay {
    /// Current spore density (0.0 to 1.0).
    density: f32,
}

impl SporeDensityDisplay {
    /// Creates a new spore density display.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the spore density.
    pub fn update(&mut self, density: f32) {
        self.density = density.clamp(0.0, 1.0);
    }

    /// Gets the current density value.
    #[must_use]
    pub fn get_density(&self) -> f32 {
        self.density
    }

    /// Gets the safety label for the current density.
    #[must_use]
    pub fn safety_label(&self) -> &'static str {
        match self.density {
            d if d < 0.2 => "safe",
            d if d < 0.6 => "moderate",
            _ => "dangerous",
        }
    }

    /// Gets the display color based on density.
    #[must_use]
    pub fn get_display_color(&self) -> [f32; 3] {
        match self.density {
            d if d < 0.2 => [0.2, 0.8, 0.2],   // Green - safe
            d if d < 0.6 => [0.9, 0.7, 0.2],   // Yellow/orange - moderate
            _ => [0.9, 0.2, 0.2],               // Red - dangerous
        }
    }

    /// Gets the recommended action for current density.
    #[must_use]
    pub fn recommended_action(&self) -> &'static str {
        match self.density {
            d if d < 0.2 => "Continue operations",
            d if d < 0.4 => "Consider mask usage",
            d if d < 0.6 => "Wear protective mask",
            d if d < 0.8 => "Evacuate area",
            _ => "EMERGENCY: Seek shelter immediately",
        }
    }

    /// Gets the visibility impact description.
    #[must_use]
    pub fn visibility_impact(&self) -> &'static str {
        match self.density {
            d if d < 0.1 => "Clear",
            d if d < 0.3 => "Light haze",
            d if d < 0.5 => "Moderate fog",
            d if d < 0.7 => "Heavy fog",
            _ => "Near zero visibility",
        }
    }

    /// Whether a mask is recommended.
    #[must_use]
    pub fn mask_recommended(&self) -> bool {
        self.density >= 0.3
    }

    /// Whether the area should be evacuated.
    #[must_use]
    pub fn evacuation_recommended(&self) -> bool {
        self.density >= 0.6
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_display_defaults() {
        let display = SporeDensityDisplay::new();

        assert_eq!(display.get_density(), 0.0);
    }

    #[test]
    fn test_update_density() {
        let mut display = SporeDensityDisplay::new();
        display.update(0.5);

        assert!((display.get_density() - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn test_density_clamped() {
        let mut display = SporeDensityDisplay::new();

        display.update(1.5);
        assert!((display.get_density() - 1.0).abs() < f32::EPSILON);

        display.update(-0.5);
        assert!((display.get_density() - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_safety_label_safe() {
        let mut display = SporeDensityDisplay::new();
        display.update(0.1);

        assert_eq!(display.safety_label(), "safe");
    }

    #[test]
    fn test_safety_label_moderate() {
        let mut display = SporeDensityDisplay::new();
        display.update(0.4);

        assert_eq!(display.safety_label(), "moderate");
    }

    #[test]
    fn test_safety_label_dangerous() {
        let mut display = SporeDensityDisplay::new();
        display.update(0.8);

        assert_eq!(display.safety_label(), "dangerous");
    }

    #[test]
    fn test_color_safe_green() {
        let mut display = SporeDensityDisplay::new();
        display.update(0.1);

        let color = display.get_display_color();
        assert!(color[1] > color[0], "Green should dominate for safe");
    }

    #[test]
    fn test_color_dangerous_red() {
        let mut display = SporeDensityDisplay::new();
        display.update(0.8);

        let color = display.get_display_color();
        assert!(color[0] > color[1], "Red should dominate for dangerous");
    }

    #[test]
    fn test_mask_recommendation() {
        let mut display = SporeDensityDisplay::new();

        display.update(0.2);
        assert!(!display.mask_recommended());

        display.update(0.35);
        assert!(display.mask_recommended());
    }

    #[test]
    fn test_evacuation_recommendation() {
        let mut display = SporeDensityDisplay::new();

        display.update(0.5);
        assert!(!display.evacuation_recommended());

        display.update(0.7);
        assert!(display.evacuation_recommended());
    }

    #[test]
    fn test_visibility_impact() {
        let mut display = SporeDensityDisplay::new();

        display.update(0.05);
        assert_eq!(display.visibility_impact(), "Clear");

        display.update(0.8);
        assert_eq!(display.visibility_impact(), "Near zero visibility");
    }

    #[test]
    fn test_recommended_actions() {
        let mut display = SporeDensityDisplay::new();

        display.update(0.1);
        assert!(display.recommended_action().contains("Continue"));

        display.update(0.9);
        assert!(display.recommended_action().contains("EMERGENCY"));
    }
}
