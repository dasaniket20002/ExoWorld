use std::time::Instant;

use bevy_ecs::system::{Local, Res, ResMut};
use bevy_math::Vec2;
use bevy_tasks::{ComputeTaskPool, ParallelSlice};
use bevy_utils::Parallel;
use wide::f32x16;

use crate::{
    collisions::resources::collisions::{CollisionPair, Collisions},
    spatial_partition::{resource::uniform_grid::UniformGrid, utilities::cell::Cell},
};

#[inline]
fn broad_phase_16x(
    sx: f32,
    sy: f32,
    sr: f32,
    nx: &[f32],
    ny: &[f32],
    nr: &[f32],
    j: usize,
) -> (u32, f32x16, f32x16, f32x16, f32x16) {
    let sx4 = f32x16::from(sx);
    let sy4 = f32x16::from(sy);
    let sr4 = f32x16::from(sr);

    let nx4 = f32x16::from(&nx[j..j + 16]);
    let ny4 = f32x16::from(&ny[j..j + 16]);
    let nr4 = f32x16::from(&nr[j..j + 16]);

    let dx = sx4 - nx4;
    let dy = sy4 - ny4;
    let dist_sq = dx * dx + dy * dy;
    let r_sum = sr4 + nr4;
    let r_sum_sq = r_sum * r_sum;

    let mask = dist_sq.simd_lt(r_sum_sq).to_bitmask();

    (mask, dist_sq, r_sum, dx, dy)
}

#[inline]
fn check_cells_external(c_self: &Cell, c_neigh: &Cell, results: &mut Vec<CollisionPair>) {
    let (se, sx, sy, sr) = c_self.as_soa();
    let (ne, nx, ny, nr) = c_neigh.as_soa();
    let self_len = se.len();
    let neigh_len = ne.len();

    for i in 0..self_len {
        let sxi = sx[i];
        let syi = sy[i];
        let sri = sr[i];
        let sei = se[i];
        let mut j = 0;

        // SIMD batch
        while j + 16 <= neigh_len {
            let (mask, dist_sq, r_sum, dx, dy) = broad_phase_16x(sxi, syi, sri, nx, ny, nr, j);
            let dist_sq = dist_sq.as_array();
            let r_sum = r_sum.as_array();
            let dx = dx.as_array();
            let dy = dy.as_array();

            let mut bits = mask;
            while bits != 0 {
                let k = bits.trailing_zeros() as usize;
                bits &= bits - 1;

                let idx = j + k;
                let dxk = dx[k];
                let dyk = dy[k];
                let dist_sq_k = dist_sq[k];
                let r_sum_k = r_sum[k];

                let dist = dist_sq_k.sqrt();
                let pen = r_sum_k - dist;

                let (nx_out, ny_out) = if dist_sq_k > f32::EPSILON {
                    let inv_dist = 1.0 / dist;
                    (dxk * inv_dist, dyk * inv_dist)
                } else {
                    (1.0, 0.0) // arbitrary axis for coincident centers
                };

                results.push(CollisionPair {
                    entity_a: sei,
                    entity_b: ne[idx],
                    penetration: pen,
                    normal: Vec2::new(nx_out, ny_out),
                });
            }
            j += 16;
        }

        // Scalar remainder
        while j < neigh_len {
            let dxi = sxi - nx[j];
            let dyi = syi - ny[j];
            let dist_sq = dxi * dxi + dyi * dyi;
            let r_sum = sri + nr[j];

            if dist_sq < r_sum * r_sum {
                let dist = dist_sq.sqrt();
                let pen = r_sum - dist;

                let (nx_out, ny_out) = if dist_sq > f32::EPSILON {
                    let inv_dist = 1.0 / dist;
                    (dxi * inv_dist, dyi * inv_dist)
                } else {
                    (1.0, 0.0) // arbitrary axis for coincident centers
                };

                results.push(CollisionPair {
                    entity_a: sei,
                    entity_b: ne[j],
                    penetration: pen,
                    normal: Vec2::new(nx_out, ny_out),
                });
            }
            j += 1;
        }
    }
}

