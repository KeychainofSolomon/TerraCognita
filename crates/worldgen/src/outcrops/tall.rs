//! The great ones that stand by themselves: tors in piles, spires, pillars
//! with a hard cap, stacks in the sea, and boulders that lie on hardly
//! anything. They are cut as every outcrop is; what is told here is only
//! where they stand and by how much they are larger.
//!
//! Which of them stands where follows from the rock and what works on it
//! (`docs/research/crags.md`): granite with few cracks is left as a pile of
//! great blocks, and with many upright ones as needles, the more so where
//! frost splits it; layered rock in dry country as pillars, each under what
//! is left of a hard bed; a rocky shore falls back and leaves stacks.

use super::*;
use crate::boulders::Rocky;

/// Metres to the side of the squares that may hold one each.
const SQUARE: f64 = 420.0;

/// What a great one is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tall {
    /// Great blocks piled on one another as they were in the ground.
    Tor,
    /// Close by one another between upright cracks, unlike in height.
    Spires,
    /// Drums of layered rock, each under a hard cap.
    Pillars,
    /// One alone, broader and higher.
    Lone,
    /// What a coast has left behind in the sea.
    Stack,
    /// A boulder on three stones.
    Perched,
    /// Rock that stands out of a hillside: a bench along it, or a prow down
    /// it, level on top.
    Shoulder,
}

impl Tall {
    /// What rock of a kind leaves standing in such a place.
    fn of(here: &Rocky, lot: f64, other: f64) -> Self {
        if here.height < 0.0 {
            return Self::Stack;
        }
        match here.kind {
            Kind::Granite if lot < 0.22 => Self::Perched,
            Kind::Granite if other < 0.25 + 0.5 * here.frost + 0.5 * here.rise => Self::Spires,
            Kind::Granite => Self::Tor,
            // (Lime in the wet is eaten to needles from above.)
            Kind::Limestone if other < 0.3 + 0.8 * here.rain => Self::Spires,
            Kind::Basalt => Self::Tor,
            _ if lot < 0.35 => Self::Lone,
            _ => Self::Pillars,
        }
    }

    /// How its rock is unlike that of the low ones.
    pub(super) fn make(self, make: &mut Make) {
        let lot = lots(make.seed ^ 0x7a11);
        let span = |k: u64, a: f64, b: f64| a + (b - a) * lot(k);
        make.limit = 34.0;
        let basalt = make.kind == Kind::Basalt;
        match self {
            Self::Tor if basalt => make.taper = 0.0,
            Self::Tor => {
                make.apart = span(1, 3.4, 5.4);
                make.bed = span(2, 1.5, 2.9);
                make.round = make.round.max(0.5);
                make.ledge = 0.35;
                make.taper = 0.10;
                make.broken = 0.30;
            }
            Self::Spires => {
                make.apart = span(1, 3.0, 4.6);
                make.bed = span(2, 5.0, 11.0);
                make.round *= 0.6;
                make.taper = 0.055;
                make.broken = 0.75;
            }
            Self::Pillars | Self::Lone => {
                make.apart = 40.0;
                make.bed = span(2, 0.9, 2.0);
                make.ledge = span(3, 0.5, 0.95);
                make.round = 0.35;
                make.taper = span(4, 0.01, 0.05);
                make.turned = span(5, 0.6, 1.0);
                make.broken = 0.0;
                make.cap = self == Self::Pillars || lot(6) < 0.6;
            }
            Self::Stack => {
                make.apart = span(1, 4.5, 8.0);
                make.bed = span(2, 1.2, 2.8);
                make.ledge = make.ledge.max(0.3);
                make.taper = 0.05;
                make.broken = 0.35;
                make.sea = Some(0.6);
            }
            Self::Perched => {}
            Self::Shoulder => {
                make.level = true;
                if !basalt {
                    make.apart = span(1, 3.6, 7.5);
                    make.bed = span(2, 1.4, 3.4);
                }
                make.ledge = make.ledge.max(span(3, 0.2, 0.9));
                make.taper = span(4, 0.03, 0.12);
                make.broken = 0.25;
            }
        }
    }

    /// How many stand together.
    pub(super) fn many(self, lot: f64) -> usize {
        match self {
            Self::Tor => 1 + (2.4 * lot) as usize,
            Self::Spires => 1 + (1.9 * lot) as usize,
            Self::Pillars => 2 + (5.0 * lot) as usize,
            Self::Stack => 1 + (2.2 * lot) as usize,
            Self::Lone => 1,
            Self::Perched => 0,
            Self::Shoulder => 1 + (3.4 * lot * lot) as usize,
        }
    }

