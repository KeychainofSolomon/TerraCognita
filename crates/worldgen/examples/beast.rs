//! Draws a beast of `beast.rs` from four sides, and its hides, for judging
//! it: `cargo run --release --example beast -- beast.ppm [horned|upright]
//! [fine]`. Without `fine` it is made of few, large faces.

use glam::{Vec2, Vec3};
use tc_worldgen::beast::{ALONG, AROUND, Beast, Hide, SKIN, Skin, TEXELS, marks, picture};

const W: usize = 1600;
const H: usize = 1500;
/// Points drawn for each one kept, each way.
const FINE: usize = 2;
const GROUND: Vec3 = Vec3::new(0.0035, 0.0080, 0.0130);
/// How a beast is shown.
struct Shown {
    beast: Beast,
    /// Its marks, if it has any, and what they are made of.
    marks: Option<Vec<f32>>,
    dye: Vec3,
    /// Or one skin painted for all of it.
    skin: Option<Skin>,
    /// How far off whoever looks stands, in metres, and what they look at.
    far: f32,
    middle: Vec3,
    /// Turned by, seen from above by, the box it is drawn in, and from what
    /// height up it has to fit in there.
    views: [(f32, f32, [usize; 4], f32); 4],
    /// The hides below, and their colours.
    hides: [(Hide, Vec3); 4],
}

fn horned(crunched: bool) -> Shown {
    Shown {
        beast: Beast::horned_monitor(crunched),
        marks: Some(marks(1)),
        dye: Vec3::new(0.034, 0.024, 0.016),
        skin: None,
        far: 13.0,
        middle: Vec3::new(-1.2, 0.0, 0.0),
        views: [
            (0.66, 0.30, [0, 0, 1600, 760], -1.0),
            (0.0, 0.10, [0, 760, 800, 330], -1.0),
            (-1.35, 0.12, [800, 760, 400, 330], -1.0),
            (2.45, 0.42, [1200, 760, 400, 330], -1.0),
        ],
        hides: [
            (Hide::Beads, Vec3::new(0.30, 0.26, 0.18)),
            (Hide::Bosses, Vec3::new(0.22, 0.21, 0.18)),
            (Hide::Cracks, Vec3::new(0.33, 0.29, 0.21)),
            (Hide::Horn, Vec3::new(0.50, 0.44, 0.33)),
        ],
    }
}

fn upright(crunched: bool) -> Shown {
    let beast = Beast::upright_monitor(crunched);
    Shown {
        skin: Some(beast.painted(0.050)),
        beast,
        marks: None,
        dye: Vec3::ZERO,
        far: 6.0,
        middle: Vec3::new(-0.2, 1.0, 0.0),
        views: [
            (0.78, -0.10, [0, 0, 940, 1100], -1.0),
            (0.55, -0.02, [940, 0, 660, 560], 1.62),
            (0.0, 0.04, [940, 600, 660, 500], -1.0),
            (-2.2, 0.12, [940, 1110, 660, 380], -1.0),
        ],
        hides: [
            (Hide::Cracks, Vec3::new(0.062, 0.062, 0.034) * 2.0),
            (Hide::Bands, Vec3::new(0.255, 0.205, 0.105)),
            (Hide::Horn, Vec3::new(0.20, 0.19, 0.13)),
            (Hide::Horn, Vec3::new(0.40, 0.33, 0.21)),
        ],
    }
}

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
    let asked = |what: &str| std::env::args().skip(2).any(|a| a == what);
    let crunched = !asked("fine");
    let shown = if asked("upright") {
        upright(crunched)
    } else {
        horned(crunched)
    };
    let (beast, marks, dye) = (&shown.beast, shown.marks.as_deref(), shown.dye);
    let hides: Vec<Vec<Vec3>> = Hide::WORN.iter().map(|h| picture(*h)).collect();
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
            let lit = 0.30 + 0.16 * n.y + 1.15 * sun;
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
                    let mut ink = k[0].tint * a + k[1].tint * b + k[2].tint * c;
                    let on = |i: usize| {
                        k[0].on_marks[i] * a + k[1].on_marks[i] * b + k[2].on_marks[i] * c
                    };
                    if let Some(marks) = marks.filter(|_| on(2) > 0.0) {
                        let mark = soft(marks, AROUND, ALONG, on(0), on(1), true);
                        ink = ink.lerp(dye, 0.90 * on(2) * mark);
                    }
                    if k[0].hide != Hide::Bare {
                        let on = |i: usize| {
                            k[0].on_hide[i] * a + k[1].on_hide[i] * b + k[2].on_hide[i] * c
                        };
                        let p = &hides[k[0].hide as usize - 1];
                        ink *= soft(p, TEXELS, TEXELS, on(0), on(1), false);
                    }
                    if let Some(skin) = &shown.skin {
                        // The dot it falls on, and no other.
                        let q = skin.at[face];
                        let q = (q[0] * a + q[1] * b + q[2] * c).as_uvec2();
                        let q = q.min(glam::UVec2::splat(SKIN as u32 - 1));
                        ink = skin.dots[(q.y as usize) * SKIN + q.x as usize] * 1.35;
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
    for (k, (hide, ink)) in shown.hides.into_iter().enumerate() {
        if shown.skin.is_some() {
            break;
        }
        let hide = &hides[hide as usize - 1];
        tile(30 + k * 220, 1130, 200, 340, &|u, v| {
            let (u, v) = (u * 200.0 / 170.0, v * 2.0);
            ink * soft(hide, TEXELS, TEXELS, u, v, false) * 1.3
        });
    }
    if let Some(skin) = &shown.skin {
        tile(30, 1130, 340, 340, &|u, v| {
            let (x, y) = ((u * SKIN as f32) as usize, (v * SKIN as f32) as usize);
            skin.dots[y * SKIN + x] * 1.6
        });
    }
    if let Some(marks) = marks {
        tile(920, 1130, 650, 340, &|u, v| {
            let (i, j) = ((v * AROUND as f32) as usize, (u * ALONG as f32) as usize);
            Vec3::new(0.40, 0.32, 0.20).lerp(dye, marks[j * AROUND + i])
        });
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
