//! Draws a beast of `beast.rs` from four sides, and its skin, for judging
//! it: `cargo run --release --example forms -- beast.ppm [horned|lizard-man|squatter|rollback|rolled|roc|aloft|bog|silverleap]
//! [fine] [round] [pull=1.6] [film=DIR for=30]`. Without `fine` it is made of few, large faces.

use glam::{Vec2, Vec3};
use tc_worldgen::beast::acts::Kind;
use tc_worldgen::beast::{
    Beast, Course, FLIES, Flier, GREAT, LAUNCHED, Moment, Shape, Skin, TAKES, Wants, Wings,
};
use tc_worldgen::gravity::Pull;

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

/// A beast seen from before and aside, its head, its side, and from behind;
/// or, with `round`, from before, behind, above and below.
fn shown(kind: Shape, crunched: bool, pull: Pull, round: bool) -> Shown {
    // How far off, how high it stands, and from where up its head begins.
    let (far, high, head, middle) = match kind {
        Shape::Horned => (11.0, 1.6, 0.35, -0.9),
        Shape::Of(Kind::LizardMan) => (6.0, 2.0, 1.62, -0.2),
        Shape::Of(Kind::CliffSquatter) => (4.0, 0.25, 0.18, 0.0),
        Shape::Of(Kind::Rollback) => (4.5, 0.6, 0.06, 0.0),
        Shape::Rolled => (3.5, 0.8, -1.0, 0.0),
        Shape::Roc => (12.0, 3.6, 2.9, 0.0),
        Shape::RocAloft => (22.0, 4.2, -1.0, 0.0),
        Shape::Of(Kind::BogHorse) => (8.0, 1.6, 0.95, 0.0),
        Shape::Of(Kind::Silverleap) => (7.0, 2.0, 1.30, 0.0),
        Shape::Of(_) => (7.0, 1.8, 0.9, 0.0),
    };
    let beast = kind.grown(crunched, pull);
    Shown {
        skin: kind.painted(&beast),
        beast,
        far,
        middle: Vec3::new(middle, high * 0.5, 0.0),
        views: if round {
            [
                (1.571, 0.06, [0, 0, 800, 740], -1.0),
                (-1.571, 0.10, [800, 0, 800, 740], -1.0),
                (0.6, 1.25, [0, 750, 800, 740], -1.0),
                (0.7, -0.75, [800, 750, 800, 740], -1.0),
            ]
        } else {
            [
                (0.72, 0.20, [0, 0, 940, 1100], -1.0),
                (1.15, 0.12, [940, 0, 660, 560], head),
                (0.0, 0.10, [940, 600, 660, 500], -1.0),
                (-2.3, 0.45, [940, 1110, 660, 380], -1.0),
            ]
        },
    }
}

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "beast.ppm".into());
    let asked = |what: &str| std::env::args().skip(2).any(|a| a == what);
    let crunched = !asked("fine");
    let kind = Shape::ALL
        .into_iter()
        .find(|k| asked(k.name()))
        .unwrap_or(Shape::Horned);
    // `pull=1.6` for one born where so much pulls.
    let pull = std::env::args()
        .find_map(|a| a.strip_prefix("pull=")?.parse().ok())
        .map_or(Pull::EARTH, Pull);
    let mut shown = shown(kind, crunched, pull, asked("round"));
    // The roc in motion: `film=DIR for=30` draws its launch and so many
    // seconds of flight, 25 pictures for each, as DIR/0000.ppm and on, and
    // writes DIR/path.txt: where the eye is and where the roc, in metres.
    let Some(dir) = std::env::args().find_map(|a| Some(a.strip_prefix("film=")?.to_owned())) else {
        picture(&shown, false, &file);
        return;
    };
    let long: f32 = std::env::args()
        .find_map(|a| a.strip_prefix("for=")?.parse().ok())
        .unwrap_or(30.0);
    let flight = Shape::RocAloft.grown(true, pull).flight(pull, 1.2);
    let mut flier = Flier::launched(flight, pull, 1.2);
    let start = flier.height as f32;
    // The eye follows it as someone would who films it: a little late.
    let mut eye = Vec3::new(0.3, 1.1, 0.0) * GREAT;
    let mut path = String::new();
    let (mut soars, mut felt) = (false, 0.0);
    let leap = (TAKES * 25.0) as usize;
    for n in 0..leap + (long * 25.0) as usize {
        let (moment, on, follows) = if n < leap {
            let t = n as f32 / leap as f32;
            (Moment::Launches(t), Vec3::ZERO, eye)
        } else {
            let t = (n - leap) as f64 / 25.0;
            let [x, z] = flier.at;
            // It sets out for a column of warm air, some way off and aside.
            let warm = [260.0f64, 190.0];
            let r = (x - warm[0]).hypot(z - warm[1]);
            let rising = 3.2 * (-(r / 95.0).powi(2)).exp();
            soars |= rising > 1.2;
            if n > leap {
                flier.step(
                    1.0 / 25.0,
                    &Wants {
                        height: 13.0,
                        rising,
                        course: match t {
                            _ if soars => Course::Soars,
                            t if t < 5.0 => Course::To(0.0),
                            _ => Course::To((warm[1] - 35.0 - z).atan2(warm[0] - x)),
                        },
                    },
                );
            }
            felt = rising;
            let [x, z] = flier.at.map(|v| v as f32);
            let gone = Vec3::new(LAUNCHED.x * GREAT + x, flier.height as f32, z);
            (Moment::Flies(Wings::of(&flier)), gone - FLIES * GREAT, gone)
        };
        shown.beast = Shape::roc_at(crunched, pull, moment);
        let round = glam::Quat::from_rotation_y(-flier.heads as f32);
        let hinge = FLIES * GREAT;
        if n >= leap {
            for c in &mut shown.beast.corners {
                c.at = hinge + round * (c.at - hinge);
            }
            eye += (follows - eye) * Vec3::new(0.45, 0.05, 0.45);
        } else if n > leap * 7 / 10 {
            let part = (n - leap * 7 / 10) as f32 / (leap * 3 / 10) as f32;
            let to = Vec3::new(LAUNCHED.x * GREAT, start - 1.4, 0.0);
            eye += (to - eye) * 0.25 * part;
        }
        shown.views = [(0.85, 0.05, [0, 0, 1600, 1100], -1.0); 4];
        shown.far = 40.0;
        shown.middle = eye - on;
        picture(&shown, true, &format!("{dir}/{n:04}.ppm"));
        path += &format!(
            "{} {} {} {} {} {} {} {} {} {felt}\n",
            eye.x,
            eye.y,
            eye.z,
            flier.at[0],
            flier.height,
            flier.at[1],
            flier.effort,
            flier.heads,
            flier.leans
        );
    }
    std::fs::write(format!("{dir}/path.txt"), path).expect("the path can be written");
}

/// Draws it, and writes that down. What moves is always seen from the same
/// distance.
fn picture(shown: &Shown, moves: bool, file: &str) {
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
        let (scale, middle) = if moves {
            (bw / 18.0, Vec3::ZERO)
        } else {
            (scale, middle)
        };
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
    std::fs::write(file, out).expect("the picture can be written");
    println!("{} triangles in {file}", beast.triangles.len() / 3);
}
