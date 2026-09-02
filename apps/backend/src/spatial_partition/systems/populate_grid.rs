use std::sync::atomic::AtomicUsize;

use bevy_ecs::{
    entity::Entity,
    system::{ParallelCommands, Query, Res},
};

use crate::{
    physics::components::position::Position,
    spatial_partition::{components::grid_handle::GridHandle, resource::uniform_grid::UniformGrid},
};

pub fn populate_grid(
    query: Query<(Entity, &Position)>,
    uniform_grid: Res<UniformGrid>,
    par_commands: ParallelCommands,
) {
    query.par_iter().for_each(|(entity, position)| {
        let cell_morton_index = uniform_grid
            .encode_position(uniform_grid.get_cell_coord(position.value().x, position.value().y));
        uniform_grid.insert_entity(cell_morton_index, entity);

        par_commands.command_scope(|mut comm| {
            let grid_handle = GridHandle {
                cell_idx: AtomicUsize::new(cell_morton_index),
            };
            comm.entity(entity).insert(grid_handle);
        });
    });
}
