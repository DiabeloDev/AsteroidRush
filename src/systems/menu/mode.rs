use bevy::prelude::*;

use crate::audio::Sound;
use crate::components::{ModeArrow, ModeLabel};
use crate::config::{COL_GREEN, COL_SLOW};
use crate::data::Strings;
use crate::loader::GameAssets;
use crate::settings::{Mode, Settings};
use crate::storage::save_settings;

pub(super) fn mode_label(strings: &Strings, mode: Mode) -> (String, Color) {
    match mode {
        Mode::Normal => (strings.mode_name(mode).to_string(), COL_GREEN),
        Mode::Chill => (strings.mode_name(mode).to_string(), COL_SLOW),
    }
}

pub(super) fn mode_input(
    mut commands: Commands,
    assets: Res<GameAssets>,
    mut settings: ResMut<Settings>,
    strings: Res<Strings>,
    arrows: Query<(&Interaction, &ModeArrow), Changed<Interaction>>,
    mut label: Query<(&mut Text, &mut TextColor), With<ModeLabel>>,
) {
    let mut mode = settings.mode;
    for (interaction, arrow) in &arrows {
        if *interaction == Interaction::Pressed {
            mode = if arrow.0 < 0 {
                mode.prev()
            } else {
                mode.next()
            };
        }
    }
    if mode == settings.mode {
        return;
    }
    settings.mode = mode;
    save_settings(&settings);
    if settings.sfx {
        commands.spawn((
            AudioPlayer(assets.sound(Sound::Dodge).clone()),
            PlaybackSettings::DESPAWN,
        ));
    }
    if let Ok((mut text, mut color)) = label.single_mut() {
        let (name, tint) = mode_label(&strings, mode);
        text.0 = name;
        color.0 = tint;
    }
}
