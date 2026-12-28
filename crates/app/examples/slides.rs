//! Does the pattern of ground and water stay where it is when the camera flies
//! on? Looks straight down from one place and from a second a little further,
//! and finds by how many pixels the picture has moved: it must be as many as the
//! camera has. `cargo run --release --example slides`

use glam::DVec3;
use tc_coords::LocalFrame;
use tc_render::{BackendChoice, OffscreenTarget};
use terracognita::camera::Camera;
use terracognita::config::Config;
use terracognita::headless;
use terracognita::planet::{PlanetWorld, streaming_settings};

const SIZE: (u32, u32) = (320, 320);
/// Pixels that the camera moves on, to the right.
const STEP: i32 = 24;

fn main() -> Result<(), String> {
    let config = Config::default();
    let gpu = headless::open(BackendChoice::Vulkan, false)?;
    let planet = config.world();
    let mut settings = streaming_settings(&planet, &config.terrain);
    settings.max_level = settings.max_level.min(16);
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        config.sea.wind,
    );
    world.squares = config.ground.squares;
    world.exposure = tc_render::Exposure {
        glow: 0.0,
        adapt: 0.0,
    };
    world.shading.mist = 0.0;
    world.skip.clouds = true;
    world.skip.plants = true;
    world.clouds = 0.0;
    world.time = 900.0;
    let radius = world.planet.radius;
    let (land, sea) = (
        world.viewpoints[4].camera.pos.0,
        world.viewpoints[5].camera.pos.0,
    );
    let shore = LocalFrame::on_sphere(sea.normalize(), radius);
    // Where, how high, and whether a line of 1024 m lies between.
    let out = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
        .map(|(e, n)| (sea + (shore.east * e + shore.north * n) * 6000.0).normalize())
        .into_iter()
        .min_by(|a, b| {
            world
                .planet
                .height(*a, 100.0)
                .value
                .total_cmp(&world.planet.height(*b, 100.0).value)
        })
        .ok_or("no sea")?;
    let mut wrong = 0;
    for (name, up, height) in [
        ("land", land.normalize(), 150.0),
        ("land", land.normalize(), 1500.0),
        ("sea", out, 60.0),
        ("sea", out, 250.0),
    ] {
        for over_a_line in [false, true] {
            let frame = LocalFrame::on_sphere(up, radius);
            let wide = 2.0 * height * (30.0f64).to_radians().tan() / f64::from(SIZE.1);
            let ground = world.planet.height(up, 20.0).value.max(0.0);
            let mut from = frame.at(0.0, 0.0, ground + height).0;
            let step = frame.east * (wide * f64::from(STEP));
            // To just before the line, along x or z, whichever the step crosses.
            let axis = if step.x.abs() > step.z.abs() {
                DVec3::X
            } else {
                DVec3::Z
            };
            let (at, by) = (from.dot(axis), step.dot(axis));
            let line = (at / 1024.0).floor() * 1024.0 + if over_a_line { 0.0 } else { 512.0 };
            from += frame.east * ((line - 0.5 * by - at) / frame.east.dot(axis));
            let look = |pos: DVec3| Camera::new(&frame, tc_coords::WorldPos(pos), 0.0, -89.99, 1.0);
            world.set_clock(world.clock_when(up, 0.6, true));
            let mut shots = Vec::new();
            for pos in [from, from + step] {
                let view = look(pos).view(up, 60.0);
                let picture = headless::draw_planet(&gpu, &mut world, &view, SIZE)?;
                shots.push(
                    picture
                        .chunks(4)
                        .map(|p| f64::from(p[0]) + f64::from(p[1]) + f64::from(p[2]))
                        .collect::<Vec<f64>>(),
                );
            }
            let (moved, alike) = shift(&shots[0], &shots[1]);
            let good = (moved + STEP).abs() <= 1 && alike > 0.5;
            wrong += u32::from(!good);
            println!(
                "{name}, {height:>5} m, {}: moved {moved:>4} px and should {:>4}, alike {alike:.2}  {}",
                if over_a_line {
                    "over a line "
                } else {
                    "between them"
                },
                -STEP,
                if good { "good" } else { "SLIDES" }
            );
        }
    }
    if wrong > 0 {
        return Err(format!("{wrong} patterns move with the camera"));
    }
    Ok(())
}

/// By how many pixels to the side the second is like the first, and how much:
/// 1 for the same picture.
fn shift(a: &[f64], b: &[f64]) -> (i32, f64) {
    let (w, h) = (SIZE.0 as i32, SIZE.1 as i32);
    (-2 * STEP..=2 * STEP)
        .map(|s| {
            let (mut n, mut sa, mut sb, mut saa, mut sbb, mut sab) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            for y in 40..h - 40 {
                for x in 60..w - 60 {
                    let p = a[(y * w + x) as usize];
                    let q = b[(y * w + x + s) as usize];
                    n += 1.0;
                    sa += p;
                    sb += q;
                    saa += p * p;
                    sbb += q * q;
                    sab += p * q;
                }
            }
            let top = sab - sa * sb / n;
            let under = ((saa - sa * sa / n) * (sbb - sb * sb / n)).sqrt();
            (s, top / under.max(1.0e-9))
        })
        .max_by(|p, q| p.1.total_cmp(&q.1))
        .unwrap_or((0, 0.0))
}
