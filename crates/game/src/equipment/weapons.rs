//! Infection combat weapons for the Spore game.
//!
//! Defines weapons specifically designed to combat fungal infection,
//! including flamethrowers, fungicide grenades, UV emitters, and cryo launchers.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Types of anti-infection weapons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InfectionWeaponType {
    /// Burns infection with sustained fire.
    Flamethrower,
    /// Disperses fungicide over an area.
    FungicideGrenade,
    /// Emits UV light that damages fungal cells.
    UVEmitter,
    /// Freezes and shatters infected material.
    CryoLauncher,
}

impl fmt::Display for InfectionWeaponType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Flamethrower => write!(f, "Flamethrower"),
            Self::FungicideGrenade => write!(f, "Fungicide Grenade"),
            Self::UVEmitter => write!(f, "UV Emitter"),
            Self::CryoLauncher => write!(f, "Cryo Launcher"),
        }
    }
}

impl InfectionWeaponType {
    /// Get the base stats for this weapon type.
    #[must_use]
    pub fn stats(&self) -> WeaponStats {
        match self {
            Self::Flamethrower => WeaponStats {
                weapon_type: *self,
                damage: 15.0,
                range: 5.0,
                area_of_effect: 3.0,
                ammo_cost: 1,
                effective_against_infection: true,
            },
            Self::FungicideGrenade => WeaponStats {
                weapon_type: *self,
                damage: 0.0,
                range: 15.0,
                area_of_effect: 5.0,
                ammo_cost: 1,
                effective_against_infection: true,
            },
            Self::UVEmitter => WeaponStats {
                weapon_type: *self,
                damage: 8.0,
                range: 10.0,
                area_of_effect: 0.0,
                ammo_cost: 1,
                effective_against_infection: true,
            },
            Self::CryoLauncher => WeaponStats {
                weapon_type: *self,
                damage: 5.0,
                range: 12.0,
                area_of_effect: 4.0,
                ammo_cost: 1,
                effective_against_infection: true,
            },
        }
    }

    /// Get the maximum ammo capacity for this weapon type.
    #[must_use]
    pub fn max_ammo(&self) -> u32 {
        match self {
            Self::Flamethrower => 100,
            Self::FungicideGrenade => 5,
            Self::UVEmitter => 200,
            Self::CryoLauncher => 10,
        }
    }
}

/// Stats for a weapon type.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WeaponStats {
    /// The weapon type these stats belong to.
    pub weapon_type: InfectionWeaponType,
    /// Damage dealt per use.
    pub damage: f32,
    /// Maximum range in units.
    pub range: f32,
    /// Area of effect radius (0.0 for single target).
    pub area_of_effect: f32,
    /// Ammo consumed per use.
    pub ammo_cost: u32,
    /// Whether this weapon is effective against infection.
    pub effective_against_infection: bool,
}

/// The effect produced when a weapon is used.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WeaponEffect {
    /// The weapon type that produced this effect.
    pub weapon_type: InfectionWeaponType,
    /// Damage dealt.
    pub damage: f32,
    /// Range of the effect.
    pub range: f32,
    /// Area of effect radius.
    pub area_of_effect: f32,
    /// Whether this effect damages infection.
    pub affects_infection: bool,
}

/// An anti-infection weapon instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfectionWeapon {
    /// The type of this weapon.
    pub weapon_type: InfectionWeaponType,
    /// Current ammo count.
    ammo: u32,
    /// Maximum ammo capacity.
    max_ammo: u32,
}

impl InfectionWeapon {
    /// Create a new weapon of the specified type with full ammo.
    #[must_use]
    pub fn new(weapon_type: InfectionWeaponType) -> Self {
        let max_ammo = weapon_type.max_ammo();
        Self {
            weapon_type,
            ammo: max_ammo,
            max_ammo,
        }
    }

    /// Use the weapon, consuming ammo and producing an effect.
    ///
    /// Returns None if there is no ammo remaining.
    pub fn use_weapon(&mut self) -> Option<WeaponEffect> {
        let stats = self.weapon_type.stats();
        if self.ammo < stats.ammo_cost {
            return None;
        }

        self.ammo -= stats.ammo_cost;

        Some(WeaponEffect {
            weapon_type: self.weapon_type,
            damage: stats.damage,
            range: stats.range,
            area_of_effect: stats.area_of_effect,
            affects_infection: stats.effective_against_infection,
        })
    }

