//! Network synchronization for infection state.
//!
//! Serialization and deserialization of infection data for multiplayer.

use std::collections::HashMap;

use glam::IVec3;

/// Network synchronization for infection chunk state.
#[derive(Debug, Clone, Default)]
pub struct InfectionSync {
    _private: (),
}

impl InfectionSync {
    /// Creates a new infection sync handler.
    #[must_use]
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Serializes chunk infection state to bytes.
    ///
    /// Format: [count: u32][pos_x: i32, pos_y: i32, pos_z: i32, state: u8]...
    #[must_use]
    pub fn serialize_chunk_state(&self, blocks: &HashMap<IVec3, u8>) -> Vec<u8> {
        let mut data = Vec::with_capacity(4 + blocks.len() * 13);

        // Write count
        let count = blocks.len() as u32;
        data.extend_from_slice(&count.to_le_bytes());

        // Write each block
        for (pos, state) in blocks {
            data.extend_from_slice(&pos.x.to_le_bytes());
            data.extend_from_slice(&pos.y.to_le_bytes());
            data.extend_from_slice(&pos.z.to_le_bytes());
            data.push(*state);
        }

        data
    }

    /// Deserializes chunk infection state from bytes.
    ///
    /// Returns empty map if data is malformed.
    #[must_use]
    pub fn deserialize_chunk_state(&self, data: &[u8]) -> HashMap<IVec3, u8> {
        let mut result = HashMap::new();

        if data.len() < 4 {
            return result;
        }

        let count = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
        let mut offset = 4;

        for _ in 0..count {
            if offset + 13 > data.len() {
                break;
            }

            let x = i32::from_le_bytes([
                data[offset],
                data[offset + 1],
                data[offset + 2],
                data[offset + 3],
            ]);
            let y = i32::from_le_bytes([
                data[offset + 4],
                data[offset + 5],
                data[offset + 6],
                data[offset + 7],
            ]);
            let z = i32::from_le_bytes([
                data[offset + 8],
                data[offset + 9],
                data[offset + 10],
                data[offset + 11],
            ]);
            let state = data[offset + 12];

            result.insert(IVec3::new(x, y, z), state);
            offset += 13;
        }

        result
    }

    /// Serializes quarantine zone data to bytes.
    ///
    /// Format: [count: u32][name_len: u16, name: [u8], percentage: f32]...
    #[must_use]
    pub fn serialize_quarantine_zones(&self, zones: &[(String, f32)]) -> Vec<u8> {
        let mut data = Vec::new();

        // Write count
        let count = zones.len() as u32;
        data.extend_from_slice(&count.to_le_bytes());

        // Write each zone
        for (name, percentage) in zones {
            let name_bytes = name.as_bytes();
            let name_len = name_bytes.len().min(u16::MAX as usize) as u16;

            data.extend_from_slice(&name_len.to_le_bytes());
            data.extend_from_slice(&name_bytes[..name_len as usize]);
            data.extend_from_slice(&percentage.to_le_bytes());
        }

        data
    }

    /// Deserializes quarantine zone data from bytes.
    ///
    /// Returns empty vector if data is malformed.
    #[must_use]
    pub fn deserialize_quarantine_zones(&self, data: &[u8]) -> Vec<(String, f32)> {
        let mut result = Vec::new();

        if data.len() < 4 {
            return result;
        }

        let count = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
        let mut offset = 4;

        for _ in 0..count {
            if offset + 2 > data.len() {
                break;
            }

            let name_len = u16::from_le_bytes([data[offset], data[offset + 1]]) as usize;
            offset += 2;

            if offset + name_len + 4 > data.len() {
                break;
            }

            let name = String::from_utf8_lossy(&data[offset..offset + name_len]).to_string();
            offset += name_len;

            let percentage = f32::from_le_bytes([
                data[offset],
                data[offset + 1],
                data[offset + 2],
                data[offset + 3],
            ]);
            offset += 4;

            result.push((name, percentage));
        }

        result
    }

