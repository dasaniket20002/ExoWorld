mod collision;
mod global;
mod physics;
mod spatial_partition;
mod statistics;
mod unit;

use crate::{
    collision::resources::collisions::Collisions,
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
    spatial_partition::resource::{quadtree::Quadtree, quadtree_resource::QuadtreeResource},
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
        let min_quad_size = config.radius_range.1 * 2.0;

        let quadtree_resource = QuadtreeResource {
            tree: Quadtree::new(
                /* leaf_capacity */ 16,
                /* thread_capacity */ 2048,
                min_quad_size,
            ),
            particles: Vec::new(),
        };

        world.insert_resource::<QuadtreeResource>(quadtree_resource);
    }

    register_schedules(&mut world);

    println!("[INFO] World resources and schedules inserted");

    Runner::new(world).run();
}
