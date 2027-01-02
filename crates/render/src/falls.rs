//! Falling water: sheets of it that hang free before the rock, the pieces
//! that the air tears out of them, and the spray where they strike
//! (`mist.wgsl`). How the water flies is the world generator's to say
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

/// A piece of torn water: a scrap, a rope, a lump or a drop out of the kit,
/// which goes down its strand again and again. Where it is at a moment is
/// told by the moment alone: nothing is stepped and nothing remembered.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Piece {
    /// Four points that bend its way from the edge to the pool, in metres
    /// from where the spray's line begins; and with them: seconds that the
    /// way takes, which share of it the piece has behind it at the moment
    /// nought, metres that it goes beside the strand, metres that it is wide.
    pub way: [[f32; 4]; 4],
    /// Along the edge, a length of 1; and how white the water is half-way
    /// (2 for what is thrown up at the foot: white all its way).
    pub edge: [f32; 4],
    /// How white at the end, how much water, a number of its own from 0 to 1.
    /// (The last is filled in here: which of the sprays its fall has.)
    pub look: [f32; 4],
}

pub(crate) const KIT: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
pub(crate) const PIECES: [wgpu::VertexAttribute; 6] = wgpu::vertex_attr_array![
    1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4
];

/// The shapes that torn water has, cut by rule: corners in a box of one
/// metre, x across, y the way it flies, z its thickness; three to a face.
/// And where each shape begins among them.
fn kit() -> (Vec<[f32; 3]>, Vec<u32>) {
    // (A number from 0 to 1 for each count.)
    let unit = |n: u32| {
        let mut h = n.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        (h & 0xFFFF) as f32 / 65535.0
    };
    let mut corners = Vec::new();
    let mut begins = vec![0];
    // Scraps of the sheet: three by three places, ragged at the rim, bent.
    for (own, long, wide) in [(1u32, 1.0f32, 1.0f32), (2, 1.7, 0.7), (3, 0.8, 1.3)] {
        let at = |i: u32, j: u32| {
            let n = own * 97 + i * 7 + j * 3;
            let rim = if i == 1 && j == 1 { 0.0 } else { 0.22 };
            [
                wide * ((i as f32 - 1.0) * 0.5 + rim * (unit(n) - 0.5)),
                long * ((j as f32 - 1.0) * 0.5 + rim * (unit(n + 1) - 0.5)),
                0.30 * (unit(n + 2) - 0.5),
            ]
        };
        for i in 0..2 {
            for j in 0..2 {
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
                corners.extend([a, b, c, c, b, d]);
            }
        }
        begins.push(corners.len() as u32);
    }
    // Ropes: three-sided, thick in the middle, a point at each end.
    for (own, long, thick) in [(4u32, 2.2f32, 0.20f32), (5, 3.0, 0.12)] {
        let ring = |k: u32, side: u32| {
            let share = k as f32 / 4.0;
            let r = thick * (1.0 - (2.0 * share - 1.0).powi(2)).max(0.0).sqrt();
            let turn = (side as f32 + 0.4 * unit(own * 31 + k)) * 2.094;
            let bend = 0.12 * (unit(own * 53 + k) - 0.5);
            [r * turn.cos() + bend, long * (share - 0.5), r * turn.sin()]
        };
        for k in 0..4 {
            for side in 0..3 {
                let next = (side + 1) % 3;
                let (a, b) = (ring(k, side), ring(k, next));
                let (c, d) = (ring(k + 1, side), ring(k + 1, next));
                corners.extend([a, b, c, c, b, d]);
            }
        }
        begins.push(corners.len() as u32);
    }
    // Lumps and drops: eight faces, no two alike.
    for (own, long, wide) in [(6u32, 0.55f32, 0.45f32), (7, 0.45, 0.16)] {
        let tip = |axis: usize, sign: f32| {
            let mut p = [0.0f32; 3];
            let reach = [wide, long, wide][axis] * (0.75 + 0.5 * unit(own * 11 + axis as u32));
            p[axis] = sign * reach;
            p
        };
        for (x, y, z) in [
            (1.0, 1.0, 1.0),
            (1.0, 1.0, -1.0),
            (1.0, -1.0, 1.0),
            (1.0, -1.0, -1.0),
        ] {
            for mirrored in [1.0, -1.0f32] {
                corners.extend([tip(0, x * mirrored), tip(1, y), tip(2, z)]);
            }
        }
        begins.push(corners.len() as u32);
    }
    (corners, begins)
}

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
    /// 0 if it is water (spray, steam), 1 if it is smoke: the thin smoke of
    /// what smoulders, which is bluish where water is white.
    pub smoke: f32,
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
    pub pieces: Vec<Piece>,
}

struct Kept {
    name: u64,
    center: DVec3,
    corners: wgpu::Buffer,
    many: u32,
    spray: Spray,
    /// Its pieces, as they are on the card; and which spray is written in
    /// them.
    pieces: Vec<Piece>,
    torn: Option<wgpu::Buffer>,
    spray_of: Option<usize>,
}

