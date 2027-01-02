//! Everything that talks to the graphics card.

mod airs;
mod beasts;
mod develop;
mod falls;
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
pub use falls::{Fall, FallCorner, Piece, Spray};
pub use figures::{Figure, FigureCorner};
pub use gate::{Behind, MouthView};
pub use gpu::{BackendChoice, Gpu, OffscreenTarget};
pub use overlay::Overlay;
pub use planet::{
    AirView, BodyView, Burning, Conditions, Damp, DrawPatch, GroundPoint, HomeView, Lake,
    MAX_LIGHTS, MoonView, PatchGround, PatchSlot, PatchVertex, PlanetRenderer, PlantInstance,
    PlantShapes, RubbleView, STRUCK, SeaWave, Skip, SmallLamp, SunView,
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

#[cfg(test)]
mod paint {
    use std::collections::{BTreeMap, BTreeSet};

    /// The functions of some drawing code: name, whether the card calls it for
    /// every pixel, and what it says.
    fn functions(text: &str) -> BTreeMap<&str, (bool, &str)> {
        let starts: Vec<usize> = std::iter::once(0)
            .chain(text.match_indices("\n}").map(|(k, _)| k + 2))
            .collect();
        starts
            .windows(2)
            .filter_map(|w| {
                let piece = &text[w[0]..w[1]];
                let at = piece.find("\nfn ").map(|k| k + 4).or_else(|| {
                    // (`@fragment fn` in one line.)
                    piece.find("fn ").map(|k| k + 3)
                })?;
                let name = piece[at..].split(['(', '<']).next()?;
                Some((name, (piece[..at].contains("@fragment"), &piece[at..])))
            })
            .collect()
    }

    /// Paint is laid by how the drawn triangle itself lies, or it is drawn out
    /// into stripes down narrow walls: so every program that comes to lay a
    /// square of the world asks `true_face` first, and nobody tells `dab_at`
    /// a direction of his own.
    #[test]
    fn paint_is_laid_by_the_true_face() {
        let text = [
            include_str!("planet.wgsl"),
            include_str!("sea.wgsl"),
            include_str!("moons.wgsl"),
            include_str!("beasts.wgsl"),
            include_str!("figures.wgsl"),
            include_str!("falls.wgsl"),
        ]
        .join("\n");
        let all = functions(&text);
        assert!(
            all["dab_at"]
                .1
                .starts_with("dab_at(still: vec3f, footprint: f32)")
        );
        let mut lays: BTreeSet<&str> = ["dab_at"].into();
        loop {
            let more: Vec<&str> = (all.iter())
                .filter(|(name, (_, says))| {
                    !lays.contains(*name) && lays.iter().any(|l| says.contains(&format!("{l}(")))
                })
                .map(|(name, _)| *name)
                .collect();
            if more.is_empty() {
                break;
            }
            lays.extend(more);
        }
        let drawn: Vec<&str> = lays.into_iter().filter(|n| all[n].0).collect();
        assert!(
            drawn.contains(&"fs_ground") && drawn.contains(&"fs_floor"),
            "{drawn:?}"
        );
        for name in drawn {
            let says = all[name].1;
            let first = says.find("true_face(").unwrap_or(usize::MAX);
            let laid = says.find("dab_at(").unwrap_or(usize::MAX);
            assert!(
                first < laid,
                "{name} lays paint without asking how the face lies"
            );
        }
    }

    /// Laid on the two directions that run most along a face, a square is
    /// never longer than the root of three times its breadth, however the
    /// face lies.
    #[test]
    fn no_square_of_paint_is_drawn_out() {
        let mut most = 0.0f32;
        for k in 0..20_000 {
            let y = 1.0 - 2.0 * (k as f32 + 0.5) / 20_000.0;
            let a = 2.399_963 * k as f32;
            let r = (1.0 - y * y).sqrt();
            let face = [r * a.cos(), y, r * a.sin()].map(f32::abs);
            // The rule of `dab_on`.
            let side = face[0] > face[1] && face[0] > face[2];
            let front = !side && face[2] > face[1];
            let along = if side {
                face[0]
            } else if front {
                face[2]
            } else {
                face[1]
            };
            most = most.max(1.0 / along);
        }
        assert!(most < 1.74, "{most}");
    }
}