    /// Reload the weapon with the specified amount of ammo.
    ///
    /// Ammo is capped at max_ammo.
    pub fn reload(&mut self, amount: u32) {
        self.ammo = (self.ammo + amount).min(self.max_ammo);
    }

    /// Get the current ammo count.
    #[must_use]
    pub fn ammo_remaining(&self) -> u32 {
        self.ammo
    }

    /// Get the stats for this weapon.
    #[must_use]
    pub fn stats(&self) -> WeaponStats {
        self.weapon_type.stats()
    }

    /// Get the maximum ammo capacity.
    #[must_use]
    pub fn max_ammo(&self) -> u32 {
        self.max_ammo
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flamethrower_stats() {
        let stats = InfectionWeaponType::Flamethrower.stats();
        assert_eq!(stats.damage, 15.0);
        assert_eq!(stats.range, 5.0);
        assert_eq!(stats.area_of_effect, 3.0);
        assert!(stats.effective_against_infection);
    }

    #[test]
    fn test_fungicide_grenade_stats() {
        let stats = InfectionWeaponType::FungicideGrenade.stats();
        assert_eq!(stats.damage, 0.0);
        assert_eq!(stats.range, 15.0);
        assert_eq!(stats.area_of_effect, 5.0);
        assert!(stats.effective_against_infection);
    }

    #[test]
    fn test_uv_emitter_stats() {
        let stats = InfectionWeaponType::UVEmitter.stats();
        assert_eq!(stats.damage, 8.0);
        assert_eq!(stats.range, 10.0);
        assert_eq!(stats.area_of_effect, 0.0);
        assert!(stats.effective_against_infection);
    }

    #[test]
    fn test_cryo_launcher_stats() {
        let stats = InfectionWeaponType::CryoLauncher.stats();
        assert_eq!(stats.damage, 5.0);
        assert_eq!(stats.range, 12.0);
        assert_eq!(stats.area_of_effect, 4.0);
        assert!(stats.effective_against_infection);
    }

    #[test]
    fn test_use_reduces_ammo() {
        let mut weapon = InfectionWeapon::new(InfectionWeaponType::Flamethrower);
        let initial = weapon.ammo_remaining();
        weapon.use_weapon();
        assert_eq!(weapon.ammo_remaining(), initial - 1);
    }

    #[test]
    fn test_no_ammo_returns_none() {
        let mut weapon = InfectionWeapon::new(InfectionWeaponType::FungicideGrenade);
        for _ in 0..5 {
            weapon.use_weapon();
        }
        assert_eq!(weapon.ammo_remaining(), 0);
        assert!(weapon.use_weapon().is_none());
    }

    #[test]
    fn test_reload_restores_ammo() {
        let mut weapon = InfectionWeapon::new(InfectionWeaponType::UVEmitter);
        for _ in 0..50 {
            weapon.use_weapon();
        }
        let depleted = weapon.ammo_remaining();
        weapon.reload(30);
        assert_eq!(weapon.ammo_remaining(), depleted + 30);
    }

    #[test]
    fn test_all_effective_against_infection() {
        assert!(InfectionWeaponType::Flamethrower.stats().effective_against_infection);
        assert!(InfectionWeaponType::FungicideGrenade.stats().effective_against_infection);
        assert!(InfectionWeaponType::UVEmitter.stats().effective_against_infection);
        assert!(InfectionWeaponType::CryoLauncher.stats().effective_against_infection);
    }

    #[test]
    fn test_flamethrower_highest_damage() {
        let flamethrower = InfectionWeaponType::Flamethrower.stats().damage;
        let fungicide = InfectionWeaponType::FungicideGrenade.stats().damage;
        let uv = InfectionWeaponType::UVEmitter.stats().damage;
        let cryo = InfectionWeaponType::CryoLauncher.stats().damage;

        assert!(flamethrower > fungicide);
        assert!(flamethrower > uv);
        assert!(flamethrower > cryo);
    }

    #[test]
    fn test_fungicide_grenade_has_aoe() {
        let stats = InfectionWeaponType::FungicideGrenade.stats();
        assert!(stats.area_of_effect > 0.0);
        assert_eq!(stats.area_of_effect, 5.0);
    }
}
