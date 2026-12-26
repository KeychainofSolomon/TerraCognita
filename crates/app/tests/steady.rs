//! How the ground holds in the running world: fed by its own weather.

use glam::DVec3;
use tc_coords::WorldPos;
use tc_render::{Asked, BackendChoice, OffscreenTarget};
use terracognita::{config::Config, headless, planet::PlanetWorld, planet::streaming_settings};

/// On a steep, green hillside: rain that was asked for soaks the ground and
/// is named as what weakens it; clear weather is not; and level ground is
/// firm in either.
#[test]
fn rain_weakens_a_green_hillside() {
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
    let planet = config.world();
    let settings = streaming_settings(&planet, &config.terrain);
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        9.0,
    );
    let place = |steep: bool| {
        (0..400_000u32)
            .find_map(|i| {
                let y = 1.0 - 2.0 * (f64::from(i) + 0.5) / 400_000.0;
                let turn = f64::from(i) * 2.399_963_229_728_653;
                let ring = (1.0 - y * y).sqrt();
                let up = DVec3::new(ring * turn.cos(), y, ring * turn.sin());
                let height = world.planet.height(up, 30.0).value;
                if !(20.0..1500.0).contains(&height) {
                    return None;
                }
                let c =
                    tc_worldgen::biome::climate(up.as_vec3(), height as f32, world.planet.pull());
                let lean = world.planet.shape(up).lean;
                let wanted = if steep {
                    (0.5..0.65).contains(&lean)
                } else {
                    lean < 0.03
                };
                (wanted && c.growth() > 0.4 && c.warmth > 12.0)
                    .then(|| WorldPos(up * (world.planet.radius + height + 2.0)))
            })
            .expect("such a place")
    };
    let (hill, plain) = (place(true), place(false));
    world.asked = Asked::Clear;
    let (dry, level) = (world.ground_note(hill), world.ground_note(plain));
    world.asked = Asked::Rain;
    // The kept answer is not given for another weather.
    let wet = world.ground_note(hill);
    println!(
        "dry: {dry}\nwet: {wet}\nlevel: {level}\nlevel, wet: {}",
        world.ground_note(plain)
    );
    assert!(
        !dry.contains("water") && wet.contains("weakened by water"),
        "{dry} / {wet}"
    );
    assert!(level.contains("firm") && world.ground_note(plain).contains("firm"));

    world.asked = Asked::AsItComes;
    let start = std::time::Instant::now();
    for i in 0..200 {
        let aside = DVec3::new(0.0, 0.0, f64::from(i) * 3.0);
        assert!(!world.ground_note(WorldPos(hill.0 + aside)).is_empty());
    }
    println!("one answer: {:.2} ms", start.elapsed().as_secs_f64() * 5.0);
}
