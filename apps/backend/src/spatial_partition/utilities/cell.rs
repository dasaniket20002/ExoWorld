use bevy_ecs::entity::Entity;

#[derive(Clone)]
pub struct Cell {
    entities: Vec<Entity>,
    pos_x: Vec<f32>,
    pos_y: Vec<f32>,
    radii: Vec<f32>,
    len: usize,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            entities: Vec::with_capacity(16),
            pos_x: Vec::with_capacity(16),
            pos_y: Vec::with_capacity(16),
            radii: Vec::with_capacity(16),
            len: 0,
        }
    }
}

impl Cell {
    #[inline]
    pub fn push(&mut self, entity: Entity, pos: (f32, f32), rad: f32) {
        self.entities.push(entity);
        self.pos_x.push(pos.0);
        self.pos_y.push(pos.1);
        self.radii.push(rad);
        self.len += 1;
    }

    #[inline]
    pub fn remove_entity(&mut self, entity: Entity) {
        if let Some(pos) = self.entities[..self.len].iter().position(|&e| e == entity) {
            self.entities.swap_remove(pos);
            self.pos_x.swap_remove(pos);
            self.pos_y.swap_remove(pos);
            self.radii.swap_remove(pos);
            self.len -= 1;
        }
    }

    #[inline]
    pub fn as_soa(&self) -> (&[Entity], &[f32], &[f32], &[f32]) {
        (
            &self.entities[..self.len],
            &self.pos_x[..self.len],
            &self.pos_y[..self.len],
            &self.radii[..self.len],
        )
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.len
    }
}
