use crate::{
    physics::components::position::Position,
    spatial_partition::{
        components::quadtree_handle::QuadtreeHandle, resource::quadtree_resource::QuadtreeResource,
    },
    unit::components::radius::Radius,
};
use bevy_ecs::{
    entity::Entity,
    system::{Commands, Query, Res},
};
use quadtree::AABB;

pub fn populate_quadtree(
    mut commands: Commands,
    quadtree: Res<QuadtreeResource>,
    query: Query<(Entity, &Position, &Radius)>,
) {
    // query.par_iter().for_each(|(entity, position, radius)| {
    //     let bounds = AABB::from_center_half_size((position.0, position.1), radius.0);
    //     let location = quadtree.insert(entity, bounds);
    //     par_commands.command_scope(|mut commands| {
    //         commands.entity(entity).insert(QuadtreeHandle(location));
    //     });
    // });

    for (entity, position, radius) in query {
        let bounds =
            AABB::from_center_half_size((position.value().x, position.value().y), *radius.value());
        let location = quadtree.insert(entity, bounds);
        commands.entity(entity).insert(QuadtreeHandle(location));
    }
}
