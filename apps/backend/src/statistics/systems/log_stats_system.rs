use crate::{global::resources::config::Config, statistics::resources::engine_stats::EngineStats};
use bevy_ecs::system::Res;

pub fn log_stats_system(stats: Res<EngineStats>, cfg: Res<Config>) {
    println!(
        "[STATS] \
         tps: {:.2} / {:.2} | \
         avg_frame_dt: {:?} | \
         avg_tick_dt: {:?} | \
         avg_ups: {:.1}",
        stats.measured_tps,
        cfg.expected_tps(),
        stats.avg_frame_delta_last_window,
        stats.avg_tick_delta_last_window,
        stats.avg_fps_last_window,
    );
}
