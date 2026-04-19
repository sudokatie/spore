//! Controlled burn game mechanic for clearing infection.

use glam::IVec3;

/// Result of a controlled burn update tick.
#[derive(Debug, Clone)]
pub struct ControlledBurnResult {
    /// Positions affected this tick.
    pub positions_affected: Vec<IVec3>,
    /// Whether the burn has expired.
    pub expired: bool,
}

/// A controlled burn for clearing infected areas.
#[derive(Debug, Clone)]
pub struct ControlledBurn {
    /// Origin position.
    pub origin: IVec3,
    /// Burn radius.
    pub radius: f32,
    /// Total duration in seconds.
    pub duration: f32,
    /// Elapsed time in seconds.
    pub elapsed: f32,
    /// Burn intensity (0.0-1.0).
    pub intensity: f32,
    /// Whether the burn is active.
    pub active: bool,
}

impl ControlledBurn {
    /// Minimum allowed radius.
    pub const MIN_RADIUS: f32 = 1.0;
    /// Maximum allowed radius.
    pub const MAX_RADIUS: f32 = 20.0;
    /// Default radius.
    pub const DEFAULT_RADIUS: f32 = 5.0;
    /// Default duration in seconds.
    pub const DEFAULT_DURATION: f32 = 30.0;
    /// Default intensity.
    pub const DEFAULT_INTENSITY: f32 = 0.7;

    /// Create a new controlled burn at the given origin with default parameters.
    #[must_use]
    pub fn new(origin: IVec3) -> Self {
        Self {
            origin,
            radius: Self::DEFAULT_RADIUS,
            duration: Self::DEFAULT_DURATION,
            elapsed: 0.0,
            intensity: Self::DEFAULT_INTENSITY,
            active: true,
        }
    }

    /// Create a new controlled burn with custom parameters.
    #[must_use]
    pub fn new_with_params(origin: IVec3, radius: f32, duration: f32) -> Self {
        let clamped_radius = radius.clamp(Self::MIN_RADIUS, Self::MAX_RADIUS);
        Self {
            origin,
            radius: clamped_radius,
            duration,
            elapsed: 0.0,
            intensity: Self::DEFAULT_INTENSITY,
            active: true,
        }
    }

    /// Update the controlled burn. Returns `None` if the burn has already expired.
    #[must_use]
    pub fn update(&mut self, dt: f32) -> Option<ControlledBurnResult> {
        if !self.active {
            return None;
        }

        self.elapsed += dt;

        if self.elapsed >= self.duration {
            self.active = false;
            return Some(ControlledBurnResult {
                positions_affected: self.affected_positions(),
                expired: true,
            });
        }

        Some(ControlledBurnResult {
            positions_affected: self.affected_positions(),
            expired: false,
        })
    }

    /// Check if the burn is still active.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Get the remaining time in seconds.
    #[must_use]
    pub fn remaining_time(&self) -> f32 {
        (self.duration - self.elapsed).max(0.0)
    }

    /// Get all positions within the burn radius (2D, xz plane).
    #[must_use]
    pub fn affected_positions(&self) -> Vec<IVec3> {
        let mut positions = Vec::new();
        let radius_sq = self.radius * self.radius;
        let radius_int = self.radius.ceil() as i32;

        for dx in -radius_int..=radius_int {
            for dz in -radius_int..=radius_int {
                let dist_sq = (dx * dx + dz * dz) as f32;
                if dist_sq <= radius_sq {
                    positions.push(IVec3::new(
                        self.origin.x + dx,
                        self.origin.y,
                        self.origin.z + dz,
                    ));
                }
            }
        }

        positions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_controlled_burn_configurable_radius() {
        let burn = ControlledBurn::new_with_params(IVec3::ZERO, 10.0, 30.0);
        assert_eq!(burn.radius, 10.0);

        let burn_small = ControlledBurn::new_with_params(IVec3::ZERO, 2.0, 30.0);
        assert_eq!(burn_small.radius, 2.0);

        // Test clamping
        let burn_too_large = ControlledBurn::new_with_params(IVec3::ZERO, 50.0, 30.0);
        assert_eq!(burn_too_large.radius, ControlledBurn::MAX_RADIUS);

        let burn_too_small = ControlledBurn::new_with_params(IVec3::ZERO, 0.1, 30.0);
        assert_eq!(burn_too_small.radius, ControlledBurn::MIN_RADIUS);
    }

    #[test]
    fn test_controlled_burn_expires_after_duration() {
        let mut burn = ControlledBurn::new_with_params(IVec3::ZERO, 5.0, 10.0);
        assert!(burn.is_active());

        // Advance time but not past duration
        let result = burn.update(5.0);
        assert!(result.is_some());
        assert!(!result.unwrap().expired);
        assert!(burn.is_active());

        // Advance past duration
        let result = burn.update(6.0);
        assert!(result.is_some());
        assert!(result.unwrap().expired);
        assert!(!burn.is_active());
    }

    #[test]
    fn test_controlled_burn_affected_positions_within_radius() {
        let burn = ControlledBurn::new_with_params(IVec3::new(5, 10, 5), 2.0, 30.0);
        let positions = burn.affected_positions();

        // All positions should be within radius
        for pos in &positions {
            let dx = (pos.x - 5) as f32;
            let dz = (pos.z - 5) as f32;
            let dist = (dx * dx + dz * dz).sqrt();
            assert!(dist <= 2.0, "Position {:?} is outside radius", pos);
        }

        // Y coordinate should match origin
        for pos in &positions {
            assert_eq!(pos.y, 10);
        }

        // Should include origin
        assert!(positions.contains(&IVec3::new(5, 10, 5)));
    }

    #[test]
    fn test_controlled_burn_returns_none_when_expired() {
        let mut burn = ControlledBurn::new_with_params(IVec3::ZERO, 5.0, 10.0);

        // Expire the burn
        let _ = burn.update(15.0);
        assert!(!burn.is_active());

        // Further updates should return None
        let result = burn.update(1.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_multiple_controlled_burns_tracked_independently() {
        let mut burn1 = ControlledBurn::new_with_params(IVec3::new(0, 0, 0), 5.0, 10.0);
        let mut burn2 = ControlledBurn::new_with_params(IVec3::new(100, 0, 100), 3.0, 20.0);

        // Update both
        let _ = burn1.update(5.0);
        let _ = burn2.update(5.0);

        // burn1 is halfway, burn2 is quarter way
        assert!(burn1.is_active());
        assert!(burn2.is_active());
        assert!((burn1.remaining_time() - 5.0).abs() < 0.001);
        assert!((burn2.remaining_time() - 15.0).abs() < 0.001);

        // Expire burn1
        let _ = burn1.update(6.0);
        assert!(!burn1.is_active());
        assert!(burn2.is_active());

        // burn2 should still be active
        let _ = burn2.update(5.0);
        assert!(burn2.is_active());
        assert!((burn2.remaining_time() - 10.0).abs() < 0.001);
    }
}
