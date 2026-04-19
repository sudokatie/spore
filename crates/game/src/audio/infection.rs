//! Infection zone audio system.
//!
//! Provides ambient sounds and audio cues based on infection intensity.

/// Audio zones based on infection intensity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InfectionAudioZone {
    /// Clean area with no infection (0-5%).
    CleanZone,
    /// Lightly exposed area (5-25%).
    ExposedZone,
    /// Actively infected area (25-60%).
    InfectedZone,
    /// Heavily colonized biomass area (60%+).
    BiomassZone,
    /// Area that has been burned/purified.
    BurnedZone,
}

/// Audio controller for infection-based sounds.
#[derive(Debug, Clone, Default)]
pub struct InfectionAudio {
    _private: (),
}

impl InfectionAudio {
    /// Creates a new infection audio controller.
    #[must_use]
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Determines the audio zone based on infection percentage.
    ///
    /// # Arguments
    /// * `infection_percentage` - Percentage of infection (0.0 to 100.0)
    #[must_use]
    pub fn get_zone(&self, infection_percentage: f32) -> InfectionAudioZone {
        match infection_percentage {
            p if p < 5.0 => InfectionAudioZone::CleanZone,
            p if p < 25.0 => InfectionAudioZone::ExposedZone,
            p if p < 60.0 => InfectionAudioZone::InfectedZone,
            _ => InfectionAudioZone::BiomassZone,
        }
    }

    /// Gets the ambient sound file path for a zone.
    #[must_use]
    pub fn get_zone_sound(&self, zone: InfectionAudioZone) -> &'static str {
        match zone {
            InfectionAudioZone::CleanZone => "audio/ambient/clean_zone.ogg",
            InfectionAudioZone::ExposedZone => "audio/ambient/exposed_zone.ogg",
            InfectionAudioZone::InfectedZone => "audio/ambient/infected_zone.ogg",
            InfectionAudioZone::BiomassZone => "audio/ambient/biomass_zone.ogg",
            InfectionAudioZone::BurnedZone => "audio/ambient/burned_zone.ogg",
        }
    }

    /// Gets the biomass pulse frequency (heartbeat rate) based on infection.
    ///
    /// Returns frequency in Hz, ranging from 0.5 Hz (slow) to 2.0 Hz (fast).
    #[must_use]
    pub fn get_biomass_pulse_frequency(&self, infection_percentage: f32) -> f32 {
        let clamped = infection_percentage.clamp(0.0, 100.0);
        // Exponential scaling for more dramatic effect at high infection
        let normalized = clamped / 100.0;
        0.5 + 1.5 * normalized * normalized
    }

    /// Gets the spore release sound effect path.
    #[must_use]
    pub fn get_spore_release_sound(&self) -> &'static str {
        "audio/sfx/spore_release.ogg"
    }

    /// Gets the death sound for a creature type.
    #[must_use]
    pub fn get_creature_death_sound(&self, creature_type: &str) -> &'static str {
        match creature_type {
            "infected_deer" => "audio/sfx/infected_deer_death.ogg",
            "spore_zombie" => "audio/sfx/spore_zombie_death.ogg",
            "fungal_stalker" => "audio/sfx/fungal_stalker_death.ogg",
            "bloater" => "audio/sfx/bloater_death.ogg",
            "mycoid_hound" => "audio/sfx/mycoid_hound_death.ogg",
            _ => "audio/sfx/generic_death.ogg",
        }
    }

    /// Gets the infection spread sound.
    #[must_use]
    pub fn get_infection_spread_sound(&self) -> &'static str {
        "audio/sfx/infection_spread.ogg"
    }

    /// Gets the biomass growth sound.
    #[must_use]
    pub fn get_biomass_growth_sound(&self) -> &'static str {
        "audio/sfx/biomass_growth.ogg"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_zone_threshold() {
        let audio = InfectionAudio::new();

        assert_eq!(audio.get_zone(0.0), InfectionAudioZone::CleanZone);
        assert_eq!(audio.get_zone(4.9), InfectionAudioZone::CleanZone);
    }

    #[test]
    fn test_exposed_zone_threshold() {
        let audio = InfectionAudio::new();

        assert_eq!(audio.get_zone(5.0), InfectionAudioZone::ExposedZone);
        assert_eq!(audio.get_zone(24.9), InfectionAudioZone::ExposedZone);
    }

    #[test]
    fn test_infected_zone_threshold() {
        let audio = InfectionAudio::new();

        assert_eq!(audio.get_zone(25.0), InfectionAudioZone::InfectedZone);
        assert_eq!(audio.get_zone(59.9), InfectionAudioZone::InfectedZone);
    }

    #[test]
    fn test_biomass_zone_threshold() {
        let audio = InfectionAudio::new();

        assert_eq!(audio.get_zone(60.0), InfectionAudioZone::BiomassZone);
        assert_eq!(audio.get_zone(100.0), InfectionAudioZone::BiomassZone);
    }

    #[test]
    fn test_zone_sounds_unique() {
        let audio = InfectionAudio::new();

        let clean = audio.get_zone_sound(InfectionAudioZone::CleanZone);
        let exposed = audio.get_zone_sound(InfectionAudioZone::ExposedZone);
        let infected = audio.get_zone_sound(InfectionAudioZone::InfectedZone);
        let biomass = audio.get_zone_sound(InfectionAudioZone::BiomassZone);
        let burned = audio.get_zone_sound(InfectionAudioZone::BurnedZone);

        assert_ne!(clean, exposed);
        assert_ne!(exposed, infected);
        assert_ne!(infected, biomass);
        assert_ne!(biomass, burned);
    }

    #[test]
    fn test_pulse_frequency_min() {
        let audio = InfectionAudio::new();
        let freq = audio.get_biomass_pulse_frequency(0.0);

        assert!((freq - 0.5).abs() < f32::EPSILON);
    }

    #[test]
    fn test_pulse_frequency_max() {
        let audio = InfectionAudio::new();
        let freq = audio.get_biomass_pulse_frequency(100.0);

        assert!((freq - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_pulse_frequency_increases() {
        let audio = InfectionAudio::new();
        let low = audio.get_biomass_pulse_frequency(20.0);
        let high = audio.get_biomass_pulse_frequency(80.0);

        assert!(high > low, "Higher infection should have faster pulse");
    }

    #[test]
    fn test_creature_death_sounds() {
        let audio = InfectionAudio::new();

        assert!(audio.get_creature_death_sound("infected_deer").contains("infected_deer"));
        assert!(audio.get_creature_death_sound("spore_zombie").contains("spore_zombie"));
        assert!(audio.get_creature_death_sound("unknown").contains("generic"));
    }

    #[test]
    fn test_spore_release_sound_exists() {
        let audio = InfectionAudio::new();
        let path = audio.get_spore_release_sound();

        assert!(path.contains("spore_release"));
        assert!(path.ends_with(".ogg"));
    }
}
