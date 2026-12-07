use bevy::color::Alpha;
use bevy::prelude::*;

use crate::audio::Sound;
use crate::components::{
    Blink, CountUp, Fragment, Hit, NewBestEmitter, Particle, Rock, SlideIn, UiSpark,
};
use crate::config::{COL_BG, COL_GOLD, COL_GREEN, COL_RED, COL_TEXT};
use crate::data::{Balance, Strings};
use crate::input::Pointer;
use crate::loader::GameAssets;
use crate::resources::{Game, ReplayDelay, Rng};
use crate::state::AppState;
use crate::systems::feedback::Feedback;
use crate::ui::{fullscreen_column, text};

pub(crate) struct GameOverPlugin;

impl Plugin for GameOverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::GameOver), game_over)
            .add_systems(
                Update,
                (game_over_input, count_up, emit_sparks, move_sparks)
                    .run_if(in_state(AppState::GameOver)),
            )
            .add_systems(OnExit(AppState::GameOver), cleanup_round);
    }
}

const ROCK_PIECES: [(f32, f32, f32, f32); 6] = [
    (0.0, 0.0, 8.0, 8.0),
    (8.0, 0.0, 16.0, 8.0),
    (0.0, 8.0, 8.0, 16.0),
    (8.0, 8.0, 16.0, 16.0),
    (4.0, 0.0, 12.0, 8.0),
    (4.0, 8.0, 12.0, 16.0),
];

fn game_over(
    mut feedback: Feedback,
    assets: Res<GameAssets>,
    game: Res<Game>,
    mut delay: ResMut<ReplayDelay>,
    balance: Res<Balance>,
    strings: Res<Strings>,
    hit_rocks: Query<(Entity, &Transform, &Sprite), With<Hit>>,
) {
    delay.0.reset();
    feedback.shake(1.0);
    feedback.play(Sound::Hit);
    let rng = &mut feedback.rng;
    let mut commands = feedback.commands.reborrow();

    let pos = game.ship_pos.extend(3.0);
    for _ in 0..balance.effects.explosion_particles {
        let angle = rng.rand() * std::f32::consts::TAU;
        let speed = 60.0 + rng.rand() * 320.0;
        let life = 0.5 + rng.rand() * 0.7;
        let color = match (rng.rand() * 3.0) as u32 {
            0 => Color::srgb(1.0, 0.45, 0.1),
            1 => Color::srgb(1.0, 0.85, 0.3),
            _ => Color::srgb(0.95, 0.95, 1.0),
        };
        commands.spawn((
            Sprite::from_color(color, Vec2::splat(4.0 + rng.rand() * 8.0)),
            Transform::from_translation(pos.with_z(3.0)),
            Particle {
                vel: Vec2::from_angle(angle) * speed,
                life,
                max: life,
            },
        ));
    }

    for (entity, transform, sprite) in &hit_rocks {
        let diameter = sprite.custom_size.map(|v| v.x).unwrap_or(60.0);
        for (x0, y0, x1, y1) in ROCK_PIECES {
            let local =
                Vec2::new((x0 + x1) / 2.0 - 8.0, -((y0 + y1) / 2.0 - 8.0)) / 16.0 * diameter;
            let offset = (transform.rotation * local.extend(0.0)).truncate();
            let jitter = Vec2::new(rng.rand() - 0.5, rng.rand() - 0.5) * diameter * 0.3;
            let dir = (offset + jitter).normalize_or_zero();
            let life = 0.8 + rng.rand() * 0.5;
            commands.spawn((
                Sprite {
                    image: sprite.image.clone(),
                    custom_size: Some(Vec2::new(
                        (x1 - x0) / 16.0 * diameter,
                        (y1 - y0) / 16.0 * diameter,
                    )),
                    rect: Some(Rect::new(x0, y0, x1, y1)),
                    ..default()
                },
                Transform::from_translation(
                    (transform.translation.truncate() + offset).extend(1.2),
                )
                .with_rotation(transform.rotation),
                Fragment {
                    vel: dir * (120.0 + rng.rand() * 220.0),
                    spin: (rng.rand() - 0.5) * 8.0,
                    life,
                    max: life,
                },
            ));
        }
        commands.entity(entity).despawn();
    }

    commands
        .spawn((fullscreen_column(), DespawnOnExit(AppState::GameOver)))
        .with_children(|p| {
            p.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Percent(4.0),
                    padding: UiRect::all(Val::Percent(7.0)),
                    border_radius: BorderRadius::all(Val::Px(18.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.03, 0.04, 0.09, 0.0)),
                UiTransform::IDENTITY,
                SlideIn(Timer::from_seconds(0.45, TimerMode::Once)),
            ))
            .with_children(|c| {
                c.spawn(text(&assets.font, strings.game_over.clone(), 8.0, COL_RED));
                c.spawn((
                    text(&assets.font, format!("{}0", strings.score), 6.0, COL_TEXT),
                    CountUp {
                        target: game.score,
                        prefix: strings.score.clone(),
                        t: -0.3,
                    },
                ));
                if game.new_record {
                    c.spawn((Node::default(), NewBestEmitter::default()))
                        .with_children(|w| {
                            w.spawn((
                                text(&assets.font, strings.new_best.clone(), 5.0, COL_GOLD),
                                Blink,
                            ));
                        });
                } else {
                    c.spawn(text(
                        &assets.font,
                        format!("{}{}", strings.best, game.best),
                        4.5,
                        COL_GOLD,
                    ));
                }
                c.spawn((
                    Node {
                        padding: UiRect::axes(Val::Percent(6.0), Val::Percent(3.5)),
                        margin: UiRect::top(Val::Percent(3.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        ..default()
                    },
                    BackgroundColor(COL_GREEN),
                ))
                .with_children(|b| {
                    b.spawn(text(&assets.font, strings.play_again.clone(), 4.5, COL_BG));
                });
            });
        });
}

