//! The building lab: a window in which one building is put together from
//! bodies, parts and stuff, and turned about.
//!
//! The kit is `tc_worldgen::built`. This is only the window. It draws with
//! the processor into a picture, so that what a test draws to a file is
//! what is seen here. Nothing here touches the world.

use egui::{ComboBox, RichText, Sense, Slider, TextureHandle};
use glam::DVec3;
use tc_worldgen::built::{
    Body, Building, Crown, Form, Gallery, Kind, Opening, Shape, Solid, Stands, Stuff, Top,
};

/// What a face is painted as.
#[derive(Clone, Copy, PartialEq)]
enum Paint {
    Of(Stuff),
    Ground,
    Figure,
}

struct Piece {
    corners: [DVec3; 3],
    normal: DVec3,
    paint: Paint,
    dark: f32,
}

/// A number from 0 to 1 for a pair of whole numbers.
fn chance(a: i64, b: i64) -> f32 {
    let mut h = (a as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (b as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    h ^= h >> 29;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 32;
    (h & 0xffff) as f32 / 65_535.0
}

/// The colour of a place on a face, or none where one sees through it.
fn painted(paint: Paint, at: DVec3, normal: DVec3) -> Option<[f32; 3]> {
    // Across the face and up it, in metres.
    let (s, v) = if normal.y.abs() < 0.95 {
        let across = DVec3::Y.cross(normal).normalize();
        (
            at.dot(across),
            at.y / (1.0 - normal.y * normal.y).sqrt().max(0.2),
        )
    } else {
        (at.x, at.z)
    };
    let tone = |rgb: [f32; 3], by: f32| rgb.map(|c| (c * by).clamp(0.0, 1.0));
    let row = |high: f64| (v / high).floor() as i64;
    let joint = |x: f64, wide: f64| {
        (x / wide - (x / wide).floor() - 0.5).abs() > 0.5 - wide.recip() * 0.012
    };
    Some(match paint {
        Paint::Ground => {
            let patch = chance((at.x * 1.5).floor() as i64, (at.z * 1.5).floor() as i64);
            tone([0.36, 0.42, 0.24], 0.92 + 0.12 * patch)
        }
        Paint::Figure => [0.72, 0.20, 0.16],
        Paint::Of(Stuff::Stone) => {
            let r = row(0.34);
            let along = s + 0.31 * (r.rem_euclid(2)) as f64;
            let block = chance(r, (along / 0.62).floor() as i64);
            let seam = joint(v, 0.34) || joint(along, 0.62);
            tone(
                [0.62, 0.60, 0.56],
                if seam { 0.72 } else { 0.90 + 0.16 * block },
            )
        }
        Paint::Of(Stuff::Plaster) => {
            let patch = chance((s * 0.9).floor() as i64, (v * 0.9).floor() as i64);
            tone([0.84, 0.76, 0.60], 0.95 + 0.07 * patch)
        }
        Paint::Of(Stuff::Timber) => {
            let plank = (s / 0.24).floor() as i64;
            let seam = joint(s, 0.24);
            tone(
                [0.46, 0.32, 0.20],
                if seam {
                    0.62
                } else {
                    0.88 + 0.2 * chance(plank, 7)
                },
            )
        }
        Paint::Of(Stuff::Lattice) => {
            let strip = |x: f64| (x / 0.2 - (x / 0.2).floor() - 0.5).abs() > 0.34;
            // Posts every 1.2 m and rails keep it together.
            let post = (s / 1.2 - (s / 1.2).floor() - 0.5).abs() > 0.45;
            if !(strip(s + v) || strip(s - v) || post) {
                return None;
            }
            tone([0.62, 0.44, 0.24], if post { 0.8 } else { 1.0 })
        }
        Paint::Of(Stuff::Thatch) => {
            let straw = chance((s / 0.05).floor() as i64, row(0.9));
            let band = (v / 0.9 - (v / 0.9).floor()) as f32;
            tone([0.62, 0.53, 0.30], 0.78 + 0.2 * straw + 0.1 * band)
        }
        Paint::Of(Stuff::Tile) => {
            let r = row(0.30);
            let along = s + 0.11 * (r.rem_euclid(2)) as f64;
            let lap = (v / 0.30 - (v / 0.30).floor()) as f32;
            let seam = joint(along, 0.22);
            tone(
                [0.70, 0.36, 0.22],
                if seam { 0.7 } else { 0.78 + 0.3 * lap },
            )
        }
        Paint::Of(Stuff::Slate) => {
            let r = row(0.26);
            let along = s + 0.17 * (r.rem_euclid(2)) as f64;
            let lap = (v / 0.26 - (v / 0.26).floor()) as f32;
            let seam = joint(along, 0.34);
            let slab = chance(r, (along / 0.34).floor() as i64);
            tone(
                [0.30, 0.33, 0.40],
                if seam {
                    0.7
                } else {
                    0.8 + 0.2 * lap + 0.1 * slab
                },
            )
        }
    })
}

/// A standing figure so many metres tall, for scale: legs, trunk and head.
fn figure(at: DVec3, tall: f64, out: &mut Vec<Piece>) {
    let mut shape = Shape::default();
    let block = |shape: &mut Shape, wide: f64, deep: f64, low: f64, high: f64| {
        let b = Building {
            bodies: vec![Body {
                wall: Stuff::Timber,
                roof: Stuff::Timber,
                ..Body::new(Solid::Box { wide, deep }, high - low)
            }],
        };
        shape.faces.extend(b.shape().faces.into_iter().map(|mut f| {
            f.corners = f.corners.map(|c| c + at + DVec3::Y * low);
            f
        }));
    };
    block(&mut shape, 0.26 * tall, 0.14 * tall, 0.0, 0.52 * tall);
    block(
        &mut shape,
        0.30 * tall,
        0.16 * tall,
        0.52 * tall,
        0.86 * tall,
    );
    block(&mut shape, 0.13 * tall, 0.13 * tall, 0.87 * tall, tall);
    out.extend(shape.faces.into_iter().map(|f| Piece {
        corners: f.corners,
        normal: f.normal,
        paint: Paint::Figure,
        dark: 0.0,
    }));
}

/// The building as a picture of the given size, four bytes a pixel. `turn`
/// and `tilt` are degrees round it and above the level; `tall` is the
/// height of the figure that stands by it; `fine` draws each pixel from
/// four.
pub fn picture(
    building: &Building,
    turn: f32,
    tilt: f32,
    tall: f64,
    size: (usize, usize),
    fine: bool,
) -> Vec<u8> {
    let shape = building.shape();
    let (low, high) = if shape.faces.is_empty() {
        (DVec3::splat(-1.0), DVec3::splat(1.0))
    } else {
        shape.bounds()
    };
    let mut pieces: Vec<Piece> = shape
        .faces
        .iter()
        .map(|f| Piece {
            corners: f.corners,
            normal: f.normal,
            paint: Paint::Of(f.stuff),
            dark: f.dark,
        })
        .collect();
    // The figure stands before the first way in, a step aside.
    let stand = shape
        .holes
        .first()
        .map_or(DVec3::new(high.x + 1.0, 0.0, high.z + 1.0), |h| {
            let aside = DVec3::Y.cross(h.out);
            let at = h.foot + h.out * 1.3 + aside * (0.5 * h.wide + 0.5);
            DVec3::new(at.x, 0.0, at.z)
        });
    figure(stand, tall, &mut pieces);
    let reach = (high - low).length().max(4.0);
    let middle = DVec3::new(
        0.5 * (low.x + high.x),
        0.45 * high.y,
        0.5 * (low.z + high.z),
    );
    // The ground about it: a round in small pieces, so that only those
    // behind the eye are left out. Further off it is a plain colour.
    let wide = 1.5 * reach;
    let (rings, round) = (10, 36);
    let at = |ring: usize, k: usize| {
        let a = std::f64::consts::TAU * k as f64 / round as f64;
        let r = wide * ring as f64 / rings as f64;
        DVec3::new(middle.x + a.sin() * r, 0.0, middle.z + a.cos() * r)
    };
    for ring in 0..rings {
        for k in 0..round {
            let c = [
                at(ring, k),
                at(ring, k + 1),
                at(ring + 1, k + 1),
                at(ring + 1, k),
            ];
            for corners in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] {
                pieces.push(Piece {
                    corners,
                    normal: DVec3::Y,
                    paint: Paint::Ground,
                    dark: 0.0,
                });
            }
        }
    }

    let scale = if fine { 2 } else { 1 };
    let (w, h) = (size.0 * scale, size.1 * scale);
    let (st, ct) = (
        f64::from(turn).to_radians().sin_cos(),
        f64::from(tilt.clamp(-5.0, 85.0)).to_radians().sin_cos(),
    );
    let back = DVec3::new(st.0 * ct.1, ct.0, st.1 * ct.1);
    let half_view = 17.0_f64.to_radians().tan();
    let eye = middle + back * (0.62 * reach / half_view);
    let right = DVec3::Y.cross(back).normalize();
    let up = back.cross(right);
    let focal = 0.5 * h as f64 / half_view;
    // Each corner on the picture, with one over its distance.
    let seen = |p: DVec3| {
        let d = p - eye;
        let depth = -d.dot(back);
        (
            0.5 * w as f64 + focal * d.dot(right) / depth,
            0.5 * h as f64 - focal * d.dot(up) / depth,
            depth,
        )
    };
    let sun = DVec3::new(0.45, 0.78, 0.44).normalize();
    let mut colour = vec![[0.0f32; 3]; w * h];
    let mut nearest = vec![f32::MAX; w * h];
    // Sky above the line where level ground would end, ground below it.
    let ends = 0.5 * h as f64 - focal * (ct.0 / ct.1);
    for (y, line) in colour.chunks_mut(w).enumerate() {
        let t = (y as f64 / ends.max(1.0)).min(1.0) as f32;
        let sky = [0.50 + 0.30 * t, 0.66 + 0.22 * t, 0.86 + 0.08 * t];
        // Far ground pales into the air.
        let near = ((y as f64 - ends) / (0.3 * h as f64)).clamp(0.0, 1.0) as f32;
        let (far, ground) = ([0.60f32, 0.68, 0.62], [0.33f32, 0.38, 0.22]);
        let land = [0, 1, 2].map(|i| far[i] + (ground[i] - far[i]) * near);
        line.fill(if (y as f64) < ends { sky } else { land });
    }
    for piece in &pieces {
        let c = piece.corners.map(seen);
        if c.iter().any(|c| c.2 < 0.2) {
            continue;
        }
        let area = (c[1].0 - c[0].0) * (c[2].1 - c[0].1) - (c[2].0 - c[0].0) * (c[1].1 - c[0].1);
        if area.abs() < 1.0e-9 {
            continue;
        }
        let x0 = c
            .iter()
            .map(|c| c.0)
            .fold(f64::MAX, f64::min)
            .floor()
            .max(0.0) as usize;
        let x1 = (c.iter().map(|c| c.0).fold(f64::MIN, f64::max).ceil() as isize)
            .clamp(0, w as isize) as usize;
        let y0 = c
            .iter()
            .map(|c| c.1)
            .fold(f64::MAX, f64::min)
            .floor()
            .max(0.0) as usize;
        let y1 = (c.iter().map(|c| c.1).fold(f64::MIN, f64::max).ceil() as isize)
            .clamp(0, h as isize) as usize;
        // Lit by the sun and by the sky; a face turned from the eye is
        // seen from behind and lit as its other side.
        let normal = if piece.normal.dot(eye - piece.corners[0]) < 0.0 {
            -piece.normal
        } else {
            piece.normal
        };
        // The sun, the sky, and the light the ground throws back on what
        // is turned from the sun.
        let back_lit = normal
            .dot(DVec3::new(-sun.x, 0.15, -sun.z).normalize())
            .max(0.0);
        let light = 0.48 + 0.14 * normal.y + 0.58 * normal.dot(sun).max(0.0) + 0.16 * back_lit;
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let w0 = ((c[1].0 - px) * (c[2].1 - py) - (c[2].0 - px) * (c[1].1 - py)) / area;
                let w1 = ((c[2].0 - px) * (c[0].1 - py) - (c[0].0 - px) * (c[2].1 - py)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                // Shares of the corners as they are in the world, not on
                // the picture.
                let (a, b, d) = (w0 / c[0].2, w1 / c[1].2, w2 / c[2].2);
                let depth = 1.0 / (a + b + d);
                if depth as f32 >= nearest[y * w + x] {
                    continue;
                }
                let at =
                    (piece.corners[0] * a + piece.corners[1] * b + piece.corners[2] * d) * depth;
                let Some(own) = painted(piece.paint, at, piece.normal) else {
                    continue;
                };
                nearest[y * w + x] = depth as f32;
                let lit = light as f32 * (1.0 - 0.93 * piece.dark);
                colour[y * w + x] = own.map(|c| c * lit);
            }
        }
    }
    let mut out = Vec::with_capacity(size.0 * size.1 * 4);
    for y in 0..size.1 {
        for x in 0..size.0 {
            let mut sum = [0.0f32; 3];
            for j in 0..scale {
                for i in 0..scale {
                    let c = colour[(y * scale + j) * w + x * scale + i];
                    sum = [sum[0] + c[0], sum[1] + c[1], sum[2] + c[2]];
                }
            }
            let n = (scale * scale) as f32;
            out.extend(sum.map(|c| ((c / n).clamp(0.0, 1.0) * 255.0) as u8));
            out.push(255);
        }
    }
    out
}