    /// Half its breadths and its height, in metres, for the first or a later
    /// one of them. `ground`: metres above the sea that it stands on.
    pub(super) fn size(self, i: usize, ground: f64, lot: impl Fn(u64) -> f64) -> ([f64; 2], f64) {
        let span = |k: u64, a: f64, b: f64| a + (b - a) * lot(k);
        let less = 1.0 - 0.16 * i as f64;
        match self {
            Self::Tor => {
                let high = span(0, 8.0, 17.0) * less;
                (
                    [high * span(1, 0.35, 0.65), high * span(2, 0.3, 0.55)],
                    high,
                )
            }
            Self::Spires => (
                [span(1, 5.0, 10.0) * less, span(2, 3.0, 6.0)],
                span(0, 14.0, 31.0) * less,
            ),
            Self::Pillars => {
                let wide = span(1, 1.4, 2.8);
                ([wide, wide * span(2, 0.8, 1.0)], span(0, 6.0, 15.0) * less)
            }
            Self::Lone => {
                let wide = span(1, 3.2, 5.0);
                ([wide, wide * span(2, 0.7, 1.0)], span(0, 14.0, 27.0))
            }
            Self::Stack => (
                [span(1, 4.5, 9.0) * less, span(2, 4.0, 6.5) * less],
                span(0, 9.0, 24.0) * less - ground,
            ),
            Self::Perched => ([1.0; 2], 0.0),
            Self::Shoulder => {
                // Many small ones, and now and then one like a castle.
                let great = libm::pow(lot(1), 1.5);
                let far = (3.0 + 15.0 * great) * less;
                let half = if lot(2) < 0.6 {
                    [far * span(3, 1.0, 2.2), far * span(4, 0.5, 0.8)]
                } else {
                    [far * span(3, 0.4, 0.7), far * span(4, 1.0, 1.4)]
                };
                let half = half.map(|h| h.min(24.0));
                // Behind it meets the hill, or stands over it by a little.
                let high = ground.min(1.6) * half[1] * span(5, 0.45, 1.0) + span(0, 0.6, 2.6);
                (half, high.clamp(2.0, 22.0))
            }
        }
    }

    /// Metres above the average sea from which it may stand.
    pub(super) fn least(self) -> f64 {
        if self == Self::Stack { -9.0 } else { 1.2 }
    }
}

/// A bed that reaches out over the hill from a shoulder's top: as far as it
/// bears itself and whoever stands on it, by its thickness, how hard it is
/// and the pull (`steady::reaches`), and seldom as far as it could.
pub(super) fn tongue(mass: &Mass, make: &Make, way: usize, down: f64, seed: u64) -> Option<Fallen> {
    let lot = lots(seed);
    let thick = (0.8 + 3.2 * lot(1)).min(0.6 * mass.high);
    let most = crate::steady::reaches(thick, hardness(make.kind), make.pull);
    let juts = most * (0.45 + 0.55 * lot(2));
    if juts < 1.0 {
        return None;
    }
    // As much of it again lies in the rock behind.
    let long = juts + (0.9 * mass.half[way]).min(1.2 * juts + 1.0);
    let wide = (mass.half[1 - way] * (0.25 + 0.6 * lot(3))).clamp(1.0, 7.0);
    let side = down.signum();
    let mut mid = [0.0; 2];
    mid[way] = mass.at[way] + side * (mass.half[way] + juts - 0.5 * long);
    mid[1 - way] =
        mass.at[1 - way] + (2.0 * lot(4) - 1.0) * (mass.half[1 - way] - wide).max(0.0) * 0.8;
    let mut half = DVec3::new(wide, wide, 0.5 * thick);
    half[way] = 0.5 * long;
    let top = mass.ground + 0.93 * mass.high;
    Some(Fallen {
        mid: DVec3::new(mid[0], mid[1], top - 0.5 * thick),
        ways: DMat3::from_rotation_z(0.12 * (lot(5) - 0.5)),
        half,
        round: 0.18 * thick,
        chips: 3,
        seed: mix(seed ^ 9),
    })
}

/// How steadily something lies: how far the ground may be shaken sideways
/// before it tips, as a share of the world's own pull. Boulders that stand
/// on nearly nothing have been measured at 0.1 to 0.3.
pub(super) const STEADY: f64 = 0.12;

/// The same for what stands on points about its middle, its weight so many
/// metres over them.
pub(super) fn steady(on: &[[f64; 2]], high: f64) -> f64 {
    let least = (0..24).map(|k| {
        let turn = std::f64::consts::TAU * f64::from(k) / 24.0;
        let to = [libm::cos(turn), libm::sin(turn)];
        on.iter()
            .map(|p| p[0] * to[0] + p[1] * to[1])
            .fold(f64::MIN, f64::max)
    });
    least.fold(f64::MAX, f64::min) / high.max(0.05)
}