    /// Calculates delta between two chunk states for efficient sync.
    #[must_use]
    pub fn calculate_delta(
        &self,
        old_state: &HashMap<IVec3, u8>,
        new_state: &HashMap<IVec3, u8>,
    ) -> HashMap<IVec3, u8> {
        let mut delta = HashMap::new();

        for (pos, state) in new_state {
            if old_state.get(pos) != Some(state) {
                delta.insert(*pos, *state);
            }
        }

        delta
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_serialize_empty_chunk() {
        let sync = InfectionSync::new();
        let blocks = HashMap::new();

        let data = sync.serialize_chunk_state(&blocks);

        assert_eq!(data.len(), 4);
        assert_eq!(&data[..4], &[0, 0, 0, 0]);
    }

    #[test]
    fn test_roundtrip_chunk_state() {
        let sync = InfectionSync::new();
        let mut blocks = HashMap::new();
        blocks.insert(IVec3::new(1, 2, 3), 1);
        blocks.insert(IVec3::new(-5, 10, 100), 3);

        let data = sync.serialize_chunk_state(&blocks);
        let result = sync.deserialize_chunk_state(&data);

        assert_eq!(result.len(), 2);
        assert_eq!(result.get(&IVec3::new(1, 2, 3)), Some(&1));
        assert_eq!(result.get(&IVec3::new(-5, 10, 100)), Some(&3));
    }

    #[test]
    fn test_deserialize_malformed_data() {
        let sync = InfectionSync::new();

        let result = sync.deserialize_chunk_state(&[]);
        assert!(result.is_empty());

        let result = sync.deserialize_chunk_state(&[1, 0, 0]);
        assert!(result.is_empty());
    }

    #[test]
    fn test_serialize_empty_zones() {
        let sync = InfectionSync::new();
        let zones: Vec<(String, f32)> = vec![];

        let data = sync.serialize_quarantine_zones(&zones);

        assert_eq!(data.len(), 4);
    }

    #[test]
    fn test_roundtrip_quarantine_zones() {
        let sync = InfectionSync::new();
        let zones = vec![
            ("Alpha Sector".to_string(), 75.5),
            ("Beta Zone".to_string(), 45.0),
        ];

        let data = sync.serialize_quarantine_zones(&zones);
        let result = sync.deserialize_quarantine_zones(&data);

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].0, "Alpha Sector");
        assert!((result[0].1 - 75.5).abs() < f32::EPSILON);
        assert_eq!(result[1].0, "Beta Zone");
    }

    #[test]
    fn test_deserialize_malformed_zones() {
        let sync = InfectionSync::new();

        let result = sync.deserialize_quarantine_zones(&[]);
        assert!(result.is_empty());
    }

    #[test]
    fn test_calculate_delta_no_changes() {
        let sync = InfectionSync::new();
        let mut state = HashMap::new();
        state.insert(IVec3::new(0, 0, 0), 1);

        let delta = sync.calculate_delta(&state, &state);

        assert!(delta.is_empty());
    }

    #[test]
    fn test_calculate_delta_new_blocks() {
        let sync = InfectionSync::new();
        let old_state = HashMap::new();
        let mut new_state = HashMap::new();
        new_state.insert(IVec3::new(0, 0, 0), 1);

        let delta = sync.calculate_delta(&old_state, &new_state);

        assert_eq!(delta.len(), 1);
        assert_eq!(delta.get(&IVec3::new(0, 0, 0)), Some(&1));
    }

    #[test]
    fn test_calculate_delta_changed_state() {
        let sync = InfectionSync::new();
        let mut old_state = HashMap::new();
        old_state.insert(IVec3::new(0, 0, 0), 1);

        let mut new_state = HashMap::new();
        new_state.insert(IVec3::new(0, 0, 0), 2);

        let delta = sync.calculate_delta(&old_state, &new_state);

        assert_eq!(delta.len(), 1);
        assert_eq!(delta.get(&IVec3::new(0, 0, 0)), Some(&2));
    }
}
