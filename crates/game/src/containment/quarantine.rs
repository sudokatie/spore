//! Quarantine zone system for the Spore game.
//!
//! Tracks quarantine zones, monitors infection breaches,
//! and manages zone status transitions.

use std::collections::HashMap;
use std::fmt;

use glam::IVec3;
use serde::{Deserialize, Serialize};

/// Status of a quarantine zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuarantineStatus {
    /// Zone is secure with no infection inside.
    Secure,
    /// Zone has been breached by infection.
    Breached,
    /// Zone has been lost to infection.
    Lost,
}

impl fmt::Display for QuarantineStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Secure => write!(f, "Secure"),
            Self::Breached => write!(f, "Breached"),
            Self::Lost => write!(f, "Lost"),
        }
    }
}

/// A quarantine zone with boundary and status tracking.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuarantineZone {
    /// Unique identifier for this zone.
    pub id: u64,
    /// Human-readable name for this zone.
    pub name: String,
    /// Positions marking the zone boundary polygon.
    pub boundary: Vec<IVec3>,
    /// Current status of the zone.
    pub status: QuarantineStatus,
    /// Percentage of zone that is infected (0.0-100.0).
    pub infection_percentage: f32,
    /// Number of times the zone has been breached.
    pub breach_count: u32,
    /// Tick when the zone was created.
    pub created_at: u64,
    /// Tick when the zone was last breached, if any.
    pub last_breach_at: Option<u64>,
}

impl QuarantineZone {
    /// Creates a new quarantine zone with the given parameters.
    #[must_use]
    pub fn new(id: u64, name: String, boundary: Vec<IVec3>, created_at: u64) -> Self {
        Self {
            id,
            name,
            boundary,
            status: QuarantineStatus::Secure,
            infection_percentage: 0.0,
            breach_count: 0,
            created_at,
            last_breach_at: None,
        }
    }

    /// Checks if a position is inside the zone boundary using 2D point-in-polygon.
    ///
    /// Projects IVec3 to 2D (x, z), ignoring y coordinate.
    /// Uses cross-product winding number method.
    #[must_use]
    pub fn contains(&self, pos: IVec3) -> bool {
        if self.boundary.len() < 3 {
            return false;
        }

        let px = pos.x as f32;
        let pz = pos.z as f32;

        let mut inside = false;
        let n = self.boundary.len();

        for i in 0..n {
            let j = (i + 1) % n;

            let xi = self.boundary[i].x as f32;
            let zi = self.boundary[i].z as f32;
            let xj = self.boundary[j].x as f32;
            let zj = self.boundary[j].z as f32;

            // Ray casting algorithm
            if ((zi > pz) != (zj > pz))
                && (px < (xj - xi) * (pz - zi) / (zj - zi) + xi)
            {
                inside = !inside;
            }
        }

        inside
    }
}

/// Manages multiple quarantine zones.
#[derive(Debug, Clone)]
pub struct QuarantineManager {
    /// All tracked zones by ID.
    zones: HashMap<u64, QuarantineZone>,
    /// Next available zone ID.
    next_id: u64,
    /// Current tick for timestamping.
    current_tick: u64,
}

impl QuarantineManager {
    /// Creates a new quarantine manager.
    #[must_use]
    pub fn new() -> Self {
        Self {
            zones: HashMap::new(),
            next_id: 1,
            current_tick: 0,
        }
    }

    /// Sets the current tick for timestamping operations.
    pub fn set_tick(&mut self, tick: u64) {
        self.current_tick = tick;
    }

    /// Creates a new quarantine zone with the given name and boundary.
    ///
    /// Returns the ID of the newly created zone.
    pub fn create_zone(&mut self, name: String, boundary: Vec<IVec3>) -> u64 {
        let id = self.next_id;
        self.next_id += 1;

        let zone = QuarantineZone::new(id, name, boundary, self.current_tick);
        self.zones.insert(id, zone);

        id
    }

    /// Removes a quarantine zone by ID.
    ///
    /// Returns true if the zone was removed, false if it didn't exist.
    pub fn remove_zone(&mut self, id: u64) -> bool {
        self.zones.remove(&id).is_some()
    }

    /// Gets a reference to a zone by ID.
    #[must_use]
    pub fn get_zone(&self, id: u64) -> Option<&QuarantineZone> {
        self.zones.get(&id)
    }

    /// Gets a mutable reference to a zone by ID.
    pub fn get_zone_mut(&mut self, id: u64) -> Option<&mut QuarantineZone> {
        self.zones.get_mut(&id)
    }

