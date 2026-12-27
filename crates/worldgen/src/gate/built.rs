//! The gate as its Builders made it: an arch of worn stones on two carved
//! feet, dark crystal grown through it where the stone is gone, a line of
//! their writing round the arch and a name over it.
//!
//! What is written is true: that light turns within and that another gate is
//! far off; and over the arch, whose gate it leads to.
//!
//! The mouth hangs inside with room to spare on every side, so that all the
//! light that is bent is bent within the arch.

use super::Gate;
use super::stand::On;
use crate::rubble::body::dice;
use crate::seed::{Subsystem, derive};
use crate::tongue::Line;
use glam::{Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Dots of its skin, each way.
pub const SIDE: usize = 512;

/// The arch is so many times as wide as the mouth.
pub const ROOM: f32 = 2.5;
/// Half as thick and half as deep as a stone of the arch is, metres.
const HALF: f32 = 0.34;
const DEEP: f32 = 0.46;
/// Of those, the share that is flat before the edge is cut off.
const FLAT: f32 = 0.62;
const STONES: usize = 12;
/// How far round from the crown the arch goes on each side.
const END: f32 = 1.65;
/// A face is broken up into pieces of this size where stone is gone.
const PIECE: f32 = 0.17;

/// What runs round the arch.
const SAYING: &str = "within light turn! far gate be!";

/// The gate's shape: three corners to a face, in metres from the middle of
/// its floor, x east, y up, z south.
#[derive(Clone, Debug, Default)]
pub struct Built {
    pub corners: Vec<Vec3>,
    /// Where on the skin each corner lies, in dots.
    pub on: Vec<Vec2>,
}

/// A part of the skin: its corner, and how wide and high it is.
#[derive(Clone, Copy)]
struct Part(f32, f32, f32, f32);

/// Plain stone in five shades, from the darkest.
const SHADES: [f32; 5] = [0.62, 0.85, 1.0, 1.18, 1.45];
const STONE: f32 = 102.0;
const PLAIN: f32 = 190.0;
/// Under it the crystals' colours, then the writing round the arch in two
/// rows, then the name and the chain on the feet.
const GEMS: Part = Part(0.0, 192.0, 512.0, 32.0);
const ROUND: [Part; 2] = [Part(0.0, 226.0, 510.0, 48.0), Part(0.0, 276.0, 510.0, 48.0)];
const NAME: Part = Part(0.0, 326.0, 210.0, 62.0);
const CHAIN: Part = Part(214.0, 326.0, 110.0, 62.0);

/// The name over a gate: whose gate it leads to.
fn name(leads_to: On) -> &'static str {
    match leads_to {
        On::World => "far world gate",
        On::Moon(_) => "far moon gate",
    }
}

struct Mason {
    built: Built,
    seed: u64,
    rolls: u64,
}

impl Mason {
    fn roll(&mut self) -> f32 {
        self.rolls += 1;
        dice(self.seed, self.rolls) as f32
    }

    fn face(&mut self, p: [Vec3; 4], on: [Vec2; 4]) {
        for k in [0, 1, 2, 0, 2, 3] {
            self.built.corners.push(p[k]);
            self.built.on.push(on[k]);
        }
    }

    /// Plain stone of a shade: some window of it, as large as the face.
    fn stone(&mut self, p: [Vec3; 4], shade: usize) -> [Vec2; 4] {
        const DOTS: f32 = 42.0; // to a metre
        let wide = ((p[1] - p[0]).length() * DOTS).clamp(2.0, STONE - 4.0);
        let high = ((p[3] - p[0]).length() * DOTS).clamp(2.0, PLAIN - 4.0);
        let x = shade as f32 * STONE + 2.0 + self.roll() * (STONE - 4.0 - wide);
        let y = 2.0 + self.roll() * (PLAIN - 4.0 - high);
        [
            Vec2::new(x, y),
            Vec2::new(x + wide, y),
            Vec2::new(x + wide, y + high),
            Vec2::new(x, y + high),
        ]
    }

