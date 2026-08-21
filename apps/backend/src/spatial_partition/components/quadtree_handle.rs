use crate::spatial_partition::utilities::quadtree::QuadtreeElementLocation;
use bevy_ecs::{component::Component, entity::Entity};

#[derive(Component)]
pub struct QuadtreeHandle(pub QuadtreeElementLocation<Entity>);
