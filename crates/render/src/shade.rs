//! What keeps light away: shadows of plants, shadows of the land, and how
//! open a place is to the sky. See `shade.wgsl`, which reads all this, and
//! `docs/research/light-and-mood.md`.
//!
//! - **Plants** are drawn as depth maps: as the sun or the moon sees them,
//!   near and far, and once from straight above, for what stands overhead.
//! - **A torch**, carried where no light comes: one more depth map, drawn from the
//!   flame the way the eye looks, and so wide that it holds all the eye sees.
//! - **The land** is drawn from above as heights, into six square maps
//!   around the viewer, each four times as wide as the one before. They are
//!   made from the ground that is loaded anyway, so they cannot disagree
//!   with it, and at most one is made anew in a frame.

use crate::Gpu;
use glam::{DVec3, Mat4, Vec3, Vec4};

/// Points along the side of a plant map, and metres from its middle to its edge.
const PLANT_SIDE: u32 = 2048;
const PLANT_REACH: [f32; PLANT_MAPS] = [34.0, 230.0, 230.0];
pub(crate) const PLANT_MAPS: usize = 3;
/// The map that the torch sees, after those of the sky's lights.
pub(crate) const TORCH: usize = PLANT_MAPS;
/// All maps that hold depth. Those of the land come after them.
pub(crate) const DEPTH_MAPS: usize = PLANT_MAPS + 1;
/// How wide the torch's map sees, in radians: an eye sees 100 degrees at most from
/// corner to corner, and the flame is held a little beside it.
const TORCH_WIDE: f32 = 2.27;
/// Metres from the flame within which nothing throws a shadow.
const TORCH_NEAR: f32 = 0.12;
/// Metres: plants lower than this are left out of each plant map.
pub(crate) const SMALLEST_PLANT: [f32; DEPTH_MAPS] = [0.7, 2.5, 2.5, 0.05];
/// Metres before and behind the viewer, along the light, that a plant map holds.
const PLANT_DEPTH: f32 = 420.0;
/// The map that looks down from straight above.
pub(crate) const ABOVE: usize = 2;

const LAND_SIDE: u32 = 256;
pub(crate) const LAND_MAPS: usize = 6;
const LAND_FIRST: f64 = 1000.0;
/// Above this height over the sea the land's shadows fade; the exaggerated
/// relief of `planet.wgsl` takes their place.
const LAND_CEILING: f64 = 1.6e5;
/// Frames between two renewals of a land map because new ground has arrived.
const LAND_PATIENCE: u32 = 12;

pub(crate) const PLANT_DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
pub(crate) const LAND_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;
/// Bytes between the numbers of two maps: what graphics cards ask for.
const STEP: u64 = 256;

/// How strongly each kind of shade is drawn, from 0, not at all, to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shading {
    /// Shadows that plants and land cast.
    pub shadows: f32,
    /// Less sky light in hollows, corners and under trees.
    pub hollows: f32,
    /// Mist on the ground, with shafts of light.
    pub mist: f32,
}

impl Default for Shading {
    fn default() -> Self {
        Self {
            shadows: 1.0,
            hollows: 1.0,
            mist: 1.0,
        }
    }
}

impl Shading {
    pub const NONE: Self = Self {
        shadows: 0.0,
        hollows: 0.0,
        mist: 0.0,
    };
}

/// One map of heights: where it lies, and for which ground it was made.
#[derive(Clone, Copy)]
struct LandMap {
    middle: DVec3,
    east: DVec3,
    north: DVec3,
    /// Heights are stored from here, where small numbers are exact.
    base: f64,
    ground: u64,
    age: u32,
}

/// Which light throws the shadows.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lamp {
    pub towards: Vec3,
    pub strength: f32,
    pub moon: bool,
}

impl Lamp {
    /// The sun while it gives light, then the moon. Between the two, shadows
    /// fade out and in again, so that nothing jumps.
    pub fn choose(sun: Vec3, moon: Vec3, up: Vec3) -> Self {
        let high = sun.dot(up);
        if high > -0.05 {
            Self {
                towards: sun,
                strength: ((high + 0.05) / 0.03).min(1.0),
                moon: false,
            }
        } else {
            let own = (moon.dot(up) / 0.08).clamp(0.0, 1.0);
            Self {
                towards: moon,
                strength: ((-0.05 - high) / 0.05).min(1.0) * own,
                moon: true,
            }
        }
    }
}

