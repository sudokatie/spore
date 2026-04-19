//! Firebreak trench structures that prevent infection spread.

use glam::IVec3;

/// A trench that blocks infection from crossing.
#[derive(Debug, Clone)]
pub struct FirebreakTrench {
    /// All positions that make up the trench.
    positions: Vec<IVec3>,
    /// Width of the trench (minimum 3 for reliability).
    width: u32,
}

impl FirebreakTrench {
    /// Create a firebreak trench from start to end with given width.
    pub fn new(start: IVec3, end: IVec3, width: u32) -> Self {
        let positions = generate_trench_positions(start, end, width);
        Self { positions, width }
    }

    /// Check if a position is within the trench.
    pub fn is_in_trench(&self, pos: IVec3) -> bool {
        self.positions.contains(&pos)
    }

    /// Check if infection spread from one position to another is blocked by this trench.
    pub fn blocks_infection_spread(&self, from: IVec3, to: IVec3) -> bool {
        // If either position is in the trench, spread is blocked
        if self.is_in_trench(from) || self.is_in_trench(to) {
            return true;
        }

        // Check if any trench position is adjacent to both from and to (between them)
        let direction = to - from;
        for &trench_pos in &self.positions {
            let to_trench = trench_pos - from;
            // If trench position is adjacent to 'from' in the direction of 'to'
            if to_trench.x.abs() <= 1 && to_trench.y.abs() <= 1 && to_trench.z.abs() <= 1 {
                // Check if it's roughly between from and to
                let dot = to_trench.x * direction.x + to_trench.y * direction.y + to_trench.z * direction.z;
                if dot > 0 {
                    return true;
                }
            }
        }

        false
    }

    /// Get all positions in the trench.
    pub fn positions(&self) -> &[IVec3] {
        &self.positions
    }

    /// Whether this trench is wide enough to be reliable (width >= 3).
    pub fn is_reliable(&self) -> bool {
        self.width >= 3
    }
}

/// Generate positions for a trench from start to end with given width.
fn generate_trench_positions(start: IVec3, end: IVec3, width: u32) -> Vec<IVec3> {
    let mut positions = Vec::new();
    let half_width = (width as i32) / 2;

    // Bresenham-like line from start to end on xz plane
    let dx = (end.x - start.x).abs();
    let dz = (end.z - start.z).abs();
    let sx: i32 = if start.x < end.x { 1 } else { -1 };
    let sz: i32 = if start.z < end.z { 1 } else { -1 };

    let mut x = start.x;
    let mut z = start.z;

    if dx > dz {
        let mut err = dx / 2;
        while x != end.x {
            add_width_positions(&mut positions, x, start.y, z, half_width, dx, dz, sx, sz);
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
            add_width_positions(&mut positions, x, start.y, z, half_width, dx, dz, sx, sz);
            err -= dx;
            if err < 0 {
                x += sx;
                err += dz;
            }
            z += sz;
        }
    }

    // Add end position
    add_width_positions(&mut positions, end.x, end.y, end.z, half_width, dx, dz, sx, sz);

    // Deduplicate
    positions.sort_by_key(|p| (p.x, p.y, p.z));
    positions.dedup();

    positions
}

/// Add positions perpendicular to the line direction for width.
fn add_width_positions(
    positions: &mut Vec<IVec3>,
    x: i32,
    y: i32,
    z: i32,
    half_width: i32,
    dx: i32,
    _dz: i32,
    _sx: i32,
    _sz: i32,
) {
    // Perpendicular direction: if line is mostly along X, expand along Z; vice versa
    if dx > 0 {
        for dz in -half_width..=half_width {
            positions.push(IVec3::new(x, y, z + dz));
        }
    } else {
        for ddx in -half_width..=half_width {
            positions.push(IVec3::new(x + ddx, y, z));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_firebreak_creates_positions() {
        let trench = FirebreakTrench::new(IVec3::new(0, 0, 0), IVec3::new(5, 0, 0), 3);
        assert!(!trench.positions().is_empty());
    }

    #[test]
    fn test_firebreak_blocks_infection_across() {
        let trench = FirebreakTrench::new(IVec3::new(0, 0, 0), IVec3::new(0, 0, 10), 3);
        // Infection trying to cross from one side to the other
        assert!(trench.blocks_infection_spread(IVec3::new(-2, 0, 5), IVec3::new(2, 0, 5)));
    }

    #[test]
    fn test_firebreak_width_below_3_unreliable() {
        let trench = FirebreakTrench::new(IVec3::ZERO, IVec3::new(5, 0, 0), 2);
        assert!(!trench.is_reliable());
    }

    #[test]
    fn test_firebreak_width_3_reliable() {
        let trench = FirebreakTrench::new(IVec3::ZERO, IVec3::new(5, 0, 0), 3);
        assert!(trench.is_reliable());
    }

    #[test]
    fn test_firebreak_detects_position_in_trench() {
        let trench = FirebreakTrench::new(IVec3::ZERO, IVec3::new(5, 0, 0), 3);
        assert!(trench.is_in_trench(IVec3::ZERO));
    }
}
