use bevy::color::{Alpha, Mix};
use bevy::prelude::*;

use crate::components::{Toggle, ToggleButton, ToggleLabel, UiButton};
use crate::config::{COL_GREEN, COL_TEXT};
use crate::data::Strings;
use crate::haptics::vibrate;
use crate::loader::GameAssets;
use crate::settings::Settings;
use crate::storage::save_settings;
use crate::ui::{button, text};

pub(crate) struct TogglesPlugin;

impl Plugin for TogglesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (button_feedback, handle_toggles, refresh_labels).chain(),
        );
    }
}

pub(crate) fn toggles() -> &'static [Toggle] {
    #[cfg(target_os = "android")]
    {
        &[Toggle::Sfx, Toggle::Music, Toggle::Vibration]
    }
    #[cfg(not(target_os = "android"))]
    {
        &[Toggle::Sfx, Toggle::Music]
    }
}

fn label(settings: &Settings, strings: &Strings, toggle: Toggle) -> String {
    let name = match toggle {
        Toggle::Sfx => &strings.sound,
        Toggle::Music => &strings.music,
        Toggle::Vibration => &strings.vibration,
    };
    let state = if settings.is_on(toggle) {
        &strings.on
    } else {
        &strings.off
    };
    format!("{name}\n{state}")
}

pub(crate) fn spawn_toggles(
    parent: &mut ChildSpawnerCommands,
    assets: &GameAssets,
    strings: &Strings,
    settings: &Settings,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Row,
            column_gap: Val::Vw(2.5),
            ..default()
        })
        .with_children(|row| {
            for &toggle in toggles() {
                row.spawn((
                    button(27.0, 14.0, Color::srgba(1.0, 1.0, 1.0, 0.08)),
                    ToggleButton(toggle),
                ))
                .with_child((
                    text(
                        &assets.font,
                        label(settings, strings, toggle),
                        3.0,
                        COL_TEXT,
                    ),
                    ToggleLabel(toggle),
                ));
            }
        });
}

pub(crate) fn button_feedback(
    mut buttons: Query<
        (
            &Interaction,
            &UiButton,
            &mut BackgroundColor,
            &mut UiTransform,
        ),
        Changed<Interaction>,
    >,
) {
    for (interaction, button, mut background, mut transform) in &mut buttons {
        let (color, scale) = match interaction {
            Interaction::Pressed => (button.base.mix(&Color::BLACK, 0.25), 0.95),
            Interaction::Hovered => (button.base.mix(&Color::WHITE, 0.18), 1.03),
            Interaction::None => (button.base, 1.0),
        };
        background.0 = color;
        transform.scale = Vec2::splat(scale);
    }
}

fn handle_toggles(
    mut settings: ResMut<Settings>,
    buttons: Query<(&Interaction, &ToggleButton), Changed<Interaction>>,
) {
    let mut changed = false;
    for (interaction, button) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        settings.flip(button.0);
        if button.0 == Toggle::Vibration {
            vibrate(&settings, 40);
        }
        changed = true;
    }
    if changed {
        save_settings(&settings);
    }
}

fn refresh_labels(
    settings: Res<Settings>,
    strings: Res<Strings>,
    mut labels: Query<(&ToggleLabel, &mut Text, &mut TextColor)>,
) {
    for (toggle, mut text, mut color) in &mut labels {
        text.set_if_neq(Text::new(label(&settings, &strings, toggle.0)));
        let wanted = if settings.is_on(toggle.0) {
            COL_GREEN
        } else {
            COL_TEXT.with_alpha(0.5)
        };
        color.set_if_neq(TextColor(wanted));
    }
}
