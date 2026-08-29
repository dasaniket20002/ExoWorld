use bevy_ecs::{entity::Entity, resource::Resource};
use bevy_math::Vec2;
use bevy_tasks::{ComputeTaskPool, TaskPool};
use std::{
    ops::Range,
    sync::atomic::{AtomicUsize, Ordering},
};

use crate::{collision::utilities::collision_pair::CollisionData, spatial_partition::utilities::{node::Node, particle::Particle, partition::Partition, quad::Quad}};
use crate::global::utilities::fast_inv_sqrt;

/// Raw-pointer handle over the `nodes` buffer, used only during the
/// parallel build phase.
///
/// SAFETY CONTRACT: every access through this handle must target an
/// index that is, at that moment, exclusively owned by the calling task.
/// The build algorithm guarantees this by construction: a node's index
/// is handed to exactly one task, and its `particles` range never
/// overlaps a range owned by any other in-flight task.
#[derive(Clone, Copy)]
struct NodeStorage {
    ptr: *mut Node,
    len: usize,
}

unsafe impl Send for NodeStorage {}
unsafe impl Sync for NodeStorage {}

impl NodeStorage {
    #[inline]
    unsafe fn get(&self, index: usize) -> &Node {
        debug_assert!(index < self.len);
        unsafe { &*self.ptr.add(index) }
    }

    #[inline]
    unsafe fn get_mut(&self, index: usize) -> &mut Node {
        debug_assert!(index < self.len);
        unsafe { &mut *self.ptr.add(index) }
    }
}

#[derive(Clone, Copy)]
struct ParentStorage {
    ptr: *mut usize,
    len: usize,
}

unsafe impl Send for ParentStorage {}
unsafe impl Sync for ParentStorage {}

impl ParentStorage {
    #[inline]
    unsafe fn get_mut(&self, index: usize) -> &mut usize {
        debug_assert!(index < self.len);
        unsafe { &mut *self.ptr.add(index) }
    }
}

/// Raw-pointer handle over the particle buffer. Unlike `NodeStorage`,
/// this is sliced by *range*, not single element — but the same
/// exclusivity contract applies: a range handed to a task is never
/// touched by any other concurrently-running task.
#[derive(Clone, Copy)]
struct ParticleStorage {
    ptr: *mut Particle,
    len: usize,
}

unsafe impl Send for ParticleStorage {}
unsafe impl Sync for ParticleStorage {}

impl ParticleStorage {
    #[inline]
    unsafe fn as_mut_slice(&self, range: Range<usize>) -> &mut [Particle] {
        debug_assert!(range.end <= self.len);
        unsafe { std::slice::from_raw_parts_mut(self.ptr.add(range.start), range.len()) }
    }
}

#[derive(Clone, Copy)]
struct BuildParams {
    leaf_capacity: usize,
    thread_capacity: usize,
    min_quad_size: f32,
}

#[derive(Resource)]
pub struct Quadtree {
    pub leaf_capacity: usize,
    pub thread_capacity: usize,
    /// Floor on subdivision: once a quad's size drops to this, it is
    /// forced to be a leaf even if it holds more than `leaf_capacity`
    /// particles. Guards against pathological infinite subdivision when
    /// many particles share (near-)identical positions.
    pub min_quad_size: f32,
    atomic_len: AtomicUsize,
    nodes: Vec<Node>,
    parents: Vec<usize>,
}

impl Quadtree {
    pub const ROOT: usize = 0;

    pub fn new(leaf_capacity: usize, thread_capacity: usize, min_quad_size: f32) -> Self {
        Self {
            leaf_capacity,
            thread_capacity,
            min_quad_size,
            atomic_len: AtomicUsize::new(0),
            nodes: Vec::new(),
            parents: Vec::new(),
        }
    }

