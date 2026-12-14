use bevy::color::Alpha;
use bevy::prelude::*;

use crate::audio::Sound;
use crate::components::{
    Blink, GuideButton, GuideClose, GuideOverlay, LanguageButton, MenuDrift, MenuShip, ModeArrow,
    ModeLabel, Particle, PickupKind, PlayButton, Pulse, SettingsButton, SettingsClose,
    SettingsOverlay,
};
use crate::config::{
    COL_BG, COL_FLAME_A, COL_FLAME_B, COL_GOLD, COL_GREEN, COL_PANEL_SOFT, COL_SLOW, COL_TEXT,
    WORLD_W,
};
use crate::data::{Strings, load_strings};
use crate::input::{Pointer, tap_outside_ui};
use crate::loader::GameAssets;
use crate::resources::{Arena, Game, ReopenSettings, Rng};
use crate::settings::{Language, Mode, Settings};
use crate::state::AppState;
use crate::storage::save_settings;
use crate::systems::feedback::Feedback;
use crate::systems::toggles::spawn_toggles;
use crate::ui::{button, card, chip, fullscreen_column, shadow, text};

const SHIP_BASE_Y: f32 = 250.0;
const SHIP_SIZE: f32 = 110.0;
const DRIFT_COUNT: usize = 8;
const FLAME_INTERVAL: f32 = 0.03;
const FOOTER_LABEL: &str = concat!(
    "v",
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("BUILD_COMMIT"),
    ")\nDiabeloDEV"
);

pub(crate) struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(
                Update,
                (
                    menu_input,
                    guide_input,
                    settings_input,
                    language_input,
                    mode_input,
                    bob_menu_ship,
                    menu_flame,
                    drift_rocks,
                )
                    .run_if(in_state(AppState::Menu)),
            )
            .add_systems(Update, pulse);
    }
}

fn spawn_menu(
    mut commands: Commands,
    assets: Res<GameAssets>,
    game: Res<Game>,
    arena: Res<Arena>,
    strings: Res<Strings>,
    settings: Res<Settings>,
    mut reopen: ResMut<ReopenSettings>,
    mut rng: ResMut<Rng>,
) {
    if reopen.0 {
        reopen.0 = false;
        spawn_settings(&mut commands, &assets, &strings, &settings);
    }
    commands.spawn((
        Sprite {
            image: assets.player.clone(),
            custom_size: Some(Vec2::splat(SHIP_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, SHIP_BASE_Y, 1.0),
        MenuShip,
        DespawnOnExit(AppState::Menu),
    ));
    for index in 0..DRIFT_COUNT {
        let size = rng.range(60.0, 170.0);
        commands.spawn((
            Sprite {
                image: assets.rocks[index % assets.rocks.len()].clone(),
                custom_size: Some(Vec2::splat(size)),
                color: Color::WHITE.with_alpha(0.3),
                ..default()
            },
            Transform::from_xyz(
                (rng.rand() - 0.5) * WORLD_W * 1.2,
                (rng.rand() - 0.5) * arena.half_h * 2.0,
                -3.0,
            )
            .with_rotation(Quat::from_rotation_z(rng.rand() * std::f32::consts::TAU)),
            MenuDrift {
                speed: rng.range(25.0, 70.0),
                spin: rng.range(-0.6, 0.6),
            },
            DespawnOnExit(AppState::Menu),
        ));
    }
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                bottom: Val::Percent(1.5),
                justify_content: JustifyContent::Center,
                ..default()
            },
            DespawnOnExit(AppState::Menu),
        ))
        .with_child(text(
            &assets.font,
            FOOTER_LABEL,
            2.4,
            COL_TEXT.with_alpha(0.5),
        ));
    commands
        .spawn((fullscreen_column(), DespawnOnExit(AppState::Menu)))
        .with_children(|column| {
            column.spawn(Node {
                height: Val::Percent(19.0),
                ..default()
            });
            column.spawn((
                text(&assets.font, strings.title.clone(), 9.6, COL_GREEN),
                shadow(),
                UiTransform::IDENTITY,
                Pulse {
                    speed: 2.2,
                    amount: 0.035,
                },
            ));
            column.spawn(chip()).with_child(text(
                &assets.font,
                format!("{}{}", strings.best, game.best),
                4.2,
                COL_GOLD,
            ));
            column.spawn(Node {
                height: Val::Percent(3.0),
                ..default()
            });
            column
                .spawn((button(58.0, 16.0, COL_GREEN), PlayButton))
                .with_child((
                    text(&assets.font, strings.play.clone(), 7.0, COL_BG),
                    Blink,
                    UiTransform::IDENTITY,
                    Pulse {
                        speed: 4.0,
                        amount: 0.06,
                    },
                ));
            column
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Vw(2.0),
                    ..default()
                })
                .with_children(|row| {
                    let (label, color) = mode_label(&strings, settings.mode);
                    row.spawn((button(12.0, 12.0, COL_PANEL_SOFT), ModeArrow(-1)))
                        .with_child(text(&assets.font, "<", 5.5, COL_TEXT));
                    row.spawn(Node {
                        width: Val::Vw(30.0),
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_child((
                        text(&assets.font, label, 3.5, color),
                        shadow(),
                        ModeLabel,
                    ));
                    row.spawn((button(12.0, 12.0, COL_PANEL_SOFT), ModeArrow(1)))
                        .with_child(text(&assets.font, ">", 5.5, COL_TEXT));
                });
            column.spawn(Node {
                height: Val::Percent(2.0),
                ..default()
            });
            column
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Vw(2.5),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((button(29.0, 14.0, COL_PANEL_SOFT), SettingsButton))
                        .with_child(text(&assets.font, strings.settings.clone(), 2.6, COL_TEXT));
                    row.spawn((button(29.0, 14.0, COL_PANEL_SOFT), GuideButton))
                        .with_child(text(&assets.font, strings.guide.clone(), 2.8, COL_TEXT));
                });
        });
}

