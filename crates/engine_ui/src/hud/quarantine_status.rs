//! Quarantine status HUD display.
//!
//! Shows containment status for the current quarantine zone.

/// Quarantine status display state.
#[derive(Debug, Clone, Default)]
pub struct QuarantineStatusDisplay {
    /// Name of the current zone.
    zone_name: String,
    /// Containment percentage (0.0 to 100.0).
    containment_percentage: f32,
}

impl QuarantineStatusDisplay {
    /// Creates a new quarantine status display.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the display with zone information.
    pub fn update(&mut self, name: String, percentage: f32) {
        self.zone_name = name;
        self.containment_percentage = percentage.clamp(0.0, 100.0);
    }

    /// Gets the status text for the current containment level.
    #[must_use]
    pub fn status_text(&self) -> String {
        let status = match self.containment_percentage {
            p if p >= 95.0 => "SECURE",
            p if p >= 75.0 => "STABLE",
            p if p >= 50.0 => "AT RISK",
            p if p >= 25.0 => "FAILING",
            _ => "BREACHED",
        };

        format!("{}: {} ({:.0}%)", self.zone_name, status, self.containment_percentage)
    }

    /// Gets the current zone name.
    #[must_use]
    pub fn zone_name(&self) -> &str {
        &self.zone_name
    }

    /// Gets the containment percentage.
    #[must_use]
    pub fn containment(&self) -> f32 {
        self.containment_percentage
    }

    /// Gets the status color based on containment level.
    #[must_use]
    pub fn get_status_color(&self) -> [f32; 3] {
        match self.containment_percentage {
            p if p >= 95.0 => [0.2, 0.8, 0.2],   // Green - secure
            p if p >= 75.0 => [0.5, 0.8, 0.2],   // Yellow-green - stable
            p if p >= 50.0 => [0.9, 0.9, 0.2],   // Yellow - at risk
            p if p >= 25.0 => [0.9, 0.5, 0.1],   // Orange - failing
            _ => [0.9, 0.1, 0.1],               // Red - breached
        }
    }

    /// Whether the zone is in critical state (below 25%).
    #[must_use]
    pub fn is_critical(&self) -> bool {
        self.containment_percentage < 25.0
    }

    /// Whether the zone is fully secure (95%+).
    #[must_use]
    pub fn is_secure(&self) -> bool {
        self.containment_percentage >= 95.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_display_defaults() {
        let display = QuarantineStatusDisplay::new();

        assert!(display.zone_name().is_empty());
        assert_eq!(display.containment(), 0.0);
    }

    #[test]
    fn test_update_zone_info() {
        let mut display = QuarantineStatusDisplay::new();
        display.update("Alpha Sector".to_string(), 75.0);

        assert_eq!(display.zone_name(), "Alpha Sector");
        assert!((display.containment() - 75.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_containment_clamped() {
        let mut display = QuarantineStatusDisplay::new();

        display.update("Test".to_string(), 150.0);
        assert!((display.containment() - 100.0).abs() < f32::EPSILON);

        display.update("Test".to_string(), -10.0);
        assert!((display.containment() - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_status_text_secure() {
        let mut display = QuarantineStatusDisplay::new();
        display.update("Zone A".to_string(), 98.0);

        let text = display.status_text();
        assert!(text.contains("SECURE"));
        assert!(text.contains("Zone A"));
    }

    #[test]
    fn test_status_text_breached() {
        let mut display = QuarantineStatusDisplay::new();
        display.update("Zone B".to_string(), 10.0);

        let text = display.status_text();
        assert!(text.contains("BREACHED"));
    }

    #[test]
    fn test_color_secure_green() {
        let mut display = QuarantineStatusDisplay::new();
        display.update("Test".to_string(), 97.0);

        let color = display.get_status_color();
        assert!(color[1] > color[0], "Green should dominate for secure");
    }

    #[test]
    fn test_color_breached_red() {
        let mut display = QuarantineStatusDisplay::new();
        display.update("Test".to_string(), 15.0);

        let color = display.get_status_color();
        assert!(color[0] > color[1], "Red should dominate for breached");
    }

    #[test]
    fn test_is_critical() {
        let mut display = QuarantineStatusDisplay::new();

        display.update("Test".to_string(), 30.0);
        assert!(!display.is_critical());

        display.update("Test".to_string(), 20.0);
        assert!(display.is_critical());
    }

    #[test]
    fn test_is_secure() {
        let mut display = QuarantineStatusDisplay::new();

        display.update("Test".to_string(), 90.0);
        assert!(!display.is_secure());

        display.update("Test".to_string(), 95.0);
        assert!(display.is_secure());
    }
}
