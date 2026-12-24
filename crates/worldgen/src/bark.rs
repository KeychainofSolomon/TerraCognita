//! Bark, drawn by rule. See `docs/research/bark.md`.
//!
//! Bark is a dead skin that has to give way as the trunk inside it grows.
//! How it gives way is what tells one tree from another, and there are three
//! main ways. Each is one picture here, a field of heights that repeats
//! without a seam:
//!
//! - **Furrowed**: it tears lengthwise. The ridges between the tears split
//!   and join again, which leaves long diamonds. Oak, elm, ash, willow.
//! - **Plated**: it cracks across as well, and comes off in scales, layer
//!   under layer. Pine, spruce, alder.
//! - **Fibrous**: it does not tear but shreds into long strands. Redwood,
//!   sequoia, yew. With hardly any depth it is a smooth bark, with the short
//!   level pores through which a young stem breathes. Hazel, poinciana.
//!
//! A kind of tree has a [`Bark`]: which picture, how large, how deep. All
//! three pictures average to the same tone, so that a trunk keeps its colour
//! from far, where the pattern can no longer be seen.

/// Which way a bark gives way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skin {
    /// No bark: canes, stems of fungi.
    None = 0,
    Furrowed = 1,
    Plated = 2,
    Fibrous = 3,
}

/// The bark of one kind of plant.
#[derive(Clone, Copy, Debug)]
pub struct Bark {
    pub skin: Skin,
    /// Metres around the trunk, and along it, that one picture covers on a
    /// grown tree.
    pub wide: f32,
    pub long: f32,
    /// From 0, flat, to 1: how deep its furrows look on a grown trunk.
    pub deep: f32,
    /// Its colour high on the tree, where it is young, if that differs.
    pub young: Option<[f32; 3]>,
}

impl Bark {
    pub const NONE: Self = Self::of(Skin::None, 1.0, 1.0, 0.0);

    pub const fn of(skin: Skin, wide: f32, long: f32, deep: f32) -> Self {
        Self {
            skin,
            wide,
            long,
            deep,
            young: None,
        }
    }

    /// Skin and depth in one number below a half, as a corner carries it:
    /// tenths for the skin, the rest for how deep it is here.
    pub fn packed(&self, share: f32) -> f32 {
        if self.skin == Skin::None {
            return 0.0;
        }
        f32::from(self.skin as u8) * 0.1 + 0.005 + 0.085 * (self.deep * share).clamp(0.0, 1.0)
    }
}

/// Points along the side of a picture.
pub const SIDE: u32 = 128;
const N: usize = SIDE as usize;

fn mix(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}

/// A number from 0 to 1 for a cell of a grid that repeats.
fn chance(x: i32, y: i32, across: i32, along: i32, salt: u32) -> f32 {
    let (x, y) = (x.rem_euclid(across) as u32, y.rem_euclid(along) as u32);
    mix(x.wrapping_mul(0x9e37) ^ y.wrapping_mul(0x79b9_0001) ^ salt.wrapping_mul(0x85eb_ca6b))
        as f32
        / u32::MAX as f32
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Soft noise from 0 to 1 with so many bumps across and along the picture.
fn bumps(u: f32, v: f32, across: i32, along: i32, salt: u32) -> f32 {
    let (x, y) = (u * across as f32, v * along as f32);
    let (i, j) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(0.0, 1.0, x - i), smooth(0.0, 1.0, y - j));
    let at = |a: i32, b: i32| chance(i as i32 + a, j as i32 + b, across, along, salt);
    let low = at(0, 0) + (at(1, 0) - at(0, 0)) * fx;
    let high = at(0, 1) + (at(1, 1) - at(0, 1)) * fx;
    low + (high - low) * fy
}

/// Ridges that split and join. Two families of furrows run up the trunk,
/// one leaning left and one right; between them stand long diamonds.
fn furrowed(u: f32, v: f32) -> (f32, f32) {
    // No furrow is straight.
    let stray = (bumps(u, v, 3, 5, 1) - 0.5) * 0.17 + (bumps(u, v, 7, 13, 2) - 0.5) * 0.06;
    let lean = (bumps(u, v, 2, 3, 3) - 0.5) * 0.12;
    let family = |turn: f32, salt: u32| {
        let x = (u + stray + turn * lean) * 6.0 + turn * v * 2.0;
        // Each furrow opens and closes along its way, so ridges join over it.
        let open = 0.35 + 0.65 * smooth(0.22, 0.62, bumps(u, v, 6, 9, salt));
        let away = (x - x.round()).abs();
        smooth(0.02, 0.30, away / open)
    };
    let ridge = family(1.0, 4) * family(-1.0, 5);
    // Ridges are cracked across here and there, and rough on top.
    let level = v * 22.0 + (bumps(u, v, 12, 11, 6) - 0.5) * 2.4;
    let crack = 1.0
        - 0.40
            * (1.0 - smooth(0.0, 0.16, (level - level.round()).abs()))
            * smooth(0.50, 0.70, bumps(u, v, 14, 14, 7));
    let rough = 0.80 + 0.20 * bumps(u, v, 40, 26, 8);
    (ridge * crack * rough, bumps(u, v, 5, 6, 9))
}

