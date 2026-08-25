use bevy_math::Vec2;

pub mod config;
pub mod time;

pub const VEC2_EPSILON: Vec2 = Vec2 {
    x: f32::EPSILON,
    y: f32::EPSILON,
};
