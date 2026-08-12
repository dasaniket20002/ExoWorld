use crate::{
    global::resources::{config::Config, time::time::Time},
    statistics::resources::engine_stats::EngineStats,
};
use bevy_ecs::system::{Res, ResMut};

pub fn accumulate_frame_stats(
    time: Res<Time>,
    mut stats: ResMut<EngineStats>,
    config: Res<Config>,
) {
    stats.push_frame_delta(time.delta(), config.frame_stats_window_samples);
}
