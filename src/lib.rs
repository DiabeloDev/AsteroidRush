mod audio;
mod clock;
mod components;
mod config;
mod data;
mod haptics;
mod input;
mod loader;
mod resources;
mod settings;
mod state;
mod storage;
mod systems;
mod ui;

use bevy::prelude::*;
use bevy::window::WindowResolution;

use config::COL_BG;
use resources::{Arena, Game, HitStop, Paused, PowerUps, ReopenSettings, ReplayDelay, Rng, Shake};
use state::AppState;
use systems::{
    common::CommonPlugin, effects::EffectsPlugin, game_over::GameOverPlugin,
    gameplay::GameplayPlugin, menu::MenuPlugin, pause::PausePlugin, power::PowerPlugin,
    toggles::TogglesPlugin,
};

#[cfg(target_arch = "wasm32")]
fn window_resolution() -> WindowResolution {
    let ratio = web_sys::window()
        .map(|window| window.device_pixel_ratio() as f32)
        .unwrap_or(1.0);
    WindowResolution::new(480, 900).with_scale_factor_override(ratio.clamp(1.0, 1.5))
}

#[cfg(not(target_arch = "wasm32"))]
fn window_resolution() -> WindowResolution {
    WindowResolution::new(480, 900)
}

#[bevy_main]
pub fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Asteroid Rush".into(),
                    resolution: window_resolution(),
                    canvas: Some("#game".into()),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: true,
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
    );

    loader::embed_assets(&mut app);
    let assets = loader::load_assets(&mut app);

    let settings = storage::load_settings();
    let balance = data::load_balance();
    let replay_delay = balance.effects.replay_delay;

    app.insert_resource(assets)
        .insert_resource(balance)
        .insert_resource(data::load_strings(settings.language))
        .insert_resource(ClearColor(COL_BG))
        .insert_resource(Game::new(storage::load_best()))
        .insert_resource(Arena { half_h: 400.0 })
        .insert_resource(Shake(0.0))
        .insert_resource(settings)
        .insert_resource(Rng::new())
        .init_resource::<HitStop>()
        .init_resource::<PowerUps>()
        .init_resource::<Paused>()
        .init_resource::<ReopenSettings>()
        .insert_resource(ReplayDelay(Timer::from_seconds(
            replay_delay,
            TimerMode::Once,
        )))
        .init_state::<AppState>()
        .add_plugins((
            CommonPlugin,
            MenuPlugin,
            GameplayPlugin,
            GameOverPlugin,
            PausePlugin,
            TogglesPlugin,
            PowerPlugin,
            EffectsPlugin,
        ))
        .run();
}
