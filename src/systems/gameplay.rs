use bevy::prelude::*;

use crate::audio::Sound;
use crate::clock::Clock;
use crate::components::{MusicTrack, Player, Rock};
use crate::config::{
    COL_FLAME_A, COL_FLAME_B, ENGINE_JITTER, ENGINE_OFFSET, PAUSE_ZONE_HALF_WIDTH,
    PAUSE_ZONE_HEIGHT, PLAYER_ENTRY_OFFSET, PLAYER_MAX_TILT, PLAYER_ROW, PLAYER_SIZE, SMASH_LIFT,
    SMASH_LIFT_RATE, SMASH_TRAIL_SPEED, WORLD_W,
};
use crate::data::Balance;
use crate::input::Pointer;
use crate::loader::GameAssets;
use crate::resources::{Arena, Game, PowerUps, Rng};
use crate::settings::Settings;
use crate::state::AppState;
use crate::systems::collision::check_collision;
use crate::systems::feedback::{Feedback, move_popups};
use crate::systems::hud::{spawn_hud, update_effects, update_hud};
use crate::systems::pause::not_paused;
use crate::systems::pickups::{
    collect_pickups, move_pickups, reset_tint, slow_tint, spawn_pickups, sync_shield,
};

pub(crate) struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Playing),
            (reset_round, spawn_player, spawn_music, spawn_hud),
        )
        .add_systems(
            Update,
            (
                advance_clock,
                move_player.run_if(not_paused),
                spawn_rocks,
                move_rocks,
                spawn_pickups,
                move_pickups,
                collect_pickups,
                check_collision,
                engine_trail,
                sync_shield,
                move_popups,
                slow_tint,
                update_hud,
                update_effects,
            )
                .chain()
                .run_if(in_state(AppState::Playing)),
        )
        .add_systems(Update, finish_hit_stop.run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), reset_tint);
    }
}

fn player_y(arena: &Arena) -> f32 {
    -arena.half_h + arena.half_h * 2.0 * PLAYER_ROW
}

fn reset_round(
    mut game: ResMut<Game>,
    mut power: ResMut<PowerUps>,
    mut rng: ResMut<Rng>,
    mut clock: Clock,
    balance: Res<Balance>,
) {
    clock.reset();
    *power = PowerUps::default();
    power.next_pickup = rng.range(balance.pickups.spawn_min, balance.pickups.spawn_max);
    game.score = 0;
    game.elapsed = 0.0;
    game.new_record = false;
    power.time_scale = 1.0;
    game.spawn = Timer::from_seconds(balance.rocks.spawn_interval_start, TimerMode::Repeating);
}

fn spawn_player(mut commands: Commands, assets: Res<GameAssets>, arena: Res<Arena>) {
    commands.spawn((
        Sprite {
            image: assets.player.clone(),
            custom_size: Some(Vec2::splat(PLAYER_SIZE)),
            ..default()
        },
        Transform::from_xyz(0.0, player_y(&arena), 2.0),
        Player {
            target_x: 0.0,
            vx: 0.0,
            intro: 0.0,
            lift: 0.0,
        },
        DespawnOnExit(AppState::Playing),
    ));
}

fn spawn_music(mut commands: Commands, assets: Res<GameAssets>, settings: Res<Settings>) {
    commands.spawn((
        AudioPlayer(assets.music.clone()),
        PlaybackSettings {
            muted: !settings.music,
            ..PlaybackSettings::LOOP
        },
        MusicTrack,
        DespawnOnExit(AppState::Playing),
    ));
}

fn advance_clock(
    time: Res<Time>,
    balance: Res<Balance>,
    mut power: ResMut<PowerUps>,
    mut game: ResMut<Game>,
    settings: Res<Settings>,
) {
    let dt = time.delta_secs();
    if settings.rules().scaling {
        game.elapsed += dt;
    }
    power.slow = (power.slow - dt).max(0.0);
    power.magnet = (power.magnet - dt).max(0.0);
    power.smash = (power.smash - dt).max(0.0);
    power.invuln = (power.invuln - dt).max(0.0);
    if power.combo > 0 {
        power.combo_timer -= dt;
        if power.combo_timer <= 0.0 {
            power.combo = 0;
        }
    }
    let slow = if power.slow > 0.0 {
        balance.pickups.slow_factor
    } else {
        1.0
    };
    let smash = if power.smash > 0.0 {
        balance.pickups.smash_speed
    } else {
        1.0
    };
    power.time_scale = slow * smash;

    let rocks = &balance.rocks;
    let interval = (rocks.spawn_interval_start - game.elapsed * rocks.spawn_interval_decay)
        .max(rocks.spawn_interval_min);
    game.spawn
        .set_duration(std::time::Duration::from_secs_f32(interval));
    let scaled = time.delta().mul_f32(power.time_scale);
    game.spawn.tick(scaled);
}

