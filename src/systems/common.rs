use bevy::camera::{ScalingMode, Viewport};
use bevy::color::Alpha;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::components::{Blink, Fragment, Particle, SlideIn, Star};
use crate::config::{SLOW_STAR_FACTOR, SMASH_STAR_BOOST, SMASH_STAR_STRETCH, WORLD_W};
use crate::data::Balance;
use crate::input::play_area;
use crate::resources::{Arena, PowerUps, Rng, Shake};
use crate::state::AppState;

pub(crate) struct CommonPlugin;

impl Plugin for CommonPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(
            Update,
            (
                fit_viewport,
                update_arena,
                move_stars,
                blink,
                move_particles,
                move_fragments,
                shake_camera,
                slide_in,
            ),
        );
    }
}

fn setup(mut commands: Commands, mut rng: ResMut<Rng>) {
    commands.spawn((
        Camera2d,
        Msaa::Off,
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedHorizontal {
                viewport_width: WORLD_W,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));

    for _ in 0..70 {
        let layer = (rng.rand() * 3.0) as u32;
        let size = 1.5 + layer as f32 * 1.2;
        let alpha = 0.25 + layer as f32 * 0.25;
        commands.spawn((
            Sprite::from_color(Color::srgba(0.8, 0.88, 1.0, alpha), Vec2::splat(size)),
            Transform::from_xyz(
                (rng.rand() - 0.5) * WORLD_W,
                (rng.rand() - 0.5) * 1100.0,
                -5.0,
            ),
            Star {
                speed: 12.0 + layer as f32 * 22.0,
            },
        ));
    }
}

fn update_arena(windows: Query<&Window, With<PrimaryWindow>>, mut arena: ResMut<Arena>) {
    if let Ok(w) = windows.single() {
        let size = play_area(Vec2::new(w.width(), w.height())).1;
        arena.half_h = size.y / size.x * WORLD_W / 2.0;
    }
}

fn fit_viewport(
    windows: Query<&Window, With<PrimaryWindow>>,
    mut camera: Single<&mut Camera, With<Camera2d>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let full = Vec2::new(
        window.physical_width() as f32,
        window.physical_height() as f32,
    );
    let (offset, size) = play_area(full);
    let wanted = (offset.x > 0.0).then(|| Viewport {
        physical_position: offset.as_uvec2(),
        physical_size: size.as_uvec2(),
        ..default()
    });
    let same = match (&camera.viewport, &wanted) {
        (None, None) => true,
        (Some(a), Some(b)) => {
            a.physical_position == b.physical_position && a.physical_size == b.physical_size
        }
        _ => false,
    };
    if !same {
        camera.viewport = wanted;
    }
}

fn move_stars(
    time: Res<Time>,
    arena: Res<Arena>,
    power: Res<PowerUps>,
    state: Res<State<AppState>>,
    mut stars: Query<(&mut Transform, &Star)>,
) {
    let playing = *state.get() == AppState::Playing;
    let smashing = playing && power.smash > 0.0;
    let boost = match (playing, smashing) {
        (_, true) => SMASH_STAR_BOOST,
        (true, false) => 3.0,
        (false, false) => 1.0,
    };
    let slowed = playing && !smashing && power.slow > 0.0;
    let boost = if slowed {
        boost * SLOW_STAR_FACTOR
    } else {
        boost
    };
    let stretch = if smashing { SMASH_STAR_STRETCH } else { 1.0 };
    let dt = time.delta_secs();
    for (mut transform, star) in &mut stars {
        transform.translation.y -= star.speed * boost * dt;
        transform.scale.y += (stretch - transform.scale.y) * (6.0 * dt).min(1.0);
        if transform.translation.y < -arena.half_h - 10.0 {
            transform.translation.y = arena.half_h + 10.0;
        }
    }
}

fn blink(time: Res<Time>, mut texts: Query<&mut TextColor, With<Blink>>) {
    let alpha = 0.55 + 0.45 * (time.elapsed_secs() * 4.0).sin();
    for mut color in &mut texts {
        color.0 = color.0.with_alpha(alpha);
    }
}

fn move_particles(
    mut commands: Commands,
    time: Res<Time>,
    mut particles: Query<(Entity, &mut Transform, &mut Sprite, &mut Particle)>,
) {
    let dt = time.delta_secs();
    for (entity, mut transform, mut sprite, mut particle) in &mut particles {
        particle.life -= dt;
        if particle.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation += (particle.vel * dt).extend(0.0);
        let fade = particle.life / particle.max;
        sprite.color = sprite.color.with_alpha(fade);
        transform.scale = Vec3::splat(0.4 + fade * 0.8);
    }
}

fn shake_camera(
    time: Res<Time>,
    balance: Res<Balance>,
    mut shake: ResMut<Shake>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    shake.0 = (shake.0 - time.delta_secs() * balance.effects.shake_decay).max(0.0);
    let phase = time.elapsed_secs() * 60.0;
    let amount = balance.effects.shake_amount;
    camera.translation.x = (phase * 1.3).sin() * shake.0 * amount;
    camera.translation.y = (phase * 1.7).cos() * shake.0 * amount;
}

fn slide_in(
    time: Res<Time>,
    mut panels: Query<(&mut SlideIn, &mut UiTransform, &mut BackgroundColor)>,
) {
    for (mut anim, mut transform, mut background) in &mut panels {
        anim.0.tick(time.delta());
        let ease = 1.0 - (1.0 - anim.0.fraction()).powi(3);
        transform.translation = Val2::px(0.0, (1.0 - ease) * 140.0);
        transform.scale = Vec2::splat(0.8 + 0.2 * ease);
        background.0 = background.0.with_alpha(0.82 * ease);
    }
}

fn move_fragments(
    mut commands: Commands,
    time: Res<Time>,
    mut fragments: Query<(Entity, &mut Transform, &mut Sprite, &mut Fragment)>,
) {
    let dt = time.delta_secs();
    for (entity, mut transform, mut sprite, mut fragment) in &mut fragments {
        fragment.life -= dt;
        if fragment.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        fragment.vel *= (1.0 - 1.2 * dt).max(0.0);
        transform.translation += (fragment.vel * dt).extend(0.0);
        transform.rotate_z(fragment.spin * dt);
        let fade = (fragment.life / fragment.max / 0.4).min(1.0);
        sprite.color = sprite.color.with_alpha(fade);
    }
}