/// A light in somebody's hand: where the flame is, seen from the eye, which way
/// the eye looks, and how far the light reaches.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Torch {
    pub at: Vec3,
    pub ahead: Vec3,
    pub reach: f32,
}

/// What a frame has to draw into the maps.
pub(crate) struct Work {
    /// Which of the maps that hold depth.
    pub depth: Vec<usize>,
    pub land: Vec<usize>,
}

pub(crate) struct Shade {
    pub layout: wgpu::BindGroupLayout,
    pub bind: wgpu::BindGroup,
    /// The numbers of one map while it is being drawn.
    pub map_layout: wgpu::BindGroupLayout,
    pub map_bind: wgpu::BindGroup,
    maps: wgpu::Buffer,
    numbers: wgpu::Buffer,
    plant_views: Vec<wgpu::TextureView>,
    land_views: Vec<wgpu::TextureView>,
    land_depth: wgpu::TextureView,
    open_views: Vec<wgpu::TextureView>,
    open_binds: Vec<wgpu::BindGroup>,
    open_pipeline: wgpu::RenderPipeline,
    land: [Option<LandMap>; LAND_MAPS],
    /// Whether the plant maps hold plants, or must be wiped once.
    plants_drawn: bool,
}

fn array(
    gpu: &Gpu,
    label: &str,
    side: u32,
    layers: usize,
    format: wgpu::TextureFormat,
) -> (wgpu::TextureView, Vec<wgpu::TextureView>) {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: layers as u32,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let whole = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    let each = (0..layers as u32)
        .map(|i| {
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2),
                base_array_layer: i,
                array_layer_count: Some(1),
                ..Default::default()
            })
        })
        .collect();
    (whole, each)
}

fn uniform(binding: u32, dynamic: bool) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: dynamic,
            min_binding_size: None,
        },
        count: None,
    }
}

fn picture(
    binding: u32,
    sample_type: wgpu::TextureSampleType,
    view_dimension: wgpu::TextureViewDimension,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type,
            view_dimension,
            multisampled: false,
        },
        count: None,
    }
}

fn sampler(binding: u32, kind: wgpu::SamplerBindingType) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(kind),
        count: None,
    }
}

