use crate::{
    movement::components::{position::Position, velocity::Velocity},
    unit::components::radius::Radius,
};
use bevy_ecs::bundle::Bundle;

#[derive(Bundle)]
pub struct Unit {
    pub position: Position,
    pub velocity: Velocity,
    pub radius: Radius,
}
