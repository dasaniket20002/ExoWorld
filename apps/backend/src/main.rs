mod collisions;
mod global;
mod physics;
mod spatial_partition;
mod statistics;
mod unit;

use crate::{
    collisions::resources::collisions::Collisions,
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
    spatial_partition::resource::uniform_grid::UniformGrid,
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
    world.init_resource::<Collisions>();

    {
        let config = world.resource::<Config>();
        let uniform_grid = UniformGrid::init(config.world_size, config.cell_size);
        world.insert_resource(uniform_grid);
    }

    register_schedules(&mut world);

    println!("[INFO] World resources and schedules inserted");

    Runner::new(world).run();
}
