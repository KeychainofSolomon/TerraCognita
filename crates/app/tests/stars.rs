//! The stars as they are drawn against the stars as they are told: each of the
//! brightest must stand in the picture where `heavens/stars.rs` has it, at every hour and
//! from every place, or nobody could steer by them.

use glam::DVec3;
use tc_coords::{LocalFrame, WorldPos};
use tc_render::{BackendChoice, OffscreenTarget};
use tc_worldgen::Planet;
use tc_worldgen::heavens::stars::seen;
use terracognita::camera::Camera;
use terracognita::star_chart::in_picture;
use terracognita::{headless, planet::PlanetWorld};

const SIZE: (u32, u32) = (960, 720);

#[test]
fn stars_stand_where_the_chart_has_them() {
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
    let config = terracognita::config::Config::default();
    let settings = terracognita::planet::streaming_settings(&planet, &config.terrain);
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        0.0,
    );
    world.clouds = 0.0;
    world.shading = tc_render::Shading::NONE;
    world.retro = None;
    world.look = tc_render::LOOKS
        .iter()
        .position(|l| l.name == "Gloaming")
        .expect("the look");
    let aspect = f64::from(SIZE.0) / f64::from(SIZE.1);
    let (mut asked, mut found, mut beside) = (0usize, 0usize, 0usize);
    for (n, up) in [
        DVec3::new(0.3, 0.1, 0.9),
        DVec3::new(-0.6, 0.62, 0.5),
        DVec3::new(0.4, -0.55, -0.7),
    ]
    .into_iter()
    .enumerate()
    {
        let up = up.normalize();
        // Two hours of a night, some months from each other.
        for (days, hour) in [(20.0, -0.40), (150.0, -0.30)] {
            world.set_clock((days + n as f64) * 86_164.0);
            // (The sun as deep as that; without a word on moons.)
            let mut clock = world.clock();
            while world.heavens.sun_at(clock).dot(up) > hour {
                clock += 300.0;
            }
            world.set_clock(clock);
            let frame = LocalFrame::on_sphere(up, world.planet.radius);
            let eye = WorldPos(up * (world.planet.radius + 2000.0));
            let camera = Camera::new(&frame, eye, 70.0 * n as f64 + days, 40.0, 1.0);
            let view = camera.view(up, 60.0);
            let pixels = headless::draw_sky(&gpu, &mut world, &view, SIZE).unwrap();
            let light = |x: i64, y: i64| -> f64 {
                let x = x.clamp(0, i64::from(SIZE.0) - 1);
                let y = y.clamp(0, i64::from(SIZE.1) - 1);
                let k = (y as usize * SIZE.0 as usize + x as usize) * 4;
                pixels[k..k + 3].iter().map(|c| f64::from(*c)).sum()
            };
            for (k, star) in world.heavens.stars.all.iter().take(150).enumerate() {
                let to = world.heavens.star_at(star, clock);
                // (Not behind the haze low down, nor a moon.)
                let hidden = (world.sky.moons.iter())
                    .any(|m| (m.center - eye.0).normalize().angle_between(to) < 0.09);
                if seen(up, to).0 < 14.0 || hidden {
                    continue;
                }
                let Some([x, y]) = in_picture(&view, aspect, to) else {
                    continue;
                };
                let (x, y) = (x * f64::from(SIZE.0), y * f64::from(SIZE.1));
                if x < 12.0
                    || y < 12.0
                    || x > f64::from(SIZE.0) - 12.0
                    || y > f64::from(SIZE.1) - 12.0
                {
                    continue;
                }
                // Whether something shines right there: brighter by far than what is round
                // about. And, to know what chance alone would give, some way beside it.
                let shines = |x: f64, y: f64| -> bool {
                    let (cx, cy) = (x.floor() as i64, y.floor() as i64);
                    let mut best: f64 = 0.0;
                    let mut round = Vec::new();
                    for dy in -8..=8i64 {
                        for dx in -8..=8i64 {
                            let own = light(cx + dx, cy + dy);
                            round.push(own);
                            let off =
                                ((cx + dx) as f64 + 0.5 - x).hypot((cy + dy) as f64 + 0.5 - y);
                            if off < 1.3 {
                                best = best.max(own);
                            }
                        }
                    }
                    round.sort_by(f64::total_cmp);
                    best > round[round.len() / 2] + 90.0
                };
                asked += 1;
                if shines(x, y) {
                    found += 1;
                } else {
                    println!(
                        "not there: {} ({:.1}), {:.0} degrees high",
                        world.heavens.stars.name(k),
                        star.bright,
                        seen(up, to).0
                    );
                }
                beside += usize::from(shines(x + 9.0, y)) + usize::from(shines(x, y - 9.0));
            }
        }
    }
    // And the light that stands in no chart: blue, where it is told to be, both on its way
    // and while it hangs; and in no list.
    use tc_worldgen::heavens::stranger::Stranger;
    let gate = world.planet.gate().up;
    let it = Stranger::new(&world.heavens, gate);
    let day = world.heavens.settings.day;
    let up = (gate - DVec3::Y.cross(gate).normalize() * 0.45).normalize();
    let halt = (0..200)
        .filter_map(|k| it.halt((f64::from(k) + 0.5) * 3.3 * day))
        .find(|h| {
            [-6000.0, 0.0]
                .iter()
                .all(|t| world.heavens.sun_at(h + t).dot(up) < -0.3)
        })
        .expect("a halt by night");
    let mut blue = true;
    for t in [-6000.0, 0.0] {
        world.set_clock(halt + t);
        let eye = WorldPos(up * (world.planet.radius + 2000.0));
        let to = (it.at(halt + t).at - eye.0).normalize();
        assert!(to.dot(up) > 0.2, "low: {}", to.dot(up));
        let frame = LocalFrame::on_sphere(up, world.planet.radius);
        let yaw = to.dot(frame.east).atan2(to.dot(frame.north)).to_degrees();
        let high = to.dot(up).asin().to_degrees() - 8.0;
        let view = Camera::new(&frame, eye, yaw, high, 1.0).view(up, 60.0);
        let pixels = headless::draw_sky(&gpu, &mut world, &view, SIZE).unwrap();
        let [x, y] = in_picture(&view, aspect, to).expect("in the picture");
        let at = ((y * f64::from(SIZE.1)) as usize * SIZE.0 as usize
            + (x * f64::from(SIZE.0)) as usize)
            * 4;
        let [r, g, b] = [0, 1, 2].map(|c| i32::from(pixels[at + c]));
        println!("the blue one: {r} {g} {b}");
        blue &= b > 170 && b > r + 60 && b > g + 25;
    }
    assert!(blue, "it is not blue");
    println!(
        "{found} of {asked} stars shine where they are told; of {} places beside them {beside}",
        2 * asked
    );
    assert!(asked > 60, "{asked}");
    assert!(found * 100 >= asked * 95, "{found} of {asked}");
    assert!(beside * 100 <= 2 * asked * 15, "{beside}");
}