/// Scales that come off in layers: plates longer than wide, each at a height
/// of its own, ragged at the edge and lifting at the lower end, with thinner
/// flakes on top. Cracks between them open and close.
fn plated(u: f32, v: f32) -> (f32, f32) {
    let cells = |across: i32, along: i32, ragged: f32, salt: u32| {
        // Edges are torn, not cut: they stray at three sizes.
        let stray = |k: u32| {
            (bumps(u, v, 6, 6, salt + k) - 0.5)
                + 0.55 * (bumps(u, v, 17, 15, salt + k + 2) - 0.5)
                + 0.35 * (bumps(u, v, 41, 37, salt + k + 4) - 0.5)
        };
        let (x, y) = (
            (u + stray(6) * ragged) * across as f32,
            (v + stray(7) * ragged) * along as f32,
        );
        let (i, j) = (x.floor() as i32, y.floor() as i32);
        let (mut first, mut second, mut own, mut low) = (9.0f32, 9.0f32, 0.0, 0.0);
        for b in -2..=2 {
            for a in -2..=2 {
                let lot = |s| chance(i + a, j + b, across, along, salt + s);
                let dx = (i + a) as f32 + 0.05 + 0.9 * lot(3) - x;
                let dy = (j + b) as f32 + 0.05 + 0.9 * lot(4) - y;
                // Measured by the longer side, which makes them blocky.
                let away = (dx.abs().powf(2.6) + dy.abs().powf(2.6)).powf(1.0 / 2.6);
                if away < first {
                    second = first;
                    first = away;
                    own = lot(5);
                    low = dy;
                } else {
                    second = second.min(away);
                }
            }
        }
        (second - first, own, low)
    };
    let (edge, own, low) = cells(5, 3, 0.10, 20);
    let (small, flake, lift) = cells(9, 8, 0.07, 140);
    let open = smooth(0.25, 0.70, bumps(u, v, 7, 5, 260));
    let plate = smooth(0.0, 0.05 + 0.26 * open, edge + 0.05 * (1.0 - open));
    // Height up the trunk grows with v: `low` is above 0 below the middle.
    let level = 0.50 + 0.30 * own + 0.22 * low.clamp(-0.6, 0.6);
    let flakes = 0.84 + 0.10 * flake + 0.16 * lift.clamp(-0.5, 0.5)
        - 0.20 * (1.0 - smooth(0.0, 0.16, small)) * smooth(0.35, 0.60, bumps(u, v, 9, 9, 261));
    let rough = 0.84 + 0.16 * bumps(u, v, 43, 31, 262);
    (
        (plate * level * flakes * rough * 1.25).clamp(0.0, 1.0),
        own * 0.6 + flake * 0.4,
    )
}

/// Long strands that part and lie over one another, hair upon strand upon
/// bundle; and a few faint, short, level pores.
fn fibrous(u: f32, v: f32) -> (f32, f32) {
    let stray = (bumps(u, v, 3, 3, 70) - 0.5) * 0.09
        + (bumps(u, v, 7, 6, 71) - 0.5) * 0.035
        + (bumps(u, v, 15, 12, 78) - 0.5) * 0.012;
    let s = u + stray;
    // Each strand is a ridge with a sharp edge, and ends somewhere.
    let strands = |across: i32, along: i32, salt: u32| {
        let x = s * across as f32;
        let i = x.floor();
        let own = bumps((i + 0.5) / across as f32, v, across, along, salt);
        let round = 1.0 - (2.0 * (x - i) - 1.0).abs().powf(2.5);
        smooth(0.10, 0.90, own) * 0.75 + 0.25 - 0.55 * (1.0 - round)
    };
    let bundle = bumps(s, v, 6, 2, 72);
    let mut h = 0.26 * bundle
        + 0.46 * strands(15, 4, 73)
        + 0.26 * strands(37, 9, 74)
        + 0.12 * bumps(s, v, 64, 16, 79);
    // Where bundles have parted, a deep slit that narrows to nothing.
    let gap = s * 5.0 + (bumps(s, v, 5, 3, 80) - 0.5) * 0.5;
    let wide = 0.26 * smooth(0.30, 0.75, bumps(u, v, 5, 3, 75));
    if wide > 0.035 {
        h *= 0.15 + 0.85 * smooth(wide * 0.3, wide + 0.05, (gap - gap.round()).abs());
    }
    let (x, y) = (u * 7.0, v * 17.0);
    let (i, j) = (x.floor(), y.floor());
    let lot = |k| chance(i as i32, j as i32, 7, 17, k);
    if lot(76) > 0.80 {
        let dx = (x - i - 0.35 - 0.3 * lot(81)) / (0.16 + 0.14 * lot(77));
        let dy = (y - j - 0.3 - 0.4 * lot(82)) / 0.16;
        h += 0.12 * (1.0 - smooth(0.3, 1.0, dx * dx + dy * dy));
    }
    (h.clamp(0.0, 1.0), bundle)
}

