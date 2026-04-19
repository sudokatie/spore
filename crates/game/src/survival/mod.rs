//! Survival mechanics: health, hunger, and status effects.

mod combat;
mod death;
mod exposure;
mod health;
mod hunger;
mod mining;

pub use combat::{
    attempt_attack, calculate_knockback, can_attack, AttackCooldown, AttackResult, CombatStats,
};
pub use death::{
    DeathCause, DeathHandler, DeathResult, DroppedItem, ITEM_DESPAWN_TIME, PICKUP_DELAY_SECS,
};
pub use exposure::{
    ExposureEffect, SporeExposure, DEFAULT_EXPOSURE_RATE, DEFAULT_RECOVERY_RATE,
    DECONTAMINATION_DURABILITY_RESTORE, MASK_DEGRADATION_RATE, MAX_MASK_FILTER,
    THRESHOLD_COUGHING, THRESHOLD_CRITICAL, THRESHOLD_DEATH, THRESHOLD_HALLUCINATIONS,
};
pub use health::{DamageSource, Health};
pub use hunger::Hunger;
pub use mining::{
    calculate_mining_time, MiningProgress, MiningResult, BlockPos, BASE_MINE_TIME_SECS,
    BASE_MINING_SPEED,
};
