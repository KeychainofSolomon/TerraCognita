//! Drawing without a window, for tests and screenshots.

use crate::scene::{TestScene, VIEWPOINTS};
use std::path::Path;
use tc_render::{BackendChoice, Gpu, OffscreenTarget, Precision, Renderer, View};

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
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    renderer.draw(
        gpu,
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

/// Saves a picture of every viewpoint into `folder`.
pub fn screenshots(gpu: &Gpu, scene: &TestScene, fov: f32, folder: &Path) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let size = (1600, 900);
    let mut shots: Vec<_> = (0..VIEWPOINTS.len())
        .map(|i| (format!("view-{}.png", i + 1), i, Precision::CameraRelative))
        .collect();
    shots.push(("view-1-precision-problem.png".into(), 0, Precision::Naive));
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
