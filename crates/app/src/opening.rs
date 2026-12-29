//! The window from its first moment until there is a world to show in it.
//!
//! The world, and the programs with which the graphics card draws it, are made
//! on threads of their own. Meanwhile the window is alive: it can be moved,
//! resized and closed, and it says what is being done.

use crate::boot::{self, stage};
use crate::config::Config;
use crate::planet::{PlanetWorld, joined, streaming_settings};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tc_render::wgpu::{self, CurrentSurfaceTexture as Frame};
use tc_render::{Gpu, Overlay, ScreenDescriptor};
use winit::window::Window;

pub struct Opening {
    pub window: Arc<Window>,
    pub gpu: Gpu,
    pub surface: wgpu::Surface<'static>,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub panel_input: egui_winit::State,
    pub overlay: Overlay,
    began: Instant,
    fits: bool,
    coming: JoinHandle<PlanetWorld>,
}

/// Makes the world of these settings, and beside it what draws it.
pub fn make(gpu: &Gpu, format: wgpu::TextureFormat, config: &Config, wind: f64) -> PlanetWorld {
    std::thread::scope(|scope| {
        let drawing = scope.spawn(|| {
            stage("Teaching the graphics card its trade", || {
                PlanetWorld::drawing(gpu, format)
            })
        });
        let planet = stage("Raising the continents", || config.world());
        // The first time a world is seen its rivers are laid, which may take
        // half a minute.
        stage("Letting the rivers run", || planet.rivers().is_some());
        let settings = streaming_settings(&planet, &config.terrain);
        PlanetWorld::with_drawing(
            gpu,
            format,
            planet,
            settings,
            config.heavens(),
            config.sky.size,
            wind,
            Some(Box::new(|| {
                stage("Waiting for the graphics card", || joined(drawing))
            })),
        )
    })
}

impl Opening {
    pub fn new(
        window: Arc<Window>,
        gpu: Gpu,
        surface: wgpu::Surface<'static>,
        surface_config: wgpu::SurfaceConfiguration,
        panel_input: egui_winit::State,
        config: &Config,
        wind: f64,
    ) -> Self {
        let format = surface_config.format;
        let overlay = Overlay::new(&gpu, format);
        let (card, config) = (gpu.clone(), config.clone());
        let coming = std::thread::spawn(move || make(&card, format, &config, wind));
        Self {
            window,
            gpu,
            surface,
            surface_config,
            panel_input,
            overlay,
            began: Instant::now(),
            fits: false,
            coming,
        }
    }

    pub fn is_ready(&self) -> bool {
        self.coming.is_finished()
    }

    /// The world, waited for if need be, and all else that was opened.
    pub fn done(self) -> Result<(PlanetWorld, Opened), String> {
        let world = self
            .coming
            .join()
            .map_err(|_| "The world could not be made. See the log file.".to_string())?;
        tracing::info!("start: all, {:.1} s", self.began.elapsed().as_secs_f64());
        Ok((
            world,
            Opened {
                window: self.window,
                gpu: self.gpu,
                surface: self.surface,
                surface_config: self.surface_config,
                panel_input: self.panel_input,
                overlay: self.overlay,
            },
        ))
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            (self.surface_config.width, self.surface_config.height) = (width, height);
            self.fits = false;
        }
    }

    /// Draws what is to be seen until then: the name, what is being done, and a
    /// line that keeps moving.
    pub fn draw(&mut self) {
        // Some thirty times a second is plenty: the hands are needed elsewhere.
        std::thread::sleep(Duration::from_millis(30));
        if !self.fits {
            self.surface
                .configure(&self.gpu.device, &self.surface_config);
            self.fits = true;
        }
        let (Frame::Success(texture) | Frame::Suboptimal(texture)) =
            self.surface.get_current_texture()
        else {
            self.fits = false;
            return;
        };
        let raw = self.panel_input.take_egui_input(&self.window);
        let ctx = self.panel_input.egui_ctx().clone();
        let seconds = self.began.elapsed().as_secs_f32();
        let output = ctx.run_pass(raw, |ctx| page(ctx, seconds));
        let shapes = ctx.tessellate(output.shapes, output.pixels_per_point);
        let view = texture.texture.create_view(&Default::default());
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        // (The page is laid over a picture, so there is to be one.)
        drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("before the world"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        }));
        let screen = ScreenDescriptor {
            size_in_pixels: [self.surface_config.width, self.surface_config.height],
            pixels_per_point: output.pixels_per_point,
        };
        self.overlay.draw(
            &self.gpu,
            &mut encoder,
            &view,
            &screen,
            &shapes,
            &output.textures_delta,
        );
        self.gpu.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.gpu.queue.present(texture);
        self.overlay.free(&output.textures_delta);
    }
}

/// What is handed on once the world is there.
pub struct Opened {
    pub window: Arc<Window>,
    pub gpu: Gpu,
    pub surface: wgpu::Surface<'static>,
    pub surface_config: wgpu::SurfaceConfiguration,
    pub panel_input: egui_winit::State,
    pub overlay: Overlay,
}

fn page(ctx: &egui::Context, seconds: f32) {
    let all = ctx.content_rect();
    let paint = ctx.layer_painter(egui::LayerId::background());
    let (bright, dim) = (
        egui::Color32::from_rgb(214, 196, 160),
        egui::Color32::from_rgb(120, 110, 96),
    );
    paint.rect_filled(all, 0.0, egui::Color32::from_rgb(14, 13, 15));
    let middle = all.center();
    let text = |down: f32, words: &str, size: f32, color| {
        paint.text(
            middle + egui::vec2(0.0, down),
            egui::Align2::CENTER_CENTER,
            words,
            egui::FontId::proportional(size),
            color,
        );
    };
    text(-40.0, "TerraCognita", 34.0, bright);
    text(8.0, boot::doing(), 15.0, dim);
    // How long it takes is not known before: so the line only shows that work
    // goes on.
    let (half, y) = (130.0, middle.y + 34.0);
    let line = |from: f32, to: f32, color| {
        paint.line_segment(
            [
                egui::pos2(middle.x + from * half, y),
                egui::pos2(middle.x + to * half, y),
            ],
            egui::Stroke::new(2.0, color),
        );
    };
    line(-1.0, 1.0, egui::Color32::from_rgb(40, 37, 36));
    let at = (seconds * 1.4).sin();
    line((at - 0.18).max(-1.0), (at + 0.18).min(1.0), bright);
    if seconds > 6.0 {
        let words = "The first start takes longest. What is made now is kept";
        text(62.0, words, 13.0, dim);
    }
}
