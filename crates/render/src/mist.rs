//! Mist on the ground, shafts of light, and darkness in corners: worked out
//! in a picture of half the size and laid over the scene. See `mist.wgsl`.

use crate::Gpu;
use crate::develop::LIGHT;

const CORNERS: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

struct Pictures {
    size: (u32, u32),
    scene: wgpu::TextureView,
    /// Mist and corners as they are worked out, and then smoothed.
    drawn: [wgpu::TextureView; 2],
    smooth: [wgpu::TextureView; 2],
    reads: [wgpu::BindGroup; 3],
}

pub(crate) struct Mist {
    alone: wgpu::BindGroupLayout,
    all: wgpu::BindGroupLayout,
    draw: wgpu::RenderPipeline,
    smooth: wgpu::RenderPipeline,
    whole: wgpu::RenderPipeline,
    pictures: Option<Pictures>,
}

impl Mist {
    /// `layout` makes a pipeline's layout from its third group, `module` is
    /// the planet's shader.
    pub fn new(
        gpu: &Gpu,
        module: &wgpu::ShaderModule,
        layout: impl Fn(&wgpu::BindGroupLayout) -> wgpu::PipelineLayout,
    ) -> Self {
        let device = &gpu.device;
        let picture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let group = |entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("mist"),
                entries,
            })
        };
        let alone = group(&[picture(3)]);
        let all = group(&[picture(3), picture(4), picture(5)]);
        let make = |entry, group: &wgpu::BindGroupLayout, formats: &[wgpu::TextureFormat]| {
            let targets: Vec<_> = formats.iter().map(|f| Some((*f).into())).collect();
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(entry),
                layout: Some(&layout(group)),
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
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            draw: make("fs_mist", &alone, &[LIGHT, CORNERS]),
            smooth: make("fs_smooth", &all, &[LIGHT, CORNERS]),
            whole: make("fs_whole", &all, &[LIGHT]),
            alone,
            all,
            pictures: None,
        }
    }

    /// The picture to draw the scene into, with distances in its alpha.
    pub fn prepare(&mut self, gpu: &Gpu, size: (u32, u32)) -> &wgpu::TextureView {
        if self.pictures.as_ref().is_none_or(|p| p.size != size) {
            let make = |size: (u32, u32), format| {
                gpu.device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: Some("mist"),
                        size: wgpu::Extent3d {
                            width: size.0.max(1),
                            height: size.1.max(1),
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                            | wgpu::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                    })
                    .create_view(&Default::default())
            };
            let half = (size.0.div_ceil(2), size.1.div_ceil(2));
            let scene = make(size, LIGHT);
            let drawn = [make(half, LIGHT), make(half, CORNERS)];
            let smooth = [make(half, LIGHT), make(half, CORNERS)];
            let bind = |layout, views: &[&wgpu::TextureView]| {
                let entries: Vec<_> = (3u32..)
                    .zip(views)
                    .map(|(binding, view)| wgpu::BindGroupEntry {
                        binding,
                        resource: wgpu::BindingResource::TextureView(view),
                    })
                    .collect();
                gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("mist"),
                    layout,
                    entries: &entries,
                })
            };
            let reads = [
                bind(&self.alone, &[&scene]),
                bind(&self.all, &[&scene, &drawn[0], &drawn[1]]),
                bind(&self.all, &[&scene, &smooth[0], &smooth[1]]),
            ];
            self.pictures = Some(Pictures {
                size,
                scene,
                drawn,
                smooth,
                reads,
            });
        }
        &self.pictures.as_ref().expect("made above").scene
    }

    /// Lays mist and corners over the scene, into `target`. `groups` are the
    /// planet's numbers, the weather, and the shade.
    pub fn run(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        groups: [&wgpu::BindGroup; 3],
    ) {
        let Some(p) = &self.pictures else { return };
        let steps: [(_, _, Vec<&wgpu::TextureView>); 3] = [
            (&self.draw, &p.reads[0], p.drawn.iter().collect()),
            (&self.smooth, &p.reads[1], p.smooth.iter().collect()),
            (&self.whole, &p.reads[2], vec![target]),
        ];
        for (pipeline, reads, views) in steps {
            let targets: Vec<_> = views
                .into_iter()
                .map(|view| {
                    Some(wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })
                })
                .collect();
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("mist"),
                color_attachments: &targets,
                ..Default::default()
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, groups[0], &[]);
            pass.set_bind_group(1, groups[1], &[]);
            pass.set_bind_group(2, reads, &[]);
            pass.set_bind_group(3, groups[2], &[]);
            pass.draw(0..3, 0..1);
        }
    }
}
