//! Draws the beast of `beast.rs` from four sides, and its hides, for judging
//! it: `cargo run --release --example beast -- beast.ppm [fine]`. Without
//! `fine` it is made of few, large faces.

use glam::{Vec2, Vec3};
use tc_worldgen::beast::{ALONG, AROUND, Beast, Hide, TEXELS, marks, picture};

const W: usize = 1600;
const H: usize = 1500;
/// Points drawn for each one kept, each way.
const FINE: usize = 2;
const GROUND: Vec3 = Vec3::new(0.0035, 0.0080, 0.0130);
/// How far off whoever looks stands, in metres.
const FAR: f32 = 13.0;
/// What the marks are made of.
const DYE: Vec3 = Vec3::new(0.034, 0.024, 0.016);

/// A spot of a picture between its points, blended from the four nearest, as
/// the hardware of the time did. Its first way repeats; the second does too,
/// unless it is `held`.
fn soft<T>(p: &[T], wide: usize, high: usize, u: f32, v: f32, held: bool) -> T
where
    T: Copy + std::ops::Mul<f32, Output = T> + std::ops::Add<Output = T>,
{
    let (x, y) = (u * wide as f32 - 0.5, v * high as f32 - 0.5);
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (x - i, y - j);
    let at = |a: i32, b: i32| {
        let x = (i as i32 + a).rem_euclid(wide as i32) as usize;
        let y = j as i32 + b;
        let y = if held {
            y.clamp(0, high as i32 - 1)
        } else {
            y.rem_euclid(high as i32)
        };
        p[y as usize * wide + x]
    };
    (at(0, 0) * (1.0 - fx) + at(1, 0) * fx) * (1.0 - fy)
        + (at(0, 1) * (1.0 - fx) + at(1, 1) * fx) * fy
}

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "beast.ppm".into());
    let beast = Beast::horned_monitor(std::env::args().nth(2).is_none());
    let hides: Vec<Vec<Vec3>> = Hide::WORN.iter().map(|h| picture(*h)).collect();
    let marks = marks(1);
    let (w, h) = (W * FINE, H * FINE);
    let mut all = vec![GROUND; w * h];
    let mut depth = vec![f32::MIN; w * h];
    let light = Vec3::new(-0.35, 0.80, 0.50).normalize();
    // Turned by, seen from above by, the box it is drawn in.
    let views = [
        (0.66f32, 0.30f32, [0, 0, 1600, 760]),
        (0.0, 0.10, [0, 760, 800, 330]),
        (-1.35, 0.12, [800, 760, 400, 330]),
        (2.45, 0.42, [1200, 760, 400, 330]),
    ];
    for (turn, above, place) in views {
        let [x0, y0, bw, bh] = place.map(|v| (v * FINE) as f32);
        let (ts, tc) = turn.sin_cos();
        let (s, c) = above.sin_cos();
        let see = |p: Vec3| {
            let p = Vec3::new(p.x * tc - p.z * ts, p.y, p.x * ts + p.z * tc);
            Vec3::new(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
        };
        // Turned about its own middle.
        let stood = |p: Vec3| see(p + Vec3::X * 1.2);
        // A little nearer is a little larger.
        let seen: Vec<Vec3> = beast
            .corners
            .iter()
            .map(|k| {
                let p = stood(k.at);
                let near = FAR / (FAR - p.z);
                Vec3::new(p.x * near, p.y * near, p.z)
            })
            .collect();
        let low = seen.iter().fold(Vec3::MAX, |a, b| a.min(*b));
        let high = seen.iter().fold(Vec3::MIN, |a, b| a.max(*b));
        let size = (high - low).truncate();
        let scale = ((bw - 60.0) / size.x).min((bh - 50.0) / size.y);
        let middle = (low + high) * 0.5;
        for t in beast.triangles.chunks_exact(3) {
            let k = [0, 1, 2].map(|i| beast.corners[t[i] as usize]);
            let p = [0, 1, 2].map(|i| {
                let q = (seen[t[i] as usize] - middle) * scale;
                Vec3::new(x0 + bw * 0.5 + q.x, y0 + bh * 0.5 - q.y, q.z)
            });
            // Every face is lit as one flat piece.
            let n = (k[1].at - k[0].at)
                .cross(k[2].at - k[0].at)
                .normalize_or_zero();
            // Turned to whoever looks.
            let to_eye = Vec3::Z * FAR - stood(k[0].at);
            let n = if see(n).dot(to_eye) < 0.0 { -n } else { n };
            let sun = n.dot(light).max(0.0);
            let lit = 0.30 + 0.16 * n.y + 1.15 * sun;
            let area = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate());
            if area.abs() < 1e-6 {
                continue;
            }
            let min = p[0].min(p[1]).min(p[2]);
            let max = p[0].max(p[1]).max(p[2]);
            for y in min.y.max(0.0) as usize..=(max.y as usize).min(h - 1) {
                for x in min.x.max(0.0) as usize..=(max.x as usize).min(w - 1) {
                    let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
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
                    depth[y * w + x] = z;
                    let mut ink = k[0].tint * a + k[1].tint * b + k[2].tint * c;
                    let on = |i: usize| {
                        k[0].on_marks[i] * a + k[1].on_marks[i] * b + k[2].on_marks[i] * c
                    };
                    if on(2) > 0.0 {
                        let mark = soft(&marks, AROUND, ALONG, on(0), on(1), true);
                        ink = ink.lerp(DYE, 0.90 * on(2) * mark);
                    }
                    if k[0].hide != Hide::Bare {
                        let on = |i: usize| {
                            k[0].on_hide[i] * a + k[1].on_hide[i] * b + k[2].on_hide[i] * c
                        };
                        let p = &hides[k[0].hide as usize - 1];
                        ink *= soft(p, TEXELS, TEXELS, on(0), on(1), false);
                    }
                    all[y * w + x] = ink * lit * 1.75;
                }
            }
        }
    }
    // The hides themselves, twice across so that the seams show; the marks
    // unrolled, tail to the left and back in the middle.
    let mut tile = |x0: usize, y0: usize, tw: usize, th: usize, rule: &dyn Fn(f32, f32) -> Vec3| {
        for y in 0..th * FINE {
            for x in 0..tw * FINE {
                all[(y0 * FINE + y) * w + x0 * FINE + x] =
                    rule(x as f32 / (tw * FINE) as f32, y as f32 / (th * FINE) as f32);
            }
        }
    };
    let inks = [
        Vec3::new(0.30, 0.26, 0.18),
        Vec3::new(0.22, 0.21, 0.18),
        Vec3::new(0.33, 0.29, 0.21),
        Vec3::new(0.50, 0.44, 0.33),
    ];
    for (k, hide) in hides.iter().enumerate() {
        tile(30 + k * 220, 1130, 200, 340, &|u, v| {
            let (u, v) = (u * 200.0 / 170.0, v * 2.0);
            inks[k] * soft(hide, TEXELS, TEXELS, u, v, false) * 1.3
        });
    }
    tile(920, 1130, 650, 340, &|u, v| {
        let (i, j) = ((v * AROUND as f32) as usize, (u * ALONG as f32) as usize);
        Vec3::new(0.40, 0.32, 0.20).lerp(DYE, marks[j * AROUND + i])
    });
    let mut out = format!("P6 {W} {H} 255\n").into_bytes();
    for y in 0..H {
        for x in 0..W {
            let mut sum = Vec3::ZERO;
            for k in 0..FINE * FINE {
                let v = all[(y * FINE + k / FINE) * w + x * FINE + k % FINE];
                sum += v.clamp(Vec3::ZERO, Vec3::ONE);
            }
            let v = sum / (FINE * FINE) as f32;
            out.extend(v.to_array().map(|v| (v.powf(1.0 / 2.2) * 255.0) as u8));
        }
    }
    std::fs::write(&file, out).expect("the picture can be written");
    println!("{} triangles in {file}", beast.triangles.len() / 3);
}
