use std::time::Instant;

// spatial_partition/systems/build_quadtree.rs
use crate::{
    physics::components::position::Position,
    spatial_partition::{
        resource::quadtree_resource::QuadtreeResource, utilities::particle::Particle,
    },
    unit::components::radius::Radius,
};
use bevy_ecs::{
    entity::Entity,
    system::{Query, ResMut},
};

pub fn build_quadtree(
    query: Query<(Entity, &Position, &Radius)>,
    mut resource: ResMut<QuadtreeResource>,
) {
    let start = Instant::now();
    let QuadtreeResource { tree, particles } = &mut *resource;

    particles.clear();
    particles.extend(query.iter().map(|(entity, position, radius)| Particle {
        pos: *position.value(),
        radius: *radius.value(),
        entity,
    }));

    tree.build(particles);
    println!("1. quadtree elapsed: {:?}", start.elapsed());
}
