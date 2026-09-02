use std::{sync::atomic::Ordering, time::Instant};

use bevy_ecs::{
    entity::Entity,
    system::{Query, Res},
};

use crate::{
    physics::components::position::Position,
    spatial_partition::{components::grid_handle::GridHandle, resource::uniform_grid::UniformGrid},
    unit::components::radius::Radius,
};

pub fn relocate_entities(
    query: Query<(Entity, &Position, &Radius, &GridHandle)>,
    uniform_grid: Res<UniformGrid>,
) {
    let start = Instant::now();

    query
        .par_iter()
        .for_each(|(entity, position, radius, handle)| {
            if !position.is_changed() {
                return;
            }

            let old = handle.cell_idx.load(Ordering::Relaxed);
            let new = uniform_grid.get_cell_index(position.value().x, position.value().y);

            if old == new {
                return;
            }

            // 1. Insert into new cell (DashMap handles concurrency internally)
            uniform_grid.insert_entity(new, entity, position, radius);

            // 2. Remove from old cell if it was valid
            if old != usize::MAX {
                uniform_grid.remove_entity(old, entity);
            }

            handle.cell_idx.store(new, Ordering::Relaxed);
        });

    println!("relocate elapsed: {:?}", start.elapsed());
}
