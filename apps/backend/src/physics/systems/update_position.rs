use std::time::Instant;

use crate::{
    global::resources::{config::Config, time::time::Time},
    physics::components::{force::Force, mass::Mass, position::Position, velocity::Velocity},
    spatial_partition::components::quadtree_handle::QuadtreeHandle,
    unit::components::radius::Radius,
};
use bevy_ecs::system::{Query, Res};
use bevy_math::Vec2;
use quadtree::AABB;

pub fn update_position(
    mut query: Query<(
        &mut Position,
        &mut Velocity,
        &Radius,
        &mut Force,
        &Mass,
        &mut QuadtreeHandle,
    )>,
    time: Res<Time>,
    config: Res<Config>,
) {
    let start = Instant::now();
    let world_size = config.world_size as f32;
    let half_world_size = world_size / 2.0;

    query
        .par_iter_mut()
        .for_each(|(mut pos, mut vel, rad, mut force, mass, mut qt_handle)| {
            force.clamp_length(0.0, Force::MAX_MAGNITUDE);
            let acceleration = force.value() / mass.value();

            vel.note_previous();
            vel.add_acceleration(&acceleration, &time.delta());

            vel.clamp_length(0.0, Velocity::MAX_MAGNITUDE);

            if vel.nil() {
                return;
            }

            pos.note_previous();
            pos.add_velocity(vel.value(), &time.delta());

            if pos.value().x < -half_world_size {
                pos.set_x(-half_world_size);
                let reflected = vel.value().reflect(Vec2::X);
                vel.set(reflected);
            }

            if pos.value().x > half_world_size {
                pos.set_x(half_world_size);
                let reflected = vel.value().reflect(Vec2::X);
                vel.set(reflected);
            }

            if pos.value().y < -half_world_size {
                pos.set_y(-half_world_size);
                let reflected = vel.value().reflect(Vec2::Y);
                vel.set(reflected);
            }

            if pos.value().y > half_world_size {
                pos.set_y(half_world_size);
                let reflected = vel.value().reflect(Vec2::Y);
                vel.set(reflected);
            }

            if pos.is_changed() {
                qt_handle.bounds =
                    AABB::from_center_half_size((pos.value().x, pos.value().y), *rad.value());
            }

            force.reset();
        });

    println!(
        "update elapsed: {:.2} ms",
        start.elapsed().as_secs_f32() * 1000.0
    );
}