    /// Returns a list of all zones.
    #[must_use]
    pub fn list_zones(&self) -> Vec<&QuarantineZone> {
        self.zones.values().collect()
    }

    /// Updates a zone's status based on infection positions.
    ///
    /// Checks if any infection positions are inside the zone boundary.
    /// Transitions: Secure -> Breached (if infection inside),
    /// Breached -> Lost (if infection_percentage > 75%).
    ///
    /// Returns the new status if the zone exists.
    pub fn update_zone_status(
        &mut self,
        id: u64,
        infection_positions: &[IVec3],
    ) -> Option<QuarantineStatus> {
        let current_tick = self.current_tick;
        let zone = self.zones.get_mut(&id)?;

        // Check if any infection is inside the zone
        let infection_inside = infection_positions.iter().any(|&pos| zone.contains(pos));

        match zone.status {
            QuarantineStatus::Secure => {
                if infection_inside {
                    zone.status = QuarantineStatus::Breached;
                    zone.breach_count += 1;
                    zone.last_breach_at = Some(current_tick);
                }
            }
            QuarantineStatus::Breached => {
                if zone.infection_percentage > 75.0 {
                    zone.status = QuarantineStatus::Lost;
                }
            }
            QuarantineStatus::Lost => {
                // Terminal state, no transitions
            }
        }

        Some(zone.status)
    }

    /// Calculates and updates the infection percentage for a zone.
    ///
    /// Returns the calculated percentage (0.0-100.0).
    #[must_use]
    pub fn calculate_infection_percentage(
        &mut self,
        id: u64,
        total_blocks: usize,
        infected_blocks: usize,
    ) -> f32 {
        if total_blocks == 0 {
            return 0.0;
        }

        let percentage = (infected_blocks as f32 / total_blocks as f32) * 100.0;
        let clamped = percentage.clamp(0.0, 100.0);

        if let Some(zone) = self.zones.get_mut(&id) {
            zone.infection_percentage = clamped;
        }

        clamped
    }

    /// Returns the number of tracked zones.
    #[must_use]
    pub fn zone_count(&self) -> usize {
        self.zones.len()
    }
}

