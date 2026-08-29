use super::quad::Quad;
use std::ops::Range;

#[derive(Clone)]
pub struct Node {
    pub children: usize,
    pub next: usize,
    /// Largest radius of any particle anywhere in this node's subtree.
    /// This replaces the original's mass/center-of-mass aggregation and
    /// is what lets `collect_for_particle` cull entire subtrees.
    pub max_radius: f32,
    pub quad: Quad,
    pub particles: Range<usize>,
}

impl Node {
    pub const ZEROED: Self = Self {
        children: 0,
        next: 0,
        max_radius: 0.0,
        quad: Quad {
            center: bevy_math::Vec2::ZERO,
            size: 0.0,
        },
        particles: 0..0,
    };

    pub fn new(next: usize, quad: Quad, particles: Range<usize>) -> Self {
        Self {
            children: 0,
            next,
            max_radius: 0.0,
            quad,
            particles,
        }
    }

    #[inline]
    pub fn is_leaf(&self) -> bool {
        self.children == 0
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.particles.is_empty()
    }
}
