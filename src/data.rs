use bevy::prelude::*;
use serde::Deserialize;

use crate::settings::{Language, Mode};

#[derive(Resource, Deserialize, Clone, Debug)]
pub(crate) struct Balance {
    pub(crate) player: PlayerBalance,
    pub(crate) rocks: RocksBalance,
    pub(crate) effects: EffectsBalance,
    pub(crate) pickups: PickupsBalance,
    pub(crate) combo: ComboBalance,
}

#[derive(Deserialize, Clone, Debug)]
pub(crate) struct PlayerBalance {
    pub(crate) radius: f32,
    pub(crate) key_speed: f32,
    pub(crate) follow_sharpness: f32,
    pub(crate) edge_margin: f32,
    pub(crate) intro_secs: f32,
    pub(crate) tilt: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub(crate) struct RocksBalance {
    pub(crate) min_diameter: f32,
    pub(crate) max_diameter: f32,
    pub(crate) hitbox_scale: f32,
    pub(crate) base_speed: f32,
    pub(crate) speed_variation: f32,
    pub(crate) speed_growth: f32,
    pub(crate) max_speed: f32,
    pub(crate) max_spin: f32,
    pub(crate) spawn_interval_start: f32,
    pub(crate) spawn_interval_decay: f32,
    pub(crate) spawn_interval_min: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub(crate) struct EffectsBalance {
    pub(crate) explosion_particles: u32,
    pub(crate) shake_amount: f32,
    pub(crate) shake_decay: f32,
    pub(crate) trail_interval: f32,
    pub(crate) replay_delay: f32,
    pub(crate) hit_stop_secs: f32,
    pub(crate) hit_stop_speed: f32,
    pub(crate) near_miss_margin: f32,
    pub(crate) near_miss_sparks: u32,
    pub(crate) count_up_secs: f32,
    pub(crate) vibrate_hit_ms: u32,
    pub(crate) vibrate_near_ms: u32,
    pub(crate) vibrate_pickup_ms: u32,
    pub(crate) vibrate_shatter_ms: u32,
}

#[derive(Deserialize, Clone, Debug)]
pub(crate) struct PickupsBalance {
    pub(crate) spawn_min: f32,
    pub(crate) spawn_max: f32,
    pub(crate) fall_speed: f32,
    pub(crate) radius: f32,
    pub(crate) size: f32,
    pub(crate) star_weight: u32,
    pub(crate) shield_weight: u32,
    pub(crate) slow_weight: u32,
    pub(crate) magnet_weight: u32,
    pub(crate) smash_weight: u32,
    pub(crate) smash_secs: f32,
    pub(crate) smash_points: u32,
    pub(crate) smash_speed: f32,
    pub(crate) star_points: u32,
    pub(crate) slow_factor: f32,
    pub(crate) slow_secs: f32,
    pub(crate) magnet_secs: f32,
    pub(crate) magnet_radius: f32,
    pub(crate) magnet_pull: f32,
    pub(crate) shield_invuln_secs: f32,
    pub(crate) shield_max: u32,
}

#[derive(Deserialize, Clone, Debug)]
pub(crate) struct ComboBalance {
    pub(crate) window_secs: f32,
    pub(crate) max_multiplier: u32,
    pub(crate) near_miss_points: u32,
}

#[derive(Resource, Deserialize, Clone, Debug)]
pub(crate) struct Strings {
    pub(crate) title: String,
    pub(crate) play: String,
    pub(crate) mode_normal: String,
    pub(crate) chill: String,
    pub(crate) menu: String,
    pub(crate) best: String,
    pub(crate) hud_best: String,
    pub(crate) score: String,
    pub(crate) game_over: String,
    pub(crate) new_best: String,
    pub(crate) play_again: String,
    pub(crate) paused: String,
    pub(crate) resume: String,
    pub(crate) sound: String,
    pub(crate) music: String,
    pub(crate) vibration: String,
    pub(crate) on: String,
    pub(crate) off: String,
    pub(crate) settings: String,
    pub(crate) settings_title: String,
    pub(crate) language: String,
    pub(crate) lang_auto: String,
    pub(crate) lang_en: String,
    pub(crate) lang_pl: String,
    pub(crate) guide: String,
    pub(crate) guide_title: String,
    pub(crate) guide_close: String,
    pub(crate) guide_controls: String,
    pub(crate) guide_star: String,
    pub(crate) guide_shield: String,
    pub(crate) guide_slow: String,
    pub(crate) guide_magnet: String,
    pub(crate) guide_smash: String,
}

impl Strings {
    pub(crate) fn mode_name(&self, mode: Mode) -> &str {
        match mode {
            Mode::Normal => &self.mode_normal,
            Mode::Chill => &self.chill,
        }
    }
}

const BALANCE_RON: &str = include_str!("assets/data/balance.ron");
const LANG_EN: &str = include_str!("assets/lang/en.ron");
const LANG_PL: &str = include_str!("assets/lang/pl.ron");

pub(crate) fn load_balance() -> Balance {
    ron::from_str(BALANCE_RON).expect("invalid assets/data/balance.ron")
}

fn is_polish(locale: &str) -> bool {
    let code = locale.trim().to_ascii_lowercase();
    code == "pl" || code.starts_with("pl-") || code.starts_with("pl_")
}

pub(crate) fn load_strings(language: Language) -> Strings {
    let polish = match language {
        Language::English => false,
        Language::Polish => true,
        Language::Auto => {
            let locale = std::env::var("ASTEROID_RUSH_LANG")
                .ok()
                .filter(|value| !value.is_empty())
                .or_else(sys_locale::get_locale)
                .unwrap_or_default();
            is_polish(&locale)
        }
    };
    let src = if polish { LANG_PL } else { LANG_EN };
    ron::from_str(src).expect("invalid language file")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_files_parse() {
        let b = load_balance();
        assert!(b.rocks.min_diameter < b.rocks.max_diameter);
        assert!(b.rocks.spawn_interval_min <= b.rocks.spawn_interval_start);
        for src in [LANG_EN, LANG_PL] {
            let s: Strings = ron::from_str(src).unwrap();
            assert!(!s.title.is_empty() && !s.game_over.is_empty());
        }
    }

    #[test]
    fn detects_polish_locales() {
        for locale in ["pl", "pl-PL", "pl_PL", "PL-pl", " pl-PL "] {
            assert!(is_polish(locale), "{locale}");
        }
        for locale in ["", "en-US", "de-DE", "plx", "fil-PH"] {
            assert!(!is_polish(locale), "{locale}");
        }
    }
}
