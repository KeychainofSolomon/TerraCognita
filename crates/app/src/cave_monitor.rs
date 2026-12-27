//! The cave monitor: every deep cave of the world, cut open.
//!
//! Finds the caves about the walker or the deepest that there are, draws the
//! chosen one from the side and from above, and colours it by what one wants
//! to know: how much water runs, how warm the rock is, how wide it is, how
//! far under the spell of the deep. A slider lets it rain, and shows how high
//! the water then backs up, and where people could live above it. A click
//! takes one there.

use egui::{Color32, Pos2, Sense, Stroke, vec2};
use glam::DVec3;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_worldgen::Planet;
use tc_worldgen::caves::Cave;

use crate::planet::InCave;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum By {
    Water,
    Warmth,
    Width,
    Deep,
    Flood,
}

/// How far a cave goes down, in metres.
pub fn depth(cave: &Cave) -> f64 {
    -cave.knots.iter().map(|k| k.at.z).fold(0.0, f64::min)
}

/// The colour of a stretch.
pub fn colour(cave: &Cave, planet: &Planet, by: By, k: usize, flood: f64) -> [u8; 3] {
    let knot = &cave.knots[k];
    let mix = |a: [f64; 3], b: [f64; 3], t: f64| -> [u8; 3] {
        let t = t.clamp(0.0, 1.0);
        std::array::from_fn(|c| (a[c] + (b[c] - a[c]) * t) as u8)
    };
    match by {
        By::Water if knot.flow > 0.0 => mix(
            [90.0, 170.0, 255.0],
            [30.0, 90.0, 255.0],
            (knot.flow.log10() + 2.5) / 2.5,
        ),
        By::Water => [214, 200, 170],
        By::Warmth => {
            let t = cave.warmth(planet, knot.at, knot.flow);
            if t < 18.0 {
                mix(
                    [70.0, 120.0, 255.0],
                    [120.0, 220.0, 130.0],
                    (t + 2.0) / 20.0,
                )
            } else {
                mix(
                    [120.0, 220.0, 130.0],
                    [255.0, 60.0, 30.0],
                    (t - 18.0) / 32.0,
                )
            }
        }
        By::Width => mix([110.0, 110.0, 120.0], [255.0, 210.0, 90.0], knot.half / 7.0),
        By::Deep => mix(
            [150.0, 140.0, 125.0],
            [150.0, 70.0, 255.0],
            cave.wonder(knot.at),
        ),
        By::Flood => {
            if knot.at.z < flood {
                [50, 120, 255]
            } else if knot.flow > 0.0 {
                [240, 190, 70]
            } else {
                [120, 200, 120]
            }
        }
    }
}

pub struct CaveMonitor {
    pub open: bool,
    found: Vec<Arc<Cave>>,
    chosen: usize,
    looking: Option<Receiver<Arc<Cave>>>,
    asked: bool,
    turn: f64,
    by: By,
    /// How many times as much water as on most days.
    rain: f64,
    /// Whether the slider holds for the caves of the world, too.
    in_the_world: bool,
    /// Where to go, for whoever holds the camera.
    pub go: Option<(Arc<Cave>, InCave)>,
}

impl Default for CaveMonitor {
    fn default() -> Self {
        Self {
            open: std::env::var("TC_CAVES").is_ok(),
            found: Vec::new(),
            chosen: 0,
            looking: None,
            asked: false,
            turn: 0.0,
            by: By::Water,
            rain: 1.0,
            in_the_world: false,
            go: None,
        }
    }
}

impl CaveMonitor {
    /// Looks for caves with deep parts, the nearest squares first, and tells
    /// of each as it is found.
    fn look(&mut self, planet: &Planet, at: DVec3, whole_world: bool) {
        self.found.clear();
        self.chosen = 0;
        self.asked = true;
        let (tell, hear) = channel();
        self.looking = Some(hear);
        let planet = planet.clone();
        std::thread::spawn(move || {
            crate::platform::give_way();
            let a = at.any_orthonormal_vector();
            let b = at.cross(a);
            let mut seen = std::collections::HashSet::new();
            let mut found = 0;
            // (Near by first; where there is none, as over the sea, anywhere.)
            let near = if whole_world { 0 } else { 60_000u32 };
            for k in 0..near + 60_000 {
                if k == near && found > 0 {
                    return;
                }
                let to = if k >= near {
                    let k = k - near;
                    let y = 1.0 - 2.0 * (f64::from(k) * 0.754_877_666).fract();
                    let (t, r) = (f64::from(k) * 3.580_412, (1.0 - y * y).sqrt());
                    DVec3::new(r * t.cos(), y, r * t.sin())
                } else {
                    let (t, r) = (f64::from(k) * 2.399_963, 1250.0 * f64::from(k).sqrt());
                    (at + (a * t.cos() + b * t.sin()) * (r / planet.radius)).normalize()
                };
                let id = Planet::cave_square(to);
                if !seen.insert(id) {
                    continue;
                }
                let Some(cave) = planet.cave_in(id).filter(|c| depth(c) > 100.0) else {
                    continue;
                };
                found += 1;
                // (Whoever asked may have closed the window.)
                if tell.send(cave).is_err() || found >= 24 {
                    return;
                }
            }
        });
    }

