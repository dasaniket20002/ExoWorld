use bevy_ecs::resource::Resource;
use std::time::{Duration, Instant};

#[derive(Resource)]
pub struct Time {
    pub frame_start: Instant,
    delta: Duration,
    fixed_delta: Duration,

    pub _running_fixed_update: bool,
}

impl Default for Time {
    fn default() -> Self {
        Self {
            frame_start: Instant::now(),
            delta: Duration::ZERO,
            fixed_delta: Duration::ZERO,

            _running_fixed_update: false,
        }
    }
}

impl Time {
    pub fn set_update_delta(&mut self, delta: Duration) {
        self.delta = delta;
    }

    pub fn set_fixed_update_delta(&mut self, delta: Duration) {
        self.fixed_delta = delta;
    }

    pub fn delta(&self) -> Duration {
        if self._running_fixed_update {
            self.fixed_delta
        } else {
            self.delta
        }
    }

    pub fn delta_f32(&self) -> f32 {
        if self._running_fixed_update {
            self.fixed_delta.as_secs_f32()
        } else {
            self.delta.as_secs_f32()
        }
    }
}