fn language_name(strings: &Strings, language: Language) -> &str {
    match language {
        Language::Auto => &strings.lang_auto,
        Language::English => &strings.lang_en,
        Language::Polish => &strings.lang_pl,
    }
}

fn spawn_settings(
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
                    text(&assets.font, strings.settings_title.clone(), 6.5, COL_TEXT),
                    shadow(),
                ));
                spawn_toggles(panel, assets, strings, settings);
                panel
                    .spawn((button(58.0, 14.0, COL_PANEL_SOFT), LanguageButton))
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
                    .spawn((button(58.0, 12.0, COL_GREEN), SettingsClose))
                    .with_child(text(&assets.font, strings.guide_close.clone(), 4.5, COL_BG));
            });
        });
}

fn settings_input(
    mut commands: Commands,
    assets: Res<GameAssets>,
    strings: Res<Strings>,
    settings: Res<Settings>,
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
        spawn_settings(&mut commands, &assets, &strings, &settings);
    }
}

fn language_input(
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

fn spawn_guide(commands: &mut Commands, assets: &GameAssets, strings: &Strings) {
    let rows = [
        (PickupKind::Star, &strings.guide_star),
        (PickupKind::Shield, &strings.guide_shield),
        (PickupKind::Slow, &strings.guide_slow),
        (PickupKind::Magnet, &strings.guide_magnet),
        (PickupKind::Smash, &strings.guide_smash),
    ];
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                ..fullscreen_column()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.05, 0.7)),
            GlobalZIndex(10),
            GuideOverlay,
            DespawnOnExit(AppState::Menu),
        ))
        .with_children(|root| {
            root.spawn(card()).with_children(|panel| {
                panel.spawn((
                    text(&assets.font, strings.guide_title.clone(), 6.5, COL_TEXT),
                    shadow(),
                ));
                panel.spawn(text(
                    &assets.font,
                    strings.guide_controls.clone(),
                    3.4,
                    COL_GOLD,
                ));
                for (kind, label) in rows {
                    panel
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            align_items: AlignItems::Center,
                            column_gap: Val::Vw(3.0),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Node {
                                    width: Val::Vw(10.0),
                                    height: Val::Vw(10.0),
                                    flex_shrink: 0.0,
                                    ..default()
                                },
                                ImageNode::new(assets.pickup_image(kind).clone()),
                            ));
                            row.spawn((
                                Text::new(label.clone()),
                                TextFont {
                                    font: assets.font.clone().into(),
                                    font_size: bevy::text::FontSize::Vw(3.0),
                                    ..default()
                                },
                                TextColor(COL_TEXT),
                            ));
                        });
                }
                panel
                    .spawn((button(58.0, 12.0, COL_GREEN), GuideClose))
                    .with_child(text(&assets.font, strings.guide_close.clone(), 4.5, COL_BG));
            });
        });
}