// Internal check (i < j) to deduplicate entities within the exact same cell
#[inline]
fn check_cell_internal(c_self: &Cell, results: &mut Vec<CollisionPair>) {
    let (se, sx, sy, sr) = c_self.as_soa();
    let self_len = c_self.len();

    for i in 0..self_len {
        let sxi = sx[i];
        let syi = sy[i];
        let sri = sr[i];
        let sei = se[i];

        let mut j = i + 1;

        // SIMD 16-wide batch — same broad_phase_16x, just fed c_self's own arrays
        while j + 16 <= self_len {
            let (mask, dist_sq, r_sum, dx, dy) = broad_phase_16x(sxi, syi, sri, sx, sy, sr, j);
            let dist_sq = dist_sq.as_array();
            let r_sum = r_sum.as_array();
            let dx = dx.as_array();
            let dy = dy.as_array();

            let mut bits = mask;
            while bits != 0 {
                let k = bits.trailing_zeros() as usize;
                bits &= bits - 1;

                let idx = j + k;
                let dist = dist_sq[k].sqrt();
                let pen = r_sum[k] - dist;

                let (nx_out, ny_out) = if dist_sq[k] > f32::EPSILON {
                    let inv_dist = 1.0 / dist;
                    (dx[k] * inv_dist, dy[k] * inv_dist)
                } else {
                    (1.0, 0.0) // arbitrary axis for coincident centers
                };
                results.push(CollisionPair {
                    entity_a: sei,
                    entity_b: se[idx],
                    penetration: pen,
                    normal: Vec2::new(nx_out, ny_out),
                });
            }
            j += 16;
        }

        // Scalar remainder
        while j < self_len {
            let dxi = sxi - sx[j];
            let dyi = syi - sy[j];
            let dist_sq = dxi * dxi + dyi * dyi;
            let r_sum = sri + sr[j];

            if dist_sq < r_sum * r_sum {
                let dist = dist_sq.sqrt();
                let pen = r_sum - dist;

                let (nx_out, ny_out) = if dist_sq > f32::EPSILON {
                    let inv_dist = 1.0 / dist;
                    (dxi * inv_dist, dyi * inv_dist)
                } else {
                    (1.0, 0.0) // arbitrary axis for coincident centers
                };

                results.push(CollisionPair {
                    entity_a: sei,
                    entity_b: se[j],
                    penetration: pen,
                    normal: Vec2::new(nx_out, ny_out),
                });
            }
            j += 1;
        }
    }
}

#[inline]
fn process_cell(
    cell_idx: usize,
    c_self: &Cell,
    uniform_grid: &UniformGrid,
    gs: usize,
    results: &mut Vec<CollisionPair>,
) {
    let cx = cell_idx % gs;
    let cy = cell_idx / gs;

    check_cell_internal(c_self, results);

    const NEIGHBOUR_OFFSETS: [(i32, i32); 4] = [(1, -1), (1, 0), (1, 1), (0, 1)];

    for (dx, dy) in NEIGHBOUR_OFFSETS {
        let neighbour_x = cx as i32 + dx;
        let neighbour_y = cy as i32 + dy;

        if neighbour_x < 0
            || neighbour_y < 0
            || neighbour_x >= gs as i32
            || neighbour_y >= gs as i32
        {
            continue;
        }

        let neighbour_idx = neighbour_y as usize * gs + neighbour_x as usize;

        if let Some(c_neigh) = uniform_grid.get_cells().get(&neighbour_idx) {
            check_cells_external(c_self, &c_neigh, results);
        }
    }
}

pub fn detect_collisions(
    uniform_grid: Res<UniformGrid>,
    mut collisions: ResMut<Collisions>,
    mut par_collision_pairs: Local<Parallel<Vec<CollisionPair>>>,
) {
    let start = Instant::now();
    let task_pool = ComputeTaskPool::get();
    let gs = uniform_grid.get_grid_size();

    let shards = uniform_grid.get_cells().shards();

    shards.par_splat_map(task_pool, None, |_idx, shard_chunk| {
        let mut local_collisions = par_collision_pairs.borrow_local_mut();

        for shard in shard_chunk {
            let table = shard.read();

            unsafe {
                table.iter().for_each(|bucket| {
                    let (cell_idx, shared_cell) = &bucket.as_ref();
                    let c_self = shared_cell.get();
                    process_cell(*cell_idx, c_self, &uniform_grid, gs, &mut local_collisions);
                });
            }
        }
    });

    collisions.0.clear();
    collisions.0.extend(par_collision_pairs.drain());

    println!("detect elapsed: {:?}", start.elapsed());
}
