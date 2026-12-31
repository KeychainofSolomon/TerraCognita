//! The star chart: what the stars over one tell of the way.
//!
//! Key J, or the button in the panel. It names the stars that stand over the walker now, tells
//! how high each is and in which direction, how the poles of the sky are found, and
//! where one is by the heights of the highest. And, if one asks for it, it draws the
//! figures and their names into the sky: to learn them by. All of it is reckoned in
//! `tc_worldgen::heavens::stars`; what is seen in the sky is the same stars.

use egui::{Align2, Color32, FontId, Pos2, Stroke};
use glam::DVec3;
use tc_render::View;
use tc_worldgen::heavens::Heavens;
use tc_worldgen::heavens::stars::{Course, Guide, Stars, course, place_by, seen};

const LINE: Color32 = Color32::from_rgba_premultiplied(112, 130, 176, 150);
const NAME: Color32 = Color32::from_rgb(188, 204, 240);
const FIGURE: Color32 = Color32::from_rgb(236, 200, 140);

/// The sixteen winds.
pub fn wind(bearing: f64) -> &'static str {
    const WINDS: [&str; 16] = [
        "N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW",
        "NW", "NNW",
    ];
    WINDS[(bearing / 22.5).round() as usize % 16]
}

pub struct StarChart {
    pub open: bool,
    /// Whether the figures are drawn into the sky.
    pub drawn: bool,
    /// Degrees that the picture is high, as it was last drawn.
    pub fov: f32,
}

impl Default for StarChart {
    /// (`TC_STARS=1` opens it at the start, with the figures drawn.)
    fn default() -> Self {
        let asked = std::env::var_os("TC_STARS").is_some();
        Self {
            open: asked,
            drawn: asked,
            fov: 60.0,
        }
    }
}

/// What the chart needs to know of the world.
pub struct Over<'a> {
    pub heavens: &'a Heavens,
    pub clock: f64,
    pub up: DVec3,
    /// Whether it is dark enough for stars: the sine of the sun's height.
    pub sun: f64,
    /// Whether this sky is the one that the chart tells of.
    pub charted: bool,
    pub view: View,
}

/// Where a direction lies in the picture, from 0 to 1 across and down; nothing if it is
/// behind the eye.
pub fn in_picture(view: &View, aspect: f64, to: DVec3) -> Option<[f64; 2]> {
    let right = view.forward.cross(view.up).normalize();
    let up = right.cross(view.forward);
    let deep = to.dot(view.forward);
    if deep < 0.05 {
        return None;
    }
    let tall = (f64::from(view.fov_y) * 0.5).tan();
    let x = to.dot(right) / (deep * tall * aspect);
    let y = to.dot(up) / (deep * tall);
    Some([0.5 + 0.5 * x, 0.5 - 0.5 * y])
}

/// How a pole is found, in words.
fn way_to(stars: &Stars, guide: &Guide, north: bool) -> String {
    let side = if north { "north" } else { "south" };
    let mut told = format!(
        "Go from {} to {} and on, {:.1} times as far again: there is the {side} pole of the sky.",
        stars.name(guide.from),
        stars.name(guide.to),
        guide.times
    );
    if let Some(k) = guide.star {
        told += &format!(
            " {} stands by it and hardly moves.",
            capital(&stars.name(k))
        );
    }
    told
}

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or(String::new(), |c| c.to_uppercase().chain(letters).collect())
}

impl StarChart {
    pub fn show(&mut self, ctx: &egui::Context, over: &Over) {
        if self.drawn && over.charted && over.sun < -0.10 {
            figures(ctx, over);
        }
        if !self.open {
            return;
        }
        let mut open = self.open;
        egui::Window::new("Star chart")
            .open(&mut open)
            .default_pos([340.0, 40.0])
            .default_size([560.0, 560.0])
            .show(ctx, |ui| self.body(ui, over));
        self.open = open;
    }

