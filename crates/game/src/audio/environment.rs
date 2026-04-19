//! Environment audio system.
//!
//! Provides ambient sounds based on location and weather conditions.

use super::InfectionAudioZone;

/// Audio controller for environmental sounds.
#[derive(Debug, Clone, Default)]
pub struct EnvironmentAudio {
    _private: (),
}

impl EnvironmentAudio {
    /// Creates a new environment audio controller.
    #[must_use]
    pub fn new() -> Self {
        Self { _private: () }
    }

    /// Gets the ambient sound file path for a zone.
    #[must_use]
    pub fn get_ambient_sound(&self, zone: InfectionAudioZone) -> &'static str {
        match zone {
            InfectionAudioZone::CleanZone => "audio/ambient/forest_day.ogg",
            InfectionAudioZone::ExposedZone => "audio/ambient/eerie_wind.ogg",
            InfectionAudioZone::InfectedZone => "audio/ambient/fungal_whispers.ogg",
            InfectionAudioZone::BiomassZone => "audio/ambient/pulsing_mass.ogg",
            InfectionAudioZone::BurnedZone => "audio/ambient/crackling_embers.ogg",
        }
    }

    /// Gets the weather sound file path based on weather type and zone.
    #[must_use]
    pub fn get_weather_sound(&self, weather: &str, zone: InfectionAudioZone) -> &'static str {
        match (weather, zone) {
            ("rain", InfectionAudioZone::CleanZone) => "audio/weather/rain_normal.ogg",
            ("rain", InfectionAudioZone::InfectedZone | InfectionAudioZone::BiomassZone) => {
                "audio/weather/rain_spore.ogg"
            }
            ("rain", _) => "audio/weather/rain_light.ogg",
            ("storm", _) => "audio/weather/storm_thunder.ogg",
            ("wind", InfectionAudioZone::BurnedZone) => "audio/weather/wind_ash.ogg",
            ("wind", _) => "audio/weather/wind_howl.ogg",
            ("fog", InfectionAudioZone::InfectedZone | InfectionAudioZone::BiomassZone) => {
                "audio/weather/fog_spore.ogg"
            }
            ("fog", _) => "audio/weather/fog_quiet.ogg",
            _ => "audio/weather/ambient_quiet.ogg",
        }
    }

    /// Gets the combat sound file path for a weapon type.
    #[must_use]
    pub fn get_combat_sound(&self, weapon: &str) -> &'static str {
        match weapon {
            "flamethrower" => "audio/combat/flamethrower_burst.ogg",
            "molotov" => "audio/combat/molotov_break.ogg",
            "axe" => "audio/combat/axe_swing.ogg",
            "machete" => "audio/combat/machete_slash.ogg",
            "shotgun" => "audio/combat/shotgun_blast.ogg",
            "rifle" => "audio/combat/rifle_shot.ogg",
            "spore_grenade" => "audio/combat/spore_grenade.ogg",
            "chemical_sprayer" => "audio/combat/chemical_spray.ogg",
            _ => "audio/combat/generic_hit.ogg",
        }
    }

    /// Gets the volume modifier for a zone.
    ///
    /// Returns a multiplier between 0.5 (quieter) and 1.5 (louder).
    #[must_use]
    pub fn volume_modifier(&self, zone: InfectionAudioZone) -> f32 {
        match zone {
            InfectionAudioZone::CleanZone => 1.0,
            InfectionAudioZone::ExposedZone => 0.9,
            InfectionAudioZone::InfectedZone => 0.8,
            InfectionAudioZone::BiomassZone => 1.2,
            InfectionAudioZone::BurnedZone => 0.7,
        }
    }

    /// Gets the reverb amount for a zone.
    ///
    /// Returns a value between 0.0 (dry) and 1.0 (full reverb).
    #[must_use]
    pub fn get_reverb(&self, zone: InfectionAudioZone) -> f32 {
        match zone {
            InfectionAudioZone::CleanZone => 0.2,
            InfectionAudioZone::ExposedZone => 0.3,
            InfectionAudioZone::InfectedZone => 0.5,
            InfectionAudioZone::BiomassZone => 0.7,
            InfectionAudioZone::BurnedZone => 0.4,
        }
    }

    /// Gets the low-pass filter frequency for muffled sound in spore-heavy areas.
    ///
    /// Returns frequency in Hz (lower = more muffled).
    #[must_use]
    pub fn get_lowpass_frequency(&self, zone: InfectionAudioZone) -> f32 {
        match zone {
            InfectionAudioZone::CleanZone => 20000.0,
            InfectionAudioZone::ExposedZone => 15000.0,
            InfectionAudioZone::InfectedZone => 10000.0,
            InfectionAudioZone::BiomassZone => 6000.0,
            InfectionAudioZone::BurnedZone => 12000.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ambient_sounds_unique() {
        let audio = EnvironmentAudio::new();

        let clean = audio.get_ambient_sound(InfectionAudioZone::CleanZone);
        let infected = audio.get_ambient_sound(InfectionAudioZone::InfectedZone);
        let biomass = audio.get_ambient_sound(InfectionAudioZone::BiomassZone);

        assert_ne!(clean, infected);
        assert_ne!(infected, biomass);
    }

    #[test]
    fn test_weather_zone_interaction() {
        let audio = EnvironmentAudio::new();

        let rain_clean = audio.get_weather_sound("rain", InfectionAudioZone::CleanZone);
        let rain_infected = audio.get_weather_sound("rain", InfectionAudioZone::InfectedZone);

        assert_ne!(rain_clean, rain_infected, "Rain should sound different in infected zones");
    }

    #[test]
    fn test_combat_sounds() {
        let audio = EnvironmentAudio::new();

        assert!(audio.get_combat_sound("flamethrower").contains("flamethrower"));
        assert!(audio.get_combat_sound("axe").contains("axe"));
        assert!(audio.get_combat_sound("unknown").contains("generic"));
    }

    #[test]
    fn test_volume_modifier_range() {
        let audio = EnvironmentAudio::new();

        for zone in [
            InfectionAudioZone::CleanZone,
            InfectionAudioZone::ExposedZone,
            InfectionAudioZone::InfectedZone,
            InfectionAudioZone::BiomassZone,
            InfectionAudioZone::BurnedZone,
        ] {
            let modifier = audio.volume_modifier(zone);
            assert!(modifier >= 0.5, "Volume modifier should be at least 0.5");
            assert!(modifier <= 1.5, "Volume modifier should be at most 1.5");
        }
    }

    #[test]
    fn test_biomass_zone_loudest() {
        let audio = EnvironmentAudio::new();

        let biomass = audio.volume_modifier(InfectionAudioZone::BiomassZone);
        let clean = audio.volume_modifier(InfectionAudioZone::CleanZone);

        assert!(biomass > clean, "Biomass zone should be louder");
    }

    #[test]
    fn test_reverb_increases_with_infection() {
        let audio = EnvironmentAudio::new();

        let clean = audio.get_reverb(InfectionAudioZone::CleanZone);
        let infected = audio.get_reverb(InfectionAudioZone::InfectedZone);
        let biomass = audio.get_reverb(InfectionAudioZone::BiomassZone);

        assert!(infected > clean);
        assert!(biomass > infected);
    }

    #[test]
    fn test_lowpass_decreases_with_infection() {
        let audio = EnvironmentAudio::new();

        let clean = audio.get_lowpass_frequency(InfectionAudioZone::CleanZone);
        let infected = audio.get_lowpass_frequency(InfectionAudioZone::InfectedZone);
        let biomass = audio.get_lowpass_frequency(InfectionAudioZone::BiomassZone);

        assert!(clean > infected, "Clean should have higher frequency cutoff");
        assert!(infected > biomass, "Infected should have higher cutoff than biomass");
    }

    #[test]
    fn test_wind_ash_in_burned_zone() {
        let audio = EnvironmentAudio::new();

        let burned = audio.get_weather_sound("wind", InfectionAudioZone::BurnedZone);
        let clean = audio.get_weather_sound("wind", InfectionAudioZone::CleanZone);

        assert!(burned.contains("ash"), "Burned zone wind should have ash sound");
        assert_ne!(burned, clean);
    }

    #[test]
    fn test_storm_same_all_zones() {
        let audio = EnvironmentAudio::new();

        let clean = audio.get_weather_sound("storm", InfectionAudioZone::CleanZone);
        let infected = audio.get_weather_sound("storm", InfectionAudioZone::InfectedZone);

        assert_eq!(clean, infected, "Storm should be the same in all zones");
    }
}
