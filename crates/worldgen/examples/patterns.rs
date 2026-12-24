//! Draws the ways a surface is made, each on parts from a thread to a
//! trunk, and below them one line through its descent:
//! `cargo run --release --example patterns -- patterns.ppm`.

use tc_worldgen::pattern::{Part, Pattern, Place, Way, bake, child, settle};
use tc_worldgen::sea::skins::SIDE;

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "patterns.ppm".into());
    let girths = [0.012f32, 0.05, 0.12, 0.3, 0.8, 2.0];
    let widths = [
        30.0, 14.0, 4.0, 22.0, 45.0, 18.0, 12.0, 40.0, 2.5, 35.0, 40.0,
    ];
    let counts = [0, 12, 8, 3, 0, 0, 0, 0, 0, 4, 4];
    let mut tiles = Vec::new();
    for (k, way) in Way::ALL.into_iter().enumerate() {
        let p = Pattern {
            way,
            width: widths[k],
            open: 0.5,
            order: 0.45,
            relief: 0.8,
            grain: if k == 4 { 0.6 } else { 0.25 },
            count: counts[k],
        };
        for girth in girths {
            tiles.push(bake(&settle(&p, Part::Tube(girth)).picture));
        }
    }
    // Two lines from one parent: one hunted in the dark, one left alone.
    let mut seed = 5u64;
    let mut roll = move || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 40) as f32 / (1u64 << 24) as f32
    };
    for hunted in [1.0, 0.0] {
        let mut p = Pattern {
            way: Way::Packing,
            width: 30.0,
            open: 0.4,
            order: 0.6,
            relief: 0.5,
            grain: 0.2,
            count: 6,
        };
        for _ in 0..girths.len() {
            tiles.push(bake(&settle(&p, Part::Cap(0.3)).picture));
            for _ in 0..25 {
                p = child(
                    &p,
                    &Place {
                        dim: hunted,
                        hunted,
                        grew: 0.0,
                    },
                    &mut roll,
                );
            }
        }
    }
    let n = SIDE as usize;
    let (zoom, across) = (2, girths.len());
    let (w, h) = (across * n * zoom, tiles.len() / across * n * zoom);
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            let k = y / (n * zoom) * across + x / (n * zoom);
            let at = (y / zoom % n * n + x / zoom % n) * 4;
            let p = &tiles[k][0][at..at + 4];
            let v = |i: usize| f32::from(p[i]) / 255.0;
            let lit = 1.0 - 1.6 * (v(1) - 0.5) + 1.2 * (v(2) - 0.5);
            let c = if p[3] < 90 {
                0.0
            } else {
                (v(0) * lit).clamp(0.0, 1.0)
            };
            let edge = x % (n * zoom) == 0 || y % (n * zoom) == 0;
            let c = if edge {
                40
            } else {
                (c.powf(0.8) * 255.0) as u8
            };
            out.extend([c, c, c]);
        }
    }
    std::fs::write(&file, out).expect("the picture can be written");
}
