//! Atmospheric effects for infected environments.

/// Atmospheric effect renderer for infection zones.
#[derive(Debug, Clone, Default)]
pub struct AtmosphericEffect {
    _private: (),
}

impl AtmosphericEffect {
    /// Creates a new atmospheric effect renderer.
    #[must_use]
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Calculates color grade shift based on infection proximity.
    ///
    /// Returns RGB multipliers that shift from warm (clean) to sickly green-gray (infected).
    /// - 0.0 proximity: normal/warm colors [1.0, 1.0, 1.0]
    /// - 1.0 proximity: sickly green-gray [0.7, 0.8, 0.6]
    #[must_use]
    pub fn color_grade_shift(&self, infection_proximity: f32) -> [f32; 3] {
        let t = infection_proximity.clamp(0.0, 1.0);

        // Interpolate from normal to sickly
        let r = 1.0 - 0.3 * t;
        let g = 1.0 - 0.2 * t;
        let b = 1.0 - 0.4 * t;

        [r, g, b]
    }

    /// Calculates ash particle density based on burned area percentage.
    ///
    /// Returns the number of ash particles to spawn per frame.
    #[must_use]
    pub fn ash_particle_density(&self, burned_area: f32) -> u32 {
        let clamped = burned_area.clamp(0.0, 1.0);
        // Quadratic scaling for more dramatic effect
        let density = clamped * clamped * 100.0;
        density as u32
    }

    /// Gets the desaturation amount for infected areas.
    ///
    /// Returns a value between 0.0 (full color) and 1.0 (grayscale).
    #[must_use]
    pub fn get_desaturation(&self, infection_proximity: f32) -> f32 {
        let t = infection_proximity.clamp(0.0, 1.0);
        t * 0.5 // Max 50% desaturation
    }

    /// Gets the vignette intensity for infected areas.
    ///
    /// Returns a value between 0.0 (no vignette) and 1.0 (strong vignette).
    #[must_use]
    pub fn get_vignette_intensity(&self, infection_proximity: f32) -> f32 {
        let t = infection_proximity.clamp(0.0, 1.0);
        t * 0.3 // Subtle vignette
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_area_normal_colors() {
        let effect = AtmosphericEffect::new();
        let shift = effect.color_grade_shift(0.0);

        assert!((shift[0] - 1.0).abs() < f32::EPSILON);
        assert!((shift[1] - 1.0).abs() < f32::EPSILON);
        assert!((shift[2] - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_infected_area_green_gray() {
        let effect = AtmosphericEffect::new();
        let shift = effect.color_grade_shift(1.0);

        // Green should be highest (least reduced)
        assert!(shift[1] > shift[0], "Green should be more prominent than red");
        assert!(shift[1] > shift[2], "Green should be more prominent than blue");
    }

    #[test]
    fn test_color_shift_gradual() {
        let effect = AtmosphericEffect::new();
        let low = effect.color_grade_shift(0.25);
        let mid = effect.color_grade_shift(0.5);
        let high = effect.color_grade_shift(0.75);

        assert!(low[0] > mid[0], "Red should decrease with proximity");
        assert!(mid[0] > high[0], "Red should continue decreasing");
    }

    #[test]
    fn test_no_burned_area_no_ash() {
        let effect = AtmosphericEffect::new();
        let density = effect.ash_particle_density(0.0);

        assert_eq!(density, 0);
    }

    #[test]
    fn test_burned_area_produces_ash() {
        let effect = AtmosphericEffect::new();
        let density = effect.ash_particle_density(1.0);

        assert!(density > 0, "Burned area should produce ash particles");
        assert_eq!(density, 100);
    }

    #[test]
    fn test_ash_density_quadratic() {
        let effect = AtmosphericEffect::new();
        let half = effect.ash_particle_density(0.5);
        let full = effect.ash_particle_density(1.0);

        // At 0.5, we expect 0.25 * 100 = 25
        assert_eq!(half, 25);
        assert!(full > half * 2, "Ash density should scale quadratically");
    }

    #[test]
    fn test_desaturation_range() {
        let effect = AtmosphericEffect::new();

        let clean = effect.get_desaturation(0.0);
        let infected = effect.get_desaturation(1.0);

        assert_eq!(clean, 0.0);
        assert!((infected - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn test_vignette_range() {
        let effect = AtmosphericEffect::new();

        let clean = effect.get_vignette_intensity(0.0);
        let infected = effect.get_vignette_intensity(1.0);

        assert_eq!(clean, 0.0);
        assert!((infected - 0.3).abs() < f32::EPSILON);
    }

    #[test]
    fn test_proximity_clamped() {
        let effect = AtmosphericEffect::new();

        let over = effect.color_grade_shift(2.0);
        let max = effect.color_grade_shift(1.0);

        assert_eq!(over, max, "Values over 1.0 should be clamped");
    }
}
