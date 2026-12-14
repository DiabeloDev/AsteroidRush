use bevy::color::{Alpha, Mix};
use bevy::prelude::*;

use crate::audio::Sound;
use crate::clock::Clock;
use crate::components::{Pickup, PickupKind, Player, ShieldRing};
use crate::config::{
    BURST_POWER_UP, BURST_STAR, COL_BG, COL_GOLD, COL_MAGNET, COL_SHIELD, COL_SLOW, COL_SLOW_TINT,
    COL_SMASH, INVULN_BLINK_ALPHA, INVULN_BLINK_HZ, MAGNET_SHIP_TINT, PICKUP_MARGIN, PICKUP_SPIN,
    PICKUP_WAVE_LIFE, PICKUP_WAVE_SCALE, POPUP_STAR_LIFT, SHIELD_RING_PULSE, SHIELD_RING_SIZE,
    SLOW_SHIP_TINT, SLOW_TINT_FADE_SECS, SMASH_BLINK_SECS, SMASH_TINT, WORLD_W,
};
use crate::data::Balance;
use crate::loader::GameAssets;
use crate::resources::{Arena, Game, PowerUps, Rng};
use crate::settings::Settings;
use crate::state::AppState;
use crate::systems::feedback::Feedback;

fn pickup_color(kind: PickupKind) -> Color {
    match kind {
        PickupKind::Star => COL_GOLD,
        PickupKind::Shield => COL_SHIELD,
        PickupKind::Slow => COL_SLOW,
        PickupKind::Magnet => COL_MAGNET,
        PickupKind::Smash => COL_SMASH,
    }
}

pub(crate) fn spawn_pickups(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    assets: Res<GameAssets>,
    arena: Res<Arena>,
    mut rng: ResMut<Rng>,
    mut power: ResMut<PowerUps>,
) {
    power.next_pickup -= time.delta_secs();
    if power.next_pickup > 0.0 {
        return;
    }
    let cfg = &balance.pickups;
    power.next_pickup = rng.range(cfg.spawn_min, cfg.spawn_max);
    let weights = [
        (PickupKind::Star, cfg.star_weight),
        (PickupKind::Shield, cfg.shield_weight),
        (PickupKind::Slow, cfg.slow_weight),
        (PickupKind::Magnet, cfg.magnet_weight),
        (PickupKind::Smash, cfg.smash_weight),
    ];
    let total: u32 = weights.iter().map(|(_, weight)| weight).sum();
    if total == 0 {
        return;
    }
    let mut roll = (rng.rand() * total as f32) as u32 % total;
    let mut kind = PickupKind::Star;
    for (candidate, weight) in weights {
        if roll < weight {
            kind = candidate;
            break;
        }
        roll -= weight;
    }
    let x = (rng.rand() - 0.5) * (WORLD_W - cfg.size - PICKUP_MARGIN);
    commands.spawn((
        Sprite {
            image: assets.pickup_image(kind).clone(),
            custom_size: Some(Vec2::splat(cfg.size)),
            ..default()
        },
        Transform::from_xyz(x, arena.half_h + cfg.size, 1.2),
        Pickup { kind },
        DespawnOnExit(AppState::Playing),
    ));
}

pub(crate) fn move_pickups(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    arena: Res<Arena>,
    power: Res<PowerUps>,
    player: Single<&Transform, (With<Player>, Without<Pickup>)>,
    mut pickups: Query<(Entity, &mut Transform, &Pickup)>,
) {
    let dt = time.delta_secs();
    let cfg = &balance.pickups;
    let ship = player.translation.truncate();
    for (entity, mut transform, pickup) in &mut pickups {
        let to_ship = ship - transform.translation.truncate();
        let pulled = power.magnet > 0.0
            && pickup.kind == PickupKind::Star
            && to_ship.length() < cfg.magnet_radius;
        if pulled {
            transform.translation +=
                (to_ship.normalize_or_zero() * cfg.magnet_pull * dt).extend(0.0);
        } else {
            transform.translation.y -= cfg.fall_speed * dt * power.time_scale;
        }
        transform.rotate_z(dt * PICKUP_SPIN);
        if transform.translation.y < -arena.half_h - cfg.size {
            commands.entity(entity).despawn();
        }
    }
}

