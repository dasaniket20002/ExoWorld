use bevy_ecs::{component::Component, entity::Entity};
use quadtree::{AABB, QuadtreeElementLocation};

#[derive(Component)]
pub struct QuadtreeHandle {
    pub location: QuadtreeElementLocation<Entity>,
    pub bounds: AABB,
}
