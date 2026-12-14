use bevy::prelude::*;

use crate::settings::{Language, Mode, Settings};

const BEST_KEY: &str = "asteroid_rush_best.txt";
const SETTINGS_KEY: &str = "asteroid_rush_settings.txt";

#[cfg(not(target_arch = "wasm32"))]
fn data_dir() -> std::path::PathBuf {
    #[cfg(target_os = "android")]
    let dir = bevy::android::ANDROID_APP
        .get()
        .and_then(|app| app.internal_data_path())
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    #[cfg(not(target_os = "android"))]
    let dir = std::env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    dir
}

#[cfg(not(target_arch = "wasm32"))]
fn read(key: &str) -> Option<String> {
    std::fs::read_to_string(data_dir().join(key)).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn write(key: &str, value: &str) -> Result<(), String> {
    std::fs::write(data_dir().join(key), value).map_err(|e| e.to_string())
}

#[cfg(target_arch = "wasm32")]
fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(target_arch = "wasm32")]
fn read(key: &str) -> Option<String> {
    local_storage()?.get_item(key).ok()?
}

#[cfg(target_arch = "wasm32")]
fn write(key: &str, value: &str) -> Result<(), String> {
    local_storage()
        .ok_or_else(|| "localStorage unavailable".to_string())?
        .set_item(key, value)
        .map_err(|_| "localStorage write failed".to_string())
}

pub(crate) fn load_best() -> u32 {
    read(BEST_KEY)
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

pub(crate) fn save_best(score: u32) {
    if let Err(error) = write(BEST_KEY, &score.to_string()) {
        warn!("Failed to save best score: {error}");
    }
}

pub(crate) fn load_settings() -> Settings {
    let mut settings = Settings::default();
    let Some(text) = read(SETTINGS_KEY) else {
        return settings;
    };
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let on = value.trim() != "0";
        match key.trim() {
            "sfx" => settings.sfx = on,
            "music" => settings.music = on,
            "vibration" => settings.vibration = on,
            "language" => settings.language = Language::from_code(value),
            "mode" => settings.mode = Mode::from_code(value),
            _ => {}
        }
    }
    settings
}

pub(crate) fn save_settings(settings: &Settings) {
    let text = format!(
        "sfx={}\nmusic={}\nvibration={}\nlanguage={}\nmode={}\n",
        settings.sfx as u8,
        settings.music as u8,
        settings.vibration as u8,
        settings.language.code(),
        settings.mode.code()
    );
    if let Err(error) = write(SETTINGS_KEY, &text) {
        warn!("Failed to save settings: {error}");
    }
}
