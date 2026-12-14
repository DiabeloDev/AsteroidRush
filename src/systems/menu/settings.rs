use bevy::prelude::*;

use super::MenuText;
use crate::components::{LanguageButton, SettingsButton, SettingsClose, SettingsOverlay};
use crate::config::{
    BUTTON_HEIGHT, BUTTON_HEIGHT_SMALL, BUTTON_WIDTH, COL_BG, COL_GREEN, COL_PANEL_SOFT, COL_TEXT,
    FONT_BUTTON, FONT_PANEL_TITLE,
};
use crate::data::{Strings, load_strings};
use crate::input::Pointer;
use crate::loader::GameAssets;
use crate::resources::ReopenSettings;
use crate::settings::{Language, Settings};
use crate::state::AppState;
use crate::storage::save_settings;
use crate::systems::toggles::spawn_toggles;
use crate::ui::{button, card, fullscreen_column, shadow, text};

pub(super) fn language_name(strings: &Strings, language: Language) -> &str {
    match language {
        Language::Auto => &strings.lang_auto,
        Language::English => &strings.lang_en,
        Language::Polish => &strings.lang_pl,
    }
}

pub(super) fn spawn_settings(
    commands: &mut Commands,
    assets: &GameAssets,
    strings: &Strings,
    settings: &Settings,
) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                ..fullscreen_column()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.05, 0.7)),
            GlobalZIndex(10),
            SettingsOverlay,
            DespawnOnExit(AppState::Menu),
        ))
        .with_children(|root| {
            root.spawn(card()).with_children(|panel| {
                panel.spawn((
                    text(
                        &assets.font,
                        strings.settings_title.clone(),
                        FONT_PANEL_TITLE,
                        COL_TEXT,
                    ),
                    shadow(),
                ));
                spawn_toggles(panel, assets, strings, settings);
                panel
                    .spawn((
                        button(BUTTON_WIDTH, BUTTON_HEIGHT, COL_PANEL_SOFT),
                        LanguageButton,
                    ))
                    .with_child(text(
                        &assets.font,
                        format!(
                            "{}\n{}",
                            strings.language,
                            language_name(strings, settings.language)
                        ),
                        3.0,
                        COL_GREEN,
                    ));
                panel
                    .spawn((
                        button(BUTTON_WIDTH, BUTTON_HEIGHT_SMALL, COL_GREEN),
                        SettingsClose,
                    ))
                    .with_child(text(
                        &assets.font,
                        strings.guide_close.clone(),
                        FONT_BUTTON,
                        COL_BG,
                    ));
            });
        });
}

pub(super) fn settings_input(
    mut commands: Commands,
    ctx: MenuText,
    pointer: Pointer,
    open: Query<&Interaction, (With<SettingsButton>, Changed<Interaction>)>,
    close: Query<&Interaction, (With<SettingsClose>, Changed<Interaction>)>,
    overlay: Query<Entity, With<SettingsOverlay>>,
) {
    if let Ok(entity) = overlay.single() {
        let closing = close.iter().any(|i| *i == Interaction::Pressed)
            || pointer.key_just_pressed(KeyCode::Escape);
        if closing {
            commands.entity(entity).despawn();
        }
    } else if open.iter().any(|i| *i == Interaction::Pressed) {
        spawn_settings(&mut commands, &ctx.assets, &ctx.strings, &ctx.settings);
    }
}

pub(super) fn language_input(
    mut settings: ResMut<Settings>,
    mut strings: ResMut<Strings>,
    mut reopen: ResMut<ReopenSettings>,
    mut next: ResMut<NextState<AppState>>,
    button: Query<&Interaction, (With<LanguageButton>, Changed<Interaction>)>,
) {
    if !button.iter().any(|i| *i == Interaction::Pressed) {
        return;
    }
    settings.language = settings.language.next();
    save_settings(&settings);
    *strings = load_strings(settings.language);
    reopen.0 = true;
    next.set(AppState::Menu);
}
