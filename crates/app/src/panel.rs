//! The debug panel.

use crate::stats::History;
use egui::{Color32, RichText, Stroke, pos2, vec2};
use tc_render::Precision;
use tc_worldgen::caves::Cause;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldKind {
    Planet,
    Test,
}

/// What the panel says about the world being shown.
pub enum WorldData {
    Planet {
        seed: u64,
        patches: usize,
        missing: usize,
        drawn: usize,
        /// How many are drawn, and in how many calls to the graphics card.
        plants: (usize, usize),
        spacing: Option<f64>,
        waves: f64,
        biome: String,
        weather: String,
        /// How firmly the ground below holds.
        ground: String,
        /// The beasts near by; empty if there are none.
        beasts: String,
        sky: Box<SkyData>,
    },
    Test {
        objects: usize,
    },
}

/// Sun, moon and tide where the camera is.
pub struct SkyData {
    pub day: i64,
    /// Hour by the sun: 12 is noon.
    pub hour: f64,
    pub moons: Vec<MoonNote>,
    pub waxing: bool,
    /// Metres above the average sea.
    pub tide: f64,
    pub rising: bool,
    /// Share of the sun that the moon leaves uncovered.
    pub daylight: f64,
}

/// What the panel says about one moon.
pub struct MoonNote {
    pub name: &'static str,
    pub lit: f64,
    pub up: bool,
    pub distance: f64,
    pub radius: f64,
    pub days: f64,
    /// Greatest tide it raises, in metres.
    pub tide: f64,
    /// Watts per square metre from its inside.
    pub heat: f64,
    /// We stand on it.
    pub here: bool,
    /// It can be stood on.
    pub open: bool,
}

pub struct PanelData<'a> {
    pub card: &'a str,
    pub card_memory: Option<u64>,
    pub backend: &'a str,
    pub driver: &'a str,
    pub size: (u32, u32),
    pub frame_times: &'a History,
    pub gpu_times: &'a History,
    pub process_memory: Option<u64>,
    pub graphics_memory: Option<u64>,
    pub height: f64,
    pub position: [f64; 3],
    pub speed_setting: f64,
    pub speed: f64,
    pub viewpoints: &'a [&'a str],
    pub world: WorldData,
}

/// The caves that one can ask to be taken to.
pub const CAVES: [(&str, Option<Cause>); 6] = [
    ("the nearest", None),
    ("limestone", Some(Cause::Water)),
    ("gypsum", Some(Cause::Below)),
    ("quartz", Some(Cause::Veins)),
    ("lava tube", Some(Cause::Lava)),
    ("frost", Some(Cause::Frost)),
];

/// Things the panel's controls can change.
pub struct Controls {
    pub precision: Precision,
    pub vsync: bool,
    pub viewpoint: Option<usize>,
    pub run_benchmark: bool,
    pub benchmark_memory: bool,
    pub erosion_monitor: bool,
    /// To see what answers to which law.
    pub tectonics_monitor: bool,
    pub laws_monitor: bool,
    /// To see who among the living answers to what.
    pub life_monitor: bool,
    pub congruence_monitor: bool,
    /// To see the deep caves cut open.
    pub cave_monitor: bool,
    /// The nearest fairy ring is asked for.
    pub ring_watch: bool,
    pub walking: bool,
    /// How loud the world is played, from 0 to 1.
    pub volume: f32,
    /// Whether a lamp shines under water where it is dark.
    pub lamp: bool,
    /// Metres per second.
    pub wind: f64,
    pub world: WorldKind,
    pub seed_text: String,
    pub new_seed: Option<u64>,
    /// Seconds of the world's time per second.
    pub time_speed: f64,
    /// Seconds of the world's time to jump ahead.
    pub skip: f64,
    pub first_morning: bool,
    pub sun_eclipse: bool,
    pub moon_eclipse: bool,
    /// Bring a rock of the belt down near by.
    pub fall: bool,
    /// Whether there are beasts.
    pub beasts: bool,
    /// Start over beside the gate.
    pub gate_start: bool,
    /// Asked the way to the gate; asked again, be taken there.
    pub gate: bool,
    /// The way has been told since the watcher was last taken anywhere.
    pub gate_told: bool,
    pub telescope: bool,
    /// The weather asked for around the camera.
    pub asked: tc_render::Asked,
    pub storm_watch: bool,
    /// To a volcano: 0 the nearest, 1 one by a shore, 2 one that is an island.
    pub volcano_watch: Option<u8>,
    /// Down to the world beneath, or back up.
    pub downward: Option<bool>,
    /// Whether one is there.
    pub is_below: bool,
    /// To a cave: its row in [`CAVES`].
    pub cave_watch: Option<u8>,
    /// Go to an eruption while it runs: 0 the soonest, 1 one with a storm
    /// over it.
    pub eruption_watch: Option<u8>,
    /// Where to go: to a moon by its number, or, with none, to the planet.
    pub travel: Option<Option<usize>>,
    /// Which art direction for colour and light.
    pub look: usize,
    /// The retro look: one of `tc_render::RETRO`, or none.
    pub retro: Option<usize>,

