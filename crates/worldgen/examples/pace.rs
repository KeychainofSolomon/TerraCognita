//! How long the ground takes to make, and which part of it takes how long.
//!
//!   cargo run --release -p tc-worldgen --example pace
//!   cargo run --release -p tc-worldgen --example pace -- --threads 8
//!
//! With `--threads` it tells instead how many patches a second one thread
//! makes, then two, and so on: were it not nearly twice as many with twice
//! the threads, they would be waiting for each other somewhere.

use glam::DVec3;
use std::time::Instant;
use tc_worldgen::{PatchData, PatchId, Planet};

fn main() {
    tc_worldgen::rivers::keep_in(std::env::temp_dir().join("terracognita-rivers"));
    let planet = Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    planet.sands();
    planet.volcanoes();
    // (What is made once must not count as any patch's.)
    tc_worldgen::boulders::shapes();
    let places: Vec<DVec3> = (0..2000u32)
        .map(|k| {
            let y = 0.85 - 1.7 * f64::from(k) / 2000.0;
            let a = 2.399_963 * f64::from(k);
            let r = (1.0 - y * y).sqrt();
            DVec3::new(r * a.sin(), y, r * a.cos())
        })
        .filter(|d| planet.height(*d, 400.0).value > 10.0)
        .take(24)
        .collect();
    let args: Vec<String> = std::env::args().collect();
    if let Some(k) = args.iter().position(|a| a == "--threads") {
        let most = args.get(k + 1).and_then(|n| n.parse().ok()).unwrap_or(2);
        return together(&planet, &places, most);
    }
    let time = |what: &str, n: usize, mut of: Box<dyn FnMut(usize) + '_>| {
        let began = Instant::now();
        for k in 0..n {
            of(k);
        }
        let each = began.elapsed().as_secs_f64() / n as f64;
        if each > 1.0e-3 {
            println!("  {what:34} {:8.2} ms", each * 1000.0);
        } else {
            println!("  {what:34} {:8.2} us", each * 1.0e6);
        }
    };
    for level in [8u8, 12, 14, 15, 17] {
        println!("Patch of level {level}");
        let p = &planet;
        let at = &places;
        tc_worldgen::stopwatch::run(true);
        time(
            "whole",
            at.len(),
            Box::new(move |k| {
                std::hint::black_box(PatchData::generate(p, PatchId::containing(at[k], level)));
            }),
        );
        tc_worldgen::stopwatch::run(false);
        print!("{}", tc_worldgen::stopwatch::told());
    }
    for spacing in [2.0, 30.0, 400.0] {
        println!("One point, points {spacing} m apart");
        let near = |k: usize| {
            let d = places[k / 200 % places.len()];
            let e = d.any_orthonormal_vector();
            (d + e * (spacing * (k % 200) as f64 / planet.radius)).normalize()
        };
        let p = &planet;
        time(
            "height",
            4000,
            Box::new(|k| {
                std::hint::black_box(p.height(near(k), spacing));
            }),
        );
        time(
            "ground, water and sand",
            4000,
            Box::new(|k| {
                std::hint::black_box(p.ground_water_and_sand(near(k), spacing));
            }),
        );
        time(
            "height without rivers",
            4000,
            Box::new(|k| {
                std::hint::black_box(p.unwatered(near(k), spacing));
            }),
        );
        time(
            "beds",
            4000,
            Box::new(|k| {
                std::hint::black_box(p.beds(near(k), spacing));
            }),
        );
    }
}

/// Patches a second by so many threads at once, each round about the same
/// places, as when many walk one country.
fn together(planet: &Planet, places: &[DVec3], most: usize) {
    const EACH: usize = 72;
    let make = |k: usize| {
        let level = [13u8, 15, 17][k % 3];
        // Neighbours, so that they ask for the same rivers and rocks.
        let at = places[k / 9 % places.len()];
        let aside = at.any_orthonormal_vector() * (0.5f64.powi(level.into()) * (k % 9) as f64);
        let id = PatchId::containing((at + aside).normalize(), level);
        std::hint::black_box(PatchData::generate(planet, id));
    };
    (0..EACH).for_each(make);
    let mut threads = 1;
    while threads <= most {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let began = Instant::now();
        std::thread::scope(|s| {
            for _ in 0..threads {
                s.spawn(|| {
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if k >= EACH * threads {
                            break;
                        }
                        make(k);
                    }
                });
            }
        });
        let made = (EACH * threads) as f64 / began.elapsed().as_secs_f64();
        println!("{threads:3} threads {made:7.1} patches a second");
        threads *= 2;
    }
}
