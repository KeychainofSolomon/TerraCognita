//! The evolution lab of the sea: a window in which corals, weeds, shells,
//! jellies and the rest are selected, ten lines at a time.
//!
//! The selection is `tc_worldgen::descent::sea`. Every kind shown is grown by
//! the grower the world uses, and wears a surface grown from its own
//! numbers: as a line changes, so does its skin. Nothing here touches the
//! world.

use std::collections::HashMap;

use egui::{
    Color32, Mesh, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, Vec2, epaint::Vertex,
};
use glam::Vec3;
use tc_worldgen::descent::sea::{Being, SITES, Sea, Strike, World, depth, invented};
use tc_worldgen::flora::Shape;
use tc_worldgen::sea::body;
use tc_worldgen::sea::dwellers::{Dweller, Glow};
use tc_worldgen::sea::skins::{self, Skin};

/// Lines shown at once.
const SLOTS: usize = 10;

/// A kind made ready to be drawn.
struct Shown {
    shape: Shape,
    /// The pictures of its surface and of its blades, plume or flesh.
    wears: [Option<TextureHandle>; 2],
    /// The how manieth form of its line the shape was grown from, and the
    /// pictures were made for. A line slides on while it is shown.
    form: u32,
    pictured: (Skin, Skin, u32),
}

pub struct SeaLab {
    sea: Sea,
    seed_text: String,
    running: bool,
    /// Steps a frame.
    speed: u32,
    page: usize,
    weeds: bool,
    shown: HashMap<u32, Shown>,
    turn: f32,
    open: bool,
    /// The world the next sea is started on.
    world: World,
}

impl Default for SeaLab {
    fn default() -> Self {
        // As `TC_LAB` for the other lab: steps to run ahead, window open.
        let ahead: Option<u32> = std::env::var("TC_SEA_LAB")
            .ok()
            .and_then(|v| v.parse().ok());
        let mut sea = Sea::new(1);
        for _ in 0..ahead.unwrap_or(0) {
            sea.step();
        }
        Self {
            sea,
            seed_text: "1".into(),
            running: false,
            speed: 10,
            page: 0,
            weeds: false,
            shown: HashMap::new(),
            turn: 0.0,
            open: ahead.is_some(),
            world: World::earth(),
        }
    }
}

fn picture(ctx: &egui::Context, skin: Skin, traits: skins::Traits) -> Option<TextureHandle> {
    if skin == Skin::Plain {
        return None;
    }
    let side = skins::SIDE as usize;
    let pixels = skins::picture(skin, traits)[0]
        .chunks_exact(4)
        .map(|p| {
            if p[3] < 64 {
                Color32::TRANSPARENT
            } else {
                // Half is the average; what is lighter must fit in as well.
                Color32::from_gray((f32::from(p[0]) * 1.25).min(255.0) as u8)
            }
        })
        .collect();
    let options = egui::TextureOptions {
        wrap_mode: egui::TextureWrapMode::Repeat,
        ..egui::TextureOptions::NEAREST
    };
    let image = egui::ColorImage::new([side, side], pixels);
    Some(ctx.load_texture("sea lab skin", image, options))
}

