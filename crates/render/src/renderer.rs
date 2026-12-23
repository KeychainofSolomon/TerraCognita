//! Draws a scene of simple objects on flat ground.

use crate::Gpu;
use crate::mesh::{self, Mesh, Vertex};
use crate::target::{Drawn, Lens, SceneTarget, UniformBlock, pipeline};
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Mat4, Quat, Vec3, Vec4};
use tc_coords::{LocalFrame, WorldPos};
use wgpu::util::DeviceExt;

const GRID_LEVELS: usize = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Cube,
    Sphere,
}

/// Something to draw. The shape is one metre across before scaling.
#[derive(Clone, Copy, Debug)]
pub struct Object {
    pub shape: Shape,
    pub pos: WorldPos,
    pub rotation: Quat,
    pub scale: Vec3,
    pub color: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Precision {
    /// 64-bit positions, converted relative to the camera.
    CameraRelative,
    /// 32-bit positions from the planet's centre. For demonstration only.
    Naive,
}

/// Where the camera is and how it looks.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub pos: WorldPos,
    pub forward: DVec3,
    pub up: DVec3,
    pub fov_y: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_proj: Mat4,
    cam_x: Vec4,
    cam_y: Vec4,
    cam_z: Vec4,
    east: Vec4,
    north: Vec4,
    up: Vec4,
    sun: Vec4,
    grid: [Vec4; GRID_LEVELS],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    offset: [f32; 3],
    rotation: [f32; 4],
    scale: [f32; 3],
    color: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Baked {
    rel: [f32; 3],
    normal: [f32; 3],
    color: [f32; 3],
}

struct GpuMesh {
    cpu: Mesh,
    vertices: wgpu::Buffer,
    indices: wgpu::Buffer,
}

/// A buffer that is replaced by a larger one when it runs out of room.
struct GrowBuffer {
    buffer: wgpu::Buffer,
    usage: wgpu::BufferUsages,
}

impl GrowBuffer {
    fn new(gpu: &Gpu, usage: wgpu::BufferUsages) -> Self {
        Self {
            buffer: Self::make(gpu, usage, 64 * 1024),
            usage,
        }
    }

    fn make(gpu: &Gpu, usage: wgpu::BufferUsages, size: u64) -> wgpu::Buffer {
        gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("per-frame data"),
            size,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    fn write(&mut self, gpu: &Gpu, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        if bytes.len() as u64 > self.buffer.size() {
            self.buffer = Self::make(gpu, self.usage, (bytes.len() as u64).next_power_of_two());
        }
        gpu.queue.write_buffer(&self.buffer, 0, bytes);
    }
}

pub struct Renderer {
    globals: UniformBlock,
    object_pipeline: wgpu::RenderPipeline,
    ground_pipeline: wgpu::RenderPipeline,
    baked_object_pipeline: wgpu::RenderPipeline,
    baked_ground_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    cube: GpuMesh,
    sphere: GpuMesh,
    ground: GpuMesh,
    instances: GrowBuffer,
    baked_vertices: GrowBuffer,
    baked_indices: GrowBuffer,
    // Kept between frames so that drawing does not allocate memory.
    scratch: [Vec<Instance>; 2],
}

impl Renderer {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::include_wgsl!("scene.wgsl"));
        let globals = UniformBlock::new(gpu, size_of::<Globals>());

