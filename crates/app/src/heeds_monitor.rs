//! The life monitor: who among the living answers to what goes on about them,
//! and who does not yet.
//!
//! Nothing here is a claim. Each "yes" was measured a moment ago, or is held by
//! a test whose name stands under the mouse (`tc_worldgen::heeds`). Grey need
//! not, with the reason; red is still to be wired; yellow nobody has read yet.

use egui::{Color32, RichText};
use tc_worldgen::heeds::{Matter, Row, State, counts, gaps_told, report};

pub struct HeedsMonitor {
    pub open: bool,
    rows: Vec<Row>,
    only_red: bool,
}

impl Default for HeedsMonitor {
    fn default() -> Self {
        Self {
            open: std::env::var("TC_LIFE").is_ok(),
            rows: Vec::new(),
            only_red: false,
        }
    }
}

const GREEN: Color32 = Color32::from_rgb(120, 205, 120);
const RED: Color32 = Color32::from_rgb(240, 96, 84);
const GREY: Color32 = Color32::from_gray(150);
const YELLOW: Color32 = Color32::from_rgb(216, 178, 74);

impl HeedsMonitor {
    pub fn show(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }
        if self.rows.is_empty() {
            self.rows = report();
        }
        let mut open = self.open;
        egui::Window::new("Life monitor: who answers to what")
            .open(&mut open)
            .default_pos([340.0, 80.0])
            .default_height(420.0)
            .show(ctx, |ui| self.body(ui));
        self.open = open;
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        let [yes, lets, owed, unread] = counts(&self.rows);
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(GREEN, format!("{yes} answer"));
            ui.colored_label(GREY, format!("{lets} need not"));
            ui.colored_label(RED, format!("{owed} do not yet"));
            ui.colored_label(YELLOW, format!("{unread} not looked into"));
            ui.checkbox(&mut self.only_red, "Only what is missing");
            if ui.button("Measure again").clicked() {
                self.rows = report();
            }
        });
        ui.label(gaps_told(&self.rows));
        ui.label("Hold the mouse over a word to read what stands behind it.");
        egui::ScrollArea::both().show(ui, |ui| {
            egui::Grid::new("heeds")
                .striped(true)
                .spacing([16.0, 4.0])
                .show(ui, |ui| {
                    ui.strong("");
                    for matter in Matter::ALL {
                        ui.strong(matter.name()).on_hover_text(matter.asks());
                    }
                    ui.end_row();
                    for row in &self.rows {
                        let missing = |s: &State| !s.holds();
                        if self.only_red && !row.cells.iter().any(missing) {
                            continue;
                        }
                        ui.label(row.who)
                            .on_hover_text(format!("Made in {}", row.made));
                        for cell in &row.cells {
                            let colour = match cell {
                                State::Except(_) => GREY,
                                State::Unread => YELLOW,
                                _ if cell.holds() => GREEN,
                                _ => RED,
                            };
                            let (word, more) = cell.told();
                            ui.label(RichText::new(word).color(colour))
                                .on_hover_text(more);
                        }
                        ui.end_row();
                    }
                });
        });
    }
}
