//! The paint of what is worn: cloth and what is woven, sewn or dyed in it,
//! metal, stones and beads. All of it is grown from its place, as the hides
//! are, and is as dirty as they are.

use super::paint::cloud;
use super::robe::{Cloth, Weave};
use super::{BONE, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::TAU;

/// What a piece of metal is, told in the third of its marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Work {
    /// Round, stamped. Its place is from -1 to 1 both ways.
    Coin = 0,
    /// Square, with an engraved edge and sign. As a coin.
    Plate = 1,
    /// A band or a sheet: metres along it, and from 0 to 1 across.
    Band = 2,
    /// A ray, a chain, a wire: from 0 to 1 across and along.
    Ray = 3,
    /// Cut glass. As a coin.
    Stone = 4,
    /// A leaf or a petal: from -1 to 1 across, from 0 to 1 along.
    Leaf = 5,
    /// Beads on a string: metres along it, and from 0 to 1 around.
    Beads = 6,
    /// A plume: as a leaf.
    Plume = 7,
}

const WORKS: [Work; 8] = [
    Work::Coin,
    Work::Plate,
    Work::Band,
    Work::Ray,
    Work::Stone,
    Work::Leaf,
    Work::Beads,
    Work::Plume,
];

impl Work {
    pub(super) fn of(mark: f32) -> Self {
        WORKS[(mark.round() as usize).min(7)]
    }

    /// Dots across a piece of it, if that is so many whatever its size.
    pub(super) fn dots(self) -> Option<f32> {
        match self {
            Work::Coin => Some(13.0),
            Work::Plate => Some(20.0),
            Work::Stone => Some(11.0),
            _ => None,
        }
    }
}

fn saw(x: f32) -> f32 {
    x - x.floor()
}

/// From 0 to 1 and back.
fn tooth(x: f32) -> f32 {
    (saw(x) - 0.5).abs() * 2.0
}

fn hash(a: f32, b: f32, salt: u64) -> f32 {
    cloud(
        Vec3::new(a.floor() + 0.5, b.floor() + 0.5, 0.0) * 7.31,
        1.0,
        salt,
    )
}

