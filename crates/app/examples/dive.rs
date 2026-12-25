//! Pictures from under the sea, for judging it: `cargo run --release
//! --example dive -- 7 8:3:40`. Each is the number of a viewpoint counted
//! from 0, then, if wanted, metres to rise, a tilt and a turn in degrees.
//! They are saved as `dive-….raw`, 960 by 540 points of four bytes. With
//! `RETRO` set they have the program's main look. `near=moon jelly` looks for
//! something that swims and takes its picture.

use glam::DVec3;
use tc_coords::{LocalFrame, WorldPos};
use terracognita::camera::Camera;
use terracognita::{config::Config, headless, planet::PlanetWorld};

fn main() {
    let gpu = headless::open(tc_render::BackendChoice::Vulkan, false).expect("a graphics card");
    let c = Config::default();
    let planet = tc_worldgen::Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    let settings = terracognita::planet::streaming_settings(&planet, &c.terrain);
    let began = std::time::Instant::now();
    let format = tc_render::OffscreenTarget::FORMAT;
    let mut w = PlanetWorld::new(&gpu, format, planet, settings, c.heavens(), 4.0, 9.0);
    println!("ready in {:.1} s", began.elapsed().as_secs_f32());
    if std::env::var("RETRO").is_ok() {
        w.retro = Some(0);
        w.look = tc_render::RETRO[0].look;
    }
    w.time = 100.0;
    w.exposure = c.exposure();
    for a in std::env::args().skip(1) {
        if let Some(name) = a.strip_prefix("near=") {
            let Some(view) = near(&w, name) else {
                println!("no {name} was met");
                continue;
            };
            let picture =
                headless::draw_planet(&gpu, &mut w, &view, (960, 540)).expect("a picture");
            let file: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            std::fs::write(format!("/tmp/dive-near-{file}.raw"), picture).expect("saved");
            continue;
        }
        let n: Vec<f64> = a.split(':').map(|v| v.parse().expect("a number")).collect();
        let i = n[0] as usize;
        let start = w.viewpoints[i].camera.clone();
        let up = start.pos.0.normalize();
        let pos = WorldPos(start.pos.0 + up * n.get(1).copied().unwrap_or(0.0));
        let frame = LocalFrame::on_sphere(up, w.planet.radius);
        let ahead = start.forward(up);
        let yaw = ahead
            .dot(frame.east)
            .atan2(ahead.dot(frame.north))
            .to_degrees();
        let pitch = ahead.dot(up).asin().to_degrees();
        let camera = Camera::new(
            &frame,
            pos,
            yaw + n.get(3).copied().unwrap_or(0.0),
            n.get(2).copied().unwrap_or(pitch),
            1.0,
        );
        println!("{a}: {}: {}", w.viewpoints[i].name, w.biome(pos));
        let view = camera.view(up, 60.0);
        let picture = headless::draw_planet(&gpu, &mut w, &view, (960, 540)).expect("a picture");
        println!(
            "    {} living things in {} calls, {} patches",
            w.renderer.plants_drawn(),
            w.renderer.plant_calls(),
            w.renderer.patches_drawn()
        );
        std::fs::write(format!("/tmp/dive-{}.raw", a.replace(':', "_")), picture).expect("saved");
    }
}

/// A view of the first one of a kind that is met along a walk of the globe.
fn near(w: &PlanetWorld, name: &str) -> Option<tc_render::View> {
    use tc_worldgen::sea::{body::VARIANTS, dwellers::kinds, place::swimmers};
    let k = kinds().iter().position(|d| d.name == name)?;
    let kind = &kinds()[k];
    let depth = f64::from((kind.depth[1] * kind.depth[2].min(3000.0)).sqrt().max(3.0));
    for i in 0..30_000 {
        let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 30_000.0;
        let r = (1.0 - y * y).sqrt();
        let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
        let up = DVec3::new(r * c, y, r * s);
        if !(0.35..0.95).contains(&up.dot(w.sun)) {
            continue;
        }
        if w.planet.height(up, 100.0).value > -(depth + f64::from(kind.tallest) + 6.0) {
            continue;
        }
        let eye = up * (w.planet.radius - depth);
        let all = swimmers(&w.planet, eye, 23.0);
        let Some(p) = all.iter().find(|p| usize::from(p.shape) / VARIANTS == k) else {
            continue;
        };
        // Where the shader has it drift to by now.
        let (h, lot) = (f64::from(p.height), f64::from(p.tint * 0.99));
        let t = w.time % 4096.0 * std::f64::consts::TAU / 4096.0;
        let east = up.cross(DVec3::Y).normalize();
        let north = up.cross(east);
        let round = t * 65.0 + lot * 40.0;
        let foot = eye
            + glam::Vec3::from(p.offset).as_dvec3()
            + (east * round.cos() + north * (round * 2.0).sin() * 0.6) * (0.8 + h)
            + up * (0.35 * (t * 98.0 + lot * 25.0).sin() * (0.6 + h));
        let shown = h.min(5.0);
        let look_at = foot + up * (h - shown * 0.5);
        let away = shown * 1.15 + 0.15;
        let sunward = (w.sun - up * w.sun.dot(up)).normalize();
        let side = (sunward * -0.8 + up.cross(sunward) * 0.6 - up * 0.10).normalize();
        let mut from = look_at + side * away;
        // The eye stays under water.
        let over = from.length() - (w.planet.radius - 0.5);
        if over > 0.0 {
            from -= up * over;
        }
        println!(
            "{name}: {h:.1} m tall, {:.0} m down, {} others about",
            w.planet.radius - from.length(),
            all.len() - 1
        );
        let frame = LocalFrame::on_sphere(up, w.planet.radius);
        let ahead = (look_at - from).normalize();
        let yaw = ahead.dot(frame.east).atan2(ahead.dot(frame.north));
        let pitch = ahead.dot(up).asin().to_degrees();
        let camera = Camera::new(&frame, WorldPos(from), yaw.to_degrees(), pitch, 1.0);
        return Some(camera.view(up, 60.0));
    }
    None
}
