//! Draws a beast of `beast.rs` from four sides, and its skin, for judging
//! it: `cargo run --release --example beast -- beast.ppm [horned|upright|squatter|rollback|rolled|condor|bog|silverleap]
//! [fine]`. Without `fine` it is made of few, large faces.

use glam::{Vec2, Vec3};
use tc_worldgen::beast::{Beast, Paint, Skin};

const W: usize = 1600;
const H: usize = 1500;
/// Points drawn for each one kept, each way.
const FINE: usize = 2;
const GROUND: Vec3 = Vec3::new(0.0035, 0.0080, 0.0130);
/// How a beast is shown.
struct Shown {
    beast: Beast,
    skin: Skin,
    /// How far off whoever looks stands, in metres, and what they look at.
    far: f32,
    middle: Vec3,
    /// Turned by, seen from above by, the box it is drawn in, and from what
    /// height up it has to fit in there.
    views: [(f32, f32, [usize; 4], f32); 4],
}

fn horned(crunched: bool) -> Shown {
    let beast = Beast::horned_monitor(crunched);
    let marks = Beast::horned_marks(1);
    Shown {
        skin: beast.painted(Paint {
            side: 512,
            plates: 0.120,
            marks: Some((&marks, Vec3::new(0.012, 0.009, 0.007))),
        }),
        beast,
        far: 11.0,
        middle: Vec3::new(-0.9, 0.5, 0.0),
        views: [
            (0.72, 0.16, [0, 0, 1600, 760], -1.0),
            (0.0, 0.08, [0, 760, 800, 330], -1.0),
            (-1.35, 0.12, [800, 760, 400, 330], -1.0),
            (1.35, 0.10, [1200, 760, 400, 330], -1.0),
        ],
    }
}

fn upright(crunched: bool) -> Shown {
    let beast = Beast::upright_monitor(crunched);
    Shown {
        skin: beast.painted(Paint {
            side: 256,
            plates: 0.050,
            marks: None,
        }),
        beast,
        far: 6.0,
        middle: Vec3::new(-0.2, 1.0, 0.0),
        views: [
            (0.78, -0.10, [0, 0, 940, 1100], -1.0),
            (0.55, -0.02, [940, 0, 660, 560], 1.62),
            (0.0, 0.04, [940, 600, 660, 500], -1.0),
            (-2.2, 0.12, [940, 1110, 660, 380], -1.0),
        ],
    }
}

/// A beast in one small painted skin, seen from before and aside, its head,
/// its side, and from behind.
fn standing(beast: Beast, side: usize, plates: f32, far: f32, head: (f32, f32)) -> Shown {
    Shown {
        skin: beast.painted(Paint {
            side,
            plates,
            marks: None,
        }),
        beast,
        far,
        middle: Vec3::new(0.0, head.0 * 0.5, 0.0),
        views: [
            (0.72, 0.20, [0, 0, 940, 1100], -1.0),
            (1.15, 0.12, [940, 0, 660, 560], head.1),
            (0.0, 0.10, [940, 600, 660, 500], -1.0),
            (-2.3, 0.45, [940, 1110, 660, 380], -1.0),
        ],
    }
}

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "beast.ppm".into());
    let asked = |what: &str| std::env::args().skip(2).any(|a| a == what);
    let crunched = !asked("fine");
    let shown = if asked("upright") {
        upright(crunched)
    } else if asked("squatter") {
        standing(
            Beast::cliff_squatter(crunched),
            256,
            0.048,
            4.0,
            (0.25, 0.18),
        )
    } else if asked("rolled") {
        standing(
            Beast::rollback(crunched, true),
            256,
            0.042,
            3.5,
            (0.8, -1.0),
        )
    } else if asked("rollback") {
        standing(
            Beast::rollback(crunched, false),
            256,
            0.042,
            4.5,
            (0.6, 0.06),
        )
    } else if asked("condor") {
        standing(Beast::condor(crunched), 256, 0.050, 5.0, (1.5, 1.0))
    } else if asked("bog") {
        standing(Beast::bog_horse(crunched), 512, 0.070, 8.0, (1.7, 1.25))
    } else if asked("silverleap") {
        standing(Beast::silverleap(crunched), 512, 0.060, 7.0, (2.0, 1.30))
    } else {
        horned(crunched)
    };
    let (beast, skin) = (&shown.beast, &shown.skin);
    let (w, h) = (W * FINE, H * FINE);
    let mut all = vec![GROUND; w * h];
    let mut depth = vec![f32::MIN; w * h];
    let light = Vec3::new(-0.35, 0.80, 0.50).normalize();
    for (turn, above, place, from) in shown.views {
        let [x0, y0, bw, bh] = place.map(|v| (v * FINE) as f32);
        let (ts, tc) = turn.sin_cos();
        let (s, c) = above.sin_cos();
        let see = |p: Vec3| {
            let p = Vec3::new(p.x * tc - p.z * ts, p.y, p.x * ts + p.z * tc);
            Vec3::new(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
        };
        // Turned about its own middle.
        let stood = |p: Vec3| see(p - shown.middle);
        // A little nearer is a little larger.
        let seen: Vec<Vec3> = beast
            .corners
            .iter()
            .map(|k| {
                let p = stood(k.at);
                let near = shown.far / (shown.far - p.z);
                Vec3::new(p.x * near, p.y * near, p.z)
            })
            .collect();
        let framed = || {
            let kept = beast.corners.iter().zip(&seen);
            kept.filter(|(k, _)| k.at.y > from).map(|(_, p)| *p)
        };
        let low = framed().fold(Vec3::MAX, |a, b| a.min(b));
        let high = framed().fold(Vec3::MIN, |a, b| a.max(b));
        let size = (high - low).truncate();
        let scale = ((bw - 60.0) / size.x).min((bh - 50.0) / size.y);
        let middle = (low + high) * 0.5;
        for (face, t) in beast.triangles.chunks_exact(3).enumerate() {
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
            let to_eye = Vec3::Z * shown.far - stood(k[0].at);
            let n = if see(n).dot(to_eye) < 0.0 { -n } else { n };
            let sun = n.dot(light).max(0.0);
            // Softly: most of its light is in the paint.
            let lit = 0.46 + 0.14 * n.y + 0.72 * sun;
            let area = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate());
            if area.abs() < 1e-6 {
                continue;
            }
            let min = p[0].min(p[1]).min(p[2]);
            let max = p[0].max(p[1]).max(p[2]);
            for y in min.y.max(y0) as usize..=(max.y.max(0.0) as usize).min((y0 + bh) as usize - 1)
            {
                for x in
                    min.x.max(x0) as usize..=(max.x.max(0.0) as usize).min((x0 + bw) as usize - 1)
                {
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
                    // The dot it falls on, and no other.
                    let q = skin.at[face];
                    let q = (q[0] * a + q[1] * b + q[2] * c).as_uvec2();
                    let q = q.min(glam::UVec2::splat(skin.side as u32 - 1));
                    let ink = skin.dots[q.y as usize * skin.side + q.x as usize];
                    all[y * w + x] = ink * lit * 2.36;
                }
            }
        }
    }
    // The skin itself, laid flat.
    let (left, top, wide) = (30 * FINE, 1130 * FINE, 340 * FINE);
    for (x, y) in (0..wide).flat_map(|y| (0..wide).map(move |x| (x, y))) {
        let (i, j) = (x * skin.side / wide, y * skin.side / wide);
        all[(top + y) * w + left + x] = skin.dots[j * skin.side + i] * 1.6;
    }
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
