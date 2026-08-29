use std::time::Instant;

// collision/systems/detect_collisions.rs
use crate::collision::resources::collisions::Collisions;
use crate::spatial_partition::resource::quadtree_resource::QuadtreeResource;
use bevy_ecs::system::{Res, ResMut};

pub fn detect_collisions(resource: Res<QuadtreeResource>, mut collisions: ResMut<Collisions>) {
    let start = Instant::now();
    let pairs = resource.tree.collect_collisions(&resource.particles);

    let entities: Vec<_> = resource.particles.iter().map(|p| p.entity).collect();
    collisions.rebuild(&entities, pairs);
    println!("2. detect elapsed: {:?}", start.elapsed());
}
