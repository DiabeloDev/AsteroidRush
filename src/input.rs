use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::config::{DESIGN_ASPECT, WORLD_W};

#[derive(SystemParam)]
pub(crate) struct Pointer<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    touches: Res<'w, Touches>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

pub(crate) fn play_area(size: Vec2) -> (Vec2, Vec2) {
    let size = size.max(Vec2::ONE);
    if size.x / size.y > DESIGN_ASPECT {
        let width = size.y * DESIGN_ASPECT;
        (
            Vec2::new((size.x - width) / 2.0, 0.0),
            Vec2::new(width, size.y),
        )
    } else {
        (Vec2::ZERO, size)
    }
}

impl Pointer<'_, '_> {
    pub(crate) fn just_pressed(&self) -> bool {
        self.keys.just_pressed(KeyCode::Space)
            || self.keys.just_pressed(KeyCode::Enter)
            || self.mouse.just_pressed(MouseButton::Left)
            || self.touches.any_just_pressed()
    }

    pub(crate) fn key_just_pressed(&self, key: KeyCode) -> bool {
        self.keys.just_pressed(key)
    }

    pub(crate) fn position(&self) -> Option<Vec2> {
        let raw = if let Some(touch) = self.touches.iter().next() {
            Some(touch.position())
        } else if self.mouse.pressed(MouseButton::Left) {
            self.windows.single().ok().and_then(|w| w.cursor_position())
        } else {
            None
        };
        raw.map(|pos| pos - play_area(self.full_size()).0)
    }

    fn full_size(&self) -> Vec2 {
        self.windows
            .single()
            .map(|w| Vec2::new(w.width(), w.height()))
            .unwrap_or(Vec2::new(WORLD_W, 900.0))
    }

    pub(crate) fn window_size(&self) -> Vec2 {
        play_area(self.full_size()).1
    }

    pub(crate) fn steer_axis(&self) -> f32 {
        let left = self.keys.pressed(KeyCode::ArrowLeft) || self.keys.pressed(KeyCode::KeyA);
        let right = self.keys.pressed(KeyCode::ArrowRight) || self.keys.pressed(KeyCode::KeyD);
        right as i32 as f32 - left as i32 as f32
    }
}

pub(crate) fn tap_outside_ui(
    pending: &mut bool,
    pressed: bool,
    buttons: &Query<&Interaction, With<Button>>,
) -> bool {
    if *pending {
        *pending = false;
        return buttons.iter().all(|i| *i == Interaction::None);
    }
    *pending = pressed;
    false
}
