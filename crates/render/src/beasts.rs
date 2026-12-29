//! Draws beasts: their skins, and their corners where the program has put
//! them this moment. What they are and do is not known here.
//!
//! All corners of all bodies go to the card in one buffer that is kept from
//! picture to picture and grows when it has to.

use crate::target::{Drawn, pipeline};
use crate::{Gpu, View};
use bytemuck::{Pod, Zeroable};
use glam::{DVec3, Quat, Vec3};
use tc_coords::WorldPos;
use wgpu::util::DeviceExt;

/// One kind of body.
#[derive(Clone)]
pub struct Kind {
    /// Its skin, `SIDE` dots each way, as red, green, blue and one more.
    pub skin: Vec<u8>,
    /// Of every corner of every face: where on the skin, from 0 to 65535, and
    /// how much light it gives, where along the body, how much goes through.
    pub on: Vec<([u16; 2], [f32; 3])>,
    /// For one that is drawn many times: its corners. Else empty, and they
    /// are told anew for each picture.
    pub still: Vec<[f32; 3]>,
}

pub const SIDE: u32 = 512;

/// One body, or one member of a colony, in this picture.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    /// From the place all are counted from.
    pub at: Vec3,
    pub turn: Quat,
    pub size: f32,
    /// The colour it hides in, and how much.
    pub cloak: [f32; 4],
    pub light: [f32; 4],
    pub own: f32,
    pub lure: f32,
}

#[derive(Default)]
pub struct Herd {
    pub from: DVec3,
    /// Which kind, where its corners are, and how it lies.
    pub bodies: Vec<(usize, Vec<[f32; 3]>, Placed)>,
    /// Which kind, and where all its members are.
    pub many: Vec<(usize, Vec<Placed>)>,
    /// What has no skin but a colour of its own at every face: its corners, each a
    /// place, a colour, and how much light it gives; and how it lies.
    pub dyed: Vec<(std::sync::Arc<Vec<[f32; 7]>>, Placed)>,
    pub seconds: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct One {
    at: [f32; 4],
    turn: [f32; 4],
    cloak: [f32; 4],
    light: [f32; 4],
    more: [f32; 4],
}

pub(crate) struct Beasts {
    kinds: Vec<(wgpu::Buffer, Option<wgpu::Buffer>, u32)>,
    skins: wgpu::TextureView,
    look: wgpu::Sampler,
    pipe: Option<wgpu::RenderPipeline>,
    /// The way of drawing their shadows.
    shade: Option<wgpu::RenderPipeline>,
    bind: Option<wgpu::BindGroup>,
    pub herd: Herd,
    /// What is drawn in this picture: kind, at which byte its corners begin
    /// (none for one that is drawn many times), how many of them, and from
    /// which to which of the placed.
    drawn: Vec<(usize, Option<u64>, u32, std::ops::Range<u32>)>,
    /// The same for what is dyed: at which byte its corners begin, at which byte
    /// where they lie on the dyes, how many, and which of the placed it is.
    dyed: Vec<(u64, u64, u32, u32)>,
    dyes: Option<wgpu::Buffer>,
    corners: Option<wgpu::Buffer>,
    placed: Option<wgpu::Buffer>,
}

/// Dyes for what has no skin: 32 reds, 32 greens and 16 blues, each on a square of
/// its own of a picture as large as a skin, by the root of their brightness.
fn dyes() -> impl Iterator<Item = u8> {
    const SQUARE: u32 = SIDE / 128;
    (0..SIDE * SIDE).flat_map(|n| {
        let (x, y) = (n % SIDE / SQUARE, n / SIDE / SQUARE);
        let which = y * 128 + x;
        let (r, g, b) = (which >> 9, which >> 4 & 31, which & 15);
        [r * 255 / 31, g * 255 / 31, b * 255 / 15, 255].map(|v| v as u8)
    })
}

/// Where a colour lies among the dyes. (`fs_beast` takes the square of what it
/// reads, and 0.85 of that.)
fn dye(c: [f32; 3]) -> [u16; 2] {
    let step = |v: f32, most: f32| ((v / 0.85).clamp(0.0, 1.0).sqrt() * most).round() as u32;
    let which = step(c[0], 31.0) << 9 | step(c[1], 31.0) << 4 | step(c[2], 15.0);
    [which % 128, which / 128].map(|k| ((k * 2 + 1) * 65_535 / 256) as u16)
}

/// Puts that into a buffer, a larger one if it does not fit.
fn fill(gpu: &Gpu, buffer: &mut Option<wgpu::Buffer>, label: &str, bytes: &[u8]) {
    let size = bytes.len() as u64;
    if buffer.as_ref().is_none_or(|b| b.size() < size) {
        *buffer = Some(gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (size + size / 2).next_multiple_of(256),
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        }));
    }
    if let Some(b) = buffer {
        gpu.queue.write_buffer(b, 0, bytes);
    }
}

