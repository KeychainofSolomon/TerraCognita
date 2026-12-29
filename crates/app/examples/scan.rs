//! Reads the shape of the land at the greatest fall, in numbers: how the bed
//! lies along the river over its edge, how the valley lies across it below,
//! and how the edge itself runs. For holding the fall against falls on Earth.
//!
//! `cargo run --release --example scan`

use glam::DVec3;
use terracognita::config::Config;

fn main() {
    let config = Config::default();
    let planet = config.world();
    let radius = planet.radius;
    let rivers = planet.rivers().expect("a world with rivers");
    let mild = |d: DVec3| {
        d.y.abs() < 0.8
            && tc_worldgen::biome::climate(
                d.as_vec3(),
                planet.height(d, 400.0).value as f32,
                planet.pull(),
            )
            .rain
                > 0.3
    };
    let number: usize = std::env::args()
        .nth(1)
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    let least: f64 = std::env::args()
        .nth(2)
        .and_then(|n| n.parse().ok())
        .unwrap_or(8000.0);
    let falls = rivers.falls(&planet, least, mild);
    let Some(&(foot, way, fall)) = falls.get(number) else {
        println!("no such fall");
        return;
    };
    let side = foot.cross(way).normalize();
    let off = |along: f64, across: f64| (foot + (way * along + side * across) / radius).normalize();
    // The ground, the water over it, and how fast that runs.
    let at = |d: DVec3| {
        let (ground, water) = planet.ground_and_water(d, 1.0);
        let (deep, fast, wide) = water.map_or((0.0, 0.0, 0.0), |w| {
            (w.deep.max(0.0), w.runs.length(), w.wide)
        });
        (ground.value, deep, fast, wide)
    };
    let (base, _, _, wide) = at(off(30.0, 0.0));
    println!("a fall of {fall:.0} m, {wide:.0} m wide; its foot {base:.0} m over the sea");
    println!(
        "rock at large: above {:?}, below {:?}",
        planet.under_soil(off(-200.0, 0.0)).1,
        planet.under_soil(off(200.0, 0.0)).1
    );

    println!(
        "\nalong the river, in its middle (metres along; ground and water over the foot; speed):"
    );
    let mut steepest: f64 = 0.0;
    let mut last = None;
    for step in -60..=120 {
        let along = f64::from(step) * 2.5;
        let (ground, deep, fast, _) = at(off(along, 0.0));
        if let Some(before) = last {
            steepest = steepest.max((before - ground) / 2.5);
        }
        last = Some(ground);
        if step % 4 == 0 || (-12..=24).contains(&step) {
            println!(
                "{along:7.1} {:8.1} {:8.1} {fast:6.1}",
                ground - base,
                ground + deep - base
            );
        }
    }
    println!("steepest: {:.0} degrees", steepest.atan().to_degrees());

    println!(
        "\nthe edge, from bank to bank (metres across; how far up the river its edge lies; how steep under it):"
    );
    for step in -8..=8 {
        let across = f64::from(step) * wide / 14.0;
        // The edge: where the ground has come down a fifth of the fall.
        let mut edge = f64::NAN;
        let top = at(off(-150.0, across)).0;
        let mut worst: f64 = 0.0;
        let mut before = top;
        for k in -150..300 {
            let ground = at(off(f64::from(k), across)).0;
            if edge.is_nan() && ground < top - 0.2 * fall {
                edge = f64::from(k);
            }
            worst = worst.max(before - ground);
            before = ground;
        }
        println!(
            "{across:7.0} {edge:7.0} {:5.0} degrees",
            worst.atan().to_degrees()
        );
    }

    println!(
        "\nacross the valley below (metres from its middle; ground over the foot), at so far down the river:"
    );
    for down in [60.0, 200.0, 600.0, 1500.0] {
        let row: Vec<String> = (-8..=8)
            .map(|k| {
                let across = f64::from(k) * wide / 8.0;
                format!("{:5.0}", at(off(down, across)).0 - base)
            })
            .collect();
        let (_, deep, fast, w) = at(off(down, 0.0));
        println!(
            "{down:6.0}: {}   water {deep:.1} m deep, {fast:.1} m/s, {w:.0} m wide",
            row.join("")
        );
    }
    println!("\nabove the fall, the same:");
    for up in [100.0, 400.0, 1200.0] {
        let row: Vec<String> = (-8..=8)
            .map(|k| {
                let across = f64::from(k) * wide / 8.0;
                format!("{:5.0}", at(off(-up, across)).0 - base)
            })
            .collect();
        let (_, deep, fast, w) = at(off(-up, 0.0));
        println!(
            "{up:6.0}: {}   water {deep:.1} m deep, {fast:.1} m/s, {w:.0} m wide",
            row.join("")
        );
    }
}
