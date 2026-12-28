//! Falling water: sheets of it that hang free before the rock, and the spray
//! where they strike (`mist.wgsl`). How the water flies is the world generator's to say
//! (`tc_worldgen::falling_water`); see `falls.wgsl`.

use crate::Gpu;
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Vec3, Vec4};
use tc_coords::WorldPos;
use wgpu::util::DeviceExt;

/// A corner of a sheet.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct FallCorner {
    /// Metres from the sheet's middle.
    pub at: [f32; 3],
    /// Metres across the river, seconds since the edge, metres of the way
    /// since, and how white it is.
    pub on: [f32; 4],
    /// How much water goes there, and which layer it is, 0 the front one.
    pub much: [f32; 2],
}

pub(crate) const CORNERS: [wgpu::VertexAttribute; 3] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x4, 2 => Float32x2];
pub(crate) const PLACES: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![3 => Float32x4];

/// The spray that hangs over where a fall strikes: a body of mist with an
/// inside, which `mist.wgsl` walks through.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spray {
    /// Along the line where the water strikes, metres from the fall's middle.
    pub line: [Vec3; 4],
    /// Which way it is thrown, a length of 1.
    pub away: Vec3,
    /// Metres that it reaches aside, and up.
    pub wide: f32,
    pub tall: f32,
    /// How much light it stops, for each metre, where it is thickest.
    pub thick: f32,
}

/// So many falls at once have spray: those that look largest.
pub(crate) const SPRAYS: usize = 4;

/// One waterfall as it is handed over: the corners, three for every face, and
/// its spray.
#[derive(Clone, Debug, Default)]
pub struct Fall {
    pub center: DVec3,
    pub sheet: Vec<FallCorner>,
    pub spray: Spray,
}

struct Kept {
    name: u64,
    center: DVec3,
    corners: wgpu::Buffer,
    many: u32,
    spray: Spray,
}

#[derive(Default)]
pub(crate) struct Falls {
    kept: Vec<Kept>,
    places: Option<wgpu::Buffer>,
}

impl Falls {
    pub fn add(&mut self, gpu: &Gpu, name: u64, fall: &Fall) {
        self.remove(name);
        if fall.sheet.is_empty() {
            return;
        }
        self.kept.push(Kept {
            name,
            center: fall.center,
            corners: gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("falling water"),
                    contents: bytemuck::cast_slice(&fall.sheet),
                    usage: wgpu::BufferUsages::VERTEX,
                }),
            many: fall.sheet.len() as u32,
            spray: fall.spray,
        });
    }

    pub fn remove(&mut self, name: u64) {
        self.kept.retain(|k| k.name != name);
    }

    /// The spray of those falls that look largest from an eye: see `sprays`
    /// of the planet's numbers.
    pub fn sprays(&self, eye: WorldPos) -> [Vec4; 5 * SPRAYS] {
        let mut out = [Vec4::ZERO; 5 * SPRAYS];
        let mut all: Vec<(f32, &Kept)> = (self.kept.iter())
            .map(|k| {
                let far = k.center.distance(eye.0) as f32;
                (k.spray.tall / far.max(k.spray.tall), k)
            })
            .filter(|(size, _)| *size > 0.004)
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (own, (_, k)) in out.chunks_mut(5).zip(all) {
            let from = (k.center - eye.0).as_vec3();
            let more = [k.spray.wide, k.spray.tall, k.spray.thick, 0.0];
            for (to, (at, more)) in own.iter_mut().zip(k.spray.line.iter().zip(more)) {
                *to = (*at + from).extend(more);
            }
            own[4] = k.spray.away.extend(0.0);
        }
        out
    }

    /// Tells the card where they are from this picture's eye.
    pub fn prepare(&mut self, gpu: &Gpu, eye: WorldPos) {
        if self.kept.is_empty() {
            return;
        }
        let places: Vec<[f32; 4]> = (self.kept.iter())
            .map(|k| (k.center - eye.0).as_vec3().extend(0.0).to_array())
            .collect();
        let bytes: &[u8] = bytemuck::cast_slice(&places);
        let size = bytes.len() as u64;
        if self.places.as_ref().is_none_or(|b| b.size() < size) {
            self.places = Some(gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("places of falls"),
                size: size.next_power_of_two(),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if let Some(buffer) = &self.places {
            gpu.queue.write_buffer(buffer, 0, bytes);
        }
    }

    pub fn any(&self) -> bool {
        !self.kept.is_empty()
    }

    /// Draws the sheets; pipeline and groups are bound already.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Some(places) = &self.places else { return };
        pass.set_vertex_buffer(1, places.slice(..));
        for (k, fall) in self.kept.iter().enumerate() {
            pass.set_vertex_buffer(0, fall.corners.slice(..));
            pass.draw(0..fall.many, k as u32..k as u32 + 1);
        }
    }
}
