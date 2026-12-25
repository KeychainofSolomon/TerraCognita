//! Draws the plates as a flat map of the whole world, for judging by eye:
//! `cargo run --release -p tc-worldgen --example plates_map -- <seed> <file.ppm> [gravity]`.
//! Left half: heights, with volcanoes in red and old stable cores dotted.
//! Right half: the plates, with their boundaries coloured by kind.

use glam::DVec3;
use std::io::Write;
use tc_worldgen::plates::{Meeting, Plates, Settings};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let file = args.get(2).cloned().unwrap_or_else(|| "plates.ppm".into());
    let gravity = args
        .get(3)
        .and_then(|s| s.parse().ok())
        .unwrap_or(tc_worldgen::gravity::EARTH);
    let world = Plates::new(Settings {
        seed,
        radius: 6_371_000.0,
        count: None,
        gravity,
        ocean: 0.6,
        hot_spots: 8,
    });
    let (w, h) = (1024usize, 512usize);
    let mut out = vec![0u8; 2 * w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let longitude = (x as f64 + 0.5) / w as f64 * std::f64::consts::TAU;
            let latitude = (0.5 - (y as f64 + 0.5) / h as f64) * std::f64::consts::PI;
            let p = DVec3::new(
                latitude.cos() * longitude.cos(),
                latitude.sin(),
                -latitude.cos() * longitude.sin(),
            );
            let here = world.at(p);
            // Heights: sea in blues by depth, land from green over brown to white.
            let t = here.height;
            let mut c = if t < 0.0 {
                let d = (-t / 8000.0).clamp(0.0, 1.0);
                [
                    30.0 + 70.0 * (1.0 - d),
                    70.0 + 110.0 * (1.0 - d),
                    120.0 + 110.0 * (1.0 - d),
                ]
            } else {
                let u = (t / 5000.0).clamp(0.0, 1.0);
                [
                    90.0 + 150.0 * u,
                    140.0 - 30.0 * u + 130.0 * (u - 0.6).max(0.0),
                    70.0 + 170.0 * (u - 0.5).max(0.0),
                ]
            };
            if here.volcanic > 0.5 {
                c = [220.0, 40.0, 30.0];
            } else if here.core > 0.5 && (x + y) % 6 == 0 {
                c = [40.0, 40.0, 40.0];
            }
            let i = (y * 2 * w + x) * 3;
            out[i..i + 3].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8]);
            // Plates: a colour each, paler where continent; boundaries by kind.
            let k = here.plate as f64;
            let mut c = [
                110.0 + 60.0 * (k * 1.7).sin(),
                110.0 + 60.0 * (k * 2.9 + 1.0).sin(),
                110.0 + 60.0 * (k * 4.3 + 2.0).sin(),
            ];
            if here.continent > 0.5 {
                c = [c[0] * 0.5 + 120.0, c[1] * 0.5 + 120.0, c[2] * 0.5 + 120.0];
            }
            if here.to_boundary < 60_000.0 {
                c = match here.meeting {
                    Meeting::Collision => [255.0, 255.0, 255.0],
                    Meeting::Diving | Meeting::Overriding => [230.0, 30.0, 30.0],
                    Meeting::Parting => [40.0, 60.0, 230.0],
                    Meeting::Sliding => [240.0, 200.0, 40.0],
                    Meeting::None => c,
                };
            }
            let i = (y * 2 * w + w + x) * 3;
            out[i..i + 3].copy_from_slice(&[c[0] as u8, c[1] as u8, c[2] as u8]);
        }
    }
    let mut f = std::fs::File::create(&file).expect("the file could not be made");
    write!(f, "P6\n{} {}\n255\n", 2 * w, h).unwrap();
    f.write_all(&out).unwrap();
    println!("wrote {file}");
}
