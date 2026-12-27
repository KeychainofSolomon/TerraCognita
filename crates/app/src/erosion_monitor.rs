//! The erosion monitor: who shapes the ground, where, and by how much.
//!
//! Nothing here is reckoned anew: it reads the account that every agent keeps
//! while the ground is made (`tc_worldgen::erosion`), at the very points shown.
//! What it cannot place is told in red as "unaccounted"; that must be nought.
//!
//! A map about the walker, a cut through the land as it is and as it was
//! before anything wore it, and a table for the point under the feet or the
//! mouse. Worked out on a thread of its own; `dev erosion` writes the same as
//! a picture.

use egui::{Color32, ColorImage, Pos2, Rect, Sense, Stroke, TextureHandle, vec2};
use glam::DVec3;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_coords::LocalFrame;
use tc_worldgen::Planet;
use tc_worldgen::erosion::{
    Agent, Told, creeps, dust_lies, gullies, loose_and_dry, rain_takes, told,
};

/// Points to the side of the map.
pub const SIDE: usize = 128;
/// What the map can show about the walker, in metres across.
const ACROSS: [(f64, &str); 5] = [
    (120.0, "120 m"),
    (600.0, "600 m"),
    (3_000.0, "3 km"),
    (15_000.0, "15 km"),
    (80_000.0, "80 km"),
];

/// What the map is coloured by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// Who did most there.
    Most,
    /// Metres that one of them took or laid.
    One(Agent),
    /// All together.
    All,
    Rain,
    Plants,
    Hard,
}

pub fn colour(agent: Agent) -> [u8; 3] {
    match agent {
        Agent::Rain => [74, 134, 232],
        Agent::Creep => [186, 134, 78],
        Agent::Trees => [92, 170, 84],
        Agent::Rivers => [40, 214, 226],
        Agent::Layers => [206, 206, 206],
        Agent::Wind => [240, 200, 84],
        Agent::Shore => [255, 150, 190],
        Agent::Falls => [226, 82, 66],
    }
}

/// The land about a place, point by point: rows from north to south.
pub struct Map {
    pub middle: DVec3,
    pub across: f64,
    pub points: Vec<Told>,
}

impl Map {
    pub fn of(planet: &Planet, middle: DVec3, across: f64) -> Self {
        let frame = LocalFrame::on_sphere(middle, planet.radius);
        let step = across / SIDE as f64;
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
        // (Half of them: the ground itself has to be made as well.)
        let rows: Vec<usize> = (0..SIDE).collect();
        let mut points = Vec::with_capacity(SIDE * SIDE);
        std::thread::scope(|scope| {
            let jobs: Vec<_> = rows
                .chunks(SIDE.div_ceil((hands / 2).max(1)))
                .map(|part| {
                    scope.spawn(move || {
                        crate::platform::give_way();
                        let mut out = Vec::with_capacity(part.len() * SIDE);
                        for row in part {
                            for column in 0..SIDE {
                                let north = (SIDE as f64 * 0.5 - *row as f64 - 0.5) * step;
                                let east = (column as f64 + 0.5 - SIDE as f64 * 0.5) * step;
                                let to = middle * planet.radius
                                    + frame.east * east
                                    + frame.north * north;
                                out.push(told(planet, to.normalize(), step));
                            }
                        }
                        out
                    })
                })
                .collect();
            for job in jobs {
                points.extend(job.join().expect("a map is made"));
            }
        });
        Self {
            middle,
            across,
            points,
        }
    }

    /// Metres of the ground that nobody has told of, at the worst point.
    pub fn unaccounted(&self) -> f64 {
        self.points
            .iter()
            .map(|t| (t.account.before + t.account.sum() - t.height).abs())
            .fold(0.0, f64::max)
    }

