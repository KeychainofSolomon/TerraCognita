//! Draws the world under the sea, while the eye is in it.
//!
//! The ground's own patches are drawn, but let down to the floor. The floor
//! is painted by the same text as the land, `planet.wgsl`, with the table of
//! the sea floor in front of it instead of the land's. In a few places the
//! floor differs from the land; those lines are exchanged here, see
//! [`shader_text`]. Nothing of this is touched while the eye is above water.

use crate::develop::LIGHT;
use crate::target::{Drawn, pipeline};
use crate::{Gpu, GroundText, PlantInstance, Way};
use bytemuck::{Pod, Zeroable};
use glam::{Vec3, Vec4};
use tc_coords::WorldPos;
use wgpu::util::DeviceExt;

/// Metres beyond which water hides everything.
pub const SIGHT: f64 = 260.0;
/// Metres within which bodies are drawn in full.
const IN_FULL: f32 = 18.0;
/// Bytes between the places of two patches: what graphics cards ask for.
const STEP: u64 = 256;

/// The eye under water.
#[derive(Clone, Debug)]
pub struct UnderView {
    /// Metres from the eye up to the surface.
    pub depth: f32,
    /// How much lives and drifts in the water, from 0 to 1.
    pub food: f32,
    /// Whether a lamp shines where it is dark.
    pub lamp: bool,
    /// What swims around, sorted by shape, and the place it is counted from.
    pub swimmers: Vec<(u16, PlantInstance)>,
    pub from: WorldPos,
}

/// What the renderer is told once about the sea floor.
pub struct SeaShapes {
    pub ground: GroundText,
    /// As for plants: place, part, skin and more, tint.
    pub corners: Vec<[f32; 9]>,
    pub triangles: Vec<u16>,
    pub forms: Vec<[(u32, u32, i32); 2]>,
    /// The surfaces: points along the side of a picture, and each from full
    /// size down.
    pub skins: (u32, Vec<Vec<Vec<u8>>>),
    /// How warm the sea's surface is over the whole planet: points across,
    /// points down from the south pole by the sine of the latitude, one
    /// number each, and the degrees that 0 and 255 stand for.
    pub warmth: (u32, u32, Vec<u8>, [f32; 2]),
}

/// What lives on one patch, on the graphics card.
pub(crate) struct Life {
    instances: wgpu::Buffer,
    /// Shape, first, how many, and metres it is drawn from.
    runs: Vec<(u16, u32, u32, f32)>,
}

