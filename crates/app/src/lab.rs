//! The evolution lab: a window in which the engine's own plants and fungi
//! are selected, ten lines at a time.
//!
//! The selection is `tc_worldgen::descent::evolve`. This is only the
//! window: every kind shown is grown by the grower the world uses, and
//! turned so that it can be seen from all sides. Nothing here touches the
//! world.

use std::collections::HashMap;

use egui::{
    Color32, Mesh, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, Vec2, epaint::Vertex,
};
use tc_worldgen::descent::Member;
use tc_worldgen::descent::evolve::{Being, Land, SITES, Strike};
use tc_worldgen::fare::{Known, Way};
use tc_worldgen::flora::{self, Shape};

/// Lines shown at once.
const SLOTS: usize = 10;

pub struct Lab {
    land: Land,
    /// The pull of the world this lab belongs to: its life grows under it.
    pull: tc_worldgen::gravity::Pull,
    seed: u64,
    seed_text: String,
    running: bool,
    /// Steps a frame.
    speed: u32,
    page: usize,
    fungi: bool,
    shapes: HashMap<(u32, u32), Shape>,
    /// Each kind's own leaf, drawn from its numbers.
    own_leaves: HashMap<(u32, u32), TextureHandle>,
    /// What has been learnt of each kind by eating it, touching it or
    /// standing by it. Until then a kind says nothing of what it is.
    known: Known,
    leaves: Option<TextureHandle>,
    turn: f32,
    /// Whether the window starts unfolded.
    open: bool,
}

impl Lab {
    /// The lab of a world with the given pull.
    pub fn under(pull: tc_worldgen::gravity::Pull) -> Self {
        // For checking the window without a hand on the mouse: `TC_LAB` is
        // a number of steps to run before the first frame, with the window
        // open.
        let ahead: Option<u32> = std::env::var("TC_LAB").ok().and_then(|v| v.parse().ok());
        let mut land = Land::under(1, pull);
        for _ in 0..ahead.unwrap_or(0) {
            land.step();
        }
        Self {
            open: ahead.is_some(),
            land,
            pull,
            seed: 1,
            seed_text: "1".into(),
            running: false,
            speed: 10,
            page: 0,
            // `TC_LAB_FUNGI` opens the window on the fungi.
            fungi: std::env::var("TC_LAB_FUNGI").is_ok(),
            shapes: HashMap::new(),
            own_leaves: HashMap::new(),
            known: Known::default(),
            leaves: None,
            turn: 0.0,
        }
    }
}

/// The green a plant's leaves have, from where it is at home.
fn green(m: &Member) -> [f32; 3] {
    let (lush, dry, cold) = (
        [0.050, 0.110, 0.028],
        [0.135, 0.125, 0.045],
        [0.040, 0.090, 0.052],
    );
    let dryness = ((0.45 - m.lives[1].0) / 0.25).clamp(0.0, 1.0);
    let chill = ((8.0 - m.lives[0].0) / 12.0).clamp(0.0, 1.0);
    [0, 1, 2].map(|k| {
        let base = lush[k] + (cold[k] - lush[k]) * chill;
        base + (dry[k] - base) * dryness
    })
}

