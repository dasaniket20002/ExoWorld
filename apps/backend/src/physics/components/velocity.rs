use bevy_ecs::component::Component;
use bevy_math::Vec2;

use crate::global::utilities::fast_inv_sqrt;

#[derive(Component, Default)]
pub struct Velocity {
    value: Vec2,
    previous: Vec2,
}

impl Velocity {
    pub const MAX_MAGNITUDE: f32 = 50.0;

    pub fn new(x: f32, y: f32) -> Self {
        Self {
            value: Vec2 { x, y },
            previous: Vec2 { x, y },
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
    pub fn note_previous(&mut self) {
        self.previous.x = self.value.x;
        self.previous.y = self.value.y;
    }

    #[inline]
    pub fn is_changed(&self) -> bool {
        let diff = self.previous - self.value;
        diff.x.abs() > f32::EPSILON || diff.y.abs() > f32::EPSILON
    }

    #[inline]
    pub fn revert_previous(&mut self) {
        self.value.x = self.previous.x;
        self.value.y = self.previous.y;
    }

    #[inline]
    pub fn nil(&self) -> bool {
        let len_sq = self.value.length_squared();
        len_sq * len_sq <= f32::EPSILON
    }

    #[inline]
    pub fn add_acceleration(&mut self, a: &Vec2, dt: &f32) -> &Self {
        self.value += a * dt;
        self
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
}
