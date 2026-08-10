use bevy_ecs::component::Component;

#[derive(Component, Default)]
pub struct Velocity(pub f32, pub f32);

impl Velocity {
    pub fn new(x: f32, y: f32) -> Self {
        Self(x, y)
    }

    // #[inline]
    // pub fn note_previous(&mut self) {
    //     self.2.0 = self.0;
    //     self.2.1 = self.1;
    // }

    // #[inline]
    // pub fn is_changed(&self) -> bool {
    //     (self.2.0 - self.0).abs() > f32::EPSILON || (self.2.1 - self.1).abs() > f32::EPSILON
    // }

    // #[inline]
    // pub fn revert_previous(&mut self) {
    //     self.0 = self.2.0;
    //     self.1 = self.2.1;
    // }

    #[inline]
    pub fn nil(&self) -> bool {
        self.0 <= f32::EPSILON && self.1 <= f32::EPSILON
    }

    #[inline]
    pub fn reflect_x(&mut self) {
        self.0 = -self.0;
    }

    #[inline]
    pub fn reflect_y(&mut self) {
        self.1 = -self.1;
    }
}