const SIZE: (usize, usize) = (640, 520);

pub struct BuildLab {
    building: Building,
    /// The body whose parts are shown for changing.
    body: usize,
    turn: f32,
    tilt: f32,
    spins: bool,
    /// Metres: how tall the builders are.
    tall: f64,
    shown: Option<TextureHandle>,
    /// What the picture shown was drawn of.
    drawn: Option<(Building, f32, f32, f64)>,
    /// The building as text, for handing on and taking in.
    text: String,
    /// What of a text taken in could not be read.
    unread: Vec<String>,
    open: bool,
}

impl Default for BuildLab {
    fn default() -> Self {
        // `TC_BUILD_LAB` opens the window at once, on the ready building of
        // that number.
        let asked: Option<usize> = std::env::var("TC_BUILD_LAB")
            .ok()
            .and_then(|v| v.parse().ok());
        let ready = Building::ready();
        Self {
            building: ready[asked.unwrap_or(0).min(ready.len() - 1)].1.clone(),
            body: 0,
            turn: 28.0,
            tilt: 14.0,
            spins: false,
            // Human-sized; the owner allows them "a bit larger for grandiosity".
            tall: 1.8,
            shown: None,
            drawn: None,
            text: String::new(),
            unread: Vec::new(),
            open: asked.is_some(),
        }
    }
}

