//! Measures how long the graphics card works on a frame.
//!
//! Results arrive a few frames late. Waiting for them would slow down the very
//! thing being measured, so finished ones are collected and the rest left alone.

use crate::Gpu;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};

const SLOTS: usize = 4;
const FREE: u8 = 0;
const PENDING: u8 = 1;
const READY: u8 = 2;
const FAILED: u8 = 3;

struct Slot {
    buffer: wgpu::Buffer,
    state: Arc<AtomicU8>,
}

pub struct GpuTimer {
    queries: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    slots: Vec<Slot>,
    active: Option<usize>,
    period_ns: f32,
}

impl GpuTimer {
    pub fn new(gpu: &Gpu) -> Option<Self> {
        if !gpu.has_timestamps {
            return None;
        }
        let buffer = |label, usage| {
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: 16,
                usage,
                mapped_at_creation: false,
            })
        };
        use wgpu::BufferUsages as U;
        Some(Self {
            queries: gpu.device.create_query_set(&wgpu::QuerySetDescriptor {
                label: Some("frame time"),
                ty: wgpu::QueryType::Timestamp,
                count: 2,
            }),
            resolve: buffer("frame time resolve", U::QUERY_RESOLVE | U::COPY_SRC),
            slots: (0..SLOTS)
                .map(|_| Slot {
                    buffer: buffer("frame time read", U::COPY_DST | U::MAP_READ),
                    state: Arc::new(AtomicU8::new(FREE)),
                })
                .collect(),
            active: None,
            period_ns: gpu.queue.get_timestamp_period(),
        })
    }

    pub fn pass_writes(&self) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites {
            query_set: &self.queries,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: Some(1),
        }
    }

    /// For work that takes several passes: the first of them,
    pub fn begin_writes(&self) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites {
            end_of_pass_write_index: None,
            ..self.pass_writes()
        }
    }

    /// and the last.
    pub fn end_writes(&self) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites {
            beginning_of_pass_write_index: None,
            ..self.pass_writes()
        }
    }

    /// Call after the measured pass, before submitting.
    pub fn resolve(&mut self, encoder: &mut wgpu::CommandEncoder) {
        self.active = self
            .slots
            .iter()
            .position(|s| s.state.load(Ordering::Acquire) == FREE);
        if let Some(i) = self.active {
            encoder.resolve_query_set(&self.queries, 0..2, &self.resolve, 0);
            encoder.copy_buffer_to_buffer(&self.resolve, 0, &self.slots[i].buffer, 0, 16);
        }
    }

    /// Call after submitting. Returns times, in milliseconds, that have arrived.
    pub fn collect(&mut self, gpu: &Gpu) -> Vec<f32> {
        if let Some(i) = self.active.take() {
            let slot = &self.slots[i];
            slot.state.store(PENDING, Ordering::Release);
            let state = slot.state.clone();
            slot.buffer.map_async(wgpu::MapMode::Read, .., move |r| {
                state.store(if r.is_ok() { READY } else { FAILED }, Ordering::Release);
            });
        }
        let _ = gpu.device.poll(wgpu::PollType::Poll);
        let mut times = Vec::new();
        for slot in &self.slots {
            match slot.state.load(Ordering::Acquire) {
                READY => {
                    if let Ok(data) = slot.buffer.get_mapped_range(..) {
                        let t: [u64; 2] = bytemuck::pod_read_unaligned(&data[..16]);
                        times.push(t[1].saturating_sub(t[0]) as f32 * self.period_ns / 1e6);
                    }
                    slot.buffer.unmap();
                    slot.state.store(FREE, Ordering::Release);
                }
                FAILED => slot.state.store(FREE, Ordering::Release),
                _ => {}
            }
        }
        times
    }
}
