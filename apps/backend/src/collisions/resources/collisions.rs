use bevy_ecs::{entity::Entity, resource::Resource};
use bevy_math::Vec2;
use dashmap::DashMap;

pub struct CollisionData {
    pub entity: Entity,
    pub penetration: f32,
    pub normal: Vec2,
}

#[derive(Resource, Default)]
pub struct Collisions(pub DashMap<Entity, Vec<CollisionData>>);
