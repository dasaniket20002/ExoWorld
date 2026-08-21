use bevy_ecs::system::{Query, ResMut};

use crate::{
    global::utilities::aabb::AABB,
    movement::components::position::Position,
    spatial_partition::{
        components::quadtree_handle::QuadtreeHandle, resource::quadtree_resource::QuadtreeResource,
    },
    unit::components::radius::Radius,
};

pub fn update_quadtree(
    mut quadtree: ResMut<QuadtreeResource>,
    mut query: Query<(&Position, &Radius, &mut QuadtreeHandle)>,
) {
    for (position, radius, mut handle) in &mut query {
        if !position.is_changed() {
            continue;
        }
        let bounds = AABB::from_center_half_size((position.0, position.1), radius.0);
        quadtree.relocate(&mut handle.0, bounds);
    }
}
