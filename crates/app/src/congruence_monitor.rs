//! The congruence monitor: do the systems of the world tell one story?
//!
//! Two systems are asked the same question about the same place
//! (`tc_worldgen::congruence`). Green where they agree, red where not.

use egui::{Color32, RichText};
use glam::DVec3;
use std::sync::mpsc::{Receiver, channel};
use tc_worldgen::Planet;
use tc_worldgen::congruence::{Check, of_cave, of_place};

type Told = (String, Vec<Check>);

pub struct CongruenceMonitor {
    pub open: bool,
    told: Vec<Told>,
    asked: Option<Receiver<Told>>,
    begun: bool,
    only_red: bool,
}

impl Default for CongruenceMonitor {
    fn default() -> Self {
        Self {
            open: std::env::var("TC_CONGRUENCE").is_ok(),
            told: Vec::new(),
            asked: None,
            begun: false,
            only_red: false,
        }
    }
}

const GREEN: Color32 = Color32::from_rgb(120, 205, 120);
const RED: Color32 = Color32::from_rgb(240, 96, 84);

impl CongruenceMonitor {
    /// Asks about where one stands, and about the caves nearest to it.
    fn ask(&mut self, planet: &Planet, at: DVec3) {
        self.told.clear();
        self.begun = true;
        let (tell, hear) = channel();
        self.asked = Some(hear);
        let planet = planet.clone();
        std::thread::spawn(move || {
            crate::platform::give_way();
            let here = of_place(&planet, at);
            if !planet.has_plates() || tell.send(("Here".into(), here)).is_err() {
                return;
            }
            let a = at.any_orthonormal_vector();
            let b = at.cross(a);
            let mut seen = std::collections::HashSet::new();
            let mut found = 0;
            for k in 0..60_000u32 {
                let (t, r) = (f64::from(k) * 2.399_963, 1250.0 * f64::from(k).sqrt());
                let to = (at + (a * t.cos() + b * t.sin()) * (r / planet.radius)).normalize();
                let id = Planet::cave_square(to);
                if !seen.insert(id) {
                    continue;
                }
                let Some(cave) = planet.cave_in(id).filter(|c| !c.halls.is_empty()) else {
                    continue;
                };
                let name = format!("{}, {:.0} km from here", cave.name(), r / 1000.0);
                found += 1;
                // (Whoever asked may have closed the window.)
                if tell.send((name, of_cave(&planet, &cave))).is_err() || found >= 3 {
                    return;
                }
            }
        });
    }

    pub fn show(&mut self, ctx: &egui::Context, planet: &Planet, at: DVec3) {
        if !self.open {
            self.asked = None;
            return;
        }
        if !self.begun {
            // (`TC_CONGRUENCE=x,y,z` asks about there.)
            let from: Vec<f64> = std::env::var("TC_CONGRUENCE")
                .unwrap_or_default()
                .split(',')
                .filter_map(|x| x.parse().ok())
                .collect();
            let from = match from[..] {
                [x, y, z] => DVec3::new(x, y, z).normalize(),
                _ => at,
            };
            self.ask(planet, from);
        }
        if let Some(hear) = &self.asked {
            self.told.extend(hear.try_iter());
            ctx.request_repaint_after(std::time::Duration::from_millis(300));
        }
        let mut open = self.open;
        egui::Window::new("Congruence monitor")
            .open(&mut open)
            .default_pos([340.0, 40.0])
            .default_size([760.0, 600.0])
            .show(ctx, |ui| self.body(ui, planet, at));
        self.open = open;
    }

    fn body(&mut self, ui: &mut egui::Ui, planet: &Planet, at: DVec3) {
        ui.horizontal_wrapped(|ui| {
            let all = || self.told.iter().flat_map(|t| &t.1);
            let good = all().filter(|c| c.holds).count();
            ui.colored_label(GREEN, format!("{good} agree"));
            ui.colored_label(RED, format!("{} do not", all().count() - good));
            ui.checkbox(&mut self.only_red, "Only those");
            if ui.button("Ask again, from here").clicked() {
                self.ask(planet, at);
            }
        });
        ui.label("One question, two answers. Some are measured on what is built; some show that two systems still go by one number.");
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (n, (name, checks)) in self.told.iter().enumerate() {
                ui.strong(name);
                egui::Grid::new(("congruence", n))
                    .striped(true)
                    .spacing([14.0, 3.0])
                    .show(ui, |ui| {
                        for c in checks {
                            if self.only_red && c.holds {
                                continue;
                            }
                            let colour = if c.holds { GREEN } else { RED };
                            ui.label(RichText::new(c.asks).color(colour));
                            for (who, what) in [c.one, c.other] {
                                ui.label(format!("{who}: {} {}", short(what), c.unit));
                            }
                            ui.end_row();
                        }
                    });
            }
        });
    }
}

fn short(v: f64) -> String {
    match v.abs() {
        a if a >= 100.0 => format!("{v:.0}"),
        a if a >= 10.0 => format!("{v:.1}"),
        _ => format!("{v:.2}"),
    }
}
