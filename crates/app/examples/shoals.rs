//! The net of light on the bed of shallow sea: looks down into it by day, from the
//! beach that is nearest to the first places to stand.
//! `cargo run --release --example shoals -- FOLDER [width]`

use glam::DVec3;
use tc_coords::{LocalFrame, WorldPos};
use tc_render::{BackendChoice, OffscreenTarget};
use terracognita::camera::Camera;
use terracognita::config::Config;
use terracognita::headless;
use terracognita::planet::{PlanetWorld, streaming_settings};

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let folder = args.next().ok_or("where to?")?;
    let wide: u32 = args.next().and_then(|w| w.parse().ok()).unwrap_or(640);
    let size = (wide, wide * 9 / 16);
    let config = Config::default();
    let gpu = headless::open(BackendChoice::Vulkan, false)?;
    let planet = config.world();
    let settings = streaming_settings(&planet, &config.terrain);
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        2.0,
    );
    world.squares = config.ground.squares;
    world.exposure = config.exposure();
    world.clouds = 0.0;
    world.skip.clouds = true;
    let radius = world.planet.radius;
    // Warm water between one metre and two and a half deep, on a gentle bed.
    let deep = |world: &PlanetWorld, d: DVec3| world.planet.height(d, 4.0).value;
    let shore = world.viewpoints[5].camera.pos.0.normalize();
    let found = (0..400_000u32).find_map(|k| {
        let (turn, out) = (f64::from(k) * 2.39996, 400.0 * f64::from(k).sqrt());
        let frame = LocalFrame::on_sphere(shore, radius);
        let to = (frame.east * turn.cos() + frame.north * turn.sin()) * (out / radius);
        let d = (shore + to).normalize();
        let here = deep(&world, d);
        ((-2.4..-1.0).contains(&here) && d.y.abs() < 0.6).then_some((d, here))
    });
    let (up, here) = found.ok_or("no shallow water")?;
    println!(
        "{:.1} m deep, {:.0} km off",
        -here,
        up.distance(shore) * radius / 1000.0
    );
    world.set_clock(world.clock_when(up, 0.8, true));
    let frame = LocalFrame::on_sphere(up, radius);
    for (name, high, pitch) in [("wading", 1.7, -38.0), ("mast", 9.0, -40.0)] {
        for time in [900.0, 900.7] {
            world.time = time;
            let pos = WorldPos(up * (radius + high));
            let view = Camera::new(&frame, pos, 120.0, pitch, 1.0).view(up, 60.0);
            let picture = headless::draw_planet(&gpu, &mut world, &view, size)?;
            let path = format!("{folder}/shoal-{name}-{}.png", (time * 10.0) as u32 % 100);
            headless::save_png(std::path::Path::new(&path), size, &picture)?;
        }
        println!("{name}: done");
    }
    // A cliff that stands in the sea, with the sun on the water before it.
    let cliff = (0..400_000u32).find_map(|k| {
        let (turn, out) = (f64::from(k) * 2.39996, 300.0 * f64::from(k).sqrt());
        let frame = LocalFrame::on_sphere(shore, radius);
        let to = (frame.east * turn.cos() + frame.north * turn.sin()) * (out / radius);
        let d = (shore + to).normalize();
        if deep(&world, d) > -1.5 {
            return None;
        }
        (0..8).find_map(|n| {
            let frame = LocalFrame::on_sphere(d, radius);
            let a = std::f64::consts::FRAC_PI_4 * f64::from(n);
            let way = frame.east * a.sin() + frame.north * a.cos();
            let there = (d + way * (22.0 / radius)).normalize();
            (deep(&world, there) > 13.0).then_some((d, a.to_degrees()))
        })
    });
    let (up, heading) = cliff.ok_or("no cliff in the sea")?;
    println!("a cliff {:.0} km off", up.distance(shore) * radius / 1000.0);
    let frame = LocalFrame::on_sphere(up, radius);
    for high in [0.35, 0.7] {
        world.set_clock(world.clock_when(up, high, heading < 180.0));
        let pos = WorldPos(up * (radius + 2.5));
        let view = Camera::new(&frame, pos, heading, 8.0, 1.0).view(up, 60.0);
        let picture = headless::draw_planet(&gpu, &mut world, &view, size)?;
        let path = format!("{folder}/cliff-{}.png", (high * 100.0) as u32);
        headless::save_png(std::path::Path::new(&path), size, &picture)?;
    }
    Ok(())
}
