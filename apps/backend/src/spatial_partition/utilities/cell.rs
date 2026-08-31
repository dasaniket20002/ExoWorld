use bevy_ecs::entity::Entity;
use parking_lot::Mutex;
use smallvec::{SmallVec, smallvec};

pub struct Cell(Mutex<SmallVec<[Entity; 9]>>);

impl Default for Cell {
    fn default() -> Self {
        Self(Mutex::new(smallvec![]))
    }
}

impl Cell {
    #[inline]
    pub fn insert_entity(&self, entity: Entity) {
        self.0.lock().push(entity);
    }

    #[inline]
    pub fn remove_entity(&self, entity: Entity) {
        let mut guard = self.0.lock();
        if let Some(pos) = guard.iter().position(|&e| e == entity) {
            guard.swap_remove(pos);
        }
    }
}
