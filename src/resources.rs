use bevy::prelude::*;

#[derive(Resource)]
pub(crate) struct Game {
    pub(crate) score: u32,
    pub(crate) elapsed: f32,
    pub(crate) best: u32,
    pub(crate) new_record: bool,
    pub(crate) spawn: Timer,
    pub(crate) trail: f32,
    pub(crate) ship_pos: Vec2,
}

impl Game {
    pub(crate) fn new(best: u32) -> Self {
        Self {
            score: 0,
            elapsed: 0.0,
            best,
            new_record: false,
            spawn: Timer::from_seconds(0.8, TimerMode::Repeating),
            trail: 0.0,
            ship_pos: Vec2::ZERO,
        }
    }
}

#[derive(Resource)]
pub(crate) struct Arena {
    pub(crate) half_h: f32,
}

#[derive(Resource)]
pub(crate) struct Shake(pub(crate) f32);

#[derive(Resource)]
pub(crate) struct ReplayDelay(pub(crate) Timer);

#[derive(Resource, Default)]
pub(crate) struct HitStop(pub(crate) Option<Timer>);

#[derive(Resource, Default)]
pub(crate) struct PowerUps {
    pub(crate) shield: u32,
    pub(crate) slow: f32,
    pub(crate) magnet: f32,
    pub(crate) smash: f32,
    pub(crate) invuln: f32,
    pub(crate) combo: u32,
    pub(crate) combo_timer: f32,
    pub(crate) next_pickup: f32,
    pub(crate) time_scale: f32,
}

impl PowerUps {
    pub(crate) fn multiplier(&self, max: u32) -> u32 {
        (1 + self.combo).min(max.max(1))
    }
}

#[derive(Resource, Default)]
pub(crate) struct Paused(pub(crate) bool);

#[derive(Resource, Default)]
pub(crate) struct ReopenSettings(pub(crate) bool);

#[derive(Resource)]
pub(crate) struct Rng(u32);

impl Rng {
    pub(crate) fn new() -> Self {
        Self(987654321)
    }

    pub(crate) fn rand(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    pub(crate) fn range(&mut self, low: f32, high: f32) -> f32 {
        low + self.rand() * (high - low)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_multiplier_is_capped() {
        let mut power = PowerUps::default();
        assert_eq!(power.multiplier(5), 1);
        power.combo = 3;
        assert_eq!(power.multiplier(5), 4);
        power.combo = 99;
        assert_eq!(power.multiplier(5), 5);
        assert_eq!(power.multiplier(0), 1);
    }
}
