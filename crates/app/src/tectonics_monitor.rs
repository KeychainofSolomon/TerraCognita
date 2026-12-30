//! The tectonics monitor: a map of the whole world, how it came to be so, and
//! whether anything in it does not look grown.
//!
//! Nothing here is reckoned anew: maps, numbers and faults are those of
//! `tc_worldgen::tectonics`, the same that `--tectonics` writes to a page and
//! that the tests hold the world to. Worked out on threads of its own.

use egui::{Color32, ColorImage, Pos2, Rect, Sense, Stroke, TextureHandle, vec2};
use glam::DVec3;
use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_worldgen::Planet;
use tc_worldgen::tectonics::{self, Map, Report, View};

const WIDE: usize = 720;
/// What the land about the walker can be shown at, in kilometres across.
const NEAR: [(f64, &str); 4] = [
    (0.0, "whole world"),
    (4000.0, "4000 km"),
    (1000.0, "1000 km"),
    (200.0, "200 km"),
];

/// Something that is being worked out, or is there.
enum Made<T> {
    Not,
    Being(Receiver<Option<T>>),
    There(T),
    Never,
}

impl<T: Send + 'static> Made<T> {
    fn begin(&mut self, planet: &Planet, make: impl FnOnce(&Planet) -> Option<T> + Send + 'static) {
        let (send, receive) = channel();
        let planet = planet.clone();
        std::thread::spawn(move || {
            crate::platform::give_way();
            let _ = send.send(make(&planet));
        });
        *self = Made::Being(receive);
    }

    /// Whether it has just come in.
    fn look(&mut self) -> bool {
        let Made::Being(being) = self else {
            return false;
        };
        match being.try_recv() {
            Ok(Some(made)) => *self = Made::There(made),
            Ok(None) | Err(TryRecvError::Disconnected) => *self = Made::Never,
            Err(TryRecvError::Empty) => return false,
        }
        true
    }

    fn there(&self) -> Option<&T> {
        match self {
            Made::There(t) => Some(t),
            _ => None,
        }
    }
}

/// The world at one time, ready to be shown, and what happened until then.
struct Then {
    when: f64,
    picture: Vec<[u8; 3]>,
}

struct Past {
    all: Vec<Then>,
    events: Vec<(f64, &'static str)>,
}

pub struct Monitor {
    pub open: bool,
    near: usize,
    view: View,
    /// Which time is shown: none for today.
    time: Option<usize>,
    /// The seed that all below belongs to, and where the near map was made.
    of: Option<(u64, u64)>,
    middle: DVec3,
    map: Made<Map>,
    report: Made<Report>,
    past: Made<Past>,
    shown: Option<((View, Option<usize>), TextureHandle)>,
}

impl Default for Monitor {
    fn default() -> Self {
        Self {
            open: std::env::var("TC_TECTONICS").is_ok(),
            near: 0,
            view: View::Land,
            time: None,
            of: None,
            middle: DVec3::Y,
            map: Made::Not,
            report: Made::Not,
            past: Made::Not,
            shown: None,
        }
    }
}

impl Monitor {
    /// `at`: the direction of the walker.
    pub fn show(&mut self, ctx: &egui::Context, planet: &Planet, at: DVec3) {
        if !self.open {
            return;
        }
        let world = (planet.seed, planet.sea.to_bits());
        if self.of != Some(world) {
            *self = Self {
                open: true,
                near: self.near,
                view: self.view,
                of: Some(world),
                ..Self::default()
            };
        }
        let across = NEAR[self.near].0 * 1000.0;
        if across > 0.0
            && self.map.there().is_some()
            && self.middle.distance(at) * planet.radius > 0.2 * across
        {
            self.map = Made::Not;
        }
        if matches!(self.map, Made::Not) {
            self.middle = at;
            self.map.begin(planet, move |p| {
                if across > 0.0 {
                    Map::about(p, at, across, WIDE / 2)
                } else {
                    Map::of(p, WIDE)
                }
            });
        }
        if self.map.look() {
            self.shown = None;
        }
        self.report.look();
        self.past.look();
        let mut open = self.open;
        egui::Window::new("Tectonics monitor")
            .open(&mut open)
            .default_pos([340.0, 60.0])
            .show(ctx, |ui| self.body(ctx, ui, planet, at));
        self.open = open;
    }

