//! The weather map: clouds over the whole planet as one picture, drawn anew
//! as time passes. See `weather.wgsl`.

use crate::gpu::Gpu;
use glam::{Vec3, Vec4};

/// Most storms that the map takes.
pub const MAX_STORMS: usize = 32;
const SIZE: (u32, u32) = (2048, 1024);
/// The belts' drift repeats after so many seconds, unseen.
const CYCLE: f64 = 4.0 * 86_400.0;
/// The map is drawn again when this much time has passed: in that time
/// nothing moves further than a small part of one of its points.
const KEEP: f64 = 120.0;

#[derive(Clone, Copy, Debug)]
pub struct StormView {
    pub center: Vec3,
    /// Its radius as an angle seen from the planet's centre.
    pub radius: f32,
    pub strength: f32,
    pub turn: f32,
    pub age_days: f32,
    pub eye: bool,
    /// Its strongest wind at full strength, in m/s.
    pub wind: f32,
}

/// What the weather is, for drawing. From `tc_worldgen::weather`.
#[derive(Clone, Debug)]
pub struct WeatherView {
    /// Seconds since the world began.
    pub clock: f64,
    pub seed: u64,
    /// Belts per hemisphere.
    pub cells: f32,
    /// The belts' strongest wind as an angle per second around the planet.
    pub belt_pace: f32,
    /// 1 is as cloudy as Earth; 0 switches clouds off.
    pub cloudiness: f32,
    /// Metres above the sea of the land under the camera, broadly taken: a
    /// plateau counts, a peak does not. Clouds ride up by it.
    pub lift: f32,
    pub storms: Vec<StormView>,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Numbers {
    about: Vec4,
    more: Vec4,
    storms: [[Vec4; 2]; MAX_STORMS],
}

pub(crate) struct WeatherMap {
    pipeline: wgpu::RenderPipeline,
    numbers: wgpu::Buffer,
    own: wgpu::BindGroup,
    view: wgpu::TextureView,
    /// For those who read the map.
    pub layout: wgpu::BindGroupLayout,
    pub bind: wgpu::BindGroup,
    /// Clock, seed and cloudiness of the map as it is now.
    drawn: Option<(f64, u64, f32)>,
}

impl WeatherMap {
    pub fn new(gpu: &Gpu) -> Self {
        let device = &gpu.device;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let module = device.create_shader_module(wgpu::include_wgsl!("weather.wgsl"));
        let own_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("weather numbers"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("weather"),
            bind_group_layouts: &[Some(&own_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("weather"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_weather"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_weather"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let numbers = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("weather numbers"),
            size: size_of::<Numbers>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let own = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("weather numbers"),
            layout: &own_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: numbers.as_entire_binding(),
            }],
        });
        let view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("weather map"),
                size: wgpu::Extent3d {
                    width: SIZE.0,
                    height: SIZE.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("weather map"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        // The map joins up around the planet; at the poles it ends.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("weather map"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        Self {
            pipeline,
            numbers,
            own,
            view,
            layout,
            bind,
            drawn: None,
        }
    }

    /// Draws the map again if the weather has moved on.
    pub fn update(&mut self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, weather: &WeatherView) {
        let fresh = self.drawn.is_some_and(|(clock, seed, cloudiness)| {
            (weather.clock - clock).abs() < KEEP
                && seed == weather.seed
                && cloudiness == weather.cloudiness
        });
        if fresh {
            return;
        }
        self.drawn = Some((weather.clock, weather.seed, weather.cloudiness));
        let mut numbers = Numbers {
            about: Vec4::new(
                weather.cells,
                (weather.clock / CYCLE).rem_euclid(1.0) as f32,
                weather.cloudiness,
                weather.storms.len().min(MAX_STORMS) as f32,
            ),
            more: Vec4::new(
                weather.belt_pace * CYCLE as f32,
                (weather.seed % 4096) as f32,
                (weather.clock / (6.0 * 86_400.0)).rem_euclid(4096.0) as f32,
                0.0,
            ),
            storms: [[Vec4::ZERO; 2]; MAX_STORMS],
        };
        for (to, s) in numbers.storms.iter_mut().zip(&weather.storms) {
            *to = [
                s.center.extend(s.radius),
                Vec4::new(
                    s.strength,
                    s.turn,
                    s.age_days,
                    if s.eye { -s.wind } else { s.wind },
                ),
            ];
        }
        gpu.queue
            .write_buffer(&self.numbers, 0, bytemuck::bytes_of(&numbers));
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("weather map"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.own, &[]);
        pass.draw(0..3, 0..1);
    }
}
