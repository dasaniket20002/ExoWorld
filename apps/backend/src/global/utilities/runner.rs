use crate::{
    global::{
        resources::{
            config::Config,
            time::{
                fixed_accumulator::FixedUpdateAccumulator, logging_accumulator::LoggingAccumulator,
                time::Time,
            },
        },
        utilities::schedules::{FixedUpdate, Logging, Startup, Update},
    },
    statistics::resources::engine_stats::EngineStats,
};
use bevy_ecs::world::World;
use std::time::Instant;

pub struct Runner {
    world: World,
}

impl Runner {
    pub fn new(world: World) -> Self {
        Self { world }
    }

    pub fn run(&mut self) {
        self.world.run_schedule(Startup);

        let mut last_frame = Instant::now();
        let mut last_tick_instant = Instant::now();

        loop {
            let (
                fixed_update_interval,
                logging_interval,
                max_fixed_updates_per_frame,
                max_tick_samples,
            ) = {
                let cfg = self.world.resource::<Config>();
                (
                    cfg.fixed_update_interval(),
                    cfg.logging_interval,
                    cfg.max_fixed_updates_per_frame,
                    cfg.tick_stats_window_samples,
                )
            };

            let now = Instant::now();
            let delta = now.duration_since(last_frame).as_secs_f32();
            last_frame = now;

            {
                let mut time = self.world.resource_mut::<Time>();
                time.frame_start = now;
                time.set_update_delta(delta);
            }

            self.world.run_schedule(Update);

            {
                let mut acc = self.world.resource_mut::<FixedUpdateAccumulator>();
                acc.remainder += delta;
            }

            {
                let mut time = self.world.resource_mut::<Time>();
                time._running_fixed_update = true;
                time.set_fixed_update_delta(fixed_update_interval);
            }

            let mut ticks_this_frame = 0;
            while self.world.resource::<FixedUpdateAccumulator>().remainder >= fixed_update_interval
                && ticks_this_frame <= max_fixed_updates_per_frame
            {
                self.world
                    .resource_mut::<FixedUpdateAccumulator>()
                    .remainder -= fixed_update_interval;

                self.world.run_schedule(FixedUpdate);

                // --- rolling tick timing ---
                let tick_now = Instant::now();
                let tick_dt = tick_now.duration_since(last_tick_instant).as_secs_f32();
                last_tick_instant = tick_now;

                self.world
                    .resource_mut::<EngineStats>()
                    .push_tick_delta(tick_dt, max_tick_samples);
                // ---------------------------

                ticks_this_frame += 1;
            }

            {
                let mut time = self.world.resource_mut::<Time>();
                time._running_fixed_update = false;
            }

            {
                let mut log_acc = self.world.resource_mut::<LoggingAccumulator>();
                log_acc.remainder += delta;
            }

            if self.world.resource::<LoggingAccumulator>().remainder >= logging_interval {
                self.world.resource_mut::<LoggingAccumulator>().remainder -= logging_interval;
                self.world.run_schedule(Logging);
            }
        }
    }
}