    /// Whether the stone is gone at a place.
    fn gone(&self, p: Vec3) -> bool {
        let at = |far: f32| {
            let q = p * far;
            let (low, part) = (q.floor(), q - q.floor());
            let ease = part * part * (Vec3::splat(3.0) - 2.0 * part);
            let mut all = 0.0;
            for k in 0..8 {
                let step = Vec3::new((k & 1) as f32, (k >> 1 & 1) as f32, (k >> 2) as f32);
                let c = low + step + 64.0;
                let own = (c.x + 128.0 * (c.y + 128.0 * c.z)) as u64;
                let w = step * ease + (Vec3::ONE - step) * (Vec3::ONE - ease);
                all += dice(self.seed ^ 77, own) as f32 * w.x * w.y * w.z;
            }
            all
        };
        0.70 * at(0.9) + 0.30 * at(3.1) > 0.645
    }

    /// A face of stone with what is gone from it left out.
    fn worn(&mut self, p: [Vec3; 4], on: [Vec2; 4]) {
        let n = ((p[1] - p[0]).length() / PIECE).ceil().max(1.0) as usize;
        let m = ((p[3] - p[0]).length() / PIECE).ceil().max(1.0) as usize;
        let mut kept = Vec::new();
        let place = |i: usize, j: usize| {
            let mut at = Vec2::new(i as f32, j as f32);
            // Broken edges are not straight.
            if i > 0 && j > 0 && i < n && j < m {
                let own = (i * 31 + j * 57) as u64 ^ p[0].x.to_bits() as u64;
                at.x += (dice(self.seed ^ 5, own) as f32 - 0.5) * 0.8;
                at.y += (dice(self.seed ^ 6, own) as f32 - 0.5) * 0.8;
            }
            let (a, b) = (at.x / n as f32, at.y / m as f32);
            let point = p[0].lerp(p[1], a).lerp(p[3].lerp(p[2], a), b);
            (point, on[0].lerp(on[1], a).lerp(on[3].lerp(on[2], a), b))
        };
        for i in 0..n {
            for j in 0..m {
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| place(i, j));
                for three in [[0, 1, 2], [0, 2, 3]] {
                    let t = three.map(|k: usize| c[k]);
                    if !self.gone((t[0].0 + t[1].0 + t[2].0) / 3.0) {
                        kept.push(t);
                    }
                }
            }
        }
        // Whole, it is two faces and no more.
        if kept.len() == n * m * 2 {
            return self.face(p, on);
        }
        for (point, on) in kept.into_iter().flatten() {
            self.built.corners.push(point);
            self.built.on.push(on);
        }
    }

    /// A block with its edges worn off, from `low` to `high`; carved on the
    /// sides that look along the line through, if a part of the skin is told.
    fn block(
        &mut self,
        middle: Vec2,
        size: Vec2,
        low: f32,
        high: f32,
        carved: Option<Part>,
        shade: usize,
    ) {
        const EDGE: f32 = 0.035;
        let ring = |q: f32, y: f32| {
            [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].map(|(x, z)| {
                Vec3::new(
                    middle.x + x * (size.x * 0.5 - q),
                    y,
                    middle.y + z * (size.y * 0.5 - q),
                )
            })
        };
        let rings = [
            ring(EDGE, low),
            ring(0.0, low + EDGE),
            ring(0.0, high - EDGE),
            ring(EDGE, high),
        ];
        for i in 0..4 {
            let j = (i + 1) % 4;
            for (k, worn) in [
                (0, shade.saturating_sub(1)),
                (1, shade),
                (2, (shade + 1).min(4)),
            ] {
                let p = [rings[k][i], rings[k][j], rings[k + 1][j], rings[k + 1][i]];
                match carved {
                    // The skin's rows run downwards.
                    Some(Part(x, y, w, h)) if k == 1 && i % 2 == 0 => {
                        let on = [(0.0, h), (w, h), (w, 0.0), (0.0, 0.0)];
                        self.face(p, on.map(|(a, b)| Vec2::new(x + a, y + b)));
                    }
                    _ => {
                        let on = self.stone(p, worn);
                        self.face(p, on);
                    }
                }
            }
        }
        let on = self.stone(rings[3], shade);
        self.face(rings[3], on);
    }

    /// A six-sided crystal: from where, which way, how long and how thick.
    fn crystal(&mut self, at: Vec3, way: Vec3, long: f32, thick: f32) {
        let way = way.normalize_or(Vec3::Y);
        let (a, b) = way.any_orthonormal_pair();
        let turn = self.roll() * TAU;
        let ring = |far: f32, wide: f32| {
            [0, 1, 2, 3, 4, 5].map(|k| {
                let (s, c) = (turn + k as f32 * TAU / 6.0).sin_cos();
                at + way * far + (a * c + b * s) * wide
            })
        };
        let (low, high) = (ring(0.0, thick * 0.8), ring(long * 0.78, thick));
        let tip = at + way * long + a * thick * 0.35;
        for i in 0..6 {
            let j = (i + 1) % 6;
            for top in [false, true] {
                // One colour to a face.
                let Part(x, y, w, h) = GEMS;
                let gem = Vec2::new(
                    x + 1.0 + self.roll() * (w - 2.0),
                    y + 1.0 + self.roll() * (h - 2.0),
                );
                let corners = if top {
                    [high[i], high[j], tip]
                } else {
                    [low[i], low[j], high[j]]
                };
                self.built.corners.extend(corners);
                self.built.on.extend([gem; 3]);
                if !top {
                    self.built.corners.extend([low[i], high[j], high[i]]);
                    self.built.on.extend([gem; 3]);
                }
            }
        }
    }
}

