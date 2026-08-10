use crate::{components::position::Position, resources::spatial_grid::csr::SpatialGridCSR};
use bevy_ecs::{
    entity::Entity,
    system::{Local, Query, ResMut},
};
use bevy_tasks::ComputeTaskPool;
use bevy_utils::Parallel;
use std::time::Instant;

#[derive(Default)]
struct ThreadBucket {
    // (entity, x, y, cell_id) collected by this thread
    entries: Vec<(Entity, f32, f32, usize)>,
    histogram: Vec<usize>,
}

#[derive(Default)]
pub struct GridRebuildScratch {
    buckets: Parallel<ThreadBucket>,
    thread_offsets: Vec<Vec<usize>>,
}

pub fn rebuild_spatial_grid(
    query: Query<(Entity, &Position)>,
    mut grid: ResMut<SpatialGridCSR>,
    mut scratch: Local<GridRebuildScratch>,
) {
    let start = Instant::now();

    let (cell_size, cells_per_row, cell_count) = (
        grid.params.cell_size,
        grid.params.cells_per_row,
        grid.params.cell_count,
    );

    // ---------- PHASE 1: parallel per-thread counting ----------
    query.par_iter().for_each(|(entity, pos)| {
        let cx = ((pos.0 / cell_size) as usize).min(cells_per_row - 1);
        let cy = ((pos.1 / cell_size) as usize).min(cells_per_row - 1);
        let cell_id = (cy * cells_per_row + cx);

        let mut local = scratch.buckets.borrow_local_mut();
        if local.histogram.len() != cell_count {
            local.histogram.clear();
            local.histogram.resize(cell_count, 0);
        }
        local.histogram[cell_id] += 1;
        local.entries.push((entity, pos.0, pos.1, cell_id));
    });

    // ---------- split `scratch` into disjoint field borrows up-front ----------
    let scratch = &mut *scratch;
    let GridRebuildScratch {
        buckets,
        thread_offsets,
    } = scratch;

    let mut bucket_refs: Vec<&mut ThreadBucket> = buckets.iter_mut().collect();
    let n_threads = bucket_refs.len().max(1);

    if thread_offsets.len() != n_threads {
        *thread_offsets = vec![vec![0usize; cell_count]; n_threads];
    }

    // ---------- PHASE 2: single-pass prefix sum ----------
    grid.offsets.resize(cell_count + 1, 0);

    let mut running = 0usize;
    for cell in 0..cell_count {
        grid.offsets[cell] = running;
        for (b, offsets) in bucket_refs.iter().zip(thread_offsets.iter_mut()) {
            offsets[cell] = running;
            running += b.histogram.get(cell).copied().unwrap_or(0);
        }
    }
    grid.offsets[cell_count] = running;

    grid.entities.resize(running as usize, Entity::PLACEHOLDER);
    grid.positions.resize(running as usize, (0.0, 0.0));

    // ---------- PHASE 3: parallel scatter (disjoint writes, no locks) ----------
    let ent_ptr = grid.entities.as_mut_ptr() as usize; // send as usize to cross thread boundary
    let pos_ptr = grid.positions.as_mut_ptr() as usize;
    let pool = ComputeTaskPool::get();

    pool.scope(|s| {
        for (bucket, cursors) in bucket_refs.iter_mut().zip(thread_offsets.iter_mut()) {
            s.spawn(async move {
                let ent_ptr = ent_ptr as *mut Entity;
                let pos_ptr = pos_ptr as *mut (f32, f32);

                for &(entity, x, y, cell_id) in bucket.entries.iter() {
                    let idx = cursors[cell_id as usize] as usize;
                    unsafe {
                        *ent_ptr.add(idx) = entity;
                        *pos_ptr.add(idx) = (x, y);
                    }
                    cursors[cell_id as usize] += 1;
                    bucket.histogram[cell_id as usize] = 0; // reset for next frame
                }
                bucket.entries.clear();
            });
        }
    });

    println!(
        "Rebuild Grid finished in {:.2}ms",
        start.elapsed().as_secs_f32() * 1000.0
    );
}
