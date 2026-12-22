//! Everything that talks to the graphics card.

mod gpu;
mod mesh;
mod overlay;
mod renderer;
mod timing;

pub use egui_wgpu::ScreenDescriptor;
pub use gpu::{BackendChoice, Gpu, OffscreenTarget};
pub use overlay::Overlay;
pub use renderer::{
    DEPTH_FORMAT, NEAR_PLANE, Object, Precision, Renderer, Shape, View, projection,
};
pub use wgpu;