impl Life {
    /// `life` is sorted by shape. The reach of each is in metres.
    pub fn new(gpu: &Gpu, life: &[(u16, PlantInstance)]) -> Option<Self> {
        if life.is_empty() {
            return None;
        }
        let mut runs: Vec<(u16, u32, u32, f32)> = Vec::new();
        for (k, (shape, one)) in life.iter().enumerate() {
            match runs.last_mut() {
                Some(run) if run.0 == *shape => run.2 += 1,
                _ => runs.push((*shape, k as u32, 1, one.reach)),
            }
        }
        let all: Vec<PlantInstance> = life.iter().map(|l| l.1).collect();
        Some(Self {
            instances: gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("sea life"),
                    contents: bytemuck::cast_slice(&all),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
            runs,
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SeaView {
    eye: Vec4,
}

/// A patch as the sea needs it.
pub(crate) struct SeaPatch<'a> {
    pub vertices: &'a wgpu::Buffer,
    pub triangles: &'a wgpu::Buffer,
    /// How many corners they have.
    pub corners: u32,
    pub life: Option<&'a Life>,
    /// Its centre from the eye.
    pub center: Vec3,
    /// Metres from the eye to its nearest floor.
    pub near: f32,
}

pub(crate) struct Sea {
    floor: wgpu::RenderPipeline,
    ceiling: wgpu::RenderPipeline,
    life: wgpu::RenderPipeline,
    open: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    view: wgpu::Buffer,
    places: wgpu::Buffer,
    bind: wgpu::BindGroup,
    corners: wgpu::Buffer,
    triangles: wgpu::Buffer,
    forms: Vec<[(u32, u32, i32); 2]>,
    skins: (wgpu::TextureView, wgpu::Sampler),
    warmth: (wgpu::Texture, wgpu::TextureView, wgpu::Sampler),
    swimmers: Option<Life>,
    /// Bodies drawn in the last frame, and calls that drew them.
    pub drawn: usize,
    pub calls: usize,
}

/// Exchanges a line that must be there once. If someone rewrites that line,
/// this says so at once instead of drawing something wrong.
fn exchange(text: &str, from: &str, to: &str) -> String {
    assert_eq!(
        text.matches(from).count(),
        1,
        "sea.rs exchanges this line of planet.wgsl, which has changed: {from}"
    );
    text.replacen(from, to, 1)
}

/// `planet.wgsl` as it paints the sea floor.
fn shader_text(way: Way, ground: &GroundText, [coldest, warmest]: [f32; 2]) -> String {
    let mut text = include_str!("planet.wgsl").to_string();
    for (from, to) in [
        // The warmth is the water's own, from the sea's table and not from
        // the air's.
        (
            "at[0] = baked.x * 70.0 - 30.0 - max(height, 0.0) * world_cools();",
            "at[0] = water_warmth(sea_warmth(up), -height);",
        ),
        // Under the covers lies sand or mud, not earth and turf.
        (
            "let soil = earth(warmth, rain);",
            "let soil = silt(height, warmth);",
        ),
        ("let turf = sward(warmth, rain, up);", "let turf = soil;"),
        // Waves ripple the sand of the shallows, as wind does a desert's.
        (
            "let dry = 1.0 - smoothstep(0.07, 0.25, rain);",
            "let dry = 1.0 - smoothstep(6.0, 40.0, -height);",
        ),
        // Painted figures give way to bodies nearer by than plants do.
        (
            "let painted = smoothstep(0.8 * g.ticks.y, g.ticks.y, length(still));",
            "let painted = smoothstep(14.0, 34.0, footprint / g.misc.y);",
        ),
    ] {
        text = exchange(&text, from, to);
    }
    let degrees =
        format!("const SEA_COLDEST: f32 = {coldest:?};\nconst SEA_WARMEST: f32 = {warmest:?};");
    [
        degrees.as_str(),
        ground.tables.as_str(),
        include_str!("tables.wgsl"),
        &way.shader(&text, ground),
        include_str!("gravity.wgsl"),
        include_str!("air.wgsl"),
        include_str!("clouds.wgsl"),
        include_str!("sun.wgsl"),
        include_str!("moons.wgsl"),
        include_str!("falling.wgsl"),
        include_str!("mood.wgsl"),
        include_str!("shade.wgsl"),
        include_str!("mist.wgsl"),
        include_str!("sea.wgsl"),
    ]
    .join("\n")
}

fn places(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::Buffer,
    skins: &(wgpu::TextureView, wgpu::Sampler),
    warmth: &(wgpu::Texture, wgpu::TextureView, wgpu::Sampler),
    patches: u64,
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("places of patches with sea life"),
        size: patches * STEP,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("sea"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: view.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &buffer,
                    offset: 0,
                    size: wgpu::BufferSize::new(16),
                }),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::TextureView(&skins.0),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: wgpu::BindingResource::Sampler(&skins.1),
            },
            wgpu::BindGroupEntry {
                binding: 4,
                resource: wgpu::BindingResource::TextureView(&warmth.1),
            },
            wgpu::BindGroupEntry {
                binding: 5,
                resource: wgpu::BindingResource::Sampler(&warmth.2),
            },
        ],
    });
    (buffer, bind)
}

/// The surfaces as one stack of pictures. Points stay hard-edged up close, as
/// the look asks.
fn skins(gpu: &Gpu, (side, all): &(u32, Vec<Vec<Vec<u8>>>)) -> (wgpu::TextureView, wgpu::Sampler) {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("skins"),
        size: wgpu::Extent3d {
            width: *side,
            height: *side,
            depth_or_array_layers: all.len() as u32,
        },
        mip_level_count: all[0].len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (layer, sizes) in all.iter().enumerate() {
        for (level, pixels) in sizes.iter().enumerate() {
            let wide = side >> level;
            gpu.queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * wide),
                    rows_per_image: Some(wide),
                },
                wgpu::Extent3d {
                    width: wide,
                    height: wide,
                    depth_or_array_layers: 1,
                },
            );
        }
    }
    let view = texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    });
    let look = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("skins"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Nearest,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    });
    (view, look)
}