    /// Metres that an agent has taken and laid, on average over the map.
    pub fn sums(&self, agent: Agent) -> (f64, f64) {
        let n = self.points.len().max(1) as f64;
        let of = |t: &Told| t.account.of(agent);
        (
            self.points.iter().map(|t| of(t).min(0.0)).sum::<f64>() / n,
            self.points.iter().map(|t| of(t).max(0.0)).sum::<f64>() / n,
        )
    }

    /// The greatest work of what is shown, for the colours to be scaled by:
    /// all but the wildest hundredth.
    pub fn scale(&self, by: By) -> f64 {
        let mut all: Vec<f64> = self
            .points
            .iter()
            .map(|t| match by {
                By::One(agent) => t.account.of(agent).abs(),
                _ => t.account.sum().abs(),
            })
            .collect();
        all.sort_by(f64::total_cmp);
        all.get(all.len() * 99 / 100)
            .copied()
            .unwrap_or(1.0)
            .max(0.02)
    }

    pub fn picture(&self, by: By) -> Vec<[u8; 3]> {
        let step = self.across / SIDE as f64;
        let scale = self.scale(by);
        let at = |x: usize, y: usize| self.points[y.min(SIDE - 1) * SIDE + x.min(SIDE - 1)];
        (0..SIDE * SIDE)
            .map(|k| {
                let (x, y) = (k % SIDE, k / SIDE);
                let here = at(x, y);
                // Shaded from the north-west, as maps are.
                let (a, b) = (at(x.saturating_sub(1), y), at(x + 1, y));
                let (c, d) = (at(x, y.saturating_sub(1)), at(x, y + 1));
                let n = DVec3::new(
                    (a.height - b.height) / (2.0 * step),
                    (d.height - c.height) / (2.0 * step),
                    0.55,
                )
                .normalize();
                let light = n.dot(DVec3::new(-0.52, 0.52, 0.68)).max(0.0);
                let shade = (0.30 + 0.85 * light) as f32;
                if here.height <= 0.0 {
                    return [22, 40, 66].map(|c| (c as f32 * (0.6 + 0.5 * shade)) as u8);
                }
                let grey = [126.0f32, 124.0, 118.0];
                let towards = |c: [u8; 3], t: f64| {
                    let t = t.clamp(0.0, 1.0) as f32;
                    std::array::from_fn(|k| grey[k] + (f32::from(c[k]) - grey[k]) * t)
                };
                // Taken: blue to violet. Laid: orange.
                let signed = |m: f64| {
                    let t = (m.abs() / scale).sqrt();
                    towards(
                        if m < 0.0 {
                            [58, 84, 226]
                        } else {
                            [246, 146, 40]
                        },
                        t,
                    )
                };
                let base: [f32; 3] = match by {
                    By::Most => here.account.most().map_or(grey, |agent| {
                        towards(
                            colour(agent),
                            0.35 + 0.65 * (here.account.of(agent).abs() / scale),
                        )
                    }),
                    By::One(agent) => signed(here.account.of(agent)),
                    By::All => signed(here.account.sum()),
                    By::Rain => towards([40, 110, 240], here.here.rain),
                    By::Plants => towards([50, 170, 60], here.here.plants),
                    By::Hard => towards([200, 60, 60], here.here.hard),
                };
                base.map(|c| (c * shade).clamp(0.0, 255.0) as u8)
            })
            .collect()
    }
}

/// The window.
pub struct Monitor {
    pub open: bool,
    across: usize,
    by: By,
    follows: bool,
    row: usize,
    map: Option<Map>,
    shown: Option<(By, TextureHandle)>,
    making: Option<Receiver<Map>>,
}

impl Default for Monitor {
    fn default() -> Self {
        Self {
            open: std::env::var("TC_EROSION").is_ok(),
            across: 1,
            by: By::Most,
            follows: true,
            row: SIDE / 2,
            map: None,
            shown: None,
            making: None,
        }
    }
}

