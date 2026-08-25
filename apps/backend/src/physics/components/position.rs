use bevy_ecs::component::Component;
use bevy_math::Vec2;

#[derive(Component, Default, Debug)]
pub struct Position {
    value: Vec2,
    previous: Vec2,
}

impl Position {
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

    pub fn add_velocity(&mut self, v: &Vec2, dt: &f32) -> &Self {
        self.value += v * dt;
        self
    }
}