    /// Degrees from top to bottom through the telescope.
    pub telescope_view: f64,
    /// What the walker holds, and how he stands, in words.
    pub fight: String,
    /// What the last jump in time found.
    pub note: String,
}

pub fn distance(m: f64) -> String {
    match m.abs() {
        x if x < 10.0 => format!("{m:.2} m"),
        x if x < 1_000.0 => format!("{m:.0} m"),
        x if x < 100_000.0 => format!("{:.2} km", m / 1e3),
        _ => format!("{:.0} km", m / 1e3),
    }
}

fn mebibytes(b: Option<u64>) -> String {
    b.map_or("not available".into(), |b| format!("{} MB", b >> 20))
}

pub fn show(ctx: &egui::Context, d: &PanelData, c: &mut Controls) {
    egui::Window::new("TerraCognita  ·  Phase 1")
        .default_pos([12.0, 12.0])
        .resizable(false)
        .show(ctx, |ui| {
            ui.set_width(310.0);
            ui.label(RichText::new(d.card).strong());
            let memory = d.card_memory.map_or(String::new(), |b| {
                format!("  ·  {:.0} GB", b as f64 / f64::from(1 << 30))
            });
            ui.label(format!(
                "{}{memory}  ·  {} x {}",
                d.backend, d.size.0, d.size.1
            ));
            ui.label(RichText::new(d.driver).weak());
            ui.separator();

            if let Some(s) = d.frame_times.summary() {
                ui.label(format!("{:.0} frames per second", 1000.0 / s.mean));
                ui.label(format!(
                    "Frame: {:.2} ms, slowest 1%: {:.2} ms",
                    s.mean, s.slowest_1_percent
                ));
            }
            ui.label(match d.gpu_times.summary() {
                Some(s) => format!("Graphics card, scene only: {:.2} ms", s.mean),
                None => "Graphics card time: not available".into(),
            });
            graph(ui, d.frame_times);
            ui.separator();

            ui.label(format!("Height: {}", distance(d.height)));
            ui.label(format!(
                "Speed: {}/s of {}/s",
                distance(d.speed),
                distance(d.speed_setting)
            ));
            let [x, y, z] = d.position;
            ui.label(RichText::new(format!("From planet centre: {x:.2}, {y:.2}, {z:.2}")).weak());
            ui.label(format!(
                "Memory: {} program, {} graphics",
                mebibytes(d.process_memory),
                mebibytes(d.graphics_memory)
            ));
            ui.separator();

            ui.horizontal(|ui| {
                ui.selectable_value(&mut c.world, WorldKind::Planet, "Planet");
                ui.selectable_value(&mut c.world, WorldKind::Test, "Test scene");
            });
            match d.world {
                WorldData::Planet {
                    seed,
                    patches,
                    missing,
                    drawn,
                    plants,
                    spacing,
                    waves,
                    ref biome,
                    ref weather,
                    ref ground,
                    ref beasts,
                    ref sky,
                } => {
                    planet_controls(ui, c, seed);
                    ui.horizontal(|ui| {
                        ui.label("Retro (K)");
                        ui.selectable_value(&mut c.retro, None, "Off");
                        for (i, style) in tc_render::RETRO.iter().enumerate() {
                            if ui
                                .selectable_value(&mut c.retro, Some(i), style.name)
                                .clicked()
                            {
                                // Each style comes with the look made for it.
                                c.look = style.look;
                            }
                        }
                    });
                    egui::ComboBox::from_label("Look (L)")
                        .selected_text(tc_render::LOOKS[c.look].name)
                        .show_ui(ui, |ui| {
                            for (i, look) in tc_render::LOOKS.iter().enumerate() {
                                ui.selectable_value(&mut c.look, i, look.name);
                            }
                        });
                    ui.checkbox(&mut c.walking, "Walk, and swim (G)");
                    ui.checkbox(&mut c.lamp, "Lamp in dark water (F)");
                    ui.add(egui::Slider::new(&mut c.volume, 0.0..=1.0).fixed_decimals(2).text("Sound"));
                    ui.add(
                        egui::Slider::new(&mut c.wind, 0.0..=40.0)
                            .fixed_decimals(0)
                            .text("Wind, m/s"),
                    );
                    ui.label(format!(
                        "{}, waves of about {}",
                        sea_state(c.wind),
                        distance(waves)
                    ));
                    ui.label(format!("Below: {biome}"));
                    ui.label(weather);
                    if !ground.is_empty() {
                        ui.label(ground);
                    }
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut c.beasts, "Beasts");
                        if ui.button("Start by the wormhole").clicked() {
                            c.gate_start = true;
                        }
                    });
                    if !beasts.is_empty() {
                        ui.label(beasts);
                    }
                    ui.horizontal(|ui| {
                        let name = tc_render::Asked::ALL
                            .iter()
                            .find(|a| a.0 == c.asked)
                            .map_or("", |a| a.1);
                        egui::ComboBox::from_label("Weather here")
                            .selected_text(name)
                            .show_ui(ui, |ui| {
                                for (asked, name) in tc_render::Asked::ALL {
                                    ui.selectable_value(&mut c.asked, asked, name);
                                }
                            });
                        if ui.button("Go to the nearest storm").clicked() {
                            c.storm_watch = true;
                        }
                    });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Go to a volcano:");
                            for (which, name) in [(0, "nearest"), (1, "by a shore"), (2, "an island")] {
                                if ui.button(name).clicked() {
                                    c.volcano_watch = Some(which);
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("Go to a cave:");
                            for (which, name) in CAVES.iter().enumerate() {
                                if ui.button(name.0).clicked() {
                                    c.cave_watch = Some(which as u8);
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label("The world beneath:");
                            if c.is_below {
                                if ui.button("back up").clicked() {
                                    c.downward = Some(false);
                                }
                            } else if ui.button("go down").clicked() {
                                c.downward = Some(true);
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            if ui.button("Go to the nearest fairy ring").clicked() {
                                c.ring_watch = true;
                            }
                            ui.label("Go to an eruption:");
                            for (which, name) in [(0, "the soonest"), (1, "one in a storm")] {
                                if ui.button(name).clicked() {
                                    c.eruption_watch = Some(which);
                                }
                            }
                        });
                    ui.label(match spacing {
                        Some(s) => format!("Ground below: a point every {}", distance(s)),
                        None => "Ground below: being made".into(),
                    });
                    ui.label(format!(
                        "Patches: {drawn} drawn, {patches} kept, {missing} in the making\nPlants: {} drawn in {} calls",
                        plants.0, plants.1
                    ));
                    ui.collapsing("Where the ground's time goes", |ui| {
                        ui.horizontal(|ui| {
                            if ui.button("Count anew").clicked() {
                                tc_worldgen::stopwatch::run(true);
                            }
                            if ui.button("Stop").clicked() {
                                tc_worldgen::stopwatch::run(false);
                            }
                        });
                        ui.monospace(tc_worldgen::stopwatch::told());
                    });
                    ui.separator();
                    sky_controls(ui, c, sky);
                }
                WorldData::Test { objects } => {
                    ui.label(format!("Objects: {objects}"));
                    precision_control(ui, c);
                }
            }
            ui.separator();
            ui.checkbox(&mut c.vsync, "Match monitor refresh rate (V)");
            ui.horizontal_wrapped(|ui| {
                for (i, v) in d.viewpoints.iter().enumerate() {
                    if ui.button(format!("{}: {}", i + 1, v)).clicked() {
                        c.viewpoint = Some(i);
                    }
                }
            });
            if ui.button("Run benchmark (about 4 minutes)").clicked() {
                c.run_benchmark = true;
            }
            if ui.button("Laws monitor: what answers to physics, and what does not").clicked() {
                c.laws_monitor = true;
            }
            if ui.button("Life monitor: which animals answer to what, and what is missing").clicked() {
                c.life_monitor = true;
            }
            if ui.button("Congruence monitor: do the systems tell one story?").clicked() {
                c.congruence_monitor = true;
            }
            if ui.button("Cave monitor: deep caves cut open").clicked() {
                c.cave_monitor = true;
            }
            if ui.button("Tectonics monitor: world map, plates, and how it came to be").clicked() {
                c.tectonics_monitor = true;
            }
            if ui.button("Erosion monitor: what shapes the ground here").clicked() {
                c.erosion_monitor = true;
            }
            if ui.button("Benchmark memory: all runs so far").clicked() {
                c.benchmark_memory = true;
            }
            ui.collapsing("Controls", |ui| {
                for line in [
                    "Hold right mouse button: look around",
                    "W A S D: move",
                    "E / Q: up / down",
                    "Mouse wheel: faster / slower",
                    "Shift: five times faster",
                    "1 to 9 and 0: jump to a viewpoint",
                    "Z: telescope; the mouse wheel then brings things closer",
                    "L: next look (colour and light)",
                    "K: next retro style, or off",
                    "H: one hour later",
                    "G: walk and swim, or fly",
                    "F: lamp in dark water",
                    "X (walking): take up your weapon, or put it away",
                    "  C: next weapon;  N: human or lizardfolk",
                    "  Mouse: look around",
                    "  Hold left button: draw back; let go: strike or throw",
                    "  Moving the mouse as you press picks the side",
                    "  Hold right button: guard on the side you move to",
                    "Space: jump (walking) or rise (flying, swimming); Q: sink",
                    "T: planet or test scene",
                    "F1: hide this panel",
                    "F11: full screen",
                ] {
                    ui.label(line);
                }
            });
        });
}

