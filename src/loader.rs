use bevy::asset::embedded_asset;
use bevy::prelude::*;

use crate::audio::{Sound, make_music, make_sfx};
use crate::components::PickupKind;

#[derive(Resource)]
pub(crate) struct GameAssets {
    pub(crate) font: Handle<Font>,
    pub(crate) player: Handle<Image>,
    pub(crate) rocks: [Handle<Image>; 3],
    pub(crate) star: Handle<Image>,
    pub(crate) shield: Handle<Image>,
    pub(crate) slow: Handle<Image>,
    pub(crate) magnet: Handle<Image>,
    pub(crate) smash: Handle<Image>,
    pub(crate) ring: Handle<Image>,
    pub(crate) wave: Handle<Image>,
    pub(crate) dodge: Handle<AudioSource>,
    pub(crate) hit: Handle<AudioSource>,
    pub(crate) start: Handle<AudioSource>,
    pub(crate) near: Handle<AudioSource>,
    pub(crate) pickup: Handle<AudioSource>,
    pub(crate) power: Handle<AudioSource>,
    pub(crate) shield_break: Handle<AudioSource>,
    pub(crate) warning: Handle<AudioSource>,
    pub(crate) shatter: Handle<AudioSource>,
    pub(crate) music: Handle<AudioSource>,
}

impl GameAssets {
    pub(crate) fn pickup_image(&self, kind: PickupKind) -> &Handle<Image> {
        match kind {
            PickupKind::Star => &self.star,
            PickupKind::Shield => &self.shield,
            PickupKind::Slow => &self.slow,
            PickupKind::Magnet => &self.magnet,
            PickupKind::Smash => &self.smash,
        }
    }

    pub(crate) fn sound(&self, sound: Sound) -> &Handle<AudioSource> {
        match sound {
            Sound::Dodge => &self.dodge,
            Sound::Hit => &self.hit,
            Sound::Start => &self.start,
            Sound::Near => &self.near,
            Sound::Pickup => &self.pickup,
            Sound::PowerUp => &self.power,
            Sound::ShieldBreak => &self.shield_break,
            Sound::Warning => &self.warning,
            Sound::Shatter => &self.shatter,
        }
    }
}

pub(crate) fn embed_assets(app: &mut App) {
    embedded_asset!(app, "assets/font.ttf");
    embedded_asset!(app, "assets/player.png");
    embedded_asset!(app, "assets/rock0.png");
    embedded_asset!(app, "assets/rock1.png");
    embedded_asset!(app, "assets/rock2.png");
    embedded_asset!(app, "assets/star.png");
    embedded_asset!(app, "assets/shield.png");
    embedded_asset!(app, "assets/slow.png");
    embedded_asset!(app, "assets/magnet.png");
    embedded_asset!(app, "assets/smash.png");
    embedded_asset!(app, "assets/shield_ring.png");
    embedded_asset!(app, "assets/wave.png");
}

pub(crate) fn load_assets(app: &mut App) -> GameAssets {
    let server = app.world().resource::<AssetServer>().clone();
    let mut audio = app.world_mut().resource_mut::<Assets<AudioSource>>();
    GameAssets {
        font: server.load("embedded://asteroid_rush/assets/font.ttf"),
        player: server.load("embedded://asteroid_rush/assets/player.png"),
        rocks: [
            server.load("embedded://asteroid_rush/assets/rock0.png"),
            server.load("embedded://asteroid_rush/assets/rock1.png"),
            server.load("embedded://asteroid_rush/assets/rock2.png"),
        ],
        star: server.load("embedded://asteroid_rush/assets/star.png"),
        shield: server.load("embedded://asteroid_rush/assets/shield.png"),
        slow: server.load("embedded://asteroid_rush/assets/slow.png"),
        magnet: server.load("embedded://asteroid_rush/assets/magnet.png"),
        smash: server.load("embedded://asteroid_rush/assets/smash.png"),
        ring: server.load("embedded://asteroid_rush/assets/shield_ring.png"),
        wave: server.load("embedded://asteroid_rush/assets/wave.png"),
        dodge: audio.add(make_sfx(700.0, 1100.0, 0.07, 0.22, 0.0)),
        hit: audio.add(make_sfx(220.0, 40.0, 0.6, 0.6, 0.65)),
        start: audio.add(make_sfx(300.0, 900.0, 0.18, 0.3, 0.0)),
        near: audio.add(make_sfx(1100.0, 1700.0, 0.12, 0.22, 0.0)),
        pickup: audio.add(make_sfx(600.0, 1800.0, 0.12, 0.25, 0.0)),
        power: audio.add(make_sfx(400.0, 1300.0, 0.3, 0.3, 0.0)),
        shield_break: audio.add(make_sfx(600.0, 120.0, 0.3, 0.4, 0.4)),
        warning: audio.add(make_sfx(880.0, 880.0, 0.09, 0.2, 0.0)),
        shatter: audio.add(make_sfx(260.0, 50.0, 0.32, 0.5, 0.85)),
        music: audio.add(make_music()),
    }
}
