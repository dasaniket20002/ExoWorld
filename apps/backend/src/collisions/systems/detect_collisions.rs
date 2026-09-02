use std::time::Instant;

use bevy_ecs::{
    entity::Entity,
    system::{Query, Res},
};
use bevy_math::Vec2;

use crate::{
    collisions::resources::collisions::{CollisionData, Collisions},
    global::utilities::fast_inv_sqrt,
    physics::components::position::Position,
    spatial_partition::resource::uniform_grid::UniformGrid,
    unit::components::radius::Radius,
};

pub fn detect_collisions(
    query: Query<(Entity, &Position, &Radius)>,
    uniform_grid: Res<UniformGrid>,
    collisions: Res<Collisions>,
) {
    let start = Instant::now();

    collisions.0.clear();

    query
        .par_iter()
        .for_each(|(self_entity, self_pos, self_radius)| {
            let neighbours =
                uniform_grid.get_neighbouring_entities(self_pos.value().x, self_pos.value().y);

            for other_entity in &neighbours {
                if self_entity == *other_entity {
                    continue;
                }

                let (_, other_pos, other_radius) = query.get(*other_entity).unwrap();

                let dist_sq = Vec2::distance_squared(*self_pos.value(), *other_pos.value());
                let radius_sum = self_radius.value() + other_radius.value();

                if dist_sq > radius_sum * radius_sum {
                    continue;
                }

                let inv_dist = fast_inv_sqrt(dist_sq);
                let penetration = (radius_sum - 1.0 / inv_dist).abs();
                let normal = self_pos.value() - other_pos.value();

                let collision_data = CollisionData {
                    entity: *other_entity,
                    penetration,
                    normal,
                };

                collisions
                    .0
                    .entry(self_entity)
                    .or_insert(Vec::new())
                    .push(collision_data);
            }
        });

    println!("detect elapsed: {:?}", start.elapsed());
}
