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

/// The weather at one past moment, for the map of what has fallen.
#[derive(Clone, Debug)]
pub struct PastView {
    /// Seconds since the world began.
    pub clock: f64,
    /// How much this moment counts in each of the map's four answers
    /// (`tc_worldgen::lingers::past_share`).
    pub share: [f32; 4],
    pub storms: Vec<StormView>,
}

/// How many past moments the map of what has fallen can be drawn from.
pub const MAX_PAST: usize = 16;
/// The map of what has fallen: a quarter as wide and high as the weather
/// map, since it is a sum over hours and days and has no fine edges.
const PAST_SIZE: (u32, u32) = (SIZE.0 / 4, SIZE.1 / 4);
/// It is drawn again when the world's time has gone on by so much.
const PAST_KEEP: f64 = 900.0;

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
    /// Metres that the wind has carried each sheet of cloud, lowest first,
    /// in the planet's own directions. See `PlanetWorld::drift_clouds`.
    pub drifts: [glam::Vec3; 3],
    pub storms: Vec<StormView>,
    /// The storms as they stood at past moments, for the map of what has
    /// fallen, and the moment these were worked out for. Empty: nothing
    /// has fallen.
    pub past: std::sync::Arc<Vec<PastView>>,
    pub past_clock: f64,
}

/// Metres above the sea at which the three sheets of cloud lie on a world
/// with Earth's pull and level ground, lowest first: as `SHEETS` in
/// clouds.wgsl has them (a test holds the two together).
pub const CLOUD_SHEETS: [f32; 3] = [1700.0, 3900.0, 8800.0];

/// The weather around the camera: as the world has it, or one asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Asked {
    #[default]
    AsItComes,
    Clear,
    Rain,
    Thunderstorm,
    Snow,
    /// Ash from a volcano, without one: to look at.
    Ashfall,
}

impl Asked {
    pub const ALL: [(Self, &str); 6] = [
        (Self::AsItComes, "As it comes"),
        (Self::Clear, "Clear"),
        (Self::Rain, "Rain"),
        (Self::Thunderstorm, "Thunderstorm"),
        (Self::Snow, "Snow"),
        (Self::Ashfall, "Ashfall"),
    ];
}

/// The volcano that is shown smoking and glowing. See `falling.wgsl`.
#[derive(Clone, Copy, Debug, Default)]
pub struct VentView {
    /// The floor of its crater, from the camera, in metres.
    pub at: glam::Vec3,
    /// Metres from the middle of that floor to its edge.
    pub wide: f32,
    /// From 0 to 1 each.
    pub smoke: f32,
    /// (The glow below 0: as much, from flames under the smoke and not
    /// from molten rock; no lake of it is shown.)
    pub glow: f32,
    /// Metres that its plume stands.
    pub high: f32,
    /// From 0, white steam, to 1, dark ash.
    pub ash: f32,
    /// The weather's wind at the volcano's foot, in m/s, and at the height
    /// that its plume reaches.
    pub wind: glam::Vec3,
    pub wind_high: glam::Vec3,
    /// Metres from the middle to the edge of the flat cloud at its top.
    pub crown: f32,
    /// Metres that the wind has carried its smoke away from it.
    pub trail: f32,
    /// Where the smoke far off lies otherwise than the wind blows now: the
    /// way the wind went that carried it there, a length of 1, and metres
    /// along the trail at which it turns that way. 0: it does not turn.
    pub was: glam::Vec3,
    pub turned: f32,
}

