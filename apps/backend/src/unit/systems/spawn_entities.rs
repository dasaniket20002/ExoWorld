use crate::{
    global::{resources::config::Config, utilities::random_f32},
    movement::components::{position::Position, velocity::Velocity},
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

    let radii_range = (
        config.radius_range.0 as f32 / 100.0,
        config.radius_range.1 as f32 / 100.0,
    );
    let radii = (0..config.max_entities)
        .map(|_| random_f32(radii_range.0, radii_range.1))
        .collect::<Vec<_>>();

    let samples = poisson_disk_sampling(&radii, config.world_size, 30, &pb);
    let spawn_count = samples.len();

    let bundles = samples.into_iter().map(move |sample| {
        let velocity = Velocity::new(random_f32(-1.0, 1.0), random_f32(-1.0, 1.0));
        let radius = Radius(sample.radius);
        let position = Position::new(sample.position.0, sample.position.1);

        Unit {
            position,
            velocity,
            radius,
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
