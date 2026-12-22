//! Compares Direct3D 12 and Vulkan on the same camera flight.
//!
//! Each one runs in its own process, so neither can influence the other.

use crate::camera::Camera;
use crate::stats::Summary;
use std::path::Path;
use tc_coords::LocalFrame;

pub const WARM_UP_SECONDS: f64 = 2.0;
pub const RESULT_FILE: &str = "benchmark-results.txt";

/// The camera at `t` from 0 to 1: through the blocks, then climbing to 20 km.
pub fn flight(frame: &LocalFrame, t: f64) -> Camera {
    let low = (t / 0.6).min(1.0);
    let climb = ((t - 0.6) / 0.4).max(0.0);
    let smooth = climb * climb * (3.0 - 2.0 * climb);
    let height = 3.0 * (20_000.0f64 / 3.0).powf(smooth);
    // Backing away in step with the height keeps the ground from rushing past.
    let north = -400.0 + 500.0 * low - 0.6 * (height - 3.0);
    let pos = frame.at(40.0 * (low * 6.0).sin(), north, height);
    Camera::new(
        frame,
        pos,
        40.0 * (low * 4.0).sin(),
        -5.0 - 45.0 * smooth,
        0.0,
    )
}

/// What one run measured.
pub struct Run {
    pub backend: String,
    pub card: String,
    pub driver: String,
    pub size: (u32, u32),
    pub blocks: u32,
    pub frames: usize,
    pub frame: Option<Summary>,
    pub gpu: Option<Summary>,
}

impl Run {
    pub fn report(&self) -> String {
        let line = |name: &str, s: Option<Summary>| match s {
            Some(s) => format!(
                "  {name:<22} average {:>7.3} ms   median {:>7.3} ms   slowest 1% {:>7.3} ms\n",
                s.mean, s.median, s.slowest_1_percent
            ),
            None => format!("  {name:<22} not available\n"),
        };
        format!(
            "{}\n  {}\n  {}\n  {} x {}, {} blocks, {} frames\n{}{}{}",
            self.backend,
            self.card,
            self.driver,
            self.size.0,
            self.size.1,
            self.blocks,
            self.frames,
            line("Whole frame", self.frame),
            line("Graphics card, scene", self.gpu),
            self.frame.map_or(String::new(), |s| format!(
                "  {:.0} frames per second\n",
                1000.0 / s.mean
            )),
        )
    }
}

/// Starts one run per backend and collects the results into one file.
pub fn run_all(folder: &Path, config: &crate::config::Config) -> Result<String, String> {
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
    text += &crate::speed_test::report(config, 5.0);
    std::fs::write(folder.join(RESULT_FILE), &text).map_err(|e| e.to_string())?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flight_is_smooth_and_above_ground() {
        let f = LocalFrame::on_sphere(glam::DVec3::Y, tc_coords::EARTH_RADIUS);
        let mut last = f.local(flight(&f, 0.0).pos);
        for i in 1..=2000 {
            let p = f.local(flight(&f, f64::from(i) / 2000.0).pos);
            assert!(p.z > 1.0);
            // Speed may grow with height, because the view then changes more slowly.
            assert!(
                (p - last).length() < 2.0 + 0.2 * p.z,
                "jump at step {i}: {last} to {p}"
            );
            last = p;
        }
        assert!(last.z > 19_000.0);
    }
}