/// What falls from the clouds. See `falling.wgsl`.
#[derive(Clone, Copy, Debug, Default)]
pub struct FallView {
    /// 1: as much as nature has. 0: nothing falls.
    pub strength: f32,
    pub asked: Asked,
    /// Degrees at the camera: decides between rain and snow.
    pub warmth: f32,
    /// Degrees that the season lies off the year's mean at the north pole.
    pub season: f32,
    /// Ash from a volcano around the camera, each from 0 to 1: how thickly
    /// it falls, and how much lies.
    pub ash: (f32, f32),
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Numbers {
    about: Vec4,
    more: Vec4,
    share: Vec4,
    storms: [[Vec4; 2]; MAX_STORMS],
}

/// A copy of the weather map that the program itself can look at.
#[derive(Clone, Debug, Default)]
pub struct WeatherSheet {
    points: Vec<u8>,
}

impl WeatherSheet {
    /// How hard it rains or snows over a place, from 0 to 1.
    pub fn falls(&self, up: Vec3) -> f32 {
        let across = (-up.z).atan2(up.x) / std::f32::consts::TAU;
        let down = 0.5 - up.y.clamp(-1.0, 1.0).asin() / std::f32::consts::PI;
        let x = (across.rem_euclid(1.0) * SIZE.0 as f32) as usize % SIZE.0 as usize;
        let y = ((down * SIZE.1 as f32) as usize).min(SIZE.1 as usize - 1);
        self.points
            .get((y * SIZE.0 as usize + x) * 4 + 3)
            .map_or(0.0, |v| f32::from(*v) / 255.0)
    }

