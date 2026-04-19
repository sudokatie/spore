//! Decontamination system for the Spore game.
//!
//! Provides decontamination stations and portable kits for
//! reducing player spore exposure levels.

use glam::IVec3;

/// A stationary decontamination station.
#[derive(Debug, Clone)]
pub struct DeconStation {
    /// Position of the station in world coordinates.
    pub position: IVec3,
    /// Radius of effect in blocks.
    pub radius: f32,
    /// Cooldown time between uses in seconds.
    pub cooldown_seconds: f32,
    /// Timestamp of last activation.
    pub last_used: f64,
}

impl DeconStation {
    /// Default radius for decontamination stations.
    pub const DEFAULT_RADIUS: f32 = 3.0;

    /// Default cooldown between uses in seconds.
    pub const DEFAULT_COOLDOWN: f32 = 30.0;

    /// Creates a new decontamination station at the given position.
    #[must_use]
    pub fn new(position: IVec3) -> Self {
        Self {
            position,
            radius: Self::DEFAULT_RADIUS,
            cooldown_seconds: Self::DEFAULT_COOLDOWN,
            last_used: -f64::from(Self::DEFAULT_COOLDOWN),
        }
    }

    /// Creates a new decontamination station with a custom radius.
    #[must_use]
    pub fn new_with_radius(position: IVec3, radius: f32) -> Self {
        Self {
            position,
            radius,
            cooldown_seconds: Self::DEFAULT_COOLDOWN,
            last_used: -f64::from(Self::DEFAULT_COOLDOWN),
        }
    }

    /// Checks if the station is ready to use based on cooldown.
    #[must_use]
    pub fn is_ready(&self, current_time: f64) -> bool {
        current_time - self.last_used >= self.cooldown_seconds as f64
    }

    /// Activates the station and returns the exposure reduction amount.
    ///
    /// Returns 0.0, indicating a full exposure reset.
    pub fn activate(&mut self, current_time: f64) -> f32 {
        self.last_used = current_time;
        0.0
    }

    /// Checks if a player position is within range of this station.
    ///
    /// Uses XZ plane distance only, ignoring Y coordinate.
    #[must_use]
    pub fn is_in_range(&self, player_pos: IVec3) -> bool {
        let dx = (player_pos.x - self.position.x) as f32;
        let dz = (player_pos.z - self.position.z) as f32;
        let distance_sq = dx * dx + dz * dz;
        distance_sq <= self.radius * self.radius
    }

    /// Returns the remaining cooldown time in seconds.
    #[must_use]
    pub fn cooldown_remaining(&self, current_time: f64) -> f32 {
        let elapsed = current_time - self.last_used;
        let remaining = self.cooldown_seconds as f64 - elapsed;
        remaining.max(0.0) as f32
    }
}

/// A portable single-use decontamination kit.
#[derive(Debug, Clone)]
pub struct DeconKit {
    /// Number of uses remaining.
    pub uses_remaining: u32,
    /// Amount of exposure reduction per use.
    pub exposure_reduction: f32,
}

impl DeconKit {
    /// Default number of uses for a kit.
    pub const DEFAULT_USES: u32 = 1;

    /// Default exposure reduction amount.
    pub const DEFAULT_REDUCTION: f32 = 10.0;

    /// Creates a new decontamination kit with default values.
    #[must_use]
    pub fn new() -> Self {
        Self {
            uses_remaining: Self::DEFAULT_USES,
            exposure_reduction: Self::DEFAULT_REDUCTION,
        }
    }

    /// Creates a new decontamination kit with the specified number of uses.
    #[must_use]
    pub fn new_with_uses(uses: u32) -> Self {
        Self {
            uses_remaining: uses,
            exposure_reduction: Self::DEFAULT_REDUCTION,
        }
    }

    /// Uses the kit and returns the exposure reduction amount.
    ///
    /// Returns `Some(reduction)` if uses remain, `None` if empty.
    pub fn use_kit(&mut self) -> Option<f32> {
        if self.uses_remaining > 0 {
            self.uses_remaining -= 1;
            Some(self.exposure_reduction)
        } else {
            None
        }
    }

    /// Checks if the kit has no uses remaining.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.uses_remaining == 0
    }
}

impl Default for DeconKit {
    fn default() -> Self {
        Self::new()
    }
}

/// Manages multiple decontamination stations.
#[derive(Debug, Clone)]
pub struct DeconManager {
    /// All tracked stations.
    stations: Vec<DeconStation>,
}

impl DeconManager {
    /// Creates a new decontamination manager.
    #[must_use]
    pub fn new() -> Self {
        Self {
            stations: Vec::new(),
        }
    }

    /// Adds a station to the manager.
    pub fn add_station(&mut self, station: DeconStation) {
        self.stations.push(station);
    }

    /// Removes a station at the given position.
    ///
    /// Returns true if a station was removed.
    pub fn remove_station(&mut self, position: IVec3) -> bool {
        let initial_len = self.stations.len();
        self.stations.retain(|s| s.position != position);
        self.stations.len() < initial_len
    }

