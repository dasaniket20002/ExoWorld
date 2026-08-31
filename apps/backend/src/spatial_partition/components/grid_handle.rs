use std::sync::atomic::AtomicUsize;

use bevy_ecs::component::Component;

#[derive(Component)]
pub struct GridHandle {
    pub cell_idx: AtomicUsize,
}
