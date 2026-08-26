use crate::{
    physics::components::position::Position,
    spatial_partition::{
        components::quadtree_handle::QuadtreeHandle, resource::quadtree_resource::QuadtreeResource,
    },
};
use bevy_ecs::system::{Query, Res};
use std::time::Instant;

pub fn update_quadtree(
    quadtree: Res<QuadtreeResource>,
    mut query: Query<(&Position, &mut QuadtreeHandle)>,
) {
    let start = Instant::now();
    query.par_iter_mut().for_each(|(position, mut handle)| {
        if !position.is_changed() {
            return;
        }
        let bounds = handle.bounds;
        quadtree.relocate(&mut handle.location, bounds);
    });

    println!(
        "relocate elapsed: {:.2} ms",
        start.elapsed().as_secs_f32() * 1000.0
    );
}
