use bevy_ecs::{entity::Entity, resource::Resource};
use bevy_math::Vec2;

#[derive(Clone, Copy, Debug)]
pub struct CollisionPair {
    pub entity_a: Entity,
    pub entity_b: Entity,
    pub penetration: f32,
    pub normal: Vec2, // Normal points from A to B
}

#[derive(Resource, Default)]
pub struct Collisions(pub Vec<CollisionPair>);