impl Built {
    /// The gate round that mouth, whose middle hangs `middle` metres over
    /// the floor.
    pub fn round(seed: u64, gate: &Gate, middle: f32) -> Self {
        let mut m = Mason {
            built: Self::default(),
            seed: derive(seed, Subsystem::Gates, 1),
            rolls: 0,
        };
        let rr = gate.mouth as f32 * ROOM + HALF;
        let on_arch = |a: f32, x: f32, z: f32| {
            let q = rr + x;
            Vec3::new(a.sin() * q, middle + a.cos() * q, z)
        };
        // The arch: eight-sided stones, every other one a little prouder.
        const CUT: [(f32, f32); 8] = [
            (1.0, FLAT),
            (FLAT, 1.0),
            (-FLAT, 1.0),
            (-1.0, FLAT),
            (-1.0, -FLAT),
            (-FLAT, -1.0),
            (FLAT, -1.0),
            (1.0, -FLAT),
        ];
        for i in 0..STONES {
            let share = |k: usize| -END + 2.0 * END * k as f32 / STONES as f32;
            let (from, to) = (share(i) + 0.006, share(i + 1) - 0.006);
            let by = if i % 2 == 1 { 1.05 } else { 1.0 };
            let (h, d) = (HALF * by, DEEP * by);
            for t in 0..3 {
                let a = from + (to - from) * t as f32 / 3.0;
                let b = from + (to - from) * (t + 1) as f32 / 3.0;
                for k in 0..8 {
                    let ((x, z), (y, w)) = (CUT[k], CUT[(k + 1) % 8]);
                    let p = [
                        on_arch(a, x * h, z * d),
                        on_arch(b, x * h, z * d),
                        on_arch(b, y * h, w * d),
                        on_arch(a, y * h, w * d),
                    ];
                    let on = if k == 1 || k == 5 {
                        // Read from the left, on either side.
                        let along = |a: f32| {
                            let s = (a + END) / (2.0 * END);
                            if k == 1 { s } else { 1.0 - s }
                        };
                        let row = usize::from(along((a + b) * 0.5) > 0.5);
                        let Part(x, y, w, h) = ROUND[row];
                        let at = |a: f32| x + (along(a) * 2.0 - row as f32).clamp(0.0, 1.0) * w;
                        let (top, foot) = if k == 1 { (y, y + h) } else { (y + h, y) };
                        [
                            Vec2::new(at(a), top),
                            Vec2::new(at(b), top),
                            Vec2::new(at(b), foot),
                            Vec2::new(at(a), foot),
                        ]
                    } else {
                        m.stone(p, if k % 2 == 0 { 4 } else { 2 })
                    };
                    m.worn(p, on);
                }
            }
            // Its two ends, seen in the joints and where it is broken.
            for a in [from, to] {
                let ring = CUT.map(|(x, z)| on_arch(a, x * h, z * d));
                for k in [0, 2, 4] {
                    let p = [ring[0], ring[k + 1], ring[k + 2], ring[(k + 3) % 8]];
                    let on = m.stone(p, 0);
                    m.face(p, on);
                }
            }
        }
        // Within it, long crystals head to foot, two abreast; and small ones
        // where the stone is gone.
        const LONG: usize = 26;
        for i in 0..LONG {
            for z in [-0.16, 0.16] {
                let a = -END + 2.0 * END * (i as f32 + 0.15 * m.roll()) / LONG as f32;
                let (x, y) = ((m.roll() - 0.5) * 0.15, (m.roll() - 0.5) * 0.08);
                let from = on_arch(a, x, z + y);
                let x = (m.roll() - 0.5) * 0.15;
                let to = on_arch(a + 2.0 * END / LONG as f32 * 1.75, x, z);
                let thick = 0.125 + 0.045 * m.roll();
                m.crystal(from, to - from, (to - from).length(), thick);
            }
        }
        for _ in 0..150 {
            let a = (m.roll() * 2.0 - 1.0) * END;
            let (s, c) = (m.roll() * TAU).sin_cos();
            let (x, z) = (c * HALF, s * DEEP);
            // Not towards the mouth, where one walks.
            if x < -0.15 || !m.gone(on_arch(a, x, z)) {
                continue;
            }
            let out = on_arch(a, x * 2.0, z * 1.6) - on_arch(a, 0.0, 0.0);
            let bent = Vec3::new(m.roll(), m.roll(), m.roll()) - 0.5;
            let (long, thick) = (0.20 + 0.24 * m.roll(), 0.034 + 0.04 * m.roll());
            m.crystal(
                on_arch(a, x * 0.45, z * 0.45),
                out.normalize() + bent * 0.5,
                long,
                thick,
            );
        }
        // Its feet: a stone with the chain, and slabs on it, each reaching
        // further out than the last.
        let foot = FRAC_PI_2.max(END).sin() * rr + 0.18;
        for side in [-1.0, 1.0] {
            let at = Vec2::new(side * foot, 0.0);
            let slab = |m: &mut Mason, more: f32, low, high, shade| {
                m.block(
                    at,
                    Vec2::new(1.15 + more, 1.40 + more),
                    low,
                    high,
                    None,
                    shade,
                );
            };
            slab(&mut m, 0.16, -0.7, 0.05, 2);
            m.block(at, Vec2::new(1.15, 1.40), 0.05, 0.70, Some(CHAIN), 2);
            slab(&mut m, 0.10, 0.72, 0.86, 3);
            slab(&mut m, 0.24, 0.88, 1.10, 2);
            for _ in 0..4 {
                let from = Vec3::new(
                    at.x + (m.roll() - 0.3) * 0.5 * side,
                    0.95,
                    (m.roll() - 0.5) * 1.1,
                );
                let way = Vec3::new(side * 0.4 * m.roll(), 1.0, (m.roll() - 0.5) * 0.5);
                let (long, thick) = (0.45 + 0.3 * m.roll(), 0.07 + 0.045 * m.roll());
                m.crystal(from, way, long, thick);
            }
        }
        // The sill, level with the floor.
        let inside = (foot - 0.66) * 2.0;
        m.block(Vec2::ZERO, Vec2::new(inside, 1.2), -0.5, 0.03, None, 1);
        // The name over it, and the slabs that carry it and that it carries.
        let top = middle + rr + HALF - 0.07;
        let wide = 0.69 * NAME.2 / NAME.3;
        let mut over = |x: f32, z: f32, low: f32, high: f32, carved, shade| {
            m.block(
                Vec2::ZERO,
                Vec2::new(x, z),
                top + low,
                top + high,
                carved,
                shade,
            );
        };
        over(wide * 0.58, 0.90, -0.39, -0.18, None, 1);
        over(wide * 0.80, 1.00, -0.19, 0.01, None, 2);
        over(wide, 1.17, 0.0, 0.69, Some(NAME), 2);
        over(wide + 0.15, 1.35, 0.71, 0.84, None, 3);
        over(wide + 0.39, 1.60, 0.86, 1.07, None, 2);
        for k in 0..7 {
            let (s, c) = (k as f32 * 0.9).sin_cos();
            let out = if k == 0 { 0.0 } else { 0.15 + 0.18 * m.roll() };
            let from = Vec3::new(c * out * 1.6, top + 0.96, s * out);
            let lean = if k == 0 { 0.0 } else { 0.33 };
            let long = if k == 0 { 0.78 } else { 0.30 + 0.3 * m.roll() };
            let thick = if k == 0 {
                0.10
            } else {
                0.045 + 0.04 * m.roll()
            };
            m.crystal(from, Vec3::new(c * lean, 1.0, s * lean), long, thick);
        }
        m.built
    }
}

