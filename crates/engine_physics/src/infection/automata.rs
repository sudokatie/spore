//! Cellular automata infection engine.

use std::collections::HashMap;

use glam::IVec3;
use rand::Rng;
use serde::{Deserialize, Serialize};

use super::strain::StrainType;

/// State of infection for a single block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum InfectionState {
    /// Block is uninfected.
    #[default]
    Clean,
    /// Block has been exposed but not yet infected.
    Exposed,
    /// Block is actively infected and spreading.
    Infected,
    /// Block has been fully colonized into biomass.
    Biomass,
    /// Block is dead and cannot be infected.
    Dead,
}

/// Properties of an individual block in the infection simulation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfectionBlock {
    /// Current infection state.
    pub state: InfectionState,
    /// Strain type if infected.
    pub strain: Option<StrainType>,
    /// Progress toward next state transition (in ticks).
    pub incubation_progress: u32,
    /// Moisture level (0.0-1.0), affects spread rate.
    pub moisture: f32,
    /// Porosity (0.0-1.0), affects spread probability.
    pub porosity: f32,
}

impl Default for InfectionBlock {
    fn default() -> Self {
        Self {
            state: InfectionState::Clean,
            strain: None,
            incubation_progress: 0,
            moisture: 0.5,
            porosity: 0.5,
        }
    }
}

impl InfectionBlock {
    /// Create a new clean block with specified properties.
    #[must_use]
    pub fn new(moisture: f32, porosity: f32) -> Self {
        Self {
            state: InfectionState::Clean,
            strain: None,
            incubation_progress: 0,
            moisture: moisture.clamp(0.0, 1.0),
            porosity: porosity.clamp(0.0, 1.0),
        }
    }
}

/// Records a state change for a block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockChange {
    /// Position of the changed block.
    pub position: IVec3,
    /// State before the change.
    pub old_state: InfectionState,
    /// State after the change.
    pub new_state: InfectionState,
}

/// Cellular automata engine for infection spread simulation.
#[derive(Debug)]
pub struct InfectionEngine {
    /// All tracked blocks.
    blocks: HashMap<IVec3, InfectionBlock>,
    /// Current simulation tick.
    tick_count: u64,
    /// Base probability for infection spread (0.0-1.0).
    spread_base_probability: f32,
    /// Ticks required for Exposed -> Infected transition.
    incubation_ticks: u32,
    /// Ticks required for Infected -> Biomass transition.
    colonization_ticks: u32,
}

impl Default for InfectionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl InfectionEngine {
    /// Create a new infection engine with default parameters.
    #[must_use]
    pub fn new() -> Self {
        Self {
            blocks: HashMap::new(),
            tick_count: 0,
            spread_base_probability: 0.3,
            incubation_ticks: 10,
            colonization_ticks: 20,
        }
    }

    /// Expose a clean block to infection.
    ///
    /// Only affects blocks in the Clean state.
    pub fn expose(&mut self, pos: IVec3, strain: StrainType) {
        let block = self.blocks.entry(pos).or_default();
        if block.state == InfectionState::Clean {
            block.state = InfectionState::Exposed;
            block.strain = Some(strain);
            block.incubation_progress = 0;
        }
    }

    /// Get the infection state of a block.
    #[must_use]
    pub fn get_state(&self, pos: IVec3) -> InfectionState {
        self.blocks
            .get(&pos)
            .map_or(InfectionState::Clean, |b| b.state)
    }

    /// Set moisture level for a block.
    pub fn set_moisture(&mut self, pos: IVec3, moisture: f32) {
        let block = self.blocks.entry(pos).or_default();
        block.moisture = moisture.clamp(0.0, 1.0);
    }

    /// Set porosity for a block.
    pub fn set_porosity(&mut self, pos: IVec3, porosity: f32) {
        let block = self.blocks.entry(pos).or_default();
        block.porosity = porosity.clamp(0.0, 1.0);
    }

    /// Count blocks currently in Infected state.
    #[must_use]
    pub fn infection_count(&self) -> usize {
        self.blocks
            .values()
            .filter(|b| b.state == InfectionState::Infected)
            .count()
    }

    /// Count blocks currently in Biomass state.
    #[must_use]
    pub fn biomass_count(&self) -> usize {
        self.blocks
            .values()
            .filter(|b| b.state == InfectionState::Biomass)
            .count()
    }

