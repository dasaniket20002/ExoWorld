use bevy_ecs::component::Component;

#[derive(Component)]
pub struct Radius(pub f32);

impl Default for Radius {
    fn default() -> Self {
        Self(1.0)
    }
}
