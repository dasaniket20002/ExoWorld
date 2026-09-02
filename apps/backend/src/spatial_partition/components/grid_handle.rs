use std::sync::atomic::AtomicUsize;

use bevy_ecs::component::Component;

#[derive(Component)]
pub struct GridHandle {
    pub cell_idx: AtomicUsize,
}

impl Default for GridHandle {
    fn default() -> Self {
        Self {
            cell_idx: AtomicUsize::new(usize::MAX), // Invalid index initially
        }
    }
}