impl Monitor {
    /// `at`: the direction of the walker.
    pub fn show(&mut self, ctx: &egui::Context, planet: &Planet, at: DVec3) {
        if !self.open {
            return;
        }
        if let Some(making) = &self.making {
            match making.try_recv() {
                Ok(map) => {
                    self.map = Some(map);
                    self.shown = None;
                    self.making = None;
                }
                Err(TryRecvError::Disconnected) => self.making = None,
                Err(TryRecvError::Empty) => ctx.request_repaint(),
            }
        }
        let across = ACROSS[self.across].0;
        let stale = self.map.as_ref().is_none_or(|m| {
            m.across != across
                || self.follows && m.middle.distance(at) * planet.radius > 0.12 * across
        });
        if stale && self.making.is_none() {
            let (send, receive) = channel();
            let planet = planet.clone();
            std::thread::spawn(move || {
                let _ = send.send(Map::of(&planet, at, across));
            });
            self.making = Some(receive);
        }
        let mut open = self.open;
        egui::Window::new("Erosion monitor")
            .open(&mut open)
            .default_pos([360.0, 80.0])
            .show(ctx, |ui| self.body(ctx, ui, planet, at));
        self.open = open;
    }

    fn body(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, planet: &Planet, at: DVec3) {
        ui.horizontal_wrapped(|ui| {
            for (k, (_, name)) in ACROSS.iter().enumerate() {
                ui.selectable_value(&mut self.across, k, *name);
            }
            ui.checkbox(&mut self.follows, "Follow me");
            if self.making.is_some() {
                ui.spinner();
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Show");
            for (by, name) in [
                (By::Most, "who did most"),
                (By::All, "all together"),
                (By::Rain, "rainfall"),
                (By::Plants, "plants"),
                (By::Hard, "hardness"),
            ] {
                ui.selectable_value(&mut self.by, by, name);
            }
        });
        let Some(map) = &self.map else {
            ui.label("Making the map...");
            return;
        };
        if self.shown.as_ref().is_none_or(|s| s.0 != self.by) {
            let bytes: Vec<u8> = map.picture(self.by).into_iter().flatten().collect();
            let image = ColorImage::from_rgb([SIDE, SIDE], &bytes);
            let options = egui::TextureOptions::NEAREST;
            self.shown = Some((self.by, ctx.load_texture("erosion", image, options)));
        }
        const SIZE: f32 = 384.0;
        let (area, touch) = ui.allocate_exact_size(vec2(SIZE, SIZE), Sense::click_and_drag());
        let painter = ui.painter_at(area);
        if let Some((_, texture)) = &self.shown {
            let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            painter.image(texture.id(), area, whole, Color32::WHITE);
        }
        let cell = SIZE / SIDE as f32;
        if let Some(p) = touch.interact_pointer_pos() {
            self.row = (((p.y - area.top()) / cell) as usize).min(SIDE - 1);
        }
        let line = area.top() + (self.row as f32 + 0.5) * cell;
        painter.hline(
            area.x_range(),
            line,
            Stroke::new(1.0, Color32::from_white_alpha(110)),
        );
        // Where the walker is.
        let frame = LocalFrame::on_sphere(map.middle, planet.radius);
        let off = (at - map.middle) * planet.radius;
        let scale = f64::from(SIZE) / map.across;
        let me = area.center()
            + vec2(
                (off.dot(frame.east) * scale) as f32,
                -(off.dot(frame.north) * scale) as f32,
            );
        painter.circle_stroke(me, 4.0, Stroke::new(2.0, Color32::WHITE));

        // The point under the mouse, else under the feet.
        let under = touch
            .hover_pos()
            .map(|p| {
                let (x, y) = ((p.x - area.left()) / cell, (p.y - area.top()) / cell);
                map.points[(y as usize).min(SIDE - 1) * SIDE + (x as usize).min(SIDE - 1)]
            })
            .unwrap_or_else(|| told(planet, at, map.across / SIDE as f64));
        self.cut(ui, map);
        table(ui, map, &under, &mut self.by, touch.hover_pos().is_some());
    }

    /// A cut through the land along the line: as it is, and as it was.
    fn cut(&self, ui: &mut egui::Ui, map: &Map) {
        let (area, _) = ui.allocate_exact_size(vec2(384.0, 90.0), Sense::hover());
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 2.0, Color32::from_gray(18));
        let row = &map.points[self.row * SIDE..(self.row + 1) * SIDE];
        let all = row.iter().flat_map(|t| [t.height, t.account.before]);
        let (low, high) = all.fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(v), h.max(v)));
        let tall = (high - low).max(1.0);
        let place = |k: usize, v: f64| {
            Pos2::new(
                area.left() + (k as f32 + 0.5) * area.width() / SIDE as f32,
                area.bottom() - 6.0 - ((v - low) / tall) as f32 * (area.height() - 18.0),
            )
        };
        let line = |of: &dyn Fn(&Told) -> f64, stroke: Stroke| {
            let points: Vec<Pos2> = row
                .iter()
                .enumerate()
                .map(|(k, t)| place(k, of(t)))
                .collect();
            painter.add(egui::Shape::line(points, stroke));
        };
        line(
            &|t| t.account.before,
            Stroke::new(1.0, Color32::from_rgb(150, 110, 90)),
        );
        line(
            &|t| t.height,
            Stroke::new(2.0, Color32::from_rgb(120, 210, 120)),
        );
        painter.text(
            area.left_top() + vec2(4.0, 2.0),
            egui::Align2::LEFT_TOP,
            format!("Cut along the line, {tall:.1} m from low to high. Green: now. Brown: before it wore."),
            egui::FontId::proportional(10.0),
            Color32::from_gray(190),
        );
    }
}

