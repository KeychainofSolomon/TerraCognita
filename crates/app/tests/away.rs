//! To the follower and back.

mod steps;

use steps::next;
use tc_coords::WorldPos;
use tc_render::{BackendChoice, OffscreenTarget};
use terracognita::away::{self, Away, Made};
use terracognita::passage::Passage;
use terracognita::{config::Config, headless, planet::PlanetWorld};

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
    next("the world");
    let planet = config.world();
    let mut settings = terracognita::planet::streaming_settings(&planet, &terrain);
    settings.max_level = 8;
    next("the drawing of it");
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

    let format = OffscreenTarget::FORMAT;
    next("the moon as a world");
    let made = Made::new(&gpu, format, away::going(&world, 2, &terrain), 2);
    let mut away = Away::to(&gpu, format, &mut world, made);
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
    next("the moon's ground");
    let ground = headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap();
    assert!(
        bright(&ground) > 2_000,
        "ground in the sun: {}",
        bright(&ground)
    );

    let from = WorldPos(sight.turn * (camera.pos.0 - sight.center));
    next("the planet's ground, from the moon");
    away.home.settle(&gpu, from);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    next("the planet's portrait");
    away.paint(&gpu, &mut encoder, &world, camera.pos, 1.0e7);
    gpu.queue.submit([encoder.finish()]);
    next("the moon with the planet over it");
    let with = headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap();
    let changed = ground
        .iter()
        .zip(&with)
        .filter(|(a, b)| a.abs_diff(**b) > 10)
        .count();
    assert!(changed > 1_000, "the planet hangs in the sky: {changed}");

    next("back by the gate");
    // Back by the gate: some steps from it the far ground is laid, and who
    // walks in stands beside the world's own gate, looking away from it.
    let (middle, _, [_, _, north]) = world.gate();
    let mut camera = camera;
    let (mut passage, mut kept) = (Passage::default(), Some(away));
    let (mut gone, mut painted) = (None, 0);
    for k in 0..6000 {
        let off = (3.0 - 0.05 * f64::from(k)).max(1.4);
        // He waits before the mouth until the far side is there.
        let off = if passage.is_open() { 1.1 } else { off };
        camera.pos = WorldPos(middle - north * off);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        gone = passage.tend(
            &gpu,
            format,
            &mut encoder,
            &mut world,
            &mut kept,
            &mut camera,
            &terrain,
            1.0e7,
        );
        if let Some(away) = &mut kept {
            away.paint(&gpu, &mut encoder, &world, camera.pos, 1.0e7);
        }
        gpu.queue.submit([encoder.finish()]);
        // Not one picture after the other without waiting: a slow card would
        // have thousands before it.
        let _ = gpu
            .device
            .poll(tc_render::wgpu::PollType::wait_indefinitely());
        if passage.painted() != painted {
            painted = passage.painted();
            next(format!("a side of what lies behind the gate, {painted}"));
        }
        if gone.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(gone.is_some(), "he came through");
    assert!(kept.is_none());
    let (middle, mouth, _) = world.gate();
    let from = camera.pos.0 - middle;
    assert!(
        (mouth..mouth + 1.0).contains(&from.length()),
        "beside the gate"
    );
    let up = camera.pos.0.normalize();
    assert!(camera.heading.dot(up).abs() < 1.0e-6, "on his feet");
    assert_eq!(world.moon, None);
    assert_eq!(world.planet.radius, radius);
}
