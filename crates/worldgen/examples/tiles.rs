//! How long the tiles of a deep cave take to make, the slowest first, about
//! its greatest lake: `-- X Y Z` is a direction to the cave (see `delve`).

use glam::DVec3;
use std::sync::Arc;
use tc_worldgen::{Planet, gravity};

fn main() {
    let v: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let to = DVec3::new(v[0], v[1], v[2]).normalize();
    let planet = Planet::new(1, 6_371_000.0, 0.0, gravity::EARTH);
    let began = std::time::Instant::now();
    let cave = planet.cave_in(Planet::cave_square(to)).expect("a cave");
    println!(
        "found in {:.2} s; {} knots, {} tiles, cell {:.2}",
        began.elapsed().as_secs_f64(),
        cave.knots.len(),
        cave.tiles.len(),
        cave.cell
    );
    let again = std::time::Instant::now();
    let _ = planet.dig_again(cave.id);
    println!("dug again in {:.2} s", again.elapsed().as_secs_f64());
    let lake = cave
        .halls
        .iter()
        .filter(|h| h.lake > 0.0)
        .max_by(|a, b| a.half.total_cmp(&b.half))
        .expect("a lake");
    println!("lake {:?}", lake);
    let at = cave.world(lake.at);
    let mut near: Vec<usize> = (0..cave.tiles.len())
        .filter(|k| cave.off_tile(*k, at) < 130.0)
        .collect();
    near.sort_by(|a, b| cave.off_tile(*a, at).total_cmp(&cave.off_tile(*b, at)));
    println!("{} tiles within 130 m", near.len());
    let mut all = Vec::new();
    for k in near.iter().step_by((near.len() / 12).max(1)) {
        let began = std::time::Instant::now();
        let made = planet.hew(&Arc::new(cave.tile(*k)), DVec3::X);
        all.push((
            began.elapsed().as_secs_f64() * 1000.0,
            *k,
            made.points.len(),
            made.triangles.len() / 3,
            made.things.len(),
        ));
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ms, k, points, triangles, things) in all {
        println!("  tile {k}: {ms:.0} ms, {points} points, {triangles} triangles, {things} things");
    }
}
