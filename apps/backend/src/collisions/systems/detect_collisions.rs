use std::{sync::atomic::Ordering, time::Instant};

use bevy_ecs::{
    entity::Entity,
    system::{Local, Query, Res, ResMut},
};
use bevy_math::Vec2;
use bevy_utils::Parallel;
use wide::f32x16;

use crate::{
    collisions::resources::collisions::{CollisionPair, Collisions},
    physics::components::position::Position,
    spatial_partition::{
        components::grid_handle::GridHandle, resource::uniform_grid::UniformGrid,
        utilities::cell::Cell,
    },
    unit::components::radius::Radius,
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
fn push_hit(
    entity_a: Entity,
    entity_b: Entity,
    dist_sq: f32,
    dist: f32,
    r_sum: f32,
    dx: f32,
    dy: f32,
    results: &mut Vec<CollisionPair>,
) {
    let pen = r_sum - dist;
    let (nx_out, ny_out) = if dist_sq > f32::EPSILON {
        let inv_dist = 1.0 / dist;
        (dx * inv_dist, dy * inv_dist)
    } else {
        (1.0, 0.0) // arbitrary axis for coincident centers
    };

    results.push(CollisionPair {
        entity_a,
        entity_b,
        penetration: pen,
        normal: Vec2::new(nx_out, ny_out),
    });
}

// External: entity vs every entity in a *different* cell. No dedup needed —
// the half-stencil neighbour offsets already guarantee each unordered
// cell-pair is visited from exactly one direction across the whole grid.
#[inline]
fn check_against_neighbour_cell(
    entity: Entity,
    sxi: f32,
    syi: f32,
    sri: f32,
    neigh: &Cell,
    results: &mut Vec<CollisionPair>,
) {
    let (ne, nx, ny, nr) = neigh.as_soa();
    let neigh_len = ne.len();
    let mut j = 0;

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
            let dist = dist_sq[k].sqrt();
            push_hit(
                entity, ne[idx], dist_sq[k], dist, r_sum[k], dx[k], dy[k], results,
            );
        }
        j += 16;
    }

    while j < neigh_len {
        let dxi = sxi - nx[j];
        let dyi = syi - ny[j];
        let dist_sq = dxi * dxi + dyi * dyi;
        let r_sum = sri + nr[j];
        if dist_sq < r_sum * r_sum {
            let dist = dist_sq.sqrt();
            push_hit(entity, ne[j], dist_sq, dist, r_sum, dxi, dyi, results);
        }
        j += 1;
    }
}

// Internal: entity vs every entity in its *own* cell, including itself.
// The `ne[idx] > entity` filter (checked *after* the SIMD distance test)
// simultaneously skips self (equal) and already-counted pairs (less-than),
// using Entity's total order — no positional index bookkeeping needed.
#[inline]
fn check_against_own_cell(
    entity: Entity,
    sxi: f32,
    syi: f32,
    sri: f32,
    own: &Cell,
    results: &mut Vec<CollisionPair>,
) {
    let (ne, nx, ny, nr) = own.as_soa();
    let neigh_len = ne.len();
    let mut j = 0;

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

            if ne[idx] <= entity {
                continue; // self or already emitted from the other side
            }

            let dist = dist_sq[k].sqrt();
            push_hit(
                entity, ne[idx], dist_sq[k], dist, r_sum[k], dx[k], dy[k], results,
            );
        }
        j += 16;
    }

    while j < neigh_len {
        if ne[j] > entity {
            let dxi = sxi - nx[j];
            let dyi = syi - ny[j];
            let dist_sq = dxi * dxi + dyi * dyi;
            let r_sum = sri + nr[j];
            if dist_sq < r_sum * r_sum {
                let dist = dist_sq.sqrt();
                push_hit(entity, ne[j], dist_sq, dist, r_sum, dxi, dyi, results);
            }
        }
        j += 1;
    }
}

const NEIGHBOUR_OFFSETS: [(i32, i32); 4] = [(1, -1), (1, 0), (1, 1), (0, 1)];

pub fn detect_collisions(
    query: Query<(Entity, &Position, &Radius, &GridHandle)>,
    uniform_grid: Res<UniformGrid>,
    mut collisions: ResMut<Collisions>,
    mut par_collision_pairs: Local<Parallel<Vec<CollisionPair>>>,
) {
    let start = Instant::now();
    let gs = uniform_grid.get_grid_size();

    query
        .par_iter()
        .for_each(|(entity, position, radius, handle)| {
            let mut results = par_collision_pairs.borrow_local_mut();

            let cell_idx = handle.cell_idx.load(Ordering::Relaxed);
            if cell_idx == usize::MAX {
                return;
            }

            let sxi = position.value().x;
            let syi = position.value().y;
            let sri = *radius.value();

            // Own cell (dedup by Entity ordering)
            {
                let lock = uniform_grid.get_cell(cell_idx).read();
                if let Some(own) = lock.as_ref() {
                    check_against_own_cell(entity, sxi, syi, sri, own, &mut results);
                }
            }

            // Neighbour cells (half-stencil — no dedup needed)
            let cx = cell_idx % gs;
            let cy = cell_idx / gs;

            for (dx, dy) in NEIGHBOUR_OFFSETS {
                let nx = cx as i32 + dx;
                let ny = cy as i32 + dy;
                if nx < 0 || ny < 0 || nx >= gs as i32 || ny >= gs as i32 {
                    continue;
                }
                let neighbour_idx = ny as usize * gs + nx as usize;
                let lock = uniform_grid.get_cell(neighbour_idx).read();
                if let Some(neigh) = lock.as_ref() {
                    check_against_neighbour_cell(entity, sxi, syi, sri, neigh, &mut results);
                }
            }
        });

    collisions.0.clear();
    collisions.0.extend(par_collision_pairs.drain());

    println!("detect elapsed: {:?}", start.elapsed());
}
