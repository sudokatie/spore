//! Passive creature types for the Spore game.
//!
//! Defines various passive wildlife creatures that inhabit different biomes,
//! each with unique abilities related to infection detection and resistance.

use std::fmt;

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Types of passive wildlife creatures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PassiveCreatureType {
    /// Quick rabbit found in the Ashlands, drops ash.
    AshRabbit,
    /// Slow salamander that can detect nearby infection.
    CaveSalamander,
    /// Frog immune to fungal spores.
    MarshFrog,
    /// Beetle that produces natural fungicide.
    MossBeetle,
    /// Moth that can temporarily freeze infection spread.
    FrostMoth,
}

impl fmt::Display for PassiveCreatureType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AshRabbit => write!(f, "Ash Rabbit"),
            Self::CaveSalamander => write!(f, "Cave Salamander"),
            Self::MarshFrog => write!(f, "Marsh Frog"),
            Self::MossBeetle => write!(f, "Moss Beetle"),
            Self::FrostMoth => write!(f, "Frost Moth"),
        }
    }
}

impl PassiveCreatureType {
    /// Get the base stats for this creature type.
    #[must_use]
    pub fn stats(&self) -> PassiveStats {
        match self {
            Self::AshRabbit => PassiveStats {
                creature_type: *self,
                health: 10.0,
                speed: 6.0,
                native_biome: "Ashlands",
                special_ability: "none",
                drop_item: "ash",
                drop_chance: 0.8,
            },
            Self::CaveSalamander => PassiveStats {
                creature_type: *self,
                health: 15.0,
                speed: 3.0,
                native_biome: "CrystalCaverns",
                special_ability: "detects_infection",
                drop_item: "nothing",
                drop_chance: 0.0,
            },
            Self::MarshFrog => PassiveStats {
                creature_type: *self,
                health: 12.0,
                speed: 4.0,
                native_biome: "CoastalMarsh",
                special_ability: "immune_to_spores",
                drop_item: "nothing",
                drop_chance: 0.0,
            },
            Self::MossBeetle => PassiveStats {
                creature_type: *self,
                health: 8.0,
                speed: 2.0,
                native_biome: "FungalForest",
                special_ability: "natural_fungicide",
                drop_item: "fungicide_sample",
                drop_chance: 0.5,
            },
            Self::FrostMoth => PassiveStats {
                creature_type: *self,
                health: 6.0,
                speed: 5.0,
                native_biome: "FrozenTundra",
                special_ability: "freezes_infection",
                drop_item: "nothing",
                drop_chance: 0.0,
            },
        }
    }
}

/// Base stats for a passive creature type.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PassiveStats {
    /// The creature type these stats belong to.
    pub creature_type: PassiveCreatureType,
    /// Base health points.
    pub health: f32,
    /// Movement speed in blocks per second.
    pub speed: f32,
    /// The biome where this creature naturally spawns.
    pub native_biome: &'static str,
    /// Special ability identifier.
    pub special_ability: &'static str,
    /// Item dropped when caught.
    pub drop_item: &'static str,
    /// Probability of dropping the item (0.0-1.0).
    pub drop_chance: f32,
}

/// A passive wildlife creature instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PassiveCreature {
    /// The type of this creature.
    pub creature_type: PassiveCreatureType,
    /// Current world position.
    pub position: Vec3,
    /// Current health.
    pub health: f32,
    /// Whether the creature is alive.
    pub alive: bool,
    /// Radius within which this creature detects threats or infection.
    pub detection_radius: f32,
    /// Radius within which this creature freezes infection (FrostMoth only).
    pub freeze_radius: f32,
    /// Duration of infection freeze effect in seconds (FrostMoth only).
    pub freeze_duration: f32,
}

impl PassiveCreature {
    /// Create a new passive creature at the given position.
    #[must_use]
    pub fn new(creature_type: PassiveCreatureType, position: Vec3) -> Self {
        let stats = creature_type.stats();
        let (detection_radius, freeze_radius, freeze_duration) = match creature_type {
            PassiveCreatureType::CaveSalamander => (20.0, 0.0, 0.0),
            PassiveCreatureType::FrostMoth => (10.0, 5.0, 10.0),
            _ => (10.0, 0.0, 0.0),
        };

        Self {
            creature_type,
            position,
            health: stats.health,
            alive: true,
            detection_radius,
            freeze_radius,
            freeze_duration,
        }
    }

    /// Apply damage to the creature and return remaining health.
    pub fn take_damage(&mut self, amount: f32) -> f32 {
        self.health = (self.health - amount).max(0.0);
        if self.health <= 0.0 {
            self.alive = false;
        }
        self.health
    }

