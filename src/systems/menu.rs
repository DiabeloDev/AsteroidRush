use bevy::prelude::*;

use crate::audio::Sound;
use crate::components::{Blink, MenuShip, PlayButton};
use crate::config::{COL_BG, COL_GOLD, COL_GREEN, COL_TEXT};
use crate::data::Strings;
use crate::input::{Pointer, tap_outside_ui};
use crate::loader::GameAssets;
use crate::resources::Game;
use crate::settings::Settings;
use crate::state::AppState;
use crate::systems::feedback::Feedback;
use crate::systems::toggles::spawn_toggles;
use crate::ui::{button, chip, fullscreen_column, shadow, text};

const SHIP_BASE_Y: f32 = 250.0;
const SHIP_SIZE: f32 = 110.0;
const VERSION_LABEL: &str = concat!(
    "v",
    env!("CARGO_PKG_VERSION"),
    " (",
    env!("BUILD_COMMIT"),
    ")"
);

pub(crate) struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Menu), spawn_menu)
            .add_systems(
                Update,
                (menu_input, bob_menu_ship).run_if(in_state(AppState::Menu)),
            );
    }
}

fn spawn_menu(
    mut commands: Commands,
    assets: Res<GameAssets>,
    game: Res<Game>,
    strings: Res<Strings>,
    settings: Res<Settings>,
) {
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
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                bottom: Val::Percent(2.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            DespawnOnExit(AppState::Menu),
        ))
        .with_child(text(
            &assets.font,
            VERSION_LABEL,
            2.6,
            COL_TEXT.with_alpha(0.55),
        ));
    commands
        .spawn((fullscreen_column(), DespawnOnExit(AppState::Menu)))
        .with_children(|column| {
            column.spawn(Node {
                height: Val::Percent(24.0),
                ..default()
            });
            column.spawn((
                text(&assets.font, strings.title.clone(), 10.5, COL_GREEN),
                shadow(),
            ));
            column.spawn(chip()).with_child(text(
                &assets.font,
                format!("{}{}", strings.best, game.best),
                4.2,
                COL_GOLD,
            ));
            column.spawn(Node {
                height: Val::Percent(5.0),
                ..default()
            });
            column
                .spawn((button(58.0, 16.0, COL_GREEN), PlayButton))
                .with_child((text(&assets.font, strings.play.clone(), 7.0, COL_BG), Blink));
            column.spawn(Node {
                height: Val::Percent(4.0),
                ..default()
            });
            spawn_toggles(column, &assets, &strings, &settings);
        });
}

fn bob_menu_ship(time: Res<Time>, mut ships: Query<&mut Transform, With<MenuShip>>) {
    for mut transform in &mut ships {
        transform.translation.y = SHIP_BASE_Y + (time.elapsed_secs() * 2.5).sin() * 10.0;
        transform.rotation = Quat::from_rotation_z((time.elapsed_secs() * 1.5).sin() * 0.08);
    }
}

fn menu_input(
    mut feedback: Feedback,
    pointer: Pointer,
    buttons: Query<&Interaction, With<Button>>,
    play_button: Query<&Interaction, (With<PlayButton>, Changed<Interaction>)>,
    mut pending: Local<bool>,
    mut next: ResMut<NextState<AppState>>,
) {
    let play_pressed = play_button.iter().any(|i| *i == Interaction::Pressed);
    if play_pressed || tap_outside_ui(&mut pending, pointer.just_pressed(), &buttons) {
        feedback.play(Sound::Start);
        next.set(AppState::Playing);
    }
}
