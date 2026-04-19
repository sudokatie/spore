//! Wind direction arrow HUD display.
//!
//! Shows wind direction and speed for spore dispersal awareness.

/// Wind arrow display state.
#[derive(Debug, Clone, Default)]
pub struct WindArrowDisplay {
    /// Normalized wind direction (x, z).
    direction: (f32, f32),
    /// Wind speed in blocks per second.
    speed: f32,
}

impl WindArrowDisplay {
    /// Creates a new wind arrow display.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the wind direction and speed.
    ///
    /// # Arguments
    /// * `dir` - Normalized direction vector (x, z)
    /// * `speed` - Wind speed in blocks per second
    pub fn update(&mut self, dir: (f32, f32), speed: f32) {
        self.direction = dir;
        self.speed = speed.max(0.0);
    }

    /// Gets the arrow rotation angle in radians.
    ///
    /// 0 radians = pointing right (+X), positive = counter-clockwise.
    #[must_use]
    pub fn arrow_angle(&self) -> f32 {
        self.direction.1.atan2(self.direction.0)
    }

    /// Gets the current wind direction.
    #[must_use]
    pub fn get_direction(&self) -> (f32, f32) {
        self.direction
    }

    /// Gets the current wind speed.
    #[must_use]
    pub fn get_speed(&self) -> f32 {
        self.speed
    }

    /// Gets the wind intensity category.
    #[must_use]
    pub fn intensity_label(&self) -> &'static str {
        match self.speed {
            s if s < 2.0 => "Calm",
            s if s < 5.0 => "Light",
            s if s < 10.0 => "Moderate",
            s if s < 20.0 => "Strong",
            _ => "Severe",
        }
    }

    /// Gets the cardinal direction label.
    #[must_use]
    pub fn cardinal_direction(&self) -> &'static str {
        let angle = self.arrow_angle();
        let degrees = angle.to_degrees();

        // Normalize to 0-360
        let normalized = ((degrees % 360.0) + 360.0) % 360.0;

        match normalized {
            d if d < 22.5 => "E",
            d if d < 67.5 => "NE",
            d if d < 112.5 => "N",
            d if d < 157.5 => "NW",
            d if d < 202.5 => "W",
            d if d < 247.5 => "SW",
            d if d < 292.5 => "S",
            d if d < 337.5 => "SE",
            _ => "E",
        }
    }

    /// Gets the arrow scale based on wind speed (for visual feedback).
    #[must_use]
    pub fn arrow_scale(&self) -> f32 {
        (self.speed / 10.0).clamp(0.5, 2.0)
    }

    /// Whether wind is significant enough to affect spore dispersal.
    #[must_use]
    pub fn is_significant(&self) -> bool {
        self.speed >= 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn test_new_display_defaults() {
        let display = WindArrowDisplay::new();

        assert_eq!(display.get_direction(), (0.0, 0.0));
        assert_eq!(display.get_speed(), 0.0);
    }

    #[test]
    fn test_update_direction_speed() {
        let mut display = WindArrowDisplay::new();
        display.update((1.0, 0.0), 5.0);

        assert_eq!(display.get_direction(), (1.0, 0.0));
        assert!((display.get_speed() - 5.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_speed_clamped_positive() {
        let mut display = WindArrowDisplay::new();
        display.update((1.0, 0.0), -5.0);

        assert_eq!(display.get_speed(), 0.0);
    }

    #[test]
    fn test_arrow_angle_east() {
        let mut display = WindArrowDisplay::new();
        display.update((1.0, 0.0), 5.0);

        assert!((display.arrow_angle() - 0.0).abs() < 0.001);
    }

    #[test]
    fn test_arrow_angle_north() {
        let mut display = WindArrowDisplay::new();
        display.update((0.0, 1.0), 5.0);

        assert!((display.arrow_angle() - PI / 2.0).abs() < 0.001);
    }

    #[test]
    fn test_intensity_labels() {
        let mut display = WindArrowDisplay::new();

        display.update((1.0, 0.0), 1.0);
        assert_eq!(display.intensity_label(), "Calm");

        display.update((1.0, 0.0), 3.0);
        assert_eq!(display.intensity_label(), "Light");

        display.update((1.0, 0.0), 7.0);
        assert_eq!(display.intensity_label(), "Moderate");

        display.update((1.0, 0.0), 15.0);
        assert_eq!(display.intensity_label(), "Strong");

        display.update((1.0, 0.0), 25.0);
        assert_eq!(display.intensity_label(), "Severe");
    }

    #[test]
    fn test_cardinal_east() {
        let mut display = WindArrowDisplay::new();
        display.update((1.0, 0.0), 5.0);

        assert_eq!(display.cardinal_direction(), "E");
    }

    #[test]
    fn test_cardinal_north() {
        let mut display = WindArrowDisplay::new();
        display.update((0.0, 1.0), 5.0);

        assert_eq!(display.cardinal_direction(), "N");
    }

    #[test]
    fn test_arrow_scale_range() {
        let mut display = WindArrowDisplay::new();

        display.update((1.0, 0.0), 0.0);
        assert!((display.arrow_scale() - 0.5).abs() < f32::EPSILON);

        display.update((1.0, 0.0), 30.0);
        assert!((display.arrow_scale() - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_is_significant() {
        let mut display = WindArrowDisplay::new();

        display.update((1.0, 0.0), 1.0);
        assert!(!display.is_significant());

        display.update((1.0, 0.0), 3.0);
        assert!(display.is_significant());
    }
}
