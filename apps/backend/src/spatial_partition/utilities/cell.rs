use bevy_ecs::entity::Entity;
use parking_lot::Mutex;
use smallvec::{SmallVec, smallvec};

pub struct Cell {
    entities: Mutex<SmallVec<[Entity; 9]>>,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            entities: Mutex::new(smallvec![]),
        }
    }
}

impl Cell {
    #[inline]
    pub fn insert_entity(&self, entity: Entity) {
        self.entities.lock().push(entity);
    }

    #[inline]
    pub fn remove_entity(&self, entity: Entity) {
        let mut guard = self.entities.lock();
        if let Some(pos) = guard.iter().position(|&e| e == entity) {
            guard.swap_remove(pos);
        }
    }
}
