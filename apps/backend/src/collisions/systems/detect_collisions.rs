use std::sync::Arc;
use std::time::Instant;

use bevy_ecs::entity::Entity;
use bevy_ecs::system::{Query, Res, ResMut};
use bevy_math::Vec2;
use bevy_tasks::ComputeTaskPool;
use parking_lot::RwLock;

use crate::collisions::resources::collisions::Collisions;
use crate::collisions::utilities::CollisionData;
use crate::spatial_partition::utilities::uniform_grid::UniformGrid;
use crate::{
    global::{resources::config::Config, utilities::fast_inv_sqrt},
    physics::components::position::Position,
    unit::components::radius::Radius,
};

pub fn detect_collisions(
    query: Query<(Entity, &Position, &Radius)>,
    config: Res<Config>,
    mut collisions: ResMut<Collisions>,
) {
    let start = Instant::now();

    // 1. SoA snapshot: one sequential pass, contiguous table access.
    let n = query.iter().len();
    let mut entities = Vec::with_capacity(n);
    let mut positions = Vec::with_capacity(n);
    let mut radii = Vec::with_capacity(n);

    for (entity, position, radius) in query.iter() {
        entities.push(entity);
        positions.push(*position.value());
        radii.push(*radius.value());
    }

    // 2. Uniform grid, O(n) counting sort, no locks/pointers.
    let cell_size = config.radius_range.1 * 2.0;
    let world_half_size = config.world_size as f32 / 2.0;
    let grid = Arc::new(RwLock::new(UniformGrid::build(
        &positions,
        cell_size,
        world_half_size,
    )));

    println!("snapshot + grid: {:?}", start.elapsed());
    let start = Instant::now();

    let positions = Arc::new(RwLock::new(positions));
    let radii = Arc::new(RwLock::new(radii));

    // 3. Parallel broad + narrow phase over flat arrays (no ECS access at all).
    let pool = ComputeTaskPool::get();

    let thread_count = pool.thread_num().max(1);
    let chunk_size = (n + thread_count - 1) / thread_count;

    let partial_pairs: Vec<Vec<(u32, u32, CollisionData)>> = pool.scope(|scope| {
        for start in (0..n).step_by(chunk_size.max(1)) {
            let end = (start + chunk_size).min(n);

            let positions = Arc::clone(&positions);
            let radii = Arc::clone(&radii);

            let grid = Arc::clone(&grid);

            scope.spawn(async move {
                let mut local_pairs = Vec::new();

                for i in start..end {
                    let pos_i = *positions.read().get(i).unwrap();
                    let radius_i = *radii.read().get(i).unwrap();

                    grid.read().for_each_neighbor(pos_i, |j| {
                        let j = j as usize;

                        // Only process each pair once.
                        if j <= i {
                            return;
                        }

                        let delta = positions.read().get(j).unwrap() - pos_i;
                        let distance_sq = delta.length_squared();
                        let radius_sum = radius_i + radii.read().get(j).unwrap();

                        if distance_sq > radius_sum * radius_sum {
                            return;
                        }

                        let (normal, penetration) = if distance_sq > f32::EPSILON {
                            let inv_distance = fast_inv_sqrt(distance_sq);

                            (delta * inv_distance, radius_sum - 1.0 / inv_distance)
                        } else {
                            (Vec2::X, radius_sum)
                        };

                        local_pairs.push((
                            i as u32,
                            j as u32,
                            CollisionData {
                                normal,
                                penetration,
                            },
                        ));
                    });
                }

                local_pairs
            });
        }
    });

    // let mut local_pairs = Parallel::<Vec<(u32, u32, CollisionData)>>::default();
    // (0..n).into_par_iter().for_each_init(
    //     || local_pairs.borrow_local_mut(),
    //     |local, i| {
    //         let pos_i = positions[i];
    //         let radius_i = radii[i];

    //         grid.for_each_neighbor(pos_i, |j| {
    //             let j = j as usize;
    //             if j <= i {
    //                 return;
    //             }

    //             let delta = positions[j] - pos_i;
    //             let distance_sq = delta.length_squared();
    //             let radius_sum = radius_i + radii[j];

    //             if distance_sq > radius_sum * radius_sum {
    //                 return;
    //             }

    //             let (normal, penetration) = if distance_sq > f32::EPSILON {
    //                 let inv_distance = fast_inv_sqrt(distance_sq);
    //                 (delta * inv_distance, radius_sum - 1.0 / inv_distance)
    //             } else {
    //                 (Vec2::X, radius_sum)
    //             };

    //             local.push((
    //                 i as u32,
    //                 j as u32,
    //                 CollisionData {
    //                     normal,
    //                     penetration,
    //                 },
    //             ));
    //         });
    //     },
    // );

    println!("broad+narrow: {:?}", start.elapsed());
    let start = Instant::now();

    // 4. Flatten thread buffers: pure memcpy, zero hashing.
    let mut pairs = Vec::new();
    for p in partial_pairs {
        pairs.extend(p);
    }

    println!("flatten: {:?}", start.elapsed());

    // 5. CSR rebuild: array writes only, no hashmap anywhere.
    collisions.rebuild(entities, pairs);

    println!("total: {:?}", start.elapsed());
}
