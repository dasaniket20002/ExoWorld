use std::time::Duration;

use bevy_ecs::resource::Resource;
use bevy_math::ops::ceil;

#[derive(Resource)]
pub struct Config {
    sim_speed: f32,
    pub default_tps: u16,

    pub default_fixed_update_interval: Duration,
    pub logging_interval: Duration,

    pub max_fixed_updates_per_frame: u16,
    pub max_entities: u32,

    pub frame_stats_window_samples: usize,
    pub tick_stats_window_samples: usize,

    pub world_size: usize,
    pub radius_range: (f32, f32),

    pub cell_size: usize,
}

impl Default for Config {
    fn default() -> Self {
        let _default_tps = 20;
        let radius_range = (1.00, 2.00);

        let default_fixed_update_interval = Duration::from_secs_f32(1.0 / (_default_tps as f32));

        Self {
            sim_speed: 1.0,
            default_tps: _default_tps,

            default_fixed_update_interval,
            logging_interval: Duration::from_secs(2),

            frame_stats_window_samples: 20,
            tick_stats_window_samples: 10,

            max_fixed_updates_per_frame: 5,
            max_entities: 1_000_000,

            world_size: 100_000,
            radius_range,

            cell_size: ceil(radius_range.1 * 4.0) as usize,
        }
    }
}

impl Config {
    // pub fn update_sim_speed(&mut self, _sim_speed: f32) {
    //     if _sim_speed >= 0.0 {
    //         self.sim_speed = _sim_speed;
    //     } else {
    //         eprintln!("Simulation Speed cannot be negative");
    //     }
    // }

    pub fn expected_tps(&self) -> f32 {
        self.default_tps as f32 * self.sim_speed
    }

    pub fn fixed_update_interval(&self) -> Duration {
        self.default_fixed_update_interval.mul_f32(self.sim_speed)
    }
}
