//! Compares Direct3D 12 and Vulkan on the same journey over the planet:
//! landing from orbit, driving, and flying low.
//!
//! Each one runs in its own process, so neither can influence the other.

use crate::camera::{Camera, EYE_HEIGHT};

use crate::planet::PlanetWorld;
use crate::stats::Summary;
use std::path::Path;
use tc_coords::LocalFrame;

/// Every run draws exactly this many pixels, or the results cannot be compared.
pub const SIZE: (u32, u32) = (1600, 900);
/// How often a run starts over because its window changed size.
pub const MAX_RESTARTS: u32 = 5;
pub const WARM_UP_SECONDS: f64 = 2.0;
pub const RESULT_FILE: &str = "benchmark-results.txt";

/// Name, and the share of the journey at which each part ends.
pub const PARTS: [(&str, f64); 4] = [
    ("Landing from 3000 km", 0.4),
    ("Car, 130 km/h", 0.7),
    ("Low jet, 1000 km/h", 1.0),
    ("Stormy sea, wind 20 m/s", f64::MAX),
];

/// The part over the sea. It starts somewhere else, after a pause to load.
pub const SEA: usize = 3;
pub const SEA_WIND: f64 = 20.0;
/// Length of the sea part compared to the rest.
pub const SEA_SHARE: f64 = 0.25;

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
        for ((name, _), p) in PARTS.iter().zip(self.parts) {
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
        text
    }
}

/// Starts one run per backend and collects the results into one file.
pub fn run_all(folder: &Path) -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut text = format!("TerraCognita {} benchmark\n\n", env!("CARGO_PKG_VERSION"));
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
        text += "\n";
        let _ = std::fs::remove_file(&part);
    }

    std::fs::write(folder.join(RESULT_FILE), &text).map_err(|e| e.to_string())?;
    Ok(text)
}
