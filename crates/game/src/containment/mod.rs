//! Containment systems for managing quarantine zones.
//!
//! Provides zone management for containing infection spread,
//! tracking breaches, and monitoring zone status.

pub mod quarantine;

pub use quarantine::{QuarantineManager, QuarantineStatus, QuarantineZone};
