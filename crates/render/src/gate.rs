//! Draws the mouth of a gate. How light bends there is the world
//! generator's to say (`tc_worldgen::gate`); see `gate.wgsl`.

use crate::Gpu;
use crate::target::{Drawn, pipeline};
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Vec3, Vec4};
use tc_coords::WorldPos;

/// Lines of sight from the middle of the mouth to its rim.
pub const LINES: usize = 400;

/// What is to be seen of a gate from where the watcher stands.
#[derive(Clone, Debug)]
pub struct MouthView {
    /// Its middle, from the middle of the world.
    pub at: DVec3,
    /// The angle of its rim, in radians.
    pub rim: f32,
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

pub(crate) struct Mouth {
    pub layout: wgpu::BindGroupLayout,
    buffer: wgpu::Buffer,
    bind: wgpu::BindGroup,
    pipe: Option<wgpu::RenderPipeline>,
    pub view: Option<MouthView>,
}

impl Mouth {
    pub fn new(gpu: &Gpu) -> Self {
        let size = size_of::<Told>() as u64;
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("mouth of a gate"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 9,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(size),
                    },
                    count: None,
                }],
            });
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("mouth of a gate"),
            size,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("mouth of a gate"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 9,
                resource: buffer.as_entire_binding(),
            }],
        });
        Self {
            layout,
            buffer,
            bind,
            pipe: None,
            view: None,
        }
    }

    /// The way of drawing it, made from the planet's own drawing code.
    pub fn set_pipe(
        &mut self,
        gpu: &Gpu,
        layout: &wgpu::PipelineLayout,
        module: &wgpu::ShaderModule,
    ) {
        self.pipe = Some(pipeline(
            gpu,
            crate::develop::LIGHT,
            layout,
            module,
            ("vs_mouth", "fs_mouth"),
            &[],
            Drawn::BothSides,
        ));
    }

    pub fn prepare(&self, gpu: &Gpu, eye: WorldPos) {
        let Some(v) = &self.view else { return };
        let at = WorldPos(v.at).relative_to(eye).0;
        let [east, up, north] = v.bearings;
        let mut lines = [0.0; LINES];
        for (to, from) in lines.iter_mut().zip(&v.lines) {
            *to = *from;
        }
        let told = Told {
            at: at.extend(v.rim).to_array(),
            east: east.extend(v.closes).to_array(),
            up: up.extend(v.lines.len().min(LINES) as f32).to_array(),
            north: north.extend(if v.on_world { 1.0 } else { 0.0 }).to_array(),
            sun: v.sun.extend(0.0).to_array(),
            home: v.home.to_array(),
            ground: v.ground.extend(v.hangs).to_array(),
            lines,
        };
        gpu.queue
            .write_buffer(&self.buffer, 0, bytemuck::bytes_of(&told));
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass) {
        if let (Some(pipe), Some(_)) = (&self.pipe, &self.view) {
            pass.set_pipeline(pipe);
            pass.set_bind_group(2, &self.bind, &[]);
            pass.draw(0..6, 0..1);
        }
    }
}