fn move_player(
    time: Res<Time>,
    balance: Res<Balance>,
    arena: Res<Arena>,
    power: Res<PowerUps>,
    pointer: Pointer,
    mut player: Single<(&mut Transform, &mut Player)>,
) {
    let dt = time.delta_secs();
    let window = pointer.window_size();
    let (ref mut transform, ref mut ship) = *player;

    if let Some(pos) = pointer.position() {
        let offset = pos.x / window.x - 0.5;
        let on_pause_button =
            offset.abs() < PAUSE_ZONE_HALF_WIDTH && pos.y / window.y < PAUSE_ZONE_HEIGHT;
        if !on_pause_button {
            ship.target_x = offset * WORLD_W;
        }
    }
    ship.target_x += pointer.steer_axis() * balance.player.key_speed * dt;

    let half = WORLD_W / 2.0 - balance.player.edge_margin;
    ship.target_x = ship.target_x.clamp(-half, half);
    let old_x = transform.translation.x;
    transform.translation.x +=
        (ship.target_x - old_x) * (1.0 - (-balance.player.follow_sharpness * dt).exp());
    ship.vx = (transform.translation.x - old_x) / dt.max(0.0001);

    let intro_secs = balance.player.intro_secs.max(0.01);
    ship.intro = (ship.intro + dt).min(intro_secs);
    let progress = ship.intro / intro_secs;
    let ease = 1.0 - (1.0 - progress).powi(3);
    let start_y = -arena.half_h - PLAYER_ENTRY_OFFSET;
    let lift_goal = if power.smash > 0.0 { SMASH_LIFT } else { 0.0 };
    ship.lift += (lift_goal - ship.lift) * (SMASH_LIFT_RATE * dt).min(1.0);
    transform.translation.y = start_y + (player_y(&arena) - start_y) * ease + ship.lift;
    transform.rotation = Quat::from_rotation_z(
        (-ship.vx * balance.player.tilt).clamp(-PLAYER_MAX_TILT, PLAYER_MAX_TILT),
    );
}

fn spawn_rocks(
    mut commands: Commands,
    balance: Res<Balance>,
    assets: Res<GameAssets>,
    arena: Res<Arena>,
    game: Res<Game>,
    mut rng: ResMut<Rng>,
) {
    if !game.spawn.just_finished() {
        return;
    }
    let rocks = &balance.rocks;
    let diameter = rng.range(rocks.min_diameter, rocks.max_diameter);
    let x = (rng.rand() - 0.5) * (WORLD_W - diameter);
    let speed =
        (rocks.base_speed + rng.rand() * rocks.speed_variation + game.elapsed * rocks.speed_growth)
            .min(rocks.max_speed);
    let spin = (rng.rand() - 0.5) * 2.0 * rocks.max_spin;
    let variant = (rng.rand() * assets.rocks.len() as f32) as usize % assets.rocks.len();
    commands.spawn((
        Sprite {
            image: assets.rocks[variant].clone(),
            custom_size: Some(Vec2::splat(diameter)),
            ..default()
        },
        Transform::from_xyz(x, arena.half_h + diameter, 1.0)
            .with_rotation(Quat::from_rotation_z(rng.rand() * std::f32::consts::TAU)),
        Rock {
            radius: diameter * 0.5 * rocks.hitbox_scale,
            speed,
            spin,
            min_dist: f32::MAX,
            passed: false,
        },
    ));
}

fn move_rocks(
    time: Res<Time>,
    arena: Res<Arena>,
    balance: Res<Balance>,
    power: Res<PowerUps>,
    mut game: ResMut<Game>,
    mut feedback: Feedback,
    mut rocks: Query<(Entity, &mut Transform, &Rock)>,
) {
    let dt = time.delta_secs() * power.time_scale;
    for (entity, mut transform, rock) in &mut rocks {
        transform.translation.y -= rock.speed * dt;
        transform.rotate_z(rock.spin * dt);
        if transform.translation.y < -arena.half_h - rock.radius * 2.0 {
            feedback.commands.entity(entity).despawn();
            game.score += power.multiplier(balance.combo.max_multiplier);
            feedback.play(Sound::Dodge);
        }
    }
}

fn finish_hit_stop(mut clock: Clock, mut next: ResMut<NextState<AppState>>) {
    if clock.tick_freeze() {
        next.set(AppState::GameOver);
    }
}

fn engine_trail(
    mut commands: Commands,
    time: Res<Time>,
    balance: Res<Balance>,
    power: Res<PowerUps>,
    mut game: ResMut<Game>,
    mut rng: ResMut<Rng>,
    player: Single<&Transform, With<Player>>,
) {
    let smashing = power.smash > 0.0;
    game.trail -= time.delta_secs();
    if game.trail > 0.0 {
        return;
    }
    game.trail = balance.effects.trail_interval * if smashing { 0.4 } else { 1.0 };
    let jitter = (rng.rand() - 0.5) * ENGINE_JITTER;
    let color = if rng.rand() > 0.5 {
        COL_FLAME_A
    } else {
        COL_FLAME_B
    };
    commands.spawn((
        Sprite::from_color(color, Vec2::splat(6.0)),
        Transform::from_xyz(
            player.translation.x + jitter,
            player.translation.y - ENGINE_OFFSET,
            1.5,
        ),
        crate::components::Particle {
            vel: Vec2::new(0.0, if smashing { -SMASH_TRAIL_SPEED } else { -140.0 }),
            life: 0.3,
            max: 0.3,
        },
    ));
}