    /// How much water someone wants to run through the caves, if so.
    pub fn by_hand(&self) -> Option<f64> {
        (self.open && self.in_the_world).then_some(self.rain)
    }

    pub fn show(&mut self, ctx: &egui::Context, planet: &Planet, at: DVec3) {
        if !self.open {
            self.looking = None;
            return;
        }
        if !self.asked {
            // (`TC_CAVES=x,y,z` looks from there.)
            let from: Vec<f64> = std::env::var("TC_CAVES")
                .unwrap_or_default()
                .split(',')
                .filter_map(|x| x.parse().ok())
                .collect();
            let from = match from[..] {
                [x, y, z] => DVec3::new(x, y, z).normalize(),
                _ => at,
            };
            self.look(planet, from, false);
        }
        while let Some(hear) = &self.looking {
            match hear.try_recv() {
                Ok(cave) => {
                    let chosen = self.found.get(self.chosen).map(|c| c.id);
                    self.found.push(cave);
                    self.found.sort_by(|a, b| depth(b).total_cmp(&depth(a)));
                    if let Some(id) = chosen {
                        self.chosen = self.found.iter().position(|c| c.id == id).unwrap_or(0);
                    }
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(200));
                    break;
                }
                Err(TryRecvError::Disconnected) => self.looking = None,
            }
        }
        let mut open = self.open;
        egui::Window::new("Cave monitor")
            .open(&mut open)
            .default_pos([340.0, 40.0])
            .show(ctx, |ui| self.body(ui, planet, at));
        self.open = open;
    }

    fn body(&mut self, ui: &mut egui::Ui, planet: &Planet, at: DVec3) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Deep caves near me").clicked() {
                self.look(planet, at, false);
            }
            if ui.button("Anywhere in the world").clicked() {
                self.look(planet, at, true);
            }
            if self.looking.is_some() {
                ui.spinner();
            }
            let name =
                |c: &Cave| format!("{:.0} m deep, {:.0} km long", depth(c), c.length() / 1000.0);
            if let Some(now) = self.found.get(self.chosen) {
                egui::ComboBox::from_id_salt("caves")
                    .selected_text(name(now))
                    .show_ui(ui, |ui| {
                        for (k, c) in self.found.iter().enumerate() {
                            ui.selectable_value(&mut self.chosen, k, name(c));
                        }
                    });
            }
        });
        let Some(cave) = self.found.get(self.chosen).cloned() else {
            ui.label(if self.looking.is_some() {
                "Looking for deep caves..."
            } else {
                "None found."
            });
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label("Colour by");
            for (by, name) in [
                (By::Water, "water"),
                (By::Warmth, "warmth"),
                (By::Width, "width"),
                (By::Deep, "the deep"),
                (By::Flood, "flood"),
            ] {
                ui.selectable_value(&mut self.by, by, name);
            }
        });
        let slider = egui::Slider::new(&mut self.rain, 1.0..=200.0).logarithmic(true);
        if ui.add(slider.text("times the usual water")).changed() {
            self.by = By::Flood;
        }
        ui.checkbox(
            &mut self.in_the_world,
            "Let that much run through the caves now",
        );
        let up = cave.floods(self.rain, planet.pull());
        let flood = cave.foot() + up;
        ui.label(format!(
            "Water backs up {up:.0} m. {} of {} rooms stay dry.",
            cave.halls.iter().filter(|h| h.at.z > flood).count(),
            cave.halls.len()
        ));
        ui.horizontal_top(|ui| {
            self.side(ui, planet, &cave, flood);
            ui.vertical(|ui| {
                self.plan(ui, planet, &cave, flood);
                self.places(ui, planet, &cave);
            });
        });
    }

    /// From the side. Drag to turn it; click a room to go there.
    fn side(&mut self, ui: &mut egui::Ui, planet: &Planet, cave: &Arc<Cave>, flood: f64) {
        const SIZE: egui::Vec2 = vec2(360.0, 460.0);
        let (area, touch) = ui.allocate_exact_size(SIZE, Sense::click_and_drag());
        self.turn += f64::from(touch.drag_delta().x) * 0.01;
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 2.0, Color32::from_rgb(38, 33, 30));
        let (s, c) = self.turn.sin_cos();
        let along = |p: DVec3| p.x * c + p.y * s;
        let wide = cave
            .knots
            .iter()
            .map(|k| k.at.x.hypot(k.at.y))
            .fold(50.0, f64::max);
        let deep = depth(cave).max(60.0);
        let scale =
            (f64::from(SIZE.x) * 0.5 / (wide * 1.05)).min(f64::from(SIZE.y) / (deep * 1.10));
        let place = |p: DVec3| {
            area.center_top()
                + vec2(
                    (along(p) * scale) as f32,
                    ((0.04 * deep - p.z) * scale) as f32,
                )
        };
        let line = |z: f64, colour: Color32| {
            painter.hline(
                area.x_range(),
                place(DVec3::Z * z).y,
                Stroke::new(1.0, colour),
            );
        };
        self.stretches(planet, cave, flood, scale, &painter, &place);
        line(0.0, Color32::from_rgb(120, 170, 90));
        line(cave.table, Color32::from_rgb(70, 130, 200));
        if self.rain > 1.5 {
            line(flood, Color32::from_rgb(90, 190, 255));
        }
        let mut z = 0.0;
        while z > -deep {
            painter.text(
                Pos2::new(area.right() - 4.0, place(DVec3::Z * z).y),
                egui::Align2::RIGHT_CENTER,
                format!("{:.0} m", -z),
                egui::FontId::proportional(9.0),
                Color32::from_gray(150),
            );
            z -= if deep > 700.0 { 200.0 } else { 50.0 };
        }
        if let Some(mouse) = touch.hover_pos() {
            let near = cave
                .halls
                .iter()
                .enumerate()
                .map(|(n, h)| (n, place(h.at).distance(mouse)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .filter(|(_, far)| *far < 18.0);
            if let Some((n, _)) = near {
                let h = &cave.halls[n];
                painter.circle_stroke(place(h.at), 7.0, Stroke::new(1.5, Color32::WHITE));
                painter.text(
                    area.left_bottom() + vec2(6.0, -6.0),
                    egui::Align2::LEFT_BOTTOM,
                    format!(
                        "Room {:.0} m wide, {:.0} m high, {:.0} m down, {:.0}\u{b0}{}. Click to go there.",
                        2.0 * h.half,
                        h.high,
                        -h.at.z,
                        cave.warmth(planet, h.at, h.flow),
                        if h.lake > 0.0 { ", with a lake" } else { "" }
                    ),
                    egui::FontId::proportional(11.0),
                    Color32::WHITE,
                );
                if touch.clicked() {
                    self.go = Some((cave.clone(), InCave::Room(n)));
                }
            }
        }
    }

    fn plan(&self, ui: &mut egui::Ui, planet: &Planet, cave: &Cave, flood: f64) {
        const SIZE: f32 = 220.0;
        let (area, _) = ui.allocate_exact_size(vec2(SIZE, SIZE), Sense::hover());
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 2.0, Color32::from_rgb(30, 28, 28));
        let wide = cave
            .knots
            .iter()
            .map(|k| k.at.x.hypot(k.at.y))
            .fold(50.0, f64::max);
        let scale = f64::from(SIZE) * 0.48 / wide;
        let place = |p: DVec3| area.center() + vec2((p.x * scale) as f32, (-p.y * scale) as f32);
        self.stretches(planet, cave, flood, scale, &painter, &place);
        painter.circle_stroke(place(DVec3::ZERO), 4.0, Stroke::new(1.5, Color32::WHITE));
        ui.label("From above; the ring is the way in.");
    }

    fn stretches(
        &self,
        planet: &Planet,
        cave: &Cave,
        flood: f64,
        scale: f64,
        painter: &egui::Painter,
        place: &dyn Fn(DVec3) -> Pos2,
    ) {
        for (k, knot) in cave.knots.iter().enumerate().skip(1) {
            let [r, g, b] = colour(cave, planet, self.by, k, flood);
            let thick = (2.0 * knot.half * scale).clamp(1.0, 6.0) as f32;
            painter.line_segment(
                [place(cave.knots[knot.from].at), place(knot.at)],
                Stroke::new(thick, Color32::from_rgb(r, g, b)),
            );
        }
        for h in &cave.halls {
            let round = ((h.half * scale) as f32).max(2.0);
            let fill = if h.lake > 0.0 {
                Color32::from_rgba_unmultiplied(50, 130, 230, 150)
            } else {
                Color32::from_rgba_unmultiplied(225, 205, 165, 90)
            };
            painter.circle_filled(place(h.at), round, fill);
        }
    }

    fn places(&mut self, ui: &mut egui::Ui, planet: &Planet, cave: &Arc<Cave>) {
        ui.strong("Go to");
        ui.horizontal_wrapped(|ui| {
            for (name, spot) in [
                ("mouth", InCave::Mouth),
                ("greatest lake", InCave::Lake),
                ("highest fall", InCave::Fall),
                ("largest passage", InCave::Hall),
            ] {
                if ui.button(name).clicked() {
                    self.go = Some((cave.clone(), spot));
                }
            }
        });
        let homes = cave.homes(planet);
        ui.strong(format!("Where people could live: {}", homes.len()));
        for (n, _) in homes.iter().take(4) {
            let h = &cave.halls[*n];
            let text = format!(
                "{:.0} m wide, {:.0} m down, {:.0}\u{b0}",
                2.0 * h.half,
                -h.at.z,
                cave.warmth(planet, h.at, h.flow)
            );
            if ui.button(text).clicked() {
                self.go = Some((cave.clone(), InCave::Room(*n)));
            }
        }
        ui.weak(
            "Dry in floods sixty times the usual water, water near by, neither freezing nor hot.",
        );
    }
}