/// Metal, glass, beads and plumes. `on` is where on it a spot lies.
pub(super) fn worked(p: Vec3, n: Vec3, tint: Vec3, on: Vec3, deep: f32) -> Vec3 {
    let work = Work::of(on.z);
    let at = Vec2::new(on.x, on.y);
    let far = at.length();
    let turn = at.y.atan2(at.x) / TAU + 0.5;
    // Hammered, and scratched.
    let dent = cloud(p, 0.011, 101) - 0.5;
    let scratch = smooth(0.70, 0.90, cloud(p * Vec3::new(1.0, 0.25, 1.0), 0.006, 102));
    let shade = Vec3::ONE.lerp(Vec3::new(0.30, 0.24, 0.24), deep);
    // How much light a spot throws back, and how much of the dark that never
    // is rubbed off lies in it.
    let (bright, dirt) = match work {
        Work::Coin => {
            let rim = smooth(0.74, 0.82, far);
            let ring = smooth(0.10, 0.02, (far - 0.70).abs());
            let star = smooth(0.25, 0.60, tooth(turn * 6.0)) * smooth(0.62, 0.50, far);
            let boss = smooth(0.26, 0.16, far);
            (
                0.42 + 0.34 * rim + 0.30 * star + 0.34 * boss + 0.22 * at.y,
                0.85 * ring + 0.45 * (1.0 - star) * smooth(0.62, 0.5, far) * (1.0 - boss),
            )
        }
        Work::Plate => {
            let edge = at.x.abs().max(at.y.abs());
            let line = smooth(0.10, 0.03, (edge - 0.78).abs());
            let sign = at.x.abs() + at.y.abs();
            let sign = smooth(0.12, 0.04, (sign - 0.50).abs()).max(smooth(0.20, 0.12, sign));
            let pearls = smooth(0.4, 0.7, tooth(at.x * 4.0) * tooth(at.y * 4.0));
            let pearls = pearls * smooth(0.82, 0.88, edge);
            (
                0.50 + 0.24 * at.y + 0.22 * pearls,
                (0.90 * line).max(0.95 * sign),
            )
        }
        Work::Band => {
            // Pearls along both edges, and a zigzag cut between them.
            let edge = (at.y - 0.5).abs() * 2.0;
            let pearl = tooth(at.x / 0.013);
            let rows = smooth(0.60, 0.72, edge);
            let zig = (tooth(at.x / 0.044) - (0.5 + (at.y - 0.5) * 1.5)).abs();
            let zig = smooth(0.22, 0.08, zig) * (1.0 - rows);
            (
                0.40 + 0.42 * rows * smooth(0.3, 0.8, pearl) + 0.26 * (1.0 - edge),
                (0.75 * rows * smooth(0.4, 0.1, pearl)).max(0.80 * zig),
            )
        }
        Work::Ray => {
            let ridge = 1.0 - (at.x - 0.5).abs() * 2.0;
            let link = smooth(0.75, 0.95, tooth(at.y * 7.0));
            (
                0.26 + 0.52 * ridge + 0.24 * at.y,
                0.35 * link * (1.0 - at.y),
            )
        }
        Work::Stone => {
            // Facets round a flat table, each with its own light.
            let facet = (turn * 7.0).floor();
            let own = cloud(p + Vec3::splat(facet * 3.7), 0.9, 103);
            let table = smooth(0.52, 0.44, far);
            let lit = 0.16 + 0.75 * own + 0.35 * table * (0.5 + at.y);
            let glint = smooth(0.24, 0.12, at.distance(Vec2::new(-0.22, 0.28)));
            let ink = tint * lit * (1.0 - 0.55 * smooth(0.78, 1.0, far));
            return (ink + Vec3::splat(0.26) * glint) * shade;
        }
        Work::Leaf => {
            let rib = smooth(0.16, 0.05, at.x.abs());
            let vein = tooth(at.y * 5.0 - at.x.abs() * 1.3);
            let vein = smooth(0.22, 0.06, vein) * smooth(0.95, 0.7, at.x.abs());
            (
                0.40 + 0.26 * at.y + 0.20 * at.x.signum() * (1.0 - rib),
                (0.80 * rib).max(0.60 * vein),
            )
        }
        Work::Beads => {
            // Balls on a string, two colours and a pale one now and then.
            let k = (at.x / 0.021).floor();
            let t = saw(at.x / 0.021) * 2.0 - 1.0;
            let ball = (1.0 - t * t).max(0.0).sqrt();
            let round = (at.y * TAU).sin();
            let ink = match k as i32 % 7 {
                0 | 4 => BONE * 0.9,
                2 => Vec3::new(0.030, 0.070, 0.110),
                _ => tint,
            };
            let lit = (0.16 + 0.70 * ball) * (0.80 + 0.35 * round);
            let glint = smooth(0.25, 0.05, Vec2::new(t + 0.2, round - 0.7).length());
            return (ink * lit * 1.35 + Vec3::splat(0.12) * glint) * shade;
        }
        Work::Plume => {
            // Barbs that run out from the quill, split here and there, and an
            // eye near its end.
            let barb = tooth(at.y * 17.0 - at.x.abs() * 2.6);
            let split = smooth(
                0.80,
                0.92,
                cloud(Vec3::new(on.y * 9.0, on.x.signum(), p.z * 9.0), 1.0, 104),
            );
            let quill = smooth(0.14, 0.05, at.x.abs());
            let eye = Vec2::new(at.x * 0.62, (at.y - 0.76) * 3.4).length();
            let ink = tint * (0.45 + 0.75 * barb) * (1.0 - 0.7 * split);
            let ink = ink.lerp(BONE * 0.55, quill * smooth(0.75, 0.5, at.y));
            let ink = ink.lerp(Vec3::new(0.200, 0.120, 0.020), smooth(0.62, 0.50, eye));
            let ink = ink.lerp(Vec3::new(0.012, 0.030, 0.060), smooth(0.36, 0.26, eye));
            return ink * shade * (0.80 + 0.30 * n.y);
        }
    };
    let tarnish = smooth(0.46, 0.74, cloud(p, 0.045, 105)) * 0.60;
    let lit = (bright + 0.42 * dent + 0.16 * n.y).clamp(0.0, 1.2);
    let ink = tint * (0.14 + 1.25 * lit * lit);
    let ink = ink.lerp(ink * 1.7 + 0.030, 0.55 * scratch * smooth(0.4, 0.7, lit));
    let dark = tint * 0.10 + Vec3::new(0.004, 0.007, 0.006);
    let ink = ink.lerp(ink * 0.45 + Vec3::new(0.004, 0.010, 0.008), tarnish);
    ink.lerp(dark, dirt.clamp(0.0, 1.0)) * shade
}

