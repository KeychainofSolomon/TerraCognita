//! Draws the mouth of a gate. How light bends there is the world
//! generator's to say (`tc_worldgen::gate`); see `gate.wgsl`.

use crate::develop::{LIGHT, texture};
use crate::{Gpu, View};
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Vec3, Vec4};
use tc_coords::WorldPos;

/// Lines of sight: from the middle of the mouth to its rim, and as many from
/// straight away to the rim.
pub const LINES: usize = 800;

/// What is to be seen of a gate from where the watcher stands.
#[derive(Clone, Debug)]
pub struct MouthView {
    /// Its middle, from the middle of the world.
    pub at: DVec3,
    /// The angle of its rim, in radians.
    pub rim: f32,
    /// The angle out to which the light of the near place is bent.
    pub reach: f32,
    /// East, up and north where it stands.
    pub bearings: [Vec3; 3],
    /// How far round each line swings, and how they crowd towards the rim.
    pub lines: Vec<f32>,
    pub closes: f32,
    /// What it opens on: the world, or else a moon.
    pub on_world: bool,
    /// There, in that place's own east, up and north: its sun; the world in a
    /// moon's sky and the angle it takes up; the ground's colour; and how high
    /// the mouth hangs over it.
    pub sun: Vec3,
    pub home: Vec4,
    pub ground: Vec3,
    pub hangs: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Told {
    at: [f32; 4],
    east: [f32; 4],
    up: [f32; 4],
    north: [f32; 4],
    sun: [f32; 4],
    home: [f32; 4],
    ground: [f32; 4],
    lines: [f32; LINES],
}

/// The place behind a gate, as it is seen from the middle of its mouth: the
/// undeveloped light of six square pictures, one for each side.
pub struct Behind {
    light: wgpu::Texture,
    all: wgpu::TextureView,
    side: u32,
}

impl Behind {
    /// Of so many dots along each side.
    pub fn new(gpu: &Gpu, side: u32) -> Self {
        let light = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("behind the gate"),
            size: wgpu::Extent3d {
                width: side,
                height: side,
                depth_or_array_layers: 6,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: LIGHT,
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let all = light.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        Self { light, all, side }
    }

    pub(crate) fn light(&self) -> &wgpu::Texture {
        &self.light
    }

    pub fn side(&self) -> u32 {
        self.side
    }

    /// Where one looks for each of the six, and what is up in it, in the
    /// place's own bearings: east, up, north. `far_seen` in gate.wgsl reads
    /// them in the same order.
    pub const WAYS: [[Vec3; 2]; 6] = [
        [Vec3::X, Vec3::Y],
        [Vec3::NEG_X, Vec3::Y],
        [Vec3::Y, Vec3::Z],
        [Vec3::NEG_Y, Vec3::Z],
        [Vec3::Z, Vec3::Y],
        [Vec3::NEG_Z, Vec3::Y],
    ];
}

pub(crate) struct Mouth {
    layout: wgpu::BindGroupLayout,
    buffer: wgpu::Buffer,
    /// Keeps the picture; and draws the mouth and the bent light over it.
    pipes: Option<[wgpu::RenderPipeline; 2]>,
    /// The far place as it is, six pictures round the middle of its mouth; or
    /// a dark speck.
    far: Option<wgpu::TextureView>,
    speck: wgpu::TextureView,
    /// The picture as it was, and how large it is.
    kept: Option<(wgpu::TextureView, (u32, u32))>,
    pub view: Option<MouthView>,
}

impl Mouth {
    pub fn new(gpu: &Gpu) -> Self {
        let size = size_of::<Told>() as u64;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("mouth of a gate"),
                entries: &[
                    entry(
                        9,
                        wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: wgpu::BufferSize::new(size),
                        },
                    ),
                    entry(
                        10,
                        wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: false,
                        },
                    ),
                    entry(
                        11,
                        wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: true },
                            view_dimension: wgpu::TextureViewDimension::D2Array,
                            multisampled: false,
                        },
                    ),
                ],
            });
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mouth of a gate"),
            size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self {
            layout,
            buffer,
            pipes: None,
            far: None,
            speck: Behind::new(gpu, 1).all,
            kept: None,
            view: None,
        }
    }

    /// Shows the far place as it is from now on, or a made-up one again.
    pub fn open(&mut self, behind: Option<&Behind>) {
        self.far = behind.map(|b| b.all.clone());
    }

    /// The ways of drawing it, made from the planet's own drawing code. The
    /// layouts are those of the planet's numbers, the weather and the shade.
    pub fn set_pipes(
        &mut self,
        gpu: &Gpu,
        module: &wgpu::ShaderModule,
        [globals, weather, shade]: [&wgpu::BindGroupLayout; 3],
    ) {
        let layout = gpu
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("mouth of a gate"),
                bind_group_layouts: &[
                    Some(globals),
                    Some(weather),
                    Some(&self.layout),
                    Some(shade),
                ],
                immediate_size: 0,
            });
        let make = |name| {
            gpu.device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(name),
                    layout: Some(&layout),
                    vertex: wgpu::VertexState {
                        module,
                        entry_point: Some("vs_sky"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: Default::default(),
                    depth_stencil: None,
                    multisample: Default::default(),
                    fragment: Some(wgpu::FragmentState {
                        module,
                        entry_point: Some(name),
                        compilation_options: Default::default(),
                        targets: &[Some(LIGHT.into())],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
        };
        self.pipes = Some([make("fs_keep"), make("fs_mouth")]);
    }

    /// Whether anything of it could be in the picture.
    fn in_sight(&self, view: &View) -> Option<&MouthView> {
        let v = self.view.as_ref()?;
        let to = v.at - view.pos.0;
        // Half the picture's corner angle at the widest, and the ball's own.
        let ahead = to.normalize_or_zero().dot(view.forward).clamp(-1.0, 1.0);
        (ahead.acos() < f64::from(v.reach) + 1.2).then_some(v)
    }

    /// Draws it into a finished picture. Costs nothing where there is none.
    pub fn run(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        view: &View,
        picture: &wgpu::TextureView,
        size: (u32, u32),
        groups: [&wgpu::BindGroup; 3],
    ) {
        let Some(v) = self.in_sight(view) else { return };
        let at = WorldPos(v.at).relative_to(view.pos).0;
        let [east, up, north] = v.bearings;
        let mut lines = [0.0; LINES];
        for (to, from) in lines.iter_mut().zip(&v.lines) {
            *to = *from;
        }
        let told = Told {
            at: at.extend(v.rim).to_array(),
            east: east.extend(v.closes).to_array(),
            up: up.extend((v.lines.len().min(LINES) / 2) as f32).to_array(),
            north: north
                .extend(match (&self.far, v.on_world) {
                    (Some(_), _) => 2.0,
                    (None, true) => 1.0,
                    (None, false) => 0.0,
                })
                .to_array(),
            sun: v.sun.extend(v.reach).to_array(),
            home: v.home.to_array(),
            ground: v.ground.extend(v.hangs).to_array(),
            lines,
        };
        gpu.queue
            .write_buffer(&self.buffer, 0, bytemuck::bytes_of(&told));
        if self.kept.as_ref().is_none_or(|k| k.1 != size) {
            self.kept = Some((texture(gpu, "behind a gate", size), size));
        }
        let (Some([keep, mouth]), Some((kept, _))) = (&self.pipes, &self.kept) else {
            return;
        };
        for (pipe, from, to, load) in [
            (keep, picture, kept, wgpu::LoadOp::Clear(wgpu::Color::BLACK)),
            (mouth, kept, picture, wgpu::LoadOp::Load),
        ] {
            let reads = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("mouth of a gate"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 9,
                        resource: self.buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 10,
                        resource: wgpu::BindingResource::TextureView(from),
                    },
                    wgpu::BindGroupEntry {
                        binding: 11,
                        resource: wgpu::BindingResource::TextureView(
                            self.far.as_ref().unwrap_or(&self.speck),
                        ),
                    },
                ],
            });
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mouth of a gate"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: to,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load,
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, groups[0], &[]);
            pass.set_bind_group(1, groups[1], &[]);
            pass.set_bind_group(2, &reads, &[]);
            pass.set_bind_group(3, groups[2], &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
