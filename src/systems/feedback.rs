use bevy::color::Alpha;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::text::FontSize;

use crate::audio::Sound;
use crate::components::{Fragment, Particle, Popup, Wave};
use crate::config::{
    COL_NEAR, POPUP_LIFE, POPUP_RISE, POPUP_SIZE, ROCK_DUST, ROCK_DUST_COLORS, ROCK_PIECES,
    WAVE_BASE_SIZE, WAVE_START_SCALE,
};
use crate::haptics;
use crate::loader::GameAssets;
use crate::resources::{Rng, Shake};
use crate::settings::{Rules, Settings};
use crate::state::AppState;

#[derive(SystemParam)]
pub(crate) struct Feedback<'w, 's> {
    pub(crate) commands: Commands<'w, 's>,
    pub(crate) rng: ResMut<'w, Rng>,
    shake: ResMut<'w, Shake>,
    assets: Res<'w, GameAssets>,
    settings: Res<'w, Settings>,
}

impl Feedback<'_, '_> {
    pub(crate) fn rules(&self) -> Rules {
        self.settings.rules()
    }

    pub(crate) fn play(&mut self, sound: Sound) {
        if self.settings.sfx {
            self.commands.spawn((
                AudioPlayer(self.assets.sound(sound).clone()),
                PlaybackSettings::DESPAWN,
            ));
        }
    }

    pub(crate) fn vibrate(&self, ms: u32) {
        haptics::vibrate(&self.settings, ms);
    }

    pub(crate) fn shake(&mut self, amount: f32) {
        self.shake.0 = self.shake.0.max(amount);
    }

    pub(crate) fn burst(&mut self, pos: Vec2, color: Color, count: u32) {
        for k in 0..count {
            let angle = k as f32 / count as f32 * std::f32::consts::TAU + self.rng.rand();
            let life = self.rng.range(0.35, 0.6);
            let speed = self.rng.range(120.0, 260.0);
            self.spark(pos, color, Vec2::from_angle(angle) * speed, life);
        }
    }

    pub(crate) fn spark_ring(&mut self, pos: Vec2, count: u32) {
        for k in 0..count {
            let angle = k as f32 / count as f32 * std::f32::consts::TAU;
            let life = self.rng.range(0.3, 0.45);
            let speed = self.rng.range(170.0, 230.0);
            let color = if k % 2 == 0 { COL_NEAR } else { Color::WHITE };
            self.spark(pos, color, Vec2::from_angle(angle) * speed, life);
        }
    }

    pub(crate) fn wave(&mut self, pos: Vec2, color: Color, to: f32, life: f32) {
        self.commands.spawn((
            Sprite {
                image: self.assets.wave.clone(),
                color,
                custom_size: Some(Vec2::splat(WAVE_BASE_SIZE)),
                ..default()
            },
            Transform::from_translation(pos.extend(2.2)).with_scale(Vec3::splat(WAVE_START_SCALE)),
            Wave {
                life,
                max: life,
                from: WAVE_START_SCALE,
                to,
                alpha: 0.9,
            },
            DespawnOnExit(AppState::Playing),
        ));
    }

    pub(crate) fn popup(&mut self, text: String, pos: Vec2, color: Color) {
        self.commands.spawn((
            Text2d::new(text),
            TextFont {
                font: self.assets.font.clone().into(),
                font_size: FontSize::Px(POPUP_SIZE),
                ..default()
            },
            TextColor(color),
            Transform::from_translation(pos.extend(4.0)),
            Popup {
                life: POPUP_LIFE,
                max: POPUP_LIFE,
            },
            DespawnOnExit(AppState::Playing),
        ));
    }

    pub(crate) fn shatter(
        &mut self,
        pos: Vec2,
        rotation: Quat,
        image: Handle<Image>,
        diameter: f32,
        drift: Vec2,
    ) {
        for (x0, y0, x1, y1) in ROCK_PIECES {
            let local =
                Vec2::new((x0 + x1) / 2.0 - 8.0, -((y0 + y1) / 2.0 - 8.0)) / 16.0 * diameter;
            let offset = (rotation * local.extend(0.0)).truncate();
            let jitter = Vec2::new(self.rng.rand() - 0.5, self.rng.rand() - 0.5) * diameter * 0.3;
            let dir = (offset + jitter).normalize_or_zero();
            let life = 0.8 + self.rng.rand() * 0.5;
            let vel = dir * (120.0 + self.rng.rand() * 220.0) + drift;
            let spin = (self.rng.rand() - 0.5) * 10.0;
            self.commands.spawn((
                Sprite {
                    image: image.clone(),
                    custom_size: Some(Vec2::new(
                        (x1 - x0) / 16.0 * diameter,
                        (y1 - y0) / 16.0 * diameter,
                    )),
                    rect: Some(Rect::new(x0, y0, x1, y1)),
                    ..default()
                },
                Transform::from_translation((pos + offset).extend(1.2)).with_rotation(rotation),
                Fragment {
                    vel,
                    spin,
                    life,
                    max: life,
                },
                DespawnOnExit(AppState::Playing),
            ));
        }
        for k in 0..ROCK_DUST {
            let angle = k as f32 / ROCK_DUST as f32 * std::f32::consts::TAU + self.rng.rand();
            let speed = self.rng.range(40.0, 140.0);
            let life = self.rng.range(0.4, 0.8);
            let color = ROCK_DUST_COLORS[k as usize % ROCK_DUST_COLORS.len()];
            self.spark(
                pos,
                color,
                Vec2::from_angle(angle) * speed + drift * 0.5,
                life,
            );
        }
    }

    fn spark(&mut self, pos: Vec2, color: Color, vel: Vec2, life: f32) {
        self.commands.spawn((
            Sprite::from_color(color, Vec2::splat(5.0)),
            Transform::from_translation(pos.extend(2.5)),
            Particle {
                vel,
                life,
                max: life,
            },
        ));
    }
}

pub(crate) fn move_popups(
    mut commands: Commands,
    time: Res<Time>,
    mut popups: Query<(Entity, &mut Transform, &mut TextColor, &mut Popup)>,
) {
    let dt = time.delta_secs();
    for (entity, mut transform, mut color, mut popup) in &mut popups {
        popup.life -= dt;
        if popup.life <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.translation.y += POPUP_RISE * dt;
        color.0 = color.0.with_alpha((popup.life / popup.max).min(1.0));
    }
}
