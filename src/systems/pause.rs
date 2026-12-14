use bevy::audio::AudioSink;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::{AppLifecycle, WindowFocused};

use crate::clock::Clock;
use crate::components::{ExitButton, MusicTrack, PauseButton, PauseOverlay, ResumeButton};
use crate::config::{
    BUTTON_HEIGHT, BUTTON_HEIGHT_SMALL, COL_BG, COL_GREEN, COL_PANEL_SOFT, COL_TEXT, FONT_BUTTON,
    FONT_BUTTON_LARGE, PANEL_BUTTON_WIDTH,
};
use crate::data::Strings;
use crate::input::Pointer;
use crate::loader::GameAssets;
use crate::resources::{Game, Paused};
use crate::settings::Settings;
use crate::state::AppState;
use crate::storage::save_best;
use crate::systems::toggles::spawn_toggles;
use crate::ui::{button, card, fullscreen_column, shadow, text};

pub(crate) struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (pause_input, auto_pause, resume_button, exit_button)
                .run_if(in_state(AppState::Playing)),
        )
        .add_systems(Update, sync_music)
        .add_systems(OnExit(AppState::Playing), clear_pause);
    }
}

pub(crate) fn not_paused(paused: Res<Paused>) -> bool {
    !paused.0
}

#[derive(SystemParam)]
struct PauseControl<'w, 's> {
    commands: Commands<'w, 's>,
    assets: Res<'w, GameAssets>,
    strings: Res<'w, Strings>,
    settings: Res<'w, Settings>,
    clock: Clock<'w>,
    overlay: Query<'w, 's, Entity, With<PauseOverlay>>,
}

impl PauseControl<'_, '_> {
    fn pause(&mut self) {
        if self.clock.is_paused() || self.clock.is_frozen() {
            return;
        }
        self.clock.pause();
        let (assets, strings, settings) = (&self.assets, &self.strings, &self.settings);
        self.commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    ..fullscreen_column()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.05, 0.6)),
                GlobalZIndex(10),
                PauseOverlay,
                DespawnOnExit(AppState::Playing),
            ))
            .with_children(|root| {
                root.spawn(card()).with_children(|panel| {
                    panel.spawn((
                        text(&assets.font, strings.paused.clone(), 9.0, COL_TEXT),
                        shadow(),
                    ));
                    panel
                        .spawn((
                            button(PANEL_BUTTON_WIDTH, BUTTON_HEIGHT, COL_GREEN),
                            ResumeButton,
                        ))
                        .with_child(text(
                            &assets.font,
                            strings.resume.clone(),
                            FONT_BUTTON_LARGE,
                            COL_BG,
                        ));
                    spawn_toggles(panel, assets, strings, settings);
                    panel
                        .spawn((
                            button(PANEL_BUTTON_WIDTH, BUTTON_HEIGHT_SMALL, COL_PANEL_SOFT),
                            ExitButton,
                        ))
                        .with_child(text(
                            &assets.font,
                            strings.menu.clone(),
                            FONT_BUTTON,
                            COL_TEXT,
                        ));
                });
            });
    }

    fn resume(&mut self) {
        self.clock.resume();
        for entity in &self.overlay {
            self.commands.entity(entity).despawn();
        }
    }
}

fn pause_input(
    mut control: PauseControl,
    pointer: Pointer,
    pause_button: Query<&Interaction, (With<PauseButton>, Changed<Interaction>)>,
) {
    let key = pointer.key_just_pressed(KeyCode::Escape) || pointer.key_just_pressed(KeyCode::KeyP);
    if control.clock.is_paused() {
        if key {
            control.resume();
        }
    } else if key || pause_button.iter().any(|i| *i == Interaction::Pressed) {
        control.pause();
    }
}

fn resume_button(
    mut control: PauseControl,
    button: Query<&Interaction, (With<ResumeButton>, Changed<Interaction>)>,
) {
    if control.clock.is_paused() && button.iter().any(|i| *i == Interaction::Pressed) {
        control.resume();
    }
}

fn exit_button(
    control: PauseControl,
    button: Query<&Interaction, (With<ExitButton>, Changed<Interaction>)>,
    mut game: ResMut<Game>,
    mut next: ResMut<NextState<AppState>>,
) {
    if control.clock.is_paused() && button.iter().any(|i| *i == Interaction::Pressed) {
        if game.score > game.best {
            game.best = game.score;
            save_best(game.best);
        }
        next.set(AppState::Menu);
    }
}

fn auto_pause(
    mut control: PauseControl,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut focus: MessageReader<WindowFocused>,
) {
    let suspended = lifecycle
        .read()
        .any(|event| matches!(event, AppLifecycle::WillSuspend | AppLifecycle::Suspended));
    let unfocused = focus.read().any(|event| !event.focused);
    if suspended || unfocused {
        control.pause();
    }
}

fn clear_pause(mut clock: Clock) {
    clock.resume();
}

fn sync_music(
    settings: Res<Settings>,
    paused: Res<Paused>,
    mut tracks: Query<&mut AudioSink, With<MusicTrack>>,
) {
    for mut sink in &mut tracks {
        let muted = !settings.music;
        if sink.is_muted() != muted {
            if muted {
                sink.mute();
            } else {
                sink.unmute();
            }
        }
        if sink.is_paused() != paused.0 {
            if paused.0 {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }
}
