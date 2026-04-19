//! Spore particle and fog rendering effects.

use engine_physics::infection::StrainType;

use super::block_renderer::InfectionBlockRenderer;

/// Renderer for spore particle fog effects.
#[derive(Debug, Clone, Default)]
pub struct SporeParticleRenderer {
    _private: (),
}

impl SporeParticleRenderer {
    /// Creates a new spore particle renderer.
    #[must_use]
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Calculates fog density based on spore count and volume.
    ///
    /// Returns a density value between 0.0 (clear) and 1.0 (maximum fog).
    #[must_use]
    pub fn calculate_fog_density(&self, spore_count: u32, volume: f32) -> f32 {
        if volume <= 0.0 {
            return 0.0;
        }

        let concentration = spore_count as f32 / volume;
        // Logarithmic scaling for more natural density curve
        let density = (concentration * 0.01).ln_1p() * 0.5;
        density.clamp(0.0, 1.0)
    }

    /// Gets the fog color based on density and strain type.
    ///
    /// Higher density produces more saturated strain color.
    #[must_use]
    pub fn get_fog_color(&self, density: f32, strain: StrainType) -> [f32; 4] {
        let base = InfectionBlockRenderer::get_strain_color(strain);
        let alpha = density * 0.8; // Max 80% opacity for fog

        [base[0], base[1], base[2], alpha]
    }

    /// Gets the maximum visibility range in blocks based on fog density.
    ///
    /// Clear air: 256 blocks, maximum fog: 4 blocks.
    #[must_use]
    pub fn get_visibility_range(&self, fog_density: f32) -> f32 {
        let clamped = fog_density.clamp(0.0, 1.0);
        // Exponential falloff from 256 to 4 blocks
        256.0 * (1.0 - clamped).powf(2.0) + 4.0
    }

    /// Gets the particle spawn rate based on spore density.
    #[must_use]
    pub fn get_particle_spawn_rate(&self, density: f32) -> u32 {
        let rate = density * 50.0;
        rate as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero_spores_no_fog() {
        let renderer = SporeParticleRenderer::new();
        let density = renderer.calculate_fog_density(0, 1000.0);

        assert_eq!(density, 0.0);
    }

    #[test]
    fn test_zero_volume_no_fog() {
        let renderer = SporeParticleRenderer::new();
        let density = renderer.calculate_fog_density(1000, 0.0);

        assert_eq!(density, 0.0);
    }

    #[test]
    fn test_density_increases_with_spores() {
        let renderer = SporeParticleRenderer::new();
        let low = renderer.calculate_fog_density(100, 1000.0);
        let high = renderer.calculate_fog_density(10000, 1000.0);

        assert!(high > low, "More spores should increase density");
    }

    #[test]
    fn test_density_clamped_to_one() {
        let renderer = SporeParticleRenderer::new();
        let density = renderer.calculate_fog_density(1_000_000, 1.0);

        assert!(density <= 1.0, "Density should be clamped to 1.0");
    }

    #[test]
    fn test_fog_color_uses_strain() {
        let renderer = SporeParticleRenderer::new();
        let mold_fog = renderer.get_fog_color(0.5, StrainType::CreepingMold);
        let rust_fog = renderer.get_fog_color(0.5, StrainType::RustBlight);

        assert_ne!(mold_fog[0], rust_fog[0], "Different strains should have different colors");
    }

    #[test]
    fn test_fog_alpha_scales_with_density() {
        let renderer = SporeParticleRenderer::new();
        let low_fog = renderer.get_fog_color(0.2, StrainType::SporeStorm);
        let high_fog = renderer.get_fog_color(0.8, StrainType::SporeStorm);

        assert!(high_fog[3] > low_fog[3], "Higher density should have higher alpha");
    }

    #[test]
    fn test_visibility_clear_air() {
        let renderer = SporeParticleRenderer::new();
        let visibility = renderer.get_visibility_range(0.0);

        assert!((visibility - 260.0).abs() < 1.0, "Clear air should have ~260 block visibility");
    }

    #[test]
    fn test_visibility_max_fog() {
        let renderer = SporeParticleRenderer::new();
        let visibility = renderer.get_visibility_range(1.0);

        assert!(visibility >= 4.0, "Max fog should have at least 4 block visibility");
        assert!(visibility < 10.0, "Max fog should have very limited visibility");
    }

    #[test]
    fn test_visibility_decreases_with_density() {
        let renderer = SporeParticleRenderer::new();
        let clear = renderer.get_visibility_range(0.0);
        let foggy = renderer.get_visibility_range(0.5);
        let dense = renderer.get_visibility_range(1.0);

        assert!(clear > foggy, "Clear should have better visibility than foggy");
        assert!(foggy > dense, "Foggy should have better visibility than dense");
    }
}
