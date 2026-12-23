//! Draws a real planet and checks the picture.

use tc_coords::LocalFrame;
use tc_render::{BackendChoice, OffscreenTarget};
use tc_streaming::Settings;
use tc_worldgen::Planet;
use terracognita::camera::Camera;
use terracognita::{headless, planet::PlanetWorld};

const SIZE: (u32, u32) = (640, 360);

#[test]
fn globe_is_closed_and_surrounded_by_space() {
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
    let planet = Planet::new(1, tc_coords::EARTH_RADIUS, 0.0, 9.81);
    let settings = Settings {
        max_level: 18,
        quality: 3.5,
        max_patches: 6000,
        workers: 2,
    };
    let config = terracognita::config::Config::default();
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet.clone(),
        settings,
        config.heavens(),
        config.sky.size,
        9.0,
    );
    // Clouds hide ground and sky alike; this test is about the ground.
    world.clouds = 0.0;
    // Glow reaches beyond what glows, and the eye changes every pixel at once.
    world.exposure = tc_render::Exposure {
        glow: 0.0,
        adapt: 0.0,
    };
    let camera = world.viewpoints[0].camera.clone();
    let view = camera.view(world.place(camera.pos).up, 60.0);

    let empty = headless::draw_sky(&gpu, &mut world, &view, SIZE).unwrap();
    let full = headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap();

    // Looking down from any height, there must be ground in every single pixel.
    let foot = world.viewpoints[4].camera.pos.0;
    for height in [3.0, 40.0, 900.0, 15.0e3, 300.0e3] {
        // From very high up, a flatter view would show the planet's edge.
        let flat = if height > 1.0e5 { -62.0 } else { -45.0 };
        for pitch in [-88.0, flat] {
            let frame = LocalFrame::on_sphere(foot, foot.length());
            let camera = Camera::new(&frame, frame.at(0.0, 0.0, height), 70.0, pitch, 1.0);
            let view = camera.view(frame.up, 50.0);
            let sky = headless::draw_sky(&gpu, &mut world, &view, SIZE).unwrap();
            let ground = headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap();
            let holes = sky
                .chunks(4)
                .zip(ground.chunks(4))
                .filter(|(a, b)| a == b)
                .count();
            println!("from {height} m, {pitch} degrees: {holes} pixels without ground");
            assert!(
                holes <= 2,
                "{holes} holes from {height} m at {pitch} degrees"
            );
        }
    }

    // Pixels that the ground changed: one solid disc, without holes.
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
    let changed: Vec<bool> = empty
        .chunks(4)
        .zip(full.chunks(4))
        .map(|(a, b)| a != b)
        .collect();
    let (mut covered, mut holes) = (0, 0);
    for row in changed.chunks(w) {
        if let (Some(first), Some(last)) =
            (row.iter().position(|c| *c), row.iter().rposition(|c| *c))
        {
            covered += last - first + 1;
            holes += row[first..=last].iter().filter(|c| !**c).count();
        }
    }
    println!(
        "globe covers {:.1}% of the picture, {holes} unchanged pixels inside",
        100.0 * covered as f64 / (w * h) as f64
    );
    assert!((0.10..0.45).contains(&(covered as f64 / (w * h) as f64)));
    assert!(holes * 1000 <= covered, "{holes} holes in {covered} pixels");

    // A stormy sea, from the beach and from just above the water: no gaps
    // where waves cross from one patch to the next.
    world.wind = 25.0;
    let (beach, yaw) = world.beach;
    let there = LocalFrame::on_sphere(beach, planet.radius);
    let (s, c) = yaw.to_radians().sin_cos();
    let out = (beach + (there.north * c + there.east * s) * (9_000.0 / planet.radius)).normalize();
    for time in [10.0, 777.0] {
        world.time = time;
        let frame = LocalFrame::on_sphere(out, planet.radius);
        let camera = Camera::new(&frame, frame.at(0.0, 0.0, 40.0), yaw, -50.0, 1.0);
        let view = camera.view(frame.up, 60.0);
        let sky = headless::draw_sky(&gpu, &mut world, &view, SIZE).unwrap();
        let sea = headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap();
        let holes = sky
            .chunks(4)
            .zip(sea.chunks(4))
            .filter(|(a, b)| a == b)
            .count();
        println!("storm: {holes} pixels without water");
        assert!(holes <= 2, "{holes} holes in the sea");
    }

    // Every way of drawing the ground gives the same picture.
    world.clouds = 1.0;
    let camera = world.viewpoints[4].camera.clone();
    let view = camera.view(world.place(camera.pos).up, 60.0);
    let mut pictures = Vec::new();
    // The software renderer that stands in for a card on machines without
    // one crashes where tables are read from memory inside loops: when a
    // loop has ended for all pixels of a group it reads once more for the
    // first of them, which may not be ground at all. See CHANGELOG.md.
    let software = gpu.info.device_type == tc_render::wgpu::DeviceType::Cpu;
    for (name, way) in tc_render::WAYS {
        if software && !way.own_tables && !way.written_out {
            println!("{name}: left out on a software renderer");
            continue;
        }
        world.renderer.set_way(&gpu, way);
        pictures.push((
            name,
            headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap(),
        ));
    }
    let (_, first) = &pictures[0];
    for (name, picture) in &pictures {
        let far_off = first
            .iter()
            .zip(picture)
            .filter(|(a, b)| a.abs_diff(**b) > 6)
            .count();
        println!("{name}: {far_off} numbers differ");
        assert!(far_off < first.len() / 200, "{name}: {far_off} differ");
    }
}
