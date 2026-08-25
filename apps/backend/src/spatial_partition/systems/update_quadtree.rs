use crate::{
    physics::components::position::Position,
    spatial_partition::{
        components::quadtree_handle::QuadtreeHandle, resource::quadtree_resource::QuadtreeResource,
    },
    unit::components::radius::Radius,
};
use bevy_ecs::system::{Query, Res};
use quadtree::AABB;

pub fn update_quadtree(
    quadtree: Res<QuadtreeResource>,
    query: Query<(&Position, &Radius, &mut QuadtreeHandle)>,
) {
    // parallel iterations are very slow with high cpu usages, probably due to read/write locks
    // query
    //     .par_iter_mut()
    //     .for_each(|(position, radius, mut handle)| {
    //         if !position.is_changed() {
    //             return;
    //         }
    //         let bounds = AABB::from_center_half_size((position.0, position.1), radius.0);
    //         quadtree.relocate(&mut handle.0, bounds);
    //     });

    for (position, radius, mut handle) in query {
        if !position.is_changed() {
            return;
        }
        let bounds =
            AABB::from_center_half_size((position.value().x, position.value().y), *radius.value());
        quadtree.relocate(&mut handle.0, bounds);
    }
}
