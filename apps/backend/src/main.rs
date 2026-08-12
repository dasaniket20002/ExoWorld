mod global;
mod movement;
mod statistics;
mod unit;
mod utilities;

use crate::{
    global::{
        resources::{
            config::Config,
            time::{
                fixed_accumulator::FixedUpdateAccumulator, logging_accumulator::LoggingAccumulator,
                time::Time,
            },
        },
        utilities::{runner::Runner, schedules::register_schedules},
    },
    statistics::resources::engine_stats::EngineStats,
};
use bevy_ecs::world::World;
use bevy_tasks::{ComputeTaskPool, TaskPool};

fn main() {
    ComputeTaskPool::get_or_init(TaskPool::default);
    let mut world = World::new();

    println!("[INFO] World initialized");

    world.init_resource::<Config>();
    world.init_resource::<Time>();
    world.init_resource::<FixedUpdateAccumulator>();
    world.init_resource::<LoggingAccumulator>();
    world.init_resource::<EngineStats>();

    {
        let _config = world.resource::<Config>();
    }

    register_schedules(&mut world);

    println!("[INFO] World resources and schedules inserted");

    Runner::new(world).run();
}
