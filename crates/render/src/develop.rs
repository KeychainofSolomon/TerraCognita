//! Turns the light of the scene into the picture on the screen: glow around
//! what is dazzling, eyes that adapt, and the grade. See `develop.wgsl`.

use crate::Gpu;
use crate::look::Look;
use crate::timing::GpuTimer;
use glam::{Vec3, Vec4};

/// The scene is drawn in this format, which has room for light far brighter than white.
pub(crate) const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The glow is worked out in so many sizes, each half the one before.
const SIZES: usize = 6;
/// Seconds in which the eye does about two thirds of its adapting.
const EYE_PACE: f32 = 0.7;

/// How light becomes a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exposure {
    /// Glow around what is dazzling. 0: none.
    pub glow: f32,
    /// How strongly the eye adapts to dark and glare. 0: not at all.
    pub adapt: f32,
}

impl Default for Exposure {
    fn default() -> Self {
        Self {
            glow: 1.0,
            adapt: 1.0,
        }
    }
}

struct Pictures {
    size: (u32, u32),
    light: wgpu::TextureView,
    glow: Vec<wgpu::TextureView>,
    /// For each pass, what it reads: down, up, the eye, and the last one.
    down: Vec<wgpu::BindGroup>,
    up: Vec<wgpu::BindGroup>,
    look: wgpu::BindGroup,
    last: wgpu::BindGroup,
}

pub(crate) struct Develop {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    numbers: wgpu::Buffer,
    /// Hot air over fire, as the picture is to tremble through it: see
    /// `trembles` in develop.wgsl.
    heat: [Vec4; 8],
    /// Hot ground far off: x the viewer's clock (set in `run`), y the dot
    /// row of the horizon, z dots that the band over it is high, w dots
    /// that it shifts what is seen through it at the most.
    mirage: Vec4,
    first: wgpu::RenderPipeline,
    down: wgpu::RenderPipeline,
    up: wgpu::RenderPipeline,
    look: wgpu::RenderPipeline,
    last: wgpu::RenderPipeline,
    /// A single point that remembers how bright it has been.
    eye: wgpu::TextureView,
    /// The viewer's clock when the eye last looked.
    seen_at: Option<f32>,
    pictures: Option<Pictures>,
}

