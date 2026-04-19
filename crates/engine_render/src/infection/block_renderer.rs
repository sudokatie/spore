//! Infection block rendering with strain-specific colors and effects.

use engine_physics::infection::{InfectionState, StrainType};

/// RGBA color for CreepingMold strain.
pub const CREEPING_MOLD_COLOR: [f32; 4] = [0.4, 0.6, 0.2, 1.0];

/// RGBA color for RustBlight strain.
pub const RUST_BLIGHT_COLOR: [f32; 4] = [0.8, 0.4, 0.1, 1.0];

/// RGBA color for SporeStorm strain.
pub const SPORE_STORM_COLOR: [f32; 4] = [0.6, 0.3, 0.7, 1.0];

/// RGBA color for dead/charred blocks.
pub const DEAD_COLOR: [f32; 4] = [0.2, 0.15, 0.1, 0.8];

/// Renderer for infection block visual states.
#[derive(Debug, Clone, Default)]
pub struct InfectionBlockRenderer {
    _private: (),
}

impl InfectionBlockRenderer {
    /// Creates a new infection block renderer.
    #[must_use]
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Gets the base color for a strain type.
    #[must_use]
    pub fn get_strain_color(strain: StrainType) -> [f32; 4] {
        match strain {
            StrainType::CreepingMold => CREEPING_MOLD_COLOR,
            StrainType::RustBlight => RUST_BLIGHT_COLOR,
            StrainType::SporeStorm => SPORE_STORM_COLOR,
        }
    }

    /// Gets the RGBA color for a block based on infection state and strain.
    ///
    /// - Clean: transparent (invisible overlay)
    /// - Exposed: strain color at 0.3 alpha
    /// - Infected: strain color at 0.6 alpha
    /// - Biomass: strain color at 0.9 alpha with pulse effect
    /// - Dead: charred gray-brown
    #[must_use]
    pub fn get_block_color(&self, infection_state: InfectionState, strain: StrainType) -> [f32; 4] {
        match infection_state {
            InfectionState::Clean => [0.0, 0.0, 0.0, 0.0],
            InfectionState::Exposed => {
                let base = Self::get_strain_color(strain);
                [base[0], base[1], base[2], 0.3]
            }
            InfectionState::Infected => {
                let base = Self::get_strain_color(strain);
                [base[0], base[1], base[2], 0.6]
            }
            InfectionState::Biomass => {
                let base = Self::get_strain_color(strain);
                [base[0], base[1], base[2], 0.9]
            }
            InfectionState::Dead => DEAD_COLOR,
        }
    }

    /// Gets the pulse intensity for biomass glow effect.
    ///
    /// Returns a value between 0.5 and 1.0 based on a sine wave.
    #[must_use]
    pub fn get_pulse_intensity(&self, tick: u64) -> f32 {
        let phase = (tick as f32 * 0.1).sin();
        0.75 + 0.25 * phase
    }

    /// Gets the final color with pulse applied for biomass blocks.
    #[must_use]
    pub fn get_block_color_with_pulse(
        &self,
        infection_state: InfectionState,
        strain: StrainType,
        tick: u64,
    ) -> [f32; 4] {
        let mut color = self.get_block_color(infection_state, strain);

        if infection_state == InfectionState::Biomass {
            let pulse = self.get_pulse_intensity(tick);
            color[0] *= pulse;
            color[1] *= pulse;
            color[2] *= pulse;
        }

        color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_block_transparent() {
        let renderer = InfectionBlockRenderer::new();
        let color = renderer.get_block_color(InfectionState::Clean, StrainType::CreepingMold);

        assert_eq!(color, [0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn test_exposed_block_low_alpha() {
        let renderer = InfectionBlockRenderer::new();
        let color = renderer.get_block_color(InfectionState::Exposed, StrainType::CreepingMold);

        assert!((color[3] - 0.3).abs() < f32::EPSILON);
        assert!((color[0] - 0.4).abs() < f32::EPSILON);
    }

    #[test]
    fn test_infected_block_medium_alpha() {
        let renderer = InfectionBlockRenderer::new();
        let color = renderer.get_block_color(InfectionState::Infected, StrainType::RustBlight);

        assert!((color[3] - 0.6).abs() < f32::EPSILON);
        assert!((color[0] - 0.8).abs() < f32::EPSILON);
    }

    #[test]
    fn test_biomass_block_high_alpha() {
        let renderer = InfectionBlockRenderer::new();
        let color = renderer.get_block_color(InfectionState::Biomass, StrainType::SporeStorm);

        assert!((color[3] - 0.9).abs() < f32::EPSILON);
        assert!((color[0] - 0.6).abs() < f32::EPSILON);
    }

    #[test]
    fn test_dead_block_charred_color() {
        let renderer = InfectionBlockRenderer::new();
        let color = renderer.get_block_color(InfectionState::Dead, StrainType::CreepingMold);

        assert_eq!(color, DEAD_COLOR);
    }

    #[test]
    fn test_pulse_intensity_range() {
        let renderer = InfectionBlockRenderer::new();

        for tick in 0..100 {
            let intensity = renderer.get_pulse_intensity(tick);
            assert!(intensity >= 0.5, "Intensity {} should be >= 0.5", intensity);
            assert!(intensity <= 1.0, "Intensity {} should be <= 1.0", intensity);
        }
    }

    #[test]
    fn test_strain_colors_distinct() {
        let mold = InfectionBlockRenderer::get_strain_color(StrainType::CreepingMold);
        let rust = InfectionBlockRenderer::get_strain_color(StrainType::RustBlight);
        let spore = InfectionBlockRenderer::get_strain_color(StrainType::SporeStorm);

        assert_ne!(mold, rust);
        assert_ne!(mold, spore);
        assert_ne!(rust, spore);
    }

    #[test]
    fn test_biomass_pulse_varies_color() {
        let renderer = InfectionBlockRenderer::new();
        let color_t0 = renderer.get_block_color_with_pulse(
            InfectionState::Biomass,
            StrainType::CreepingMold,
            0,
        );
        let color_t15 = renderer.get_block_color_with_pulse(
            InfectionState::Biomass,
            StrainType::CreepingMold,
            15,
        );

        // Colors should differ due to pulse
        assert!(
            (color_t0[0] - color_t15[0]).abs() > 0.01
                || (color_t0[1] - color_t15[1]).abs() > 0.01,
            "Biomass color should vary with tick"
        );
    }

    #[test]
    fn test_non_biomass_no_pulse_effect() {
        let renderer = InfectionBlockRenderer::new();
        let color_t0 = renderer.get_block_color_with_pulse(
            InfectionState::Infected,
            StrainType::RustBlight,
            0,
        );
        let color_t50 = renderer.get_block_color_with_pulse(
            InfectionState::Infected,
            StrainType::RustBlight,
            50,
        );

        assert_eq!(color_t0, color_t50, "Non-biomass should not pulse");
    }
}
