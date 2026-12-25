//! Draws bodies grown from frames as a sheet of pictures, for judging their
//! shape: `cargo run --release --example frames -- sheet.ppm [walk]`.
//!
//! Without `walk`: what leads in seas of the lab after so many million
//! years, on worlds of different pull. With it: frames from walks of
//! slides, with everything allowed.

use glam::Vec3;
use tc_worldgen::flora::Shape;
use tc_worldgen::sea::body;
use tc_worldgen::sea::dwellers::{Dweller, kinds};
use tc_worldgen::sea::frame::{Allow, Frame};

const BOX: usize = 230;
const ACROSS: usize = 8;

fn walked() -> Vec<(Dweller, String)> {
    let all = Allow {
        rings: 3,
        jointed: true,
        blades: true,
        feathers: true,
        hard: true,
        around: (1, 12),
        stands: (0.0, 1.0),
        pieces: 20,
        buds: 4,
        coil: 3.5,
        hollow: 1.0,
        long: 40.0,
        slender: 60.0,
    };
    let mut out = Vec::new();
    for walk in 0..40u64 {
        let mut state = walk * 77 + 5;
        let mut roll = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 40) as f32 / (1u64 << 24) as f32
        };
        let mut f = Frame::CRUST;
        for _ in 0..1500 {
            f = f.slide(&mut roll, 0.06, &all);
        }
        let mut d = kinds()[(walk as usize * 7) % 100];
        d.frame = Some(f);
        d.tallest = f.worth().extent;
        out.push((d, f.name()));
    }
    out
}

fn main() {
    let mut args = std::env::args().skip(1);
    let file = args.next().unwrap_or_else(|| "frames.ppm".into());
    let how = args.next().unwrap_or_default();
    let walk = how == "walk";
    // A trial: one skin over each body. See `meld` in sea/frame.rs.
    tc_worldgen::sea::frame::ONE_SKIN.store(how == "skin", std::sync::atomic::Ordering::Relaxed);
    if let Some(n) = args.next().and_then(|n| n.parse().ok()) {
        tc_worldgen::sea::frame::CELLS.store(n, std::sync::atomic::Ordering::Relaxed);
    }
    let all = if walk {
        walked()
    } else {
        tc_worldgen::descent::sea::sheet()
    };
    let skins = tc_worldgen::sea::skins::textures();
    const SIDE: usize = tc_worldgen::sea::skins::SIDE as usize;
    let down = all.len().div_ceil(ACROSS);
    let (w, h) = (BOX * ACROSS, BOX * down);
    let mut picture = vec![[10u8, 22, 30]; w * h];
    let mut depth = vec![f32::MIN; w * h];
    let light = Vec3::new(0.4, 0.8, 0.45).normalize();
    for (k, (d, name)) in all.iter().enumerate() {
        println!("{k:>3}: {:.2} m, {name}", d.tallest);
        let shape: Shape = body::grow(d, k as u64 + 1, 0).full;
        println!("     {} triangles", shape.triangles.len() / 3);
        // Seen from above, as a diver sees what sits on the ground: not
        // from below, which shows the foot it stands on.
        let (s, c) = (-0.45f32).sin_cos();
        let (ts, tc) = 0.6f32.sin_cos();
        let seen: Vec<Vec3> = shape
            .corners
            .iter()
            .map(|p| {
                // Mouths are shown part open, so that they can be judged.
                let p = Vec3::from(tc_worldgen::sea::body::opened(p, 0.35));
                let p = Vec3::new(p.x * tc + p.z * ts, p.y, p.z * tc - p.x * ts);
                Vec3::new(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
            })
            .collect();
        let low = seen.iter().fold(Vec3::MAX, |a, b| a.min(*b));
        let high = seen.iter().fold(Vec3::MIN, |a, b| a.max(*b));
        let scale = (BOX as f32 - 16.0) / (high - low).truncate().max_element();
        let middle = (low + high) * 0.5;
        let corner = (
            ((k % ACROSS) * BOX) as f32 + BOX as f32 * 0.5,
            ((k / ACROSS) * BOX) as f32 + BOX as f32 * 0.5,
        );
        for t in shape.triangles.chunks_exact(3) {
            let p = [0, 1, 2].map(|i| {
                let q = (seen[t[i] as usize] - middle) * scale;
                Vec3::new(corner.0 + q.x, corner.1 - q.y, q.z)
            });
            let ink = [0, 1, 2].map(|i| Vec3::from(shape.corners[t[i] as usize].tint));
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            let n = Vec3::new(n.x, -n.y, n.z);
            // Faces that look away are left out, as the engine may do: a
            // body that is whole and closed shows no hole by it.
            if n.z <= 0.0 {
                continue;
            }
            let lit = 0.45 + 1.0 * n.dot(light).max(0.0);
            let area = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate());
            if area.abs() < 1.0e-6 {
                continue;
            }
            let min = p[0].min(p[1]).min(p[2]);
            let max = p[0].max(p[1]).max(p[2]);
            for y in min.y.max(0.0) as usize..=(max.y as usize).min(h - 1) {
                for x in min.x.max(0.0) as usize..=(max.x as usize).min(w - 1) {
                    let at = glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let a = (p[1].truncate() - at).perp_dot(p[2].truncate() - at) / area;
                    let b = (p[2].truncate() - at).perp_dot(p[0].truncate() - at) / area;
                    let c = 1.0 - a - b;
                    if a < 0.0 || b < 0.0 || c < 0.0 {
                        continue;
                    }
                    let z = p[0].z * a + p[1].z * b + p[2].z * c;
                    if z <= depth[y * w + x] {
                        continue;
                    }
                    let first = &shape.corners[t[0] as usize];
                    let skin = (first.part / 100.0) as usize;
                    let deep = (first.part % 100.0 / 10.0).floor() / 9.0;
                    let mut worn = 1.0;
                    if skin > 0 {
                        let uv = [0, 1].map(|i| {
                            let on = |k: usize| shape.corners[t[k] as usize].on_card[i];
                            let v = on(0) * a + on(1) * b + on(2) * c;
                            ((v.rem_euclid(1.0)) * SIDE as f32) as usize % SIDE
                        });
                        let p = &skins[skin - 1][0][(uv[1] * SIDE + uv[0]) * 4..];
                        if p[3] < 64 {
                            continue;
                        }
                        worn = 1.0 + (f32::from(p[0]) / 127.5 - 1.0) * (0.3 + 0.7 * deep);
                    }
                    depth[y * w + x] = z;
                    let col = (ink[0] * a + ink[1] * b + ink[2] * c) * lit * 1.5 * worn;
                    picture[y * w + x] = col
                        .to_array()
                        .map(|v| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
                }
            }
        }
    }
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    out.extend(picture.iter().flatten());
    std::fs::write(&file, out).expect("the picture can be written");
    println!("{} bodies in {file}", all.len());
}
