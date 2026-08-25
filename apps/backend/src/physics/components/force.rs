use bevy_ecs::component::Component;
use bevy_math::Vec2;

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
        self.value.x <= f32::EPSILON && self.value.y <= f32::EPSILON
    }

    #[inline]
    pub fn reset(&mut self) {
        self.value.x = 0.0;
        self.value.y = 0.0;
    }
}
