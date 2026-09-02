use bevy_ecs::entity::Entity;
use parking_lot::RwLock;
use smallvec::{SmallVec, smallvec};

pub struct Cell(RwLock<SmallVec<[Entity; 9]>>);

impl Default for Cell {
    fn default() -> Self {
        Self(RwLock::new(smallvec![]))
    }
}

impl Cell {
    #[inline]
    pub fn insert_entity(&self, entity: Entity) {
        self.0.write().push(entity);
    }

    #[inline]
    pub fn remove_entity(&self, entity: Entity) {
        let mut guard = self.0.write();
        if let Some(pos) = guard.iter().position(|&e| e == entity) {
            guard.swap_remove(pos);
        }
    }

    #[inline]
    pub fn get_entities(&self) -> Vec<Entity> {
        let guard = self.0.read();
        guard.iter().map(|e| e.clone()).collect()
    }
}