impl Shade {
    /// `tables` are the ground's tables in the card's memory. They ride in
    /// this group, the last one a pipeline may have: see tables.wgsl.
    pub fn new(gpu: &Gpu, tables: &wgpu::Buffer) -> Self {
        use wgpu::TextureViewDimension::{D2, D2Array};
        let device = &gpu.device;
        let soft = wgpu::TextureSampleType::Float { filterable: true };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shade"),
            entries: &[
                uniform(0, false),
                picture(1, wgpu::TextureSampleType::Depth, D2Array),
                sampler(2, wgpu::SamplerBindingType::Comparison),
                picture(3, soft, D2Array),
                picture(4, soft, D2Array),
                sampler(5, wgpu::SamplerBindingType::Filtering),
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let buffer = |label, size| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let numbers = buffer("shade", (NUMBERS * 16) as u64);
        let maps = buffer("shade maps", (DEPTH_MAPS + LAND_MAPS) as u64 * STEP);
        let (plants, plant_views) = array(
            gpu,
            "plant shadows",
            PLANT_SIDE,
            DEPTH_MAPS,
            PLANT_DEPTH_FORMAT,
        );
        let (land, land_views) = array(gpu, "land heights", LAND_SIDE, LAND_MAPS, LAND_FORMAT);
        let (open, open_views) = array(
            gpu,
            "openness",
            LAND_SIDE,
            LAND_MAPS,
            wgpu::TextureFormat::R8Unorm,
        );
        let (_, mut depth) = array(gpu, "land depth", LAND_SIDE, 1, PLANT_DEPTH_FORMAT);
        let linear = wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        };
        let smooth = device.create_sampler(&linear);
        let test = device.create_sampler(&wgpu::SamplerDescriptor {
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..linear
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shade"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: numbers.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&plants),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&test),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::TextureView(&land),
                },
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(&open),
                },
                wgpu::BindGroupEntry {
                    binding: 5,
                    resource: wgpu::BindingResource::Sampler(&smooth),
                },
                wgpu::BindGroupEntry {
                    binding: 6,
                    resource: tables.as_entire_binding(),
                },
            ],
        });
        let map_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shade map"),
            // Numbers 0 and 1 of this group belong to the weather. See planet.wgsl.
            entries: &[uniform(2, true)],
        });
        let map_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shade map"),
            layout: &map_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &maps,
                    offset: 0,
                    size: wgpu::BufferSize::new(80),
                }),
            }],
        });

        // Openness: worked out from one map of heights, right after it is made.
        let open_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("openness"),
            entries: &[
                uniform(0, false),
                picture(1, wgpu::TextureSampleType::Float { filterable: false }, D2),
            ],
        });
        let open_binds = land_views
            .iter()
            .enumerate()
            .map(|(i, view)| {
                let sizes = buffer("openness", 16);
                let point = land_reach(i) * 2.0 / f64::from(LAND_SIDE);
                gpu.queue.write_buffer(
                    &sizes,
                    0,
                    bytemuck::bytes_of(&[point as f32, LAND_SIDE as f32, 0.0, 0.0]),
                );
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("openness"),
                    layout: &open_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: sizes.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::TextureView(view),
                        },
                    ],
                })
            })
            .collect();
        let module = device.create_shader_module(wgpu::include_wgsl!("openness.wgsl"));
        let open_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("openness"),
            layout: Some(
                &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("openness"),
                    bind_group_layouts: &[Some(&open_layout)],
                    immediate_size: 0,
                }),
            ),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_open"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_open"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::TextureFormat::R8Unorm.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self {
            layout,
            bind,
            map_layout,
            map_bind,
            maps,
            numbers,
            plant_views,
            land_views,
            land_depth: depth.remove(0),
            open_views,
            open_binds,
            open_pipeline,
            land: [None; LAND_MAPS],
            plants_drawn: true,
        }
    }

    /// Where the numbers of a map start. Plant maps come first, then land maps.
    pub fn map_offset(map: usize) -> u32 {
        (map as u64 * STEP) as u32
    }

    /// Decides what to draw anew, and hands all numbers to the graphics card.
    /// `ground` changes whenever other ground is being drawn.
    #[allow(clippy::too_many_arguments)]
    pub fn prepare(
        &mut self,
        gpu: &Gpu,
        eye: DVec3,
        radius: f64,
        highest: f64,
        lamp: Lamp,
        shading: Shading,
        has_plants: bool,
        torch: Option<Torch>,
        ground: u64,
    ) -> Work {
        let up = eye.normalize();
        let height = eye.length() - radius;
        let low = 1.0 - ((height - 0.4 * LAND_CEILING) / (0.6 * LAND_CEILING)).clamp(0.0, 1.0);
        let wanted = shading.shadows > 0.0 || shading.hollows > 0.0 || shading.mist > 0.0;
        let mut all = [Vec4::ZERO; NUMBERS];
        let write = |map: usize, proj: Mat4, more: Vec4| {
            let mut bytes = [0u8; 80];
            bytes[..64].copy_from_slice(bytemuck::bytes_of(&proj));
            bytes[64..].copy_from_slice(bytemuck::bytes_of(&more));
            gpu.queue
                .write_buffer(&self.maps, map as u64 * STEP, &bytes);
        };

        // The land. A map is made anew once the viewer has gone an eighth of
        // its reach, or some frames after new ground arrived.
        let mut land = Vec::new();
        if wanted && low > 0.0 {
            let mut most = (0.0, None);
            for (i, map) in self.land.iter_mut().enumerate() {
                let reach = land_reach(i);
                match map {
                    None => land.push(i),
                    Some(m) => {
                        m.age += 1;
                        let gone = m.middle.distance(eye - up * height) / (reach * 0.125);
                        let stale = m.ground != ground && m.age > LAND_PATIENCE;
                        // The nearest maps matter most.
                        let need = gone.max(if stale {
                            1.0 + 0.5 / (i + 1) as f64
                        } else {
                            0.0
                        });
                        if gone > 8.0 {
                            land.push(i);
                        } else if need >= 1.0 && need > most.0 {
                            most = (need, Some(i));
                        }
                    }
                }
            }
            if land.is_empty() {
                land.extend(most.1);
            }
        }
        for &i in &land {
            let mut east = DVec3::Y.cross(up);
            if east.length_squared() < 1.0e-6 {
                east = DVec3::X.cross(up);
            }
            let east = east.normalize();
            self.land[i] = Some(LandMap {
                middle: up * radius,
                east,
                north: up.cross(east),
                base: height.clamp(0.0, 8000.0).round(),
                ground,
                age: 0,
            });
        }
        for (i, map) in self.land.iter().enumerate() {
            let Some(m) = map else { continue };
            let reach = land_reach(i);
            // From the viewer: across and along the map, from -1 to 1.
            let from = eye - m.middle;
            let x = (m.east / reach)
                .as_vec3()
                .extend((from.dot(m.east) / reach) as f32);
            let y = (m.north / reach)
                .as_vec3()
                .extend((from.dot(m.north) / reach) as f32);
            let more = Vec4::new(m.base as f32, reach as f32, 0.0, 0.0);
            all[FIRST_LAND + i * 3] = x;
            all[FIRST_LAND + i * 3 + 1] = y;
            all[FIRST_LAND + i * 3 + 2] = more;
            let proj = Mat4::from_cols(x, y, Vec4::ZERO, Vec4::W).transpose();
            write(DEPTH_MAPS + i, proj, more);
        }

        // The plants.
        let plants = has_plants && wanted;
        let clear = !plants && std::mem::take(&mut self.plants_drawn);
        if plants {
            self.plants_drawn = true;
            for (i, &reach) in PLANT_REACH.iter().enumerate() {
                let towards = if i == ABOVE {
                    up.as_vec3()
                } else {
                    lamp.towards
                };
                let proj = plant_view(eye, towards.as_dvec3(), reach);
                all[FIRST_PLANT + i * 4..FIRST_PLANT + i * 4 + 4]
                    .copy_from_slice(&proj.to_cols_array_2d().map(Vec4::from));
                write(i, proj, Vec4::ZERO);
            }
        }

        // The torch.
        let torch = torch.filter(|_| shading.shadows > 0.0);
        if let Some(t) = torch {
            let proj = torch_view(&t);
            all[FIRST_PLANT + TORCH * 4..FIRST_PLANT + TORCH * 4 + 4]
                .copy_from_slice(&proj.to_cols_array_2d().map(Vec4::from));
            write(TORCH, proj, Vec4::ZERO);
        }

        let known = self.land.iter().all(Option::is_some);
        all[0] = lamp.towards.extend(lamp.strength * shading.shadows);
        all[1] = Vec4::new(
            f32::from(u8::from(lamp.moon)),
            f32::from(u8::from(plants)),
            if known && wanted { low as f32 } else { 0.0 },
            shading.hollows,
        );
        let points = PLANT_REACH.map(|r| 2.0 * r / PLANT_SIDE as f32);
        all[2] = Vec4::new(points[0], points[1], 2.0 * PLANT_DEPTH, highest as f32);
        all[3] = Vec4::new(
            PLANT_REACH[0],
            PLANT_REACH[1],
            shading.mist,
            torch.map_or(0.0, |t| t.reach),
        );
        gpu.queue
            .write_buffer(&self.numbers, 0, bytemuck::bytes_of(&all));
        Work {
            depth: (0..PLANT_MAPS)
                .filter(|_| plants || clear)
                .chain(torch.map(|_| TORCH))
                .collect(),
            land,
        }
    }

    /// Starts drawing plants into one of their maps.
    pub fn begin_plants<'e>(
        &self,
        encoder: &'e mut wgpu::CommandEncoder,
        map: usize,
        clock: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) -> wgpu::RenderPass<'e> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("plant shadows"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.plant_views[map],
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: clock,
            ..Default::default()
        })
    }

    /// Starts drawing the land into one of its maps. Follow it with `open`.
    pub fn begin_land<'e>(
        &self,
        encoder: &'e mut wgpu::CommandEncoder,
        map: usize,
    ) -> wgpu::RenderPass<'e> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("land heights"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.land_views[map],
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    // Where there is no ground, nothing throws a shadow.
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: -20_000.0,
                        ..wgpu::Color::BLACK
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.land_depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        })
    }

    /// Works out how open each point of a land map is to the sky.
    pub fn open(&self, encoder: &mut wgpu::CommandEncoder, map: usize) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("openness"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.open_views[map],
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.open_pipeline);
        pass.set_bind_group(0, &self.open_binds[map], &[]);
        pass.draw(0..3, 0..1);
    }

    /// Metres from the viewer within which a plant can matter to a map.
    pub fn plant_reach(map: usize) -> f64 {
        if map == TORCH {
            return 50.0;
        }
        // The corner of the square, and the height of the tallest trees.
        f64::from(PLANT_REACH[map]) * std::f64::consts::SQRT_2 + 40.0
    }

    /// Whether a patch, given by its middle and reach, has ground on a land map.
    pub fn land_holds(&self, map: usize, center: DVec3, reach: f64) -> bool {
        self.land[map].is_some_and(|m| {
            let from = center - m.middle;
            let wide = land_reach(map) + reach;
            // Not the far side of the planet, which lies under the same square.
            center.dot(m.middle) > 0.0
                && from.dot(m.east).abs() < wide
                && from.dot(m.north).abs() < wide
        })
    }

    /// How many of a patch's points a land map may skip, as a power of two: no
    /// ground is drawn finer than the map can hold. `cells` lie along its side.
    pub fn land_steps(map: usize, reach: f64, cells: u32) -> usize {
        let point = 2.0 * land_reach(map) / f64::from(LAND_SIDE);
        let own = reach * std::f64::consts::SQRT_2 / f64::from(cells);
        ((point / own).log2().floor().max(0.0) as usize).min(cells.trailing_zeros() as usize)
    }

    /// Forgets the land, for another world.
    pub fn forget(&mut self) {
        self.land = [None; LAND_MAPS];
    }
}

