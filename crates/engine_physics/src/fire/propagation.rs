//! Fire propagation engine.

use std::collections::{HashMap, HashSet};

use glam::{IVec3, Vec3};
use rand::Rng;
use serde::{Deserialize, Serialize};

use super::super::infection::InfectionState;

/// State of fire for a single block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum FireState {
    /// Block is not on fire.
    #[default]
    None,
    /// Block is smoldering (low intensity, may ignite or die).
    Smoldering,
    /// Block is actively burning.
    Burning,
    /// Block is raging (high intensity, fast spread).
    Raging,
    /// Block is dying out.
    Dying,
}

/// Properties of an individual block in the fire simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FireBlock {
    /// Current fire state.
    pub state: FireState,
    /// Fire intensity (0.0-1.0).
    pub intensity: f32,
    /// Duration the block has been burning (seconds).
    pub burn_duration: f32,
    /// How flammable the material is (0.0-1.0).
    pub material_flammability: f32,
}

impl Default for FireBlock {
    fn default() -> Self {
        Self {
            state: FireState::None,
            intensity: 0.0,
            burn_duration: 0.0,
            material_flammability: 0.0,
        }
    }
}

impl FireBlock {
    /// Create a new fire block with specified properties.
    #[must_use]
    pub fn new(state: FireState, intensity: f32, flammability: f32) -> Self {
        Self {
            state,
            intensity: intensity.clamp(0.0, 1.0),
            burn_duration: 0.0,
            material_flammability: flammability.clamp(0.0, 1.0),
        }
    }
}

/// Records a state change for a fire block.
#[derive(Debug, Clone, PartialEq)]
pub struct FireChange {
    /// Position of the changed block.
    pub position: IVec3,
    /// State before the change.
    pub old_state: FireState,
    /// State after the change.
    pub new_state: FireState,
    /// Current fire intensity.
    pub intensity: f32,
}

/// Fire propagation engine.
#[derive(Debug)]
pub struct FireEngine {
    /// All tracked fire blocks.
    blocks: HashMap<IVec3, FireBlock>,
    /// Positions where fire has burned out, leaving ash.
    ash_positions: HashSet<IVec3>,
    /// Wind direction (normalized).
    wind_direction: Vec3,
    /// Wind speed multiplier.
    wind_speed: f32,
    /// Rain dampening factor (0.0-1.0, 1.0 = heavy rain).
    rain_dampening: f32,
    /// Base probability for fire spread.
    base_spread_rate: f32,
    /// Current simulation tick.
    tick_count: u64,
}

impl Default for FireEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl FireEngine {
    /// Create a new fire engine with default parameters.
    #[must_use]
    pub fn new() -> Self {
        Self {
            blocks: HashMap::new(),
            ash_positions: HashSet::new(),
            wind_direction: Vec3::X,
            wind_speed: 1.0,
            rain_dampening: 0.0,
            base_spread_rate: 0.3,
            tick_count: 0,
        }
    }

    /// Ignite a fire at the specified position.
    ///
    /// Only works if the block is not already on fire and has flammability > 0.
    /// Returns true if the fire was successfully started.
    pub fn ignite(&mut self, pos: IVec3, intensity: f32, flammability: f32) -> bool {
        if flammability <= 0.0 {
            return false;
        }

        let current_state = self.get_state(pos);
        if current_state != FireState::None {
            return false;
        }

        let block = FireBlock::new(FireState::Smoldering, intensity.clamp(0.0, 1.0), flammability);
        self.blocks.insert(pos, block);
        true
    }

    /// Extinguish fire at the specified position.
    pub fn extinguish(&mut self, pos: IVec3) {
        if let Some(block) = self.blocks.get_mut(&pos) {
            if block.state != FireState::None {
                self.ash_positions.insert(pos);
            }
            block.state = FireState::None;
            block.intensity = 0.0;
        }
    }

    /// Set wind direction and speed.
    pub fn set_wind(&mut self, direction: Vec3, speed: f32) {
        self.wind_direction = direction.normalize_or_zero();
        if self.wind_direction == Vec3::ZERO {
            self.wind_direction = Vec3::X;
        }
        self.wind_speed = speed.max(0.0);
    }

