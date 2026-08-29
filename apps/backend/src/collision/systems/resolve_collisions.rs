use std::time::Instant;

use crate::{
    collision::resources::collisions::Collisions,
    global::resources::{config::Config, time::time::Time},
    physics::components::{force::Force, mass::Mass, velocity::Velocity},
};
use bevy_ecs::{
    entity::Entity,
    system::{Query, Res},
};
use bevy_math::Vec2;

pub fn resolve_collisions(
    collisions: Res<Collisions>,
    time: Res<Time>,
    config: Res<Config>,
    mut query: Query<(Entity, &Velocity, &Mass, &mut Force)>,
    // Read-only lookup for the *other* body in a pair. This does not
    // conflict with the query above: both only ever *read* Velocity/Mass,
    // and Force is exclusively mutated by the first query alone.
    lookup: Query<(&Velocity, &Mass)>,
) {
    let start = Instant::now();

    let dt = time.delta();
    if dt <= f32::EPSILON {
        return;
    }

    let restitution = config.collision_restitution;
    let bias = config.collision_bias;

    query
        .par_iter_mut()
        .for_each(|(entity, vel, mass, mut force)| {
            let inv_mass_self = 1.0 / *mass.value();
            let mut accumulated = Vec2::ZERO;

            for (other, data) in collisions.neighbors(entity) {
                let Ok((other_vel, other_mass)) = lookup.get(other) else {
                    continue;
                };

                let inv_mass_other = 1.0 / *other_mass.value();
                let inv_mass_sum = inv_mass_self + inv_mass_other;

                if inv_mass_sum <= f32::EPSILON {
                    continue;
                }

                // --- Momentum-conserving impulse along the contact normal ---
                let relative_velocity = *other_vel.value() - *vel.value();
                let velocity_along_normal = relative_velocity.dot(data.normal);

                // Only resolve if the bodies are approaching each other.
                if velocity_along_normal < 0.0 {
                    let impulse_magnitude =
                        -(1.0 + restitution) * velocity_along_normal / inv_mass_sum;

                    // `data.normal` points self -> other, so self receives
                    // the impulse in the opposite direction. Dividing by
                    // `dt` converts the impulse (Δp) into a force, so the
                    // normal Force -> accel -> velocity integration in
                    // `update_position` reproduces exactly this Δp.
                    accumulated -= data.normal * (impulse_magnitude / dt);
                }

                // --- Penetration correction (soft positional bias) ---
                if data.penetration > 0.0 {
                    let push_magnitude = data.penetration
                        * bias
                        * (inv_mass_self / inv_mass_sum)
                        * 2.0;

                    accumulated -= data.normal * push_magnitude;
                }
            }

            force.add(accumulated);
        });

        println!("3. resolve elapsed: {:?}", start.elapsed());
}