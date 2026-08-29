use bevy_ecs::entity::Entity;
use bevy_math::Vec2;

/// Lightweight, per-frame snapshot used solely for building/querying the
/// quadtree. Kept separate from ECS components so the tree build can
/// freely reorder (partition) this data in place without touching the
/// ECS storage itself.
#[derive(Clone, Copy)]
pub struct Particle {
    pub pos: Vec2,
    pub radius: f32,
    pub entity: Entity,
}

impl Particle {
    pub const ZEROED: Self = Self {
        pos: Vec2::ZERO,
        radius: 0.0,
        entity: Entity::PLACEHOLDER,
    };
}
