//! Finding and opening the graphics card.

use wgpu::{Backend, Backends};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BackendChoice {
    Auto,
    Dx12,
    Vulkan,
}

impl BackendChoice {
    /// Backends to try, best first.
    fn attempts(self) -> Vec<Backends> {
        let order = match self {
            BackendChoice::Vulkan => [Backends::VULKAN, Backends::DX12],
            _ => [Backends::DX12, Backends::VULKAN],
        };
        let compiled = wgpu::Instance::enabled_backend_features();
        order
            .into_iter()
            .filter(|b| compiled.contains(*b))
            .collect()
    }
}

#[derive(Clone)]
pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub info: wgpu::AdapterInfo,
    pub has_timestamps: bool,
}

impl Gpu {
    /// Opens the graphics card, and a drawing surface if `window` is given.
    ///
    /// Falls back to the other backend when the preferred one is unavailable,
    /// unless `strict` is set (a benchmark must not measure the wrong one).
    pub fn open<W>(
        choice: BackendChoice,
        strict: bool,
        window: Option<W>,
    ) -> Result<(Gpu, Option<wgpu::Surface<'static>>), String>
    where
        W: wgpu::WindowHandle + wgpu::rwh::HasDisplayHandle + Clone + 'static,
    {
        let mut problems = Vec::new();
        let mut attempts = choice.attempts();
        if strict {
            attempts.truncate(1);
        }
        for backends in attempts {
            match Self::try_open(backends, window.clone()) {
                Ok(ok) => return Ok(ok),
                Err(e) => {
                    tracing::warn!("{backends:?} is not usable: {e}");
                    problems.push(format!("{backends:?}: {e}"));
                }
            }
        }
        Err(format!(
            "No usable graphics card was found.\n\n{}",
            problems.join("\n")
        ))
    }

    fn try_open<W>(
        backends: Backends,
        window: Option<W>,
    ) -> Result<(Gpu, Option<wgpu::Surface<'static>>), String>
    where
        W: wgpu::WindowHandle + wgpu::rwh::HasDisplayHandle + Clone + 'static,
    {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = backends;
        let instance = wgpu::Instance::new(desc);
        let surface = window
            .map(|w| instance.create_surface(w))
            .transpose()
            .map_err(|e| format!("could not draw to the window: {e}"))?;

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: surface.as_ref(),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let info = adapter.get_info();

        let wanted = wgpu::Features::TIMESTAMP_QUERY;
        let features = adapter.features() & wanted;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("TerraCognita"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        device.set_device_lost_callback(|reason, message| {
            // Recovery is planned for Phase 1; until then, leave a clear trace.
            tracing::error!("graphics device lost ({reason:?}): {message}");
        });

        tracing::info!(
            "graphics: {} | {:?} | {:?} | driver {} {}",
            info.name,
            info.device_type,
            info.backend,
            info.driver,
            info.driver_info
        );
        let has_timestamps = features.contains(wgpu::Features::TIMESTAMP_QUERY);
        Ok((
            Gpu {
                instance,
                adapter,
                device,
                queue,
                info,
                has_timestamps,
            },
            surface,
        ))
    }

    pub fn backend_name(&self) -> &'static str {
        match self.info.backend {
            Backend::Dx12 => "Direct3D 12",
            Backend::Vulkan => "Vulkan",
            _ => "Other",
        }
    }
}

/// A picture in memory instead of a window, for tests and screenshots.
pub struct OffscreenTarget {
    texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub size: (u32, u32),
}

impl OffscreenTarget {
    pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

    pub fn new(gpu: &Gpu, size: (u32, u32)) -> Self {
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: Self::FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            size,
        }
    }

    /// Reads the picture back as rows of RGBA bytes.
    pub fn read(&self, gpu: &Gpu) -> Result<Vec<u8>, String> {
        let (w, h) = self.size;
        let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(row) * u64::from(h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            self.texture.size(),
        );
        gpu.queue.submit([encoder.finish()]);
        buffer.map_async(wgpu::MapMode::Read, .., |_| {});
        gpu.device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .map_err(|e| e.to_string())?;
        let data = buffer.get_mapped_range(..).map_err(|e| e.to_string())?;
        Ok(data
            .chunks(row as usize)
            .flat_map(|r| &r[..(w * 4) as usize])
            .copied()
            .collect())
    }
}
