use bevy_ecs::resource::Resource;
use std::{collections::VecDeque, time::Duration};

#[derive(Resource)]
pub struct EngineStats {
    pub frame_delta_history: VecDeque<Duration>,
    pub tick_delta_history: VecDeque<Duration>,

    pub measured_tps: f32,
    pub avg_frame_delta_last_window: Duration,
    pub avg_tick_delta_last_window: Duration,
    pub avg_fps_last_window: f32,
}

impl Default for EngineStats {
    fn default() -> Self {
        Self {
            frame_delta_history: VecDeque::new(),
            tick_delta_history: VecDeque::new(),
            measured_tps: 0.0,
            avg_frame_delta_last_window: Duration::ZERO,
            avg_tick_delta_last_window: Duration::ZERO,
            avg_fps_last_window: 0.0,
        }
    }
}

impl EngineStats {
    pub fn push_frame_delta(&mut self, dt: Duration, max_frame_samples: usize) {
        if self.frame_delta_history.len() >= max_frame_samples {
            self.frame_delta_history.pop_front();
        }
        self.frame_delta_history.push_back(dt);
    }

    pub fn push_tick_delta(&mut self, dt: Duration, max_tick_samples: usize) {
        if self.tick_delta_history.len() >= max_tick_samples {
            self.tick_delta_history.pop_front();
        }
        self.tick_delta_history.push_back(dt);
    }

    pub fn avg_frame_delta(&self) -> Duration {
        if self.frame_delta_history.is_empty() {
            Duration::ZERO
        } else {
            self.frame_delta_history
                .iter()
                .sum::<Duration>()
                .div_f32(self.frame_delta_history.len() as f32)
        }
    }

    pub fn avg_tick_delta(&self) -> Duration {
        if self.tick_delta_history.is_empty() {
            Duration::ZERO
        } else {
            self.tick_delta_history
                .iter()
                .sum::<Duration>()
                .div_f32(self.tick_delta_history.len() as f32)
        }
    }
}
