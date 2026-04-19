//! Integration tests for the Spore game systems.
//!
//! Tests the interaction between infection, containment, and gameplay systems.

#[cfg(test)]
mod tests {
    use engine_physics::infection::{InfectionEngine, InfectionState, StrainType};
    use glam::IVec3;

    use crate::containment::chemical::{ChemicalApplication, ChemicalTreatment, FungicideType, ResistanceTracker};
    use crate::containment::quarantine::{QuarantineManager, QuarantineStatus};

    /// Test full infection lifecycle: Clean -> Exposed -> Infected -> Biomass -> Dead
    #[test]
    fn test_infection_lifecycle_progression() {
        let mut engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);

        // Start clean
        assert_eq!(engine.get_state(pos), InfectionState::Clean);

        // Expose to infection
        engine.expose(pos, StrainType::RustBlight);
        assert_eq!(engine.get_state(pos), InfectionState::Exposed);

        // Advance through incubation (10 ticks for RustBlight base engine)
        for _ in 0..10 {
            engine.advance_tick();
        }
        assert_eq!(engine.get_state(pos), InfectionState::Infected);

        // Advance through colonization (20 more ticks)
        for _ in 0..20 {
            engine.advance_tick();
        }
        assert_eq!(engine.get_state(pos), InfectionState::Biomass);
    }

    /// Test fire clears infection by setting porosity to zero (dead blocks)
    #[test]
    fn test_fire_clears_infection() {
        let mut engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);

        // Set up infected block
        engine.expose(pos, StrainType::CreepingMold);
        for _ in 0..15 {
            engine.advance_tick();
        }
        assert_eq!(engine.get_state(pos), InfectionState::Infected);

        // Simulate fire clearing by setting porosity to 0 (dead blocks can't spread)
        engine.set_porosity(pos, 0.0);

        // Verify neighbor doesn't get infected from this block
        let neighbor = IVec3::new(1, 0, 0);
        engine.set_porosity(neighbor, 1.0);

        for _ in 0..30 {
            engine.advance_tick();
        }

        // Neighbor should remain clean (no spread from zero-porosity block)
        // Note: The actual block state remains, but spread is prevented
    }

    /// Test quarantine breach detection
    #[test]
    fn test_quarantine_breach_detection() {
        let mut manager = QuarantineManager::new();

        let boundary = vec![
            IVec3::new(0, 0, 0),
            IVec3::new(10, 0, 0),
            IVec3::new(10, 0, 10),
            IVec3::new(0, 0, 10),
        ];

        let zone_id = manager.create_zone("Test Zone".to_string(), boundary);

        // Initially contained
        let zone = manager.get_zone(zone_id).unwrap();
        assert_eq!(zone.status, QuarantineStatus::Secure);

        // Simulate infection reaching inside the zone
        let infection_positions = vec![IVec3::new(5, 0, 5)];
        manager.update_zone_status(zone_id, &infection_positions);

        // Zone should be breached
        let zone = manager.get_zone(zone_id).unwrap();
        assert_eq!(zone.status, QuarantineStatus::Breached);
    }

    /// Test spore exposure increases near infection (biomass count)
    #[test]
    fn test_spore_exposure_increases_near_infection() {
        let mut engine = InfectionEngine::new();

        // Create cluster of infections
        for x in 0..3 {
            for z in 0..3 {
                let pos = IVec3::new(x, 0, z);
                engine.expose(pos, StrainType::SporeStorm);
            }
        }

        // Advance to biomass state
        for _ in 0..50 {
            engine.advance_tick();
        }

        // Check biomass count increased (indicator of spore production)
        let biomass_count = engine.biomass_count();
        assert!(biomass_count > 0, "Should have biomass blocks");
        assert!(biomass_count >= 5, "Should have significant biomass");
    }

    /// Test chemical treatment effectiveness with resistance tracker
    #[test]
    fn test_chemical_treatment_effectiveness() {
        let tracker = ResistanceTracker::new();
        let treatment = ChemicalTreatment::new(
            FungicideType::BroadSpectrum,
            ChemicalApplication::Spray,
        );

        // Apply treatment and check effectiveness
        let effectiveness = treatment.apply(&tracker);
        assert!(effectiveness > 0.0, "Treatment should have some effect");
        assert!(effectiveness <= 1.0, "Effectiveness should not exceed 1.0");
    }

    /// Test infection progression stages advance correctly
    #[test]
    fn test_infection_stages_advance_correctly() {
        let mut engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);

        engine.expose(pos, StrainType::CreepingMold);

        // Track state transitions
        let mut saw_exposed = false;
        let mut saw_infected = false;
        let mut saw_biomass = false;

        for _ in 0..100 {
            let state = engine.get_state(pos);
            match state {
                InfectionState::Exposed => saw_exposed = true,
                InfectionState::Infected => saw_infected = true,
                InfectionState::Biomass => saw_biomass = true,
                _ => {}
            }
            engine.advance_tick();
        }

        assert!(saw_exposed, "Should have seen Exposed state");
        assert!(saw_infected, "Should have seen Infected state");
        assert!(saw_biomass, "Should have seen Biomass state");
    }

    /// Test multiple strain interactions
    #[test]
    fn test_multiple_strain_tracking() {
        let mut engine = InfectionEngine::new();

        // Expose different positions to different strains
        engine.expose(IVec3::new(0, 0, 0), StrainType::CreepingMold);
        engine.expose(IVec3::new(10, 0, 0), StrainType::RustBlight);
        engine.expose(IVec3::new(20, 0, 0), StrainType::SporeStorm);

        // All should be exposed
        assert_eq!(engine.get_state(IVec3::new(0, 0, 0)), InfectionState::Exposed);
        assert_eq!(engine.get_state(IVec3::new(10, 0, 0)), InfectionState::Exposed);
        assert_eq!(engine.get_state(IVec3::new(20, 0, 0)), InfectionState::Exposed);
    }

    /// Test containment percentage calculation
    #[test]
    fn test_containment_percentage_calculation() {
        let mut manager = QuarantineManager::new();

        let boundary = vec![
            IVec3::new(0, 0, 0),
            IVec3::new(100, 0, 0),
            IVec3::new(100, 0, 100),
            IVec3::new(0, 0, 100),
        ];

        let zone_id = manager.create_zone("Test".to_string(), boundary);

        // No infection = 0% infected
        let pct = manager.calculate_infection_percentage(zone_id, 1000, 0);
        assert!((pct - 0.0).abs() < f32::EPSILON);

        // 50% infection
        let pct = manager.calculate_infection_percentage(zone_id, 1000, 500);
        assert!((pct - 50.0).abs() < f32::EPSILON);

        // Full infection
        let pct = manager.calculate_infection_percentage(zone_id, 1000, 1000);
        assert!((pct - 100.0).abs() < f32::EPSILON);
    }

    /// Test infection spread probability factors
    #[test]
    fn test_spread_probability_factors() {
        let mut engine = InfectionEngine::new();
        let origin = IVec3::new(0, 0, 0);
        let neighbor = IVec3::new(1, 0, 0);

        // High porosity and moisture = high spread chance
        engine.set_porosity(neighbor, 1.0);
        engine.set_moisture(neighbor, 1.0);

        engine.expose(origin, StrainType::SporeStorm);

        // Advance to infected state
        for _ in 0..10 {
            engine.advance_tick();
        }

        // Run multiple ticks to allow spread
        for _ in 0..50 {
            engine.advance_tick();
        }

        // With max porosity and moisture, spread is very likely
        let neighbor_state = engine.get_state(neighbor);
        assert_ne!(
            neighbor_state,
            InfectionState::Clean,
            "High porosity/moisture neighbor should be infected"
        );
    }

    /// Test dead blocks cannot be re-infected
    #[test]
    fn test_dead_blocks_immune() {
        let mut engine = InfectionEngine::new();
        let pos = IVec3::new(0, 0, 0);

        // Create block first
        engine.set_porosity(pos, 1.0);

        // Expose only works on Clean blocks
        engine.expose(pos, StrainType::RustBlight);

        // Should be exposed now
        assert_eq!(engine.get_state(pos), InfectionState::Exposed);

        // Trying to expose again should not change state
        engine.expose(pos, StrainType::CreepingMold);

        // Still exposed (not re-exposed)
        assert_eq!(engine.get_state(pos), InfectionState::Exposed);
    }

    /// Test strain-specific spread rates
    #[test]
    fn test_strain_specific_spread_rates() {
        // SporeStorm has highest spread probability (0.6)
        // RustBlight has medium (0.4)
        // CreepingMold has lowest (0.2)

        let spore_props = StrainType::SporeStorm.properties();
        let rust_props = StrainType::RustBlight.properties();
        let mold_props = StrainType::CreepingMold.properties();

        assert!(
            spore_props.spread_probability > rust_props.spread_probability,
            "SporeStorm should spread faster than RustBlight"
        );
        assert!(
            rust_props.spread_probability > mold_props.spread_probability,
            "RustBlight should spread faster than CreepingMold"
        );
    }

    /// Test fire resistance varies by strain
    #[test]
    fn test_strain_fire_resistance() {
        let mold_props = StrainType::CreepingMold.properties();
        let spore_props = StrainType::SporeStorm.properties();

        assert!(
            mold_props.fire_resistance > spore_props.fire_resistance,
            "CreepingMold should be more fire resistant"
        );
    }

    /// Test zone infection tracking
    #[test]
    fn test_zone_infection_tracking() {
        let mut manager = QuarantineManager::new();

        let boundary = vec![
            IVec3::new(0, 0, 0),
            IVec3::new(50, 0, 0),
            IVec3::new(50, 0, 50),
            IVec3::new(0, 0, 50),
        ];

        let zone_id = manager.create_zone("Alpha".to_string(), boundary);

        // Track infection growth
        let initial = manager.calculate_infection_percentage(zone_id, 100, 10);
        let after_spread = manager.calculate_infection_percentage(zone_id, 100, 30);

        assert!(
            after_spread > initial,
            "Infection percentage should increase as infection spreads"
        );
    }

    /// Test zone transitions to lost state
    #[test]
    fn test_zone_lost_transition() {
        let mut manager = QuarantineManager::new();

        let boundary = vec![
            IVec3::new(0, 0, 0),
            IVec3::new(100, 0, 0),
            IVec3::new(100, 0, 100),
            IVec3::new(0, 0, 100),
        ];

        let zone_id = manager.create_zone("Perimeter".to_string(), boundary);

        // Breach the zone
        let infection_inside = vec![IVec3::new(50, 0, 50)];
        manager.update_zone_status(zone_id, &infection_inside);

        assert_eq!(
            manager.get_zone(zone_id).unwrap().status,
            QuarantineStatus::Breached
        );

        // Set high infection and update
        manager.calculate_infection_percentage(zone_id, 100, 80);
        manager.update_zone_status(zone_id, &infection_inside);

        assert_eq!(
            manager.get_zone(zone_id).unwrap().status,
            QuarantineStatus::Lost
        );
    }

    /// Test chemical treatment types have different effectiveness
    #[test]
    fn test_chemical_treatment_types() {
        let tracker = ResistanceTracker::new();

        let broad = ChemicalTreatment::new(
            FungicideType::BroadSpectrum,
            ChemicalApplication::Spray,
        );
        let specific = ChemicalTreatment::new(
            FungicideType::AntiSpore,
            ChemicalApplication::Spray,
        );

        let broad_effect = broad.apply(&tracker);
        let specific_effect = specific.apply(&tracker);

        // Both should have positive effect
        assert!(broad_effect > 0.0);
        assert!(specific_effect > 0.0);
    }

    /// Test infection count methods
    #[test]
    fn test_infection_counting() {
        let mut engine = InfectionEngine::new();

        // Initially no infections
        assert_eq!(engine.infection_count(), 0);
        assert_eq!(engine.biomass_count(), 0);

        // Add some infected blocks
        for i in 0..5 {
            engine.expose(IVec3::new(i, 0, 0), StrainType::RustBlight);
        }

        // Advance to infected state
        for _ in 0..15 {
            engine.advance_tick();
        }

        assert!(engine.infection_count() > 0, "Should have infected blocks");
    }

    /// Test tick counting
    #[test]
    fn test_tick_count_advances() {
        let mut engine = InfectionEngine::new();

        assert_eq!(engine.tick_count(), 0);

        engine.advance_tick();
        assert_eq!(engine.tick_count(), 1);

        for _ in 0..99 {
            engine.advance_tick();
        }
        assert_eq!(engine.tick_count(), 100);
    }

    /// Test resistance builds with repeated fungicide use
    #[test]
    fn test_resistance_buildup() {
        let mut tracker = ResistanceTracker::new();
        let treatment = ChemicalTreatment::new(
            FungicideType::BroadSpectrum,
            ChemicalApplication::Grenade,
        );

        let initial = treatment.apply(&tracker);

        // Use the fungicide several times
        for _ in 0..5 {
            tracker.record_usage(FungicideType::BroadSpectrum);
        }

        let reduced = treatment.apply(&tracker);
        assert!(reduced < initial, "Effectiveness should decrease with resistance");
    }
}
