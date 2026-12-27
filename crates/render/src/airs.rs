//! The moving air round the eye, for the card: see `tc_worldgen::airs`.

use crate::Gpu;
use crate::target::UniformBlock;
use glam::{DVec3, Vec4};

/// A box of moving air as it is handed over: the wind in each cell against
/// the weather's as one.
pub struct AirsData<'a> {
    /// From the planet's centre to its lowest corner, and its ways.
    pub corner: DVec3,
    pub ways: [DVec3; 3],
    /// Cells along each way, and metres to a cell.
    pub size: [usize; 3],
    pub cell: f64,
    pub flow: &'a [[f32; 3]],
}

/// It on the card, in the group that everything drawn has with it: so
/// whatever is drawn stands in it.
pub(crate) struct AirsBox {
    texture: wgpu::Texture,
    place: Option<(DVec3, [DVec3; 3], [f64; 3])>,
}

impl AirsBox {
    /// Makes room for it, and widens the globals' group to hold it.
    pub fn new(gpu: &Gpu, globals: &mut UniformBlock, size: [u32; 3]) -> Self {
        let device = &gpu.device;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("moving air"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: size[2],
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("moving air"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let both = wgpu::ShaderStages::VERTEX_FRAGMENT;
        globals.bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals and moving air"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: both,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: both,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D3,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: both,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        globals.bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals and moving air"),
            layout: &globals.bind_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: globals.buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(
                        &texture.create_view(&Default::default()),
                    ),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        Self {
            texture,
            place: None,
        }
    }

    /// Hands over another box, or says that there is none.
    pub fn set(&mut self, gpu: &Gpu, airs: Option<&AirsData>) {
        self.place = airs.map(|a| (a.corner, a.ways, a.size.map(|n| n as f64 * a.cell)));
        let Some(airs) = airs else { return };
        let bytes: Vec<u16> = airs
            .flow
            .iter()
            .flat_map(|f| [f[0], f[1], f[2], 0.0])
            .map(|v| half::f16::from_f32(v).to_bits())
            .collect();
        gpu.queue.write_texture(
            self.texture.as_image_copy(),
            bytemuck::cast_slice(&bytes),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(8 * airs.size[0] as u32),
                rows_per_image: Some(airs.size[1] as u32),
            },
            self.texture.size(),
        );
    }

    /// Its three ways, each with its length, and its corner from the eye;
    /// the last number is 1 if there is a box.
    pub fn told(&self, eye: DVec3) -> [Vec4; 4] {
        let Some((corner, ways, long)) = &self.place else {
            return [Vec4::ZERO; 4];
        };
        let way = |d: usize| ways[d].as_vec3().extend(long[d] as f32);
        [
            way(0),
            way(1),
            way(2),
            (*corner - eye).as_vec3().extend(1.0),
        ]
    }
}
