//! Everything that talks to the graphics card.

mod airs;
mod beasts;
mod develop;
mod figures;
mod gate;
mod gpu;
mod look;
mod mesh;
mod mist;
mod overlay;
mod planet;
mod renderer;
mod sea;
mod shade;
mod target;
mod timing;
mod ways;
mod weather;

pub use develop::Exposure;
pub use egui_wgpu::ScreenDescriptor;
pub use figures::{Figure, FigureCorner};
pub use gate::{Behind, MouthView};
pub use gpu::{BackendChoice, Gpu, OffscreenTarget};
pub use overlay::Overlay;
pub use planet::{
    AirView, BodyView, Conditions, Damp, DrawPatch, GroundPoint, HomeView, Lake, MAX_LIGHTS,
    MoonView, PatchGround, PatchSlot, PatchVertex, PlanetRenderer, PlantInstance, PlantShapes,
    RubbleView, SeaWave, Skip, SmallLamp, SunView,
};
pub use renderer::{Object, Precision, Renderer, Shape, View};
pub use sea::{SeaShapes, UnderView};
pub use shade::Shading;
pub use target::{DEPTH_FORMAT, NEAR_PLANE, SceneTarget, projection};
pub use wgpu;

pub use airs::AirsData;
pub use beasts::{Herd, Kind, Placed, SIDE as BEAST_SIDE};
pub use look::{LOOKS, Look, Mood, RETRO, RetroStyle};
pub use ways::{GroundText, WAYS, Way};
pub use weather::{
    Asked, CLOUD_SHEETS, FallView, MAX_PAST, MAX_STORMS, PastView, StormView, VentView,
    WeatherSheet, WeatherView,
};
