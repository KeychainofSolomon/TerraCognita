//! The land round caves that open to the sky, as it looks from a few metres
//! over it: `cargo run --release --example mouths -- FOLDER [HOW MANY] [LEAST
//! MOST]`, the last two for the year's warmth there. Each is drawn as it is,
//! and once without plants, so that it shows whose fault an odd shape is.

use glam::DVec3;
use tc_coords::LocalFrame;
use tc_render::{BackendChoice, OffscreenTarget};
use terracognita::camera::Camera;
use terracognita::config::Config;
use terracognita::headless;
use terracognita::planet::{PlanetWorld, streaming_settings};

const SIZE: (u32, u32) = (640, 360);

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |k: usize, or: f64| args.get(k).and_then(|a| a.parse().ok()).unwrap_or(or);
    let folder = std::path::PathBuf::from(args.first().ok_or("which folder?")?);
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let config = Config::default();
    tc_worldgen::rivers::keep_in(std::env::temp_dir().join("terracognita-rivers"));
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
        config.sea.wind,
    );
    world.squares = config.ground.squares;
    world.exposure = config.exposure();
    world.shading = config.shading();
    world.retro = Some(0);
    world.look = tc_render::RETRO[0].look;
    let mut seen = std::collections::HashSet::new();
    let mut drawn = 0;
    for n in 0..400_000u64 {
        let k = (n * 154_321 % 400_000) as f64;
        let high = 1.0 - 2.0 * (k + 0.5) / 400_000.0;
        let (turn, flat) = (k * 2.39996, (1.0 - high * high).sqrt());
        let up = DVec3::new(flat * turn.cos(), high, flat * turn.sin());
        let id = tc_worldgen::Planet::cave_square(up);
        if !seen.insert(id) {
            continue;
        }
        let warmth = f64::from(world.planet.makeup(up, 100.0)[0]);
        if !(number(2, -9.0)..number(3, 6.0)).contains(&warmth) {
            continue;
        }
        let Some(cave) = world.planet.cave_in(id) else {
            continue;
        };
        let Some(hall) = cave.halls.iter().find(|h| h.shape.open) else {
            continue;
        };
        let up = cave.world(hall.at).normalize();
        let radius = world.planet.radius;
        let frame = LocalFrame::on_sphere(up, radius);
        for (name, back, over, pitch) in [("over", 22.0, 14.0, -22.0), ("near", 13.0, 2.2, -6.0)] {
            let from = (up - frame.north * (back / radius)).normalize();
            let ground = world.planet.height(from, 0.6).value.max(0.0);
            let stand = LocalFrame::on_sphere(from, radius).at(0.0, 0.0, ground + over);
            let view = Camera::new(&frame, stand, 0.0, pitch, 1.0).view(up, 60.0);
            world.set_clock(world.clock_when(up, 0.6, true));
            for bare in [false, true] {
                world.skip.plants = bare;
                let picture = headless::draw_planet(&gpu, &mut world, &view, SIZE)?;
                let what = if bare { "bare" } else { "all" };
                let path = folder.join(format!("{drawn}-{name}-{what}.png"));
                headless::save_png(&path, SIZE, &picture)?;
            }
        }
        println!(
            "{drawn}: {:?}, {warmth:.0} C, at ({:.5}, {:.5}, {:.5})",
            cave.cause, up.x, up.y, up.z
        );
        drawn += 1;
        if drawn >= number(1, 3.0) as usize {
            break;
        }
    }
    Ok(())
}
