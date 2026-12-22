//! Draws a planet from patches of ground.
//!
//! This part does not know how the ground was made. It is handed finished
//! patches and draws whatever it has.

use crate::target::{Lens, SceneTarget, UniformBlock, pipeline};
use crate::{Gpu, View};
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Mat4, Vec3, Vec4};
use tc_coords::WorldPos;
use wgpu::util::DeviceExt;

/// One point of ground, packed into 20 bytes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct PatchVertex {
    offset: [f32; 3],
    normal: [i16; 2],
    height: f32,
}

impl PatchVertex {
    /// `offset` is measured from the patch centre and `height` from sea level, in metres.
    pub fn new(offset: [f32; 3], normal: [f32; 3], height: f32) -> Self {
        Self {
            offset,
            normal: pack_direction(Vec3::from(normal)),
            height,
        }
    }
}

/// Folds a direction onto a square, so that two small numbers describe it.
fn pack_direction(n: Vec3) -> [i16; 2] {
    let n = n / (n.x.abs() + n.y.abs() + n.z.abs());
    let sign = |v: f32| if v < 0.0 { -1.0 } else { 1.0 };
    let (x, y) = if n.z >= 0.0 {
        (n.x, n.y)
    } else {
        ((1.0 - n.y.abs()) * sign(n.x), (1.0 - n.x.abs()) * sign(n.y))
    };
    [x, y].map(|v| (v * 32767.0).round() as i16)
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_proj: Mat4,
    cam_x: Vec4,
    cam_y: Vec4,
    cam_z: Vec4,
    sun: Vec4,
    /// Planet centre as seen from the camera; w is the radius.
    center: Vec4,
    /// x: camera height above sea level.
    misc: Vec4,
}

struct Patch {
    center: WorldPos,
    /// Metres from the centre to the farthest point.
    reach: f64,
    vertices: wgpu::Buffer,
}

pub struct PlanetRenderer {
    globals: UniformBlock,
    ground: wgpu::RenderPipeline,
    sky: wgpu::RenderPipeline,
    indices: wgpu::Buffer,
    index_count: u32,
    patches: Vec<Patch>,
    offsets: wgpu::Buffer,
    drawn: usize,
}