    /// Finds the nearest station to a player position.
    ///
    /// Uses XZ plane distance only.
    #[must_use]
    pub fn find_nearest(&self, player_pos: IVec3) -> Option<&DeconStation> {
        self.stations.iter().min_by(|a, b| {
            let dist_a = Self::xz_distance_sq(player_pos, a.position);
            let dist_b = Self::xz_distance_sq(player_pos, b.position);
            dist_a.partial_cmp(&dist_b).unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// Finds all stations that are in range and ready to use.
    #[must_use]
    pub fn find_in_range(&self, player_pos: IVec3, current_time: f64) -> Vec<&DeconStation> {
        self.stations
            .iter()
            .filter(|s| s.is_in_range(player_pos) && s.is_ready(current_time))
            .collect()
    }

    /// Returns the number of stations being managed.
    #[must_use]
    pub fn station_count(&self) -> usize {
        self.stations.len()
    }

    /// Activates the nearest ready station in range.
    ///
    /// Returns `Some(reduction)` if a station was activated, `None` otherwise.
    pub fn activate_nearest(&mut self, player_pos: IVec3, current_time: f64) -> Option<f32> {
        let nearest_idx = self
            .stations
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_in_range(player_pos) && s.is_ready(current_time))
            .min_by(|(_, a), (_, b)| {
                let dist_a = Self::xz_distance_sq(player_pos, a.position);
                let dist_b = Self::xz_distance_sq(player_pos, b.position);
                dist_a.partial_cmp(&dist_b).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(idx, _)| idx)?;

        Some(self.stations[nearest_idx].activate(current_time))
    }

    /// Calculates squared XZ distance between two positions.
    fn xz_distance_sq(a: IVec3, b: IVec3) -> f32 {
        let dx = (a.x - b.x) as f32;
        let dz = (a.z - b.z) as f32;
        dx * dx + dz * dz
    }
}

impl Default for DeconManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_station_starts_ready() {
        let station = DeconStation::new(IVec3::new(0, 0, 0));
        assert!(station.is_ready(0.0));
        assert!(station.is_ready(100.0));
    }

    #[test]
    fn test_station_cooldown_prevents_reuse() {
        let mut station = DeconStation::new(IVec3::new(0, 0, 0));

        station.activate(10.0);
        assert!(!station.is_ready(10.0));
        assert!(!station.is_ready(20.0));
        assert!(!station.is_ready(39.9));
        assert!(station.is_ready(40.0));
        assert!(station.is_ready(50.0));
    }

    #[test]
    fn test_station_detects_player_in_range() {
        let station = DeconStation::new(IVec3::new(10, 0, 10));

        // At station position
        assert!(station.is_in_range(IVec3::new(10, 0, 10)));

        // Within radius on XZ plane
        assert!(station.is_in_range(IVec3::new(12, 0, 10)));
        assert!(station.is_in_range(IVec3::new(10, 0, 12)));

        // Different Y should still be in range (XZ only)
        assert!(station.is_in_range(IVec3::new(10, 100, 10)));
    }

    #[test]
    fn test_station_out_of_range_not_detected() {
        let station = DeconStation::new(IVec3::new(10, 0, 10));

        // Outside radius
        assert!(!station.is_in_range(IVec3::new(20, 0, 10)));
        assert!(!station.is_in_range(IVec3::new(10, 0, 20)));
        assert!(!station.is_in_range(IVec3::new(0, 0, 0)));
    }

    #[test]
    fn test_kit_provides_exposure_reduction() {
        let mut kit = DeconKit::new();

        assert!(!kit.is_empty());
        let reduction = kit.use_kit();
        assert_eq!(reduction, Some(10.0));
    }

    #[test]
    fn test_empty_kit_returns_none() {
        let mut kit = DeconKit::new();

        kit.use_kit();
        assert!(kit.is_empty());

        let reduction = kit.use_kit();
        assert_eq!(reduction, None);
    }

    #[test]
    fn test_manager_finds_nearest_station() {
        let mut manager = DeconManager::new();

        manager.add_station(DeconStation::new(IVec3::new(0, 0, 0)));
        manager.add_station(DeconStation::new(IVec3::new(100, 0, 100)));
        manager.add_station(DeconStation::new(IVec3::new(50, 0, 50)));

        let player_pos = IVec3::new(45, 0, 45);
        let nearest = manager.find_nearest(player_pos);

        assert!(nearest.is_some());
        assert_eq!(nearest.unwrap().position, IVec3::new(50, 0, 50));
    }

    #[test]
    fn test_manager_activates_nearest_in_range_station() {
        let mut manager = DeconManager::new();

        manager.add_station(DeconStation::new(IVec3::new(0, 0, 0)));
        manager.add_station(DeconStation::new(IVec3::new(100, 0, 100)));

        // Player near first station
        let player_pos = IVec3::new(1, 0, 1);
        let result = manager.activate_nearest(player_pos, 0.0);

        assert!(result.is_some());
        assert!((result.unwrap() - 0.0).abs() < f32::EPSILON);

        // Station should now be on cooldown
        let result_again = manager.activate_nearest(player_pos, 1.0);
        assert!(result_again.is_none());
    }
}
