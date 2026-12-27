//! The mushrooms of a cave. The same few sorts stand on its floor, sprout
//! where they were sown, and grow on the backs of those that eat them. Their
//! names are those the world has for its fungi of the dark, and which of them
//! are poisonous is asked of the world (`fare.rs`).

use super::pose::{Node, spine_at};
use super::{CUTS, Country, Genes};
use crate::beast::Dice;
use crate::seed::mix;
use glam::Vec3;
use std::f32::consts::TAU;

/// One ring of its outline: how high, how wide, in which of its inks (0 its
/// stalk, 1 beneath, 2 on top), and how much light it gives.
type Ring = (f32, f32, usize, f32);

pub struct Sort {
    pub name: &'static str,
    outline: &'static [Ring],
    inks: [Vec3; 3],
    /// Half its width in its own heights.
    pub wide: f32,
    /// How many stand together.
    together: usize,
}

const fn ink(r: f32, g: f32, b: f32) -> Vec3 {
    Vec3::new(r, g, b)
}

pub const SORTS: [Sort; 7] = [
    Sort {
        name: "deep hood",
        outline: &[
            (-0.05, 0.42, 0, 0.0),
            (0.50, 0.17, 0, 0.0),
            (0.46, 1.00, 1, 0.0),
            (0.62, 0.70, 2, 0.0),
            (0.84, 0.30, 2, 0.0),
            (1.06, 0.03, 2, 0.0),
        ],
        inks: [
            ink(0.105, 0.088, 0.066),
            ink(0.040, 0.030, 0.026),
            ink(0.085, 0.050, 0.044),
        ],
        wide: 0.34,
        together: 1,
    },
    Sort {
        name: "deep goblet",
        outline: &[
            (-0.05, 0.34, 0, 0.0),
            (0.40, 0.18, 0, 0.0),
            (0.80, 0.62, 1, 0.0),
            (1.00, 1.00, 2, 0.0),
            (0.90, 0.70, 2, 0.0),
            (0.66, 0.10, 1, 0.0),
        ],
        inks: [
            ink(0.080, 0.070, 0.060),
            ink(0.066, 0.036, 0.044),
            ink(0.110, 0.060, 0.056),
        ],
        wide: 0.42,
        together: 1,
    },
    Sort {
        name: "deep cushion",
        outline: &[
            (-0.05, 0.62, 0, 0.0),
            (0.34, 0.56, 0, 0.0),
            (0.36, 1.00, 1, 0.0),
            (0.66, 1.04, 2, 0.0),
            (0.92, 0.66, 2, 0.0),
            (1.00, 0.14, 2, 0.0),
        ],
        inks: [
            ink(0.120, 0.104, 0.076),
            ink(0.076, 0.062, 0.036),
            ink(0.092, 0.080, 0.044),
        ],
        wide: 0.58,
        together: 1,
    },
    Sort {
        name: "deep warts",
        outline: &[
            (-0.05, 0.60, 0, 0.0),
            (0.45, 0.52, 0, 0.0),
            (0.62, 0.95, 2, 0.0),
            (0.80, 0.72, 1, 0.0),
            (0.88, 0.86, 2, 0.0),
            (1.02, 0.16, 1, 0.0),
        ],
        inks: [
            ink(0.074, 0.072, 0.070),
            ink(0.130, 0.110, 0.088),
            ink(0.056, 0.050, 0.064),
        ],
        wide: 0.36,
        together: 2,
    },
    Sort {
        name: "deep embers",
        outline: &[
            (-0.05, 0.55, 0, 0.0),
            (0.22, 0.95, 2, 0.0),
            (0.55, 1.00, 2, 0.02),
            (0.80, 0.62, 1, 0.13),
            (0.72, 0.30, 1, 0.13),
        ],
        inks: [
            ink(0.066, 0.050, 0.042),
            ink(0.190, 0.056, 0.020),
            ink(0.092, 0.040, 0.030),
        ],
        wide: 0.48,
        together: 3,
    },
    Sort {
        name: "deep candles",
        outline: &[
            (-0.05, 0.60, 0, 0.0),
            (0.70, 0.42, 0, 0.0),
            (0.72, 1.00, 1, 0.0),
            (0.90, 0.80, 2, 0.14),
            (1.02, 0.12, 2, 0.14),
        ],
        inks: [
            ink(0.140, 0.130, 0.110),
            ink(0.080, 0.080, 0.070),
            ink(0.120, 0.260, 0.240),
        ],
        wide: 0.13,
        together: 5,
    },
    Sort {
        name: "deep steps",
        outline: &[
            (-0.05, 0.40, 0, 0.0),
            (0.30, 0.95, 1, 0.0),
            (0.38, 0.80, 2, 0.0),
            (0.42, 0.42, 0, 0.0),
            (0.64, 0.78, 1, 0.0),
            (0.72, 0.62, 2, 0.0),
            (0.80, 0.30, 0, 0.0),
            (0.94, 0.50, 2, 0.0),
            (1.02, 0.08, 2, 0.0),
        ],
        inks: [
            ink(0.060, 0.050, 0.044),
            ink(0.120, 0.090, 0.062),
            ink(0.070, 0.044, 0.030),
        ],
        wide: 0.44,
        together: 1,
    },
];

