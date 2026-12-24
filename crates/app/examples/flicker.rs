//! Measures how much shadows flicker: the same view in a wood, frame after
//! frame, with and without shadows. Flicker is the way a pixel's brightness
//! goes in under half a second, less how far it gets: what brightens or darkens
//! steadily does not count, what blinks does.
//! `cargo run --release --example flicker`

use tc_coords::LocalFrame;
use tc_render::{BackendChoice, OffscreenTarget};
use terracognita::config::Config;
use terracognita::headless;
use terracognita::planet::{PlanetWorld, Wood, streaming_settings};

const SIZE: (u32, u32) = (480, 270);
const FRAMES: usize = 9;

fn main() -> Result<(), String> {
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
        config.sea.wind,
    );
    world.squares = config.ground.squares;
    world.look = tc_render::LOOKS.len() - 1;
    // The eye and the glow would spread one change over the whole picture.
    world.exposure = tc_render::Exposure {
        glow: 0.0,
        adapt: 0.0,
    };
    let camera = world.find_wood(Wood::Dense).ok_or("no wood found")?;
    let up = camera.pos.0.normalize();
    world.set_clock(world.clock_when(up, 0.8, true));
    let frame = LocalFrame::on_sphere(up, world.planet.radius);
    for (walk, shadows) in [(false, 0.0), (false, 1.0)] {
        let start = std::time::Instant::now();
        world.shading = tc_render::Shading {
            shadows,
            ..config.shading()
        };
        let mut pictures = Vec::new();
        for i in 0..FRAMES {
            world.time = 100.0 + i as f64 / 20.0;
            let mut here = camera.clone();
            if walk {
                here.pos = here.pos.offset(frame.east * (i as f64 * 1.4 / 20.0));
            }
            let view = here.view(up, 60.0);
            pictures.push(headless::draw_planet(&gpu, &mut world, &view, SIZE)?);
        }
        let light = |p: &[u8]| p[..3].iter().map(|v| f64::from(*v)).sum::<f64>() / 3.0;
        let (mut sum, mut strong) = (0.0, 0usize);
        let n = pictures[0].len() / 4;
        for k in 0..n {
            let at: Vec<f64> = pictures.iter().map(|p| light(&p[k * 4..])).collect();
            let way: f64 = at.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
            let back = way - (at[FRAMES - 1] - at[0]).abs();
            sum += back;
            strong += usize::from(back > 12.0);
        }
        println!(
            "{} shadows {shadows}: {:.3} of 255 on average, {:.3}% of pixels by more than 12 ({:.0} s)",
            if walk { "walking" } else { "standing" },
            sum / n as f64,
            100.0 * strong as f64 / n as f64,
            start.elapsed().as_secs_f32()
        );
    }
    Ok(())
}
