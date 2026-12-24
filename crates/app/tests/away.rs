//! To the follower and back.

use tc_coords::WorldPos;
use tc_render::{BackendChoice, Exposure, OffscreenTarget};
use terracognita::{away, config::Config, headless, planet::PlanetWorld};

const SIZE: (u32, u32) = (320, 180);

#[test]
fn a_moon_can_be_stood_on() {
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
    terrain.quality = 1.2;
    let planet = config.world();
    let mut settings = terracognita::planet::streaming_settings(&planet, &terrain);
    settings.max_level = 8;
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        9.0,
    );
    world.set_clock(2.0 * 86_400.0);
    let radius = world.planet.radius;

    let mut away = away::leave(&gpu, OffscreenTarget::FORMAT, &mut world, 2, &terrain);
    assert_eq!(world.moon, Some(2));
    assert!((world.planet.gravity - 0.70).abs() < 0.02);
    // Looks up from the crater's rim, with and without the planet's portrait.
    let camera = world.viewpoints[2].camera.clone();
    let up = camera.pos.0.normalize();
    let place = world.place(camera.pos);
    assert!((place.height - place.floor).abs() < 0.1, "on the ground");
    let sight = world.home_now().unwrap();
    assert!(sight.center.normalize().dot(up) > 0.25, "the planet is up");
    let view = camera.view(up, 75.0);
    let bright = |p: &[u8]| p.chunks(4).filter(|c| c[0] > 90).count();
    let ground = headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap();
    assert!(
        bright(&ground) > 2_000,
        "ground in the sun: {}",
        bright(&ground)
    );

    let from = WorldPos(sight.turn * (camera.pos.0 - sight.center));
    away.home.settle(&gpu, from);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    away.paint(&gpu, &mut encoder, &world, camera.pos, 1.0e7);
    gpu.queue.submit([encoder.finish()]);
    let with = headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap();
    let changed = ground
        .iter()
        .zip(&with)
        .filter(|(a, b)| a.abs_diff(**b) > 10)
        .count();
    assert!(changed > 1_000, "the planet hangs in the sky: {changed}");

    let clock = world.clock() + 100.0;
    let home = away.back(clock, Exposure::default());
    assert_eq!(home.moon, None);
    assert_eq!(home.planet.radius, radius);
    assert_eq!(home.clock(), clock);
}
