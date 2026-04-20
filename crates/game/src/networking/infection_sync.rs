//! Network synchronization for infection state.
//!
//! Serialization and deserialization of infection data for multiplayer.
//! Includes containment roles and shared quarantine zone management.

use std::collections::HashMap;

use glam::IVec3;
use serde::{Deserialize, Serialize};

/// Containment role for cooperative multiplayer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContainmentRole {
    /// Burner - fire-based containment specialist.
    Burner,
    /// Chemist - fungicide and treatment specialist.
    Chemist,
    /// Builder - quarantine zone construction.
    Builder,
}

impl ContainmentRole {
    /// Get the role name.
    #[must_use]
    pub fn name(&self) -> &str {
        match self {
            ContainmentRole::Burner => "Burner",
            ContainmentRole::Chemist => "Chemist",
            ContainmentRole::Builder => "Builder",
        }
    }

    /// Get the primary tool type for this role.
    #[must_use]
    pub fn primary_tool(&self) -> &str {
        match self {
            ContainmentRole::Burner => "flamethrower",
            ContainmentRole::Chemist => "fungicide_grenade",
            ContainmentRole::Builder => "firebreak_kit",
        }
    }

    /// Get effectiveness bonus for related actions (0.0 to 0.5).
    #[must_use]
    pub fn effectiveness_bonus(&self) -> f32 {
        0.25
    }
}

impl std::fmt::Display for ContainmentRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl Default for ContainmentRole {
    fn default() -> Self {
        ContainmentRole::Builder
    }
}

/// Shared resource pool for quarantine zone maintenance.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SharedResourcePool {
    /// Available fungicide units.
    pub fungicide: u32,
    /// Available fuel for burning.
    pub fuel: u32,
    /// Available building materials for firebreaks.
    pub building_materials: u32,
    /// Total contributions made by all players.
    pub total_contributions: u32,
}

impl SharedResourcePool {
    /// Create a new empty resource pool.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Contribute resources to the pool.
    pub fn contribute(&mut self, fungicide: u32, fuel: u32, materials: u32) {
        self.fungicide += fungicide;
        self.fuel += fuel;
        self.building_materials += materials;
        self.total_contributions += fungicide + fuel + materials;
    }

    /// Try to consume resources. Returns true if successful.
    pub fn consume(&mut self, fungicide: u32, fuel: u32, materials: u32) -> bool {
        if self.fungicide >= fungicide && self.fuel >= fuel && self.building_materials >= materials {
            self.fungicide -= fungicide;
            self.fuel -= fuel;
            self.building_materials -= materials;
            true
        } else {
            false
        }
    }
}

/// Named quarantine zone for cooperative containment.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NamedQuarantineZone {
    /// Zone name (player-assigned).
    pub name: String,
    /// Zone center position.
    pub center: IVec3,
    /// Zone radius in chunks.
    pub radius: u32,
    /// Player who created the zone.
    pub creator_id: u64,
    /// Alert enabled.
    pub alert_enabled: bool,
}

impl NamedQuarantineZone {
    /// Create a new named quarantine zone.
    #[must_use]
    pub fn new(name: String, center: IVec3, radius: u32, creator_id: u64) -> Self {
        Self {
            name,
            center,
            radius,
            creator_id,
            alert_enabled: true,
        }
    }

    /// Check if a position is within this zone.
    #[must_use]
    pub fn contains(&self, pos: IVec3) -> bool {
        let dx = (pos.x - self.center.x).unsigned_abs();
        let dz = (pos.z - self.center.z).unsigned_abs();
        dx <= self.radius && dz <= self.radius
    }
}

/// Containment specialist state for network sync.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContainmentState {
    /// Player ID.
    pub player_id: u64,
    /// Assigned role.
    pub role: ContainmentRole,
    /// Current zone assignment (if any).
    pub assigned_zone: Option<String>,
}

impl ContainmentState {
    /// Create a new containment state.
    #[must_use]
    pub fn new(player_id: u64, role: ContainmentRole) -> Self {
        Self {
            player_id,
            role,
            assigned_zone: None,
        }
    }

