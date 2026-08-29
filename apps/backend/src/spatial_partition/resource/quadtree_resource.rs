// spatial_partition/resource/quadtree_resource.rs
use bevy_ecs::resource::Resource;

use crate::spatial_partition::{resource::quadtree::Quadtree, utilities::particle::Particle};

#[derive(Resource)]
pub struct QuadtreeResource {
    pub tree: Quadtree,
    pub particles: Vec<Particle>,
}