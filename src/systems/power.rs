use std::time::Duration;

use bevy::prelude::*;
use bevy::winit::{UpdateMode, WinitSettings};

use crate::resources::Paused;
use crate::state::AppState;

pub(crate) struct PowerPlugin;

impl Plugin for PowerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_mode);
    }
}

fn update_mode(
    state: Res<State<AppState>>,
    paused: Res<Paused>,
    mut settings: ResMut<WinitSettings>,
    mut last: Local<Option<u8>>,
) {
    let level = if paused.0 {
        2
    } else if *state.get() == AppState::Menu {
        1
    } else {
        0
    };
    if *last == Some(level) {
        return;
    }
    *last = Some(level);
    let mode = match level {
        2 => UpdateMode::reactive(Duration::from_millis(250)),
        1 => UpdateMode::reactive(Duration::from_millis(33)),
        _ => UpdateMode::Continuous,
    };
    settings.focused_mode = mode;
    settings.unfocused_mode = mode;
}