    /// Reserves a fresh block of 4 child node slots for `node`, partitions
    /// its particle range into the 4 quadrants in place, and links the
    /// children's `next` pointers so a stackless DFS can skip this
    /// subtree entirely by jumping to `node.next`.
    fn subdivide(
        node: usize,
        nodes: &NodeStorage,
        parents: &ParentStorage,
        atomic_len: &AtomicUsize,
        particles: &ParticleStorage,
    ) -> usize {
        // SAFETY: `node` is exclusively owned by the caller.
        let (quad, range, next) = unsafe {
            let n = nodes.get(node);
            (n.quad, n.particles.clone(), n.next)
        };

        let center = quad.center;

        // SAFETY: `range` is exclusively owned by the caller; no other
        // task ever constructs an overlapping slice over these indices.
        let slice = unsafe { particles.as_mut_slice(range.clone()) };

        let mut split = [range.start, 0, 0, 0, range.end];

        let predicate = |p: &Particle| p.pos.y < center.y;
        split[2] = split[0] + slice.partition(predicate);

        let mid = split[2] - split[0];
        let predicate = |p: &Particle| p.pos.x < center.x;
        split[1] = split[0] + slice[..mid].partition(predicate);
        split[3] = split[2] + slice[mid..].partition(predicate);

        // Atomically reserve a unique block of 4 fresh node slots.
        let len = atomic_len.fetch_add(1, Ordering::Relaxed);
        let children = len * 4 + 1;

        // SAFETY: `len` is unique per call, so no two concurrent calls
        // ever write the same `parents`/`nodes` slot.
        unsafe {
            *parents.get_mut(len) = node;
            nodes.get_mut(node).children = children;
        }

        let quads = quad.subdivide();
        let nexts = [children + 1, children + 2, children + 3, next];

        for i in 0..4 {
            let child_range = split[i]..split[i + 1];
            let child_node = Node::new(nexts[i], quads[i], child_range);

            // SAFETY: `children + i` was just uniquely reserved above.
            unsafe { *nodes.get_mut(children + i) = child_node };
        }

        children
    }

    fn finalize_leaf(
        node: usize,
        nodes: &NodeStorage,
        particles: &ParticleStorage,
        range: Range<usize>,
    ) {
        // SAFETY: `range`/`node` are exclusively owned by the caller.
        let slice = unsafe { particles.as_mut_slice(range) };
        let max_radius = slice.iter().map(|p| p.radius).fold(0.0_f32, f32::max);

        unsafe { nodes.get_mut(node).max_radius = max_radius };
    }

    fn build_node(
        pool: &TaskPool,
        params: BuildParams,
        nodes: NodeStorage,
        parents: ParentStorage,
        particles: ParticleStorage,
        atomic_len: &AtomicUsize,
        node: usize,
    ) {
        // SAFETY: `node` is exclusively owned by the caller.
        let (range, quad) = unsafe {
            let n = nodes.get(node);
            (n.particles.clone(), n.quad)
        };

        if range.len() <= params.leaf_capacity || quad.size <= params.min_quad_size {
            Self::finalize_leaf(node, &nodes, &particles, range);
            return;
        }

        if range.len() < params.thread_capacity {
            Self::build_node_sequential(params, &nodes, &parents, atomic_len, &particles, node);
            return;
        }

        let children = Self::subdivide(node, &nodes, &parents, atomic_len, &particles);

        pool.scope(|scope| {
            for i in 0..4 {
                // SAFETY: children were just written by `subdivide` above.
                let empty = unsafe { nodes.get(children + i).particles.is_empty() };
                if empty {
                    continue;
                }

                let child = children + i;

                scope.spawn(async move {
                    Self::build_node(
                        ComputeTaskPool::get(),
                        params,
                        nodes,
                        parents,
                        particles,
                        atomic_len,
                        child,
                    );
                });
            }
        });
    }

    fn build_node_sequential(
        params: BuildParams,
        nodes: &NodeStorage,
        parents: &ParentStorage,
        atomic_len: &AtomicUsize,
        particles: &ParticleStorage,
        root: usize,
    ) {
        let mut stack = vec![root];

        while let Some(node) = stack.pop() {
            // SAFETY: `node` is exclusively owned by this (single) thread
            // at this point — it was either the root handed to us, or
            // pushed by us in a prior iteration.
            let (range, quad) = unsafe {
                let n = nodes.get(node);
                (n.particles.clone(), n.quad)
            };

            if range.len() <= params.leaf_capacity || quad.size <= params.min_quad_size {
                Self::finalize_leaf(node, nodes, particles, range);
                continue;
            }

            let children = Self::subdivide(node, nodes, parents, atomic_len, particles);
            for i in 0..4 {
                let empty = unsafe { nodes.get(children + i).particles.is_empty() };
                if !empty {
                    stack.push(children + i);
                }
            }
        }
    }

    /// Bottom-up aggregation of `max_radius`. `parents` was recorded in
    /// creation order, which is always a valid reverse-topological
    /// order (a node exists before any of its children can exist).
    fn propagate(&mut self) {
        let len = self.atomic_len.load(Ordering::Relaxed);

        for &node in self.parents[..len].iter().rev() {
            let children = self.nodes[node].children;

            let max_radius = (0..4)
                .map(|i| self.nodes[children + i].max_radius)
                .fold(0.0_f32, f32::max);

            self.nodes[node].max_radius = max_radius;
        }
    }

