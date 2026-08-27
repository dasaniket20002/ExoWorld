use bevy_ecs::component::Component;
use bevy_math::Vec2;

use crate::global::utilities::fast_inv_sqrt;

#[derive(Component)]
pub struct Force {
    value: Vec2,
}

impl Default for Force {
    fn default() -> Self {
        Self { value: Vec2::ZERO }
    }
}

impl Force {
    pub const MAX_MAGNITUDE: f32 = 20.0;

    pub fn new(x: f32, y: f32) -> Self {
        Self {
            value: Vec2 { x, y },
        }
    }

    #[inline]
    pub fn value(&self) -> &Vec2 {
        &self.value
    }

    #[inline]
    pub fn set(&mut self, value: Vec2) {
        self.value.x = value.x;
        self.value.y = value.y;
    }

    #[inline]
    pub fn set_x(&mut self, x: f32) {
        self.value.x = x;
    }

    #[inline]
    pub fn set_y(&mut self, y: f32) {
        self.value.y = y;
    }

    #[inline]
    pub fn nil(&self) -> bool {
        let len_sq = self.value.length_squared();
        len_sq * len_sq <= f32::EPSILON
    }

    #[inline]
    pub fn reset(&mut self) {
        self.value.x = 0.0;
        self.value.y = 0.0;
    }

    #[inline]
    pub fn clamp_length(&mut self, min: f32, max: f32) {
        let length_sq = self.value.length_squared();
        if length_sq < min * min {
            let v = min * (self.value * fast_inv_sqrt(length_sq));
            self.set(v);
        } else if length_sq > max * max {
            let v = max * (self.value * fast_inv_sqrt(length_sq));
            self.set(v);
        }
    }

    #[inline]
    pub fn add(&mut self, delta: Vec2) {
        self.value += delta;
    }
}
