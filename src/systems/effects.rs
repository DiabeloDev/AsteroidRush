use bevy::color::Alpha;
use bevy::prelude::*;

use crate::audio::Sound;
use crate::components::{Particle, Player, Rock, Wave};
use crate::config::{
    COL_MAGNET, COL_SLOW, MAGNET_SPARK_INTERVAL, MAGNET_SPARK_LIFE, POWER_WARN_SECS,
    SLOW_ROCK_TINT, SLOW_WAVE_INTERVAL, SLOW_WAVE_LIFE, SLOW_WAVE_SCALE,
};
use crate::data::Balance;
use crate::resources::{PowerUps, Rng};
use crate::state::AppState;
use crate::systems::feedback::Feedback;
use crate::systems::pause::not_paused;

pub(crate) struct EffectsPlugin;

impl Plugin for EffectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                animate_waves,
                slow_waves,
                tint_rocks,
                magnet_sparks,
                power_warning,
            )
                .run_if(in_state(AppState::Playing).and_then(not_paused)),
        );
    }
}

fn animate_waves(
    mut commands: Commands,
    time: Res<Time>,
    mut waves: Query<(Entity, &mut Transform, &mut Sprite, &mut Wave)>,
) {
    let dt = time.delta_secs();
    for (entity, mut transform, mut sprite, mut wave) in &mut waves {
        wave.life -= dt;
        if wave.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let progress = 1.0 - wave.life / wave.max;
        let eased = 1.0 - (1.0 - progress).powi(2);
        transform.scale = Vec3::splat(wave.from + (wave.to - wave.from) * eased);
        sprite.color = sprite
            .color
            .with_alpha(wave.alpha * (1.0 - progress).powi(2));
    }
}

fn slow_waves(
    mut feedback: Feedback,
    time: Res<Time>,
    power: Res<PowerUps>,
    mut timer: Local<f32>,
    player: Single<&Transform, With<Player>>,
) {
    if power.slow <= 0.0 {
        *timer = 0.0;
        return;
    }
    *timer -= time.delta_secs();
    if *timer > 0.0 {
        return;
    }
    *timer = SLOW_WAVE_INTERVAL;
    feedback.wave(
        player.translation.truncate(),
        COL_SLOW,
        SLOW_WAVE_SCALE,
        SLOW_WAVE_LIFE,
    );
}

fn tint_rocks(power: Res<PowerUps>, mut rocks: Query<&mut Sprite, With<Rock>>) {
    let wanted = if power.slow > 0.0 {
        SLOW_ROCK_TINT
    } else {
        Color::WHITE
    };
    for mut sprite in &mut rocks {
        if sprite.color != wanted {
            sprite.color = wanted;
        }
    }
}

fn magnet_sparks(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    power: Res<PowerUps>,
    mut rng: ResMut<Rng>,
    mut timer: Local<f32>,
    player: Single<&Transform, With<Player>>,
) {
    if power.magnet <= 0.0 {
        *timer = 0.0;
        return;
    }
    *timer -= time.delta_secs();
    if *timer > 0.0 {
        return;
    }
    *timer = MAGNET_SPARK_INTERVAL;
    let ship = player.translation.truncate();
    let radius = balance.pickups.magnet_radius * rng.range(0.55, 1.0);
    let offset = Vec2::from_angle(rng.rand() * std::f32::consts::TAU) * radius;
    commands.spawn((
        Sprite::from_color(COL_MAGNET.mix(&Color::WHITE, 0.3), Vec2::splat(6.0)),
        Transform::from_translation((ship + offset).extend(2.0)),
        Particle {
            vel: -offset / MAGNET_SPARK_LIFE,
            life: MAGNET_SPARK_LIFE,
            max: MAGNET_SPARK_LIFE,
        },
        DespawnOnExit(AppState::Playing),
    ));
}

fn power_warning(mut feedback: Feedback, power: Res<PowerUps>, mut previous: Local<[f32; 3]>) {
    let current = [power.slow, power.magnet, power.smash];
    let marks = [POWER_WARN_SECS, POWER_WARN_SECS * 0.5];
    let mut cross = false;
    for (before, now) in previous.iter().zip(current) {
        if now > 0.0 && marks.iter().any(|mark| *before > *mark && now <= *mark) {
            cross = true;
        }
    }
    if cross {
        feedback.play(Sound::Warning);
    }
    *previous = current;
}