    fn body(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, planet: &Planet, at: DVec3) {
        if planet.plates().is_none() {
            ui.label("This body has no plates. Its shell is one piece.");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for (k, (_, name)) in NEAR.iter().enumerate() {
                if ui.selectable_label(self.near == k, *name).clicked() && self.near != k {
                    self.near = k;
                    self.time = None;
                    self.map = Made::Not;
                    self.shown = None;
                }
            }
            if matches!(self.map, Made::Being(_)) {
                ui.spinner();
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Show");
            for view in View::ALL {
                if ui
                    .selectable_label(self.view == view && self.time.is_none(), view.name())
                    .clicked()
                {
                    self.view = view;
                    self.time = None;
                }
            }
        });
        let picked = self.picture(ctx, ui, planet, at);
        ui.weak(if self.time.is_some() {
            "Land and its ranges, sea floor (the darker the older), and the edges of plates in red."
        } else {
            self.view.legend()
        });
        self.times(ctx, ui, planet);
        ui.separator();
        let (place, whose) = match picked {
            Some(p) => (p, "Today, under the mouse"),
            None => (at, "Today, under your feet"),
        };
        ui.strong(format!("{whose}: {}", tectonics::place(place)));
        egui::Grid::new("plates here")
            .spacing([12.0, 2.0])
            .show(ui, |ui| {
                for (what, is) in tectonics::here(planet, place) {
                    ui.weak(what);
                    ui.label(is);
                    ui.end_row();
                }
            });
        ui.separator();
        self.numbers(ctx, ui, planet);
    }

    /// The map, and the place under the mouse if it is on it.
    fn picture(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        planet: &Planet,
        at: DVec3,
    ) -> Option<DVec3> {
        let whole = self.near == 0;
        let size = if whole {
            vec2(WIDE as f32, WIDE as f32 * 0.5)
        } else {
            vec2(WIDE as f32 * 0.5, WIDE as f32 * 0.5)
        };
        let (area, touch) = ui.allocate_exact_size(size, Sense::hover());
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 2.0, Color32::from_gray(18));
        let key = (self.view, self.time);
        if self.shown.as_ref().is_none_or(|s| s.0 != key) {
            let then = self
                .time
                .and_then(|k| self.past.there()?.all.get(k).map(|t| t.picture.clone()));
            let made = then
                .map(|p| (WIDE, p))
                .or_else(|| self.map.there().map(|m| (m.wide, m.picture(self.view))));
            if let Some((wide, picture)) = made {
                let image =
                    ColorImage::from_rgb([wide, picture.len() / wide], picture.as_flattened());
                let options = egui::TextureOptions::NEAREST;
                self.shown = Some((key, ctx.load_texture("tectonics", image, options)));
            }
        }
        match &self.shown {
            Some((_, texture)) => {
                let all = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                painter.image(texture.id(), area, all, Color32::WHITE);
            }
            None => {
                painter.text(
                    area.center(),
                    egui::Align2::CENTER_CENTER,
                    "Drawing the world...",
                    egui::FontId::proportional(16.0),
                    Color32::from_gray(190),
                );
            }
        }
        // Between a direction and a place on the picture, both ways.
        let north = (DVec3::Y - self.middle * self.middle.y).normalize_or(DVec3::X);
        let east = north.cross(self.middle);
        let across = NEAR[self.near].0 * 1000.0 / planet.radius;
        let on = |p: DVec3| {
            let (x, y) = if whole {
                tectonics::on_sheet(p)
            } else {
                let off = p - self.middle;
                (0.5 + off.dot(east) / across, 0.5 - off.dot(north) / across)
            };
            area.min + vec2(x as f32 * area.width(), y as f32 * area.height())
        };
        painter.circle_stroke(on(at), 4.0, Stroke::new(2.0, Color32::WHITE));
        painter.circle_stroke(on(at), 5.5, Stroke::new(1.0, Color32::BLACK));
        if self.time.is_none()
            && whole
            && let Some(report) = self.report.there()
        {
            for fault in report.faults.iter().filter(|f| !f.fine()) {
                if let Some(p) = fault.at {
                    painter.circle_stroke(
                        on(p),
                        7.0,
                        Stroke::new(1.5, Color32::from_rgb(255, 80, 200)),
                    );
                }
            }
        }
        let mouse = touch.hover_pos()?;
        let (x, y) = (
            f64::from((mouse.x - area.left()) / area.width()),
            f64::from((mouse.y - area.top()) / area.height()),
        );
        self.time.is_none().then(|| {
            if whole {
                tectonics::direction(x, y)
            } else {
                (self.middle + (east * (x - 0.5) - north * (y - 0.5)) * across).normalize()
            }
        })
    }