        let object_buffers = [
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3],
            }),
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<Instance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![
                    2 => Float32x3, 3 => Float32x4, 4 => Float32x3, 5 => Float32x3
                ],
            }),
        ];
        let baked_buffers = [Some(wgpu::VertexBufferLayout {
            array_stride: size_of::<Baked>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x3],
        })];
        let make = |vs, fs, buffers: &[_], sky| {
            pipeline(
                gpu,
                format,
                &globals.layout,
                &module,
                (vs, fs),
                buffers,
                if sky { Drawn::Sky } else { Drawn::Solid },
            )
        };

        let upload = |cpu: Mesh| {
            let make = |label, contents: &[u8], usage| {
                device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents,
                    usage,
                })
            };
            GpuMesh {
                vertices: make(
                    "vertices",
                    bytemuck::cast_slice(&cpu.vertices),
                    wgpu::BufferUsages::VERTEX,
                ),
                indices: make(
                    "indices",
                    bytemuck::cast_slice(&cpu.indices),
                    wgpu::BufferUsages::INDEX,
                ),
                cpu,
            }
        };

        Self {
            object_pipeline: make("vs_object", "fs_object", &object_buffers, false),
            ground_pipeline: make("vs_object", "fs_ground", &object_buffers, false),
            baked_object_pipeline: make("vs_baked", "fs_object", &baked_buffers, false),
            baked_ground_pipeline: make("vs_baked", "fs_ground", &baked_buffers, false),
            sky_pipeline: make("vs_sky", "fs_sky", &[], true),
            cube: upload(mesh::cube()),
            sphere: upload(mesh::sphere()),
            ground: upload(mesh::ground()),
            instances: GrowBuffer::new(gpu, wgpu::BufferUsages::VERTEX),
            baked_vertices: GrowBuffer::new(gpu, wgpu::BufferUsages::VERTEX),
            baked_indices: GrowBuffer::new(gpu, wgpu::BufferUsages::INDEX),
            scratch: Default::default(),
            globals,
        }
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
        ground: &LocalFrame,
        sun: DVec3,
        objects: &[Object],
        precision: Precision,
    ) {
        gpu.queue.write_buffer(
            &self.globals.buffer,
            0,
            bytemuck::bytes_of(&globals(view, size, ground, sun)),
        );

        // The ground mesh follows the camera; its grid lines do not.
        let cam = ground.local(view.pos);
        let ground_object = Object {
            shape: Shape::Cube, // unused
            pos: ground.at(cam.x, cam.y, 0.0),
            rotation: frame_rotation(ground),
            scale: Vec3::ONE,
            color: Vec3::ONE,
        };

        let mut counts = [0u32; 2];
        let mut baked_ranges = [0u32; 2];
        match precision {
            Precision::CameraRelative => {
                let [all, spheres] = &mut self.scratch;
                all.clear();
                spheres.clear();
                all.push(instance(&ground_object, view.pos));
                for o in objects {
                    let i = instance(o, view.pos);
                    if o.shape == Shape::Cube {
                        all.push(i)
                    } else {
                        spheres.push(i)
                    }
                }
                counts = [all.len() as u32 - 1, spheres.len() as u32];
                all.append(spheres);
                self.instances.write(gpu, bytemuck::cast_slice(all));
            }
            Precision::Naive => {
                let (mut v, mut i) = (Vec::new(), Vec::new());
                bake(&mut v, &mut i, &self.ground.cpu, &ground_object, view.pos);
                baked_ranges[0] = i.len() as u32;
                for o in objects {
                    let mesh = if o.shape == Shape::Cube {
                        &self.cube
                    } else {
                        &self.sphere
                    };
                    bake(&mut v, &mut i, &mesh.cpu, o, view.pos);
                }
                baked_ranges[1] = i.len() as u32;
                self.baked_vertices.write(gpu, bytemuck::cast_slice(&v));
                self.baked_indices.write(gpu, bytemuck::cast_slice(&i));
            }
        }

        {
            let mut pass = scene.begin(gpu, encoder, target, size);
            pass.set_bind_group(0, &self.globals.bind, &[]);
            match precision {
                Precision::CameraRelative => {
                    pass.set_vertex_buffer(1, self.instances.buffer.slice(..));
                    let mut draw = |pipeline, mesh: &GpuMesh, range: std::ops::Range<u32>| {
                        if !range.is_empty() {
                            pass.set_pipeline(pipeline);
                            pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                            pass.set_index_buffer(
                                mesh.indices.slice(..),
                                wgpu::IndexFormat::Uint32,
                            );
                            pass.draw_indexed(0..mesh.cpu.indices.len() as u32, 0, range);
                        }
                    };
                    let [cubes, spheres] = counts;
                    draw(&self.object_pipeline, &self.cube, 1..1 + cubes);
                    draw(
                        &self.object_pipeline,
                        &self.sphere,
                        1 + cubes..1 + cubes + spheres,
                    );
                    draw(&self.ground_pipeline, &self.ground, 0..1);
                }
                Precision::Naive => {
                    let [ground_end, end] = baked_ranges;
                    pass.set_vertex_buffer(0, self.baked_vertices.buffer.slice(..));
                    pass.set_index_buffer(
                        self.baked_indices.buffer.slice(..),
                        wgpu::IndexFormat::Uint32,
                    );
                    pass.set_pipeline(&self.baked_object_pipeline);
                    pass.draw_indexed(ground_end..end, 0, 0..1);
                    pass.set_pipeline(&self.baked_ground_pipeline);
                    pass.draw_indexed(0..ground_end, 0, 0..1);
                }
            }
            pass.set_pipeline(&self.sky_pipeline);
            pass.draw(0..3, 0..1);
        }
        scene.finish(encoder);
    }
}

/// Rotation that takes mesh axes (x, y, z) to (east, north, up).
fn frame_rotation(f: &LocalFrame) -> Quat {
    Quat::from_mat3(&glam::Mat3::from_cols(
        f.east.as_vec3(),
        f.north.as_vec3(),
        f.up.as_vec3(),
    ))
}

fn globals(view: &View, size: (u32, u32), ground: &LocalFrame, sun: DVec3) -> Globals {
    let lens = Lens::new(view, size);
    let cam = ground.local(view.pos);
    let mut spacing = 1.0;
    let grid = std::array::from_fn(|_| {
        let wrapped = Vec4::new(
            cam.x.rem_euclid(spacing) as f32,
            cam.y.rem_euclid(spacing) as f32,
            0.0,
            0.0,
        );
        spacing *= 10.0;
        wrapped
    });
    Globals {
        view_proj: lens.view_proj,
        cam_x: lens.right.extend(0.0),
        cam_y: lens.up.extend(0.0),
        cam_z: lens.forward.extend(0.0),
        east: ground.east.as_vec3().extend(0.0),
        north: ground.north.as_vec3().extend(0.0),
        up: ground.up.as_vec3().extend(cam.z as f32),
        sun: sun.normalize().as_vec3().extend(0.0),
        grid,
    }
}

fn instance(o: &Object, camera: WorldPos) -> Instance {
    Instance {
        offset: o.pos.relative_to(camera).0.to_array(),
        rotation: o.rotation.to_array(),
        scale: o.scale.to_array(),
        color: o.color.to_array(),
    }
}

/// Converts every corner the wrong way, on the processor.
///
/// Not done on the graphics card because its compiler may reorder the sum and
/// accidentally repair the mistake.
fn bake(v: &mut Vec<Baked>, i: &mut Vec<u32>, mesh: &Mesh, o: &Object, camera: WorldPos) {
    let base = v.len() as u32;
    v.extend(mesh.vertices.iter().map(|m| {
        let corner = o
            .pos
            .offset((o.rotation * (Vec3::from(m.pos) * o.scale)).as_dvec3());
        Baked {
            rel: corner.naive_relative_to(camera).0.to_array(),
            normal: (o.rotation * (Vec3::from(m.normal) / o.scale)).to_array(),
            color: o.color.to_array(),
        }
    }));
    i.extend(mesh.indices.iter().map(|x| x + base));
}
