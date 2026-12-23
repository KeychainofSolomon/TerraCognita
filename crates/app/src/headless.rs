//! Drawing without a window, for tests and screenshots.

use crate::config::Config;
use crate::planet::PlanetWorld;
use crate::scene::{TestScene, VIEWPOINTS};
use std::path::Path;
use tc_render::{BackendChoice, Gpu, OffscreenTarget, Precision, Renderer, SceneTarget, View};
use tc_streaming::Settings;
use tc_worldgen::Planet;

pub fn open(choice: BackendChoice, strict: bool) -> Result<Gpu, String> {
    Gpu::open::<std::sync::Arc<winit::window::Window>>(choice, strict, None).map(|(g, _)| g)
}

/// Draws one picture and returns it as rows of RGBA bytes.
pub fn draw(
    gpu: &Gpu,
    scene: &TestScene,
    view: &View,
    size: (u32, u32),
    precision: Precision,
) -> Result<Vec<u8>, String> {
    let target = OffscreenTarget::new(gpu, size);
    let mut renderer = Renderer::new(gpu, OffscreenTarget::FORMAT);
    let mut scene_target = SceneTarget::new(gpu, OffscreenTarget::FORMAT);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    renderer.draw(
        gpu,
        &mut scene_target,
        &mut encoder,
        &target.view,
        size,
        view,
        &scene.frame,
        scene.sun,
        &scene.objects,
        precision,
    );
    gpu.queue.submit([encoder.finish()]);
    target.read(gpu)
}

/// Draws one picture of a planet, once all its ground is ready.
pub fn draw_planet(
    gpu: &Gpu,
    world: &mut PlanetWorld,
    view: &View,
    size: (u32, u32),
) -> Result<Vec<u8>, String> {
    let target = OffscreenTarget::new(gpu, size);
    let mut scene_target = SceneTarget::new(gpu, OffscreenTarget::FORMAT);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    world.settle(gpu, view.pos);
    let patches = world.draw_list();
    let (radius, conditions) = (world.planet.radius, world.conditions(view.pos));
    world.renderer.draw(
        gpu,
        &mut scene_target,
        &mut encoder,
        &target.view,
        size,
        view,
        radius,
        &conditions,
        &patches,
    );
    gpu.queue.submit([encoder.finish()]);
    target.read(gpu)
}

/// The same picture without any ground.
pub fn draw_sky(
    gpu: &Gpu,
    world: &mut PlanetWorld,
    view: &View,
    size: (u32, u32),
) -> Result<Vec<u8>, String> {
    let target = OffscreenTarget::new(gpu, size);
    let mut scene_target = SceneTarget::new(gpu, OffscreenTarget::FORMAT);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let (radius, conditions) = (world.planet.radius, world.conditions(view.pos));
    world.renderer.draw(
        gpu,
        &mut scene_target,
        &mut encoder,
        &target.view,
        size,
        view,
        radius,
        &conditions,
        &[],
    );
    gpu.queue.submit([encoder.finish()]);
    target.read(gpu)
}

/// Saves a picture of every planet viewpoint into `folder`.
pub fn planet_screenshots(
    gpu: &Gpu,
    planet: Planet,
    settings: Settings,
    config: &Config,
    folder: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let fov = config.camera.field_of_view;
    let mut world = PlanetWorld::new(
        gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        config.sea.wind,
    );
    for i in 0..world.viewpoints.len() {
        let start = std::time::Instant::now();
        let mut camera = world.viewpoints[i].camera.clone();
        let mut fov = fov;
        if world.viewpoints[i].name == crate::planet::MOON_WATCH {
            // The moon through the telescope.
            let (watch, clock) = world.moon_watch();
            world.set_clock(clock);
            camera = watch;
            fov = 8.0;
        }
        let view = camera.view(world.place(camera.pos).up, fov);
        let pixels = draw_planet(gpu, &mut world, &view, (1600, 900))?;
        let name = format!("planet-{}-view-{}.png", planet.seed, i + 1);
        save_png(&folder.join(&name), (1600, 900), &pixels)?;
        tracing::info!(
            "saved {name}: {} patches kept, {} drawn, {:.2} s",
            world.patches_kept(),
            world.renderer.patches_drawn(),
            start.elapsed().as_secs_f32()
        );
    }
    Ok(())
}

/// Saves a picture of every test scene viewpoint into `folder`.
pub fn screenshots(gpu: &Gpu, scene: &TestScene, fov: f32, folder: &Path) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let size = (1600, 900);
    let mut shots: Vec<_> = (0..VIEWPOINTS.len())
        .map(|i| (format!("test-{}.png", i + 1), i, Precision::CameraRelative))
        .collect();
    shots.push(("test-1-precision-problem.png".into(), 0, Precision::Naive));
    for (name, i, precision) in shots {
        let view = VIEWPOINTS[i].camera(&scene.frame).view(scene.frame.up, fov);
        let pixels = draw(gpu, scene, &view, size, precision)?;
        save_png(&folder.join(&name), size, &pixels)?;
        tracing::info!("saved {name}");
    }
    Ok(())
}

fn save_png(path: &Path, size: (u32, u32), pixels: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(file), size.0, size.1);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(pixels).map_err(|e| e.to_string())
}
