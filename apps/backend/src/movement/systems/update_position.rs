use crate::{
    global::resources::{config::Config, time::time::Time},
    movement::components::{position::Position, velocity::Velocity},
};
use bevy_ecs::system::{Query, Res};

pub fn update_position(
    mut query: Query<(&mut Position, &mut Velocity)>,
    time: Res<Time>,
    config: Res<Config>,
) {
    let world_size = config.world_size as f32;

    query.par_iter_mut().for_each(|(mut pos, mut vel)| {
        if vel.nil() {
            return;
        }

        pos.note_previous();
        pos.add_velocity(&vel, &time.delta());

        if pos.0 < 0.0 {
            pos.0 = 0.0;
            vel.reflect_x();
        }

        if pos.0 > world_size {
            pos.0 = world_size;
            vel.reflect_x();
        }

        if pos.1 < 0.0 {
            pos.1 = 0.0;
            vel.reflect_y();
        }

        if pos.1 > world_size {
            pos.1 = world_size;
            vel.reflect_y();
        }
    });
}