fn screen(rgb: Vec3, lit: f32) -> Color32 {
    let c = (rgb * lit)
        .to_array()
        .map(|c| (c.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
    Color32::from_rgb(c[0], c[1], c[2])
}

/// How brightly a spot shines, from 0 to 1. The same patterns as `fs_life`
/// in `sea.wgsl`, all of them awake.
fn shine(glow: Glow, at: Vec3, high: f32, clock: f32) -> f32 {
    let turn = at.z.atan2(at.x) / std::f32::consts::TAU + 0.5;
    match glow {
        Glow::None => 0.0,
        Glow::Steady => (0.6 + 0.3 * (clock * 0.4).sin()) * ((high - 0.7) / 0.25).clamp(0.0, 1.0),
        Glow::Wave => (-((high - (clock * 0.28).fract() * 1.5) * 6.0).powi(2)).exp(),
        Glow::Ring => (-((clock * 0.5).fract() - turn).rem_euclid(1.0) * 5.0).exp(),
        Glow::Points => {
            let lot = (at.x * 91.7 + at.y * 47.3 + at.z * 73.1).sin() * 437.5;
            if (lot + clock * 0.4).rem_euclid(1.0) > 0.82 {
                1.0
            } else {
                0.0
            }
        }
    }
}

/// Draws a grown shape into a box, turned by `turn` about its upright.
fn paint(
    painter: &egui::Painter,
    frame: Rect,
    shown: &Shown,
    d: &Dweller,
    deep: f32,
    turn: f32,
    clock: f32,
) {
    let (sin, cos) = turn.sin_cos();
    // Seen from a little above.
    let (down, level) = 0.35f32.sin_cos();
    // Its mouth works as it does in the sea.
    let open = body::gape(clock, d.tallest, 0.0);
    let seen: Vec<Vec3> = shown
        .shape
        .corners
        .iter()
        .map(|c| {
            let at = body::opened(c, open);
            let p = Vec3::new(at[0] * cos + at[2] * sin, at[1], at[2] * cos - at[0] * sin);
            Vec3::new(p.x, p.y * level - p.z * down, p.y * down + p.z * level)
        })
        .collect();
    let low = seen.iter().fold(Vec3::MAX, |a, b| a.min(*b));
    let high = seen.iter().fold(Vec3::MIN, |a, b| a.max(*b));
    let reach = seen.iter().fold(0.02f32, |a, p| a.max(p.x.abs()));
    let scale = (frame.height() / (high.y - low.y).max(0.02)).min(frame.width() / (2.0 * reach));
    let middle = (low.y + high.y) * 0.5;
    let light = Vec3::new(0.40, 0.75, 0.52).normalize();
    let sea_blue = if deep < 60.0 {
        Vec3::new(0.12, 0.80, 0.45)
    } else {
        Vec3::new(0.12, 0.50, 1.0)
    };
    // Every triangle, with how far back it lies; the far ones are drawn first.
    let mut all: Vec<(f32, usize, [Vertex; 3])> =
        Vec::with_capacity(shown.shape.triangles.len() / 3);
    for t in shown.shape.triangles.chunks_exact(3) {
        let c = [0, 1, 2].map(|k| shown.shape.corners[t[k] as usize]);
        let p = [0, 1, 2].map(|k| seen[t[k] as usize]);
        let facing = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let lit = 0.70 + 0.9 * facing.dot(light).abs();
        let skin = (c[0].part / 100.0) as usize;
        let wears = if skin == 0 {
            2
        } else if skin == d.skin as usize && shown.wears[0].is_some() {
            0
        } else if skin == d.frill as usize && shown.wears[1].is_some() {
            1
        } else {
            2
        };
        // Clear jelly lets one see what lies behind it.
        let bell = (c[0].part % 10.0).floor() == 6.0;
        let corners = [0, 1, 2].map(|k| {
            let pos = Pos2::new(
                frame.center().x + p[k].x * scale,
                frame.center().y - (p[k].y - middle) * scale,
            );
            let glow = shine(
                d.glow,
                Vec3::from(c[k].at),
                c[k].at[1].clamp(0.0, 1.0),
                clock,
            );
            let rgb = Vec3::from(c[k].tint) * lit * if wears == 2 { 1.0 } else { 2.0 };
            let color = screen(rgb + sea_blue * glow * 1.6, 1.0);
            let color = if bell {
                color.gamma_multiply(0.72)
            } else {
                color
            };
            let uv = if wears == 2 {
                egui::epaint::WHITE_UV
            } else {
                Pos2::new(c[k].on_card[0], c[k].on_card[1])
            };
            Vertex { pos, uv, color }
        });
        all.push(((p[0].z + p[1].z + p[2].z) / 3.0, wears, corners));
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Surfaces take different pictures, so they go in runs.
    let mut run: Option<(usize, Mesh)> = None;
    for (_, wears, corners) in all {
        if run.as_ref().is_none_or(|r| r.0 != wears) {
            if let Some((_, done)) = run.take() {
                painter.add(done);
            }
            let mesh = match shown.wears.get(wears).and_then(Option::as_ref) {
                Some(picture) => Mesh::with_texture(picture.id()),
                None => Mesh::default(),
            };
            run = Some((wears, mesh));
        }
        if let Some((_, mesh)) = &mut run {
            let first = mesh.vertices.len() as u32;
            mesh.vertices.extend(corners);
            mesh.indices.extend([first, first + 1, first + 2]);
        }
    }
    if let Some((_, done)) = run {
        painter.add(done);
    }
}

impl SeaLab {
    pub fn show(&mut self, ctx: &egui::Context) {
        egui::Window::new("Evolution lab: the sea")
            .default_open(self.open)
            .default_pos([340.0, 48.0])
            .default_width(860.0)
            .show(ctx, |ui| self.inside(ctx, ui));
    }

    fn inside(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if self.running {
            for _ in 0..self.speed {
                self.sea.step();
            }
            self.turn += 0.012;
            ctx.request_repaint();
        }
        ui.horizontal(|ui| {
            if ui
                .button(if self.running { "Pause" } else { "Run" })
                .clicked()
            {
                self.running = !self.running;
            }
            ui.add(egui::Slider::new(&mut self.speed, 1..=200).text("steps a frame"));
            ui.label("Seed");
            ui.add(egui::TextEdit::singleline(&mut self.seed_text).desired_width(50.0));
            if ui.button("Start again").clicked() {
                self.sea = Sea::on(self.seed_text.trim().parse().unwrap_or(1), self.world);
                self.shown.clear();
                self.page = 0;
            }
        });
        // The world the sea lies on. It takes effect when a sea is started.
        ui.horizontal(|ui| {
            ui.label("The world (for the next start):");
            ui.add(egui::Slider::new(&mut self.world.gravity, 1.0..=30.0).text("pull, m/s²"));
            ui.add(egui::Slider::new(&mut self.world.tide, 0.0..=6.0).text("tide, m"));
            ui.add(egui::Slider::new(&mut self.world.star, 0.2..=1.6).text("sun"));
            ui.add(
                egui::Slider::new(&mut self.world.reach, 0.1..=1.5).text("how deep its light goes"),
            );
            let mut tilt = self.world.tilt.to_degrees();
            ui.add(egui::Slider::new(&mut tilt, 0.0..=60.0).text("tilt"));
            self.world.tilt = tilt.to_radians();
            if ui.button("Earth").clicked() {
                self.world = World::earth();
            }
        });
        ui.horizontal(|ui| {
            ui.label("Strike it with:");
            for (name, what) in [
                ("an impact", Strike::Impact),
                ("a hot sea", Strike::Bleaching),
                ("an ice age", Strike::IceAge),
                ("dead water", Strike::DeadWater),
            ] {
                if ui.button(name).clicked() {
                    self.sea.strike(what);
                }
            }
            ui.checkbox(&mut self.sea.by_chance, "catastrophes by chance");
        });
        let weeds = self.sea.alive.iter().filter(|b| b.c.weed).count();
        let animals = self.sea.alive.len() - weeds;
        let shining = self
            .sea
            .alive
            .iter()
            .filter(|b| b.c.body.glow != Glow::None)
            .count();
        ui.label(
            RichText::new(format!(
                "{:.0} million years  ·  {animals} kinds of animal, {shining} of them with light of their own, {weeds} of weed  ·  {} kinds so far",
                self.sea.clock, self.sea.ever
            ))
            .strong(),
        );
        // The world's ages, which the sea follows.
        ui.label(format!(
            "{} age: {:+.1} degrees about the middle  ·  the sea stands {:.0} m lower",
            match self.sea.age {
                a if a < -2.5 => "A cold",
                a if a > 2.5 => "A hot",
                _ => "A mild",
            },
            self.sea.age,
            -self.sea.level.min(0.0)
        ));
        let lines: Vec<Being> = self.sea.leading(self.weeds).into_iter().cloned().collect();
        let pages = lines.len().div_ceil(SLOTS).max(1);
        self.page = self.page.min(pages - 1);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.weeds, false, "Animals");
            ui.selectable_value(&mut self.weeds, true, "Weeds");
            ui.separator();
            if ui.button("Previous").clicked() {
                self.page = (self.page + pages - 1) % pages;
            }
            if ui.button("Next").clicked() {
                self.page = (self.page + 1) % pages;
            }
            let first = self.page * SLOTS;
            ui.label(format!(
                "lines {} to {} of {}, by the ground they hold",
                (first + 1).min(lines.len()),
                (first + SLOTS).min(lines.len()),
                lines.len()
            ));
        });
        let here: Vec<&Being> = lines.iter().skip(self.page * SLOTS).take(SLOTS).collect();
        // Kinds that are no longer shown are let go.
        if self.shown.len() > 60 {
            self.shown.retain(|id, _| here.iter().any(|b| b.id == *id));
        }
        // Growing a surface takes a moment, so only one new kind each frame,
        // unless the window has just been opened.
        let mut may_grow = if self.shown.is_empty() { SLOTS } else { 1 };
        egui::Grid::new("sea lab lines")
            .spacing([6.0, 6.0])
            .show(ui, |ui| {
                for (n, being) in here.iter().enumerate() {
                    ui.vertical(|ui| self.card(ctx, ui, being, n, &mut may_grow));
                    if n % 5 == 4 {
                        ui.end_row();
                    }
                }
            });
        self.curves(ui);
        // What was invented first, and when: the ladder as this sea climbed it.
        let firsts: Vec<String> = self
            .sea
            .firsts
            .iter()
            .map(|(bit, at, form)| {
                let what = invented::ALL
                    .iter()
                    .find(|a| a.0 == *bit)
                    .map_or("", |a| a.1);
                format!("{at:.0} My: {what} (form {form} of its line)")
            })
            .collect();
        if !firsts.is_empty() {
            ui.label(
                RichText::new(format!("First of their kind: {}", firsts.join("  ·  "))).small(),
            );
        }
        for (at, text) in self.sea.log.iter().rev().take(6) {
            ui.label(RichText::new(format!("{at:.0} My: {text}")).small());
        }
    }

    fn card(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        being: &Being,
        n: usize,
        may_grow: &mut usize,
    ) {
        let d = &being.c.body;
        let (frame, _) = ui.allocate_exact_size(Vec2::new(160.0, 170.0), Sense::hover());
        let painter = ui.painter_at(frame);
        // The water it lives in: the darker the deeper.
        let deep = being.c.deep.exp();
        let left = (-deep / 90.0).exp();
        let water = Vec3::new(0.004, 0.010, 0.018) + Vec3::new(0.006, 0.070, 0.105) * left;
        painter.rect_filled(frame, 4.0, screen(water, 1.0));
        // A line slides on while it is shown: its shape is grown anew when
        // it has changed, which is quick; the pictures of its surface only
        // when it wears another, or after twenty changes.
        let form = being.c.generation;
        match self.shown.get_mut(&being.id) {
            Some(shown) if shown.form != form => {
                shown.shape =
                    body::grow(d, u64::from(being.id), being.id as usize % body::VARIANTS).full;
                shown.form = form;
                let (skin, frill, since) = shown.pictured;
                if (skin, frill) != (d.skin, d.frill) || form.abs_diff(since) >= 20 {
                    shown.wears = [
                        picture(ctx, d.skin, d.traits),
                        picture(ctx, d.frill, d.frill_traits),
                    ];
                    shown.pictured = (d.skin, d.frill, form);
                }
            }
            None if *may_grow > 0 => {
                *may_grow -= 1;
                let made = Shown {
                    shape: body::grow(d, u64::from(being.id), being.id as usize % body::VARIANTS)
                        .full,
                    wears: [
                        picture(ctx, d.skin, d.traits),
                        picture(ctx, d.frill, d.frill_traits),
                    ],
                    form,
                    pictured: (d.skin, d.frill, form),
                };
                self.shown.insert(being.id, made);
            }
            _ => {}
        }
        match self.shown.get(&being.id) {
            Some(shown) => {
                let clock = self.sea.clock as f32 * 0.1 + self.turn * 8.0 + n as f32;
                paint(
                    &painter,
                    frame.shrink(8.0),
                    shown,
                    d,
                    deep,
                    self.turn + n as f32,
                    clock,
                );
            }
            None => ctx.request_repaint(),
        }
        ui.set_width(160.0);
        ui.label(RichText::new(&being.c.name).strong());
        ui.label(RichText::new(being.c.describe()).small());
        ui.label(RichText::new(being.c.home()).small().weak());
        ui.label(
            RichText::new(format!(
                "inside: {} · {} · {}",
                being.c.inside(),
                being.c.sight(),
                being.c.mouth()
            ))
            .small()
            .weak(),
        );
        ui.label(
            RichText::new(format!("to eat: {}", being.c.fare()))
                .small()
                .weak(),
        );
        ui.label(
            RichText::new(format!(
                "colour: {} · surface: {}",
                being.c.colour(),
                being.c.surface()
            ))
            .small()
            .weak(),
        );
        // Where along the strip it stands, warm shore to cold shore, with
        // the floor under it.
        let (bar, _) = ui.allocate_exact_size(Vec2::new(160.0, 16.0), Sense::hover());
        let painter = ui.painter_at(bar);
        let wide = bar.width() / SITES as f32;
        for (x, a) in being.a.iter().enumerate() {
            let floor = bar.top() + 2.0 + 13.0 * (depth(x) / 1.2).ln() / 8.3;
            let from = bar.left() + x as f32 * wide;
            let to = Pos2::new(from + wide, bar.bottom());
            let held = a.min(1.0).sqrt();
            let color = screen(
                Vec3::new(0.03, 0.04, 0.05) + Vec3::new(0.55, 0.40, 0.12) * held,
                1.0,
            );
            painter.rect_filled(Rect::from_min_max(Pos2::new(from, floor), to), 0.0, color);
        }
        ui.label(
            RichText::new(format!(
                "{:.0}% of the floor · since {:.0}",
                100.0 * being.total / SITES as f32,
                being.c.since
            ))
            .small()
            .weak(),
        );
    }

    /// Reefs, armour and light through time.
    fn curves(&self, ui: &mut egui::Ui) {
        let (frame, _) = ui.allocate_exact_size(Vec2::new(830.0, 60.0), Sense::hover());
        let painter = ui.painter_at(frame);
        painter.rect_filled(frame, 4.0, Color32::from_rgb(8, 13, 17));
        let readings = &self.sea.readings;
        if readings.len() > 1 {
            let (t0, t1) = (readings[0].at, readings[readings.len() - 1].at);
            let lines = [
                (
                    Color32::from_rgb(232, 142, 110),
                    readings.iter().map(|r| r.reef * 2.0).collect::<Vec<f32>>(),
                ),
                (
                    Color32::from_rgb(190, 184, 170),
                    readings.iter().map(|r| r.guard).collect(),
                ),
                (
                    Color32::from_rgb(90, 170, 255),
                    readings.iter().map(|r| r.glowing).collect(),
                ),
            ];
            for (color, line) in lines {
                let points: Vec<Pos2> = readings
                    .iter()
                    .zip(line)
                    .map(|(r, v)| {
                        Pos2::new(
                            frame.left() + ((r.at - t0) / (t1 - t0 + 1e-9)) as f32 * frame.width(),
                            frame.bottom() - 3.0 - v.clamp(0.0, 1.0) * (frame.height() - 6.0),
                        )
                    })
                    .collect();
                painter.add(egui::Shape::line(points, Stroke::new(1.3, color)));
            }
        }
        ui.label(
            RichText::new("coral: floor held by builders in lime, top is half · grey: how armoured the animals are · blue: share of the animals with light of their own")
                .small()
                .weak(),
        );
    }
}
