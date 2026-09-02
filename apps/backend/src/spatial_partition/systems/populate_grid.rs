use std::sync::atomic::AtomicUsize;

use bevy_ecs::{
    entity::Entity,
    system::{ParallelCommands, Query, Res},
};

use crate::{
    physics::components::position::Position,
    spatial_partition::{components::grid_handle::GridHandle, resource::uniform_grid::UniformGrid},
    unit::components::radius::Radius,
};

pub fn populate_grid(
    query: Query<(Entity, &Position, &Radius)>,
    uniform_grid: Res<UniformGrid>,
    par_commands: ParallelCommands,
) {
    query.par_iter().for_each(|(entity, position, radius)| {
        let cell_idx = uniform_grid.get_cell_index(position.value().x, position.value().y);
        uniform_grid.insert_entity(cell_idx, entity, position, radius);

        par_commands.command_scope(|mut comm| {
            let grid_handle = GridHandle {
                cell_idx: AtomicUsize::new(cell_idx),
            };
            comm.entity(entity).insert(grid_handle);
        });
    });
}