/// A colour for the screen from one as the engine counts light.
fn screen(rgb: [f32; 3], lit: f32) -> Color32 {
    let c = rgb.map(|c| ((c * lit).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Draws a grown shape into a box, turned by `turn` about its upright.
fn paint(
    painter: &egui::Painter,
    frame: Rect,
    shape: &Shape,
    m: &Member,
    turn: f32,
    leaves: &TextureHandle,
    own_leaf: Option<&TextureHandle>,
) {
    let (sin, cos) = turn.sin_cos();
    let mut reach: f32 = 0.05;
    let (mut low, mut top) = (0.0f32, 0.05f32);
    for c in &shape.corners {
        reach = reach.max((c.at[0] * c.at[0] + c.at[2] * c.at[2]).sqrt());
        low = low.min(c.at[1]);
        top = top.max(c.at[1]);
    }
    let scale = (frame.height() / (top - low)).min(frame.width() / (2.0 * reach));
    let foot = Pos2::new(frame.center().x, frame.bottom() + low * scale);
    if low < -0.02 {
        // The ground, or the water, that the roots are under.
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(frame.left(), foot.y), frame.right_bottom()),
            0.0,
            if m.kind.feet == tc_worldgen::flora::Feet::Afloat {
                Color32::from_rgb(14, 26, 34)
            } else {
                Color32::from_rgb(30, 23, 17)
            },
        );
    }
    let green = green(m);
    let light = glam::Vec3::new(0.45, 0.75, 0.48).normalize();
    // Every triangle, with how far back it lies; the far ones are drawn first.
    let mut all: Vec<(f32, u8, [Vertex; 3])> = Vec::with_capacity(shape.triangles.len() / 3);
    for t in shape.triangles.chunks_exact(3) {
        let c = [0, 1, 2].map(|k| shape.corners[t[k] as usize]);
        let part = c[0].part;
        if part >= 7.0 {
            continue;
        }
        let turned = c.map(|c| {
            glam::Vec3::new(
                c.at[0] * cos + c.at[2] * sin,
                c.at[1],
                c.at[2] * cos - c.at[0] * sin,
            )
        });
        let facing = (turned[1] - turned[0])
            .cross(turned[2] - turned[0])
            .normalize_or_zero();
        let lit = 0.55 + 0.6 * facing.dot(light).abs();
        let leafy = part >= 3.0;
        // Foliage takes the kind's own leaf where there is one; blossom
        // and climbers stay on the sheet.
        let own = own_leaf.is_some() && (3.0..5.0).contains(&part);
        let picture: u8 = if own {
            2
        } else if leafy {
            1
        } else {
            0
        };
        let tile = m.kind.leaf as u32;
        let depth = (turned[0].z + turned[1].z + turned[2].z) / 3.0;
        let corners = [0, 1, 2].map(|k| {
            let pos = Pos2::new(foot.x + turned[k].x * scale, foot.y - turned[k].y * scale);
            let high = 0.75 + 0.4 * ((turned[k].y - low) / (top - low));
            let (uv, color) = if !leafy {
                let own = if c[k].tint[0] < 0.0 {
                    [0.09, 0.07, 0.05]
                } else {
                    c[k].tint
                };
                let own = if m.glows && part >= 1.0 {
                    [0.25 + own[0] * 0.3, 0.85, 0.45 + own[2] * 0.3]
                } else {
                    own
                };
                (
                    egui::epaint::WHITE_UV,
                    screen(own, if m.glows { 1.0 } else { lit }),
                )
            } else {
                let uv = if own {
                    // From its place on the sheet to the whole of its own picture.
                    Pos2::new(
                        ((c[k].on_card[0] - (tile % 4) as f32 * 0.25) / 0.25).clamp(0.0, 1.0),
                        ((c[k].on_card[1] - (tile / 4) as f32 * 0.25) / 0.25).clamp(0.0, 1.0),
                    )
                } else {
                    Pos2::new(c[k].on_card[0], c[k].on_card[1])
                };
                let rgb = if let Some(pale) = m.pale {
                    pale.map(|c| c * 0.6)
                } else if part < 5.0 {
                    [0, 1, 2].map(|i| green[i] * c[k].tint[i] * 1.9)
                } else {
                    c[k].tint.map(|c| c * 0.8)
                };
                (uv, screen(rgb, high))
            };
            Vertex { pos, uv, color }
        });
        all.push((depth, picture, corners));
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Wood, the sheet and the kind's own leaf are different pictures, so
    // they go in runs.
    let mut mesh: Option<(u8, Mesh)> = None;
    for (_, picture, corners) in all {
        if mesh.as_ref().is_none_or(|m| m.0 != picture) {
            if let Some((_, done)) = mesh.take() {
                painter.add(done);
            }
            mesh = Some((
                picture,
                match (picture, own_leaf) {
                    (2, Some(own)) => Mesh::with_texture(own.id()),
                    (0, _) => Mesh::default(),
                    _ => Mesh::with_texture(leaves.id()),
                },
            ));
        }
        if let Some((_, mesh)) = &mut mesh {
            let first = mesh.vertices.len() as u32;
            mesh.vertices.extend(corners);
            mesh.indices.extend([first, first + 1, first + 2]);
        }
    }
    if let Some((_, done)) = mesh {
        painter.add(done);
    }
}

impl Lab {
    pub fn show(&mut self, ctx: &egui::Context) {
        egui::Window::new("Evolution lab")
            .default_open(self.open)
            .default_pos([340.0, 12.0])
            .default_width(860.0)
            .show(ctx, |ui| self.inside(ctx, ui));
    }

    fn inside(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if self.running {
            for _ in 0..self.speed {
                self.land.step();
            }
            self.turn += 0.012;
            ctx.request_repaint();
        }
        let leaves = self
            .leaves
            .get_or_insert_with(|| {
                let side = flora::LEAF_TEXTURE as usize;
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [side, side],
                    &flora::leaf_texture()[0],
                );
                ctx.load_texture("lab leaves", image, egui::TextureOptions::NEAREST)
            })
            .clone();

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
                self.seed = self.seed_text.trim().parse().unwrap_or(1);
                self.land = Land::under(self.seed, self.pull);
                self.shapes.clear();
                self.own_leaves.clear();
                self.known = Known::default();
                self.page = 0;
            }
        });
        ui.horizontal(|ui| {
            ui.label("Strike it with:");
            for (name, what) in [
                ("an impact", Strike::Impact),
                ("an ice age", Strike::IceAge),
                ("a drought", Strike::Drought),
            ] {
                if ui.button(name).clicked() {
                    self.land.strike(what);
                }
            }
            ui.checkbox(&mut self.land.by_chance, "catastrophes by chance");
        });
        let (plants, fungi) = (
            self.land.alive.iter().filter(|b| !b.m.fungus).count(),
            self.land.alive.iter().filter(|b| b.m.fungus).count(),
        );
        ui.label(
            RichText::new(format!(
                "{:.0} million years  ·  {plants} kinds of plant, {fungi} of fungus alive  ·  {} kinds so far",
                self.land.clock, self.land.ever
            ))
            .strong(),
        );

        // The lines that hold most land, one kind for each family.
        let lines: Vec<Being> = self.land.leading(self.fungi).into_iter().cloned().collect();
        let pages = lines.len().div_ceil(SLOTS).max(1);
        self.page = self.page.min(pages - 1);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.fungi, false, "Plants");
            ui.selectable_value(&mut self.fungi, true, "Fungi");
            ui.separator();
            if ui.button("Previous").clicked() {
                self.page = (self.page + pages - 1) % pages;
            }
            if ui.button("Next").clicked() {
                self.page = (self.page + 1) % pages;
            }
            let first = self.page * SLOTS;
            ui.label(format!(
                "lines {} to {} of {}, by the land they hold",
                (first + 1).min(lines.len()),
                (first + SLOTS).min(lines.len()),
                lines.len()
            ));
        });
        let shown: Vec<&Being> = lines.iter().skip(self.page * SLOTS).take(SLOTS).collect();
        // Shapes of kinds that are no longer shown are let go.
        if self.shapes.len() > 200 {
            self.shapes.clear();
            self.own_leaves.clear();
        }
        egui::Grid::new("lab lines")
            .spacing([6.0, 6.0])
            .show(ui, |ui| {
                for (n, being) in shown.iter().enumerate() {
                    ui.vertical(|ui| {
                        let (frame, _) =
                            ui.allocate_exact_size(Vec2::new(160.0, 190.0), Sense::hover());
                        let painter = ui.painter_at(frame);
                        painter.rect_filled(frame, 4.0, Color32::from_rgb(24, 22, 18));
                        let shape = self
                            .shapes
                            .entry((being.id, being.m.generation))
                            .or_insert_with(|| {
                                // The plant and its roots under the ground, as one.
                                let grown = flora::grow(&being.m.kind, u64::from(being.id), 1);
                                let mut all = grown.full;
                                let first = all.corners.len() as u16;
                                all.corners.extend(&grown.under.corners);
                                all.triangles
                                    .extend(grown.under.triangles.iter().map(|i| i + first));
                                all
                            });
                        let own = (!being.m.fungus).then(|| {
                            self.own_leaves
                                .entry((being.id, being.m.generation))
                                .or_insert_with(|| {
                                    const SIDE: usize = 96;
                                    let image = egui::ColorImage::from_rgba_unmultiplied(
                                        [SIDE, SIDE],
                                        &being.leaf.draw(
                                            SIDE,
                                            being.m.kind.spray,
                                            u64::from(being.id),
                                        ),
                                    );
                                    ctx.load_texture(
                                        format!("leaf {}", being.id),
                                        image,
                                        egui::TextureOptions::NEAREST,
                                    )
                                })
                        });
                        paint(
                            &painter,
                            frame.shrink(6.0),
                            shape,
                            &being.m,
                            self.turn + n as f32,
                            &leaves,
                            own.map(|t| &*t),
                        );
                        ui.set_width(160.0);
                        ui.label(RichText::new(&being.m.name).strong());
                        if being.m.fungus {
                            ui.label(RichText::new(being.m.describe()).small());
                        } else {
                            ui.label(RichText::new(Land::what(being)).small());
                            ui.label(RichText::new(being.leaf.describe()).small());
                        }
                        ui.label(RichText::new(Land::home(being)).small().weak());
                        let who = (u8::from(being.m.fungus), being.id);
                        ui.horizontal(|ui| {
                            for (name, way) in [
                                ("Eat", Way::Eaten),
                                ("Touch", Way::Touched),
                                ("Stand by", Way::Breathed),
                            ] {
                                if ui.small_button(name).clicked() {
                                    self.known.learn(who, way);
                                }
                            }
                        });
                        // For checking the window without a hand on the
                        // mouse: `TC_LAB_TRY` tries every other kind shown.
                        if n % 2 == 0 && std::env::var("TC_LAB_TRY").is_ok() {
                            for way in [Way::Eaten, Way::Touched, Way::Breathed] {
                                self.known.learn(who, way);
                            }
                        }
                        let told = self.known.tells(who, || Land::fare(being));
                        ui.label(RichText::new(told.join(" · ")).small());
                        ui.label(
                            RichText::new(format!(
                                "{:.0}% of the land · since {:.0}",
                                100.0 * being.total / SITES as f32,
                                being.m.since
                            ))
                            .small()
                            .weak(),
                        );
                    });
                    if n % 5 == 4 {
                        ui.end_row();
                    }
                }
            });

        // The tallest plant through time; each line across is ten times taller.
        let (frame, _) = ui.allocate_exact_size(Vec2::new(830.0, 70.0), Sense::hover());
        let painter = ui.painter_at(frame);
        painter.rect_filled(frame, 4.0, Color32::from_rgb(16, 14, 10));
        let readings = &self.land.readings;
        if readings.len() > 1 {
            let (t0, t1) = (readings[0].at, readings[readings.len() - 1].at);
            let at = |t: f64, share: f32| {
                Pos2::new(
                    frame.left() + ((t - t0) / (t1 - t0 + 1e-9)) as f32 * frame.width(),
                    frame.bottom() - 3.0 - share.clamp(0.0, 1.0) * (frame.height() - 6.0),
                )
            };
            let tall: Vec<Pos2> = readings
                .iter()
                .map(|r| at(r.at, (r.tallest.max(0.004) / 0.004).log10() / 4.6))
                .collect();
            let cover: Vec<Pos2> = readings.iter().map(|r| at(r.at, r.cover / 3.0)).collect();
            painter.add(egui::Shape::line(
                cover,
                Stroke::new(1.0, Color32::from_rgb(95, 174, 107)),
            ));
            painter.add(egui::Shape::line(
                tall,
                Stroke::new(1.5, Color32::from_rgb(159, 208, 232)),
            ));
        }
        ui.label(RichText::new("blue: the tallest plant, each tenth of the height ten times taller, top is 100 m · green: land covered").small().weak());
        for (at, text) in self.land.log.iter().rev().take(7) {
            ui.label(RichText::new(format!("{at:.0} My: {text}")).small());
        }
    }
}