    /// The way from the one continent to today.
    fn times(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, planet: &Planet) {
        match &self.past {
            Made::Not => {
                if ui
                    .button("Work out how it came to be so (some seconds)")
                    .clicked()
                {
                    self.past.begin(planet, |p| {
                        let history = p.plates()?.history();
                        Some(Past {
                            all: (history.pictures.iter())
                                .map(|then| Then {
                                    when: then.when,
                                    picture: tectonics::picture_of(then, WIDE),
                                })
                                .collect(),
                            events: (history.events.iter())
                                .map(|(when, what)| (*when, tectonics::tell(*what)))
                                .collect(),
                        })
                    });
                }
            }
            Made::Being(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Going back 256 million years...");
                });
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
            Made::Never => {}
            Made::There(past) => {
                let last = past.all.len().saturating_sub(1);
                let mut k = self.time.unwrap_or(last);
                ui.horizontal(|ui| {
                    ui.spacing_mut().slider_width = 420.0;
                    let slider = egui::Slider::new(&mut k, 0..=last).show_value(false);
                    if ui.add(slider).changed() {
                        self.time = Some(k);
                        self.near = 0;
                    }
                    if self.time.is_some() && ui.button("Today").clicked() {
                        self.time = None;
                    }
                });
                let when = past.all.get(k).map_or(0.0, |t| t.when);
                ui.label(match self.time {
                    Some(_) if when < -0.5 => format!("{:.0} million years ago", -when),
                    _ => "Today. Drag the slider to go back.".into(),
                });
                if self.time.is_some() {
                    let told =
                        (past.events.iter()).filter(|(t, _)| (when - 16.0..=when).contains(t));
                    // What happened more than once is told once, with how often.
                    let mut often: Vec<(&str, usize)> = Vec::new();
                    for (_, what) in told {
                        match often.iter_mut().find(|(w, _)| w == what) {
                            Some(same) => same.1 += 1,
                            None => often.push((what, 1)),
                        }
                    }
                    let told: Vec<String> = (often.iter())
                        .map(|(what, n)| match n {
                            1 => (*what).to_string(),
                            n => format!("{what} ({n} times)"),
                        })
                        .collect();
                    ui.weak(if k == 0 {
                        "Nearly all land is one, with one ocean round it.".into()
                    } else if told.is_empty() {
                        "Nothing great in these 16 million years.".into()
                    } else {
                        told.join(". ")
                    });
                }
            }
        }
    }

    fn numbers(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, planet: &Planet) {
        let report = match &self.report {
            Made::Not => {
                if ui
                    .button("Measure this world against the Earth (some seconds)")
                    .clicked()
                {
                    self.report.begin(planet, Report::of);
                }
                return;
            }
            Made::Being(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Measuring...");
                });
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
                return;
            }
            Made::Never => return,
            Made::There(report) => report,
        };
        let (good, bad) = (
            Color32::from_rgb(130, 200, 130),
            Color32::from_rgb(240, 150, 80),
        );
        egui::ScrollArea::vertical()
            .max_height(260.0)
            .show(ui, |ui| {
                egui::Grid::new("against the earth")
                    .striped(true)
                    .spacing([14.0, 2.0])
                    .show(ui, |ui| {
                        for name in ["", "Here", "Earth", "Looks right between", ""] {
                            ui.strong(name);
                        }
                        ui.end_row();
                        for l in &report.lines {
                            ui.label(l.what);
                            let colour = if l.fits() { good } else { bad };
                            ui.colored_label(colour, format!("{:.1}", l.is));
                            ui.label(format!("{:.1}", l.earth));
                            ui.label(format!("{} and {}", l.range.0, l.range.1));
                            ui.weak(l.unit);
                            ui.end_row();
                        }
                    });
                ui.strong("Shapes that do not look grown");
                for f in &report.faults {
                    let colour = if f.fine() { good } else { bad };
                    let place = f.at.map_or(String::new(), |p| {
                        format!(", worst at {}", tectonics::place(p))
                    });
                    ui.colored_label(
                        colour,
                        format!(
                            "{}: {:.1} {} (at most {}){place}",
                            f.what, f.is, f.unit, f.most
                        ),
                    )
                    .on_hover_text(f.why);
                }
                ui.strong("Old volcanoes");
                let told: Vec<String> = (report.fires.iter())
                    .map(|(stage, n)| format!("{n} {}", stage.name()))
                    .collect();
                ui.label(told.join(", "));
            });
    }
}

// ---- The page that `--tectonics` writes.

fn png_of(wide: usize, picture: &[[u8; 3]]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut png = png::Encoder::new(&mut out, wide as u32, (picture.len() / wide) as u32);
    png.set_color(png::ColorType::Rgb);
    let mut writer = png.write_header().map_err(|e| e.to_string())?;
    writer
        .write_image_data(picture.as_flattened())
        .map_err(|e| e.to_string())?;
    writer.finish().map_err(|e| e.to_string())?;
    Ok(out)
}