/// Those of a cave: no more than three, and not the same in the next.
pub fn of(country: Country, seed: u64) -> [usize; 3] {
    let mut dice = Dice(seed ^ 0x6d75 ^ ((country as u64) << 9));
    let mut left: Vec<usize> = (0..SORTS.len()).collect();
    std::array::from_fn(|_| left.remove((dice.roll() * left.len() as f32) as usize % left.len()))
}

/// What light one a metre high gives, if any: its colour, how much, and how
/// high over the floor it comes from.
pub fn shines(sort: usize) -> Option<(Vec3, f32)> {
    let s = &SORTS[sort];
    let lit = s.outline.iter().filter(|r| r.3 > 0.0);
    let (ink, much, high) = lit.fold((Vec3::ZERO, 0.0, 0.0), |(i, m, h), r| {
        let w = r.3 * r.1;
        (i + s.inks[r.2] * w, m + w, h + r.0 * w)
    });
    (much > 0.0).then(|| (ink * 9.0 * s.together as f32 * s.wide, high / much))
}

/// Of one a metre high: half how wide its stalk is and its cap, and how high
/// over the floor that begins.
pub fn girth(sort: usize) -> [f32; 3] {
    let s = &SORTS[sort];
    let cap = s.outline.iter().skip(1).find(|r| r.1 > 0.9);
    let stalk = s.outline[0].1.max(s.outline[1].1.min(0.5));
    [stalk * s.wide, s.wide, cap.map_or(0.0, |r| r.0.max(0.0))]
}

/// Whether eating it does harm, in this world. The same throw as the world's
/// own for its fungi (`Fare::drawn`), of which about one in four does.
pub fn poisonous(sort: usize, seed: u64) -> bool {
    let name = SORTS[sort].name.bytes();
    let h = name.fold(mix(seed ^ 0xfa2e_0000), |h, b| mix(h ^ u64::from(b)));
    let throw = (mix(h) >> 40) as f32 / (1u64 << 24) as f32;
    throw.powi(6) > 0.18
}

/// One that stands on somebody's back.
#[derive(Clone, Copy, Debug)]
pub struct Growth {
    pub sort: usize,
    /// Where on its shell: along the body, and to which side from -1 to 1.
    pub along: f32,
    pub aside: f32,
    /// How far grown, from 0 to 1; and how large it gets, in lengths.
    pub size: f32,
    pub most: f32,
    /// Its own number: by it, it keeps its shape for as long as it stands.
    pub own: u64,
}

/// What grows on one: nobody carries the same.
pub fn garden(sorts: &[usize], many: usize, own: u64) -> Vec<Growth> {
    let mut dice = Dice(own ^ 0x9a7d);
    // It thickens round a place of its own, and is bare elsewhere.
    let round = (dice.roll(), 1.4 * dice.roll() - 0.7);
    let mut all: Vec<Growth> = Vec::new();
    for _ in 0..many * 4 {
        let lot = dice.roll();
        let sort = sorts[(lot * lot * sorts.len() as f32) as usize % sorts.len()];
        let new = sprouts(sort, round, &mut dice);
        if all.len() < many && all.iter().all(|o| new.stands_by(o)) {
            all.push(new);
        }
    }
    all
}

/// One more takes root where there is room for it, very small at first. None
/// makes way: what stands goes only when it is eaten.
pub fn takes_root(all: &mut Vec<Growth>, sort: usize, most: usize, own: u64) {
    let mut dice = Dice(own ^ 0x41b);
    if all.len() >= most {
        return;
    }
    for _ in 0..12 {
        let new = Growth {
            size: 0.05,
            ..sprouts(sort, (0.5, 0.0), &mut dice)
        };
        if all.iter().all(|o| new.stands_by(o)) {
            all.push(new);
            return;
        }
    }
}

