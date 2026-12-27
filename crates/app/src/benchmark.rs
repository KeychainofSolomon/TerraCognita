//! Compares Direct3D 12 and Vulkan on the same journey over the planet:
//! landing from orbit, driving, and flying low.
//!
//! Each one runs in its own process, so neither can influence the other.

use crate::camera::{Camera, EYE_HEIGHT};

use crate::config::Config;
use crate::planet::PlanetWorld;
use crate::stats::Summary;
use std::path::Path;
use tc_coords::LocalFrame;
use tc_render::{Gpu, WAYS};

/// Every run draws exactly this many pixels, or the results cannot be compared.
pub const SIZE: (u32, u32) = (1600, 900);
/// How often a run starts over because its window changed size.
pub const MAX_RESTARTS: u32 = 5;
pub const WARM_UP_SECONDS: f64 = 2.0;
pub const RESULT_FILE: &str = "benchmark-results.txt";
/// How a result begins, before the report itself.
const COMPARED: &str = "How this run stands against the last";

/// Name, and the share of the journey at which each part ends.
pub const PARTS: [(&str, f64); 5] = [
    ("Landing from 3000 km", 0.4),
    ("Car, 130 km/h", 0.7),
    ("Low jet, 1000 km/h", 1.0),
    ("Stormy sea, wind 20 m/s", f64::MAX),
    ("Round an eruption: lava, ash, weather", f64::MAX),
];

/// The part round an eruption. Like the sea's it starts somewhere else,
/// after a pause to load; and at another time, when a volcano is erupting
/// and, if the world has such a moment, a storm stands over it.
pub const FIRE: usize = 4;
/// Length of that part compared to the journey.
pub const FIRE_SHARE: f64 = 0.35;
/// How many times as fast as in truth the world's time runs round the
/// eruption: at its true pace, as someone playing would stand there.
pub const FIRE_SPEED: f64 = 1.0;

/// An eruption to measure by: where its vent is, and the world's time, in
/// seconds, at a moment while it runs. Of the eruptions to come on land
/// the soonest that has a storm over it at some moment; failing that, the
/// soonest, ten hours in. Nothing is made to happen that the world would
/// not do by itself: the moment is chosen, not the weather.
pub fn eruption(world: &PlanetWorld, in_a_storm: bool) -> Option<(glam::DVec3, f64, bool)> {
    const YEAR: f64 = 31_557_600.0;
    let planet = &world.planet;
    let mut coming: Vec<_> = planet
        .flows()?
        .coming
        .iter()
        .filter(|e| e.rate > 8.0 && e.lasts > 86_400.0)
        .filter(|e| planet.ground(e.vent, 200.0).value > 100.0)
        .collect();
    coming.sort_by(|a, b| a.when.total_cmp(&b.when));
    let stormy = coming
        .iter()
        .take(if in_a_storm { 120 } else { 0 })
        .find_map(|e| {
            (1..=6).find_map(|k| {
                let clock = e.when * YEAR + e.lasts * f64::from(k) / 7.0;
                world
                    .weather
                    .storms(clock)
                    .iter()
                    .any(|s| {
                        s.strength > 0.4
                            && s.center.angle_between(e.vent) * planet.radius < 0.6 * s.radius
                    })
                    .then_some((e.vent, clock, true))
            })
        });
    stormy.or_else(|| {
        coming.first().map(|e| {
            (
                e.vent,
                e.when * YEAR + 36_000.0_f64.min(0.5 * e.lasts),
                false,
            )
        })
    })
}

/// Round the vent of an eruption at walking height, looking at it, `t`
/// seconds after the start: 260 m out, at 20 m/s.
pub fn round_the_fire(world: &PlanetWorld, vent: glam::DVec3, t: f64) -> Camera {
    let radius = world.planet.radius;
    let there = LocalFrame::on_sphere(vent, radius);
    let turn = 20.0 * t / 260.0;
    let spot = (vent + (there.east * turn.cos() + there.north * turn.sin()) * (260.0 / radius))
        .normalize();
    let frame = LocalFrame::on_sphere(spot, radius);
    let towards = vent - spot;
    let yaw = towards
        .dot(frame.east)
        .atan2(towards.dot(frame.north))
        .to_degrees();
    let ground = world.true_height(spot);
    Camera::new(
        &frame,
        frame.at(0.0, 0.0, ground.max(0.0) + 3.0),
        yaw,
        4.0,
        0.0,
    )
}