/// Four-number groups in the block that `shade.wgsl` reads.
const FIRST_PLANT: usize = 4;
const FIRST_LAND: usize = FIRST_PLANT + 4 * DEPTH_MAPS;
const NUMBERS: usize = FIRST_LAND + 3 * LAND_MAPS;

/// Metres from the middle of a land map to its edge.
fn land_reach(map: usize) -> f64 {
    LAND_FIRST * f64::from(1u32 << (2 * map as u32))
}

/// From places relative to the viewer to the torch's map.
fn torch_view(t: &Torch) -> Mat4 {
    let ahead = t.ahead.normalize();
    let side = if ahead.y.abs() < 0.9 {
        ahead.cross(Vec3::Y)
    } else {
        ahead.cross(Vec3::X)
    }
    .normalize();
    let up = side.cross(ahead);
    let wide = (0.5 * TORCH_WIDE).tan();
    // Depth runs from 0 at the near end to 1 at the far one, as one over the way.
    let deep = t.reach / (t.reach - TORCH_NEAR);
    let row = |v: Vec3, more: f32| v.extend(more - v.dot(t.at));
    Mat4::from_cols(
        row(side / wide, 0.0),
        row(up / wide, 0.0),
        row(ahead * deep, -TORCH_NEAR * deep),
        row(ahead, 0.0),
    )
    .transpose()
}

