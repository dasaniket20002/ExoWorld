use crate::{
    global::utilities::aabb::AABB,
    movement::components::position::Position,
    spatial_partition::{
        components::quadtree_handle::QuadtreeHandle, resource::quadtree_resource::QuadtreeResource,
    },
    unit::components::radius::Radius,
};
use bevy_ecs::{
    entity::Entity,
    system::{Commands, Query, ResMut},
};

pub fn populate_quadtree(
    mut commands: Commands,
    mut quadtree: ResMut<QuadtreeResource>,
    query: Query<(Entity, &Position, &Radius)>,
) {
    for (entity, position, radius) in &query {
        let bounds = AABB::from_center_half_size((position.0, position.1), radius.0);
        let location = quadtree.insert(entity, bounds);
        commands.entity(entity).insert(QuadtreeHandle(location));
    }
}
