//! Firebreak trench structure that prevents infection crossing.

use glam::IVec3;

/// A firebreak trench that blocks infection spread.
#[derive(Debug, Clone)]
pub struct FirebreakTrench {
    /// All positions that are part of the trench.
    positions: Vec<IVec3>,
    /// Width of the trench.
    width: u32,
}

impl FirebreakTrench {
    /// Minimum reliable width.
    pub const RELIABLE_WIDTH: u32 = 3;
    /// Default width.
    pub const DEFAULT_WIDTH: u32 = 3;

    /// Create a new firebreak trench from start to end with the given width.
    #[must_use]
    pub fn new(start: IVec3, end: IVec3, width: u32) -> Self {
        let width = width.max(1);
        let positions = Self::generate_positions(start, end, width);
        Self { positions, width }
    }

    /// Generate all trench positions using Bresenham-like line algorithm.
    fn generate_positions(start: IVec3, end: IVec3, width: u32) -> Vec<IVec3> {
        let mut positions = Vec::new();
        let line_points = Self::bresenham_line(start, end);

        if line_points.is_empty() {
            return positions;
        }

        // Calculate perpendicular direction (in xz plane)
        let dx = end.x - start.x;
        let dz = end.z - start.z;

        // Perpendicular vector (rotated 90 degrees in xz plane)
        let (perp_x, perp_z) = if dx == 0 && dz == 0 {
            (1, 0)
        } else {
            // Normalize to unit-ish steps
            let len = ((dx * dx + dz * dz) as f32).sqrt();
            let nx = (-dz as f32 / len).round() as i32;
            let nz = (dx as f32 / len).round() as i32;
            if nx == 0 && nz == 0 {
                (1, 0)
            } else {
                (nx, nz)
            }
        };

        let half_width = (width / 2) as i32;

        for point in line_points {
            // Add positions perpendicular to the line
            for w in -(half_width)..=(half_width) {
                let pos = IVec3::new(
                    point.x + perp_x * w,
                    point.y,
                    point.z + perp_z * w,
                );
                if !positions.contains(&pos) {
                    positions.push(pos);
                }
            }
        }

        positions
    }

    /// Bresenham's line algorithm for integer positions (xz plane, preserves y).
    fn bresenham_line(start: IVec3, end: IVec3) -> Vec<IVec3> {
        let mut points = Vec::new();

        let dx = (end.x - start.x).abs();
        let dz = (end.z - start.z).abs();
        let sx = if start.x < end.x { 1 } else { -1 };
        let sz = if start.z < end.z { 1 } else { -1 };

        let mut x = start.x;
        let mut z = start.z;
        let y = start.y;

        if dx > dz {
            let mut err = dx / 2;
            while x != end.x {
                points.push(IVec3::new(x, y, z));
                err -= dz;
                if err < 0 {
                    z += sz;
                    err += dx;
                }
                x += sx;
            }
        } else {
            let mut err = dz / 2;
            while z != end.z {
                points.push(IVec3::new(x, y, z));
                err -= dx;
                if err < 0 {
                    x += sx;
                    err += dz;
                }
                z += sz;
            }
        }

        points.push(IVec3::new(end.x, y, end.z));
        points
    }

    /// Check if a position is inside the trench.
    #[must_use]
    pub fn is_in_trench(&self, pos: IVec3) -> bool {
        self.positions.contains(&pos)
    }

    /// Check if infection spread from one position to another is blocked by this trench.
    ///
    /// Returns true if:
    /// - Either position is in the trench, or
    /// - Any trench position is between the two positions (adjacency check)
    #[must_use]
    pub fn blocks_infection_spread(&self, from: IVec3, to: IVec3) -> bool {
        // If either position is in the trench, spread is blocked
        if self.is_in_trench(from) || self.is_in_trench(to) {
            return true;
        }

        // Check if any trench position is between from and to
        // For adjacent positions, check if trench is adjacent to both
        for trench_pos in &self.positions {
            if Self::is_between(from, to, *trench_pos) {
                return true;
            }
        }

        false
    }

