use std::time::Instant;

use crate::{
    collision::resources::collisions::Collisions,
    global::resources::time::time::Time,
    physics::components::{force::Force, mass::Mass, velocity::Velocity},
};
use bevy_ecs::system::{Query, Res};

pub fn resolve_collisions(
    collisions: Res<Collisions>,
    time: Res<Time>,
    mut query: Query<(&Velocity, &Mass, &mut Force)>,
) {
    let start = Instant::now();

    let dt = time.delta();

    if dt <= f32::EPSILON {
        return;
    }

    for (key, collision) in collisions.iter() {
        let Ok([(vel_a, mass_a, mut force_a), (vel_b, mass_b, mut force_b)]) =
            query.get_many_mut([key.a(), key.b()])
        else {
            continue;
        };

        let inv_mass_a = 1.0 / *mass_a.value();
        let inv_mass_b = 1.0 / *mass_b.value();

        let relative_velocity = *vel_b.value() - *vel_a.value();

        let velocity_along_normal = relative_velocity.dot(collision.normal);

        // Already separating.
        if velocity_along_normal >= 0.0 {
            continue;
        }

        let restitution = 1.0;

        let impulse_magnitude =
            -(1.0 + restitution) * velocity_along_normal / (inv_mass_a + inv_mass_b);

        let impulse = collision.normal * impulse_magnitude;

        // Equal and opposite impulses.
        force_a.add(-impulse / dt);
        force_b.add(impulse / dt);
    }

    println!("resolve elapsed: {:?}", start.elapsed());
}