/// The warmth of the sea's surface as one picture round the planet, read
/// smoothly between its points.
fn warmth(
    gpu: &Gpu,
    picture: &(u32, u32, Vec<u8>, [f32; 2]),
) -> (wgpu::Texture, wgpu::TextureView, wgpu::Sampler) {
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("warmth of the sea"),
        size: wgpu::Extent3d {
            width: picture.0,
            height: picture.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::R8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    write_warmth(gpu, &texture, picture);
    let look = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("warmth of the sea"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    (texture, view, look)
}

fn write_warmth(
    gpu: &Gpu,
    texture: &wgpu::Texture,
    (wide, high, all, _): &(u32, u32, Vec<u8>, [f32; 2]),
) {
    assert_eq!(
        (texture.width(), texture.height()),
        (*wide, *high),
        "the sea's warmth keeps its size"
    );
    gpu.queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        all,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(*wide),
            rows_per_image: Some(*high),
        },
        wgpu::Extent3d {
            width: *wide,
            height: *high,
            depth_or_array_layers: 1,
        },
    );
}

impl Sea {
    /// Another planet's sea: its warmth in place of the last one's. The
    /// degrees that 0 and 255 stand for stay as they were.
    pub fn set_warmth(&self, gpu: &Gpu, picture: &(u32, u32, Vec<u8>, [f32; 2])) {
        write_warmth(gpu, &self.warmth.0, picture);
    }

    pub fn new(
        gpu: &Gpu,
        globals: &wgpu::BindGroupLayout,
        shade: &wgpu::BindGroupLayout,
        weather: &wgpu::BindGroupLayout,
        shapes: &SeaShapes,
        ground_buffers: &[Option<wgpu::VertexBufferLayout>],
        body_buffers: &[Option<wgpu::VertexBufferLayout>],
    ) -> Self {
        let device = &gpu.device;
        let entry = |binding, moves, size| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: moves,
                min_binding_size: wgpu::BufferSize::new(size),
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sea"),
            entries: &[
                entry(0, false, 16),
                entry(1, true, 16),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipes = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sea"),
            bind_group_layouts: &[
                Some(globals),
                Some(weather),
                Some(&layout),
                // The shading and the tables, as the land has them: the
                // one who draws binds them.
                Some(shade),
            ],
            immediate_size: 0,
        });
        let way = Way::usual_on(gpu.info.backend);
        // Safety: every loop of these shaders counts up to a fixed end.
        let module = unsafe {
            device.create_shader_module_trusted(
                wgpu::ShaderModuleDescriptor {
                    label: Some("sea"),
                    source: wgpu::ShaderSource::Wgsl(
                        shader_text(way, &shapes.ground, shapes.warmth.3).into(),
                    ),
                },
                wgpu::ShaderRuntimeChecks {
                    force_loop_bounding: way.guarded,
                    ..Default::default()
                },
            )
        };
        let make =
            |stages, buffers, drawn| pipeline(gpu, LIGHT, &pipes, &module, stages, buffers, drawn);
        let view = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sea view"),
            size: size_of::<SeaView>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let skins = skins(gpu, &shapes.skins);
        let warmth = warmth(gpu, &shapes.warmth);
        let (places, bind) = places(gpu, &layout, &view, &skins, &warmth, 64);
        let fixed = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        let make = &make;
        let both = Drawn::BothSides;
        let [floor, ceiling, life, open] = std::thread::scope(|scope| {
            [
                scope.spawn(move || make(("vs_floor", "fs_floor"), ground_buffers, both)),
                scope.spawn(move || make(("vs_ground", "fs_ceiling"), ground_buffers, both)),
                scope.spawn(move || make(("vs_life", "fs_life"), body_buffers, both)),
                scope.spawn(move || make(("vs_sky", "fs_open_water"), &[], Drawn::Sky)),
            ]
            .map(|by| by.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
        });
        Self {
            floor,
            ceiling,
            life,
            open,
            layout,
            view,
            places,
            bind,
            corners: fixed(
                "sea life corners",
                bytemuck::cast_slice(&shapes.corners),
                wgpu::BufferUsages::VERTEX,
            ),
            triangles: fixed(
                "sea life triangles",
                bytemuck::cast_slice(&shapes.triangles),
                wgpu::BufferUsages::INDEX,
            ),
            forms: shapes.forms.clone(),
            skins,
            warmth,
            swimmers: None,
            drawn: 0,
            calls: 0,
        }
    }

