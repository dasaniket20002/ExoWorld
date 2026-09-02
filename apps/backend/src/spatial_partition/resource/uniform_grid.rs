use bevy_ecs::{entity::Entity, resource::Resource};
use dashmap::DashMap;

use crate::spatial_partition::utilities::cell::Cell;

#[derive(Resource)]
pub struct UniformGrid {
    cells: DashMap<usize, Cell>,
    grid_size: usize,
    cell_size: f32,
    half_world_size: f32,
}

impl UniformGrid {
    pub fn init(world_size: usize, cell_size: usize) -> Self {
        let grid_size = world_size / cell_size;

        Self {
            cells: DashMap::default(),
            grid_size,
            cell_size: cell_size as f32,
            half_world_size: world_size as f32 / 2.0,
        }
    }

    #[inline]
    pub fn get_cell_coord(&self, x: f32, y: f32) -> (usize, usize) {
        let cell_x = ((x + self.half_world_size) / self.cell_size) as usize;
        let cell_y = ((y + self.half_world_size) / self.cell_size) as usize;

        (cell_x, cell_y)
    }

    #[inline]
    pub fn encode_position(&self, cell_coord: (usize, usize)) -> usize {
        let index = cell_coord.1 * self.grid_size + cell_coord.0;
        index
    }

    #[inline]
    pub fn insert_entity(&self, cell_idx: usize, entity: Entity) {
        self.cells
            .entry(cell_idx)
            .or_insert_with(Cell::default)
            .insert_entity(entity);
    }

    #[inline]
    pub fn remove_entity(&self, cell_idx: usize, entity: Entity) {
        if let Some(cell) = self.cells.get(&cell_idx) {
            cell.remove_entity(entity);
        }
    }

    pub fn get_neighbouring_entities(&self, x: f32, y: f32) -> Vec<Entity> {
        let (cell_x, cell_y) = self.get_cell_coord(x, y);

        let mut neighbouring_entities = Vec::with_capacity(8 * 9);

        for dx in -1i32..=1 {
            for dy in -1i32..=1 {
                let neighbour_x = cell_x as i32 + dx;
                let neighbour_y = cell_y as i32 + dy;

                // Check grid bounds
                if neighbour_x < 0
                    || neighbour_y < 0
                    || neighbour_x >= self.grid_size as i32
                    || neighbour_y >= self.grid_size as i32
                {
                    continue;
                }

                let cell_idx = self.encode_position((neighbour_x as usize, neighbour_y as usize));

                if let Some(cell) = self.cells.get(&cell_idx) {
                    neighbouring_entities.extend(cell.get_entities());
                }
            }
        }

        neighbouring_entities
    }
}