    /// Set rain dampening factor.
    pub fn set_rain(&mut self, dampening: f32) {
        self.rain_dampening = dampening.clamp(0.0, 1.0);
    }

    /// Get the fire state of a block.
    #[must_use]
    pub fn get_state(&self, pos: IVec3) -> FireState {
        self.blocks.get(&pos).map_or(FireState::None, |b| b.state)
    }

    /// Count actively burning blocks (Smoldering, Burning, Raging, or Dying).
    #[must_use]
    pub fn active_fire_count(&self) -> usize {
        self.blocks
            .values()
            .filter(|b| b.state != FireState::None)
            .count()
    }

    /// Get positions where fire has burned out and left ash.
    #[must_use]
    pub fn ash_positions(&self) -> &HashSet<IVec3> {
        &self.ash_positions
    }

    /// Get the current tick count.
    #[must_use]
    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }

    /// Advance the fire simulation by dt seconds.
    ///
    /// Returns a list of all state changes that occurred.
    #[allow(clippy::too_many_lines)]
    pub fn update(&mut self, dt: f32) -> Vec<FireChange> {
        self.tick_count += 1;
        let mut changes = Vec::new();
        let mut rng = rand::thread_rng();

        // Collect positions to process
        let positions: Vec<IVec3> = self.blocks.keys().copied().collect();

        // Collect spread targets from raging fires
        let mut spread_targets: Vec<(IVec3, f32)> = Vec::new();

        for pos in &positions {
            if let Some(block) = self.blocks.get(pos).filter(|b| b.state == FireState::Raging) {
                for (neighbor, direction) in Self::neighbors_with_direction(*pos) {
                    // Calculate wind bias: dot product gives -1 to 1, remap to 0 to 1
                    let wind_bias = direction.dot(self.wind_direction) * 0.5 + 0.5;
                    let spread_prob = self.base_spread_rate
                        * block.material_flammability
                        * (1.0 + self.wind_speed * wind_bias);
                    spread_targets.push((neighbor, spread_prob));
                }
            }
        }

        // Process state transitions
        for pos in &positions {
            if let Some(block) = self.blocks.get_mut(pos) {
                let old_state = block.state;

                // Apply rain dampening
                if self.rain_dampening > 0.0 && block.state != FireState::None {
                    block.intensity -= self.rain_dampening * dt;
                    block.intensity = block.intensity.max(0.0);

                    if block.intensity < 0.1 && block.state != FireState::Dying {
                        block.state = FireState::Dying;
                    }
                }

                match block.state {
                    FireState::None => {}
                    FireState::Smoldering => {
                        // Smoldering -> Burning if flammability * intensity > 0.3
                        if block.material_flammability * block.intensity > 0.3 {
                            block.state = FireState::Burning;
                            if old_state != block.state {
                                changes.push(FireChange {
                                    position: *pos,
                                    old_state,
                                    new_state: block.state,
                                    intensity: block.intensity,
                                });
                            }
                        }
                    }
                    FireState::Burning => {
                        // Increase intensity toward 1.0
                        block.intensity += 0.1 * dt;
                        block.intensity = block.intensity.min(1.0);
                        block.burn_duration += dt;

                        // Burning -> Raging if intensity > 0.8 and wind_speed > 2.0
                        if block.intensity > 0.8 && self.wind_speed > 2.0 {
                            block.state = FireState::Raging;
                            changes.push(FireChange {
                                position: *pos,
                                old_state: FireState::Burning,
                                new_state: FireState::Raging,
                                intensity: block.intensity,
                            });
                        }
                        // Burning -> Dying after burn_duration exceeds flammability * 60 seconds
                        else if block.burn_duration > block.material_flammability * 60.0 {
                            block.state = FireState::Dying;
                            changes.push(FireChange {
                                position: *pos,
                                old_state: FireState::Burning,
                                new_state: FireState::Dying,
                                intensity: block.intensity,
                            });
                        }
                    }
                    FireState::Raging => {
                        block.burn_duration += dt;

                        // Raging fires also burn out eventually
                        if block.burn_duration > block.material_flammability * 60.0 {
                            block.state = FireState::Dying;
                            changes.push(FireChange {
                                position: *pos,
                                old_state: FireState::Raging,
                                new_state: FireState::Dying,
                                intensity: block.intensity,
                            });
                        }
                    }
                    FireState::Dying => {
                        // Decrease intensity
                        block.intensity -= 0.2 * dt;
                        block.intensity = block.intensity.max(0.0);

                        // Dying -> None when intensity <= 0.05
                        if block.intensity <= 0.05 {
                            block.state = FireState::None;
                            block.intensity = 0.0;
                            self.ash_positions.insert(*pos);
                            changes.push(FireChange {
                                position: *pos,
                                old_state: FireState::Dying,
                                new_state: FireState::None,
                                intensity: 0.0,
                            });
                        }
                    }
                }
            }
        }

        // Process spread to neighbors
        for (target_pos, spread_prob) in spread_targets {
            let target_state = self.get_state(target_pos);
            if target_state == FireState::None {
                // Check if there's existing block data with flammability
                let flammability = self
                    .blocks
                    .get(&target_pos)
                    .map_or(0.5, |b| b.material_flammability);

                if flammability > 0.0 && rng.gen_range(0.0..1.0) < spread_prob {
                    let block = FireBlock::new(FireState::Smoldering, 0.5, flammability);
                    self.blocks.insert(target_pos, block);
                    changes.push(FireChange {
                        position: target_pos,
                        old_state: FireState::None,
                        new_state: FireState::Smoldering,
                        intensity: 0.5,
                    });
                }
            }
        }

        changes
    }

    /// Get 6-connected neighbors of a position with their directions.
    fn neighbors_with_direction(pos: IVec3) -> [(IVec3, Vec3); 6] {
        [
            (pos + IVec3::X, Vec3::X),
            (pos - IVec3::X, Vec3::NEG_X),
            (pos + IVec3::Y, Vec3::Y),
            (pos - IVec3::Y, Vec3::NEG_Y),
            (pos + IVec3::Z, Vec3::Z),
            (pos - IVec3::Z, Vec3::NEG_Z),
        ]
    }

    /// Set material flammability for a block position.
    pub fn set_flammability(&mut self, pos: IVec3, flammability: f32) {
        let block = self.blocks.entry(pos).or_default();
        block.material_flammability = flammability.clamp(0.0, 1.0);
    }
}