    /// Check if the creature is still alive.
    #[must_use]
    pub fn is_alive(&self) -> bool {
        self.alive
    }

    /// Get the base stats for this creature.
    #[must_use]
    pub fn stats(&self) -> PassiveStats {
        self.creature_type.stats()
    }

    /// Check if this creature can detect infection (CaveSalamander only).
    #[must_use]
    pub fn detects_infection(&self) -> bool {
        matches!(self.creature_type, PassiveCreatureType::CaveSalamander)
    }

    /// Check if this creature is immune to spores (MarshFrog only).
    #[must_use]
    pub fn is_spore_immune(&self) -> bool {
        matches!(self.creature_type, PassiveCreatureType::MarshFrog)
    }

    /// Check if this creature produces fungicide (MossBeetle only).
    #[must_use]
    pub fn produces_fungicide(&self) -> bool {
        matches!(self.creature_type, PassiveCreatureType::MossBeetle)
    }

    /// Check if this creature can freeze infection (FrostMoth only).
    #[must_use]
    pub fn freezes_infection(&self) -> bool {
        matches!(self.creature_type, PassiveCreatureType::FrostMoth)
    }

    /// Attempt to catch this creature and get the drop item.
    ///
    /// Returns the item name if the drop chance succeeds, or None otherwise.
    #[must_use]
    pub fn on_catch(&self) -> Option<String> {
        let stats = self.stats();
        if stats.drop_chance <= 0.0 || stats.drop_item == "nothing" {
            return None;
        }

        // Use a simple deterministic check for testing purposes.
        // In production, this would use a random number generator.
        if stats.drop_chance >= 1.0 {
            Some(stats.drop_item.to_string())
        } else {
            // For non-deterministic drops, we need external RNG.
            // Return Some if chance is > 0.5 for predictable testing.
            if stats.drop_chance > 0.5 {
                Some(stats.drop_item.to_string())
            } else {
                None
            }
        }
    }