    fn body(&mut self, ui: &mut egui::Ui, over: &Over) {
        if !over.charted {
            ui.label("This sky has no chart: there is none but the planet's.");
            return;
        }
        ui.checkbox(
            &mut self.drawn,
            "Draw the figures and names into the night sky",
        );
        let stars = &over.heavens.stars;
        let latitude = over.up.y.clamp(-1.0, 1.0).asin().to_degrees();
        let half = if latitude >= 0.0 { "north" } else { "south" };
        ui.separator();
        ui.strong("How far north or south");
        ui.label(format!(
            "The pole of the sky stands as many degrees over the horizon as you are from the equator. Here the {half} pole is up, {:.1} degrees high.",
            latitude.abs()
        ));
        for (guide, north) in [(&stars.north, true), (&stars.south, false)] {
            if north == (latitude >= 0.0) || latitude.abs() < 8.0 {
                ui.label(way_to(stars, guide, north));
            }
        }
        // The brightest that are well up.
        let up_now: Vec<(usize, DVec3, f64, f64)> = (0..stars.all.len().min(150))
            .filter(|k| stars.all[*k].name.is_some() || stars.all[*k].figure.is_some())
            .map(|k| {
                let to = over.heavens.star_at(&stars.all[k], over.clock);
                let (high, bearing) = seen(over.up, to);
                (k, to, high, bearing)
            })
            .collect();
        ui.separator();
        ui.strong("Where you are, by the heights of stars");
        let sights: Vec<(DVec3, f64)> = (up_now.iter())
            .filter(|s| (20.0..75.0).contains(&s.2))
            .take(5)
            .map(|s| (s.1, s.2))
            .collect();
        if let Some(found) = place_by(&sights) {
            let north = found.y.asin().to_degrees();
            let east = found.x.atan2(found.z).to_degrees();
            let side = |v: f64, a: &str, b: &str| {
                format!("{:.2} degrees {}", v.abs(), if v >= 0.0 { a } else { b })
            };
            ui.label(format!(
                "From the {} brightest that stand well: {}, {}. (That takes a clock: the sky turns a degree in {:.0} seconds of the world's time.)",
                sights.len(),
                side(north, "north", "south"),
                side(east, "east", "west"),
                over.heavens.settings.day / 360.0
            ));
        }
        ui.separator();
        ui.strong("A compass of stars");
        ui.label("A star rises at the same point of the horizon every night of the year, and sets at the same point. These rise or set next, by the world's own time:");
        let mut soon: Vec<(f64, String)> = Vec::new();
        for (k, _, high, _) in &up_now {
            let star = &stars.all[*k];
            let Course::Rises {
                at, sets, share, ..
            } = course(star.north(), latitude)
            else {
                continue;
            };
            let Some(rise) = over.heavens.next_rise(star, over.up, over.clock) else {
                continue;
            };
            let day = over.heavens.settings.day;
            let name = capital(&stars.name(*k));
            if *high < 0.0 {
                soon.push((
                    rise,
                    format!("{name} rises in the {} ({at:.0} degrees)", wind(at)),
                ));
            } else {
                let left = (rise + share * day).rem_euclid(day);
                soon.push((
                    left,
                    format!("{name} sets in the {} ({sets:.0} degrees)", wind(sets)),
                ));
            }
        }
        soon.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (wait, told) in soon.iter().take(6) {
            ui.label(match (wait / 60.0).round() {
                m if m < 1.0 => format!("now: {told}"),
                1.0 => format!("in a minute: {told}"),
                m => format!("in {m:.0} minutes: {told}"),
            });
        }
        ui.separator();
        ui.strong(if over.sun < -0.10 {
            "Over you now, brightest first"
        } else {
            "Over you now, behind the light of day"
        });
        egui::ScrollArea::vertical()
            .max_height(220.0)
            .show(ui, |ui| {
                egui::Grid::new("stars")
                    .striped(true)
                    .spacing([16.0, 3.0])
                    .show(ui, |ui| {
                        for (k, _, high, bearing) in up_now.iter().filter(|s| s.2 > 0.0).take(40) {
                            let star = &stars.all[*k];
                            ui.label(capital(&stars.name(*k)));
                            ui.label((star.figure).map_or(String::new(), |f| {
                                format!("the {}", stars.figures[f].name)
                            }));
                            ui.label(star.colour());
                            ui.label(format!("{high:.0} degrees high"));
                            ui.label(format!("{} ({bearing:.0})", wind(*bearing)));
                            ui.end_row();
                        }
                    });
            });
    }
}

/// The figures, over the picture of the sky.
fn figures(ctx: &egui::Context, over: &Over) {
    let room = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::background());
    let stars = &over.heavens.stars;
    let aspect = f64::from(room.width() / room.height());
    let lies = |k: usize| -> Option<Pos2> {
        let to = over.heavens.star_at(&stars.all[k], over.clock);
        if to.dot(over.up) < 0.0 {
            return None;
        }
        let [x, y] = in_picture(&over.view, aspect, to)?;
        ((-0.3..1.3).contains(&x) && (-0.3..1.3).contains(&y)).then(|| {
            Pos2::new(
                room.left() + room.width() * x as f32,
                room.top() + room.height() * y as f32,
            )
        })
    };
    for figure in &stars.figures {
        for (a, b) in &figure.lines {
            let (Some(a), Some(b)) = (lies(*a), lies(*b)) else {
                continue;
            };
            // (Not into the stars themselves.)
            let way = (b - a).normalized() * 7.0;
            if a.distance(b) > 18.0 {
                painter.line_segment([a + way, b - way], Stroke::new(1.2, LINE));
            }
        }
        let seen: Vec<Pos2> = figure.stars.iter().filter_map(|s| lies(*s)).collect();
        if seen.len() * 2 > figure.stars.len() {
            let sum = seen.iter().fold(egui::Vec2::ZERO, |v, p| v + p.to_vec2());
            let low = seen.iter().map(|p| p.y).fold(f32::MIN, f32::max);
            let at = Pos2::new(sum.x / seen.len() as f32, low + 16.0);
            painter.text(
                at,
                Align2::CENTER_CENTER,
                format!("the {}", figure.name),
                FontId::proportional(15.0),
                FIGURE,
            );
        }
    }
    for (k, star) in stars.all.iter().enumerate() {
        if let (Some(name), Some(at)) = (&star.name, lies(k)) {
            painter.text(
                at + egui::vec2(8.0, -8.0),
                Align2::LEFT_BOTTOM,
                name,
                FontId::proportional(12.0),
                NAME,
            );
        }
    }
}
