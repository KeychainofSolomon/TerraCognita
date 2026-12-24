//! Everything that talks to the graphics card.

mod develop;
mod gpu;
mod look;
mod mesh;
mod overlay;
mod planet;
mod renderer;
mod target;
mod timing;
mod ways;
mod weather;

pub use develop::Exposure;
pub use egui_wgpu::ScreenDescriptor;
pub use gpu::{BackendChoice, Gpu, OffscreenTarget};
pub use overlay::Overlay;
pub use planet::{
    AirView, BodyView, Conditions, DrawPatch, GroundPoint, HomeView, MoonView, PatchSlot,
    PatchVertex, PlanetRenderer, PlantInstance, PlantShapes, RubbleView, SeaWave, Skip, SunView,
};
pub use renderer::{Object, Precision, Renderer, Shape, View};
pub use target::{DEPTH_FORMAT, NEAR_PLANE, SceneTarget, projection};
pub use wgpu;

pub use look::{LOOKS, Look, RETRO, RetroStyle};
pub use ways::{GroundText, WAYS, Way};
pub use weather::{Asked, FallView, MAX_STORMS, StormView, WeatherSheet, WeatherView};
