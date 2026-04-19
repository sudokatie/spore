//! Hostile infected creature types for the Spore game.
//!
//! Defines various hostile creatures spawned by the fungal infection,
//! each with unique behaviors and stats.

use std::fmt;

use glam::Vec3;
use serde::{Deserialize, Serialize};

/// Types of hostile infected creatures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HostileCreatureType {
    /// Fast, weak crawler that releases spores on death.
    SporeCrawler,
    /// Slow, sturdy walker that leaves an infection trail.
    MyceliumWalker,
    /// Stationary creature that emits spore clouds and spawns crawlers.
    BloomBeast,
    /// Fast creature that corrodes structures.
    RustHorror,
    /// Boss creature that controls infection in a radius.
    ColonyMind,
}

impl fmt::Display for HostileCreatureType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SporeCrawler => write!(f, "Spore Crawler"),
            Self::MyceliumWalker => write!(f, "Mycelium Walker"),
            Self::BloomBeast => write!(f, "Bloom Beast"),
            Self::RustHorror => write!(f, "Rust Horror"),
            Self::ColonyMind => write!(f, "Colony Mind"),
        }
    }
}

impl HostileCreatureType {
    /// Get the base stats for this creature type.
    #[must_use]
    pub fn stats(&self) -> CreatureStats {
        match self {
            Self::SporeCrawler => CreatureStats {
                creature_type: *self,
                health: 20.0,
                speed: 8.0,
                damage: 5.0,
                spore_release_radius: 5.0,
                infection_trail: false,
                is_stationary: false,
                is_boss: false,
            },
            Self::MyceliumWalker => CreatureStats {
                creature_type: *self,
                health: 80.0,
                speed: 3.0,
                damage: 10.0,
                spore_release_radius: 0.0,
                infection_trail: true,
                is_stationary: false,
                is_boss: false,
            },
            Self::BloomBeast => CreatureStats {
                creature_type: *self,
                health: 150.0,
                speed: 0.0,
                damage: 15.0,
                spore_release_radius: 3.0,
                infection_trail: false,
                is_stationary: true,
                is_boss: false,
            },
            Self::RustHorror => CreatureStats {
                creature_type: *self,
                health: 60.0,
                speed: 5.0,
                damage: 12.0,
                spore_release_radius: 0.0,
                infection_trail: false,
                is_stationary: false,
                is_boss: false,
            },
            Self::ColonyMind => CreatureStats {
                creature_type: *self,
                health: 500.0,
                speed: 2.0,
                damage: 25.0,
                spore_release_radius: 10.0,
                infection_trail: true,
                is_stationary: false,
                is_boss: true,
            },
        }
    }
}

/// Base stats for a creature type.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CreatureStats {
    /// The creature type these stats belong to.
    pub creature_type: HostileCreatureType,
    /// Base health points.
    pub health: f32,
    /// Movement speed in blocks per second.
    pub speed: f32,
    /// Base damage dealt.
    pub damage: f32,
    /// Radius of spore release on death (0.0 for none).
    pub spore_release_radius: f32,
    /// Whether this creature leaves an infection trail when moving.
    pub infection_trail: bool,
    /// Whether this creature is stationary.
    pub is_stationary: bool,
    /// Whether this creature is a boss.
    pub is_boss: bool,
}

/// Effect triggered when a hostile creature dies.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DeathEffect {
    /// Radius of spore release on death.
    pub spore_release_radius: f32,
    /// Whether the creature leaves a final infection trail.
    pub leaves_trail: bool,
    /// Whether death weakens nearby infection (`ColonyMind` only).
    pub weakens_nearby_infection: bool,
    /// Radius within which infection is weakened.
    pub infection_weaken_radius: f32,
}

impl Default for DeathEffect {
    fn default() -> Self {
        Self {
            spore_release_radius: 0.0,
            leaves_trail: false,
            weakens_nearby_infection: false,
            infection_weaken_radius: 0.0,
        }
    }
}

/// A hostile infected creature instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostileCreature {
    /// The type of this creature.
    pub creature_type: HostileCreatureType,
    /// Current world position.
    pub position: Vec3,
    /// Current health.
    pub health: f32,
    /// Maximum health.
    pub max_health: f32,
    /// Whether the creature is alive.
    pub alive: bool,
}