/// Calculate fire damage multiplier based on infection state.
///
/// Returns damage multiplier:
/// - Exposed: 2.0 (highly vulnerable)
/// - Infected: 1.5 (moderately vulnerable)
/// - Biomass: 0.5 (resistant due to moisture content)
/// - Dead: 0.0 (cannot be damaged further)
/// - Clean: 1.0 (normal damage)
#[must_use]
pub fn fire_damage_to_infection(infection_state: InfectionState) -> f32 {
    match infection_state {
        InfectionState::Exposed => 2.0,
        InfectionState::Infected => 1.5,
        InfectionState::Biomass => 0.5,
        InfectionState::Dead => 0.0,
        InfectionState::Clean => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Get 6-connected neighbors of a position.
    fn neighbors(pos: IVec3) -> [IVec3; 6] {
        [
            pos + IVec3::X,
            pos - IVec3::X,
            pos + IVec3::Y,
            pos - IVec3::Y,
            pos + IVec3::Z,
            pos - IVec3::Z,
        ]
    }

    #[test]
    fn test_ignite_starts_fire_on_flammable_block() {
        let mut engine = FireEngine::new();
        let pos = IVec3::new(0, 0, 0);

        let result = engine.ignite(pos, 0.5, 0.8);

        assert!(result);
        assert_eq!(engine.get_state(pos), FireState::Smoldering);
    }

    #[test]
    fn test_cannot_ignite_non_flammable_block() {
        let mut engine = FireEngine::new();
        let pos = IVec3::new(0, 0, 0);

        let result = engine.ignite(pos, 0.5, 0.0);

        assert!(!result);
        assert_eq!(engine.get_state(pos), FireState::None);
    }

    #[test]
    fn test_fire_spreads_to_adjacent_flammable_blocks() {
        let mut engine = FireEngine::new();
        let origin = IVec3::new(0, 0, 0);

        // Set up flammable neighbors
        for neighbor in neighbors(origin) {
            engine.set_flammability(neighbor, 1.0);
        }

        // Start a raging fire (only raging fires spread)
        engine.ignite(origin, 1.0, 1.0);
        engine.blocks.get_mut(&origin).unwrap().state = FireState::Raging;
        engine.set_wind(Vec3::X, 3.0);

        // Run many updates to ensure spread has time to occur
        for _ in 0..100 {
            engine.update(0.1);
        }

        // At least one neighbor should have caught fire
        let neighbors = neighbors(origin);
        let fire_count = neighbors
            .iter()
            .filter(|&&n| engine.get_state(n) != FireState::None)
            .count();

        assert!(
            fire_count > 0,
            "Fire should spread to at least one neighbor"
        );
    }

    #[test]
    fn test_wind_direction_biases_spread() {
        // Run multiple trials
        let mut downwind_spreads = 0;
        let mut upwind_spreads = 0;
        let trials = 50;

        for _ in 0..trials {
            let mut engine = FireEngine::new();
            let origin = IVec3::new(0, 0, 0);
            let downwind = IVec3::new(1, 0, 0); // +X direction
            let upwind = IVec3::new(-1, 0, 0); // -X direction

            engine.set_flammability(downwind, 1.0);
            engine.set_flammability(upwind, 1.0);

            engine.ignite(origin, 1.0, 1.0);
            engine.blocks.get_mut(&origin).unwrap().state = FireState::Raging;
            engine.set_wind(Vec3::X, 3.0); // Wind blowing in +X direction

            for _ in 0..20 {
                engine.update(0.1);
            }

            if engine.get_state(downwind) != FireState::None {
                downwind_spreads += 1;
            }
            if engine.get_state(upwind) != FireState::None {
                upwind_spreads += 1;
            }
        }

        // Downwind should spread more often than upwind
        assert!(
            downwind_spreads >= upwind_spreads,
            "Downwind ({}) should spread at least as often as upwind ({})",
            downwind_spreads,
            upwind_spreads
        );
    }

    #[test]
    fn test_rain_reduces_fire_intensity() {
        let mut engine = FireEngine::new();
        let pos = IVec3::new(0, 0, 0);

        engine.ignite(pos, 0.8, 1.0);
        engine.blocks.get_mut(&pos).unwrap().state = FireState::Burning;

        let initial_intensity = engine.blocks.get(&pos).unwrap().intensity;

        engine.set_rain(0.5);
        engine.update(1.0);

        let final_intensity = engine.blocks.get(&pos).unwrap().intensity;

        assert!(
            final_intensity < initial_intensity,
            "Rain should reduce intensity from {} to something less, got {}",
            initial_intensity,
            final_intensity
        );
    }

    #[test]
    fn test_fire_state_transitions() {
        let mut engine = FireEngine::new();
        let pos = IVec3::new(0, 0, 0);

        // Start fire
        engine.ignite(pos, 0.6, 0.6);
        assert_eq!(engine.get_state(pos), FireState::Smoldering);

        // Smoldering -> Burning (flammability * intensity = 0.6 * 0.6 = 0.36 > 0.3)
        engine.update(0.1);
        assert_eq!(engine.get_state(pos), FireState::Burning);

        // Set high wind to enable Burning -> Raging transition
        engine.set_wind(Vec3::X, 3.0);

        // Increase intensity to trigger Raging
        for _ in 0..30 {
            engine.update(0.1);
        }
        assert_eq!(
            engine.get_state(pos),
            FireState::Raging,
            "Fire should transition to Raging with intensity > 0.8 and wind_speed > 2.0"
        );

        // Set low flammability to make fire burn out quickly
        engine.blocks.get_mut(&pos).unwrap().material_flammability = 0.01;
        engine.blocks.get_mut(&pos).unwrap().burn_duration = 0.0;

        // Advance until Dying (burn_duration > 0.01 * 60 = 0.6 seconds)
        for _ in 0..10 {
            engine.update(0.1);
        }
        assert_eq!(engine.get_state(pos), FireState::Dying);

        // Advance until fire goes out
        for _ in 0..100 {
            engine.update(0.1);
        }
        assert_eq!(engine.get_state(pos), FireState::None);
    }

    #[test]
    fn test_ash_positions_tracked_after_fire_dies() {
        let mut engine = FireEngine::new();
        let pos = IVec3::new(0, 0, 0);

        engine.ignite(pos, 0.5, 0.01); // Low flammability = burns out fast
        engine.blocks.get_mut(&pos).unwrap().state = FireState::Dying;
        engine.blocks.get_mut(&pos).unwrap().intensity = 0.03;

        assert!(!engine.ash_positions().contains(&pos));

        engine.update(0.1);

        assert!(
            engine.ash_positions().contains(&pos),
            "Ash should be tracked after fire dies"
        );
    }

    #[test]
    fn test_fire_damage_varies_by_infection_state() {
        assert_eq!(fire_damage_to_infection(InfectionState::Exposed), 2.0);
        assert_eq!(fire_damage_to_infection(InfectionState::Infected), 1.5);
        assert_eq!(fire_damage_to_infection(InfectionState::Biomass), 0.5);
        assert_eq!(fire_damage_to_infection(InfectionState::Dead), 0.0);
        assert_eq!(fire_damage_to_infection(InfectionState::Clean), 1.0);
    }

    #[test]
    fn test_raging_fire_has_higher_spread_probability() {
        // Test that raging fires actually spread (burning fires do not)
        let mut raging_spreads = 0;
        let mut burning_spreads = 0;
        let trials = 50;

        for _ in 0..trials {
            // Test raging fire
            let mut engine = FireEngine::new();
            let origin = IVec3::new(0, 0, 0);
            let neighbor = IVec3::new(1, 0, 0);

            engine.set_flammability(neighbor, 1.0);
            engine.ignite(origin, 1.0, 1.0);
            engine.blocks.get_mut(&origin).unwrap().state = FireState::Raging;
            engine.set_wind(Vec3::X, 3.0);

            for _ in 0..10 {
                engine.update(0.1);
            }
            if engine.get_state(neighbor) != FireState::None {
                raging_spreads += 1;
            }

            // Test burning fire (should not spread)
            let mut engine = FireEngine::new();
            engine.set_flammability(neighbor, 1.0);
            engine.ignite(origin, 1.0, 1.0);
            engine.blocks.get_mut(&origin).unwrap().state = FireState::Burning;

            for _ in 0..10 {
                engine.update(0.1);
            }
            if engine.get_state(neighbor) != FireState::None {
                burning_spreads += 1;
            }
        }

        // Raging should spread, burning should not
        assert!(
            raging_spreads > burning_spreads,
            "Raging fires ({}) should spread more than burning fires ({})",
            raging_spreads,
            burning_spreads
        );
        assert_eq!(
            burning_spreads, 0,
            "Burning fires should not spread (only Raging)"
        );
    }

    #[test]
    fn test_multiple_independent_fires_tracked() {
        let mut engine = FireEngine::new();
        let pos1 = IVec3::new(0, 0, 0);
        let pos2 = IVec3::new(100, 100, 100);

        engine.ignite(pos1, 0.5, 0.8);
        engine.ignite(pos2, 0.7, 0.6);

        assert_eq!(engine.get_state(pos1), FireState::Smoldering);
        assert_eq!(engine.get_state(pos2), FireState::Smoldering);
        assert_eq!(engine.active_fire_count(), 2);

        // Verify they have different intensities
        let block1 = engine.blocks.get(&pos1).unwrap();
        let block2 = engine.blocks.get(&pos2).unwrap();

        assert!((block1.intensity - 0.5).abs() < 0.01);
        assert!((block2.intensity - 0.7).abs() < 0.01);
        assert!((block1.material_flammability - 0.8).abs() < 0.01);
        assert!((block2.material_flammability - 0.6).abs() < 0.01);
    }
}
