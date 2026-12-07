use bevy::color::Alpha;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::text::FontSize;

use crate::audio::Sound;
use crate::components::{Particle, Popup, Wave};
use crate::config::{
    COL_NEAR, POPUP_LIFE, POPUP_RISE, POPUP_SIZE, WAVE_BASE_SIZE, WAVE_START_SCALE,
};
use crate::haptics;
use crate::loader::GameAssets;
use crate::resources::{Rng, Shake};
use crate::settings::Settings;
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
