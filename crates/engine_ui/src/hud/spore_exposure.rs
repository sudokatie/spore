//! Spore exposure HUD display.
//!
//! Shows the player's current spore exposure level with visual warnings.

/// Exposure effect severity levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum ExposureEffect {
    /// No effects.
    #[default]
    None = 0,
    /// Light coughing, minor vision disruption.
    Coughing = 1,
    /// Visual hallucinations, impaired movement.
    Hallucinations = 2,
    /// Critical exposure, near-death state.
    Critical = 3,
}

impl ExposureEffect {
    /// Creates an effect from a u8 value.
    #[must_use]
    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::None,
            1 => Self::Coughing,
            2 => Self::Hallucinations,
            _ => Self::Critical,
        }
    }

    /// Gets the display label for this effect.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Self::None => "Clear",
            Self::Coughing => "Coughing",
            Self::Hallucinations => "Hallucinating",
            Self::Critical => "CRITICAL",
        }
    }
}

/// Spore exposure display state.
#[derive(Debug, Clone, Default)]
pub struct SporeExposureDisplay {
    /// Current exposure level (0.0 to 100.0).
    pub exposure_level: f32,
    /// Current active effect.
    pub current_effect: ExposureEffect,
}

impl SporeExposureDisplay {
    /// Creates a new spore exposure display.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the exposure level and determines the current effect.
    pub fn update(&mut self, exposure: f32) {
        self.exposure_level = exposure.clamp(0.0, 100.0);

        self.current_effect = match self.exposure_level {
            e if e < 25.0 => ExposureEffect::None,
            e if e < 50.0 => ExposureEffect::Coughing,
            e if e < 80.0 => ExposureEffect::Hallucinations,
            _ => ExposureEffect::Critical,
        };
    }

    /// Gets the bar color based on current exposure level.
    ///
    /// Returns RGB values:
    /// - Green (safe): exposure < 25%
    /// - Yellow (warning): exposure 25-50%
    /// - Orange (danger): exposure 50-80%
    /// - Red (critical): exposure >= 80%
    #[must_use]
    pub fn get_bar_color(&self) -> [f32; 3] {
        match self.exposure_level {
            e if e < 25.0 => [0.2, 0.8, 0.2],   // Green
            e if e < 50.0 => [0.9, 0.9, 0.2],   // Yellow
            e if e < 80.0 => [0.9, 0.5, 0.1],   // Orange
            _ => [0.9, 0.1, 0.1],               // Red
        }
    }

    /// Gets the fill percentage for the exposure bar.
    #[must_use]
    pub fn get_fill_percentage(&self) -> f32 {
        self.exposure_level / 100.0
    }

    /// Whether the display should flash (critical state).
    #[must_use]
    pub fn should_flash(&self) -> bool {
        self.current_effect == ExposureEffect::Critical
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_display_clean() {
        let display = SporeExposureDisplay::new();

        assert_eq!(display.exposure_level, 0.0);
        assert_eq!(display.current_effect, ExposureEffect::None);
    }

    #[test]
    fn test_update_sets_effect() {
        let mut display = SporeExposureDisplay::new();

        display.update(10.0);
        assert_eq!(display.current_effect, ExposureEffect::None);

        display.update(30.0);
        assert_eq!(display.current_effect, ExposureEffect::Coughing);

        display.update(60.0);
        assert_eq!(display.current_effect, ExposureEffect::Hallucinations);

        display.update(90.0);
        assert_eq!(display.current_effect, ExposureEffect::Critical);
    }

    #[test]
    fn test_exposure_clamped() {
        let mut display = SporeExposureDisplay::new();

        display.update(150.0);
        assert_eq!(display.exposure_level, 100.0);

        display.update(-10.0);
        assert_eq!(display.exposure_level, 0.0);
    }

    #[test]
    fn test_bar_color_green_safe() {
        let mut display = SporeExposureDisplay::new();
        display.update(10.0);

        let color = display.get_bar_color();
        assert!(color[1] > color[0], "Green component should dominate");
    }

    #[test]
    fn test_bar_color_red_critical() {
        let mut display = SporeExposureDisplay::new();
        display.update(90.0);

        let color = display.get_bar_color();
        assert!(color[0] > color[1], "Red component should dominate");
    }

    #[test]
    fn test_fill_percentage() {
        let mut display = SporeExposureDisplay::new();
        display.update(50.0);

        assert!((display.get_fill_percentage() - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn test_flash_only_critical() {
        let mut display = SporeExposureDisplay::new();

        display.update(50.0);
        assert!(!display.should_flash());

        display.update(85.0);
        assert!(display.should_flash());
    }

    #[test]
    fn test_effect_labels() {
        assert_eq!(ExposureEffect::None.label(), "Clear");
        assert_eq!(ExposureEffect::Coughing.label(), "Coughing");
        assert_eq!(ExposureEffect::Hallucinations.label(), "Hallucinating");
        assert_eq!(ExposureEffect::Critical.label(), "CRITICAL");
    }

    #[test]
    fn test_effect_from_u8() {
        assert_eq!(ExposureEffect::from_u8(0), ExposureEffect::None);
        assert_eq!(ExposureEffect::from_u8(1), ExposureEffect::Coughing);
        assert_eq!(ExposureEffect::from_u8(2), ExposureEffect::Hallucinations);
        assert_eq!(ExposureEffect::from_u8(3), ExposureEffect::Critical);
        assert_eq!(ExposureEffect::from_u8(255), ExposureEffect::Critical);
    }
}
