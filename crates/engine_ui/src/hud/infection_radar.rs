//! Infection radar HUD display.
//!
//! Shows nearby infection sources as directional indicators.

/// Infection radar display state.
#[derive(Debug, Clone, Default)]
pub struct InfectionRadarDisplay {
    /// Detected infection directions as (angle in radians, distance in blocks).
    infection_directions: Vec<(f32, f32)>,
}

impl InfectionRadarDisplay {
    /// Creates a new infection radar display.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates the radar with new infection directions.
    ///
    /// # Arguments
    /// * `directions` - List of (angle, distance) tuples for infection sources
    pub fn update(&mut self, directions: Vec<(f32, f32)>) {
        self.infection_directions = directions;
    }

    /// Gets the distance to the nearest infection source.
    ///
    /// Returns `f32::MAX` if no infections detected.
    #[must_use]
    pub fn nearest_infection_distance(&self) -> f32 {
        self.infection_directions
            .iter()
            .map(|(_, dist)| *dist)
            .fold(f32::MAX, f32::min)
    }

    /// Gets the angle to the nearest infection source.
    ///
    /// Returns `None` if no infections detected.
    #[must_use]
    pub fn nearest_infection_angle(&self) -> Option<f32> {
        self.infection_directions
            .iter()
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(angle, _)| *angle)
    }

    /// Gets all infection directions for rendering.
    #[must_use]
    pub fn get_directions(&self) -> &[(f32, f32)] {
        &self.infection_directions
    }

    /// Gets the number of detected infection sources.
    #[must_use]
    pub fn source_count(&self) -> usize {
        self.infection_directions.len()
    }

    /// Gets the threat level based on nearest infection distance.
    ///
    /// Returns 0-3 (safe, caution, warning, danger).
    #[must_use]
    pub fn threat_level(&self) -> u8 {
        let distance = self.nearest_infection_distance();
        match distance {
            d if d > 100.0 => 0,  // Safe
            d if d > 50.0 => 1,   // Caution
            d if d > 20.0 => 2,   // Warning
            _ => 3,               // Danger
        }
    }

    /// Gets blip intensity based on distance (closer = brighter).
    #[must_use]
    pub fn get_blip_intensity(&self, distance: f32) -> f32 {
        let max_range = 150.0;
        (1.0 - (distance / max_range).clamp(0.0, 1.0)).powf(0.5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;

    #[test]
    fn test_new_radar_empty() {
        let radar = InfectionRadarDisplay::new();

        assert_eq!(radar.source_count(), 0);
        assert_eq!(radar.nearest_infection_distance(), f32::MAX);
    }

    #[test]
    fn test_update_directions() {
        let mut radar = InfectionRadarDisplay::new();
        radar.update(vec![(0.0, 50.0), (PI, 30.0)]);

        assert_eq!(radar.source_count(), 2);
    }

    #[test]
    fn test_nearest_infection() {
        let mut radar = InfectionRadarDisplay::new();
        radar.update(vec![(0.0, 50.0), (PI, 30.0), (PI / 2.0, 80.0)]);

        assert!((radar.nearest_infection_distance() - 30.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_nearest_angle() {
        let mut radar = InfectionRadarDisplay::new();
        radar.update(vec![(0.5, 50.0), (1.5, 30.0), (2.5, 80.0)]);

        let angle = radar.nearest_infection_angle().unwrap();
        assert!((angle - 1.5).abs() < f32::EPSILON);
    }

    #[test]
    fn test_no_infections_no_angle() {
        let radar = InfectionRadarDisplay::new();

        assert!(radar.nearest_infection_angle().is_none());
    }

    #[test]
    fn test_threat_level_safe() {
        let mut radar = InfectionRadarDisplay::new();
        radar.update(vec![(0.0, 150.0)]);

        assert_eq!(radar.threat_level(), 0);
    }

    #[test]
    fn test_threat_level_danger() {
        let mut radar = InfectionRadarDisplay::new();
        radar.update(vec![(0.0, 10.0)]);

        assert_eq!(radar.threat_level(), 3);
    }

    #[test]
    fn test_blip_intensity_close() {
        let radar = InfectionRadarDisplay::new();
        let intensity = radar.get_blip_intensity(10.0);

        assert!(intensity > 0.8, "Close blip should be bright");
    }

    #[test]
    fn test_blip_intensity_far() {
        let radar = InfectionRadarDisplay::new();
        let intensity = radar.get_blip_intensity(140.0);

        assert!(intensity < 0.3, "Far blip should be dim");
    }

    #[test]
    fn test_get_directions_returns_all() {
        let mut radar = InfectionRadarDisplay::new();
        let dirs = vec![(0.0, 50.0), (PI, 30.0)];
        radar.update(dirs.clone());

        assert_eq!(radar.get_directions().len(), 2);
    }
}
