use bevy::prelude::*;

pub(crate) const WORLD_W: f32 = 480.0;
pub(crate) const DESIGN_ASPECT: f32 = 480.0 / 900.0;

pub(crate) const COL_BG: Color = Color::srgb(0.04, 0.05, 0.11);
pub(crate) const COL_TEXT: Color = Color::srgb(0.92, 0.95, 1.0);
pub(crate) const COL_GOLD: Color = Color::srgb(1.0, 0.82, 0.25);
pub(crate) const COL_RED: Color = Color::srgb(1.0, 0.35, 0.35);
pub(crate) const COL_GREEN: Color = Color::srgb(0.27, 0.86, 0.5);

pub(crate) const COL_NEAR: Color = Color::srgb(0.5, 0.9, 1.0);
pub(crate) const COL_SHIELD: Color = Color::srgb(0.4, 0.8, 1.0);
pub(crate) const COL_SLOW: Color = Color::srgb(0.75, 0.5, 1.0);
pub(crate) const COL_MAGNET: Color = Color::srgb(1.0, 0.4, 0.4);
pub(crate) const COL_SMASH: Color = Color::srgb(1.0, 0.55, 0.12);
pub(crate) const SMASH_TINT: Color = Color::srgb(1.0, 0.72, 0.35);
pub(crate) const SMASH_BLINK_SECS: f32 = 2.0;
pub(crate) const SMASH_SHAKE: f32 = 0.2;
pub(crate) const WAVE_BASE_SIZE: f32 = 100.0;
pub(crate) const WAVE_START_SCALE: f32 = 0.4;
pub(crate) const PICKUP_WAVE_SCALE: f32 = 7.0;
pub(crate) const PICKUP_WAVE_LIFE: f32 = 0.7;
pub(crate) const SHIELD_BREAK_WAVE_SCALE: f32 = 9.0;
pub(crate) const SLOW_WAVE_INTERVAL: f32 = 0.55;
pub(crate) const SLOW_WAVE_SCALE: f32 = 8.0;
pub(crate) const SLOW_WAVE_LIFE: f32 = 1.3;
pub(crate) const SLOW_STAR_FACTOR: f32 = 0.35;
pub(crate) const SLOW_ROCK_TINT: Color = Color::srgb(0.78, 0.62, 1.0);
pub(crate) const SLOW_SHIP_TINT: Color = Color::srgb(0.85, 0.75, 1.0);
pub(crate) const MAGNET_SHIP_TINT: Color = Color::srgb(1.0, 0.82, 0.82);
pub(crate) const MAGNET_SPARK_INTERVAL: f32 = 0.035;
pub(crate) const MAGNET_SPARK_LIFE: f32 = 0.45;
pub(crate) const SMASH_LIFT: f32 = 70.0;
pub(crate) const SMASH_LIFT_RATE: f32 = 5.0;
pub(crate) const SMASH_STAR_BOOST: f32 = 9.0;
pub(crate) const SMASH_STAR_STRETCH: f32 = 6.0;
pub(crate) const SMASH_TRAIL_SPEED: f32 = 420.0;
pub(crate) const COL_SLOW_TINT: Color = Color::srgb(0.16, 0.06, 0.26);
pub(crate) const COL_PANEL_SOFT: Color = Color::srgba(0.03, 0.05, 0.12, 0.6);
pub(crate) const COL_FLAME_A: Color = Color::srgb(1.0, 0.6, 0.15);
pub(crate) const COL_FLAME_B: Color = Color::srgb(1.0, 0.9, 0.4);

pub(crate) const PLAYER_SIZE: f32 = 64.0;
pub(crate) const PLAYER_ROW: f32 = 0.15;
pub(crate) const PLAYER_ENTRY_OFFSET: f32 = 60.0;
pub(crate) const PLAYER_MAX_TILT: f32 = 0.4;
pub(crate) const ENGINE_OFFSET: f32 = 32.0;
pub(crate) const ENGINE_JITTER: f32 = 8.0;
pub(crate) const SHIELD_RING_SIZE: f32 = 92.0;
pub(crate) const SHIELD_RING_PULSE: f32 = 0.06;
pub(crate) const INVULN_BLINK_HZ: f32 = 24.0;
pub(crate) const INVULN_BLINK_ALPHA: f32 = 0.35;
pub(crate) const SHIELD_BREAK_SHAKE: f32 = 0.45;

pub(crate) const PICKUP_MARGIN: f32 = 40.0;
pub(crate) const PICKUP_SPIN: f32 = 1.5;
pub(crate) const BURST_STAR: u32 = 12;
pub(crate) const BURST_POWER_UP: u32 = 16;
pub(crate) const BURST_SHIELD_BREAK: u32 = 22;

pub(crate) const POPUP_SIZE: f32 = 24.0;
pub(crate) const POPUP_LIFE: f32 = 0.8;
pub(crate) const POPUP_RISE: f32 = 60.0;
pub(crate) const POPUP_STAR_LIFT: f32 = 30.0;
pub(crate) const POPUP_NEAR_LIFT: f32 = 46.0;

pub(crate) const SLOW_TINT_FADE_SECS: f32 = 0.4;
pub(crate) const COMBO_FADE_SECS: f32 = 0.8;
pub(crate) const COMBO_MIN_ALPHA: f32 = 0.3;
pub(crate) const SCORE_POP_SPEED: f32 = 4.0;
pub(crate) const SCORE_POP_SCALE: f32 = 0.6;

pub(crate) const PAUSE_ZONE_HALF_WIDTH: f32 = 0.09;
pub(crate) const PAUSE_ZONE_HEIGHT: f32 = 0.15;

pub(crate) const ROCK_PIECES: [(f32, f32, f32, f32); 10] = [
    (0.0, 0.0, 8.0, 8.0),
    (8.0, 0.0, 16.0, 8.0),
    (0.0, 8.0, 8.0, 16.0),
    (8.0, 8.0, 16.0, 16.0),
    (4.0, 0.0, 12.0, 8.0),
    (4.0, 8.0, 12.0, 16.0),
    (2.0, 2.0, 6.0, 6.0),
    (10.0, 2.0, 14.0, 6.0),
    (2.0, 10.0, 6.0, 14.0),
    (10.0, 10.0, 14.0, 14.0),
];
pub(crate) const ROCK_DUST: u32 = 10;
pub(crate) const ROCK_DUST_COLORS: [Color; 3] = [
    Color::srgb(0.62, 0.52, 0.42),
    Color::srgb(0.78, 0.7, 0.6),
    Color::srgb(0.45, 0.38, 0.32),
];
pub(crate) const POWER_WARN_SECS: f32 = 2.0;
pub(crate) const POWER_WARN_BLINK_HZ: f32 = 1.0;

pub(crate) const BUTTON_WIDTH: f32 = 58.0;
pub(crate) const BUTTON_WIDTH_HALF: f32 = 29.0;
pub(crate) const PANEL_BUTTON_WIDTH: f32 = 62.0;
pub(crate) const BUTTON_HEIGHT_LARGE: f32 = 16.0;
pub(crate) const BUTTON_HEIGHT: f32 = 14.0;
pub(crate) const BUTTON_HEIGHT_SMALL: f32 = 12.0;
pub(crate) const FONT_PANEL_TITLE: f32 = 6.5;
pub(crate) const FONT_BUTTON_LARGE: f32 = 5.5;
pub(crate) const FONT_BUTTON: f32 = 4.5;