/// Measures a world, draws it, and writes a page about it into a folder; and
/// adds a line to the list of all runs, so that a change can be seen.
pub fn write(planet: &Planet, folder: &Path) -> Result<String, String> {
    let failed = |e: std::io::Error| format!("The page could not be written: {e}");
    let report = Report::of(planet).ok_or("This world has no plates.")?;
    let map = Map::of(planet, 1440).ok_or("This world has no plates.")?;
    let history = planet
        .plates()
        .ok_or("This world has no plates.")?
        .history();
    std::fs::create_dir_all(folder).map_err(failed)?;
    let save = |name: &str, bytes: &[u8]| std::fs::write(folder.join(name), bytes).map_err(failed);
    for (k, view) in View::ALL.into_iter().enumerate() {
        save(
            &format!("map-{k}.png"),
            &png_of(map.wide, &map.picture(view))?,
        )?;
    }
    for (k, then) in history.pictures.iter().enumerate() {
        let picture = tectonics::picture_of(then, 1000);
        save(&format!("then-{k:02}.png"), &png_of(1000, &picture)?)?;
    }

    if let Some((wide, coasts)) = tectonics::sheet_of_coasts(planet, &report.coasts) {
        save("coasts.png", &png_of(wide, &coasts)?)?;
    }

    // The list of all runs, and the one before this of the same world.
    let list = folder.join("all-runs.csv");
    let before = std::fs::read_to_string(&list).unwrap_or_default();
    let head = std::iter::once("version,world,shapes to look at".to_string())
        .chain(report.lines.iter().map(|l| l.what.replace(',', "")))
        .collect::<Vec<_>>()
        .join(",");
    let faults = report.faults.iter().filter(|f| !f.fine()).count();
    let own = std::iter::once(format!(
        "{},{},{faults}",
        tc_worldgen::GENERATOR_VERSION,
        planet.seed
    ))
    .chain(report.lines.iter().map(|l| format!("{:.2}", l.is)))
    .collect::<Vec<_>>()
    .join(",");
    let same_columns = before.lines().next() == Some(&head);
    let last: Option<Vec<f64>> = same_columns
        .then(|| {
            before
                .lines()
                .skip(1)
                .filter(|l| l.split(',').nth(1) == Some(&planet.seed.to_string()))
                .last()
        })
        .flatten()
        .map(|l| {
            l.split(',')
                .skip(3)
                .filter_map(|v| v.parse().ok())
                .collect()
        });
    let mut runs = if same_columns { before } else { head + "\n" };
    runs += &own;
    runs.push('\n');
    std::fs::write(&list, runs).map_err(failed)?;

    save(
        "tectonics.html",
        page(planet, &report, &history, last.as_deref()).as_bytes(),
    )?;
    Ok(report.text())
}

fn page(
    planet: &Planet,
    report: &Report,
    history: &tc_worldgen::drift::Today,
    last: Option<&[f64]>,
) -> String {
    let rows: String = (report.lines.iter().enumerate())
        .map(|(k, l)| {
            let change = last
                .and_then(|v| v.get(k))
                .map(|was| l.is - was)
                .filter(|by| by.abs() >= 0.05)
                .map_or(String::new(), |by| format!("{by:+.1}"));
            format!(
                "<tr class={}><td>{}<td>{:.1}<td>{:.1}<td>{} to {}<td>{}<td>{change}",
                if l.fits() { "ok" } else { "off" },
                l.what,
                l.is,
                l.earth,
                l.range.0,
                l.range.1,
                l.unit
            )
        })
        .collect();
    let faults: String = (report.faults.iter())
        .map(|f| {
            let at = f.at.map_or(String::new(), |p| {
                format!("worst at {}", tectonics::place(p))
            });
            format!(
                "<tr class={}><td>{}<br><small>{}</small><td>{:.1}<td>{} {}<td>{at}",
                if f.fine() { "ok" } else { "off" },
                f.what,
                f.why,
                f.is,
                f.most,
                f.unit
            )
        })
        .collect();
    let fires: Vec<String> = (report.fires.iter())
        .map(|(stage, n)| format!("{n} {}", stage.name()))
        .collect();
    let views: String = (View::ALL.iter().enumerate())
        .map(|(k, v)| {
            format!(
                "<button data-k={k} data-l=\"{}\">{}</button>",
                v.legend(),
                v.name()
            )
        })
        .collect();
    let times: Vec<String> = history
        .pictures
        .iter()
        .map(|p| format!("{:.0}", -p.when))
        .collect();
    let events: Vec<String> = (history.events.iter())
        .map(|(t, e)| format!("[{:.0},\"{}\"]", -t, tectonics::tell(*e)))
        .collect();
    include_str!("tectonics.html")
        .replace("{seed}", &planet.seed.to_string())
        .replace("{version}", &tc_worldgen::GENERATOR_VERSION.to_string())
        .replace("{views}", &views)
        .replace("{rows}", &rows)
        .replace("{faults}", &faults)
        .replace("{fires}", &fires.join(", "))
        .replace("{times}", &times.join(","))
        .replace("{events}", &events.join(","))
}