fn guide_input(
    mut commands: Commands,
    assets: Res<GameAssets>,
    strings: Res<Strings>,
    pointer: Pointer,
    open: Query<&Interaction, (With<GuideButton>, Changed<Interaction>)>,
    close: Query<&Interaction, (With<GuideClose>, Changed<Interaction>)>,
    overlay: Query<Entity, With<GuideOverlay>>,
) {
    if let Ok(entity) = overlay.single() {
        let closing = close.iter().any(|i| *i == Interaction::Pressed)
            || pointer.key_just_pressed(KeyCode::Escape);
        if closing {
            commands.entity(entity).despawn();
        }
    } else if open.iter().any(|i| *i == Interaction::Pressed) {
        spawn_guide(&mut commands, &assets, &strings);
    }
}

fn pulse(time: Res<Time>, mut items: Query<(&Pulse, &mut UiTransform)>) {
    for (pulse, mut transform) in &mut items {
        transform.scale =
            Vec2::splat(1.0 + (time.elapsed_secs() * pulse.speed).sin() * pulse.amount);
    }
}

fn bob_menu_ship(time: Res<Time>, mut ships: Query<&mut Transform, With<MenuShip>>) {
    for mut transform in &mut ships {
        transform.translation.y = SHIP_BASE_Y + (time.elapsed_secs() * 2.5).sin() * 10.0;
        transform.rotation = Quat::from_rotation_z((time.elapsed_secs() * 1.5).sin() * 0.08);
    }
}

fn menu_flame(
    mut commands: Commands,
    time: Res<Time>,
    mut rng: ResMut<Rng>,
    mut timer: Local<f32>,
    ship: Single<&Transform, With<MenuShip>>,
) {
    *timer -= time.delta_secs();
    if *timer > 0.0 {
        return;
    }
    *timer = FLAME_INTERVAL;
    let color = if rng.rand() > 0.5 {
        COL_FLAME_A
    } else {
        COL_FLAME_B
    };
    commands.spawn((
        Sprite::from_color(color, Vec2::splat(9.0)),
        Transform::from_xyz(
            ship.translation.x + (rng.rand() - 0.5) * 14.0,
            ship.translation.y - SHIP_SIZE * 0.5,
            0.9,
        ),
        Particle {
            vel: Vec2::new(0.0, -170.0),
            life: 0.4,
            max: 0.4,
        },
    ));
}

fn drift_rocks(
    time: Res<Time>,
    arena: Res<Arena>,
    mut rocks: Query<(&mut Transform, &Sprite, &MenuDrift)>,
) {
    let dt = time.delta_secs();
    for (mut transform, sprite, drift) in &mut rocks {
        transform.translation.y -= drift.speed * dt;
        transform.rotate_z(drift.spin * dt);
        let size = sprite.custom_size.map_or(0.0, |s| s.y);
        if transform.translation.y < -arena.half_h - size {
            transform.translation.y = arena.half_h + size;
        }
    }
}

fn menu_input(
    mut feedback: Feedback,
    pointer: Pointer,
    buttons: Query<&Interaction, With<Button>>,
    play_button: Query<&Interaction, (With<PlayButton>, Changed<Interaction>)>,
    overlay: Query<(), Or<(With<GuideOverlay>, With<SettingsOverlay>)>>,
    mut pending: Local<bool>,
    mut next: ResMut<NextState<AppState>>,
) {
    if !overlay.is_empty() {
        *pending = false;
        return;
    }
    let play_pressed = play_button.iter().any(|i| *i == Interaction::Pressed);
    if play_pressed || tap_outside_ui(&mut pending, pointer.just_pressed(), &buttons) {
        feedback.play(Sound::Start);
        next.set(AppState::Playing);
    }
}

fn mode_label(strings: &Strings, mode: Mode) -> (String, Color) {
    match mode {
        Mode::Normal => (strings.mode_name(mode).to_string(), COL_GREEN),
        Mode::Chill => (strings.mode_name(mode).to_string(), COL_SLOW),
    }
}

fn mode_input(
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