/// What is worked into a cloth, and how much each thread of it stands out.
/// Across it and up from its hem, in metres.
fn worked_in(cloth: Cloth, weave: &Weave, tint: Vec3, u: f32, v: f32) -> Vec3 {
    let [dark, red, green, light] = weave.inks;
    let size = weave.size;
    match cloth {
        Cloth::Plain => tint,
        Cloth::Pieced => {
            // Patches sewn on: crosses and lozenges in turn, between bands.
            let (w, h) = (0.150 * size, 0.165 * size);
            let (row, col) = ((v / h).floor(), (u / w).floor());
            let (x, y) = (saw(u / w) - 0.5, saw(v / h));
            if y < 0.09 {
                return green;
            }
            if y < 0.17 {
                return dark;
            }
            let y = (y - 0.585) / 0.83;
            if x.abs() > 0.44 {
                return dark;
            }
            if (row + col) as i32 & 1 == 0 {
                let cross = (x.abs() - y.abs() * 0.9).abs();
                if cross < 0.075 {
                    dark
                } else if x.abs() > y.abs() * 0.9 && x.abs() > 0.30 {
                    light
                } else {
                    red
                }
            } else {
                let loz = x.abs() + y.abs();
                if loz < 0.17 {
                    light * 0.75
                } else if loz < 0.36 {
                    dark
                } else {
                    red
                }
            }
        }
        Cloth::Stitched => {
            // Counted stitches: squares in squares, and combs between them.
            let q = |x: f32| (x / 0.011).floor() * 0.011;
            let (u, v) = (q(u), q(v));
            let w = 0.132 * size;
            let (x, y) = (saw(u / w) - 0.5, saw(v / w) - 0.5);
            let ring = x.abs().max(y.abs());
            let col = (u / w).floor() as i32;
            let on = if col % 3 == 1 {
                tooth(v / (0.5 * w) + x.abs() * 1.6) > 0.55
            } else {
                tooth(ring * 4.6) > 0.52 && (x.abs() - y.abs()).abs() > 0.045
            };
            let gap = hash(u / 0.011, v / 0.011, 110) > 0.80;
            match (on, gap) {
                (true, false) => red,
                (true, true) => light,
                _ => tint,
            }
        }
        Cloth::Beaded => {
            // Strings of beads side by side; at the hem a band of lozenges.
            let line = tooth(u / 0.024);
            let bead = tooth(v / 0.017 + 0.5 * (u / 0.024).floor());
            if v < 0.13 {
                let loz = tooth(u / 0.075) * 0.5 + tooth(v / 0.13) * 0.5;
                return if tooth(loz * 2.2) > 0.5 {
                    light
                } else {
                    dark * 2.2
                };
            }
            let spark = hash(u / 0.024, v / 0.034, 111) > 0.78;
            let ink = if spark { red } else { light };
            ink * (0.45 + 0.35 * bead + 0.35 * (1.0 - line))
        }
        Cloth::Coins => {
            // Silver sewn on in rows, like the scales of a fish, with strips
            // of the red ground between and a great row down the middle.
            let (w, h) = (0.046, 0.040);
            let row = (v / h).floor();
            let x = saw(u / w + 0.5 * (row as i32 & 1) as f32) - 0.5;
            let y = saw(v / h) - 0.45;
            let far = Vec2::new(x, y * 0.87).length();
            let bare = row as i32 % 4 == 3 || hash(u / w, v / h, 112) > 0.86;
            if bare || far > 0.47 {
                return red * (0.65 + 0.5 * tooth(u / 0.012));
            }
            let silver = Vec3::new(0.300, 0.295, 0.270);
            silver * (0.45 + 0.9 * (0.47 - far) + 0.9 * y) * (0.8 + 0.4 * hash(u / w, v / h, 113))
        }
        Cloth::Woven => {
            let (x, y) = (tooth(u / (0.070 * size)), tooth(v / (0.090 * size)));
            let loz = x + y;
            if tooth(loz * 1.5) > 0.52 {
                light * 0.75
            } else {
                dark * 2.5
            }
        }
        Cloth::Mirrors => {
            let w = 0.165 * size;
            let row = (v / w).floor();
            let x = saw(u / w + 0.5 * (row as i32 & 1) as f32) - 0.5;
            let y = saw(v / w) - 0.5;
            let far = Vec2::new(x, y).length();
            let turn = y.atan2(x) / TAU;
            if far < 0.17 {
                // Glass that shows a grey sky above and dark ground below.
                Vec3::new(0.200, 0.230, 0.250) * (0.55 + 3.4 * y).clamp(0.18, 1.1)
            } else if far < 0.22 {
                dark
            } else if far < 0.36 && tooth(turn * 8.0) > 0.35 {
                [red, light][(row as i32 & 1) as usize]
            } else if (x + y).abs().min((x - y).abs()) < 0.045 && far > 0.48 {
                tint * 0.5
            } else {
                tint
            }
        }
        Cloth::Rings => {
            // Tied before it was dyed: pale where the string kept the dye out,
            // and nowhere sharp.
            let w = 0.090 * size;
            let row = (v / w).floor();
            let q = Vec2::new(saw(u / w + 0.5 * (row as i32 & 1) as f32), saw(v / w)) - 0.5;
            let wild = cloud(Vec3::new(u, v, 0.0), 0.025, 114) - 0.5;
            let far = q.length() + 0.16 * wild;
            let ring = smooth(0.10, 0.02, (far - 0.31).abs()).max(smooth(0.11, 0.05, far));
            tint.lerp(light, 0.80 * ring)
        }
    }
}