impl HostileCreature {
    /// Create a new hostile creature at the given position.
    #[must_use]
    pub fn new(creature_type: HostileCreatureType, position: Vec3) -> Self {
        let stats = creature_type.stats();
        Self {
            creature_type,
            position,
            health: stats.health,
            max_health: stats.health,
            alive: true,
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
    pub fn stats(&self) -> CreatureStats {
        self.creature_type.stats()
    }

    /// Get the death effect for this creature.
    #[must_use]
    pub fn on_death(&self) -> DeathEffect {
        let stats = self.stats();

        match self.creature_type {
            HostileCreatureType::ColonyMind => DeathEffect {
                spore_release_radius: stats.spore_release_radius,
                leaves_trail: stats.infection_trail,
                weakens_nearby_infection: true,
                infection_weaken_radius: 32.0,
            },
            _ => DeathEffect {
                spore_release_radius: stats.spore_release_radius,
                leaves_trail: stats.infection_trail,
                weakens_nearby_infection: false,
                infection_weaken_radius: 0.0,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spore_crawler_stats() {
        let stats = HostileCreatureType::SporeCrawler.stats();
        assert_eq!(stats.health, 20.0);
        assert_eq!(stats.speed, 8.0);
        assert_eq!(stats.damage, 5.0);
        assert_eq!(stats.spore_release_radius, 5.0);
        assert!(!stats.infection_trail);
        assert!(!stats.is_stationary);
        assert!(!stats.is_boss);
    }

    #[test]
    fn test_mycelium_walker_stats() {
        let stats = HostileCreatureType::MyceliumWalker.stats();
        assert_eq!(stats.health, 80.0);
        assert_eq!(stats.speed, 3.0);
        assert_eq!(stats.damage, 10.0);
        assert!(stats.infection_trail);
    }

    #[test]
    fn test_bloom_beast_stats() {
        let stats = HostileCreatureType::BloomBeast.stats();
        assert_eq!(stats.health, 150.0);
        assert_eq!(stats.damage, 15.0);
        assert!(stats.is_stationary);
    }

    #[test]
    fn test_rust_horror_stats() {
        let stats = HostileCreatureType::RustHorror.stats();
        assert_eq!(stats.health, 60.0);
        assert_eq!(stats.speed, 5.0);
        assert_eq!(stats.damage, 12.0);
    }

    #[test]
    fn test_colony_mind_stats() {
        let stats = HostileCreatureType::ColonyMind.stats();
        assert_eq!(stats.health, 500.0);
        assert!(stats.is_boss);
        assert!(stats.infection_trail);
    }

    #[test]
    fn test_spore_crawler_is_fastest() {
        let crawler_speed = HostileCreatureType::SporeCrawler.stats().speed;
        let walker_speed = HostileCreatureType::MyceliumWalker.stats().speed;
        let beast_speed = HostileCreatureType::BloomBeast.stats().speed;
        let horror_speed = HostileCreatureType::RustHorror.stats().speed;
        let mind_speed = HostileCreatureType::ColonyMind.stats().speed;

        assert!(crawler_speed > walker_speed);
        assert!(crawler_speed > beast_speed);
        assert!(crawler_speed > horror_speed);
        assert!(crawler_speed > mind_speed);
    }

    #[test]
    fn test_colony_mind_is_boss_with_most_health() {
        let mind_stats = HostileCreatureType::ColonyMind.stats();
        assert!(mind_stats.is_boss);

        let crawler_hp = HostileCreatureType::SporeCrawler.stats().health;
        let walker_hp = HostileCreatureType::MyceliumWalker.stats().health;
        let beast_hp = HostileCreatureType::BloomBeast.stats().health;
        let horror_hp = HostileCreatureType::RustHorror.stats().health;

        assert!(mind_stats.health > crawler_hp);
        assert!(mind_stats.health > walker_hp);
        assert!(mind_stats.health > beast_hp);
        assert!(mind_stats.health > horror_hp);
    }

    #[test]
    fn test_take_damage_reduces_health() {
        let mut creature = HostileCreature::new(
            HostileCreatureType::MyceliumWalker,
            Vec3::ZERO,
        );
        assert_eq!(creature.health, 80.0);

        let remaining = creature.take_damage(30.0);
        assert_eq!(remaining, 50.0);
        assert_eq!(creature.health, 50.0);
        assert!(creature.is_alive());
    }

    #[test]
    fn test_death_when_health_reaches_zero() {
        let mut creature = HostileCreature::new(
            HostileCreatureType::SporeCrawler,
            Vec3::ZERO,
        );
        assert!(creature.is_alive());

        creature.take_damage(20.0);
        assert!(!creature.is_alive());
        assert_eq!(creature.health, 0.0);
    }

    #[test]
    fn test_crawler_death_releases_spores() {
        let creature = HostileCreature::new(
            HostileCreatureType::SporeCrawler,
            Vec3::ZERO,
        );
        let death_effect = creature.on_death();
        assert_eq!(death_effect.spore_release_radius, 5.0);
    }

    #[test]
    fn test_walker_leaves_infection_trail() {
        let stats = HostileCreatureType::MyceliumWalker.stats();
        assert!(stats.infection_trail);
    }

    #[test]
    fn test_colony_mind_death_weakens_infection() {
        let creature = HostileCreature::new(
            HostileCreatureType::ColonyMind,
            Vec3::ZERO,
        );
        let death_effect = creature.on_death();
        assert!(death_effect.weakens_nearby_infection);
        assert_eq!(death_effect.infection_weaken_radius, 32.0);
    }

    #[test]
    fn test_bloom_beast_is_stationary() {
        let stats = HostileCreatureType::BloomBeast.stats();
        assert!(stats.is_stationary);
        assert_eq!(stats.speed, 0.0);
    }

    #[test]
    fn test_display_formats_creature_names() {
        assert_eq!(format!("{}", HostileCreatureType::SporeCrawler), "Spore Crawler");
        assert_eq!(format!("{}", HostileCreatureType::MyceliumWalker), "Mycelium Walker");
        assert_eq!(format!("{}", HostileCreatureType::BloomBeast), "Bloom Beast");
        assert_eq!(format!("{}", HostileCreatureType::RustHorror), "Rust Horror");
        assert_eq!(format!("{}", HostileCreatureType::ColonyMind), "Colony Mind");
    }
}
