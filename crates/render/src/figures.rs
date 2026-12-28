//! Creatures, people, and the hands of the one who looks: bodies that move,
//! told anew for every picture, each with a painted skin.

use crate::Gpu;
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

/// A corner of a figure, from the eye along the world's axes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct FigureCorner {
    pub rel: [f32; 3],
    pub normal: [f32; 3],
    /// On its skin, in dots.
    pub on: [f32; 2],
    /// 1 for one's own hands, which are drawn before all else.
    pub near: f32,
}

/// One body, three corners for every face.
#[derive(Clone, Debug, Default)]
pub struct Figure {
    /// Which of the skins that were handed over it wears.
    pub skin: usize,
    pub corners: Vec<FigureCorner>,
}

pub(crate) struct Figures {
    pub layout: wgpu::BindGroupLayout,
    skins: Vec<Option<wgpu::BindGroup>>,
    corners: Option<wgpu::Buffer>,
    /// Which skin, and which corners.
    runs: Vec<(usize, std::ops::Range<u32>)>,
}

pub(crate) const CORNERS: [wgpu::VertexAttribute; 4] =
    wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2, 3 => Float32];

impl Figures {
    pub fn new(gpu: &Gpu) -> Self {
        let layout = gpu
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("skin of a figure"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 8,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                }],
            });
        Self {
            layout,
            skins: Vec::new(),
            corners: None,
            runs: Vec::new(),
        }
    }

    /// A painted skin of `side` by `side` dots, as light from 0 to 1.
    pub fn set_skin(&mut self, gpu: &Gpu, slot: usize, side: u32, dots: &[[f32; 3]]) {
        // Skins are dark: in eight bits they are kept as the eye tells them
        // apart.
        let bytes: Vec<u8> = dots
            .iter()
            .flat_map(|d| {
                let v = d.map(|v| {
                    let v = v.clamp(0.0, 1.0);
                    let v = if v < 0.003_130_8 {
                        v * 12.92
                    } else {
                        1.055 * v.powf(1.0 / 2.4) - 0.055
                    };
                    (v * 255.0 + 0.5) as u8
                });
                [v[0], v[1], v[2], 255]
            })
            .collect();
        let texture = gpu.device.create_texture_with_data(
            &gpu.queue,
            &wgpu::TextureDescriptor {
                label: Some("skin of a figure"),
                size: wgpu::Extent3d {
                    width: side,
                    height: side,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            &bytes,
        );
        let bind = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("skin of a figure"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 8,
                resource: wgpu::BindingResource::TextureView(
                    &texture.create_view(&Default::default()),
                ),
            }],
        });
        if self.skins.len() <= slot {
            self.skins.resize_with(slot + 1, || None);
        }
        self.skins[slot] = Some(bind);
    }

    pub fn has_skin(&self, slot: usize) -> bool {
        self.skins.get(slot).is_some_and(Option::is_some)
    }

    /// Hands this picture's bodies to the card.
    pub fn prepare(&mut self, gpu: &Gpu, figures: &[Figure]) {
        self.runs.clear();
        let mut all: Vec<FigureCorner> = Vec::new();
        for f in figures {
            if self.skins.get(f.skin).is_none_or(Option::is_none) || f.corners.is_empty() {
                continue;
            }
            let start = all.len() as u32;
            all.extend(&f.corners);
            self.runs.push((f.skin, start..all.len() as u32));
        }
        if all.is_empty() {
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(&all);
        let size = bytes.len() as u64;
        if self.corners.as_ref().is_none_or(|b| b.size() < size) {
            self.corners = Some(gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("corners of figures"),
                size: size.next_power_of_two(),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let buffer = self.corners.as_ref().expect("made above");
        gpu.queue.write_buffer(buffer, 0, bytes);
    }

    pub fn any(&self) -> bool {
        !self.runs.is_empty()
    }

    /// Draws them; the pipeline and the other groups are bound already.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Some(buffer) = &self.corners else { return };
        pass.set_vertex_buffer(0, buffer.slice(..));
        for (skin, run) in &self.runs {
            if let Some(Some(bind)) = self.skins.get(*skin) {
                pass.set_bind_group(2, bind, &[]);
                pass.draw(run.clone(), 0..1);
            }
        }
    }
}
