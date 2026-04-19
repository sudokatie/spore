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
    /// Duration in seconds.
    pub duration: f32,
    /// Elapsed time in seconds.
    pub elapsed: f32,
    /// Intensity (0.0-1.0).
    pub intensity: f32,
    /// Whether the burn is still active.
    pub active: bool,
}

impl ControlledBurn {
    pub fn new(origin: IVec3) -> Self {
        Self {
            origin,
            radius: 5.0,
            duration: 30.0,
            elapsed: 0.0,
            intensity: 0.7,
            active: true,
        }
    }

    pub fn new_with_params(origin: IVec3, radius: f32, duration: f32) -> Self {
        Self {
            origin,
            radius: radius.clamp(1.0, 20.0),
            duration,
            elapsed: 0.0,
            intensity: 0.7,
            active: true,
        }
    }

    pub fn update(&mut self, dt: f32) -> Option<ControlledBurnResult> {
        if !self.active {
            return None;
        }

        self.elapsed += dt;

        if self.elapsed >= self.duration {
            self.active = false;
            return Some(ControlledBurnResult {
                positions_affected: Vec::new(),
                expired: true,
            });
        }

        Some(ControlledBurnResult {
            positions_affected: self.affected_positions(),
            expired: false,
        })
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn remaining_time(&self) -> f32 {
        (self.duration - self.elapsed).max(0.0)
    }

    pub fn affected_positions(&self) -> Vec<IVec3> {
        let r = self.radius.ceil() as i32;
        let mut positions = Vec::new();
        for x in -r..=r {
            for z in -r..=r {
                let dx = x as f32;
                let dz = z as f32;
                if dx * dx + dz * dz <= self.radius * self.radius {
                    positions.push(IVec3::new(
                        self.origin.x + x,
                        self.origin.y,
                        self.origin.z + z,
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
    fn test_controlled_burn_default_radius() {
        let burn = ControlledBurn::new(IVec3::ZERO);
        assert_eq!(burn.radius, 5.0);
    }

    #[test]
    fn test_controlled_burn_configurable_radius() {
        let burn = ControlledBurn::new_with_params(IVec3::ZERO, 10.0, 60.0);
        assert_eq!(burn.radius, 10.0);
        assert_eq!(burn.duration, 60.0);
    }

    #[test]
    fn test_controlled_burn_radius_clamped() {
        let burn = ControlledBurn::new_with_params(IVec3::ZERO, 0.5, 30.0);
        assert_eq!(burn.radius, 1.0);
        let burn = ControlledBurn::new_with_params(IVec3::ZERO, 25.0, 30.0);
        assert_eq!(burn.radius, 20.0);
    }

    #[test]
    fn test_controlled_burn_expires_after_duration() {
        let mut burn = ControlledBurn::new(IVec3::ZERO);
        let result = burn.update(30.0);
        assert!(result.is_some());
        assert!(result.unwrap().expired);
        assert!(!burn.is_active());
    }

    #[test]
    fn test_controlled_burn_returns_none_when_expired() {
        let mut burn = ControlledBurn::new(IVec3::ZERO);
        burn.update(30.0);
        let result = burn.update(1.0);
        assert!(result.is_none());
    }

    #[test]
    fn test_controlled_burn_affected_positions_within_radius() {
        let burn = ControlledBurn::new_with_params(IVec3::ZERO, 2.0, 30.0);
        let positions = burn.affected_positions();
        // Radius 2 should include origin and nearby positions
        assert!(positions.contains(&IVec3::ZERO));
        assert!(positions.len() > 1);
        // All positions should be within radius
        for pos in &positions {
            let dx = (pos.x - 0).abs() as f32;
            let dz = (pos.z - 0).abs() as f32;
            assert!(dx * dx + dz * dz <= 4.0 + 0.5); // small tolerance for ceil
        }
    }

    #[test]
    fn test_controlled_burn_remaining_time() {
        let mut burn = ControlledBurn::new(IVec3::ZERO);
        burn.update(10.0);
        assert!((burn.remaining_time() - 20.0).abs() < 0.01);
    }

    #[test]
    fn test_multiple_burns_independent() {
        let mut burn1 = ControlledBurn::new(IVec3::new(0, 0, 0));
        let mut burn2 = ControlledBurn::new(IVec3::new(10, 0, 10));
        burn1.update(30.0);
        assert!(!burn1.is_active());
        assert!(burn2.is_active());
    }
}
