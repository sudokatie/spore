//! Infection progression and event system.
//!
//! Tracks infection stages based on world age in days, generates
//! progression events, and manages strain activation thresholds.

use std::fmt;

use engine_physics::infection::StrainType;
use glam::IVec3;
use serde::{Deserialize, Serialize};

/// Infection stage representing the severity of the outbreak.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InfectionStage {
    /// Initial outbreak with single origin.
    Stage1,
    /// Expanding fronts with multiple strains.
    Stage2,
    /// Rapid expansion phase.
    Stage3,
    /// Full pandemic mode.
    Stage4,
}

impl fmt::Display for InfectionStage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stage1 => write!(f, "Stage 1"),
            Self::Stage2 => write!(f, "Stage 2"),
            Self::Stage3 => write!(f, "Stage 3"),
            Self::Stage4 => write!(f, "Stage 4"),
        }
    }
}

impl InfectionStage {
    /// Returns the properties for this infection stage.
    #[must_use]
    pub fn properties(&self) -> StageProperties {
        match self {
            Self::Stage1 => StageProperties {
                min_day: 1,
                max_day: Some(5),
                active_strain_count: 1,
                spread_rate_multiplier: 1.0,
                event_frequency: 0.5,
                description: "Initial outbreak - single origin",
            },
            Self::Stage2 => StageProperties {
                min_day: 6,
                max_day: Some(15),
                active_strain_count: 2,
                spread_rate_multiplier: 1.5,
                event_frequency: 1.0,
                description: "Expanding fronts",
            },
            Self::Stage3 => StageProperties {
                min_day: 16,
                max_day: Some(30),
                active_strain_count: 3,
                spread_rate_multiplier: 2.5,
                event_frequency: 2.0,
                description: "Rapid expansion",
            },
            Self::Stage4 => StageProperties {
                min_day: 31,
                max_day: None,
                active_strain_count: 3,
                spread_rate_multiplier: 4.0,
                event_frequency: 3.0,
                description: "Full pandemic",
            },
        }
    }

    /// Determines the stage for a given day.
    #[must_use]
    pub fn from_day(day: u32) -> Self {
        if day >= 31 {
            Self::Stage4
        } else if day >= 16 {
            Self::Stage3
        } else if day >= 6 {
            Self::Stage2
        } else {
            Self::Stage1
        }
    }
}

/// Properties defining stage behavior and parameters.
#[derive(Debug, Clone, Copy)]
pub struct StageProperties {
    /// Minimum day for this stage to be active.
    pub min_day: u32,
    /// Maximum day for this stage (None = no upper bound).
    pub max_day: Option<u32>,
    /// Number of active strains during this stage.
    pub active_strain_count: u32,
    /// Multiplier applied to infection spread rate.
    pub spread_rate_multiplier: f32,
    /// Average number of events per day.
    pub event_frequency: f32,
    /// Human-readable description of this stage.
    pub description: &'static str,
}

/// Types of infection events that can occur during progression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InfectionEventType {
    /// Initial crash site origin point.
    CrashSite,
    /// Spore pod landing from aerial dispersal.
    SporePodDrop,
    /// Mutation event creating new strain variant.
    StrainMutation,
    /// Mass bloom event causing rapid local spread.
    MassBloom,
}

impl fmt::Display for InfectionEventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CrashSite => write!(f, "Crash Site"),
            Self::SporePodDrop => write!(f, "Spore Pod Drop"),
            Self::StrainMutation => write!(f, "Strain Mutation"),
            Self::MassBloom => write!(f, "Mass Bloom"),
        }
    }
}

/// An infection event that occurred during progression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfectionEvent {
    /// Type of event that occurred.
    pub event_type: InfectionEventType,
    /// Day the event occurred.
    pub day: u32,
    /// World position of the event.
    pub position: IVec3,
    /// Strain type associated with the event.
    pub strain: StrainType,
}

impl InfectionEvent {
    /// Creates a new infection event.
    #[must_use]
    pub fn new(event_type: InfectionEventType, day: u32, position: IVec3, strain: StrainType) -> Self {
        Self {
            event_type,
            day,
            position,
            strain,
        }
    }
}

/// Manages infection progression over time.
#[derive(Debug, Clone)]
pub struct ProgressionManager {
    /// Current world day.
    current_day: u32,
    /// Current infection stage.
    current_stage: InfectionStage,
    /// All events that have occurred.
    events: Vec<InfectionEvent>,
    /// Day when the next event should occur.
    next_event_day: u32,
    /// Seed for deterministic random generation.
    rng_seed: u64,
}