fn table(ui: &mut egui::Ui, map: &Map, under: &Told, by: &mut By, mouse: bool) {
    let h = &under.here;
    ui.label(format!(
        "{}: {:.1} m high, {:.0}\u{b0} steep",
        if mouse {
            "Under the mouse"
        } else {
            "Under your feet"
        },
        under.height,
        under.slope.atan().to_degrees()
    ));
    ui.label(format!(
        "Rain {:.0}%, {:.0}\u{b0}, plants hold {:.0}%, trees {:.0}%, rock {}",
        100.0 * h.rain,
        h.warmth,
        100.0 * h.plants,
        100.0 * h.trees,
        match h.hard {
            x if x < 0.3 => "soft",
            x if x < 0.6 => "middling",
            _ => "hard",
        }
    ));
    ui.label(format!(
        "How hard each works here: rain {:.2}, creep {:.2}, gullies {:.2}, wind {:.2}, dust {:.2}",
        rain_takes(h),
        creeps(h),
        gullies(h),
        loose_and_dry(h.rain),
        dust_lies(h)
    ));
    egui::Grid::new("agents")
        .striped(true)
        .spacing([14.0, 3.0])
        .show(ui, |ui| {
            for name in ["", "Here", "Taken, on average", "Laid, on average"] {
                ui.strong(name);
            }
            ui.end_row();
            for agent in Agent::ALL {
                let [r, g, b] = colour(agent);
                let name = egui::RichText::new(agent.name()).color(Color32::from_rgb(r, g, b));
                if ui
                    .selectable_label(*by == By::One(agent), name)
                    .on_hover_text("Click to colour the map by it")
                    .clicked()
                {
                    *by = By::One(agent);
                }
                let (taken, laid) = map.sums(agent);
                ui.monospace(format!("{:+8.2} m", under.account.of(agent)));
                ui.monospace(format!("{taken:8.2} m"));
                ui.monospace(format!("{laid:+8.2} m"));
                ui.end_row();
            }
        });
    let off = map.unaccounted();
    if off > 0.01 {
        ui.colored_label(
            Color32::from_rgb(240, 90, 80),
            format!(
                "UNACCOUNTED: {off:.2} m at the worst point. An agent does not tell all it does."
            ),
        );
    } else {
        ui.weak("Unaccounted: none. All that was taken and laid adds up to the ground.");
    }
}