    /// Hands over what changes with every frame. Before the pass begins.
    pub fn prepare(&mut self, gpu: &Gpu, under: &UnderView, eye: WorldPos, patches: &[SeaPatch]) {
        self.swimmers = Life::new(gpu, &under.swimmers);
        // The last place is that of what swims.
        let from = under.from.relative_to(eye).0;
        let count = patches.len() as u64 + 1;
        let view = SeaView {
            eye: Vec4::new(
                under.depth,
                under.food,
                f32::from(u8::from(under.lamp)),
                0.0,
            ),
        };
        gpu.queue
            .write_buffer(&self.view, 0, bytemuck::bytes_of(&view));
        if count * STEP > self.places.size() {
            let room = count.next_power_of_two();
            (self.places, self.bind) = places(
                gpu,
                &self.layout,
                &self.view,
                &self.skins,
                &self.warmth,
                room,
            );
        }
        let mut bytes = vec![0u8; (count * STEP) as usize];
        for (k, center) in patches.iter().map(|p| p.center).chain([from]).enumerate() {
            let at = k * STEP as usize;
            bytes[at..at + 16].copy_from_slice(bytemuck::bytes_of(&center.extend(0.0).to_array()));
        }
        gpu.queue.write_buffer(&self.places, 0, &bytes);
    }

    /// Draws all. `offsets` holds, for each of `patches`, where it lies.
    pub fn draw(
        &mut self,
        pass: &mut wgpu::RenderPass,
        patches: &[SeaPatch],
        offsets: &wgpu::Buffer,
    ) {
        self.drawn = 0;
        self.calls = 0;
        pass.set_bind_group(2, &self.bind, &[0]);
        if !patches.is_empty() {
            for pipe in [&self.floor, &self.ceiling] {
                pass.set_pipeline(pipe);
                pass.set_vertex_buffer(1, offsets.slice(..));
                for (i, p) in (0u32..).zip(patches) {
                    pass.set_index_buffer(p.triangles.slice(..), wgpu::IndexFormat::Uint16);
                    pass.set_vertex_buffer(0, p.vertices.slice(..));
                    pass.draw_indexed(0..p.corners, 0, i..i + 1);
                }
            }
        }
        pass.set_pipeline(&self.life);
        pass.set_index_buffer(self.triangles.slice(..), wgpu::IndexFormat::Uint16);
        pass.set_vertex_buffer(0, self.corners.slice(..));
        let swimming = self.swimmers.as_ref().map(|s| (patches.len(), s, 0.0));
        let living = patches
            .iter()
            .enumerate()
            .filter_map(|(k, p)| Some((k, p.life?, p.near)));
        for (k, life, near) in living.chain(swimming) {
            pass.set_bind_group(2, &self.bind, &[(k as u64 * STEP) as u32]);
            pass.set_vertex_buffer(1, life.instances.slice(..));
            let simple = usize::from(near > IN_FULL);
            for (shape, first, count, reach) in &life.runs {
                if near > *reach {
                    continue;
                }
                let (start, corners, base) = self.forms[usize::from(*shape)][simple];
                pass.draw_indexed(start..start + corners, base, *first..first + count);
                self.drawn += *count as usize;
                self.calls += 1;
            }
        }
        pass.set_pipeline(&self.open);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines that the floor exchanges are still in the land's text.
    #[test]
    fn the_floor_is_painted_by_the_lands_own_text() {
        let ground = GroundText {
            tables: String::new(),
            amounts: String::new(),
            seats: String::new(),
        };
        let text = shader_text(Way::usual_on(wgpu::Backend::Vulkan), &ground, [-2.0, 32.0]);
        assert!(text.contains("let soil = silt(height, warmth);"));
        assert!(!text.contains("let soil = earth(warmth, rain);"));
    }
}
