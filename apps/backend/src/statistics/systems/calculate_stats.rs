use std::time::Duration;

use crate::statistics::resources::engine_stats::EngineStats;
use bevy_ecs::system::ResMut;

pub fn calculate_stats(mut stats: ResMut<EngineStats>) {
    stats.avg_frame_delta_last_window = stats.avg_frame_delta();

    stats.avg_fps_last_window = if stats.avg_frame_delta_last_window > Duration::ZERO {
        1.0 / stats.avg_frame_delta_last_window.as_secs_f32()
    } else {
        0.0
    };

    stats.avg_tick_delta_last_window = stats.avg_tick_delta();
    stats.measured_tps = if stats.avg_tick_delta_last_window > Duration::ZERO {
        1.0 / stats.avg_tick_delta_last_window.as_secs_f32()
    } else {
        0.0
    };
}