fn game_over_input(
    time: Res<Time>,
    mut delay: ResMut<ReplayDelay>,
    pointer: Pointer,
    mut next: ResMut<NextState<AppState>>,
) {
    delay.0.tick(time.delta());
    if delay.0.is_finished() && pointer.just_pressed() {
        next.set(AppState::Playing);
    }
}

type RoundLeftovers<'w, 's> =
    Query<'w, 's, Entity, Or<(With<Rock>, With<Particle>, With<Fragment>)>>;

fn cleanup_round(mut commands: Commands, leftovers: RoundLeftovers) {
    for entity in &leftovers {
        commands.entity(entity).despawn();
    }
}

fn count_up(
    time: Res<Time>,
    balance: Res<Balance>,
    mut counters: Query<(&mut Text, &mut CountUp)>,
) {
    for (mut text, mut counter) in &mut counters {
        counter.t += time.delta_secs();
        let progress = (counter.t.max(0.0) / balance.effects.count_up_secs.max(0.01)).min(1.0);
        let eased = 1.0 - (1.0 - progress) * (1.0 - progress);
        let value = (counter.target as f32 * eased).round() as u32;
        text.0 = format!("{}{}", counter.prefix, value);
    }
}

fn emit_sparks(
    mut commands: Commands,
    time: Res<Time>,
    mut rng: ResMut<Rng>,
    mut emitters: Query<(Entity, &mut NewBestEmitter)>,
) {
    for (entity, mut emitter) in &mut emitters {
        emitter.t += time.delta_secs();
        if emitter.t < 1.0 || emitter.t > 2.8 {
            continue;
        }
        emitter.acc += time.delta_secs();
        while emitter.acc > 0.04 {
            emitter.acc -= 0.04;
            for _ in 0..2 {
                let x = rng.rand() * 100.0;
                let angle = -std::f32::consts::FRAC_PI_2 + (rng.rand() - 0.5) * 2.4;
                let speed = 40.0 + rng.rand() * 110.0;
                let life = 0.5 + rng.rand() * 0.5;
                commands.entity(entity).with_children(|p| {
                    p.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(x),
                            top: Val::Percent(50.0),
                            width: Val::Px(6.0),
                            height: Val::Px(6.0),
                            ..default()
                        },
                        BackgroundColor(COL_GOLD),
                        UiTransform::IDENTITY,
                        UiSpark {
                            pos: Vec2::ZERO,
                            vel: Vec2::from_angle(angle) * speed,
                            life,
                            max: life,
                        },
                    ));
                });
            }
        }
    }
}

fn move_sparks(
    mut commands: Commands,
    time: Res<Time>,
    mut sparks: Query<(Entity, &mut UiSpark, &mut UiTransform, &mut BackgroundColor)>,
) {
    let dt = time.delta_secs();
    for (entity, mut spark, mut transform, mut background) in &mut sparks {
        spark.life -= dt;
        if spark.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        spark.vel.y += 160.0 * dt;
        let step = spark.vel * dt;
        spark.pos += step;
        transform.translation = Val2::px(spark.pos.x, spark.pos.y);
        background.0 = background.0.with_alpha(spark.life / spark.max);
    }
}
