//! A piece of cliff that time has worked on, in the running world: one
//! stands on it and under it, and does not walk through it.

use tc_coords::{LocalFrame, WorldPos};
use tc_render::{BackendChoice, OffscreenTarget};
use tc_worldgen::PatchId;
use tc_worldgen::cube::Face;
use terracognita::camera::{Camera, EYE_HEIGHT, Input};
use terracognita::{config::Config, headless, planet::PlanetWorld, planet::streaming_settings};

#[test]
fn one_walks_on_cliffs_and_under_them() {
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
    let mut settings = streaming_settings(&planet, &terrain);
    settings.max_level = 15;
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        9.0,
    );
    let wall = world
        .planet
        .wall_in(PatchId {
            face: Face::ALL[1],
            level: 13,
            x: 427,
            y: 6390,
        })
        .expect("a cliff stands there");
    let up = wall.middle().normalize();
    world.settle(&gpu, WorldPos(wall.middle() + up * 60.0));

    // Look for a place where one can stand both under a roof and on it.
    let [along, out, _] = wall.ways;
    let (mut both, mut barred) = (None, None);
    for k in 0..60 * 80 {
        let (a, b) = (f64::from(k % 60) - 30.0, f64::from(k / 60) - 30.0);
        let spot = wall.middle() + along * a + out * b;
        let up = spot.normalize();
        let on = |height: f64| WorldPos(up * (world.planet.radius + height));
        let high = spot.length() - world.planet.radius + 45.0;
        let top = high - (world.place(on(high)).height - EYE_HEIGHT);
        for down in 4..30 {
            let place = world.place(on(top - f64::from(down)));
            if place.wall {
                barred.get_or_insert(on(top - f64::from(down)));
            } else if (EYE_HEIGHT - 0.3..6.0).contains(&place.height) && both.is_none() {
                both = Some((
                    on(top),
                    on(top - f64::from(down) - place.height + EYE_HEIGHT),
                ));
            }
        }
    }
    let (over, under) = both.expect("a roof one can stand under");
    println!(
        "roof {:.1} m above the floor",
        over.0.length() - under.0.length()
    );
    assert!(
        world.ground_note(over).contains("overhang"),
        "{}",
        world.ground_note(over)
    );
    assert!(!world.place(under).wall && barred.is_some());

    // Walking on for ten seconds from under the roof, whichever way, one
    // never ends up inside rock nor on top of the roof at a stroke.
    for turn in 0..8 {
        let frame = LocalFrame::on_sphere(under.0.normalize(), world.planet.radius);
        let mut camera = Camera::new(&frame, under, 45.0 * f64::from(turn), 0.0, 5.0);
        let ahead = Input {
            forward: 1.0,
            ..Input::default()
        };
        let mut last = camera.pos.0.length();
        for _ in 0..600 {
            camera.walk(&ahead, 1.0 / 60.0, world.planet.gravity, |p| world.place(p));
            let now = camera.pos.0.length();
            let place = world.place(camera.pos);
            assert!(!place.wall, "in the rock, going {turn}");
            assert!(
                now - last < 1.0,
                "thrown up {:.1} m, going {turn}",
                now - last
            );
            last = now;
        }
    }
}
