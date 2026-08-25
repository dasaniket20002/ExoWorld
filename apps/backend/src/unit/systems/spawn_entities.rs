use crate::{
    global::{
        resources::config::Config,
        utilities::{map_range, random_f32},
    },
    physics::components::{force::Force, mass::Mass, position::Position, velocity::Velocity},
    unit::{
        components::{radius::Radius, unit::Unit},
        systems::poisson_disk::poisson_disk_sampling,
    },
};
use bevy_ecs::system::{Commands, Res};
use indicatif::ProgressBar;
use std::time::Instant;

pub fn spawn_entities(mut cmd: Commands, config: Res<Config>) {
    let start = Instant::now();
    let pb = ProgressBar::new(config.max_entities as u64).with_elapsed(start.elapsed());
    let radius_range = config.radius_range;

    let radii = (0..config.max_entities)
        .map(|_| random_f32(radius_range.0, radius_range.1))
        .collect::<Vec<_>>();

    let samples = poisson_disk_sampling(&radii, config.world_size, 30, &pb);
    let spawn_count = samples.len();

    let sampled_world_bounds = (0f32, config.world_size as f32);
    let real_world_bounds = (
        -1.0 * config.world_size as f32 / 2.0,
        config.world_size as f32 / 2.0,
    );

    let bundles = samples.into_iter().map(move |sample| {
        let velocity = Velocity::default();
        let radius = Radius::new(sample.radius);
        let position = Position::new(
            map_range(sampled_world_bounds, real_world_bounds, sample.position.0),
            map_range(sampled_world_bounds, real_world_bounds, sample.position.1),
        );
        let mass = Mass::new(map_range(radius_range, (1.0, 2.0), sample.radius));
        let force = Force::new(random_f32(-1.0, 1.0), random_f32(-1.0, 1.0));

        Unit {
            position,
            velocity,
            radius,
            mass,
            force,
        }
    });

    cmd.spawn_batch(bundles);
    pb.finish_and_clear();

    println!(
        "[INFO] Spawned {} entities in {:.2} ms",
        spawn_count,
        start.elapsed().as_secs_f32() * 1000.0,
    );
}
