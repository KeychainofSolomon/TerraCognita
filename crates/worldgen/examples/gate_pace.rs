//! What it costs to know how light bends at a gate's mouth, for a watcher at
//! one distance, and how far the ready-made tables are from the exact sums:
//! `cargo run --release -p tc-worldgen --example gate_pace`
use std::time::Instant;
use tc_worldgen::gate::{Shelf, Table};

fn main() {
    let planet = tc_worldgen::Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    let gate = planet.gate().gate;
    let shelf = Shelf::new(gate);
    let began = Instant::now();
    shelf.fill(5.0, 0, 1);
    println!(
        "all tables: {:.1} s on one core",
        began.elapsed().as_secs_f64()
    );
    for along in [0.3, 0.7, 1.5, 3.0, 8.0, 30.0, 300.0] {
        let began = Instant::now();
        let exact = std::hint::black_box(Table::along(gate, along));
        let one = began.elapsed().as_secs_f64();
        let began = Instant::now();
        let mixed = shelf.read(along).expect("filled");
        let read = began.elapsed().as_secs_f64();
        // In share of a turn. The last lines against the rim swing round
        // many times and are drawn as one even colour.
        let (a, b) = (exact.data(), mixed.data());
        let mut off: Vec<f32> = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).collect();
        off.sort_by(f32::total_cmp);
        println!(
            "{along:>6.1} m: worked out {:.1} ms, read {:.3} ms; off by {:.5} at a middling line, {:.4} at worst",
            one * 1000.0,
            read * 1000.0,
            off[off.len() / 2],
            off[off.len() - 1]
        );
    }
}