fn moon_phase(lit: f64, waxing: bool) -> &'static str {
    match (lit, waxing) {
        (l, _) if l < 0.03 => "New moon",
        (l, _) if l > 0.97 => "Full moon",
        (l, true) if l < 0.45 => "Waxing crescent",
        (l, true) if l < 0.55 => "First quarter",
        (_, true) => "Waxing gibbous",
        (l, false) if l < 0.45 => "Waning crescent",
        (l, false) if l < 0.55 => "Last quarter",
        (_, false) => "Waning gibbous",
    }
}

fn sky_controls(ui: &mut egui::Ui, c: &mut Controls, sky: &SkyData) {
    let minutes = (sky.hour * 60.0).floor() as u32;
    let mut line = format!(
        "Day {}, {:02}:{:02} by the sun",
        sky.day,
        minutes / 60,
        minutes % 60
    );
    if sky.daylight < 0.995 {
        line += &format!("  ·  sun {:.0}% covered", 100.0 * (1.0 - sky.daylight));
    }
    ui.label(line);
    ui.add(
        egui::Slider::new(&mut c.time_speed, 0.0..=20_000.0)
            .logarithmic(true)
            .smallest_positive(1.0)
            .fixed_decimals(0)
            .text("Time, × real"),
    );
    ui.horizontal(|ui| {
        for (name, seconds) in [
            ("+1 hour", 3600.0),
            ("+6 hours", 21_600.0),
            ("+1 day", 86_400.0),
            ("+1 week", 604_800.0),
        ] {
            if ui.button(name).clicked() {
                c.skip += seconds;
            }
        }
    });
    ui.horizontal(|ui| {
        if ui.button("Eclipse of the sun").clicked() {
            c.sun_eclipse = true;
        }
        if ui.button("of the moon").clicked() {
            c.moon_eclipse = true;
        }
        if ui.button("First morning").clicked() {
            c.first_morning = true;
        }
        if ui.button("A rock falls").clicked() {
            c.fall = true;
        }
        if ui.button("Find the gate").clicked() {
            c.gate = true;
        }
    });
    if !c.fight.is_empty() {
        ui.label(&c.fight);
    }
    if !c.note.is_empty() {
        ui.colored_label(Color32::from_rgb(200, 190, 140), &c.note);
    }
    if let Some(m) = sky.moons.first().filter(|m| !m.here) {
        ui.label(format!(
            "{}: {}, {:.0}% lit, {}",
            capital(m.name),
            moon_phase(m.lit, sky.waxing),
            m.lit * 100.0,
            if m.up { "up" } else { "below the horizon" },
        ));
    }
    ui.label(format!(
        "Tide here: {:+.2} m, {}",
        sky.tide,
        if sky.rising { "rising" } else { "falling" }
    ));
    ui.checkbox(&mut c.telescope, "Telescope (Z), mouse wheel: closer");
    let on_moon = sky.moons.iter().any(|m| m.here);
    ui.horizontal(|ui| {
        for (i, m) in sky.moons.iter().enumerate() {
            if m.open && !m.here && ui.button(format!("Land on {}", m.name)).clicked() {
                c.travel = Some(Some(i));
            }
        }
        if on_moon && ui.button("Back to the planet").clicked() {
            c.travel = Some(None);
        }
    });
    ui.collapsing("The moons", |ui| {
        for m in &sky.moons {
            ui.strong(capital(m.name));
            if m.here {
                ui.label("You are standing on it");
                continue;
            }
            ui.label(format!(
                "{}, {:.0}% lit. {} away, {} across",
                if m.up { "Up" } else { "Below the horizon" },
                m.lit * 100.0,
                distance(m.distance),
                distance(m.radius * 2.0),
            ));
            ui.label(format!(
                "Once around in {:.1} days. Tide: up to {:.2} m. Heat: {:.1} times Earth's",
                m.days,
                m.tide,
                m.heat / 0.09
            ));
        }
    });
}

