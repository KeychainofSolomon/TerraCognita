//! Draws every kind of sea life as a sheet of pictures, for judging its
//! shape: `cargo run --release --example sea_life -- sheet.ppm [simple]`.

use glam::Vec3;
use tc_worldgen::sea::body::{VARIANTS, all};
use tc_worldgen::sea::dwellers::kinds;

const BOX: usize = 220;
const ACROSS: usize = 12;

fn main() {
    let mut args = std::env::args().skip(1);
    let file = args.next().unwrap_or_else(|| "sea-life.ppm".into());
    let simple = args.next().is_some();
    let bodies = all();
    let skins = tc_worldgen::sea::skins::textures();
    const SIDE: usize = tc_worldgen::sea::skins::SIDE as usize;
    let down = kinds().len().div_ceil(ACROSS);
    let (w, h) = (BOX * ACROSS, BOX * down);
    let mut picture = vec![[10u8, 22, 30]; w * h];
    let mut depth = vec![f32::MIN; w * h];
    let light = Vec3::new(0.4, 0.8, 0.45).normalize();
    for (k, _) in kinds().iter().enumerate() {
        let body = &bodies[k * VARIANTS + k % VARIANTS];
        let shape = if simple { &body.simple } else { &body.full };
        // Seen from a little above.
        let (s, c) = 0.45f32.sin_cos();
        let (ts, tc) = 0.6f32.sin_cos();
        let seen: Vec<Vec3> = shape
            .corners
            .iter()
            .map(|p| {
                let p = Vec3::from(p.at);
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
            let n = if n.z < 0.0 { -n } else { n };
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
    println!("{} kinds in {file}", kinds().len());
}
