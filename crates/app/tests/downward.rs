//! Down a deep cave into the world beneath, and back by the same water.

use glam::DVec3;
use tc_coords::WorldPos;
use tc_render::{BackendChoice, OffscreenTarget};
use terracognita::{
    camera::Camera, config::Config, downward::Downward, headless, planet::InCave,
    planet::PlanetWorld,
};

#[test]
fn the_lake_at_the_foot_of_a_deep_cave_is_the_door() {
    let Ok(gpu) = headless::open(
        match std::env::var("TC_TEST_BACKEND").as_deref() {
            Ok("vulkan") => BackendChoice::Vulkan,
            Ok("dx12") => BackendChoice::Dx12,
            _ => BackendChoice::Auto,
        },
        true,
    ) else {
        assert!(std::env::var("TC_REQUIRE_GPU").is_err(), "no graphics card");
        return;
    };
    let config = Config::default();
    let mut terrain = config.terrain.clone();
    terrain.quality = 1.0;
    let planet = config.world();
    let settings = terracognita::planet::streaming_settings(&planet, &terrain);
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet.clone(),
        settings,
        config.heavens(),
        config.sky.size,
        4.0,
    );
    // The first cave with a lake far down.
    let cave = (0..200_000u32)
        .find_map(|k| {
            let y = 1.0 - 2.0 * (f64::from(k) * 0.754_877_666).fract();
            let (t, r) = (f64::from(k) * 3.580_412, (1.0 - y * y).sqrt());
            let to = DVec3::new(r * t.cos(), y, r * t.sin());
            planet
                .cave_in(tc_worldgen::terrain::Planet::cave_square(to))
                .filter(|c| c.halls.iter().any(|h| h.lake > 2.5 && h.level < -400.0))
        })
        .expect("a deep cave with a lake");
    let up = cave.origin.normalize();
    let (shore, _) = world.stand_in(&cave, InCave::Lake, up).expect("a shore");
    let mut camera = shore.clone();
    let mut way = Downward::default();
    let mut now = 0.0;
    let mut pass = |world: &mut PlanetWorld, camera: &mut Camera, way: &mut Downward| {
        now += 0.05;
        world.update(&gpu, camera.pos, now);
        gpu.queue.submit([]);
        std::thread::sleep(std::time::Duration::from_millis(5));
        way.tend(&gpu, OffscreenTarget::FORMAT, world, camera, &terrain, now)
    };
    // On its shore: the cave is there, the ground above goes, and the world
    // beneath is made. Nobody is taken there for merely standing.
    // (A slow machine with other work may need minutes.)
    for _ in 0..60_000 {
        assert!(pass(&mut world, &mut camera, &mut way).is_none());
        if way.note().is_some_and(|n| n.contains("waits")) {
            break;
        }
    }
    assert!(world.under_the_ground(camera.pos) > 300.0);
    assert!(
        way.note().is_some_and(|n| n.contains("waits")),
        "{:?}",
        way.note()
    );
    assert!(!world.in_a_sump(camera.pos));
    let level = world.draw_list().len();
    println!("{level} pieces drawn at the lake");

    // Into the water.
    let hall = cave
        .halls
        .iter()
        .filter(|h| h.lake > 2.5)
        .min_by(|a, b| a.at.z.total_cmp(&b.at.z))
        .unwrap();
    let mut wet = camera.clone();
    wet.pos = WorldPos(cave.world(hall.at.with_z(hall.level - 1.5)));
    let mut went = None;
    for _ in 0..60_000 {
        camera.pos = wet.pos;
        went = pass(&mut world, &mut camera, &mut way);
        if went.is_some() {
            break;
        }
    }
    assert!(went.is_some() && way.is_below() && world.below);
    // One stands on a shore, dry, with ground under one's feet.
    let place = world.place(camera.pos);
    assert!((place.height - place.floor).abs() < 0.3, "{place:?}");
    assert!(world.planet.radius < planet.radius - 3000.0);
    println!(
        "{}; {}",
        world.biome(camera.pos),
        world.weather_note(camera.pos)
    );
    for _ in 0..20 {
        assert!(pass(&mut world, &mut camera, &mut way).is_none());
    }

    // And back by the same water.
    let arrived = camera.clone();
    let there = arrived.pos.0.normalize();
    let dive = (0..400u32)
        .find_map(|k| {
            let t = f64::from(k) * 2.399_963;
            let r = 4.0 * f64::from(k).sqrt();
            let a = there.any_orthonormal_vector();
            let d = (there + (a * t.cos() + there.cross(a) * t.sin()) * (r / world.planet.radius))
                .normalize();
            (world.planet.height(d, 1.0).value < -4.0)
                .then(|| WorldPos(d * (world.planet.radius - 2.0)))
        })
        .expect("deep water by the shore");
    camera.pos = dive;
    let back = pass(&mut world, &mut camera, &mut way);
    assert!(back.is_some() && !way.is_below() && !world.below);
    assert!(
        camera.pos.0.distance(shore.pos.0) < 5.0,
        "where one went in"
    );
}