/// The skin that all its faces share: red, green, blue as light is counted,
/// row by row. `leads_to` is whose gate it leads to.
pub fn skin(seed: u64, leads_to: On) -> Vec<Vec3> {
    let seed = derive(seed, Subsystem::Gates, 2);
    let mut dots = vec![Vec3::ZERO; SIDE * SIDE];
    let hash = |x: usize, y: usize, by: usize| {
        dice(seed ^ by as u64, ((x / by) * 4099 + y / by) as u64) as f32
    };
    // Dark stone with rust in it, uneven in four sizes.
    let stone = |x: usize, y: usize| {
        let grain = 0.22 * hash(x, y, 1)
            + 0.26 * hash(x, y, 2)
            + 0.28 * hash(x, y, 6)
            + 0.24 * hash(x, y, 19);
        let plain = Vec3::new(0.036, 0.034, 0.034).lerp(
            Vec3::new(0.125, 0.112, 0.102),
            (grain * 1.25 - 0.15).clamp(0.0, 1.0),
        );
        let rust = 0.55 * hash(x, y, 9) + 0.45 * hash(x + 3, y + 5, 4);
        plain.lerp(
            Vec3::new(0.17, 0.080, 0.042),
            0.4 * ((rust - 0.62) / 0.2).clamp(0.0, 1.0),
        )
    };
    let mut paint = |part: Part, dot: &dyn Fn(usize, usize, f32, f32) -> Vec3| {
        let Part(x0, y0, w, h) = part;
        for y in y0 as usize..(y0 + h) as usize {
            for x in x0 as usize..((x0 + w) as usize).min(SIDE) {
                let (u, v) = ((x as f32 + 0.5 - x0) / w, (y as f32 + 0.5 - y0) / h);
                dots[y * SIDE + x] = dot(x, y, u, v);
            }
        }
    };
    for (k, shade) in SHADES.iter().enumerate() {
        paint(Part(k as f32 * STONE, 0.0, STONE, PLAIN), &|x, y, _, _| {
            stone(x, y) * *shade
        });
    }
    // Black diamond: a few faces throw back sea-green, violet or rose.
    paint(GEMS, &|x, y, _, _| {
        let own = hash(x + 700, y + 700, 4);
        let tint = match own {
            v if v < 0.10 => Vec3::new(0.030, 0.150, 0.140),
            v if v < 0.18 => Vec3::new(0.050, 0.060, 0.180),
            v if v < 0.25 => Vec3::new(0.120, 0.045, 0.160),
            v if v < 0.29 => Vec3::new(0.190, 0.080, 0.120),
            v => Vec3::splat(0.012 + 0.030 * v),
        };
        tint * 1.1
    });
    // What is cut lies deeper and is darker; its upper edge catches light.
    let cut = |x: usize, y: usize, deep: f32, over: f32| {
        let left = if hash(x + 90, y + 40, 7) > 0.86 {
            0.3
        } else {
            1.0
        };
        let lit = (deep - over).clamp(-1.0, 1.0) * left;
        stone(x, y) * 1.12 * (1.0 - 0.78 * deep * left) * (1.0 - 0.35 * lit)
    };
    let written = |text: &str| Line::told(text).expect("the Builders' own words");
    // A sign is 1.55 high with the room above and below it.
    const TALL: f64 = 1.55;
    let saying = written(SAYING);
    let round = |row: usize| {
        let (saying, cut) = (&saying, &cut);
        move |x: usize, y: usize, u: f32, v: f32| {
            // Three times round the arch.
            let along = (f64::from(u) + row as f64) * 1.5;
            let at = along.fract() * (saying.long + 1.4) - 0.7;
            let deep = |v: f32| saying.cut(at, (1.0 - f64::from(v)) * TALL - 0.275);
            cut(x, y, deep(v), deep(v - 1.0 / 48.0))
        }
    };
    paint(ROUND[0], &round(0));
    paint(ROUND[1], &round(1));
    let name = written(name(leads_to));
    let signs = f64::from(NAME.2 / NAME.3) * TALL;
    paint(NAME, &|x, y, u, v| {
        let at = f64::from(u) * signs - (signs - name.long) * 0.5;
        let deep = |v: f32| name.cut(at, (1.0 - f64::from(v)) * TALL - 0.275);
        cut(x, y, deep(v), deep(v - 1.0 / 62.0))
    });
    // The chain: an eight-sided link with a lozenge in it, and half a lozenge
    // at each end that the next one shares.
    paint(CHAIN, &|x, y, u, v| {
        let deep = |v: f32| {
            let (a, b) = (((u - 0.5) * CHAIN.2 / CHAIN.3).abs(), (v - 0.5).abs());
            let eight = a.max(b).max((a + b) * std::f32::consts::FRAC_1_SQRT_2);
            let link = (eight - 0.27).abs() < 0.035;
            let gem = a + b < 0.12 || (0.5 * CHAIN.2 / CHAIN.3 - a) + b < 0.15;
            let bar = b < 0.03 && a > 0.30;
            f32::from(u8::from(link || gem || bar || (b - 0.41).abs() < 0.025))
        };
        cut(x, y, deep(v), deep(v - 1.0 / 62.0))
    });
    dots
}