    /// Check if a position is between two other positions (for adjacency blocking).
    fn is_between(from: IVec3, to: IVec3, check: IVec3) -> bool {
        // Check if the position is adjacent to both from and to
        let adj_from = Self::is_adjacent(from, check);
        let adj_to = Self::is_adjacent(to, check);

        if adj_from && adj_to {
            return true;
        }

        // Check if position is on the line between from and to
        let min_x = from.x.min(to.x);
        let max_x = from.x.max(to.x);
        let min_z = from.z.min(to.z);
        let max_z = from.z.max(to.z);

        check.x >= min_x && check.x <= max_x && check.z >= min_z && check.z <= max_z && check.y == from.y
    }

    /// Check if two positions are adjacent (within 1 block in xz plane).
    fn is_adjacent(a: IVec3, b: IVec3) -> bool {
        let dx = (a.x - b.x).abs();
        let dz = (a.z - b.z).abs();
        dx <= 1 && dz <= 1 && a.y == b.y
    }

    /// Get a reference to all trench positions.
    #[must_use]
    pub fn positions(&self) -> &[IVec3] {
        &self.positions
    }

    /// Check if the trench is reliable (width >= 3).
    #[must_use]
    pub fn is_reliable(&self) -> bool {
        self.width >= Self::RELIABLE_WIDTH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_firebreak_creates_correct_positions() {
        let trench = FirebreakTrench::new(
            IVec3::new(0, 0, 0),
            IVec3::new(5, 0, 0),
            3,
        );

        let positions = trench.positions();

        // Should have positions along the line
        assert!(!positions.is_empty());

        // Should include start and end area
        assert!(trench.is_in_trench(IVec3::new(0, 0, 0)));
        assert!(trench.is_in_trench(IVec3::new(5, 0, 0)));

        // Width should create perpendicular positions
        assert!(trench.is_in_trench(IVec3::new(2, 0, 1)));
        assert!(trench.is_in_trench(IVec3::new(2, 0, -1)));
    }

    #[test]
    fn test_firebreak_blocks_infection_across_trench() {
        let trench = FirebreakTrench::new(
            IVec3::new(5, 0, 0),
            IVec3::new(5, 0, 10),
            3,
        );

        // Infection trying to cross the trench should be blocked
        let from = IVec3::new(3, 0, 5);
        let to = IVec3::new(7, 0, 5);
        assert!(trench.blocks_infection_spread(from, to));

        // Movement along one side should not be blocked
        let from_same_side = IVec3::new(1, 0, 5);
        let to_same_side = IVec3::new(2, 0, 5);
        assert!(!trench.blocks_infection_spread(from_same_side, to_same_side));
    }

    #[test]
    fn test_firebreak_width_below_3_unreliable() {
        let narrow_trench = FirebreakTrench::new(
            IVec3::new(0, 0, 0),
            IVec3::new(10, 0, 0),
            2,
        );
        assert!(!narrow_trench.is_reliable());

        let very_narrow = FirebreakTrench::new(
            IVec3::new(0, 0, 0),
            IVec3::new(10, 0, 0),
            1,
        );
        assert!(!very_narrow.is_reliable());
    }

    #[test]
    fn test_firebreak_width_3_or_more_reliable() {
        let trench_3 = FirebreakTrench::new(
            IVec3::new(0, 0, 0),
            IVec3::new(10, 0, 0),
            3,
        );
        assert!(trench_3.is_reliable());

        let trench_5 = FirebreakTrench::new(
            IVec3::new(0, 0, 0),
            IVec3::new(10, 0, 0),
            5,
        );
        assert!(trench_5.is_reliable());
    }

    #[test]
    fn test_firebreak_detects_position_in_trench() {
        let trench = FirebreakTrench::new(
            IVec3::new(0, 5, 0),
            IVec3::new(10, 5, 0),
            3,
        );

        // Positions in trench
        assert!(trench.is_in_trench(IVec3::new(5, 5, 0)));

        // Position outside trench
        assert!(!trench.is_in_trench(IVec3::new(5, 5, 10)));
        assert!(!trench.is_in_trench(IVec3::new(5, 0, 0))); // Different y
    }
}