fn capital(name: &str) -> String {
    let mut letters = name.chars();
    letters
        .next()
        .map_or(String::new(), |c| c.to_uppercase().chain(letters).collect())
}

fn sea_state(wind: f64) -> &'static str {
    match wind {
        w if w < 2.0 => "Still water",
        w if w < 6.0 => "Gentle sea",
        w if w < 11.0 => "Lively sea",
        w if w < 17.0 => "Rough sea",
        w if w < 26.0 => "Storm",
        _ => "Hurricane",
    }
}

fn planet_controls(ui: &mut egui::Ui, c: &mut Controls, seed: u64) {
    ui.horizontal(|ui| {
        ui.label("Seed");
        let field = ui.add(egui::TextEdit::singleline(&mut c.seed_text).desired_width(120.0));
        let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if entered {
            // Words work too: each gives its own world.
            c.new_seed = Some(seed_from(&c.seed_text));
        }
        if ui.button("Random world").clicked() {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            // Short enough to write down.
            c.new_seed =
                Some(tc_worldgen::seed::mix(now.map_or(0, |d| d.as_nanos() as u64)) % 1_000_000);
        }
    });
    if c.new_seed == Some(seed) {
        c.new_seed = None;
    }
}

/// A number is used as it is. Anything else is turned into a number.
pub fn seed_from(text: &str) -> u64 {
    let text = text.trim();
    text.parse().unwrap_or_else(|_| {
        text.bytes()
            .fold(0, |h, b| tc_worldgen::seed::mix(h ^ u64::from(b)) >> 1)
    })
}

