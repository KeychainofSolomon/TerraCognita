//! Draws limbs as they descend: each row a way of making a limb, from its
//! first form on the left, under what is said beside it in the code:
//! `cargo run --release --example limbs -- limbs.ppm`.

use tc_worldgen::sea::limbs::{Limb, Way, descend};

const BOX: usize = 190;

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "limbs.ppm".into());
    let mut state = 11u64;
    let mut roll = move || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    // What counts, stage after stage: swim, crawl, walk, grasp.
    let swim = [2.0, 0.0, 0.0, 0.0];
    let floor = [0.3, 1.2, 0.0, 0.0];
    let shore = [0.0, 0.7, 1.2, 0.0];
    let land = [0.0, 0.3, 2.0, 0.3];
    let hold = [0.2, 0.3, 0.0, 1.5];
    let rows: [(Way, [[f32; 4]; 7]); 6] = [
        (Way::Fold, [swim, swim, floor, floor, shore, land, land]),
        // The same, and then back to sea.
        (Way::Fold, [floor, shore, land, land, swim, swim, swim]),
        (Way::Stump, [floor, floor, floor, shore, land, land, hold]),
        (Way::Flap, [swim, swim, floor, floor, floor, shore, land]),
        (
            Way::WaterFoot,
            [floor, floor, floor, shore, land, land, land],
        ),
        (Way::Arm, [swim, floor, hold, hold, hold, land, land]),
    ];
    let across = 8;
    let (w, h) = (BOX * across, BOX * rows.len());
    let mut picture = vec![18u8; w * h];
    for (row, (way, stages)) in rows.iter().enumerate() {
        let mut limb = Limb::first(*way);
        for col in 0..across {
            if col > 0 {
                limb = descend(&limb, stages[col - 1], 120, &mut roll);
            }
            println!("{row}.{col}: {}", limb.describe());
            let (lines, web) = limb.bones();
            let reach = lines.iter().fold(0.02f32, |m, l| {
                m.max(l.0.abs().max_element()).max(l.1.abs().max_element())
            });
            let scale = (BOX as f32 * 0.42) / reach;
            let origin = glam::Vec2::new(
                (col * BOX) as f32 + BOX as f32 * 0.3,
                (row * BOX) as f32 + BOX as f32 * 0.45,
            );
            let to_screen = |p: glam::Vec2| origin + glam::Vec2::new(p.x, -p.y) * scale;
            for y in row * BOX..(row + 1) * BOX {
                for x in col * BOX..(col + 1) * BOX {
                    let at = glam::Vec2::new(x as f32, y as f32);
                    let mut shade = 18.0f32;
                    // The body it hangs on.
                    if (at - origin - glam::Vec2::new(-30.0, 0.0)).length() < 30.0 {
                        shade = 60.0;
                    }
                    for fan in web.windows(2).skip(1) {
                        let (a, b, c) = (to_screen(web[0]), to_screen(fan[0]), to_screen(fan[1]));
                        let side = |p: glam::Vec2, q: glam::Vec2| (q - p).perp_dot(at - p);
                        let (s1, s2, s3) = (side(a, b), side(b, c), side(c, a));
                        if (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0)
                            || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0)
                        {
                            shade = shade.max(95.0);
                        }
                    }
                    for (from, to, wide) in &lines {
                        let (a, b) = (to_screen(*from), to_screen(*to));
                        let t = ((at - a).dot(b - a) / (b - a).length_squared().max(1e-6))
                            .clamp(0.0, 1.0);
                        if (at - a - (b - a) * t).length() < (wide * scale).max(1.2) {
                            shade = 230.0;
                        }
                    }
                    if x % BOX == 0 || y % BOX == 0 {
                        shade = 45.0;
                    }
                    picture[y * w + x] = shade as u8;
                }
            }
        }
    }
    let mut out = format!("P5 {w} {h} 255\n").into_bytes();
    out.extend(picture);
    std::fs::write(&file, out).expect("the picture can be written");
}