fn sprouts(sort: usize, round: (f32, f32), dice: &mut Dice) -> Growth {
    let near = 0.8 * dice.roll();
    let along = near * round.0 + (1.0 - near) * dice.roll();
    let aside = near * round.1 + (1.0 - near) * (1.9 * dice.roll() - 0.95);
    Growth {
        sort,
        along: 0.34 + 0.50 * along,
        aside,
        size: 0.35 + 0.65 * dice.roll(),
        most: 0.050 + 0.085 * dice.roll().powi(2),
        own: u64::from(dice.roll().to_bits()),
    }
}

impl Growth {
    /// Where its foot is.
    pub fn stands(&self, g: &Genes, spine: &[Node; CUTS]) -> Vec3 {
        let shelf = g.shelf(self.along, self.aside) * g.long;
        spine_at(spine, self.along).put(shelf)
    }

    /// Whether there is room for both, however large they get.
    fn stands_by(&self, o: &Growth) -> bool {
        let half = |g: &Growth| {
            let s = &SORTS[g.sort];
            g.most * s.wide * if s.together > 1 { 1.9 } else { 1.0 }
        };
        // Its shell is some 0.17 lengths wide on either side.
        let far = (self.along - o.along).hypot(0.17 * (self.aside - o.aside));
        far > 0.9 * (half(self) + half(o))
    }
}

/// The faces of one that stands somewhere: three corners, an ink, and light.
pub fn draws(
    sort: usize,
    at: Vec3,
    up: Vec3,
    high: f32,
    own: u64,
    face: &mut impl FnMut([Vec3; 3], Vec3, f32),
) {
    const SIDES: usize = 7;
    let s = &SORTS[sort];
    let mut dice = Dice(own ^ 0x33a);
    let a = up.any_orthonormal_vector();
    let b = up.cross(a);
    for n in 0..s.together {
        let turn = dice.roll() * TAU;
        let out = if n == 0 { 0.0 } else { s.wide * 1.5 + 0.1 };
        let high = high
            * if n == 0 {
                1.0
            } else {
                0.45 + 0.4 * dice.roll()
            };
        let at = at + (a * turn.cos() + b * turn.sin()) * out * high;
        let lean = (a * (dice.roll() - 0.5) + b * (dice.roll() - 0.5)) * 0.5 * high;
        let half = s.wide * high;
        // No two sides are the same, and none is round.
        let uneven: [f32; SIDES] = std::array::from_fn(|_| 0.84 + 0.30 * dice.roll());
        let ring = |r: &Ring| -> [Vec3; SIDES] {
            std::array::from_fn(|k| {
                let (s, c) = (k as f32 / SIDES as f32 * TAU + turn).sin_cos();
                let off = (a * c + b * s) * r.1 * half * uneven[k];
                at + up * (r.0 * high) + lean * r.0 * r.0 + off
            })
        };
        let mut last = ring(&s.outline[0]);
        for r in &s.outline[1..] {
            let now = ring(r);
            for k in 0..SIDES {
                let j = (k + 1) % SIDES;
                let ink = s.inks[r.2] * (0.72 + 0.5 * dice.roll());
                face([last[k], now[k], last[j]], ink, r.3);
                face([last[j], now[k], now[j]], ink, r.3);
            }
            last = now;
        }
        let end = s.outline[s.outline.len() - 1];
        for k in 1..SIDES - 1 {
            face([last[0], last[k + 1], last[k]], s.inks[end.2], end.3);
        }
    }
}

/// A whole garden on its bearer, seven numbers to a corner, as the rock is.
pub fn carried(g: &Genes, spine: &[Node; CUTS], garden: &[Growth], out: &mut Vec<f32>) {
    out.clear();
    for m in garden {
        let node = spine_at(spine, m.along);
        let at = m.stands(g, spine);
        let up = node.turn * Vec3::new(0.0, 1.0, 0.22 * m.aside).normalize();
        let high = m.most * g.long * (0.25 + 0.75 * m.size);
        draws(m.sort, at, up, high, m.own, &mut |t, ink, glow| {
            for p in t {
                out.extend([p.x, p.y, p.z, ink.x, ink.y, ink.z, glow]);
            }
        });
    }
}
