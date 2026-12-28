//! What it costs to make a world and the things that are made once with it:
//! `cargo run --release -p tc-worldgen --example made_in`
use std::time::Instant;
use tc_worldgen::gate::{built, stand::On};
use tc_worldgen::{Planet, atlas::Atlas, plates, sea, volcano::Volcanoes};

fn time<T>(name: &str, work: impl FnOnce() -> T) -> T {
    let began = Instant::now();
    let done = work();
    println!(
        "{name:<24} {:>7.0} ms",
        began.elapsed().as_secs_f64() * 1000.0
    );
    done
}

fn main() {
    let (radius, gravity) = (6_371_000.0, tc_worldgen::gravity::EARTH);
    let p = time("plates", || {
        plates::Plates::new(plates::Settings {
            seed: 1,
            radius,
            count: None,
            gravity,
            ocean: 0.6,
            hot_spots: 20,
        })
    });
    time("volcanoes", || Volcanoes::new(&p));
    time("atlas", || Atlas::build(&p));
    tc_worldgen::rivers::keep_in(std::env::temp_dir().join("terracognita-rivers"));
    time("all, kept from now on", || {
        Planet::new(1, radius, 0.0, gravity)
    });
    let planet = time("all, with lava", || Planet::new(1, radius, 0.0, gravity));
    time("rivers", || planet.rivers().is_some());
    let site = *time("the gate's place", || planet.gate());
    time("arch: its stones", || {
        built::Built::round(1, &site.gate, site.middle() as f32)
    });
    time("arch: its skin", || built::skin(1, On::Moon(2)));
    time("the sea's warmth", || sea::heat::Table::of(&planet));
    time("4608 broad heights", || {
        (0..4608)
            .map(|k| {
                let (a, b) = (f64::from(k) * 0.7, f64::from(k % 97) * 0.02 - 1.0);
                planet
                    .height(glam::DVec3::new(a.cos(), b, a.sin()).normalize(), 20_000.0)
                    .value
            })
            .sum::<f64>()
    });
}
