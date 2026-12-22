//! Everything that talks to the graphics card.

mod gpu;
mod mesh;
mod overlay;
mod planet;
mod renderer;
mod target;
mod timing;

pub use egui_wgpu::ScreenDescriptor;
pub use gpu::{BackendChoice, Gpu, OffscreenTarget};
pub use overlay::Overlay;
pub use planet::{
    Conditions, DrawPatch, GroundPoint, PatchSlot, PatchVertex, PlanetRenderer, SeaWave,
};
pub use renderer::{Object, Precision, Renderer, Shape, View};
pub use target::{DEPTH_FORMAT, NEAR_PLANE, SceneTarget, projection};
pub use wgpu;