impl Default for QuarantineManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_boundary() -> Vec<IVec3> {
        vec![
            IVec3::new(0, 0, 0),
            IVec3::new(10, 0, 0),
            IVec3::new(10, 0, 10),
            IVec3::new(0, 0, 10),
        ]
    }

    #[test]
    fn test_create_zone_returns_valid_id() {
        let mut manager = QuarantineManager::new();
        let id = manager.create_zone("Test Zone".to_string(), test_boundary());

        assert!(id > 0);
        assert!(manager.get_zone(id).is_some());
    }

    #[test]
    fn test_zone_name_and_boundary_stored_correctly() {
        let mut manager = QuarantineManager::new();
        let boundary = test_boundary();
        let id = manager.create_zone("Alpha Zone".to_string(), boundary.clone());

        let zone = manager.get_zone(id).unwrap();
        assert_eq!(zone.name, "Alpha Zone");
        assert_eq!(zone.boundary, boundary);
    }

    #[test]
    fn test_zone_starts_as_secure() {
        let mut manager = QuarantineManager::new();
        let id = manager.create_zone("Test Zone".to_string(), test_boundary());

        let zone = manager.get_zone(id).unwrap();
        assert_eq!(zone.status, QuarantineStatus::Secure);
        assert_eq!(zone.breach_count, 0);
        assert!(zone.last_breach_at.is_none());
    }

    #[test]
    fn test_breach_detected_when_infection_crosses_boundary() {
        let mut manager = QuarantineManager::new();
        manager.set_tick(100);
        let id = manager.create_zone("Test Zone".to_string(), test_boundary());

        // Infection inside the zone boundary
        let infection_positions = vec![IVec3::new(5, 0, 5)];
        let status = manager.update_zone_status(id, &infection_positions);

        assert_eq!(status, Some(QuarantineStatus::Breached));

        let zone = manager.get_zone(id).unwrap();
        assert_eq!(zone.breach_count, 1);
        assert_eq!(zone.last_breach_at, Some(100));
    }

    #[test]
    fn test_zone_transitions_secure_breached_lost() {
        let mut manager = QuarantineManager::new();
        let id = manager.create_zone("Test Zone".to_string(), test_boundary());

        // Start secure
        let zone = manager.get_zone(id).unwrap();
        assert_eq!(zone.status, QuarantineStatus::Secure);

        // Breach with infection inside
        let infection_inside = vec![IVec3::new(5, 0, 5)];
        manager.update_zone_status(id, &infection_inside);

        let zone = manager.get_zone(id).unwrap();
        assert_eq!(zone.status, QuarantineStatus::Breached);

        // Set high infection percentage and update
        let _ = manager.calculate_infection_percentage(id, 100, 80);
        manager.update_zone_status(id, &infection_inside);

        let zone = manager.get_zone(id).unwrap();
        assert_eq!(zone.status, QuarantineStatus::Lost);
    }

    #[test]
    fn test_multiple_zones_tracked_independently() {
        let mut manager = QuarantineManager::new();

        let boundary1 = vec![
            IVec3::new(0, 0, 0),
            IVec3::new(10, 0, 0),
            IVec3::new(10, 0, 10),
            IVec3::new(0, 0, 10),
        ];
        let boundary2 = vec![
            IVec3::new(100, 0, 100),
            IVec3::new(110, 0, 100),
            IVec3::new(110, 0, 110),
            IVec3::new(100, 0, 110),
        ];

        let id1 = manager.create_zone("Zone 1".to_string(), boundary1);
        let id2 = manager.create_zone("Zone 2".to_string(), boundary2);

        assert_ne!(id1, id2);
        assert_eq!(manager.zone_count(), 2);

        // Infect only zone 1
        let infection = vec![IVec3::new(5, 0, 5)];
        manager.update_zone_status(id1, &infection);
        manager.update_zone_status(id2, &infection);

        let zone1 = manager.get_zone(id1).unwrap();
        let zone2 = manager.get_zone(id2).unwrap();

        assert_eq!(zone1.status, QuarantineStatus::Breached);
        assert_eq!(zone2.status, QuarantineStatus::Secure);
    }

    #[test]
    fn test_remove_zone_works() {
        let mut manager = QuarantineManager::new();
        let id = manager.create_zone("Test Zone".to_string(), test_boundary());

        assert_eq!(manager.zone_count(), 1);

        let removed = manager.remove_zone(id);
        assert!(removed);
        assert_eq!(manager.zone_count(), 0);
        assert!(manager.get_zone(id).is_none());

        // Removing again should return false
        let removed_again = manager.remove_zone(id);
        assert!(!removed_again);
    }

    #[test]
    fn test_infection_percentage_calculated_correctly() {
        let mut manager = QuarantineManager::new();
        let id = manager.create_zone("Test Zone".to_string(), test_boundary());

        let percentage = manager.calculate_infection_percentage(id, 100, 25);
        assert!((percentage - 25.0).abs() < f32::EPSILON);

        let zone = manager.get_zone(id).unwrap();
        assert!((zone.infection_percentage - 25.0).abs() < f32::EPSILON);

        // Test zero total blocks
        let zero_percentage = manager.calculate_infection_percentage(id, 0, 10);
        assert!((zero_percentage - 0.0).abs() < f32::EPSILON);

        // Test clamping to 100
        let capped = manager.calculate_infection_percentage(id, 50, 100);
        assert!((capped - 100.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_list_zones_returns_all_zones() {
        let mut manager = QuarantineManager::new();

        manager.create_zone("Zone A".to_string(), test_boundary());
        manager.create_zone("Zone B".to_string(), test_boundary());
        manager.create_zone("Zone C".to_string(), test_boundary());

        let zones = manager.list_zones();
        assert_eq!(zones.len(), 3);

        let names: Vec<&str> = zones.iter().map(|z| z.name.as_str()).collect();
        assert!(names.contains(&"Zone A"));
        assert!(names.contains(&"Zone B"));
        assert!(names.contains(&"Zone C"));
    }

    #[test]
    fn test_breach_count_increments_on_each_breach() {
        let mut manager = QuarantineManager::new();
        let id = manager.create_zone("Test Zone".to_string(), test_boundary());

        // First breach
        let infection = vec![IVec3::new(5, 0, 5)];
        manager.update_zone_status(id, &infection);

        let zone = manager.get_zone(id).unwrap();
        assert_eq!(zone.breach_count, 1);

        // Reset to secure manually for testing
        manager.get_zone_mut(id).unwrap().status = QuarantineStatus::Secure;

        // Second breach
        manager.update_zone_status(id, &infection);

        let zone = manager.get_zone(id).unwrap();
        assert_eq!(zone.breach_count, 2);
    }
}