/// The three pictures in turn, each from full size down: red is how light a
/// spot is, green and blue which way it leans around and along the trunk,
/// alpha a tone of its own for each ridge or plate.
pub fn textures() -> Vec<Vec<Vec<u8>>> {
    [furrowed as fn(f32, f32) -> (f32, f32), plated, fibrous]
        .iter()
        .map(|draw| {
            let at = |x: i32, y: i32| {
                let place = |k: i32| (k.rem_euclid(N as i32) as f32 + 0.5) / N as f32;
                draw(place(x), place(y))
            };
            let all: Vec<(f32, f32)> = (0..N * N)
                .map(|k| at((k % N) as i32, (k / N) as i32))
                .collect();
            let height = |x: i32, y: i32| {
                let n = N as i32;
                all[(y.rem_euclid(n) * n + x.rem_euclid(n)) as usize].0
            };
            // Little light gets down into a furrow, and what stands above
            // its surroundings catches more of it.
            let mut light: Vec<f32> = (0..(N * N) as i32)
                .map(|k| {
                    let (x, y) = (k % N as i32, k / N as i32);
                    let around: f32 = [(-4, 0), (4, 0), (0, -4), (0, 4)]
                        .iter()
                        .map(|(a, b)| height(x + a, y + b))
                        .sum::<f32>()
                        / 4.0;
                    let h = height(x, y);
                    (0.50 + 0.85 * h + 0.55 * (h - around)).max(0.25)
                })
                .collect();
            // The same average for all, so that no bark changes the tone of
            // a trunk seen from far.
            let mean = light.iter().sum::<f32>() / light.len() as f32;
            light.iter_mut().for_each(|l| *l /= mean);
            let mut level: Vec<[f32; 4]> = (0..(N * N) as i32)
                .map(|k| {
                    let (x, y) = (k % N as i32, k / N as i32);
                    [
                        light[k as usize] * 0.5,
                        0.5 + (height(x + 1, y) - height(x - 1, y)) * 0.9,
                        0.5 + (height(x, y + 1) - height(x, y - 1)) * 0.9,
                        all[k as usize].1,
                    ]
                    .map(|v| v.clamp(0.0, 1.0))
                })
                .collect();
            let mut sizes = Vec::new();
            let mut n = N;
            loop {
                sizes.push(
                    level
                        .iter()
                        .flat_map(|p| p.map(|v| (v * 255.0).round() as u8))
                        .collect(),
                );
                if n == 1 {
                    return sizes;
                }
                n /= 2;
                level = (0..n * n)
                    .map(|k| {
                        let (x, y) = (k % n * 2, k / n * 2);
                        std::array::from_fn(|c| {
                            (level[y * n * 2 + x][c]
                                + level[y * n * 2 + x + 1][c]
                                + level[(y + 1) * n * 2 + x][c]
                                + level[(y + 1) * n * 2 + x + 1][c])
                                / 4.0
                        })
                    })
                    .collect();
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_repeat_without_a_seam_and_share_one_tone() {
        for (name, sizes) in ["furrowed", "plated", "fibrous"].iter().zip(textures()) {
            let red = |x: usize, y: usize| f32::from(sizes[0][(y * N + x) * 4]);
            // The step over the picture's edge is no greater than steps within it.
            let step = |a: usize, b: usize| {
                (0..N).map(|k| (red(a, k) - red(b, k)).abs()).sum::<f32>() / N as f32
            };
            let rise = |a: usize, b: usize| {
                (0..N).map(|k| (red(k, a) - red(k, b)).abs()).sum::<f32>() / N as f32
            };
            let within = (1..N).map(|x| step(x, x - 1)).fold(0.0, f32::max);
            let up = (1..N).map(|y| rise(y, y - 1)).fold(0.0, f32::max);
            assert!(step(0, N - 1) <= within, "{name}: seam around the trunk");
            assert!(rise(0, N - 1) <= up, "{name}: seam along the trunk");
            // From far, only the average is left: half, which is drawn as 1.
            let last = sizes.last().unwrap();
            assert!(
                (f32::from(last[0]) - 127.5).abs() < 6.0,
                "{name}: {}",
                last[0]
            );
            let low = (0..N * N).filter(|k| sizes[0][k * 4] < 100).count();
            assert!(low * 12 > N * N, "{name} has hardly any depth");
        }
    }

    #[test]
    fn skin_and_depth_fit_into_one_number() {
        for skin in [Skin::Furrowed, Skin::Plated, Skin::Fibrous] {
            for share in [0.0, 0.4, 1.0] {
                let p = Bark::of(skin, 1.0, 1.0, 1.0).packed(share);
                assert_eq!((p * 10.0).floor() as u8, skin as u8);
                assert!(p < 0.5);
            }
        }
        assert_eq!(Bark::NONE.packed(1.0), 0.0);
    }
}