impl PlanetRenderer {
    /// `triangles` lists the corners of every triangle; all patches share it.
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat, triangles: &[u16]) -> Self {
        let module = gpu
            .device
            .create_shader_module(wgpu::include_wgsl!("planet.wgsl"));
        let globals = UniformBlock::new(gpu, size_of::<Globals>());
        let buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<PatchVertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Snorm16x2, 2 => Float32],
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: 12,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![3 => Float32x3],
            }),
        ];
        let make = |stages, buffers: &[_], sky| {
            pipeline(gpu, format, &globals.layout, &module, stages, buffers, sky)
        };
        Self {
            ground: make(("vs_ground", "fs_ground"), &buffers, false),
            sky: make(("vs_sky", "fs_sky"), &[], true),
            indices: gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("patch triangles"),
                    contents: bytemuck::cast_slice(triangles),
                    usage: wgpu::BufferUsages::INDEX,
                }),
            index_count: triangles.len() as u32,
            patches: Vec::new(),
            offsets: offsets_buffer(gpu, 64),
            drawn: 0,
            globals,
        }
    }

    pub fn add_patch(&mut self, gpu: &Gpu, center: WorldPos, vertices: &[PatchVertex]) {
        let reach = vertices
            .iter()
            .map(|v| Vec3::from(v.offset).length())
            .fold(0.0, f32::max);
        self.patches.push(Patch {
            center,
            reach: f64::from(reach),
            vertices: gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("patch"),
                    contents: bytemuck::cast_slice(vertices),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
        });
    }

    pub fn clear(&mut self) {
        self.patches.clear();
    }

    pub fn patch_count(&self) -> usize {
        self.patches.len()
    }

    /// Patches that were in sight in the last frame.
    pub fn patches_drawn(&self) -> usize {
        self.drawn
    }

    /// Records the drawing of one frame into `encoder`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        scene: &mut SceneTarget,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: (u32, u32),
        view: &View,
        radius: f64,
        sun: DVec3,
    ) {
        let lens = Lens::new(view, size);
        let center = WorldPos(DVec3::ZERO).relative_to(view.pos).0;
        let globals = Globals {
            view_proj: lens.view_proj,
            cam_x: lens.right.extend(0.0),
            cam_y: lens.up.extend(0.0),
            cam_z: lens.forward.extend(0.0),
            sun: sun.normalize().as_vec3().extend(0.0),
            center: center.extend(radius as f32),
            misc: Vec4::new((view.pos.0.length() - radius) as f32, 0.0, 0.0, 0.0),
        };
        gpu.queue
            .write_buffer(&self.globals.buffer, 0, bytemuck::bytes_of(&globals));

        let sight = Sight::new(view, &lens, radius);
        let visible: Vec<&Patch> = self.patches.iter().filter(|p| sight.reaches(p)).collect();
        self.drawn = visible.len();
        let offsets: Vec<[f32; 3]> = visible
            .iter()
            .map(|p| p.center.relative_to(view.pos).0.to_array())
            .collect();
        let bytes: &[u8] = bytemuck::cast_slice(&offsets);
        if bytes.len() as u64 > self.offsets.size() {
            self.offsets = offsets_buffer(gpu, offsets.len().next_power_of_two());
        }
        if !bytes.is_empty() {
            gpu.queue.write_buffer(&self.offsets, 0, bytes);
        }

        {
            let mut pass = scene.begin(gpu, encoder, target, size);
            pass.set_bind_group(0, &self.globals.bind, &[]);
            if !visible.is_empty() {
                pass.set_pipeline(&self.ground);
                pass.set_index_buffer(self.indices.slice(..), wgpu::IndexFormat::Uint16);
                pass.set_vertex_buffer(1, self.offsets.slice(..));
                for (i, p) in (0u32..).zip(&visible) {
                    pass.set_vertex_buffer(0, p.vertices.slice(..));
                    pass.draw_indexed(0..self.index_count, 0, i..i + 1);
                }
            }
            pass.set_pipeline(&self.sky);
            pass.draw(0..3, 0..1);
        }
        scene.finish(encoder);
    }
}

/// Highest mountains to allow for when deciding what is behind the horizon.
const HIGHEST_GROUND: f64 = 12_000.0;

/// Decides which patches the camera could possibly see.
struct Sight {
    camera: WorldPos,
    radius: f64,
    /// Angle around the planet, from below the camera to the farthest visible peak.
    horizon: f64,
    /// Inward directions of the four sides of the view.
    sides: [DVec3; 4],
}

impl Sight {
    fn new(view: &View, lens: &Lens, radius: f64) -> Self {
        let dip = |height: f64| (radius / (radius + height.max(0.0))).acos();
        let forward = lens.forward.as_dvec3();
        let side = |edge: Vec3, sign: f64| {
            let edge = edge.as_dvec3();
            (forward * edge.length() + edge.normalize() * sign).normalize()
        };
        Self {
            camera: view.pos,
            radius,
            horizon: dip(view.pos.0.length() - radius) + dip(HIGHEST_GROUND),
            sides: [
                side(lens.right, 1.0),
                side(lens.right, -1.0),
                side(lens.up, 1.0),
                side(lens.up, -1.0),
            ],
        }
    }

    fn reaches(&self, p: &Patch) -> bool {
        let angle = p.center.0.angle_between(self.camera.0);
        let own = 2.0 * (p.reach / (2.0 * self.radius)).min(1.0).asin();
        let to_patch = p.center.0 - self.camera.0;
        angle <= self.horizon + own && self.sides.iter().all(|s| to_patch.dot(*s) >= -p.reach)
    }
}

fn offsets_buffer(gpu: &Gpu, patches: usize) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("patch positions"),
        size: patches as u64 * 12,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
