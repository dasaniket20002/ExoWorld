use bevy_ecs::resource::Resource;

#[derive(Resource)]
pub struct Config {
    sim_speed: f32,
    pub default_tps: u16,

    pub default_fixed_update_interval: f32,
    pub logging_interval: f32,

    pub max_fixed_updates_per_frame: u16,
    pub max_entities: u32,

    pub frame_stats_window_samples: usize,
    pub tick_stats_window_samples: usize,

    pub world_size: usize,
    pub radius_range: (f32, f32),

    pub collision_restitution: f32, // 0.0 = inelastic, 1.0 = perfectly elastic
    pub collision_bias: f32,        // strength of overlap-correction spring, e.g. 20.0
}

impl Default for Config {
    fn default() -> Self {
        let _default_tps = 20;

        Self {
            sim_speed: 1.0,
            default_tps: _default_tps,

            default_fixed_update_interval: 1.0 / (_default_tps as f32),
            logging_interval: 2.0,

            frame_stats_window_samples: 120,
            tick_stats_window_samples: 60,

            max_fixed_updates_per_frame: 5,
            max_entities: 1_000_000,

            world_size: 100_000,
            radius_range: (1.00, 1.50),

            collision_restitution: 1.0,
            collision_bias: 10.0,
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

    pub fn fixed_update_interval(&self) -> f32 {
        self.default_fixed_update_interval * self.sim_speed
    }
}