    /// Builds the tree, reordering `particles` in place. Top levels are
    /// built in parallel via fork-join over the compute task pool; once a
    /// subtree drops below `thread_capacity` particles, it's finished
    /// sequentially on a single thread to avoid task-spawn overhead
    /// dominating at the leaves.
    pub fn build(&mut self, particles: &mut [Particle]) {
        self.atomic_len.store(0, Ordering::Relaxed);

        let n = particles.len();
        if n == 0 {
            self.nodes.clear();
            self.parents.clear();
            return;
        }

        let capacity = 4 * n + 1024;
        self.nodes.resize(capacity, Node::ZEROED);
        self.parents.resize(capacity / 4, 0);

        let quad = Quad::new_containing(particles);
        self.nodes[Self::ROOT] = Node::new(0, quad, 0..n);

        let params = BuildParams {
            leaf_capacity: self.leaf_capacity,
            thread_capacity: self.thread_capacity,
            min_quad_size: self.min_quad_size,
        };

        let nodes = NodeStorage {
            ptr: self.nodes.as_mut_ptr(),
            len: self.nodes.len(),
        };
        let parents = ParentStorage {
            ptr: self.parents.as_mut_ptr(),
            len: self.parents.len(),
        };
        let particle_storage = ParticleStorage {
            ptr: particles.as_mut_ptr(),
            len: n,
        };

        let pool = ComputeTaskPool::get();
        let atomic_len = &self.atomic_len;

        Self::build_node(
            pool,
            params,
            nodes,
            parents,
            particle_storage,
            atomic_len,
            Self::ROOT,
        );

        self.propagate();
    }

    /// Walks the tree from `subject`'s perspective using the stackless
    /// `next`-pointer skip list (identical technique to the original's
    /// `acc_pos`), culling any subtree whose particles cannot possibly
    /// reach `subject` given the subtree's `max_radius`.
    ///
    /// To avoid emitting each colliding pair twice, a pair is only
    /// recorded when `other.entity > subject.entity` — since every
    /// particle performs a full traversal, this guarantees each
    /// unordered pair is recorded exactly once, from whichever side has
    /// the smaller `Entity`.
    fn collect_for_particle(
        &self,
        subject: Particle,
        particles: &[Particle],
        out: &mut Vec<(Entity, Entity, CollisionData)>,
    ) {
        if self.nodes.is_empty() {
            return;
        }

        let mut node = Self::ROOT;

        loop {
            let n = &self.nodes[node];

            let reach = subject.radius + n.max_radius;
            let dist_sq = n.quad.distance_sq_to(subject.pos);

            if dist_sq > reach * reach {
                if n.next == 0 {
                    break;
                }
                node = n.next;
                continue;
            }

            if n.is_leaf() {
                for &other in &particles[n.particles.clone()] {
                    if other.entity <= subject.entity {
                        continue;
                    }

                    let delta = other.pos - subject.pos;
                    let distance_sq = delta.length_squared();
                    let radius_sum = subject.radius + other.radius;

                    if distance_sq > radius_sum * radius_sum {
                        continue;
                    }

                    let (normal, penetration) = if distance_sq > f32::EPSILON {
                        let inv_distance = fast_inv_sqrt(distance_sq);
                        (delta * inv_distance, radius_sum - 1.0 / inv_distance)
                    } else {
                        (Vec2::X, radius_sum)
                    };

                    out.push((
                        subject.entity,
                        other.entity,
                        CollisionData {
                            normal,
                            penetration,
                        },
                    ));
                }

                if n.next == 0 {
                    break;
                }
                node = n.next;
            } else {
                node = n.children;
            }
        }
    }

    /// Fully parallel narrow-phase pass: every particle independently
    /// traverses the (now read-only, hence safely `Sync`) tree. No
    /// unsafe code is required here at all.
    pub fn collect_collisions(
        &self,
        particles: &[Particle],
    ) -> Vec<(Entity, Entity, CollisionData)> {
        if self.nodes.is_empty() || particles.is_empty() {
            return Vec::new();
        }

        let pool = ComputeTaskPool::get();
        let worker_count = pool.thread_num().max(1);
        let chunk_size = (particles.len() / worker_count).max(1);

        let chunks: Vec<Vec<(Entity, Entity, CollisionData)>> = pool.scope(|scope| {
            for chunk in particles.chunks(chunk_size) {
                scope.spawn(async move {
                    let mut local = Vec::new();
                    for &subject in chunk {
                        self.collect_for_particle(subject, particles, &mut local);
                    }
                    local
                });
            }
        });

        let total: usize = chunks.iter().map(Vec::len).sum();
        let mut pairs = Vec::with_capacity(total);
        for chunk in chunks {
            pairs.extend(chunk);
        }
        pairs
    }
}