    /// Share of the world on which it falls at least so hard.
    pub fn share(&self, at_least: f32) -> f32 {
        let (mut wet, mut all) = (0.0, 0.0);
        for (y, row) in self.points.chunks(SIZE.0 as usize * 4).enumerate() {
            let around = ((y as f32 + 0.5) / SIZE.1 as f32 * std::f32::consts::PI).sin();
            for point in row.chunks(4) {
                all += around;
                if f32::from(point[3]) / 255.0 >= at_least {
                    wet += around;
                }
            }
        }
        wet / f32::max(all, 1.0)
    }
}

pub(crate) struct WeatherMap {
    pipeline: wgpu::RenderPipeline,
    numbers: wgpu::Buffer,
    own: wgpu::BindGroup,
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    /// For those who read the map.
    pub layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    pub bind: wgpu::BindGroup,
    /// Clock, seed and cloudiness of the map as it is now.
    drawn: Option<(f64, u64, f32)>,
    /// The map of what has fallen, what draws it, and the numbers of each
    /// past moment it is drawn from.
    past_pipeline: wgpu::RenderPipeline,
    past_view: wgpu::TextureView,
    past_numbers: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    past_drawn: Option<(f64, u64, f32)>,
}

impl WeatherMap {
    fn bind(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        map: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
        portrait: &wgpu::TextureView,
        past: &wgpu::TextureView,
    ) -> wgpu::BindGroup {
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("weather map"),
            layout,
            entries: &[
                entry(0, wgpu::BindingResource::TextureView(map)),
                entry(1, wgpu::BindingResource::Sampler(sampler)),
                entry(3, wgpu::BindingResource::TextureView(portrait)),
                entry(4, wgpu::BindingResource::TextureView(past)),
            ],
        })
    }

    /// Hangs a portrait of the planet into the sky.
    pub fn set_portrait(&mut self, gpu: &Gpu, portrait: &wgpu::TextureView) {
        self.bind = Self::bind(
            gpu,
            &self.layout,
            &self.view,
            &self.sampler,
            portrait,
            &self.past_view,
        );
    }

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
        let texture = device.create_texture(&wgpu::TextureDescriptor {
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
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("weather map"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                // The planet, painted for those who stand on a moon.
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                // What has fallen.
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
            ],
        });
        // The map of what has fallen: each past moment is added to it.
        let past_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("what has fallen"),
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
                entry_point: Some("fs_past"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let past_view = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("what has fallen"),
                size: wgpu::Extent3d {
                    width: PAST_SIZE.0,
                    height: PAST_SIZE.1,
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
        let past_numbers = (0..MAX_PAST)
            .map(|_| {
                let numbers = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("past weather numbers"),
                    size: size_of::<Numbers>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("past weather numbers"),
                    layout: &own_layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 0,
                        resource: numbers.as_entire_binding(),
                    }],
                });
                (numbers, bind)
            })
            .collect();
        // The map joins up around the planet; at the poles it ends.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        // Until there is a portrait, the map itself takes its place, unread.
        let bind = Self::bind(gpu, &layout, &view, &sampler, &view, &past_view);
        Self {
            pipeline,
            numbers,
            own,
            texture,
            view,
            layout,
            sampler,
            bind,
            drawn: None,
            past_pipeline,
            past_view,
            past_numbers,
            past_drawn: None,
        }
    }

    /// The map as it was last drawn, fetched back from the graphics card. This
    /// waits for the card, so it is for single questions, not for every frame.
    pub fn read(&self, gpu: &Gpu) -> WeatherSheet {
        let row = SIZE.0 * 4;
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("weather read back"),
            size: u64::from(row * SIZE.1),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            self.texture.size(),
        );
        gpu.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| ());
        let done = gpu.device.poll(wgpu::PollType::wait_indefinitely()).is_ok();
        let points = if done {
            buffer
                .slice(..)
                .get_mapped_range()
                .map(|r| r.to_vec())
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        WeatherSheet { points }
    }

    /// The numbers the map is drawn from, for one moment and its storms.
    fn numbers(
        weather: &WeatherView,
        clock: f64,
        storms: &[StormView],
        share: [f32; 4],
    ) -> Numbers {
        let mut numbers = Numbers {
            about: Vec4::new(
                weather.cells,
                (clock / CYCLE).rem_euclid(1.0) as f32,
                weather.cloudiness,
                storms.len().min(MAX_STORMS) as f32,
            ),
            more: Vec4::new(
                weather.belt_pace * CYCLE as f32,
                (weather.seed % 4096) as f32,
                (clock / (6.0 * 86_400.0)).rem_euclid(4096.0) as f32,
                0.0,
            ),
            share: Vec4::from_array(share),
            storms: [[Vec4::ZERO; 2]; MAX_STORMS],
        };
        for (to, s) in numbers.storms.iter_mut().zip(storms) {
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
        numbers
    }

    /// Draws the map of what has fallen again, if the world's time has gone
    /// on: each past moment's weather, added in for what it counts.
    fn update_past(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        weather: &WeatherView,
    ) {
        let fresh = self.past_drawn.is_some_and(|(clock, seed, cloudiness)| {
            (weather.past_clock - clock).abs() < PAST_KEEP
                && seed == weather.seed
                && cloudiness == weather.cloudiness
        });
        if fresh {
            return;
        }
        self.past_drawn = Some((weather.past_clock, weather.seed, weather.cloudiness));
        for (moment, (buffer, _)) in weather.past.iter().zip(&self.past_numbers) {
            let numbers = Self::numbers(weather, moment.clock, &moment.storms, moment.share);
            gpu.queue
                .write_buffer(buffer, 0, bytemuck::bytes_of(&numbers));
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("what has fallen"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.past_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            ..Default::default()
        });
        pass.set_pipeline(&self.past_pipeline);
        for (_, bind) in self.past_numbers.iter().take(weather.past.len()) {
            pass.set_bind_group(0, bind, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    /// Draws the map again if the weather has moved on.
    pub fn update(&mut self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, weather: &WeatherView) {
        self.update_past(gpu, encoder, weather);
        let fresh = self.drawn.is_some_and(|(clock, seed, cloudiness)| {
            (weather.clock - clock).abs() < KEEP
                && seed == weather.seed
                && cloudiness == weather.cloudiness
        });
        if fresh {
            return;
        }
        self.drawn = Some((weather.clock, weather.seed, weather.cloudiness));
        let numbers = Self::numbers(weather, weather.clock, &weather.storms, [0.0; 4]);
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

#[cfg(test)]
mod sheet_tests {
    /// The heights told here are those the drawing code draws at.
    #[test]
    fn the_sheets_of_cloud_are_told_once() {
        let drawn = include_str!("clouds.wgsl");
        for high in super::CLOUD_SHEETS {
            assert!(
                drawn.contains(&format!("Sheet({high:.1},")),
                "no sheet at {high} m"
            );
        }
    }
}