    /// Get the current tick count.
    #[must_use]
    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }

    /// Advance the simulation by one tick.
    ///
    /// Returns a list of all state changes that occurred.
    pub fn advance_tick(&mut self) -> Vec<BlockChange> {
        self.tick_count += 1;
        let mut changes = Vec::new();
        let mut rng = rand::thread_rng();

        // Collect positions to process (avoid borrow issues)
        let positions: Vec<IVec3> = self.blocks.keys().copied().collect();

        // Collect spread targets from infected/biomass blocks
        let mut spread_targets: Vec<(IVec3, StrainType, f32)> = Vec::new();

        for pos in &positions {
            if let Some(block) = self.blocks.get(pos) {
                match block.state {
                    InfectionState::Infected => {
                        if let Some(strain) = block.strain {
                            let prob = self.spread_base_probability;
                            for neighbor in Self::neighbors(*pos) {
                                spread_targets.push((neighbor, strain, prob));
                            }
                        }
                    }
                    InfectionState::Biomass => {
                        if let Some(strain) = block.strain {
                            // Biomass spreads with higher probability
                            let prob = self.spread_base_probability * 1.5;
                            for neighbor in Self::neighbors(*pos) {
                                spread_targets.push((neighbor, strain, prob));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        // Process state transitions
        for pos in &positions {
            if let Some(block) = self.blocks.get_mut(pos) {
                match block.state {
                    InfectionState::Exposed => {
                        block.incubation_progress += 1;
                        if block.incubation_progress >= self.incubation_ticks {
                            changes.push(BlockChange {
                                position: *pos,
                                old_state: InfectionState::Exposed,
                                new_state: InfectionState::Infected,
                            });
                            block.state = InfectionState::Infected;
                            block.incubation_progress = 0;
                        }
                    }
                    InfectionState::Infected => {
                        block.incubation_progress += 1;
                        if block.incubation_progress >= self.colonization_ticks {
                            changes.push(BlockChange {
                                position: *pos,
                                old_state: InfectionState::Infected,
                                new_state: InfectionState::Biomass,
                            });
                            block.state = InfectionState::Biomass;
                            block.incubation_progress = 0;
                        }
                    }
                    InfectionState::Clean
                    | InfectionState::Biomass
                    | InfectionState::Dead => {}
                }
            }
        }

        // Process spread to neighbors
        for (target_pos, strain, base_prob) in spread_targets {
            let block = self.blocks.entry(target_pos).or_default();

            let can_spread = match block.state {
                InfectionState::Clean => true,
                InfectionState::Exposed => {
                    // Biomass can re-expose (handled by higher base_prob check)
                    base_prob > self.spread_base_probability
                }
                _ => false,
            };

            if can_spread {
                let spread_prob = base_prob * block.porosity * (1.0 + block.moisture);
                if rng.gen_range(0.0..1.0) < spread_prob {
                    let old_state = block.state;
                    if old_state == InfectionState::Clean {
                        block.state = InfectionState::Exposed;
                        block.strain = Some(strain);
                        block.incubation_progress = 0;
                        changes.push(BlockChange {
                            position: target_pos,
                            old_state,
                            new_state: InfectionState::Exposed,
                        });
                    }
                }
            }
        }

        changes
    }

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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_block_starts_clean() {
        let engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);
        assert_eq!(engine.get_state(pos), InfectionState::Clean);
    }

    #[test]
    fn test_expose_changes_clean_to_exposed() {
        let mut engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);

        engine.expose(pos, StrainType::CreepingMold);

        assert_eq!(engine.get_state(pos), InfectionState::Exposed);
    }

    #[test]
    fn test_exposed_transitions_to_infected() {
        let mut engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);

        engine.expose(pos, StrainType::CreepingMold);

        // Advance ticks until incubation completes
        for _ in 0..10 {
            engine.advance_tick();
        }

        assert_eq!(engine.get_state(pos), InfectionState::Infected);
    }

    #[test]
    fn test_infected_transitions_to_biomass() {
        let mut engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);

        engine.expose(pos, StrainType::CreepingMold);

        // Advance through incubation (10 ticks) + colonization (20 ticks)
        for _ in 0..30 {
            engine.advance_tick();
        }

        assert_eq!(engine.get_state(pos), InfectionState::Biomass);
    }

    #[test]
    fn test_spread_to_adjacent_high_porosity() {
        let mut engine = InfectionEngine::new();
        let origin = IVec3::new(0, 0, 0);
        let neighbor = IVec3::new(1, 0, 0);

        // Set high porosity and moisture on neighbor for guaranteed spread
        engine.set_porosity(neighbor, 1.0);
        engine.set_moisture(neighbor, 1.0);

        engine.expose(origin, StrainType::CreepingMold);

        // Advance to infected state
        for _ in 0..10 {
            engine.advance_tick();
        }

        assert_eq!(engine.get_state(origin), InfectionState::Infected);

        // Run many ticks - with porosity=1.0 and moisture=1.0,
        // spread probability = 0.3 * 1.0 * 2.0 = 0.6 per tick
        // After multiple ticks, spread is very likely
        for _ in 0..20 {
            engine.advance_tick();
        }

        // Neighbor should be at least exposed
        let neighbor_state = engine.get_state(neighbor);
        assert!(
            neighbor_state == InfectionState::Exposed
                || neighbor_state == InfectionState::Infected
                || neighbor_state == InfectionState::Biomass,
            "Expected neighbor to be infected, got {:?}",
            neighbor_state
        );
    }

    #[test]
    fn test_no_spread_to_zero_porosity() {
        let mut engine = InfectionEngine::new();
        let origin = IVec3::new(0, 0, 0);

        // Set all neighbors to zero porosity
        for neighbor in InfectionEngine::neighbors(origin) {
            engine.set_porosity(neighbor, 0.0);
        }

        engine.expose(origin, StrainType::CreepingMold);

        // Run through full cycle
        for _ in 0..50 {
            engine.advance_tick();
        }

        // All neighbors should remain clean
        for neighbor in InfectionEngine::neighbors(origin) {
            assert_eq!(
                engine.get_state(neighbor),
                InfectionState::Clean,
                "Zero porosity block at {:?} should not be infected",
                neighbor
            );
        }
    }

    #[test]
    fn test_moisture_increases_spread() {
        // Run multiple trials to test probabilistic behavior
        let mut high_moisture_spreads = 0;
        let mut low_moisture_spreads = 0;
        let trials = 50;

        for _ in 0..trials {
            // High moisture test
            let mut engine = InfectionEngine::new();
            let origin = IVec3::new(0, 0, 0);
            let neighbor = IVec3::new(1, 0, 0);
            engine.set_porosity(neighbor, 0.5);
            engine.set_moisture(neighbor, 1.0);
            engine.expose(origin, StrainType::CreepingMold);
            for _ in 0..15 {
                engine.advance_tick();
            }
            if engine.get_state(neighbor) != InfectionState::Clean {
                high_moisture_spreads += 1;
            }

            // Low moisture test
            let mut engine = InfectionEngine::new();
            engine.set_porosity(neighbor, 0.5);
            engine.set_moisture(neighbor, 0.0);
            engine.expose(origin, StrainType::CreepingMold);
            for _ in 0..15 {
                engine.advance_tick();
            }
            if engine.get_state(neighbor) != InfectionState::Clean {
                low_moisture_spreads += 1;
            }
        }

        // High moisture should spread more often
        assert!(
            high_moisture_spreads >= low_moisture_spreads,
            "High moisture ({}) should spread at least as often as low moisture ({})",
            high_moisture_spreads,
            low_moisture_spreads
        );
    }

    #[test]
    fn test_dead_blocks_dont_change() {
        let mut engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);

        // Manually set block to dead state
        engine.set_porosity(pos, 1.0);
        engine.blocks.get_mut(&pos).unwrap().state = InfectionState::Dead;

        // Try to expose it
        engine.expose(pos, StrainType::CreepingMold);

        // Should still be dead
        assert_eq!(engine.get_state(pos), InfectionState::Dead);

        // Advance many ticks
        for _ in 0..50 {
            engine.advance_tick();
        }

        // Should still be dead
        assert_eq!(engine.get_state(pos), InfectionState::Dead);
    }

    #[test]
    fn test_multiple_origins_tracked_independently() {
        let mut engine = InfectionEngine::new();
        let pos1 = IVec3::new(0, 0, 0);
        let pos2 = IVec3::new(100, 100, 100);

        // Expose with different strains
        engine.expose(pos1, StrainType::CreepingMold);
        engine.expose(pos2, StrainType::RustBlight);

        // Both should be exposed
        assert_eq!(engine.get_state(pos1), InfectionState::Exposed);
        assert_eq!(engine.get_state(pos2), InfectionState::Exposed);

        // Advance partially
        for _ in 0..5 {
            engine.advance_tick();
        }

        // Both should still be exposed (not yet infected)
        assert_eq!(engine.get_state(pos1), InfectionState::Exposed);
        assert_eq!(engine.get_state(pos2), InfectionState::Exposed);

        // Verify strains are tracked
        assert_eq!(engine.blocks.get(&pos1).unwrap().strain, Some(StrainType::CreepingMold));
        assert_eq!(engine.blocks.get(&pos2).unwrap().strain, Some(StrainType::RustBlight));
    }

    #[test]
    fn test_advance_tick_returns_correct_changes() {
        let mut engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);

        engine.expose(pos, StrainType::CreepingMold);

        // Advance to just before transition
        for _ in 0..9 {
            let changes = engine.advance_tick();
            assert!(
                changes.is_empty(),
                "No state transition should occur before incubation completes"
            );
        }

        // This tick should trigger transition
        let changes = engine.advance_tick();

        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].position, pos);
        assert_eq!(changes[0].old_state, InfectionState::Exposed);
        assert_eq!(changes[0].new_state, InfectionState::Infected);
    }
}
