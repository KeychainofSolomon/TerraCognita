//! Draws every bird, standing and in the air, at the same size:
//! `cargo run --release -p tc-worldgen --example flock -- out.ppm`.

use glam::{Vec2, Vec3};
use tc_worldgen::beast::{Beast, Perch, Skin, Wings};
use tc_worldgen::gravity::Pull;
use tc_worldgen::lives::table::Bird;

const CELL: usize = 460;
const COLUMNS: usize = 4;

fn draw(
    all: &mut [Vec3],
    wide: usize,
    (x0, y0): (usize, usize),
    b: &Beast,
    skin: &Skin,
    turn: f32,
) {
    let (ts, tc) = turn.sin_cos();
    let (s, c) = 0.18f32.sin_cos();
    let see = |p: Vec3| {
        let p = Vec3::new(p.x * tc - p.z * ts, p.y, p.x * ts + p.z * tc);
        Vec3::new(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
    };
    let seen: Vec<Vec3> = b.corners.iter().map(|k| see(k.at)).collect();
    let low = seen.iter().copied().fold(Vec3::MAX, Vec3::min);
    let high = seen.iter().copied().fold(Vec3::MIN, Vec3::max);
    let size = high - low;
    let scale = (CELL as f32 - 24.0) / size.x.max(size.y);
    let mid = (low + high) * 0.5;
    let mut depth = vec![f32::MIN; CELL * CELL];
    let light = Vec3::new(-0.35, 0.80, 0.50).normalize();
    for (face, t) in b.triangles.chunks_exact(3).enumerate() {
        let k = [0, 1, 2].map(|i| b.corners[t[i] as usize].at);
        let p = [0, 1, 2].map(|i| {
            let q = (seen[t[i] as usize] - mid) * scale;
            Vec3::new(CELL as f32 * 0.5 + q.x, CELL as f32 * 0.5 - q.y, q.z)
        });
        let n = (k[1] - k[0]).cross(k[2] - k[0]).normalize_or_zero();
        let n = if see(n).z < 0.0 { -n } else { n };
        let lit = 0.46 + 0.14 * n.y + 0.72 * n.dot(light).max(0.0);
        let area = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate());
        if area.abs() < 1e-6 {
            continue;
        }
        let min = p[0].min(p[1]).min(p[2]).max(Vec3::ZERO);
        let max = p[0].max(p[1]).max(p[2]);
        for y in min.y as usize..=(max.y as usize).min(CELL - 1) {
            for x in min.x as usize..=(max.x as usize).min(CELL - 1) {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let a = (p[1].truncate() - at).perp_dot(p[2].truncate() - at) / area;
                let b = (p[2].truncate() - at).perp_dot(p[0].truncate() - at) / area;
                let c = 1.0 - a - b;
                let z = p[0].z * a + p[1].z * b + p[2].z * c;
                if a < 0.0 || b < 0.0 || c < 0.0 || z <= depth[y * CELL + x] {
                    continue;
                }
                depth[y * CELL + x] = z;
                let q = skin.at[face];
                let q = (q[0] * a + q[1] * b + q[2] * c).as_uvec2();
                let q = q.min(glam::UVec2::splat(skin.side as u32 - 1));
                let ink = skin.dots[q.y as usize * skin.side + q.x as usize];
                all[(y0 + y) * wide + x0 + x] = ink * lit * 2.9;
            }
        }
    }
}

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "flock.ppm".into());
    let rows = Bird::ALL.len().div_ceil(COLUMNS / 2);
    let (wide, tall) = (CELL * COLUMNS, CELL * rows);
    let mut all = vec![Vec3::new(0.20, 0.235, 0.25); wide * tall];
    for (n, of) in Bird::ALL.into_iter().enumerate() {
        let skin = Beast::fowl_skin(of, true, Pull::EARTH);
        let at = ((n % (COLUMNS / 2)) * 2 * CELL, n / (COLUMNS / 2) * CELL);
        let stands = Beast::fowl(of, true, Pull::EARTH, Perch::Stands);
        draw(&mut all, wide, at, &stands, &skin, 0.62);
        let glides = Wings {
            banks: 0.85,
            ..Wings::STILL
        };
        let flies = Beast::fowl(of, true, Pull::EARTH, Perch::Flies(glides));
        draw(&mut all, wide, (at.0 + CELL, at.1), &flies, &skin, 0.75);
    }
    let mut out = format!("P6 {wide} {tall} 255\n").into_bytes();
    for v in all {
        let v = v.clamp(Vec3::ZERO, Vec3::ONE);
        out.extend(v.to_array().map(|v| (v.powf(1.0 / 2.2) * 255.0) as u8));
    }
    std::fs::write(&file, out).expect("the picture can be written");
}
