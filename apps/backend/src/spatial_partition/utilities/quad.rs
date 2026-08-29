use bevy_math::Vec2;

use crate::spatial_partition::utilities::particle::Particle;

#[derive(Clone, Copy, Debug)]
pub struct Quad {
    pub center: Vec2,
    pub size: f32,
}

impl Quad {
    pub fn new_containing(particles: &[Particle]) -> Self {
        let mut min = Vec2::splat(f32::MAX);
        let mut max = Vec2::splat(f32::MIN);

        for particle in particles {
            min = min.min(particle.pos);
            max = max.max(particle.pos);
        }

        let center = (min + max) * 0.5;
        let size = (max.x - min.x).max(max.y - min.y).max(f32::MIN_POSITIVE);

        Self { center, size }
    }

    #[inline]
    pub fn into_quadrant(mut self, quadrant: usize) -> Self {
        self.size *= 0.5;
        self.center.x += ((quadrant & 1) as f32 - 0.5) * self.size;
        self.center.y += ((quadrant >> 1) as f32 - 0.5) * self.size;
        self
    }

    #[inline]
    pub fn subdivide(&self) -> [Quad; 4] {
        [0, 1, 2, 3].map(|i| self.into_quadrant(i))
    }

    /// Squared distance from `p` to the nearest point on this square's
    /// boundary (0.0 if `p` is inside the square).
    #[inline]
    pub fn distance_sq_to(&self, p: Vec2) -> f32 {
        let half = self.size * 0.5;
        let min = self.center - Vec2::splat(half);
        let max = self.center + Vec2::splat(half);

        let dx = (min.x - p.x).max(0.0).max(p.x - max.x);
        let dy = (min.y - p.y).max(0.0).max(p.y - max.y);

        dx * dx + dy * dy
    }
}