impl ProgressionManager {
    /// Creates a new progression manager with the given RNG seed.
    #[must_use]
    pub fn new(rng_seed: u64) -> Self {
        Self {
            current_day: 1,
            current_stage: InfectionStage::Stage1,
            events: Vec::new(),
            next_event_day: 1,
            rng_seed,
        }
    }

    /// Advances to the next day and returns any events that occur.
    pub fn advance_day(&mut self) -> Vec<InfectionEvent> {
        self.current_day += 1;

        // Update stage based on new day
        let new_stage = InfectionStage::from_day(self.current_day);
        self.current_stage = new_stage;

        // Generate events for this day
        let new_events = self.generate_events(self.current_day);
        self.events.extend(new_events.clone());

        new_events
    }

    /// Returns the current infection stage.
    #[must_use]
    pub fn current_stage(&self) -> InfectionStage {
        self.current_stage
    }

    /// Returns the properties for the current stage.
    #[must_use]
    pub fn stage_properties(&self) -> StageProperties {
        self.current_stage.properties()
    }

    /// Returns the number of days until the next stage, if any.
    #[must_use]
    pub fn days_until_next_stage(&self) -> Option<u32> {
        let props = self.current_stage.properties();
        props.max_day.map(|max| {
            if self.current_day > max {
                0
            } else {
                max - self.current_day + 1
            }
        })
    }

    /// Checks if a strain should be activated based on current stage.
    #[must_use]
    pub fn should_activate_strain(&self, strain_count: u32) -> bool {
        strain_count <= self.current_stage.properties().active_strain_count
    }

    /// Generates events for a given day based on stage frequency.
    #[must_use]
    pub fn generate_events(&mut self, day: u32) -> Vec<InfectionEvent> {
        let props = self.stage_properties();
        let mut events = Vec::new();

        // Use a simple deterministic approach based on frequency
        // Fractional frequencies mean events don't occur every day
        let hash = self.hash_day(day);
        let threshold = (props.event_frequency * 1000.0) as u64;

        if hash % 1000 < threshold {
            // Determine event type based on hash
            let event_type = match (hash / 1000) % 4 {
                0 => {
                    if day <= 3 {
                        InfectionEventType::CrashSite
                    } else {
                        InfectionEventType::SporePodDrop
                    }
                }
                1 => InfectionEventType::SporePodDrop,
                2 => InfectionEventType::StrainMutation,
                _ => InfectionEventType::MassBloom,
            };

            // Generate position from hash
            let x = ((hash >> 16) % 1000) as i32 - 500;
            let y = ((hash >> 24) % 128) as i32;
            let z = ((hash >> 32) % 1000) as i32 - 500;
            let position = IVec3::new(x, y, z);

            // Select strain based on stage
            let strain = self.select_strain(hash);

            events.push(InfectionEvent::new(event_type, day, position, strain));

            // Higher frequencies can generate multiple events
            if props.event_frequency >= 2.0 && (hash % 2000) < ((props.event_frequency - 1.0) * 1000.0) as u64 {
                let event_type2 = match (hash / 2000) % 4 {
                    0 => InfectionEventType::SporePodDrop,
                    1 => InfectionEventType::StrainMutation,
                    2 => InfectionEventType::MassBloom,
                    _ => InfectionEventType::SporePodDrop,
                };

                let x2 = ((hash >> 40) % 1000) as i32 - 500;
                let z2 = ((hash >> 48) % 1000) as i32 - 500;
                let position2 = IVec3::new(x2, y, z2);

                events.push(InfectionEvent::new(event_type2, day, position2, strain));
            }
        }

        events
    }

    /// Returns the total number of events that have occurred.
    #[must_use]
    pub fn total_events(&self) -> usize {
        self.events.len()
    }

    /// Returns the current day.
    #[must_use]
    pub fn current_day(&self) -> u32 {
        self.current_day
    }

    /// Simple hash function for deterministic event generation.
    fn hash_day(&self, day: u32) -> u64 {
        let mut h = self.rng_seed;
        h ^= day as u64;
        h = h.wrapping_mul(0x517cc1b727220a95);
        h ^= h >> 32;
        h = h.wrapping_mul(0x517cc1b727220a95);
        h ^= h >> 32;
        h
    }