/// The part over the sea. It starts somewhere else, after a pause to load.
pub const SEA: usize = 3;
pub const SEA_WIND: f64 = 20.0;
/// Length of the sea part compared to the rest.
pub const SEA_SHARE: f64 = 0.25;

/// After the journey the camera stands still and one thing at a time is left
/// out. The difference from the first line is what that thing costs.
pub const COSTS: [&str; 11] = [
    "Everything",
    "Without clouds",
    "Without air",
    "Without what lies on the ground",
    "Without glow",
    "Without shadows",
    "Without hollows and corners",
    "Without mist",
    "Every pixel, not 448 lines",
    "Without plants",
    "In a thunderstorm",
];
/// The line of `COSTS` that turns the small picture off.
pub const EVERY_PIXEL: usize = 8;
pub const COST_SECONDS: f64 = 2.0;
/// Not counted at the start of each: the card reports its times a few frames late.
pub const COST_SETTLE: f64 = 0.4;

/// Which of `COSTS` is measured so many seconds after the journey, and
/// whether it has settled. None once all are done.
pub fn cost(after: f64) -> Option<(usize, bool)> {
    let i = (after.max(0.0) / COST_SECONDS) as usize;
    (i < COSTS.len()).then_some((i, after - i as f64 * COST_SECONDS > COST_SETTLE))
}

/// Leaves out what belongs to line `i` of `COSTS`. None: draws everything.
pub fn leave_out(
    world: &mut PlanetWorld,
    i: Option<usize>,
    usual: tc_render::Exposure,
    shading: tc_render::Shading,
) {
    world.skip = tc_render::Skip {
        clouds: i == Some(1),
        air: i == Some(2),
        ground: i == Some(3),
        plants: i == Some(9),
        smoke: false,
    };
    world.asked = match i {
        Some(10) => tc_render::Asked::Thunderstorm,
        _ => tc_render::Asked::AsItComes,
    };
    world.shading = shading;
    match i {
        Some(5) => world.shading.shadows = 0.0,
        Some(6) => world.shading.hollows = 0.0,
        Some(7) => world.shading.mist = 0.0,
        _ => {}
    }
    world.exposure = usual;
    if i == Some(4) {
        world.exposure.glow = 0.0;
    }
}

/// Low over the water, away from the beach, `t` seconds after the start.
pub fn over_the_sea(world: &PlanetWorld, t: f64) -> Camera {
    let (beach, yaw) = world.beach;
    let radius = world.planet.radius;
    let there = LocalFrame::on_sphere(beach, radius);
    let (s, c) = yaw.to_radians().sin_cos();
    let ahead = there.north * c + there.east * s;
    let spot = (beach + ahead * ((3_000.0 + 25.0 * t) / radius)).normalize();
    let frame = LocalFrame::on_sphere(spot, radius);
    Camera::new(&frame, frame.at(0.0, 0.0, 14.0), yaw, -6.0, 0.0)
}

pub fn part(t: f64) -> usize {
    PARTS
        .iter()
        .position(|p| t < p.1)
        .unwrap_or(SEA)
        .min(SEA - 1)
}

/// The camera at `t` from 0 to 1, for a journey lasting `seconds`.
pub fn journey(world: &PlanetWorld, t: f64, seconds: f64) -> Camera {
    const ORBIT: f64 = 3.0e6;
    const JET_HEIGHT: f64 = 100.0;
    let smooth = |x: f64| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let landing = smooth(t / PARTS[0].1);
    let driving = (t.min(PARTS[1].1) - PARTS[0].1).max(0.0) * seconds;
    let flying = (t - PARTS[1].1).max(0.0) * seconds;
    // Equal steps in the logarithm of the height: every scale gets the same time.
    let height = ORBIT * (EYE_HEIGHT / ORBIT).powf(landing) + JET_HEIGHT * smooth(flying / 2.0);
    let along = driving * 130.0 / 3.6 + flying * 1000.0 / 3.6;

    let (start, yaw) = world.valley;
    let radius = world.planet.radius;
    let there = LocalFrame::on_sphere(start, radius);
    let (s, c) = yaw.to_radians().sin_cos();
    let ahead = there.north * c + there.east * s;
    let spot = (start + ahead * (along / radius)).normalize();
    let frame = LocalFrame::on_sphere(spot, radius);
    let ground = world.true_height(spot);
    Camera::new(
        &frame,
        frame.at(0.0, 0.0, ground + height),
        yaw,
        -80.0 * (1.0 - smooth(landing * 1.4 - 0.4)),
        0.0,
    )
}

