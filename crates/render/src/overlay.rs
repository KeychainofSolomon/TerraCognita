//! Draws the debug panel on top of the scene.

use crate::Gpu;

pub struct Overlay {
    renderer: egui_wgpu::Renderer,
}

impl Overlay {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        Self {
            renderer: egui_wgpu::Renderer::new(&gpu.device, format, Default::default()),
        }
    }

    pub fn draw(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        screen: &egui_wgpu::ScreenDescriptor,
        shapes: &[egui::ClippedPrimitive],
        textures: &egui::TexturesDelta,
    ) {
        for (id, deltas) in &textures.set {
            for delta in deltas {
                self.renderer
                    .update_texture(&gpu.device, &gpu.queue, *id, delta);
            }
        }
        self.renderer
            .update_buffers(&gpu.device, &gpu.queue, encoder, shapes, screen);
        let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("debug panel"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        self.renderer
            .render(&mut pass.forget_lifetime(), shapes, screen);
    }

    /// Call after submitting, so nothing is freed while still in use.
    pub fn free(&mut self, textures: &egui::TexturesDelta) {
        for id in &textures.free {
            self.renderer.free_texture(id);
        }
    }
}