/// Lets a stone down from where it hangs until it lies, and says how
/// steadily: it goes straight down until it touches; if its weight is not
/// over what it touches it slips aside, and goes on. Nothing if it does not
/// come to lie. `free` tells how far a place is from what may hold it.
pub(super) fn rests(mut stone: Fallen, free: impl Fn(DVec3) -> f64) -> Option<(Fallen, f64)> {
    let skin: Vec<DVec3> = {
        const N: i32 = 5;
        let at = |i: i32| f64::from(i) / f64::from(N - 1) * 2.0 - 1.0;
        (0..N * N * N)
            .map(|k| DVec3::new(at(k % N), at(k / N % N), at(k / N / N)))
            .filter(|w| w.abs().max_element() > 0.99)
            .map(|w| {
                // From the box to its skin with round edges and chips.
                let (mut a, mut b) = (0.0, 1.0);
                for _ in 0..12 {
                    let t = 0.5 * (a + b);
                    let p = stone.half * w * t;
                    let out = boxed(p, stone.half, stone.round).max(chipped(
                        p,
                        stone.half,
                        0.0,
                        stone.chips,
                        stone.seed,
                    ));
                    if out > 0.0 { b = t } else { a = t }
                }
                stone.ways * (stone.half * w * a)
            })
            .filter(|p| p.z < 0.3 * stone.half.length())
            .collect()
    };
    let gap = |mid: DVec3| skin.iter().map(|p| free(mid + *p)).fold(f64::MAX, f64::min);
    for _ in 0..24 {
        for _ in 0..60 {
            let gap = gap(stone.mid);
            if gap < 0.03 {
                break;
            }
            stone.mid.z -= (0.9 * gap).clamp(0.02, 2.0);
        }
        let holds: Vec<DVec3> = skin
            .iter()
            .copied()
            .filter(|p| free(stone.mid + *p) < 0.10)
            .collect();
        if holds.is_empty() {
            return None;
        }
        let low = holds.iter().map(|p| p.z).sum::<f64>() / holds.len() as f64;
        // How far its weight lies within what holds it, at the least, and
        // which way that is.
        let (mut least, mut way) = (f64::MAX, DVec3::ZERO);
        for k in 0..24 {
            let turn = std::f64::consts::TAU * f64::from(k) / 24.0;
            let to = DVec3::new(libm::cos(turn), libm::sin(turn), 0.0);
            let far = holds.iter().map(|p| p.dot(to)).fold(f64::MIN, f64::max);
            if far < least {
                (least, way) = (far, to);
            }
        }
        let steady = least / (-low).max(0.05);
        if steady >= STEADY {
            // (It has bedded in by a little.)
            stone.mid.z -= 0.12;
            return Some((stone, steady));
        }
        // It slips the way it would tip.
        stone.mid += way * 0.14 + DVec3::Z * 0.10;
    }
    None
}

impl Planet {
    pub(super) fn tall_level(&self) -> u8 {
        libm::log2(std::f64::consts::FRAC_PI_2 * self.radius / SQUARE)
            .round()
            .clamp(1.0, 24.0) as u8
    }

    /// The great ones that stand within so many metres of a place.
    pub fn tall_near(&self, direction: DVec3, reach: f64) -> Vec<Arc<Outcrop>> {
        if !self.has_plates() {
            return Vec::new();
        }
        let level = self.tall_level();
        let mut all = Vec::new();
        for id in self.squares_near(direction, reach + 60.0, level, SQUARE) {
            let (lone, shoulders) = (self.lone_in(id), self.shoulders_in(id));
            all.extend(
                lone.iter()
                    .chain(shoulders.iter())
                    .filter(|o| {
                        o.middle().normalize().distance(direction) * self.radius < reach + o.reach()
                    })
                    .cloned(),
            );
        }
        all
    }

    /// The one that a square of 420 m holds, if it does.
    pub(super) fn lone_in(&self, id: PatchId) -> Arc<Standing> {
        // (Kept beside the others, whose squares have the same numbers.)
        let key = (id.face as u8 | 0x80, id.x, id.y);
        self.outcrops.get_or(key, || {
            self.plan_tall(id).map(Arc::new).into_iter().collect()
        })
    }

    /// The shoulders of its hillsides, and the blocks where a river falls.
    pub(super) fn shoulders_in(&self, id: PatchId) -> Arc<Standing> {
        let key = (id.face as u8 | 0x40, id.x, id.y);
        self.outcrops.get_or(key, || {
            let mut all = self.plan_shoulders(id);
            self.plan_by_falls(id, &mut all);
            all
        })
    }