#[derive(Default)]
pub struct Part {
    pub frame_ms: Vec<f32>,
    pub gpu_ms: Vec<f32>,
    pub late: usize,
    /// Plants drawn and the calls that drew them, added up over all frames.
    pub plants: (usize, usize),
    /// The longest frame, and when it came, in seconds since the part began.
    pub longest: (f32, f64),
    pub began: Option<std::time::Instant>,
}

impl Part {
    pub fn add_frame(&mut self, ms: f32, late: bool) {
        let began = *self.began.get_or_insert_with(std::time::Instant::now);
        if ms > self.longest.0 {
            self.longest = (ms, began.elapsed().as_secs_f64());
        }
        self.frame_ms.push(ms);
        self.late += usize::from(late);
    }
}

/// What one run measured.
pub struct Run {
    pub backend: String,
    pub card: String,
    pub driver: String,
    pub size: (u32, u32),
    pub parts: Vec<Part>,
    pub graphics_memory: Option<u64>,
    pub program_memory: Option<u64>,
}

impl Run {
    pub fn report(self) -> String {
        let megabytes = |b: Option<u64>| b.map_or("unknown".into(), |b| format!("{} MB", b >> 20));
        let mut text = format!(
            "{}\n  {}\n  {}\n  {} x {}, memory: {} graphics, {} program\n",
            self.backend,
            self.card,
            self.driver,
            self.size.0,
            self.size.1,
            megabytes(self.graphics_memory),
            megabytes(self.program_memory),
        );
        if self.size != SIZE {
            text += "  WARNING: the window did not keep its size. Do not compare this run with others.\n";
        }
        let mut parts = self.parts;
        let costs = parts.split_off(PARTS.len());
        for ((name, _), p) in PARTS.iter().zip(parts) {
            let frames = p.frame_ms.len();
            let (longest, when) = p.longest;
            text += &format!("  {name}\n");
            if let Some(s) = Summary::of(p.frame_ms) {
                text += &format!(
                    "    Whole frame     average {:>7.3} ms   slowest 1% {:>7.3} ms   longest {:>7.3} ms at {:.1} s   ({:.0} frames per second)\n",
                    s.mean,
                    s.slowest_1_percent,
                    longest,
                    when,
                    1000.0 / s.mean
                );
            }
            if let Some(s) = Summary::of(p.gpu_ms) {
                text += &format!(
                    "    Graphics card   average {:>7.3} ms   slowest 1% {:>7.3} ms\n",
                    s.mean, s.slowest_1_percent
                );
            }
            text += &format!(
                "    Ground detail   late in {} of {frames} frames\n",
                p.late
            );
            text += &format!(
                "    Plants          average {} drawn in {} calls\n",
                p.plants.0 / frames.max(1),
                p.plants.1 / frames.max(1)
            );
        }
        text += "  Where the time goes that the ground takes to make\n";
        for line in tc_worldgen::stopwatch::told().lines() {
            text += &format!("    {line}\n");
        }
        text += "  What costs what, standing still at the end of the flight\n";
        let times: Vec<_> = costs.into_iter().map(|p| Summary::of(p.gpu_ms)).collect();
        let all = times.first().and_then(|s| s.as_ref()).map(|s| s.mean);
        for (name, time) in COSTS.iter().zip(&times) {
            if let (Some(s), Some(all)) = (time, all) {
                text += &format!(
                    "    {name:<33} {:>7.3} ms   difference {:>7.3} ms\n",
                    s.mean,
                    all - s.mean
                );
            }
        }
        text
    }
}

/// Times every way of drawing the ground, for one graphics system. The first
/// way is timed again at the end: the two show how far the numbers can be
/// trusted.
pub fn trial(gpu: &Gpu, config: &Config) -> String {
    let planet = config.world();
    let settings = crate::planet::streaming_settings(&planet, &config.terrain);
    let mut world = PlanetWorld::new(
        gpu,
        tc_render::OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        9.0,
    );
    world.squares = config.ground.squares;
    world.clouds = config.weather.clouds;
    world.rain = config.weather.rain;
    world.exposure = config.exposure();
    world.look = tc_render::RETRO[0].look;
    world.retro = Some(0);
    let views = [0.55, 0.999].map(|t| {
        let camera = journey(&world, t, config.benchmark.seconds);
        let up = world.place(camera.pos).up;
        camera.view(up, config.camera.field_of_view)
    });
    // One view after the other, so that its land is loaded only once.
    let mut lines: Vec<(&str, Vec<f64>)> = WAYS
        .iter()
        .chain(&WAYS[..1])
        .map(|w| (w.0, Vec::new()))
        .collect();
    lines.push(("Without what lies on the ground", Vec::new()));
    lines.push(("Without plants", Vec::new()));
    for view in &views {
        world.settle(gpu, view.pos);
        for (i, (_, times)) in lines.iter_mut().enumerate() {
            world.skip.ground = i == WAYS.len() + 1;
            world.skip.plants = i == WAYS.len() + 2;
            if i <= WAYS.len() {
                let (_, way) = WAYS[i % WAYS.len()];
                world.renderer.set_way(gpu, way);
            }
            times.push(crate::headless::time_planet(gpu, &mut world, view, SIZE));
        }
    }
    let mut text = "  Ways to draw the ground             car          jet\n".to_string();
    for (name, times) in lines {
        text += &format!(
            "    {name:<33} {:>7.3} ms   {:>7.3} ms\n",
            times[0], times[1]
        );
    }
    text
}

