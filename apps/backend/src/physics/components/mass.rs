use bevy_ecs::component::Component;

#[derive(Component)]
pub struct Mass {
    value: f32,
}

impl Default for Mass {
    fn default() -> Self {
        Self { value: 1.0 }
    }
}

impl Mass {
    pub fn new(value: f32) -> Self {
        Self { value }
    }

    #[inline]
    pub fn value(&self) -> &f32 {
        &self.value
    }

    #[inline]
    pub fn set(&mut self, val: f32) {
        self.value = val;
    }
}