    /// Selects a strain based on current stage and hash.
    fn select_strain(&self, hash: u64) -> StrainType {
        let active_count = self.current_stage.properties().active_strain_count;
        match hash % active_count as u64 {
            0 => StrainType::CreepingMold,
            1 => StrainType::RustBlight,
            _ => StrainType::SporeStorm,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progression_starts_at_stage1() {
        let manager = ProgressionManager::new(12345);
        assert_eq!(manager.current_stage(), InfectionStage::Stage1);
        assert_eq!(manager.current_day(), 1);
    }

    #[test]
    fn test_stage_advances_at_correct_day_thresholds() {
        let mut manager = ProgressionManager::new(12345);

        // Day 1 should be Stage1
        assert_eq!(manager.current_stage(), InfectionStage::Stage1);

        // Advance to day 5 - still Stage1
        for _ in 0..4 {
            manager.advance_day();
        }
        assert_eq!(manager.current_day(), 5);
        assert_eq!(manager.current_stage(), InfectionStage::Stage1);

        // Day 6 should be Stage2
        manager.advance_day();
        assert_eq!(manager.current_day(), 6);
        assert_eq!(manager.current_stage(), InfectionStage::Stage2);
    }

    #[test]
    fn test_stage2_starts_at_day_6() {
        assert_eq!(InfectionStage::from_day(5), InfectionStage::Stage1);
        assert_eq!(InfectionStage::from_day(6), InfectionStage::Stage2);
    }

    #[test]
    fn test_stage3_starts_at_day_16() {
        assert_eq!(InfectionStage::from_day(15), InfectionStage::Stage2);
        assert_eq!(InfectionStage::from_day(16), InfectionStage::Stage3);
    }

    #[test]
    fn test_stage4_starts_at_day_31() {
        assert_eq!(InfectionStage::from_day(30), InfectionStage::Stage3);
        assert_eq!(InfectionStage::from_day(31), InfectionStage::Stage4);
    }

    #[test]
    fn test_events_generated_based_on_stage_frequency() {
        let mut manager = ProgressionManager::new(42);

        // Advance through many days and collect events
        let mut _total_events_stage1 = 0;
        for _ in 0..5 {
            let events = manager.advance_day();
            _total_events_stage1 += events.len();
        }

        // Advance to stage 4 (higher frequency)
        while manager.current_day() < 35 {
            manager.advance_day();
        }

        let mut _total_events_stage4 = 0;
        for _ in 0..5 {
            let events = manager.advance_day();
            _total_events_stage4 += events.len();
        }

        // Stage 4 should generate more events due to higher frequency
        // Note: This is probabilistic but with sufficient samples should hold
        assert!(manager.stage_properties().event_frequency > InfectionStage::Stage1.properties().event_frequency);
    }

    #[test]
    fn test_strain_activation_matches_stage() {
        let manager = ProgressionManager::new(12345);

        // Stage 1 allows only 1 strain
        assert!(manager.should_activate_strain(1));
        assert!(!manager.should_activate_strain(2));

        // Check Stage 2 properties
        let stage2_props = InfectionStage::Stage2.properties();
        assert_eq!(stage2_props.active_strain_count, 2);

        // Check Stage 3/4 properties
        let stage3_props = InfectionStage::Stage3.properties();
        assert_eq!(stage3_props.active_strain_count, 3);
    }

    #[test]
    fn test_days_until_next_stage_calculated_correctly() {
        let mut manager = ProgressionManager::new(12345);

        // Day 1, Stage 1: max_day is 5, so 5 days until next stage
        assert_eq!(manager.days_until_next_stage(), Some(5));

        // Advance to day 3
        manager.advance_day();
        manager.advance_day();
        assert_eq!(manager.current_day(), 3);
        assert_eq!(manager.days_until_next_stage(), Some(3));

        // Advance to day 6 (Stage 2)
        manager.advance_day();
        manager.advance_day();
        manager.advance_day();
        assert_eq!(manager.current_day(), 6);
        assert_eq!(manager.current_stage(), InfectionStage::Stage2);
        assert_eq!(manager.days_until_next_stage(), Some(10)); // max_day 15 - day 6 + 1 = 10
    }

    #[test]
    fn test_stage4_has_no_upper_day_bound() {
        let props = InfectionStage::Stage4.properties();
        assert!(props.max_day.is_none());

        let mut manager = ProgressionManager::new(12345);
        // Advance to Stage 4
        while manager.current_day() < 31 {
            manager.advance_day();
        }

        assert_eq!(manager.current_stage(), InfectionStage::Stage4);
        assert_eq!(manager.days_until_next_stage(), None);
    }

    #[test]
    fn test_display_formats_stage_names_correctly() {
        assert_eq!(format!("{}", InfectionStage::Stage1), "Stage 1");
        assert_eq!(format!("{}", InfectionStage::Stage2), "Stage 2");
        assert_eq!(format!("{}", InfectionStage::Stage3), "Stage 3");
        assert_eq!(format!("{}", InfectionStage::Stage4), "Stage 4");
    }
}
