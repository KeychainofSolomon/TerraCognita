//! The picture being drawn, shared by everything that draws into it.

use crate::timing::GpuTimer;
use crate::{Gpu, View};
use glam::{Mat4, Vec3, Vec4};

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Closest visible distance, in metres.
pub const NEAR_PLANE: f32 = 0.1;
pub(crate) const SAMPLES: u32 = 4;

/// Perspective with reversed depth and no far limit: 1 at the near plane, 0 at infinity.
pub fn projection(fov_y: f32, aspect: f32) -> Mat4 {
    let f = 1.0 / (fov_y * 0.5).tan();
    Mat4::from_cols(
        Vec4::new(f / aspect, 0.0, 0.0, 0.0),
        Vec4::new(0.0, f, 0.0, 0.0),
        Vec4::new(0.0, 0.0, 0.0, -1.0),
        Vec4::new(0.0, 0.0, NEAR_PLANE, 0.0),
    )
}

/// What a shader needs to know about the camera.
pub(crate) struct Lens {
    pub view_proj: Mat4,
    /// Right and up, scaled so that adding them to `forward` reaches the picture's edge.
    pub right: Vec3,
    pub up: Vec3,
    pub forward: Vec3,
}

impl Lens {
    pub fn new(view: &View, size: (u32, u32)) -> Self {
        let aspect = size.0 as f32 / size.1 as f32;
        let z = view.forward.normalize();
        let x = z.cross(view.up).normalize();
        let y = x.cross(z);
        let (x, y, z) = (x.as_vec3(), y.as_vec3(), z.as_vec3());
        // Rotation only: the camera is always at the origin.
        let rotation = Mat4::from_cols(
            Vec4::new(x.x, y.x, -z.x, 0.0),
            Vec4::new(x.y, y.y, -z.y, 0.0),
            Vec4::new(x.z, y.z, -z.z, 0.0),
            Vec4::W,
        );
        let tan = (view.fov_y * 0.5).tan();
        Self {
            view_proj: projection(view.fov_y, aspect) * rotation,
            right: x * tan * aspect,
            up: y * tan,
            forward: z,
        }
    }
}

/// What drawing the scene does to the clock that measures the graphics card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Clock {
    /// This is all there is: start and stop.
    Alone,
    /// Other passes follow; the last of them stops it.
    Starts,
    /// Other passes came before and started it.
    Runs,
}

struct Buffers {
    size: (u32, u32),
    format: wgpu::TextureFormat,
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
}

pub struct SceneTarget {
    pub format: wgpu::TextureFormat,
    buffers: Option<Buffers>,
    timer: Option<GpuTimer>,
}

impl SceneTarget {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        Self {
            format,
            buffers: None,
            timer: GpuTimer::new(gpu),
        }
    }

    /// Measures the graphics card, if it can be measured.
    pub(crate) fn timer(&self) -> Option<&GpuTimer> {
        self.timer.as_ref()
    }

    /// Starts drawing the scene into `target`.
    pub(crate) fn begin<'e>(
        &mut self,
        gpu: &Gpu,
        encoder: &'e mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: (u32, u32),
    ) -> wgpu::RenderPass<'e> {
        self.begin_as(gpu, encoder, target, size, self.format, Clock::Alone)
    }

    /// The same for a target in another format.
    pub(crate) fn begin_as<'e>(
        &mut self,
        gpu: &Gpu,
        encoder: &'e mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: (u32, u32),
        format: wgpu::TextureFormat,
        clock: Clock,
    ) -> wgpu::RenderPass<'e> {
        let fits = |b: &Buffers| b.size == size && b.format == format;
        if !self.buffers.as_ref().is_some_and(fits) {
            self.buffers = Some(make_buffers(gpu, format, size));
        }
        let buffers = self.buffers.as_ref().expect("created above");
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &buffers.color,
                depth_slice: None,
                resolve_target: Some(target),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &buffers.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0), // 0 is infinitely far away
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: self.timer.as_ref().and_then(|t| match clock {
                Clock::Alone => Some(t.pass_writes()),
                Clock::Starts => Some(t.begin_writes()),
                Clock::Runs => None,
            }),
            ..Default::default()
        })
    }

    /// Call once the scene is drawn, before submitting.
    pub fn finish(&mut self, encoder: &mut wgpu::CommandEncoder) {
        if let Some(t) = &mut self.timer {
            t.resolve(encoder);
        }
    }

    /// Call after submitting. Returns scene times, in milliseconds, that have arrived.
    pub fn collect_gpu_times(&mut self, gpu: &Gpu) -> Vec<f32> {
        self.timer
            .as_mut()
            .map(|t| t.collect(gpu))
            .unwrap_or_default()
    }
}

fn make_buffers(gpu: &Gpu, format: wgpu::TextureFormat, size: (u32, u32)) -> Buffers {
    let make = |label, format| {
        gpu.device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: SAMPLES,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
            .create_view(&Default::default())
    };
    Buffers {
        size,
        format,
        color: make("scene colour", format),
        depth: make("scene depth", DEPTH_FORMAT),
    }
}