/// Starts one run per backend and collects the results into one file.
pub fn run_all(folder: &Path) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // (Made by the builder, it is known of which commit.)
    let build = option_env!("GITHUB_SHA").map_or("by hand", |b| b.get(..7).unwrap_or(b));
    let now = crate::ledger::stamp(std::time::SystemTime::now());
    let mut text = format!(
        "TerraCognita {} benchmark\nBuild {build}, {now}\n\n",
        env!("CARGO_PKG_VERSION")
    );
    let backends: &[&str] = if cfg!(windows) {
        &["dx12", "vulkan"]
    } else {
        &["vulkan"]
    };
    for backend in backends {
        let part = folder.join(format!("benchmark-{backend}.tmp"));
        let _ = std::fs::remove_file(&part);
        let status = std::process::Command::new(&exe)
            .args(["--benchmark-run", backend])
            .status()
            .map_err(|e| format!("Could not start the benchmark: {e}"))?;
        text += &match std::fs::read_to_string(&part) {
            Ok(t) if status.success() => t,
            _ => format!("{backend}\n  Did not complete. See the log file for the reason.\n"),
        };
        let _ = std::fs::remove_file(&part);
        let status = std::process::Command::new(&exe)
            .args(["--trial", backend])
            .status();
        text += &match std::fs::read_to_string(&part) {
            Ok(t) if status.is_ok_and(|s| s.success()) => t,
            _ => "  The ways to draw the ground could not be timed. See the log file.\n".into(),
        };
        text += "\n";
        let _ = std::fs::remove_file(&part);
    }

    // What the last build measured in this folder must not be lost: from
    // before reports were kept.
    let shelf = crate::ledger::folder(folder);
    let last = folder.join(RESULT_FILE);
    if let (Ok(old), Ok(at)) = (
        std::fs::read_to_string(&last),
        std::fs::metadata(&last).and_then(|m| m.modified()),
    ) && !old.contains(COMPARED)
    {
        let name = format!("{}-before.txt", crate::ledger::stamp(at));
        let _ = std::fs::create_dir_all(&shelf);
        let _ = std::fs::write(shelf.join(name), old);
    }
    let compared = match crate::ledger::keep(&shelf, &text) {
        Ok(name) => crate::ledger::Ledger::open(&shelf).told(&name),
        Err(e) => format!("This run could not be kept in {}: {e}\n\n", shelf.display()),
    };
    // First what matters most.
    let text = format!("{COMPARED}\n\n{compared}{text}");
    std::fs::write(last, &text).map_err(|e| e.to_string())?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cost_gets_its_time_and_its_line() {
        assert_eq!(cost(0.0), Some((0, false)));
        assert_eq!(cost(1.0), Some((0, true)));
        let last = COST_SECONDS * COSTS.len() as f64;
        assert_eq!(cost(last - 0.1), Some((COSTS.len() - 1, true)));
        assert_eq!(cost(last), None);
        let parts = (0..PARTS.len() + COSTS.len()).map(|i| {
            let mut p = Part::default();
            p.gpu_ms = vec![if i == PARTS.len() { 9.0 } else { 6.5 }; 40];
            p.frame_ms = p.gpu_ms.clone();
            p
        });
        let run = Run {
            backend: "b".into(),
            card: "c".into(),
            driver: "d".into(),
            size: SIZE,
            parts: parts.collect(),
            graphics_memory: None,
            program_memory: None,
        };
        let text = run.report();
        println!("{text}");
        for name in PARTS.iter().map(|p| p.0).chain(COSTS) {
            assert!(text.contains(name), "{name} is missing");
        }
        assert_eq!(
            text.matches("difference   2.500 ms").count(),
            COSTS.len() - 1
        );
    }
}