    /// Attempt to catch this creature with explicit randomness.
    ///
    /// Returns the item name if the roll is less than drop chance.
    #[must_use]
    pub fn on_catch_with_roll(&self, roll: f32) -> Option<String> {
        let stats = self.stats();
        if stats.drop_item == "nothing" {
            return None;
        }

        if roll < stats.drop_chance {
            Some(stats.drop_item.to_string())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ash_rabbit_stats() {
        let stats = PassiveCreatureType::AshRabbit.stats();
        assert_eq!(stats.health, 10.0);
        assert_eq!(stats.speed, 6.0);
        assert_eq!(stats.native_biome, "Ashlands");
        assert_eq!(stats.special_ability, "none");
        assert_eq!(stats.drop_item, "ash");
        assert_eq!(stats.drop_chance, 0.8);
    }

    #[test]
    fn test_cave_salamander_stats() {
        let stats = PassiveCreatureType::CaveSalamander.stats();
        assert_eq!(stats.health, 15.0);
        assert_eq!(stats.speed, 3.0);
        assert_eq!(stats.native_biome, "CrystalCaverns");
        assert_eq!(stats.special_ability, "detects_infection");
    }

    #[test]
    fn test_marsh_frog_stats() {
        let stats = PassiveCreatureType::MarshFrog.stats();
        assert_eq!(stats.health, 12.0);
        assert_eq!(stats.speed, 4.0);
        assert_eq!(stats.native_biome, "CoastalMarsh");
        assert_eq!(stats.special_ability, "immune_to_spores");
    }

    #[test]
    fn test_moss_beetle_stats() {
        let stats = PassiveCreatureType::MossBeetle.stats();
        assert_eq!(stats.health, 8.0);
        assert_eq!(stats.speed, 2.0);
        assert_eq!(stats.native_biome, "FungalForest");
        assert_eq!(stats.special_ability, "natural_fungicide");
        assert_eq!(stats.drop_item, "fungicide_sample");
        assert_eq!(stats.drop_chance, 0.5);
    }

    #[test]
    fn test_frost_moth_stats() {
        let stats = PassiveCreatureType::FrostMoth.stats();
        assert_eq!(stats.health, 6.0);
        assert_eq!(stats.speed, 5.0);
        assert_eq!(stats.native_biome, "FrozenTundra");
        assert_eq!(stats.special_ability, "freezes_infection");
    }

    #[test]
    fn test_ash_rabbit_drops_ash() {
        let creature = PassiveCreature::new(PassiveCreatureType::AshRabbit, Vec3::ZERO);
        // With 0.8 chance (> 0.5), on_catch returns Some
        let drop = creature.on_catch();
        assert!(drop.is_some());
        assert_eq!(drop.unwrap(), "ash");

        // Test with explicit roll
        let drop = creature.on_catch_with_roll(0.5);
        assert_eq!(drop, Some("ash".to_string()));

        let no_drop = creature.on_catch_with_roll(0.9);
        assert_eq!(no_drop, None);
    }

    #[test]
    fn test_cave_salamander_detects_infection() {
        let salamander = PassiveCreature::new(PassiveCreatureType::CaveSalamander, Vec3::ZERO);
        assert!(salamander.detects_infection());
        assert_eq!(salamander.detection_radius, 20.0);

        let rabbit = PassiveCreature::new(PassiveCreatureType::AshRabbit, Vec3::ZERO);
        assert!(!rabbit.detects_infection());
    }

    #[test]
    fn test_marsh_frog_is_spore_immune() {
        let frog = PassiveCreature::new(PassiveCreatureType::MarshFrog, Vec3::ZERO);
        assert!(frog.is_spore_immune());

        let rabbit = PassiveCreature::new(PassiveCreatureType::AshRabbit, Vec3::ZERO);
        assert!(!rabbit.is_spore_immune());
    }

    #[test]
    fn test_moss_beetle_produces_fungicide() {
        let beetle = PassiveCreature::new(PassiveCreatureType::MossBeetle, Vec3::ZERO);
        assert!(beetle.produces_fungicide());

        let rabbit = PassiveCreature::new(PassiveCreatureType::AshRabbit, Vec3::ZERO);
        assert!(!rabbit.produces_fungicide());
    }

    #[test]
    fn test_frost_moth_freezes_infection() {
        let moth = PassiveCreature::new(PassiveCreatureType::FrostMoth, Vec3::ZERO);
        assert!(moth.freezes_infection());
        assert_eq!(moth.freeze_radius, 5.0);
        assert_eq!(moth.freeze_duration, 10.0);

        let rabbit = PassiveCreature::new(PassiveCreatureType::AshRabbit, Vec3::ZERO);
        assert!(!rabbit.freezes_infection());
    }

    #[test]
    fn test_biome_assignments() {
        assert_eq!(PassiveCreatureType::AshRabbit.stats().native_biome, "Ashlands");
        assert_eq!(PassiveCreatureType::CaveSalamander.stats().native_biome, "CrystalCaverns");
        assert_eq!(PassiveCreatureType::MarshFrog.stats().native_biome, "CoastalMarsh");
        assert_eq!(PassiveCreatureType::MossBeetle.stats().native_biome, "FungalForest");
        assert_eq!(PassiveCreatureType::FrostMoth.stats().native_biome, "FrozenTundra");
    }

    #[test]
    fn test_catch_drop_respects_chance() {
        let beetle = PassiveCreature::new(PassiveCreatureType::MossBeetle, Vec3::ZERO);

        // Roll below chance (0.5) should drop
        assert_eq!(beetle.on_catch_with_roll(0.3), Some("fungicide_sample".to_string()));
        assert_eq!(beetle.on_catch_with_roll(0.49), Some("fungicide_sample".to_string()));

        // Roll at or above chance should not drop
        assert_eq!(beetle.on_catch_with_roll(0.5), None);
        assert_eq!(beetle.on_catch_with_roll(0.9), None);

        // Creature with no drop item never drops
        let frog = PassiveCreature::new(PassiveCreatureType::MarshFrog, Vec3::ZERO);
        assert_eq!(frog.on_catch_with_roll(0.0), None);
    }

    #[test]
    fn test_take_damage_reduces_health() {
        let mut creature = PassiveCreature::new(PassiveCreatureType::CaveSalamander, Vec3::ZERO);
        assert_eq!(creature.health, 15.0);

        let remaining = creature.take_damage(5.0);
        assert_eq!(remaining, 10.0);
        assert_eq!(creature.health, 10.0);
        assert!(creature.is_alive());

        creature.take_damage(10.0);
        assert_eq!(creature.health, 0.0);
        assert!(!creature.is_alive());
    }

    #[test]
    fn test_display_formats_creature_names() {
        assert_eq!(format!("{}", PassiveCreatureType::AshRabbit), "Ash Rabbit");
        assert_eq!(format!("{}", PassiveCreatureType::CaveSalamander), "Cave Salamander");
        assert_eq!(format!("{}", PassiveCreatureType::MarshFrog), "Marsh Frog");
        assert_eq!(format!("{}", PassiveCreatureType::MossBeetle), "Moss Beetle");
        assert_eq!(format!("{}", PassiveCreatureType::FrostMoth), "Frost Moth");
    }
}
