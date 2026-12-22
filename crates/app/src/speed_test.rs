//! Travels over the ground at several speeds and checks that detail is ready in time.
//!
//! Requirement: at 130 km/h near the ground, no detail may arrive late.

use crate::config::Config;
use crate::planet::streaming_settings;
use std::time::{Duration, Instant};
use tc_coords::{LocalFrame, WorldPos};
use tc_streaming::{Settings, Streamer};
use tc_worldgen::{PATCH_CELLS, PatchId, Planet};

/// Name, speed in km/h, height in metres.
pub const TRIPS: [(&str, f64, f64); 5] = [
    ("Galloping horse", 50.0, 2.5),
    ("Car", 130.0, 1.5),
    ("Race car", 300.0, 1.2),
    ("Low jet", 1000.0, 100.0),
    ("Airliner", 900.0, 11_000.0),
];
const FRAME: Duration = Duration::from_micros(16_667);

pub struct Trip {
    pub name: &'static str,
    pub speed: f64,
    pub frames: usize,
    /// Frames in which some visible detail was not ready.
    pub late_frames: usize,
    pub patches: usize,
    /// Longest time that planning one frame took, in milliseconds.
    pub slowest_plan: f64,
}

/// Travels in real time for `seconds`, as if drawing 60 frames per second.
pub fn travel(
    planet: Planet,
    settings: Settings,
    (name, speed, height): (&'static str, f64, f64),
    seconds: f64,
) -> Trip {
    let start = glam::DVec3::new(-0.42, 0.33, 0.61).normalize();
    let frame = LocalFrame::on_sphere(start, planet.radius);
    let finest = PatchId::spacing(settings.max_level, PATCH_CELLS) * planet.radius;
    let at = |t: f64| {
        let d = (start + frame.east * (speed / 3.6 * t / planet.radius)).normalize();
        WorldPos(d * (planet.radius + planet.height(d, finest).value.max(0.0) + height))
    };
    let mut streamer = Streamer::new(planet, settings);
    loop {
        streamer.take_finished(usize::MAX);
        let plan = streamer.plan(at(0.0), 0.0);
        if plan.missing == 0 && plan.late == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let mut trip = Trip {
        name,
        speed,
        frames: 0,
        late_frames: 0,
        patches: 0,
        slowest_plan: 0.0,
    };
    let clock = Instant::now();
    while clock.elapsed().as_secs_f64() < seconds {
        let began = Instant::now();
        let t = clock.elapsed().as_secs_f64();
        trip.patches += streamer.take_finished(24).len();
        let plan = streamer.plan(at(t), t);
        trip.frames += 1;
        trip.late_frames += usize::from(plan.late > 0);
        trip.slowest_plan = trip
            .slowest_plan
            .max(began.elapsed().as_secs_f64() * 1000.0);
        std::thread::sleep(FRAME.saturating_sub(began.elapsed()));
    }
    trip
}

pub fn report(config: &Config, seconds: f64) -> String {
    let planet = Planet {
        seed: config.planet.seed,
        radius: config.planet.radius,
    };
    let settings = streaming_settings(&planet, &config.terrain);
    let mut text = format!(
        "Ground detail while travelling ({} workers, quality {}):\n",
        settings.workers, settings.quality
    );
    for trip in TRIPS {
        let t = travel(planet, settings, trip, seconds);
        let verdict = if t.late_frames == 0 {
            "always in time".into()
        } else {
            format!("late in {} of {} frames", t.late_frames, t.frames)
        };
        text += &format!(
            "  {:<16} {:>5.0} km/h   {verdict}   ({:.0} patches per second, planning at most {:.1} ms)\n",
            t.name,
            t.speed,
            t.patches as f64 / seconds,
            t.slowest_plan
        );
    }
    text
}