pub(crate) fn collect_pickups(
    mut feedback: Feedback,
    clock: Clock,
    balance: Res<Balance>,
    mut game: ResMut<Game>,
    mut power: ResMut<PowerUps>,
    settings: Res<Settings>,
    player: Single<&Transform, With<Player>>,
    pickups: Query<(Entity, &Transform, &Pickup)>,
) {
    if clock.is_frozen() {
        return;
    }
    let cfg = &balance.pickups;
    let ship = player.translation.truncate();
    for (entity, transform, pickup) in &pickups {
        let pos = transform.translation.truncate();
        if pos.distance(ship) >= cfg.radius + balance.player.radius {
            continue;
        }
        feedback.commands.entity(entity).despawn();
        feedback.vibrate(balance.effects.vibrate_pickup_ms);
        let color = pickup_color(pickup.kind);
        match pickup.kind {
            PickupKind::Star => {
                let points = cfg.star_points * power.multiplier(balance.combo.max_multiplier);
                game.score += points;
                feedback.play(Sound::Pickup);
                if settings.rules().scoring {
                    feedback.popup(
                        format!("+{points}"),
                        pos + Vec2::new(0.0, POPUP_STAR_LIFT),
                        color,
                    );
                }
                feedback.burst(pos, color, BURST_STAR);
            }
            PickupKind::Shield => {
                power.shield = (power.shield + 1).min(cfg.shield_max.max(1));
                feedback.play(Sound::PowerUp);
                feedback.burst(pos, color, BURST_POWER_UP);
                feedback.wave(ship, color, PICKUP_WAVE_SCALE, PICKUP_WAVE_LIFE);
            }
            PickupKind::Slow => {
                power.slow = cfg.slow_secs;
                feedback.play(Sound::PowerUp);
                feedback.burst(pos, color, BURST_POWER_UP);
                feedback.wave(ship, color, PICKUP_WAVE_SCALE, PICKUP_WAVE_LIFE);
            }
            PickupKind::Magnet => {
                power.magnet = cfg.magnet_secs;
                feedback.play(Sound::PowerUp);
                feedback.burst(pos, color, BURST_POWER_UP);
                feedback.wave(ship, color, PICKUP_WAVE_SCALE, PICKUP_WAVE_LIFE);
            }
            PickupKind::Smash => {
                power.smash = cfg.smash_secs;
                feedback.play(Sound::PowerUp);
                feedback.burst(pos, color, BURST_POWER_UP);
                feedback.wave(ship, color, PICKUP_WAVE_SCALE * 1.6, PICKUP_WAVE_LIFE);
            }
        }
    }
}

pub(crate) fn sync_shield(
    mut commands: Commands,
    time: Res<Time>,
    assets: Res<GameAssets>,
    power: Res<PowerUps>,
    player: Single<(Entity, &mut Sprite), With<Player>>,
    mut rings: Query<(Entity, &mut Transform), With<ShieldRing>>,
) {
    let (player_entity, mut sprite) = player.into_inner();
    let blinking = power.invuln > 0.0 && (time.elapsed_secs() * INVULN_BLINK_HZ).sin() > 0.0;
    let smash_fading = power.smash < SMASH_BLINK_SECS;
    sprite.color = if blinking {
        Color::WHITE.with_alpha(INVULN_BLINK_ALPHA)
    } else if power.smash > 0.0 {
        if smash_fading && (time.elapsed_secs() * INVULN_BLINK_HZ).sin() > 0.0 {
            Color::WHITE
        } else {
            SMASH_TINT
        }
    } else if power.slow > 0.0 {
        SLOW_SHIP_TINT
    } else if power.magnet > 0.0 {
        MAGNET_SHIP_TINT
    } else {
        Color::WHITE
    };
    if power.shield == 0 {
        for (entity, _) in &rings {
            commands.entity(entity).despawn();
        }
        return;
    }
    if let Ok((_, mut transform)) = rings.single_mut() {
        let stack = 1.0 + 0.12 * (power.shield.saturating_sub(1)) as f32;
        transform.scale =
            Vec3::splat(stack * (1.0 + (time.elapsed_secs() * 6.0).sin() * SHIELD_RING_PULSE));
    } else {
        commands.entity(player_entity).with_child((
            Sprite {
                image: assets.ring.clone(),
                custom_size: Some(Vec2::splat(SHIELD_RING_SIZE)),
                ..default()
            },
            Transform::from_xyz(0.0, 0.0, 0.5),
            ShieldRing,
        ));
    }
}

pub(crate) fn slow_tint(power: Res<PowerUps>, clear: ResMut<ClearColor>) {
    let amount = (power.slow / SLOW_TINT_FADE_SECS).clamp(0.0, 1.0);
    let color = COL_BG.mix(&COL_SLOW_TINT, amount);
    clear.map_unchanged(|clear| &mut clear.0).set_if_neq(color);
}

pub(crate) fn reset_tint(mut clear: ResMut<ClearColor>) {
    clear.0 = COL_BG;
}