#[cfg(test)]
mod tests {
    use super::super::stand::BENDS;
    use super::*;

    fn gate() -> Gate {
        Gate::new(0.96, 0.5, BENDS)
    }

    #[test]
    fn nothing_of_it_stands_where_light_bends_or_one_walks() {
        let g = gate();
        let middle = (g.mouth + g.bends) as f32;
        let built = Built::round(9, &g, middle);
        assert_eq!(built.corners.len(), built.on.len());
        assert_eq!(built.corners.len() % 3, 0);
        let heart = Vec3::new(0.0, middle, 0.0);
        let reach = (g.mouth + g.bends) as f32;
        for p in &built.corners {
            // The sill lies in the floor; all else stays well away.
            if p.y > 0.04 {
                assert!(p.distance(heart) > reach * 1.35, "{p}");
            }
        }
        // A sensible count for something that is always whole.
        assert!(
            built.corners.len() / 3 < 9000,
            "{}",
            built.corners.len() / 3
        );
        let again = Built::round(9, &g, middle);
        assert_eq!(built.corners, again.corners);
    }

    #[test]
    fn its_skin_holds_every_face_and_is_written_on() {
        let g = gate();
        let built = Built::round(9, &g, 1.1);
        for on in &built.on {
            assert!(
                on.min_element() >= 0.0 && on.max_element() <= SIDE as f32,
                "{on}"
            );
        }
        let (moon, world) = (skin(9, On::Moon(2)), skin(9, On::World));
        assert_ne!(moon, world);
        assert!(
            moon.iter()
                .all(|c| c.min_element() >= 0.0 && c.max_element() < 0.6)
        );
    }
}
