//! The laws monitor: what answers to gravity, wind, temperature and water,
//! and what does not.
//!
//! Nothing here is a claim. Each green number was measured a moment ago: a
//! law was changed and the thing was asked again (`tc_worldgen::laws`). Grey
//! is let off, with its reason; red is owed.

use egui::{Color32, RichText};
use tc_worldgen::laws::{EXCEPT, Law, Row, State, report};

pub struct LawsMonitor {
    pub open: bool,
    rows: Vec<Row>,
    only_red: bool,
}

impl Default for LawsMonitor {
    fn default() -> Self {
        Self {
            open: std::env::var("TC_LAWS").is_ok(),
            rows: Vec::new(),
            only_red: false,
        }
    }
}

const GREEN: Color32 = Color32::from_rgb(120, 205, 120);
const RED: Color32 = Color32::from_rgb(240, 96, 84);
const GREY: Color32 = Color32::from_gray(150);

impl LawsMonitor {
    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        if self.rows.is_empty() {
            self.rows = report();
        }
        let mut open = self.open;
        egui::Window::new("Laws monitor")
            .open(&mut open)
            .default_pos([360.0, 60.0])
            .default_height(560.0)
            .show(ctx, |ui| self.body(ui));
        self.open = open;
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let cells = || self.rows.iter().flat_map(|r| &r.laws);
        let count = |of: fn(&State) -> bool| cells().filter(|s| of(s)).count();
        let answers = count(|s| matches!(s, State::Measured(..)) && s.holds());
        let lets = count(|s| matches!(s, State::Except(_)));
        let red = count(|s| !s.holds());
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(GREEN, format!("{answers} answer"));
            ui.colored_label(GREY, format!("{lets} are excepted"));
            ui.colored_label(RED, format!("{red} do not answer yet"));
            ui.checkbox(&mut self.only_red, "Only those");
            if ui.button("Measure again").clicked() {
                self.rows = report();
            }
        });
        ui.label(format!(
            "Everything that stands is under gravity from the start. Let off: {}.",
            EXCEPT
                .map(|e| format!("{:?}", e.0).to_lowercase())
                .join(", ")
        ));
        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("laws")
                .striped(true)
                .spacing([16.0, 4.0])
                .show(ui, |ui| {
                    ui.strong("");
                    for law in Law::ALL {
                        ui.strong(law.name()).on_hover_text(law.trial());
                    }
                    ui.end_row();
                    for row in &self.rows {
                        if self.only_red && row.laws.iter().all(State::holds) {
                            continue;
                        }
                        ui.label(row.thing).on_hover_text(row.by);
                        for (law, state) in Law::ALL.iter().zip(&row.laws) {
                            cell(ui, row, *law, state);
                        }
                        ui.end_row();
                    }
                });
        });
    }
}

fn cell(ui: &mut egui::Ui, row: &Row, law: Law, state: &State) {
    let (text, colour, more) = match state {
        State::Measured(a, b) => (
            format!("{} > {}", short(*a), short(*b)),
            if state.holds() { GREEN } else { RED },
            format!("{}, at first and with {}", row.by, law.trial()),
        ),
        State::Except(why) => ("excepted".into(), GREY, (*why).to_string()),
        State::Owes(what) => ("NOT YET".into(), RED, (*what).to_string()),
    };
    ui.label(RichText::new(text).color(colour))
        .on_hover_text(more);
}

fn short(v: f64) -> String {
    match v.abs() {
        a if a >= 1000.0 => format!("{:.0} k", v / 1000.0),
        a if a >= 10.0 => format!("{v:.0}"),
        a if a >= 0.1 => format!("{v:.2}"),
        a if a < 1.0e-9 => "0".into(),
        _ => format!("{v:.4}"),
    }
}