/// Settings block and pipelines share one shape everywhere: a single uniform buffer.
pub(crate) struct UniformBlock {
    pub buffer: wgpu::Buffer,
    pub bind: wgpu::BindGroup,
    pub bind_layout: wgpu::BindGroupLayout,
    pub layout: wgpu::PipelineLayout,
}

impl UniformBlock {
    pub fn new(gpu: &Gpu, size: usize) -> Self {
        let device = &gpu.device;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: size as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &bind_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("scene"),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });
        Self {
            buffer,
            bind,
            bind_layout,
            layout,
        }
    }
}

/// What a pipeline draws, which decides how it treats depth and faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drawn {
    /// Solid things, seen from their outside.
    Solid,
    /// Solid things and thin ones, seen from either side.
    BothSides,
    /// The sky: only where nothing else was drawn.
    Sky,
    /// Plants, first pass: where they are, with the holes between their
    /// leaves cut out. No colour is written.
    PlantOutlines,
    /// Plants, second pass: their colours, only where a plant is the
    /// nearest thing. So no pixel is coloured that is then hidden.
    PlantColours,
    /// Rain and snow: laid over what lies behind, thinly.
    Veil,
    /// Lightning: its light is added.
    Light,
    /// A flash: what is there already becomes brighter by a share.
    Flash,
}

/// A pipeline for the ground, the sky behind it, or plants.
pub(crate) fn pipeline(
    gpu: &Gpu,
    format: wgpu::TextureFormat,
    layout: &wgpu::PipelineLayout,
    module: &wgpu::ShaderModule,
    (vs, fs): (&str, &str),
    buffers: &[Option<wgpu::VertexBufferLayout>],
    drawn: Drawn,
) -> wgpu::RenderPipeline {
    let sky = drawn == Drawn::Sky;
    let falling = matches!(drawn, Drawn::Veil | Drawn::Light | Drawn::Flash);
    // Cards of foliage are seen from both sides, and so is what falls.
    let both_sides = falling
        || matches!(
            drawn,
            Drawn::PlantOutlines | Drawn::PlantColours | Drawn::BothSides
        );
    let blend = |src_factor, dst_factor| {
        let part = wgpu::BlendComponent {
            src_factor,
            dst_factor,
            operation: wgpu::BlendOperation::Add,
        };
        Some(wgpu::BlendState {
            color: part,
            alpha: part,
        })
    };
    use wgpu::BlendFactor as F;
    let began = std::time::Instant::now();
    let made = gpu
        .device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some(vs),
                compilation_options: Default::default(),
                buffers,
            },
            primitive: wgpu::PrimitiveState {
                cull_mode: (!sky && !both_sides).then_some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(!sky && !falling && drawn != Drawn::PlantColours),
                // Reversed depth: larger is closer. The sky passes only where nothing was drawn.
                depth_compare: Some(match drawn {
                    Drawn::Sky => wgpu::CompareFunction::GreaterEqual,
                    Drawn::PlantColours => wgpu::CompareFunction::Equal,
                    Drawn::Flash => wgpu::CompareFunction::Always,
                    _ => wgpu::CompareFunction::Greater,
                }),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: SAMPLES,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: match drawn {
                        Drawn::Veil => blend(F::SrcAlpha, F::OneMinusSrcAlpha),
                        Drawn::Light => blend(F::One, F::One),
                        Drawn::Flash => blend(F::Dst, F::One),
                        _ => None,
                    },
                    write_mask: if drawn == Drawn::PlantOutlines {
                        wgpu::ColorWrites::empty()
                    } else if falling {
                        // What the scene keeps beside its colour stays.
                        wgpu::ColorWrites::COLOR
                    } else {
                        wgpu::ColorWrites::ALL
                    },
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
    // (Told on every computer: how long a card's own compiler takes over it
    // cannot be known here.)
    let took = began.elapsed().as_millis();
    if took > 200 {
        tracing::info!("start: the card's program {fs}, {took} ms");
    }
    made
}

#[cfg(test)]
mod tests {
    use super::*;

    fn depth(distance: f32) -> f32 {
        let c = projection(1.0, 1.6) * Vec4::new(0.0, 0.0, -distance, 1.0);
        c.z / c.w
    }

    #[test]
    fn depth_is_reversed() {
        assert!((depth(NEAR_PLANE) - 1.0).abs() < 1e-6);
        assert!(depth(1.0) > depth(2.0));
        assert!(depth(1e9) > 0.0);
    }

    /// One projection must work from a stone to the far side of the planet.
    #[test]
    fn depth_separates_nearby_surfaces_at_every_scale() {
        for (distance, gap) in [
            (1.0, 0.0001),
            (100.0, 0.001),
            (1.0e4, 0.01),
            (1.0e6, 1.0),
            (2.0e7, 10.0),
        ] {
            assert!(
                depth(distance) > depth(distance + gap),
                "{gap} m apart at {distance} m"
            );
        }
    }
}