    /// Assign to a quarantine zone.
    pub fn assign_zone(&mut self, zone_name: String) {
        self.assigned_zone = Some(zone_name);
    }

    /// Remove zone assignment.
    pub fn unassign_zone(&mut self) {
        self.assigned_zone = None;
    }
}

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

    #[test]
    fn test_containment_role_names() {
        assert_eq!(ContainmentRole::Burner.name(), "Burner");
        assert_eq!(ContainmentRole::Chemist.name(), "Chemist");
        assert_eq!(ContainmentRole::Builder.name(), "Builder");
    }

    #[test]
    fn test_containment_role_tools() {
        assert_eq!(ContainmentRole::Burner.primary_tool(), "flamethrower");
        assert_eq!(ContainmentRole::Chemist.primary_tool(), "fungicide_grenade");
        assert_eq!(ContainmentRole::Builder.primary_tool(), "firebreak_kit");
    }

    #[test]
    fn test_containment_role_effectiveness() {
        assert!((ContainmentRole::Burner.effectiveness_bonus() - 0.25).abs() < f32::EPSILON);
    }

    #[test]
    fn test_containment_role_display() {
        assert_eq!(format!("{}", ContainmentRole::Burner), "Burner");
    }

    #[test]
    fn test_containment_role_default() {
        assert_eq!(ContainmentRole::default(), ContainmentRole::Builder);
    }

    #[test]
    fn test_shared_resource_pool_new() {
        let pool = SharedResourcePool::new();
        assert_eq!(pool.fungicide, 0);
        assert_eq!(pool.fuel, 0);
    }

    #[test]
    fn test_shared_resource_pool_contribute() {
        let mut pool = SharedResourcePool::new();
        pool.contribute(10, 5, 20);
        assert_eq!(pool.fungicide, 10);
        assert_eq!(pool.fuel, 5);
        assert_eq!(pool.building_materials, 20);
        assert_eq!(pool.total_contributions, 35);
    }

    #[test]
    fn test_shared_resource_pool_consume() {
        let mut pool = SharedResourcePool::new();
        pool.contribute(10, 5, 20);
        assert!(pool.consume(3, 2, 10));
        assert_eq!(pool.fungicide, 7);
        assert_eq!(pool.fuel, 3);
    }

    #[test]
    fn test_shared_resource_pool_consume_insufficient() {
        let mut pool = SharedResourcePool::new();
        pool.contribute(1, 1, 1);
        assert!(!pool.consume(5, 0, 0));
    }

    #[test]
    fn test_named_quarantine_zone_contains() {
        let zone = NamedQuarantineZone::new("alpha".to_string(), IVec3::new(0, 0, 0), 3, 1);
        assert!(zone.contains(IVec3::new(2, 0, 2)));
        assert!(!zone.contains(IVec3::new(4, 0, 0)));
    }

    #[test]
    fn test_named_quarantine_zone_alert() {
        let zone = NamedQuarantineZone::new("bravo".to_string(), IVec3::ZERO, 5, 1);
        assert!(zone.alert_enabled);
    }

    #[test]
    fn test_containment_state_new() {
        let state = ContainmentState::new(1, ContainmentRole::Burner);
        assert_eq!(state.player_id, 1);
        assert_eq!(state.role, ContainmentRole::Burner);
        assert!(state.assigned_zone.is_none());
    }

    #[test]
    fn test_containment_state_assign_zone() {
        let mut state = ContainmentState::new(1, ContainmentRole::Chemist);
        state.assign_zone("alpha".to_string());
        assert_eq!(state.assigned_zone, Some("alpha".to_string()));
    }

    #[test]
    fn test_containment_state_unassign_zone() {
        let mut state = ContainmentState::new(1, ContainmentRole::Builder);
        state.assign_zone("beta".to_string());
        state.unassign_zone();
        assert!(state.assigned_zone.is_none());
    }
}
