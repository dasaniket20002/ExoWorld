use bevy_ecs::{entity::Entity, resource::Resource};
use parking_lot::RwLock;

use crate::{
    physics::components::position::Position, spatial_partition::utilities::cell::Cell,
    unit::components::radius::Radius,
};

#[derive(Resource)]
pub struct UniformGrid {
    cells: Vec<(usize, RwLock<Option<Cell>>)>, // (cell idx, optional locked cell)
    grid_size: usize,
    inv_cell_size: f32,
    half_world_size: f32,
}

impl UniformGrid {
    pub fn init(world_size: usize, cell_size: usize) -> Self {
        let grid_size = world_size / cell_size;
        let total_cells = grid_size * grid_size;

        let cells = (0..total_cells)
            .map(|idx| (idx, RwLock::new(Option::None)))
            .collect::<Vec<_>>();

        Self {
            cells,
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
    pub fn get_cell(&self, cell_idx: usize) -> &RwLock<Option<Cell>> {
        &self.cells[cell_idx].1
    }

    #[inline]
    pub fn get_cells(&self) -> &Vec<(usize, RwLock<Option<Cell>>)> {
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
        assert_eq!(cell_idx, self.cells[cell_idx].0);

        self.cells[cell_idx]
            .1
            .write()
            .as_mut()
            .get_or_insert(&mut Cell::default())
            .push(
                entity,
                (position.value().x, position.value().y),
                *radius.value(),
            );
    }

    pub fn remove_entity(&self, cell_idx: usize, entity: Entity) {
        let mut write_lock = self.cells[cell_idx].1.write();
        if let Some(cell) = write_lock.as_mut() {
            cell.remove_entity(entity);
            if cell.len() <= 0 {
                *write_lock = Option::None;
            }
        }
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
