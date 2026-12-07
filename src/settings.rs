use bevy::prelude::*;

use crate::components::Toggle;

#[derive(Resource, Clone, Copy, Debug)]
pub(crate) struct Settings {
    pub(crate) sfx: bool,
    pub(crate) music: bool,
    pub(crate) vibration: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sfx: true,
            music: true,
            vibration: true,
        }
    }
}

impl Settings {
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
