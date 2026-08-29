use bevy_math::Vec2;

#[derive(Debug, Clone, Copy, Default)]
pub struct CollisionData {
    pub normal: Vec2,
    pub penetration: f32,
}

impl CollisionData {
    #[inline]
    pub fn flipped(&self) -> Self {
        Self {
            normal: -self.normal,
            penetration: self.penetration,
        }
    }
}
