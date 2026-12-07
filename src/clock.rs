use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::data::Balance;
use crate::resources::{HitStop, Paused};

#[derive(SystemParam)]
pub(crate) struct Clock<'w> {
    hit_stop: ResMut<'w, HitStop>,
    virt: ResMut<'w, Time<Virtual>>,
    real: Res<'w, Time<Real>>,
    paused: ResMut<'w, Paused>,
}

impl Clock<'_> {
    pub(crate) fn reset(&mut self) {
        self.hit_stop.0 = None;
        self.paused.0 = false;
        self.virt.set_relative_speed(1.0);
        self.virt.unpause();
    }

    pub(crate) fn freeze(&mut self, balance: &Balance) {
        self.hit_stop.0 = Some(Timer::from_seconds(
            balance.effects.hit_stop_secs,
            TimerMode::Once,
        ));
        self.virt.set_relative_speed(balance.effects.hit_stop_speed);
    }

    pub(crate) fn is_frozen(&self) -> bool {
        self.hit_stop.0.is_some()
    }

    pub(crate) fn tick_freeze(&mut self) -> bool {
        let Some(timer) = self.hit_stop.0.as_mut() else {
            return false;
        };
        timer.tick(self.real.delta());
        if timer.just_finished() {
            self.virt.set_relative_speed(1.0);
            return true;
        }
        false
    }

    pub(crate) fn is_paused(&self) -> bool {
        self.paused.0
    }

    pub(crate) fn pause(&mut self) {
        self.paused.0 = true;
        self.virt.pause();
    }

    pub(crate) fn resume(&mut self) {
        self.paused.0 = false;
        self.virt.unpause();
    }
}