pub(crate) fn texture(gpu: &Gpu, label: &str, size: (u32, u32)) -> wgpu::TextureView {
    gpu.device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: size.0.max(1),
                height: size.1.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: LIGHT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

impl Develop {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::include_wgsl!("develop.wgsl"));
        let picture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("develop"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                picture(2),
                picture(3),
                picture(4),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("develop"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let make = |entry, format, blend| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs_all"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let mixed = |src_factor, dst_factor| {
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
        Self {
            first: make("fs_first", LIGHT, None),
            down: make("fs_down", LIGHT, None),
            up: make("fs_up", LIGHT, mixed(F::One, F::One)),
            // What the eye sees now is mixed into what it remembers.
            look: make("fs_eye", LIGHT, mixed(F::Constant, F::OneMinusConstant)),
            last: make("fs_develop", format, None),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            numbers: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("develop"),
                size: 16 * 14,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            heat: [Vec4::ZERO; 8],
            mirage: Vec4::ZERO,
            eye: texture(gpu, "eye", (1, 1)),
            seen_at: None,
            pictures: None,
            layout,
        }
    }

    /// The picture to draw the scene's light into.
    pub fn prepare(&mut self, gpu: &Gpu, size: (u32, u32)) -> &wgpu::TextureView {
        if self.pictures.as_ref().is_none_or(|p| p.size != size) {
            let light = texture(gpu, "light", size);
            let glow: Vec<_> = (1..=SIZES)
                .map(|i| texture(gpu, "glow", (size.0 >> i, size.1 >> i)))
                .collect();
            let bind = |a: &wgpu::TextureView, b: &wgpu::TextureView, c: &wgpu::TextureView| {
                let view = |binding, v| wgpu::BindGroupEntry {
                    binding,
                    resource: wgpu::BindingResource::TextureView(v),
                };
                gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("develop"),
                    layout: &self.layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: self.numbers.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                        view(2, a),
                        view(3, b),
                        view(4, c),
                    ],
                })
            };
            let alone = |v: &wgpu::TextureView| bind(v, v, v);
            self.pictures = Some(Pictures {
                size,
                down: std::iter::once(&light)
                    .chain(&glow[..SIZES - 1])
                    .map(alone)
                    .collect(),
                up: glow[1..].iter().map(alone).collect(),
                look: alone(&light),
                last: bind(&light, &glow[0], &self.eye),
                light,
                glow,
            });
        }
        &self.pictures.as_ref().expect("made above").light
    }

    /// Copies the light of the last picture, not yet developed, to a layer of
    /// a texture of the same kind and size.
    pub fn keep(&self, encoder: &mut wgpu::CommandEncoder, to: &wgpu::Texture, layer: u32) {
        let Some(p) = &self.pictures else { return };
        encoder.copy_texture_to_texture(
            p.light.texture().as_image_copy(),
            wgpu::TexelCopyTextureInfo {
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                ..to.as_image_copy()
            },
            wgpu::Extent3d {
                width: p.size.0,
                height: p.size.1,
                depth_or_array_layers: 1,
            },
        );
    }

    /// Tells where hot air stands over fire in the picture to come: for each,
    /// where its foot is (dots), how high it stands (dots), and how many
    /// dots it shifts what is seen through it at the most. At most eight.
    /// And the band over hot ground at the horizon (see `mirage`).
    pub fn set_heat(&mut self, heat: &[Vec4], mirage: Vec4) {
        self.mirage = mirage;
        self.heat = [Vec4::ZERO; 8];
        for (to, from) in self.heat.iter_mut().zip(heat) {
            *to = *from;
        }
    }

    /// Develops the light into `target`. `seconds` is the viewer's clock.
    #[allow(clippy::too_many_arguments)]
    pub fn run(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        look: &Look,
        exposure: Exposure,
        seconds: f32,
        timer: Option<&GpuTimer>,
    ) {
        let numbers = [
            Vec4::new(
                look.glow[0] * exposure.glow,
                look.glow[1],
                exposure.adapt,
                0.0,
            ),
            Vec4::new(look.exposure, look.contrast, look.saturation, look.lift),
            Vec3::from(look.shadows).extend(look.mono),
            Vec3::from(look.highlights).extend(look.grain),
            Vec4::new(look.black, look.accent_from, look.mood.night_eye, 0.0),
            Vec4::new(seconds, self.mirage.y, self.mirage.z, self.mirage.w),
            self.heat[0],
            self.heat[1],
            self.heat[2],
            self.heat[3],
            self.heat[4],
            self.heat[5],
            self.heat[6],
            self.heat[7],
        ];
        gpu.queue
            .write_buffer(&self.numbers, 0, bytemuck::bytes_of(&numbers));
        // When time stands still, or has jumped, the eye adapts at once.
        let passed = self.seen_at.map_or(0.0, |t| seconds - t);
        self.seen_at = Some(seconds);
        let share = if passed > 0.0 && passed < 1.0 {
            1.0 - (-passed / EYE_PACE).exp()
        } else {
            1.0
        };
        let Some(p) = &self.pictures else { return };
        let mut pass = |pipeline, bind, view, load, blend: f64, timed: bool| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("develop"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                timestamp_writes: timer.filter(|_| timed).map(GpuTimer::end_writes),
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bind, &[]);
            pass.set_blend_constant(wgpu::Color {
                r: blend,
                g: blend,
                b: blend,
                a: blend,
            });
            pass.draw(0..3, 0..1);
        };
        let clear = wgpu::LoadOp::Clear(wgpu::Color::BLACK);
        if exposure.glow > 0.0 {
            for (i, bind) in p.down.iter().enumerate() {
                let pipeline = if i == 0 { &self.first } else { &self.down };
                pass(pipeline, bind, &p.glow[i], clear, 0.0, false);
            }
            for i in (0..SIZES - 1).rev() {
                pass(
                    &self.up,
                    &p.up[i],
                    &p.glow[i],
                    wgpu::LoadOp::Load,
                    0.0,
                    false,
                );
            }
        }
        let share = f64::from(share);
        pass(
            &self.look,
            &p.look,
            &self.eye,
            wgpu::LoadOp::Load,
            share,
            false,
        );
        pass(&self.last, &p.last, target, clear, 0.0, true);
    }
}