impl Beasts {
    /// With the ways of drawing of those `before`, if there were any.
    /// Nobody yet: for the ways of drawing, which are made beforehand.
    pub fn none(gpu: &Gpu) -> Self {
        let blank = Kind {
            skin: vec![0; (SIDE * SIDE * 4) as usize],
            on: Vec::new(),
            still: Vec::new(),
        };
        Self::new(gpu, &[blank], None)
    }

    pub fn new(gpu: &Gpu, kinds: &[Kind], before: Option<Self>) -> Self {
        let (pipe, shade) = before.map_or((None, None), |b| (b.pipe, b.shade));
        let texture = gpu.device.create_texture_with_data(
            &gpu.queue,
            &wgpu::TextureDescriptor {
                label: Some("skins of beasts"),
                size: wgpu::Extent3d {
                    width: SIDE,
                    height: SIDE,
                    // (And the dyes, last.)
                    depth_or_array_layers: kinds.len() as u32 + 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &kinds
                .iter()
                .flat_map(|k| k.skin.iter().copied())
                .chain(dyes())
                .collect::<Vec<u8>>(),
        );
        let buffer = |label, contents: &[u8]| {
            gpu.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents,
                    usage: wgpu::BufferUsages::VERTEX,
                })
        };
        let kinds = kinds
            .iter()
            .map(|k| {
                let mut on = Vec::with_capacity(k.on.len() * 16);
                for (place, glows) in &k.on {
                    on.extend_from_slice(bytemuck::cast_slice(place));
                    on.extend_from_slice(bytemuck::cast_slice(glows));
                }
                let still = (!k.still.is_empty())
                    .then(|| buffer("a member", bytemuck::cast_slice(&k.still)));
                (buffer("a beast's skin", &on), still, k.on.len() as u32)
            })
            .collect();
        Self {
            kinds,
            skins: texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            }),
            look: gpu
                .device
                .create_sampler(&wgpu::SamplerDescriptor::default()),
            pipe,
            shade,
            bind: None,
            herd: Herd::default(),
            drawn: Vec::new(),
            dyed: Vec::new(),
            dyes: None,
            corners: None,
            placed: None,
        }
    }

    /// The way of drawing them, made from the planet's own drawing code.
    pub fn set_pipe(
        &mut self,
        gpu: &Gpu,
        layout: &wgpu::PipelineLayout,
        module: &wgpu::ShaderModule,
    ) {
        const PLACE: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
        const SKIN: [wgpu::VertexAttribute; 2] =
            wgpu::vertex_attr_array![1 => Unorm16x2, 2 => Float32x3];
        const LIES: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4];
        let row = |array_stride, step_mode, attributes| {
            Some(wgpu::VertexBufferLayout {
                array_stride,
                step_mode,
                attributes,
            })
        };
        let rows = [
            row(12, wgpu::VertexStepMode::Vertex, &PLACE[..]),
            row(16, wgpu::VertexStepMode::Vertex, &SKIN[..]),
            row(
                size_of::<One>() as u64,
                wgpu::VertexStepMode::Instance,
                &LIES[..],
            ),
        ];
        self.pipe = Some(pipeline(
            gpu,
            crate::develop::LIGHT,
            layout,
            module,
            ("vs_beast", "fs_beast"),
            &rows,
            Drawn::BothSides,
        ));
    }

    pub fn lacks_pipes(&self) -> bool {
        self.pipe.is_none() || self.shade.is_none()
    }

    /// The drawing code has changed: they are to be made anew.
    pub fn forget_pipes(&mut self) {
        (self.pipe, self.shade) = (None, None);
    }

    /// Lays their skins ready.
    pub fn bind(
        &mut self,
        gpu: &Gpu,
        group: &wgpu::BindGroupLayout,
        places: &wgpu::Buffer,
        leaves: (&wgpu::TextureView, &wgpu::Sampler),
    ) {
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        self.bind = Some(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("beasts"),
            layout: group,
            entries: &[
                entry(
                    0,
                    wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: places,
                        offset: 0,
                        size: wgpu::BufferSize::new(16),
                    }),
                ),
                entry(1, wgpu::BindingResource::TextureView(leaves.0)),
                entry(2, wgpu::BindingResource::Sampler(leaves.1)),
                entry(6, wgpu::BindingResource::TextureView(&self.skins)),
                entry(7, wgpu::BindingResource::Sampler(&self.look)),
            ],
        }));
    }

    pub fn prepare(&mut self, gpu: &Gpu, view: &View) {
        self.drawn.clear();
        self.dyed.clear();
        let from = WorldPos(self.herd.from).relative_to(view.pos).0;
        let seconds = self.herd.seconds;
        let one = |kind: usize, p: &Placed| One {
            at: (from + p.at).extend(p.size).to_array(),
            turn: p.turn.to_array(),
            cloak: p.cloak,
            light: p.light,
            more: [kind as f32, p.own, p.lure, seconds],
        };
        let mut placed: Vec<One> = Vec::new();
        let mut told: Vec<u8> = Vec::new();
        for (kind, corners, p) in &self.herd.bodies {
            let first = placed.len() as u32;
            placed.push(one(*kind, p));
            let begins = told.len() as u64;
            told.extend_from_slice(bytemuck::cast_slice(corners));
            let count = self.kinds[*kind].2;
            self.drawn
                .push((*kind, Some(begins), count, first..first + 1));
        }
        for (kind, all) in &self.herd.many {
            let first = placed.len() as u32;
            placed.extend(all.iter().map(|p| one(*kind, p)));
            let last = placed.len() as u32;
            self.drawn
                .push((*kind, None, self.kinds[*kind].2, first..last));
        }
        let mut dyes: Vec<u8> = Vec::new();
        for (corners, p) in &self.herd.dyed {
            let which = placed.len() as u32;
            placed.push(one(self.kinds.len(), p));
            self.dyed.push((
                told.len() as u64,
                dyes.len() as u64,
                corners.len() as u32,
                which,
            ));
            for c in corners.iter() {
                told.extend_from_slice(bytemuck::cast_slice(&c[..3]));
                dyes.extend_from_slice(bytemuck::cast_slice(&dye([c[3], c[4], c[5]])));
                dyes.extend_from_slice(bytemuck::cast_slice(&[c[6], 0.0, 0.0]));
            }
        }
        if !dyes.is_empty() {
            fill(gpu, &mut self.dyes, "dyes", &dyes);
        }
        if !told.is_empty() {
            fill(gpu, &mut self.corners, "beasts", &told);
        }
        if !placed.is_empty() {
            fill(
                gpu,
                &mut self.placed,
                "where beasts are",
                bytemuck::cast_slice(&placed),
            );
        }
    }

    /// How many corners are drawn.
    pub fn count(&self) -> u32 {
        (self.drawn.iter())
            .map(|(_, _, corners, which)| corners * which.len() as u32)
            .chain(self.dyed.iter().map(|d| d.2))
            .sum()
    }

    fn nobody(&self) -> bool {
        self.drawn.is_empty() && self.dyed.is_empty()
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass) {
        let (Some(pipe), Some(bind), false) = (&self.pipe, &self.bind, self.nobody()) else {
            return;
        };
        pass.set_pipeline(pipe);
        pass.set_bind_group(2, bind, &[0]);
        self.each(pass, true);
    }

    /// And their shadows, on a map of what stands.
    pub fn draw_shade(&self, pass: &mut wgpu::RenderPass) {
        if let (Some(shade), false) = (&self.shade, self.nobody()) {
            pass.set_pipeline(shade);
            self.each(pass, false);
        }
    }

    fn each(&self, pass: &mut wgpu::RenderPass, dressed: bool) {
        let Some(placed) = &self.placed else { return };
        pass.set_vertex_buffer(2, placed.slice(..));
        for (kind, begins, count, which) in &self.drawn {
            let (on, still, _) = &self.kinds[*kind];
            let corners = match (begins, &self.corners, still) {
                (Some(at), Some(all), _) => all.slice(*at..*at + u64::from(*count) * 12),
                (None, _, Some(still)) => still.slice(..),
                _ => continue,
            };
            pass.set_vertex_buffer(0, corners);
            if dressed {
                pass.set_vertex_buffer(1, on.slice(..));
            }
            pass.draw(0..*count, which.clone());
        }
        let (Some(corners), Some(dyes)) = (&self.corners, &self.dyes) else {
            return;
        };
        for (at, on, count, which) in &self.dyed {
            let long = u64::from(*count);
            pass.set_vertex_buffer(0, corners.slice(*at..*at + long * 12));
            if dressed {
                pass.set_vertex_buffer(1, dyes.slice(*on..*on + long * 16));
            }
            pass.draw(0..*count, *which..*which + 1);
        }
    }

    /// The way of drawing their shadows: `layout` is that of what is loose.
    pub fn set_shade(
        &mut self,
        gpu: &Gpu,
        layout: &wgpu::PipelineLayout,
        module: &wgpu::ShaderModule,
    ) {
        let rows = [
            Some(wgpu::VertexBufferLayout {
                array_stride: 12,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x3],
            }),
            None,
            Some(wgpu::VertexBufferLayout {
                array_stride: size_of::<One>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![3 => Float32x4, 4 => Float32x4],
            }),
        ];
        let pipe = gpu
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("shadows of beasts"),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module,
                    entry_point: Some("vs_beast_shade"),
                    compilation_options: Default::default(),
                    buffers: &rows,
                },
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: crate::shade::PLANT_DEPTH_FORMAT,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: None,
                multiview_mask: None,
                cache: None,
            });
        self.shade = Some(pipe);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever its colour, a thing gets a dye that is close to it.
    #[test]
    fn a_dye_is_the_colour_it_was_asked_for() {
        let all: Vec<u8> = dyes().collect();
        assert_eq!(all.len(), (SIDE * SIDE * 4) as usize);
        for c in [
            [0.3f32, 0.112, 0.022],
            [0.06, 0.034, 0.018],
            [0.02, 0.5, 0.8],
            [0.0; 3],
        ] {
            let [x, y] = dye(c).map(|v| (f32::from(v) / 65_535.0 * SIDE as f32) as usize);
            for k in 0..3 {
                let v = f32::from(all[4 * (y * SIDE as usize + x) + k]) / 255.0;
                let off = (v * v * 0.85).sqrt() - c[k].sqrt();
                assert!(off.abs() < 0.04, "{c:?}: {off} in {k}");
            }
        }
    }
}
