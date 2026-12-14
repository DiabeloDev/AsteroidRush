use bevy::prelude::*;

use crate::components::Toggle;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Language {
    #[default]
    Auto,
    English,
    Polish,
}

impl Language {
    pub(crate) fn next(self) -> Self {
        match self {
            Language::Auto => Language::English,
            Language::English => Language::Polish,
            Language::Polish => Language::Auto,
        }
    }

    pub(crate) fn code(self) -> &'static str {
        match self {
            Language::Auto => "auto",
            Language::English => "en",
            Language::Polish => "pl",
        }
    }

    pub(crate) fn from_code(code: &str) -> Self {
        match code.trim() {
            "en" => Language::English,
            "pl" => Language::Polish,
            _ => Language::Auto,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    #[default]
    Normal,
    Chill,
}

impl Mode {
    pub(crate) fn next(self) -> Self {
        match self {
            Mode::Normal => Mode::Chill,
            Mode::Chill => Mode::Normal,
        }
    }

    pub(crate) fn prev(self) -> Self {
        self.next()
    }

    pub(crate) fn code(self) -> &'static str {
        match self {
            Mode::Normal => "normal",
            Mode::Chill => "chill",
        }
    }

    pub(crate) fn from_code(code: &str) -> Self {
        match code.trim() {
            "chill" | "zen" => Mode::Chill,
            _ => Mode::Normal,
        }
    }
}

#[derive(Resource, Clone, Copy, Debug)]
pub(crate) struct Settings {
    pub(crate) sfx: bool,
    pub(crate) music: bool,
    pub(crate) vibration: bool,
    pub(crate) language: Language,
    pub(crate) mode: Mode,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sfx: true,
            music: true,
            vibration: true,
            language: Language::Auto,
            mode: Mode::Normal,
        }
    }
}

impl Settings {
    pub(crate) fn chill(&self) -> bool {
        self.mode == Mode::Chill
    }

    pub(crate) fn is_on(&self, toggle: Toggle) -> bool {
        match toggle {
            Toggle::Sfx => self.sfx,
            Toggle::Music => self.music,
            Toggle::Vibration => self.vibration,
        }
    }

    pub(crate) fn flip(&mut self, toggle: Toggle) {
        match toggle {
            Toggle::Sfx => self.sfx = !self.sfx,
            Toggle::Music => self.music = !self.music,
            Toggle::Vibration => self.vibration = !self.vibration,
        }
    }
}