/// The paint of a spot on cloth: what is worked into it, threads, folds
/// rubbed pale where they stand out, dirt, and the light on it. `on` is how
/// far into its border it lies, how far across, and how far up from its hem.
pub(super) fn cloth_of(
    p: Vec3,
    n: Vec3,
    tint: Vec3,
    on: Vec3,
    deep: f32,
    weave: Option<&Weave>,
) -> Vec3 {
    let (cloth, u) = Cloth::of(on.y);
    let v = on.z;
    let mut ground = tint;
    if let Some(weave) = weave {
        // No thread lies quite where it should.
        let slack = |salt| 0.006 * (cloud(Vec3::new(u, v, 0.0), 0.05, salt) - 0.5);
        // The edge of a stripe is a row of small teeth.
        let teeth = 0.0035 * (tooth(u / 0.022) - 0.5);
        ground = match weave.stripe(on.x + slack(86) + teeth) {
            Some((yarn, k, t)) => {
                // Every other one has a figure in it.
                let figure = match k % 3 {
                    0 => 1.0,
                    1 => 0.62 + 0.62 * f32::from(u8::from(tooth(u / 0.036) > t)),
                    _ => 0.70 + 0.45 * f32::from(u8::from(tooth(u / 0.020) > 0.5)),
                };
                yarn * 0.86 * figure * (1.0 - 0.45 * smooth(0.14, 0.02, t.min(1.0 - t)))
            }
            None => {
                // What is worked in keeps the shadow of its folds.
                let plain = weave.dye.element_sum().max(1e-4);
                let fold = (tint.element_sum() / plain).clamp(0.35, 1.2);
                match cloth {
                    Cloth::Plain => tint,
                    Cloth::Stitched | Cloth::Mirrors | Cloth::Rings => {
                        let ink = worked_in(cloth, weave, tint, u + slack(87), v + slack(88));
                        ink.lerp(ink * fold, 0.5)
                    }
                    _ => worked_in(cloth, weave, tint, u + slack(87), v + slack(88)) * fold,
                }
            }
        };
    }
    // Dry streaks that run down it, as from a brush.
    let run = cloud(Vec3::new(u / 0.016, v / 0.30, 0.0), 1.0, 81);
    let rubbed = smooth(0.60, 0.86, run) * smooth(0.35, 0.65, cloud(p, 0.16, 82));
    let sunk = smooth(0.42, 0.18, run);
    // Warp and weft.
    let thread = cloud(Vec3::new(u * 3.0, v, 0.0), 0.012, 83) - 0.5
        + 0.7 * (cloud(Vec3::new(u, v * 3.0, 0.0), 0.012, 89) - 0.5);
    let faded = cloud(p, 0.24, 84);
    let tone = 0.62 + 0.34 * thread + 0.26 * (faded - 0.5) - 0.24 * sunk + 0.16 * n.y;
    let light = 0.18 + 1.02 * tone.clamp(0.0, 1.0);
    let ink = ground * light;
    let ink = ink.lerp(ink * 1.6 + 0.009, 0.60 * rubbed);
    let stain = 1.0 - 0.42 * smooth(0.56, 0.78, cloud(p, 0.13, 85));
    // Dust and mud have climbed up from the ground, higher in some places.
    let mud = smooth(0.42, 0.18, p.y + 0.22 * cloud(p, 0.09, 90));
    let ink = ink.lerp(Vec3::new(0.050, 0.036, 0.022) * light, 0.62 * mud);
    let shade = Vec3::ONE.lerp(Vec3::new(0.26, 0.20, 0.24), deep);
    ink * stain * shade
}
