use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Player {
    pub(crate) target_x: f32,
    pub(crate) vx: f32,
    pub(crate) intro: f32,
    pub(crate) lift: f32,
}

#[derive(Component)]
pub(crate) struct Rock {
    pub(crate) radius: f32,
    pub(crate) speed: f32,
    pub(crate) spin: f32,
    pub(crate) min_dist: f32,
    pub(crate) passed: bool,
}

#[derive(Component)]
pub(crate) struct Hit;

#[derive(Component)]
pub(crate) struct Fragment {
    pub(crate) vel: Vec2,
    pub(crate) spin: f32,
    pub(crate) life: f32,
    pub(crate) max: f32,
}

#[derive(Component)]
pub(crate) struct CountUp {
    pub(crate) target: u32,
    pub(crate) prefix: String,
    pub(crate) t: f32,
}

#[derive(Component, Default)]
pub(crate) struct NewBestEmitter {
    pub(crate) t: f32,
    pub(crate) acc: f32,
}

#[derive(Component)]
pub(crate) struct UiSpark {
    pub(crate) pos: Vec2,
    pub(crate) vel: Vec2,
    pub(crate) life: f32,
    pub(crate) max: f32,
}

#[derive(Component)]
pub(crate) struct Star {
    pub(crate) speed: f32,
}

#[derive(Component)]
pub(crate) struct Particle {
    pub(crate) vel: Vec2,
    pub(crate) life: f32,
    pub(crate) max: f32,
}

#[derive(Component)]
pub(crate) struct ScoreText;

#[derive(Component)]
pub(crate) struct BestText;

#[derive(Component, Default)]
pub(crate) struct ScorePop {
    pub(crate) t: f32,
    pub(crate) last: u32,
}

#[derive(Component)]
pub(crate) struct SlideIn(pub(crate) Timer);

#[derive(Component)]
pub(crate) struct Blink;

#[derive(Component)]
pub(crate) struct MenuShip;

#[derive(Component)]
pub(crate) struct MenuDrift {
    pub(crate) speed: f32,
    pub(crate) spin: f32,
}

#[derive(Component)]
pub(crate) struct Pulse {
    pub(crate) speed: f32,
    pub(crate) amount: f32,
}

#[derive(Component)]
pub(crate) struct SettingsButton;

#[derive(Component)]
pub(crate) struct SettingsClose;

#[derive(Component)]
pub(crate) struct SettingsOverlay;

#[derive(Component)]
pub(crate) struct LanguageButton;

#[derive(Component)]
pub(crate) struct GuideButton;

#[derive(Component)]
pub(crate) struct GuideClose;

#[derive(Component)]
pub(crate) struct GuideOverlay;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PickupKind {
    Star,
    Shield,
    Slow,
    Magnet,
    Smash,
}

#[derive(Component)]
pub(crate) struct Pickup {
    pub(crate) kind: PickupKind,
}

#[derive(Component)]
pub(crate) struct ShieldRing;

#[derive(Component)]
pub(crate) struct Wave {
    pub(crate) life: f32,
    pub(crate) max: f32,
    pub(crate) from: f32,
    pub(crate) to: f32,
    pub(crate) alpha: f32,
}

#[derive(Component)]
pub(crate) struct Popup {
    pub(crate) life: f32,
    pub(crate) max: f32,
}

#[derive(Component)]
pub(crate) struct ComboText;

#[derive(Component)]
pub(crate) struct EffectIcon(pub(crate) PickupKind);

#[derive(Component)]
pub(crate) struct EffectBar(pub(crate) PickupKind);

#[derive(Component)]
pub(crate) struct EffectImage(pub(crate) PickupKind);

#[derive(Component)]
pub(crate) struct ShieldCount;

#[derive(Component)]
pub(crate) struct MusicTrack;

#[derive(Component)]
pub(crate) struct PauseButton;

#[derive(Component)]
pub(crate) struct ResumeButton;

#[derive(Component)]
pub(crate) struct PauseOverlay;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Toggle {
    Sfx,
    Music,
    Vibration,
}

#[derive(Component)]
pub(crate) struct ToggleButton(pub(crate) Toggle);

#[derive(Component)]
pub(crate) struct ToggleLabel(pub(crate) Toggle);

#[derive(Component)]
pub(crate) struct UiButton {
    pub(crate) base: Color,
}

#[derive(Component)]
pub(crate) struct PlayButton;

#[derive(Component)]
pub(crate) struct ModeArrow(pub(crate) i8);

#[derive(Component)]
pub(crate) struct ModeLabel;

#[derive(Component)]
pub(crate) struct ExitButton;
