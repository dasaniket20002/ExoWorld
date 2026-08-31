use bevy_ecs::{entity::Entity, resource::Resource};

use crate::spatial_partition::utilities::cell::Cell;

#[derive(Resource)]
pub struct UniformGrid {
    cells: Vec<Cell>,
    world_size: usize,
    grid_size: usize,
    cell_size: usize,
}

impl UniformGrid {
    pub fn init(world_size: usize, cell_size: usize) -> Self {
        let grid_size = world_size / cell_size;
        let cells = (0..grid_size * grid_size)
            .map(|_| Cell::default())
            .collect();

        Self {
            cells,
            world_size,
            grid_size,
            cell_size,
        }
    }

    #[inline]
    pub fn encode_position(&self, x: f32, y: f32) -> usize {
        let cell_x = ((x + self.world_size as f32 / 2.0) / self.cell_size as f32) as usize;
        let cell_y = ((y + self.world_size as f32 / 2.0) / self.cell_size as f32) as usize;

        let index = cell_y * self.grid_size + cell_x;
        index
    }

    #[inline]
    fn cell(&self, cell_idx: usize) -> &Cell {
        &self.cells[cell_idx]
    }

    #[inline]
    pub fn insert_entity(&self, cell_idx: usize, entity: Entity) {
        self.cell(cell_idx).insert_entity(entity);
    }

    #[inline]
    pub fn remove_entity(&self, cell_idx: usize, entity: Entity) {
        self.cell(cell_idx).remove_entity(entity);
    }
}
