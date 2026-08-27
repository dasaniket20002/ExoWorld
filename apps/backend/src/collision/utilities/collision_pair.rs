use bevy_ecs::entity::Entity;
use bevy_math::Vec2;
use std::hash::{Hash, Hasher};

/// Canonical unordered pair.
///
/// CollisionKey::new(a, b) == CollisionKey::new(b, a)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionKey {
    a: Entity,
    b: Entity,
}

impl CollisionKey {
    #[inline]
    pub fn new(a: Entity, b: Entity) -> Self {
        debug_assert!(a != b);

        if a < b {
            Self { a, b }
        } else {
            Self { a: b, b: a }
        }
    }

    #[inline]
    pub fn a(&self) -> Entity {
        self.a
    }

    #[inline]
    pub fn b(&self) -> Entity {
        self.b
    }
}

impl Hash for CollisionKey {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.a.hash(state);
        self.b.hash(state);
    }
}

/// Normal always points from key.a() -> key.b().
#[derive(Debug, Clone, Copy)]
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