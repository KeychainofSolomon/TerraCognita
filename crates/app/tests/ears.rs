//! What is heard goes by where one is, with nothing told about the place.

use glam::DVec3;
use tc_coords::WorldPos;
use tc_render::OffscreenTarget;
use terracognita::config::Config;
use terracognita::planet::ears::Ears;
use terracognita::{headless, planet};

#[test]
fn a_river_is_heard_by_whoever_stands_by_it_and_not_from_afar_or_on_high() {
    let Ok(gpu) = headless::open(tc_render::BackendChoice::Vulkan, true) else {
        return;
    };
    let config: Config = toml::from_str(terracognita::config::DEFAULT_TEXT).unwrap();
    let mut world = planet::PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        config.world(),
        planet::streaming_settings(&config.world(), &config.terrain),
        config.heavens(),
        config.sky.size,
        4.0,
    );
    let ground = world.planet.clone();
    let rivers = ground.rivers().expect("rivers");
    let mild = |d: DVec3| {
        d.y.abs() < 0.6
            && ground.height(d, 400.0).value < 600.0
            && tc_worldgen::biome::climate(d.as_vec3(), 0.0, ground.pull()).rain > 0.35
    };
    let (at, along) = rivers.a_creek(&ground, mild).expect("a creek");
    let aside = at.cross(along).normalize();
    let mut hear = |far: f64, high: f64| {
        let to = (at + aside * (far / ground.radius)).normalize();
        let up = ground.height(to, 2.0).value.max(0.0) + high;
        let ear = WorldPos(to * (ground.radius + up));
        let mut ears = Ears::default();
        let mut last = Default::default();
        for _ in 0..90 {
            world.time += 1.0 / 60.0;
            last = ears.listen(&world, ear, along).0;
        }
        last
    };
    let by = hear(6.0, 1.7);
    assert!(
        by.waters[0].watts > 0.0 && by.waters[0].far < 30.0,
        "{by:?}"
    );
    // It lies to one side of whoever looks across.
    assert!(by.air.thick > 0.5 && by.room.is_none() && !by.under);
    // Its own banks do not hide it from whoever stands on them.
    assert!(by.waters[0].longer < 1.0, "{by:?}");
    let high = hear(6.0, 9000.0);
    assert_eq!(high.waters[0].watts, 0.0, "{high:?}");
    assert!(high.air.thick < by.air.thick);
    // The wind at one's ears is the weather's.
    assert!(by.wind < 60.0 && by.leaves > 0.0);
}
