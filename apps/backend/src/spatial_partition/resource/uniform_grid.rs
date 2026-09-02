use bevy_ecs::{entity::Entity, resource::Resource};
use dashmap::DashMap;
use rustc_hash::FxBuildHasher;

use crate::{
    physics::components::position::Position, spatial_partition::utilities::cell::Cell,
    unit::components::radius::Radius,
};

#[derive(Resource)]
pub struct UniformGrid {
    cells: DashMap<usize, Cell, FxBuildHasher>,
    grid_size: usize,
    inv_cell_size: f32,
    half_world_size: f32,
}

impl UniformGrid {
    pub fn init(world_size: usize, cell_size: usize) -> Self {
        let grid_size = world_size / cell_size;

        Self {
            cells: DashMap::with_capacity_and_hasher(100_000, FxBuildHasher::default()),
            grid_size,
            inv_cell_size: 1.0 / cell_size as f32,
            half_world_size: world_size as f32 / 2.0,
        }
    }

    #[inline]
    pub fn get_grid_size(&self) -> usize {
        self.grid_size
    }

    #[inline]
    pub fn get_cells(&self) -> &DashMap<usize, Cell, FxBuildHasher> {
        &self.cells
    }

    #[inline]
    pub fn insert_entity(
        &self,
        cell_idx: usize,
        entity: Entity,
        position: &Position,
        radius: &Radius,
    ) {
        self.cells
            .entry(cell_idx)
            .or_insert_with(Cell::default)
            .push(
                entity,
                (position.value().x, position.value().y),
                *radius.value(),
            );
    }

    pub fn remove_entity(&self, cell_idx: usize, entity: Entity) {
        if let Some(mut cell) = self.cells.get_mut(&cell_idx) {
            cell.remove_entity(entity);
        }
        self.cells.remove_if(&cell_idx, |_, cell| cell.len() == 0);
    }

    #[inline]
    pub fn get_cell_index(&self, x: f32, y: f32) -> usize {
        let cell_x = ((x + self.half_world_size) * self.inv_cell_size) as usize;
        let cell_y = ((y + self.half_world_size) * self.inv_cell_size) as usize;
        let cell_x = cell_x.min(self.grid_size - 1);
        let cell_y = cell_y.min(self.grid_size - 1);
        cell_y * self.grid_size + cell_x
    }
}
