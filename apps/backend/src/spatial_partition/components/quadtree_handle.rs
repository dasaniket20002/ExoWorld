use bevy_ecs::{component::Component, entity::Entity};
use quadtree::QuadtreeElementLocation;

#[derive(Component)]
pub struct QuadtreeHandle(pub QuadtreeElementLocation<Entity>);