/// From places relative to the viewer to a plant map, as light from
/// `towards` sees them. The map moves in whole points of its own, so that
/// the edges of shadows do not crawl when the viewer walks.
fn plant_view(eye: DVec3, towards: DVec3, reach: f32) -> Mat4 {
    let side = if towards.y.abs() < 0.9 {
        DVec3::Y
    } else {
        DVec3::X
    };
    let right = side.cross(towards).normalize();
    let along = towards.cross(right);
    let point = f64::from(2.0 * reach / PLANT_SIDE as f32);
    // Counted from a fixed place near by: from the planet's centre, the
    // slightest turn of the light would shift everything by metres.
    let near = eye - (eye / 64.0).round() * 64.0;
    let shift = |axis: DVec3| {
        let at = near.dot(axis);
        ((at - (at / point).floor() * point) / f64::from(reach)) as f32
    };
    let (r, a) = (
        (right / f64::from(reach)).as_vec3(),
        (along / f64::from(reach)).as_vec3(),
    );
    let l = towards.as_vec3() / (-2.0 * PLANT_DEPTH);
    Mat4::from_cols(
        r.extend(shift(right)),
        a.extend(shift(along)),
        l.extend(0.5),
        Vec4::W,
    )
    .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn land_maps_take_ground_no_finer_than_their_points() {
        for map in 0..LAND_MAPS {
            let point = 2.0 * land_reach(map) / f64::from(LAND_SIDE);
            for k in 0..40 {
                let reach = 10.0 * 1.5f64.powi(k);
                let steps = Shade::land_steps(map, reach, 64);
                let own = reach * std::f64::consts::SQRT_2 / 64.0;
                let drawn = own * f64::from(1u32 << steps);
                // Never coarser than the map, unless the ground itself is.
                assert!(drawn <= point.max(own) * 1.000_001, "{map} {reach}");
                // And not needlessly fine: twice as coarse would not do.
                assert!(steps == 6 || drawn * 2.0 > point, "{map} {reach}");
            }
        }
    }

    /// Whatever the eye sees of a wide picture lies on the torch's map, but for what
    /// is within arm's reach.
    #[test]
    fn the_torch_sees_what_the_eye_sees() {
        let t = Torch {
            at: Vec3::new(0.65, 0.30, 0.0),
            ahead: Vec3::NEG_Z,
            reach: 44.0,
        };
        let view = torch_view(&t);
        // 70 degrees high, 16 to 9.
        let (y, x) = (
            35f32.to_radians().tan(),
            35f32.to_radians().tan() * 16.0 / 9.0,
        );
        for far in [1.5f32, 4.0, 12.0, 40.0] {
            for corner in [
                (-1.0, -1.0),
                (1.0, -1.0),
                (-1.0, 1.0),
                (1.0, 1.0),
                (0.0, 0.0),
            ] {
                let p = Vec3::new(corner.0 * x, corner.1 * y, -1.0) * far;
                let at = view * p.extend(1.0);
                let at = at.truncate() / at.w;
                assert!(
                    at.x.abs() < 0.97 && at.y.abs() < 0.97,
                    "{far} m, {corner:?}: {at}"
                );
                assert!((0.0..1.0).contains(&at.z), "{at}");
            }
        }
    }

    /// A fixed place keeps its position within a point of the map, however
    /// the viewer moves. (Crossing into another cell of 64 m shifts it
    /// once, by less than one point; this walk stays within one.)
    #[test]
    fn shadows_do_not_crawl_when_walking() {
        let eye = DVec3::new(4_000_010.0, 3_000_010.0, 3_900_010.0);
        let towards = DVec3::new(0.3, 0.8, 0.5).normalize();
        let tree = eye + DVec3::new(3.0, -2.0, 5.0);
        let within = |eye: DVec3| {
            let p = plant_view(eye, towards, 34.0) * (tree - eye).as_vec3().extend(1.0);
            let at = (p.truncate().truncate() * 0.5 + 0.5) * PLANT_SIDE as f32;
            at - at.floor()
        };
        let first = within(eye);
        for step in 1..40 {
            let now = within(eye + DVec3::new(0.013, 0.021, -0.017) * f64::from(step));
            let off = (now - first).abs();
            let off = off.min(1.0 - off);
            assert!(off.max_element() < 0.06, "moved by {off} of a point");
        }
    }

    #[test]
    fn what_is_nearer_the_light_is_nearer_in_the_map() {
        let towards = DVec3::new(0.3, 0.8, 0.5).normalize();
        let view = plant_view(DVec3::X * 6.4e6, towards, 230.0);
        let depth = |m: f32| (view * (towards.as_vec3() * m).extend(1.0)).z;
        assert!(depth(10.0) < depth(0.0) && depth(0.0) < depth(-10.0));
        assert!((depth(0.0) - 0.5).abs() < 1.0e-6);
    }

    #[test]
    fn sun_and_moon_take_turns_without_a_jump() {
        let up = Vec3::Y;
        let moon = Vec3::new(0.3, 0.9, 0.0).normalize();
        let at = |s: f32| Lamp::choose(Vec3::new((1.0 - s * s).sqrt(), s, 0.0), moon, up);
        assert!(!at(0.4).moon && at(0.4).strength == 1.0);
        assert!(at(-0.4).moon && at(-0.4).strength == 1.0);
        assert!(at(-0.0499).strength < 0.02 && at(-0.0501).strength < 0.02);
    }
}
