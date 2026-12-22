//! Draws a scene of simple objects on flat ground.

use crate::Gpu;
use crate::mesh::{self, Mesh, Vertex};
use crate::timing::GpuTimer;
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Mat4, Quat, Vec3, Vec4};
use tc_coords::{LocalFrame, WorldPos};
use wgpu::util::DeviceExt;

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// Closest visible distance, in metres.
pub const NEAR_PLANE: f32 = 0.1;
const SAMPLES: u32 = 4;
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

struct Targets {
    size: (u32, u32),
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
}

pub struct Renderer {
    format: wgpu::TextureFormat,
    globals: wgpu::Buffer,
    bind: wgpu::BindGroup,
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
    targets: Option<Targets>,
    timer: Option<GpuTimer>,
    // Kept between frames so that drawing does not allocate memory.
    scratch: [Vec<Instance>; 2],
}

impl Renderer {
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::include_wgsl!("scene.wgsl"));
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: size_of::<Globals>() as u64,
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
                resource: globals.as_entire_binding(),
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("scene"),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });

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
        let pipeline = |vs: &str, fs: &str, buffers: &[Option<wgpu::VertexBufferLayout>]| {
            let sky = vs == "vs_sky";
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vs),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: (!sky).then_some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(!sky),
                    // Reversed depth: larger is closer. The sky passes only where nothing was drawn.
                    depth_compare: Some(if sky {
                        wgpu::CompareFunction::GreaterEqual
                    } else {
                        wgpu::CompareFunction::Greater
                    }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: SAMPLES,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(format.into())],
                }),
                multiview_mask: None,
                cache: None,
            })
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
            format,
            object_pipeline: pipeline("vs_object", "fs_object", &object_buffers),
            ground_pipeline: pipeline("vs_object", "fs_ground", &object_buffers),
            baked_object_pipeline: pipeline("vs_baked", "fs_object", &baked_buffers),
            baked_ground_pipeline: pipeline("vs_baked", "fs_ground", &baked_buffers),
            sky_pipeline: pipeline("vs_sky", "fs_sky", &[]),
            cube: upload(mesh::cube()),
            sphere: upload(mesh::sphere()),
            ground: upload(mesh::ground()),
            instances: GrowBuffer::new(gpu, wgpu::BufferUsages::VERTEX),
            baked_vertices: GrowBuffer::new(gpu, wgpu::BufferUsages::VERTEX),
            baked_indices: GrowBuffer::new(gpu, wgpu::BufferUsages::INDEX),
            targets: None,
            timer: GpuTimer::new(gpu),
            scratch: Default::default(),
            globals,
            bind,
        }
    }

    fn make_targets(&self, gpu: &Gpu, size: (u32, u32)) -> Targets {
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
        Targets {
            size,
            color: make("scene colour", self.format),
            depth: make("scene depth", DEPTH_FORMAT),
        }
    }

    /// Records the drawing of one frame into `encoder`.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: (u32, u32),
        view: &View,
        ground: &LocalFrame,
        sun: DVec3,
        objects: &[Object],
        precision: Precision,
    ) {
        if self.targets.as_ref().is_none_or(|t| t.size != size) {
            self.targets = Some(self.make_targets(gpu, size));
        }
        let aspect = size.0 as f32 / size.1 as f32;
        gpu.queue.write_buffer(
            &self.globals,
            0,
            bytemuck::bytes_of(&globals(view, aspect, ground, sun)),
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

        let targets = self.targets.as_ref().expect("created above");
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &targets.color,
                    depth_slice: None,
                    resolve_target: Some(target),
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Discard,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &targets.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0), // 0 is infinitely far away
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: self.timer.as_ref().map(|t| t.pass_writes()),
                ..Default::default()
            });
            pass.set_bind_group(0, &self.bind, &[]);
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

/// Rotation that takes mesh axes (x, y, z) to (east, north, up).
fn frame_rotation(f: &LocalFrame) -> Quat {
    Quat::from_mat3(&glam::Mat3::from_cols(
        f.east.as_vec3(),
        f.north.as_vec3(),
        f.up.as_vec3(),
    ))
}

fn globals(view: &View, aspect: f32, ground: &LocalFrame, sun: DVec3) -> Globals {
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
        view_proj: projection(view.fov_y, aspect) * rotation,
        cam_x: (x * tan * aspect).extend(0.0),
        cam_y: (y * tan).extend(0.0),
        cam_z: z.extend(0.0),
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