fn precision_control(ui: &mut egui::Ui, c: &mut Controls) {
    let mut naive = c.precision == Precision::Naive;
    ui.checkbox(&mut naive, "Show the precision problem (P)");
    c.precision = if naive {
        Precision::Naive
    } else {
        Precision::CameraRelative
    };
    if naive {
        ui.colored_label(
            Color32::from_rgb(230, 130, 110),
            "32-bit positions: move slowly near the small objects.",
        );
    }
}

/// Frame times as bars. The line marks 60 frames per second.
fn graph(ui: &mut egui::Ui, times: &History) {
    const TOP_MS: f32 = 33.3;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 2.0, Color32::from_black_alpha(110));
    let step = rect.width() / 240.0;
    let start = rect.right() - times.iter().len() as f32 * step;
    for (i, ms) in times.iter().enumerate() {
        let x = start + (i as f32 + 0.5) * step;
        let h = (ms / TOP_MS).min(1.0) * rect.height();
        let color = if ms <= 17.5 {
            Color32::from_rgb(110, 190, 175)
        } else {
            Color32::from_rgb(200, 90, 90)
        };
        p.line_segment(
            [pos2(x, rect.bottom()), pos2(x, rect.bottom() - h)],
            Stroke::new(step, color),
        );
    }
    let y = rect.bottom() - 16.67 / TOP_MS * rect.height();
    p.line_segment(
        [pos2(rect.left(), y), pos2(rect.right(), y)],
        Stroke::new(1.0, Color32::GRAY),
    );
}
