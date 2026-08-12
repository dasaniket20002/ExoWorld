use crate::statistics::resources::engine_stats::EngineStats;
use bevy_ecs::system::ResMut;

pub fn calculate_stats(mut stats: ResMut<EngineStats>) {
    stats.avg_delta_last_window = stats.avg_frame_delta();
    stats.avg_fps_last_window = if stats.avg_delta_last_window > 0.0 {
        1.0 / stats.avg_delta_last_window
    } else {
        0.0
    };

    let avg_tick_dt = stats.avg_tick_delta();
    stats.measured_tps = if avg_tick_dt > 0.0 {
        1.0 / avg_tick_dt
    } else {
        0.0
    };
}
