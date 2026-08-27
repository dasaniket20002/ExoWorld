use std::{collections::HashMap, time::Instant};

use crate::{
    collision::{
        resources::collisions::Collisions,
        utilities::collision_pair::{CollisionData, CollisionKey},
    }, global::utilities::fast_inv_sqrt, physics::components::position::Position, spatial_partition::{components::quadtree_handle::QuadtreeHandle, resource::quadtree_resource::QuadtreeResource}, unit::components::radius::Radius,
};
use bevy_ecs::{
    entity::Entity,
    system::{Query, Res, ResMut},
};
use bevy_utils::Parallel;

pub fn detect_collisions(
    quadtree: Res<QuadtreeResource>,
    query: Query<(Entity, &Position, &Radius, &QuadtreeHandle)>,
    mut collisions: ResMut<Collisions>,
) {
    let start = Instant::now();

    let mut par_detected_collisions = Parallel::<HashMap<CollisionKey, CollisionData>>::default();

    query.par_iter().for_each_init(
        || {
            let mut local_map = par_detected_collisions.borrow_local_mut();
            local_map.clear();
            local_map
        },
        |local_map, (entity, position, radius, qt_handle)| {
            let position = *position.value();
            let radius = *radius.value();

            let bounds = qt_handle.bounds;

            for other in quadtree.search(bounds) {
                if other <= entity {
                    continue;
                }

                let Ok((_, other_position, other_radius, _)) = query.get(other) else {
                    continue;
                };

                let delta = *other_position.value() - position;
                let distance_sq = delta.length_squared();
                let radius_sum = radius + *other_radius.value();

                if distance_sq > radius_sum * radius_sum {
                    continue;
                }

                let (normal, penetration) = if distance_sq > f32::EPSILON {
                    let inv_distance = fast_inv_sqrt(distance_sq);
                    (delta * inv_distance, radius_sum - 1.0 / inv_distance)
                } else {
                    (bevy_math::Vec2::X, radius_sum)
                };

                local_map.insert(
                    CollisionKey::new(entity, other),
                    CollisionData {
                        normal,
                        penetration,
                    },
                );
            }
        },
    );

    println!("detect p1 elapsed: {:?}", start.elapsed());

    // Single-threaded merge: linear in edge count, not entity count.
    collisions.replace(par_detected_collisions.drain());

    println!("detect p2 elapsed: {:?}", start.elapsed());
}
