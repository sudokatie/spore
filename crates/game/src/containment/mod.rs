//! Containment systems for managing quarantine zones.
//!
//! Provides zone management for containing infection spread,
//! tracking breaches, and monitoring zone status.

pub mod chemical;
pub mod decontamination;
pub mod quarantine;

pub use chemical::{
    ChemicalApplication, ChemicalTreatment, FungicideEffectiveness, FungicideType,
    ResistanceTracker,
};
pub use decontamination::{DeconKit, DeconManager, DeconStation};
pub use quarantine::{QuarantineManager, QuarantineStatus, QuarantineZone};