fn stuff_choice(ui: &mut egui::Ui, id: &str, label: &str, stuff: &mut Stuff) {
    ComboBox::new(id, label)
        .selected_text(stuff.name())
        .show_ui(ui, |ui| {
            for s in Stuff::ALL {
                ui.selectable_value(stuff, s, s.name());
            }
        });
}

impl BuildLab {
    pub fn show(&mut self, ctx: &egui::Context) {
        egui::Window::new("Building lab")
            .default_open(self.open)
            .default_pos([340.0, 60.0])
            .default_width(980.0)
            .show(ctx, |ui| self.inside(ctx, ui));
    }

    fn inside(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if self.spins {
            self.turn = (self.turn + 0.4) % 360.0;
            ctx.request_repaint();
        }
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(320.0);
                egui::ScrollArea::vertical()
                    .max_height(SIZE.1 as f32 + 40.0)
                    .show(ui, |ui| self.controls(ui));
            });
            ui.vertical(|ui| self.view(ctx, ui));
        });
    }

    fn view(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let now = (self.building.clone(), self.turn, self.tilt, self.tall);
        if self.drawn.as_ref() != Some(&now) || self.shown.is_none() {
            let pixels = picture(
                &self.building,
                self.turn,
                self.tilt,
                self.tall,
                SIZE,
                !self.spins,
            );
            let image = egui::ColorImage::from_rgba_unmultiplied([SIZE.0, SIZE.1], &pixels);
            self.shown =
                Some(ctx.load_texture("building lab", image, egui::TextureOptions::LINEAR));
            self.drawn = Some(now);
        }
        if let Some(shown) = &self.shown {
            let size = egui::vec2(SIZE.0 as f32, SIZE.1 as f32);
            let seen = ui.add(egui::Image::new((shown.id(), size)).sense(Sense::drag()));
            let moved = seen.drag_delta();
            if moved != egui::Vec2::ZERO {
                self.turn = (self.turn - moved.x * 0.5).rem_euclid(360.0);
                self.tilt = (self.tilt + moved.y * 0.3).clamp(-5.0, 85.0);
            }
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.spins, "Turn it by itself");
            ui.label("Drag the picture to turn it.");
        });
        let shape = self.building.shape();
        ui.label(format!(
            "{} bodies, {} faces, {} ways in.",
            self.building.bodies.len(),
            shape.faces.len(),
            shape.holes.len()
        ));
        for fault in self.building.faults() {
            ui.label(RichText::new(fault).color(egui::Color32::from_rgb(230, 90, 70)));
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Start from").strong());
        for (name, ready) in Building::ready() {
            if ui.button(name).clicked() {
                self.building = ready;
                self.body = 0;
            }
        }
        ui.add(Slider::new(&mut self.tall, 0.8..=3.0).text("the builders' height, m"));
        ui.separator();

        // As text, so that a building can be handed from one to another:
        // the same lines `dev building FILE` draws.
        ui.collapsing("As text", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Write it out").clicked() {
                    self.text = self.building.told();
                    self.unread.clear();
                }
                if ui.button("Copy").clicked() {
                    ui.ctx().copy_text(self.building.told());
                }
                if ui.button("Build from the text").clicked() {
                    match Building::read(&self.text) {
                        Ok(read) => {
                            self.building = read;
                            self.body = 0;
                            self.unread.clear();
                        }
                        Err(wrong) => self.unread = wrong,
                    }
                }
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .desired_rows(5)
                    .desired_width(300.0)
                    .font(egui::TextStyle::Monospace),
            );
            for wrong in &self.unread {
                ui.label(RichText::new(wrong).color(egui::Color32::from_rgb(230, 90, 70)));
            }
        });
        ui.separator();

        ui.label(RichText::new("Bodies").strong());
        let count = self.building.bodies.len();
        for (i, b) in self.building.bodies.iter().enumerate() {
            let what = match b.solid {
                Solid::Box { wide, deep } => {
                    format!("{}: box {wide:.1} x {deep:.1}, {:.1} high", i + 1, b.high)
                }
                Solid::Round { wide } => format!("{}: round {wide:.1}, {:.1} high", i + 1, b.high),
                Solid::Sided { wide, sides } => {
                    format!("{}: {sides}-sided {wide:.1}, {:.1} high", i + 1, b.high)
                }
            };
            ui.selectable_value(&mut self.body, i, what);
        }
        ui.horizontal(|ui| {
            if ui.button("Add a box").clicked() {
                self.building.bodies.push(Body::new(
                    Solid::Box {
                        wide: 4.0,
                        deep: 4.0,
                    },
                    3.0,
                ));
                self.body = count;
            }
            if ui.button("Add a round one").clicked() {
                self.building
                    .bodies
                    .push(Body::new(Solid::Round { wide: 4.0 }, 3.0));
                self.body = count;
            }
            if count > 1 && ui.button("Take away").clicked() {
                let gone = self.body.min(count - 1);
                self.building.bodies.remove(gone);
                // Whatever stood on it, or on one after it, is told anew.
                for b in &mut self.building.bodies {
                    b.stands = match b.stands {
                        Stands::On(u) if u == gone => Stands::Ground,
                        Stands::On(u) if u > gone => Stands::On(u - 1),
                        other => other,
                    };
                }
                self.body = 0;
            }
        });
        let count = self.building.bodies.len();
        self.body = self.body.min(count - 1);
        let which = self.body;
        let b = &mut self.building.bodies[which];
        ui.separator();

        ui.label(RichText::new("Its form").strong());
        ui.horizontal(|ui| {
            let wide = match b.solid {
                Solid::Box { wide, .. } | Solid::Round { wide } | Solid::Sided { wide, .. } => wide,
            };
            if ui
                .selectable_label(matches!(b.solid, Solid::Box { .. }), "box")
                .clicked()
            {
                b.solid = Solid::Box { wide, deep: wide };
            }
            if ui
                .selectable_label(matches!(b.solid, Solid::Round { .. }), "round")
                .clicked()
            {
                b.solid = Solid::Round { wide };
            }
            if ui
                .selectable_label(matches!(b.solid, Solid::Sided { .. }), "many-sided")
                .clicked()
            {
                b.solid = Solid::Sided { wide, sides: 6 };
            }
        });
        match &mut b.solid {
            Solid::Box { wide, deep } => {
                ui.add(Slider::new(wide, 0.8..=30.0).text("wide, m"));
                ui.add(Slider::new(deep, 0.8..=30.0).text("deep, m"));
            }
            Solid::Round { wide } => {
                ui.add(Slider::new(wide, 0.8..=30.0).text("wide, m"));
            }
            Solid::Sided { wide, sides } => {
                ui.add(Slider::new(wide, 0.8..=30.0).text("wide, m"));
                ui.add(Slider::new(sides, 3..=12).text("sides"));
            }
        }
        ui.add(Slider::new(&mut b.high, 0.4..=40.0).text("high, m"));
        ComboBox::new("form", "the wall's profile")
            .selected_text(b.form.name())
            .show_ui(ui, |ui| {
                for f in Form::ALL {
                    ui.selectable_value(&mut b.form, f, f.name());
                }
            });
        ui.add(Slider::new(&mut b.lean, 0.0..=0.4).text("narrower at the top"));
        ui.add(Slider::new(&mut b.courses, 0..=8).text("thin rings up it"));
        ui.horizontal(|ui| {
            ui.label("Under its top");
            for g in Gallery::ALL {
                ui.selectable_value(&mut b.gallery, g, g.name());
            }
        });
        ui.checkbox(&mut b.columns, "Columns in place of its wall");
        ui.add(Slider::new(&mut b.place[0], -20.0..=20.0).text("to the right, m"));
        ui.add(Slider::new(&mut b.place[1], -20.0..=20.0).text("to the front, m"));
        ui.add(Slider::new(&mut b.turn, 0.0..=360.0).text("turned, degrees"));
        ui.horizontal_wrapped(|ui| {
            ui.label("Stands");
            if ui
                .selectable_label(b.stands == Stands::Ground, "on the ground")
                .clicked()
            {
                b.stands = Stands::Ground;
            }
            if ui
                .selectable_label(matches!(b.stands, Stands::Stilts(_)), "on stilts")
                .clicked()
            {
                b.stands = Stands::Stilts(2.0);
            }
            for under in (0..count).filter(|u| *u != which) {
                if ui
                    .selectable_label(b.stands == Stands::On(under), format!("on {}", under + 1))
                    .clicked()
                {
                    b.stands = Stands::On(under);
                }
            }
        });
        if let Stands::Stilts(high) = &mut b.stands {
            ui.add(Slider::new(high, 0.3..=12.0).text("the stilts' height, m"));
            ui.add(Slider::new(&mut b.deck, 0.0..=4.0).text("floor beyond the wall, m"));
            ui.checkbox(&mut b.rail, "A rail round the floor");
        }
        ui.separator();

        ui.label(RichText::new("Its wall and its top").strong());
        stuff_choice(ui, "wall", "the wall", &mut b.wall);
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(matches!(b.top, Top::Flat { .. }), "flat")
                .clicked()
            {
                b.top = Top::Flat {
                    wall: 0.0,
                    teeth: false,
                };
            }
            if ui
                .selectable_label(matches!(b.top, Top::Ridge { .. }), "ridge")
                .clicked()
            {
                b.top = Top::Ridge { pitch: 45.0 };
            }
            for crown in Crown::ALL {
                let now = matches!(b.top, Top::Raised { crown: c, .. } if c == crown);
                if ui.selectable_label(now, crown.name()).clicked() && !now {
                    let pitch = match b.top {
                        Top::Ridge { pitch } | Top::Raised { pitch, .. } => pitch,
                        Top::Flat { .. } => 55.0,
                    };
                    b.top = Top::Raised { crown, pitch };
                }
            }
        });
        match &mut b.top {
            Top::Flat { wall, teeth } => {
                ui.add(Slider::new(wall, 0.0..=2.5).text("the low wall round it, m"));
                ui.checkbox(teeth, "with teeth");
            }
            Top::Ridge { pitch } => {
                ui.add(Slider::new(pitch, 5.0..=80.0).text("steepness, degrees"));
            }
            Top::Raised { crown, pitch } => {
                if crown.pitched() {
                    ui.add(Slider::new(pitch, 5.0..=80.0).text("steepness, degrees"));
                }
                ui.checkbox(&mut b.ribs, "Ribs from its edge to its point");
                ui.add(Slider::new(&mut b.finial, 0.0..=5.0).text("a spike on it, m"));
            }
        }
        stuff_choice(ui, "roof", "the top", &mut b.roof);
        stuff_choice(ui, "frame", "frames, ribs and spike", &mut b.frame);
        ui.separator();

        ui.label(RichText::new("Its openings").strong());
        let sides = b.sides();
        let mut gone = None;
        for (k, o) in b.openings.iter_mut().enumerate() {
            ui.push_id(k, |ui| {
                ui.horizontal(|ui| {
                    for kind in Kind::ALL {
                        ui.selectable_value(&mut o.kind, kind, kind.name());
                    }
                    if ui.small_button("take away").clicked() {
                        gone = Some(k);
                    }
                });
                if sides == 4 {
                    ui.horizontal(|ui| {
                        for (side, name) in
                            ["front", "right", "back", "left"].into_iter().enumerate()
                        {
                            ui.selectable_value(&mut o.side, side, name);
                        }
                    });
                } else {
                    let mut side = o.side.min(sides - 1) + 1;
                    ui.add(Slider::new(&mut side, 1..=sides).text("which side, from the front"));
                    o.side = side - 1;
                }
                ui.add(Slider::new(&mut o.along, 0.0..=1.0).text("where across"));
                ui.add(Slider::new(&mut o.wide, 0.3..=6.0).text("wide, m"));
                ui.add(Slider::new(&mut o.high, 0.3..=8.0).text("high, m"));
                ui.add(Slider::new(&mut o.sill, 0.0..=30.0).text("over the foot, m"));
            });
        }
        if let Some(k) = gone {
            b.openings.remove(k);
        }
        ui.horizontal(|ui| {
            let fresh = |kind, wide, high, sill| Opening {
                kind,
                side: 0,
                along: 0.5,
                wide,
                high,
                sill,
            };
            if ui.button("Add a door").clicked() {
                b.openings.push(fresh(Kind::Door, 1.0, 2.0, 0.0));
            }
            if ui.button("an arch").clicked() {
                b.openings.push(fresh(Kind::Arch, 1.4, 2.4, 0.0));
            }
            if ui.button("a window").clicked() {
                b.openings.push(fresh(Kind::Window, 0.7, 1.0, 1.0));
            }
        });
    }
}
