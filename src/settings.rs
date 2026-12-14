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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rules {
    pub(crate) lethal: bool,
    pub(crate) scoring: bool,
    pub(crate) scaling: bool,
}

impl Mode {
    pub(crate) fn rules(self) -> Rules {
        match self {
            Mode::Normal => Rules {
                lethal: true,
                scoring: true,
                scaling: true,
            },
            Mode::Chill => Rules {
                lethal: false,
                scoring: false,
                scaling: false,
            },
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
    pub(crate) fn rules(&self) -> Rules {
        self.mode.rules()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_cycle_and_round_trip() {
        assert_eq!(Mode::Normal.next(), Mode::Chill);
        assert_eq!(Mode::Chill.next(), Mode::Normal);
        assert_eq!(Mode::Normal.prev(), Mode::Chill);
        for mode in [Mode::Normal, Mode::Chill] {
            assert_eq!(Mode::from_code(mode.code()), mode);
        }
    }

    #[test]
    fn legacy_and_unknown_mode_codes() {
        assert_eq!(Mode::from_code("zen"), Mode::Chill);
        assert_eq!(Mode::from_code(" chill "), Mode::Chill);
        assert_eq!(Mode::from_code("nonsense"), Mode::Normal);
        assert_eq!(Mode::from_code(""), Mode::Normal);
    }

    #[test]
    fn chill_removes_every_risk() {
        let normal = Mode::Normal.rules();
        assert!(normal.lethal && normal.scoring && normal.scaling);
        let chill = Mode::Chill.rules();
        assert!(!chill.lethal && !chill.scoring && !chill.scaling);
    }

    #[test]
    fn language_codes_round_trip() {
        for language in [Language::Auto, Language::English, Language::Polish] {
            assert_eq!(Language::from_code(language.code()), language);
            assert_ne!(language.next(), language);
        }
    }
}