    /// Where a hillside is steep its soil has gone and its harder rock stands
    /// out of it: a few times in each square.
    fn plan_shoulders(&self, id: PatchId) -> Standing {
        let mut all = Standing::new();
        const TRIES: u8 = 22;
        let seed = mix(derive(self.seed, Subsystem::Rock, 0xb041)
            ^ (id.face as u64) << 60
            ^ u64::from(id.x) << 29
            ^ u64::from(id.y));
        // (Asked first of a coarse height: most squares are gentle.)
        if self.height(id.direction(1, 1, 2), 60.0).slope.length() / self.radius < 0.12 {
            return all;
        }
        let lone = self.lone_in(id);
        for k in 0..TRIES {
            let lot = lots(mix(seed ^ u64::from(k)));
            let part = |s: u64| (lot(s) * 54.0) as u32 + 5;
            let at = id.direction(part(1), part(2), 64);
            let mut here = self.rocky_at(id, at);
            // Mud does not stand out; but a hill so steep is held by harder
            // beds, and where one lies close above or below, it does.
            if here.kind == Kind::Mudstone {
                let beds = self.beds(at, 30.0);
                let near = [8.0, -8.0, 18.0, -18.0, 30.0];
                let harder = near
                    .map(|up| beds.at(here.height + up).kind)
                    .into_iter()
                    .find(|kind| *kind != Kind::Mudstone);
                let Some(harder) = harder else { continue };
                here.kind = harder;
            }
            let bare = 0.35 + 0.3 * ease(0.8, 1.6, here.rise) + 0.35 * (here.many / 1.5);
            if here.height < 3.0 || lot(3) >= 0.9 * ease(0.32, 0.65, here.rise) * bare {
                continue;
            }
            here.half = 60.0;
            let made = self.plan_one(
                &here,
                (id, k + 1),
                [0.0; 2],
                Wanted::Tall(Tall::Shoulder),
                mix(seed ^ 0x500 ^ u64::from(k)),
            );
            if let Some(o) = made
                && lone.iter().chain(&all).all(|other| {
                    let d = o.middle().normalize().distance(other.middle().normalize());
                    d * self.radius > 0.75 * (o.reach() + other.reach())
                })
            {
                all.push(Arc::new(o));
            }
        }
        all
    }

    fn plan_tall(&self, id: PatchId) -> Option<Outcrop> {
        let seed = mix(derive(self.seed, Subsystem::Rock, 0xb040)
            ^ (id.face as u64) << 60
            ^ u64::from(id.x) << 29
            ^ u64::from(id.y));
        let lot = lots(seed);
        let middle = self.height(id.direction(1, 1, 2), 60.0).value;
        if middle < -60.0 {
            return None;
        }
        // Of some places in the square the one that suits it best: in the
        // shallows before a steep coast, or highest among what is round it.
        let height = |to: DVec3| self.height(to, 12.0).value;
        let mut best: Option<(f64, DVec3)> = None;
        for k in 0..14u32 {
            let part = |s: u64| (lot(10 + 2 * u64::from(k) + s) * 52.0) as u32 + 6;
            let at = id.direction(part(0), part(1), 64);
            let here = height(at);
            if !(-7.0..-0.4).contains(&here) && here < 3.0 {
                continue;
            }
            let east = at.any_orthonormal_vector();
            let north = at.cross(east);
            let ring = [east, -east, north, -north]
                .map(|w| height(crate::cube::unit(at + w * (45.0 / self.radius))));
            let good = if here < 0.0 {
                // (Where the coast is flat there is sand, and no stack.)
                let top = ring.iter().copied().fold(f64::MIN, f64::max);
                if top < 6.0 {
                    continue;
                }
                40.0 + top
            } else {
                here - ring.iter().sum::<f64>() / 4.0
            };
            if best.is_none_or(|b| good > b.0) {
                best = Some((good, at));
            }
        }
        let (good, at) = best?;
        let mut here = self.rocky_at(id, at);
        let tall = Tall::of(&here, lot(1), lot(2));
        // The barer the country, the more of them; and more on a crest.
        let common = match tall {
            Tall::Stack => 0.55,
            _ => (0.03 + 0.17 * (here.many / 1.5).min(1.0)) * (1.0 + (good / 4.0).clamp(0.0, 1.5)),
        };
        // What stands upon a hair falls in the first great quake: near the edges
        // of plates there are few.
        let common = common * (1.0 - 0.75 * self.shakes(at));
        if lot(3) >= common || here.kind == Kind::Mudstone && tall != Tall::Pillars {
            return None;
        }
        here.half = 60.0;
        self.plan_one(&here, (id, 0), [0.0; 2], Wanted::Tall(tall), mix(seed ^ 5))
    }
}
