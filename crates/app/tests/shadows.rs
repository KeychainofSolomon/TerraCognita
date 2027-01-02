//! The land's shadows, as drawn, against plain geometry.

use glam::{DVec2, DVec3};
use tc_coords::LocalFrame;
use tc_render::{BackendChoice, OffscreenTarget, Shading};
use tc_streaming::Settings;
use tc_worldgen::Planet;
use terracognita::camera::Camera;
use terracognita::{headless, planet::PlanetWorld};

const SIZE: (u32, u32) = (600, 600);

#[test]
fn mountains_throw_shadows_as_long_as_geometry_says() {
    let choice = match std::env::var("TC_TEST_BACKEND").as_deref() {
        Ok("vulkan") => BackendChoice::Vulkan,
        Ok("dx12") => BackendChoice::Dx12,
        _ => BackendChoice::Auto,
    };
    let gpu = match headless::open(choice, choice != BackendChoice::Auto) {
        Ok(g) => g,
        Err(e) if std::env::var_os("TC_REQUIRE_GPU").is_none() => {
            eprintln!("SKIPPED, no graphics device: {e}");
            return;
        }
        Err(e) => panic!("{e}"),
    };
    let planet = Planet::new(1, tc_coords::EARTH_RADIUS, 0.0, tc_worldgen::gravity::EARTH);
    let settings = Settings {
        max_level: 16,
        quality: 3.5,
        max_patches: 6000,
        workers: 2,
        settle_in: || {},
    };
    let config = terracognita::config::Config::default();
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet.clone(),
        settings,
        config.heavens(),
        config.sky.size,
        0.0,
    );
    world.clouds = 0.0;
    if std::env::var_os("TC_SHADOW_NO_AIR").is_some() {
        world.skip.air = true;
    }
    world.exposure = tc_render::Exposure {
        glow: 0.0,
        adapt: 0.0,
    };
    // One of the greatest mountains of seed 1, seen from straight above.
    let peak = DVec3::new(0.9153, -0.0341, -0.4014).normalize();
    let r = planet.radius;
    let frame = LocalFrame::on_sphere(peak, r);
    let top = planet.height(peak, 200.0).value;
    let eye = frame.at(0.0, 0.0, top + 14.0e3);
    let camera = Camera::new(&frame, eye, 0.0, -90.0, 1.0);
    let view = camera.view(frame.up, 60.0);

    // The picture's own directions.
    let across = view.forward.cross(view.up).normalize();
    let over_it = across.cross(view.forward);

    for height in [0.12, 0.25] {
        world.set_clock(world.clock_when(peak, height, false));
        let sun = world.sun;
        let mut picture = |shadows: f32| {
            world.shading = Shading {
                shadows,
                ..Shading::NONE
            };
            headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap()
        };
        let (with, without) = (picture(1.0), picture(0.0));

        // Whether a place lies in the shade: walk towards the sun in short steps.
        let shaded = |spot: DVec3| -> Option<bool> {
            let up = spot.normalize();
            let ground = planet.height(up, 60.0);
            if planet.normal(up, ground).dot(sun) < 0.05 {
                return None; // turned away from the sun: dark in any case
            }
            let from = up * (r + ground.value.max(0.0) + 1.0);
            // Leave out the soft rims, where either answer is right.
            let mut closest = f64::MAX;
            let mut t = 60.0;
            while t < 1.2e5 {
                let p = from + sun * t;
                let over = p.length() - r;
                if over > 12_000.0 {
                    break;
                }
                let gap = over - planet.height(p.normalize(), 60.0).value.max(0.0);
                closest = closest.min(gap / t);
                t += 60.0 + t * 0.01;
            }
            (closest.abs() > 0.045).then_some(closest < 0.0)
        };
        let (mut right, mut wrong, mut dark) = (0, 0, 0);
        // Of the wrong ones: shade drawn where there is none, and none
        // drawn where there is; and how dark each was drawn, in a row.
        let (mut too_dark, mut too_light) = (0, 0);
        let mut how = String::new();
        let wide = (0.5 * 60.0f64.to_radians()).tan();
        for y in (20..580).step_by(16) {
            for x in (20..580).step_by(16) {
                let at = DVec2::new(f64::from(x) + 0.5, f64::from(y) + 0.5) / 300.0 - 1.0;
                // Where the line of sight meets the ground.
                let dir = (view.forward + across * at.x * wide - over_it * at.y * wide).normalize();
                let mut t = 0.0;
                for _ in 0..60 {
                    let p = eye.0 + dir * t;
                    t += (p.length() - r - planet.height(p.normalize(), 60.0).value.max(0.0)) * 0.8;
                }
                let Some(expected) = shaded(eye.0 + dir * t) else {
                    continue;
                };
                let i = (y as usize * SIZE.0 as usize + x as usize) * 4;
                // Small folds of the ground turn away from the sun as well.
                // They are blue with sky light, and cannot get darker.
                if without[i] <= without[i + 2] {
                    continue;
                }
                let sum = |p: &[u8]| p[i..i + 3].iter().map(|v| f32::from(*v)).sum::<f32>();
                let drawn = sum(&with) < 0.80 * sum(&without);
                dark += usize::from(expected);
                if drawn == expected {
                    right += 1;
                } else {
                    wrong += 1;
                    too_dark += usize::from(drawn);
                    too_light += usize::from(!drawn);
                    how += &format!(" {x},{y}:{:.2}", sum(&with) / sum(&without).max(1.0));
                }
            }
        }
        println!(
            "sun at sine {height}: {right} places right, {wrong} wrong, {dark} of them in shade"
        );
        println!(
            "  of the wrong: {too_dark} drawn in shade that stand in the sun, {too_light} drawn in \
             the sun that stand in shade; where, and how dark against unshaded:{how}"
        );
        assert!(dark > 20, "the test sees too little shade to mean anything");
        assert!(wrong * 100 <= 6 * (right + wrong));
    }
}
