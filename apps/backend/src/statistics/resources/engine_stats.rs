use bevy_ecs::resource::Resource;
use std::collections::VecDeque;

#[derive(Resource)]
pub struct EngineStats {
    pub frame_delta_history: VecDeque<f32>,
    pub tick_delta_history: VecDeque<f32>,

    pub measured_tps: f32,
    pub avg_delta_last_window: f32,
    pub avg_fps_last_window: f32,
}

impl Default for EngineStats {
    fn default() -> Self {
        Self {
            frame_delta_history: VecDeque::new(),
            tick_delta_history: VecDeque::new(),
            measured_tps: 0.0,
            avg_delta_last_window: 0.0,
            avg_fps_last_window: 0.0,
        }
    }
}

impl EngineStats {
    pub fn push_frame_delta(&mut self, dt: f32, max_frame_samples: usize) {
        if self.frame_delta_history.len() >= max_frame_samples {
            self.frame_delta_history.pop_front();
        }
        self.frame_delta_history.push_back(dt);
    }

    pub fn push_tick_delta(&mut self, dt: f32, max_tick_samples: usize) {
        if self.tick_delta_history.len() >= max_tick_samples {
            self.tick_delta_history.pop_front();
        }
        self.tick_delta_history.push_back(dt);
    }

    pub fn avg_frame_delta(&self) -> f32 {
        if self.frame_delta_history.is_empty() {
            0.0
        } else {
            self.frame_delta_history.iter().sum::<f32>() / self.frame_delta_history.len() as f32
        }
    }

    pub fn avg_tick_delta(&self) -> f32 {
        if self.tick_delta_history.is_empty() {
            0.0
        } else {
            self.tick_delta_history.iter().sum::<f32>() / self.tick_delta_history.len() as f32
        }
    }
}
