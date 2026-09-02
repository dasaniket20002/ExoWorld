use std::{sync::atomic::Ordering, time::Instant};

use bevy_ecs::{
    entity::Entity,
    system::{Query, Res},
};

use crate::{
    physics::components::position::Position,
    spatial_partition::{components::grid_handle::GridHandle, resource::uniform_grid::UniformGrid},
};

pub fn relocate_entities(
    query: Query<(Entity, &Position, &GridHandle)>,
    uniform_grid: Res<UniformGrid>,
) {
    let start = Instant::now();

    query.par_iter().for_each(|(entity, position, handle)| {
        if !position.is_changed() {
            return;
        }

        let old = handle.cell_idx.load(Ordering::Relaxed);
        let new = uniform_grid
            .encode_position(uniform_grid.get_cell_coord(position.value().x, position.value().y));
        if old == new {
            return;
        }

        uniform_grid.remove_entity(old, entity);
        uniform_grid.insert_entity(new, entity);
        handle.cell_idx.store(new, Ordering::Relaxed);
    });

    println!("relocate elapsed: {:?}", start.elapsed());
}