#[derive(Default)]
pub(crate) struct Falls {
    kept: Vec<Kept>,
    places: Option<wgpu::Buffer>,
    /// The kit of shapes, and where each begins.
    kit: Option<(wgpu::Buffer, Vec<u32>)>,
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
            pieces: {
                // (Mixed, so that no shape has a part of the fall to itself.)
                let mut pieces = fall.pieces.clone();
                pieces.sort_by(|a, b| a.look[2].total_cmp(&b.look[2]));
                pieces
            },
            torn: (!fall.pieces.is_empty()).then(|| {
                gpu.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("torn water"),
                    size: (fall.pieces.len() * size_of::<Piece>()) as u64,
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            }),
            spray_of: None,
        });
        if self.kit.is_none() {
            let (corners, begins) = kit();
            let buffer = gpu
                .device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some("kit of torn water"),
                    contents: bytemuck::cast_slice(&corners),
                    usage: wgpu::BufferUsages::VERTEX,
                });
            self.kit = Some((buffer, begins));
        }
    }

    pub fn remove(&mut self, name: u64) {
        self.kept.retain(|k| k.name != name);
    }

    /// The spray of those falls that look largest from an eye: see `sprays`
    /// of the planet's numbers.
    /// Which falls look largest from an eye, the largest first.
    fn largest(&self, eye: WorldPos) -> Vec<usize> {
        let mut all: Vec<(f32, usize)> = (self.kept.iter().enumerate())
            .map(|(n, k)| {
                let far = k.center.distance(eye.0) as f32;
                (k.spray.tall / far.max(k.spray.tall), n)
            })
            .filter(|(size, _)| *size > 0.004)
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all.iter().take(SPRAYS).map(|a| a.1).collect()
    }

    /// `more`: other bodies of mist of the same make, each with its middle,
    /// which take the places that the falls leave free: steam over a fire
    /// that it rains on.
    pub fn sprays(&self, eye: WorldPos, more: &[(WorldPos, Spray)]) -> [Vec4; 5 * SPRAYS] {
        let mut out = [Vec4::ZERO; 5 * SPRAYS];
        let all = self.largest(eye);
        for (own, (middle, spray)) in out.chunks_mut(5).skip(all.len()).zip(more) {
            let from = (middle.0 - eye.0).as_vec3();
            let more = [spray.wide, spray.tall, spray.thick, 0.0];
            for (to, (at, more)) in own.iter_mut().zip(spray.line.iter().zip(more)) {
                *to = (*at + from).extend(more);
            }
            own[4] = spray.away.extend(spray.smoke);
        }
        for (own, k) in out.chunks_mut(5).zip(all.iter().map(|&n| &self.kept[n])) {
            let from = (k.center - eye.0).as_vec3();
            let more = [k.spray.wide, k.spray.tall, k.spray.thick, 0.0];
            for (to, (at, more)) in own.iter_mut().zip(k.spray.line.iter().zip(more)) {
                *to = (*at + from).extend(more);
            }
            own[4] = k.spray.away.extend(k.spray.smoke);
        }
        out
    }

    /// Tells the card where they are from this picture's eye.
    pub fn prepare(&mut self, gpu: &Gpu, eye: WorldPos) {
        if self.kept.is_empty() {
            return;
        }
        // The pieces of a fall are told which spray is theirs: by its line
        // they know where they are. (Only when that changes.)
        let largest = self.largest(eye);
        for (n, k) in self.kept.iter_mut().enumerate() {
            let now = largest.iter().position(|&l| l == n);
            let Some(torn) = k.torn.as_ref().filter(|_| now != k.spray_of) else {
                continue;
            };
            k.spray_of = now;
            if let Some(now) = now {
                for piece in &mut k.pieces {
                    piece.look[3] = now as f32;
                }
                gpu.queue
                    .write_buffer(torn, 0, bytemuck::cast_slice(&k.pieces));
            }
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

    /// Draws the pieces of those falls that have spray; pipeline and groups
    /// are bound already.
    pub fn draw_pieces(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Some((kit, begins)) = &self.kit else {
            return;
        };
        pass.set_vertex_buffer(0, kit.slice(..));
        for fall in &self.kept {
            let (Some(torn), Some(_)) = (&fall.torn, fall.spray_of) else {
                continue;
            };
            pass.set_vertex_buffer(1, torn.slice(..));
            // Which shape a piece has is told by its own number: they lie
            // in its order, so each shape has a stretch of them.
            let shapes = begins.len() - 1;
            let upto = |shape: usize| {
                let bound = shape as f32 / shapes as f32;
                fall.pieces.partition_point(|piece| piece.look[2] < bound) as u32
            };
            for shape in 0..shapes {
                let last = if shape + 1 == shapes {
                    fall.pieces.len() as u32
                } else {
                    upto(shape + 1)
                };
                pass.draw(begins[shape]..begins[shape + 1], upto(shape)..last);
            }
        }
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
