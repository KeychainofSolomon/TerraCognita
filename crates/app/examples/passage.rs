//! Walks up to the gate, through it, and back, as one would in the game, and
//! says how long each frame took beside the drawing: `cargo run --release
//! --example passage -- [FOLDER]`, with pictures if a folder is named.

use std::time::Instant;
use tc_render::{BackendChoice, OffscreenTarget};
use terracognita::camera::Camera;
use terracognita::config::Config;
use terracognita::headless;
use terracognita::passage::Passage;
use terracognita::planet::{PlanetWorld, streaming_settings};

const SIZE: (u32, u32) = (640, 360);

fn main() -> Result<(), String> {
    let folder = std::env::args().nth(1).map(std::path::PathBuf::from);
    if let Some(f) = &folder {
        std::fs::create_dir_all(f).map_err(|e| e.to_string())?;
    }
    let config = Config::default();
    tc_worldgen::rivers::keep_in(std::env::temp_dir().join("terracognita-rivers"));
    let gpu = headless::open(BackendChoice::Vulkan, false)?;
    let planet = config.world();
    let settings = streaming_settings(&planet, &config.terrain);
    let format = OffscreenTarget::FORMAT;
    let mut world = PlanetWorld::new(
        &gpu,
        format,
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
    let mut camera = world
        .gate_watch(
            tc_coords::WorldPos(glam::DVec3::Y * world.planet.radius),
            true,
        )
        .0
        .ok_or("no gate")?;
    let (mut passage, mut away) = (Passage::default(), None);
    let began = Instant::now();
    let (mut frame, mut slowest) = (0u32, 0.0f64);
    let (mut trips, mut leaves, mut told) = (0, false, false);
    let shot = |world: &mut PlanetWorld, camera: &Camera, name: &str| -> Result<(), String> {
        let Some(f) = &folder else { return Ok(()) };
        world.show(Default::default(), camera.pos);
        let up = camera.pos.0.normalize();
        let picture = headless::draw_planet(&gpu, world, &camera.view(up, 60.0), SIZE)?;
        headless::save_png(&f.join(format!("{name}.png")), SIZE, &picture)
    };
    println!(
        "{:.1} m from the gate",
        camera.pos.0.distance(world.gate().0)
    );
    while trips < 2 {
        let now = began.elapsed().as_secs_f64();
        if now > 6000.0 {
            return Err("nobody came through".into());
        }
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        world.time = now;
        let start = Instant::now();
        world.update(&gpu, camera.pos, now);
        world.beasts(
            &gpu,
            camera.pos,
            camera.forward(camera.pos.0.normalize()),
            now,
        );
        let gone = passage.tend(
            &gpu,
            format,
            &mut encoder,
            &mut world,
            &mut away,
            &mut camera,
            &config.terrain,
            now,
        );
        let took = start.elapsed().as_secs_f64() * 1000.0;
        gpu.queue.submit([encoder.finish()]);
        let _ = gpu
            .device
            .poll(tc_render::wgpu::PollType::wait_indefinitely());
        if frame > 30 && took > slowest {
            slowest = took;
            println!("frame {frame}: {took:.1} ms beside the drawing");
        }
        if let Some(note) = gone {
            trips += 1;
            println!(
                "frame {frame}, {now:.0} s: {note}; {:.2} m from this gate",
                camera.pos.0.distance(world.gate().0)
            );
            shot(&mut world, &camera, &format!("{trips}-out"))?;
            slowest = 0.0;
        }
        // Some metres off he waits till the far side is painted, then walks in.
        let up = camera.pos.0.normalize();
        let to = world.gate().0 - camera.pos.0;
        let level = (to - up * to.dot(up)).normalize();
        if gone.is_some() {
            (leaves, told) = (true, false);
        }
        leaves &= to.length() < 4.0;
        if leaves {
            camera.pos = camera.pos.offset(level * -0.05);
        } else if passage.is_open() {
            if !std::mem::replace(&mut told, true) {
                println!("frame {frame}, {now:.0} s: the far side is painted");
                shot(&mut world, &camera, &format!("{trips}-before"))?;
            }
            camera.pos = camera.pos.offset(level * 0.03);
        }
        frame += 1;
    }
    Ok(())
}
