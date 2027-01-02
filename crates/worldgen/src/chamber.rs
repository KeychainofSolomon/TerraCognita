//! The inside of a great room under the ground: how its floor and its roof
//! came to be as they are.
//!
//! The owner: "introduce greater floor and ceiling variance in caves, it's
//! presently too flat and monotonous. consider how geological formations
//! actually work across geological timescales, including erosion systems ...
//! verticality etc. rock-shelves. the works."
//!
//! In the order in which it happened:
//!
//! 1. Water ate the room out of a pile of **beds**. Firm ones stayed behind
//!    and stand out as shelves, soft ones were eaten back under them. They are
//!    the beds of the rock all round (`rock::bed`): the same that make the
//!    steps of cliffs outside, and that are painted on the walls. So a shelf
//!    here goes on at its height in the next room.
//! 2. Where cracks cross the roof it ate upward: **chimneys**.
//! 3. The water sank. Without it to bear the roof, that came down **bed by
//!    bed**, so it is a stair turned over; and what fell lies under it as a
//!    **hill of rubble**, as much as is missing above (`erosion::hill_of`).
//! 4. While it sank it stood still at times, and left **old floors** as
//!    terraces; the stream has cut down through them since, so the way of the
//!    water is a **canyon** in them.
//! 5. Where there was another room below, the floor has gone too: a **pit**.

use crate::caves::{Hall, smooth};
use crate::erosion;
use crate::rock::{self, BED, bed};
use crate::seed::mix;
use glam::{DVec2, DVec3};

fn unit(n: u64) -> f64 {
    (n >> 11) as f64 / (1u64 << 53) as f64
}

/// Something round that stands in or over a floor: how far off the middle,
/// how wide, and how high or deep.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Round {
    at: DVec2,
    wide: f64,
    high: f64,
    /// As high as it had room to become.
    most: f64,
}

/// What a room has become.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Chamber {
    seed: u64,

    /// What to add to a height here to be in the pile of beds.
    pile: f64,
    /// How far its roof may rise over `high`, in metres.
    spare: f64,
    chimneys: [Round; 3],
    rubble: [Round; 4],
    pit: Round,
    /// The share of what fell that running water has taken away.
    carried: f64,
    /// Whether the builders dressed it, when they fled under the ground.
    pub hewn: bool,
    /// Whether its roof has come down to the day.
    pub open: bool,
}

/// Metres into the rock from which on a room's own measure may be too great.
/// Nothing is drawn, walked on or worn by what is farther in than some three,
/// and where passages meet that is rounded over less than one more.
const FAR_IN: f64 = 4.2;

/// A height as the beds let it be: level for most of a bed, and then up all
/// at once. Gives the bed's number as well, and how far on to the next.
fn stair(z: f64, step: f64) -> (f64, f64, f64) {
    let along = z / step;
    let i = along.floor();
    let on = smooth(0.70, 0.98, along - i);
    ((i + on) * step, i, on)
}

impl Chamber {
    /// `over`: metres of rock above its roof. `pile`: what to add to a height
    /// in the cave to be in the pile of beds.
    pub(crate) fn new(hall: &Hall, pile: f64, over: f64, seed: u64) -> Self {
        let mut lot = mix(seed
            ^ (hall.at.x * 16.0) as i64 as u64
            ^ ((hall.at.y * 16.0) as i64 as u64).rotate_left(21)
            ^ ((hall.at.z * 16.0) as i64 as u64).rotate_left(42));
        let mut roll = || {
            lot = mix(lot);
            unit(lot)
        };
        let (half, high) = (hall.half, hall.high);
        let round =
            |far: f64, turn: f64| DVec2::from_angle(turn * std::f64::consts::TAU) * far * half;
        // (Rock bears itself again after it has come down a third or so.)
        let spare = (over - 8.0).clamp(0.0, 0.9 * high);

        let wet = hall.lake > 0.0;
        let chimneys = std::array::from_fn(|k| {
            let there = k == 0 || roll() < 0.6;
            Round {
                at: round(0.15 + 0.5 * roll(), roll()),
                wide: (0.05 + 0.07 * roll()) * half + 1.2,
                high: if there {
                    high * 0.7 + (0.25 + 0.75 * roll()) * spare
                } else {
                    0.0
                },
                most: f64::MAX,
            }
        });
        // The first two hills lie under the first two chimneys, a little off.
        let carried = if hall.flow > 0.0 { 0.45 } else { 0.05 };
        let rubble = std::array::from_fn(|k| {
            let under: Option<&Round> = chimneys.get(k).filter(|_| k < 2);
            // As much as is missing over it: the chimney, or a part of the
            // vault, which is wider and shallower.
            let gone = match under {
                Some(c) => std::f64::consts::PI * c.wide * c.wide * c.high,
                None => (0.02 + 0.10 * roll()) * half * half * high,
            };
            let tall = erosion::hill_of(gone, carried).min(0.62 * high);
            let there = roll() < 0.8;
            Round {
                at: match under {
                    Some(c) => c.at * 1.12,
                    None => round(0.35 + 0.45 * roll(), roll()),
                },
                // (As `rock::REST`.)
                wide: tall / rock::REST,
                high: if there { tall } else { 0.0 },
                most: 0.62 * high,
            }
        });
        let pit = Round {
            at: round(0.50 + 0.12 * roll(), roll()),
            wide: (0.13 + 0.10 * roll()) * half,
            high: if !wet && hall.flow <= 0.0 && half > 11.0 && roll() < 0.6 {
                (0.35 + 0.9 * roll()) * high
            } else {
                0.0
            },
            most: f64::MAX,
        };
        Self {
            seed: lot,
            pile: pile + hall.at.z,
            spare,
            chimneys,
            rubble,
            pit,
            carried,
            hewn: false,
            open: false,
        }
    }

    /// A room under so thin a roof that it has come down to the day: a hole
    /// `wide` metres from its middle to its rim, through rock `thick` metres
    /// strong that lies `deep` over the floor.
    pub(crate) fn fallen_in(hall: &Hall, pile: f64, deep: f64, wide: f64, seed: u64) -> Self {
        let mut own = Self::new(hall, pile, 0.0, seed);
        let none = Round {
            most: f64::MAX,
            ..Round::default()
        };
        own.chimneys = [none; 3];
        own.chimneys[0] = Round {
            at: DVec2::ZERO,
            wide,
            high: deep + 8.0,
            most: f64::MAX,
        };
        // What was roof lies under the hole.
        let thick = deep - hall.high;
        let tall = erosion::hill_of(std::f64::consts::PI * wide * wide * thick, 0.1);
        own.rubble[0] = Round {
            at: DVec2::ZERO,
            wide: tall / rock::REST,
            high: tall,
            most: hall.high,
        };
        own.pit = none;
        own.spare = 0.0;
        own.open = true;
        own
    }

    /// Cubic metres that have come down its chimneys, as they lie, less what
    /// water has taken; and what lies under them. (Where a hill is gone or
    /// had no room, neither counts.)
    pub fn fallen_and_lying(&self) -> (f64, f64) {
        let (mut fell, mut lies) = (0.0, 0.0);
        if self.open {
            return (0.0, 0.0);
        }
        for (c, r) in self.chimneys.iter().zip(&self.rubble).take(2) {
            if r.high <= 0.0 || c.high <= 0.0 || r.high >= r.most {
                continue;
            }
            let cone = std::f64::consts::PI * r.wide * r.wide * r.high / 3.0;
            fell += 1.4 * std::f64::consts::PI * c.wide * c.wide * c.high * (1.0 - self.carried);
            lies += cone;
        }
        (fell, lies)
    }

    /// Metres over its floor and under it that it reaches at most.
    pub(crate) fn reaches(&self, hall: &Hall) -> (f64, f64) {
        let up = if self.open {
            self.chimneys[0].high + 3.0
        } else {
            hall.high + self.spare + 2.0
        };
        (up, hall.lake.max(self.pit.high) + 3.0)
    }

    /// How far a place, from the middle of its floor, is from its rock (below
    /// nought in it), and how high over its floor.
    pub(crate) fn free(&self, hall: &Hall, off: DVec3) -> (f64, f64, bool) {
        let flat = off.truncate();
        let far = flat.length();
        let (half, high) = (hall.half, hall.high);
        let noise =
            |p: DVec3, wide: f64, salt: u64| crate::noise::value(p / wide, self.seed ^ salt);
        let plain = flat.extend(0.0);
        // ---- The walls: in plan it bulges, and bed by bed it steps.
        let pile = off.z + self.pile;
        let (stepped, number, on) = stair(pile, BED);
        // How far each bed has gone back, by the law that makes passages wide.
        let gone = |n: f64| erosion::yields(bed((n + 0.5) * BED).0);
        let back = gone(number) + (gone(number + 1.0) - gone(number)) * on;
        // (And the seam of mud at its foot lets it go first.)
        let seam = if bed(pile).1 { 0.05 } else { 0.0 };
        let lobes = 0.88 + 0.34 * noise(plain, 0.75 * half, 1);
        let room = lobes.clamp(0.64, 0.98) * (back + seam);
        let aside = far / (half * room);
        // The height by the stair, so that shelves lie level and walls stand.
        let z = off.z + (stepped - pile) * smooth(0.0, 0.5 * BED, off.z);
        // ---- The roof: come down here, still up there.
        let fallen = noise(plain, 0.42 * half, 2) + 0.5 * noise(plain, 0.19 * half, 3);
        let roof = high * (0.92 - 0.30 * (-fallen).max(0.0)) + 0.75 * self.spare * fallen.max(0.0);
        let mut free = (1.0 - glam::DVec2::new(aside, z.max(0.0) / roof).length()) * half.min(roof);
        if free < -FAR_IN && off.z > 0.0 {
            // By the stair, a whole bed is climbed within two metres, and a
            // place right over a shelf would seem to lie a bed's thickness
            // in the rock. It is no farther in than the foot of that step is,
            // and the way down to there.
            let part = pile / BED - number;
            let (n, rise) = if part > 0.70 {
                (number, (part - 0.70) * BED)
            } else {
                (number - 1.0, (part + 0.30) * BED)
            };
            let low = off.z - rise;
            let z = low + (n * BED - (pile - rise)) * smooth(0.0, 0.5 * BED, low);
            let aside = far / (half * lobes.clamp(0.64, 0.98) * gone(n));
            let foot = (1.0 - glam::DVec2::new(aside, z.max(0.0) / roof).length()) * half.min(roof);
            free = free.max((foot - rise).min(-FAR_IN));
        }
        for c in &self.chimneys {
            if c.high <= 0.0 || off.z < 0.25 * high || off.z > c.high + 3.0 {
                continue;
            }
            // Along a crack: longer than wide, and it winds as it goes up.
            let sway = DVec2::new(
                crate::noise::value(DVec3::new(off.z / 13.0, c.at.x, 1.0), self.seed ^ 4),
                crate::noise::value(DVec3::new(off.z / 13.0, c.at.y, 2.0), self.seed ^ 5),
            ) * c.wide;
            let d = flat - c.at - sway;
            let ribs = 0.25 * noise(DVec3::new(off.x, off.y, off.z * 0.12), 1.6, 6);
            let wide = c.wide * (1.15 - 0.55 * off.z / c.high) * back;
            free = free.max((wide - d.length() + ribs).min(c.high - off.z));
        }
        // ---- The floor.
        // Ways come together in the middle, so there it is as it was.
        let away = if self.open {
            1.0
        } else {
            smooth(0.10, 0.32, far / half)
        };
        // Old floors, and shelves along the walls.
        let old = 0.5 + 0.8 * noise(plain, 0.55 * half, 7);
        let shelves = 0.42 * high * smooth(0.52, 1.02, aside) * (0.35 + 0.9 * old.clamp(0.0, 1.0));
        let floors = if hall.lake > 0.0 {
            0.0
        } else {
            0.26 * high * smooth(0.42, 0.85, old)
        };
        // (Their tops are tops of beds, or of half ones.)
        let banks = shelves.max(floors);
        let banks = if banks > 0.3 {
            (stair(banks + self.pile, 0.5 * BED).0 - self.pile).max(0.0)
        } else {
            0.0
        };
        let mut rise = away * banks;
        for r in &self.rubble {
            let d = flat.distance(r.at);
            if r.high > 0.0 && d < r.wide {
                // Blocks as large as a bed is thick, and what broke smaller.
                let blocks = 0.55 * noise(off, 0.45 * BED, 8) + 0.25 * noise(off, 0.9, 9);
                let hill = (r.wide - d) * rock::REST;
                rise = rise.max(away * hill.min(0.93 * r.high) + blocks * (hill / 2.0).min(1.0));
            }
        }
        let bowl = hall.lake * (1.0 - (far / half / 0.86).powi(4)).max(0.0);
        let mut floor = off.z + bowl - rise;
        if self.pit.high > 0.0 {
            let d = flat.distance(self.pit.at);
            let ragged = 1.0 + 0.35 * noise(plain, 0.6 * self.pit.wide, 10) + 0.5 * (back - 1.0);
            let shaft = (self.pit.wide * ragged - d).min(off.z + self.pit.high);
            floor = floor.max(shaft);
        }
        let own = if off.z < 0.0 { floor } else { free.min(floor) };
        if !self.hewn {
            return (own, floor, false);
        }
        // Of what the builders cut, the end where they broke through is a cave
        // still; and one corner of it has come down since.
        let (cut, floor_cut, along) = self.nave(hall, off);
        let wild = if along < -0.74 * (0.80 * half).min(27.0) {
            own
        } else {
            if rise - banks > 0.4 && far < 0.8 * half {
                own.min(cut)
            } else {
                -9.0
            }
        };
        if cut >= wild {
            (cut, floor_cut, true)
        } else {
            (wild, floor, false)
        }
    }

    /// How far a place is outside the walls of a hall of the builders, that are
    /// a metre and a half thick: below nought in them or within. And whether
    /// it is within.
    pub(crate) fn walls(&self, hall: &Hall, off: DVec3) -> (f64, bool) {
        let turn = unit(mix(self.seed ^ 0x4e)) * std::f64::consts::TAU;
        let (s, c) = turn.sin_cos();
        let (u, v) = (off.x * c + off.y * s, off.y * c - off.x * s);
        let long = (0.80 * hall.half).min(27.0);
        let wide = (0.44 * hall.half).clamp(6.5, 11.5);
        let high = (0.85 * hall.high).clamp(7.0, 13.0);
        // (Not where they broke through.)
        let aside = (u - long)
            .max(-0.74 * long - u)
            .max(v.abs() - wide)
            .max(off.z - high)
            .max(-0.6 - off.z);
        (aside - 1.5, aside < 0.0)
    }

    /// Where their lights stand, that have not gone out: one on the high place
    /// at the end, and one in each aisle.
    pub(crate) fn lights(&self, hall: &Hall) -> [DVec3; 3] {
        let turn = unit(mix(self.seed ^ 0x4e)) * std::f64::consts::TAU;
        let way = DVec3::new(turn.cos(), turn.sin(), 0.0);
        let side = DVec3::new(-turn.sin(), turn.cos(), 0.0);
        let long = (0.80 * hall.half).min(27.0);
        let wide = (0.44 * hall.half).clamp(6.5, 11.5);
        [
            hall.at + way * 0.86 * long + DVec3::Z * 1.8,
            hall.at + way * 0.20 * long + side * 0.86 * wide + DVec3::Z * 0.45,
            hall.at - way * 0.30 * long - side * 0.86 * wide + DVec3::Z * 0.45,
        ]
    }

    /// Where one stands in a hall of the builders to see all of it, and what
    /// one looks at.
    pub fn along(&self, hall: &Hall) -> (DVec3, DVec3) {
        let turn = unit(mix(self.seed ^ 0x4e)) * std::f64::consts::TAU;
        let way = DVec3::new(turn.cos(), turn.sin(), 0.0);
        let long = (0.80 * hall.half).min(27.0);
        (
            hall.at - way * 0.70 * long,
            hall.at + way * 0.8 * long + DVec3::Z * 3.0,
        )
    }

    /// A place on one of the walls of a hall of the builders, at the height
    /// of the eyes of who stands in its aisle; and which way the rock lies.
    pub(crate) fn wall(&self, hall: &Hall, side: f64) -> (DVec3, DVec3) {
        let turn = unit(mix(self.seed ^ 0x4e)) * std::f64::consts::TAU;
        let (s, c) = turn.sin_cos();
        let wide = (0.44 * hall.half).clamp(6.5, 11.5) * side;
        let u = 0.25 * (0.80 * hall.half).min(27.0);
        let at = DVec3::new(u * c - wide * s, u * s + wide * c, 0.45 + 1.7);
        (hall.at + at, DVec3::new(-s, c, 0.0) * side)
    }

    /// A hall of the builders in the rock: a nave between two rows of square
    /// pillars, aisles a step higher, and at its end a place up four steps.
    /// How far from its walls, how high over its floor, and how far along it.
    fn nave(&self, hall: &Hall, off: DVec3) -> (f64, f64, f64) {
        let turn = unit(mix(self.seed ^ 0x4e)) * std::f64::consts::TAU;
        let (s, c) = turn.sin_cos();
        let (u, v) = (off.x * c + off.y * s, off.y * c - off.x * s);
        let long = (0.80 * hall.half).min(27.0);
        let wide = (0.44 * hall.half).clamp(6.5, 11.5);
        let high = (0.85 * hall.high).clamp(7.0, 13.0);
        // Steps of the height that legs take (`STEP` of the walker is half a
        // metre): four to the place at the end, one to each aisle.
        let steps = ((u - 0.55 * long) / 1.9).floor().clamp(-1.0, 3.0) + 1.0;
        let aisle = f64::from(u8::from(v.abs() > 0.56 * wide));
        let floor = off.z - 0.45 * steps.max(aisle);
        // Its roof leans in on either side, course by course.
        let lean = ((v.abs() / wide) * 4.0).floor() * 0.55;
        let mut free = (long - u.abs())
            .min(wide - v.abs())
            .min(high - lean - off.z)
            .min(floor);
        // The pillars: each its own fate since.
        let apart = 6.0;
        let n = (u / apart).round();
        if n.abs() * apart < 0.86 * long {
            let row = if v > 0.0 { 1u64 } else { 2 };
            let lot = unit(mix(self.seed ^ row << 32 ^ (n as i64 + 99) as u64));
            let stands = if lot < 0.12 {
                0.0
            } else if lot < 0.42 {
                (0.15 + 1.6 * (lot - 0.12)) * high
            } else {
                high
            };
            let foot = f64::from(u8::from(floor < 0.9 || off.z > high - 1.9));
            let side = 0.95 + 0.35 * foot;
            let aside = (u - n * apart).abs().max((v.abs() - 0.56 * wide).abs());
            free = free.min((aside - side).max(off.z - stands));
        }
        (free, floor, u)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hall(lake: f64) -> Hall {
        let mut hall = Hall {
            at: DVec3::new(30.0, -80.0, -900.0),
            half: 45.0,
            high: 36.0,
            lake,
            level: if lake > 0.0 { -900.25 } else { f64::MIN },
            way: 900.0,
            flow: 0.0,
            shape: Chamber::default(),
        };
        hall.shape = Chamber::new(&hall, 1200.0, 300.0, 77);
        hall
    }

    /// Floor and roof over a grid of places in the room.
    fn walked(hall: &Hall) -> Vec<(f64, f64)> {
        let mut all = Vec::new();
        for i in -14..=14 {
            for j in -14..=14 {
                let flat = DVec2::new(f64::from(i), f64::from(j)) * 3.0;
                if flat.length() > 0.62 * hall.half {
                    continue;
                }
                let open = |z: f64| hall.shape.free(hall, flat.extend(z)).0 > 0.0;
                let from = (-120..240).map(|k| f64::from(k) * 0.5).find(|z| open(*z));
                if let Some(low) = from {
                    let top = (0..400)
                        .map(|k| low + 0.5 * f64::from(k))
                        .find(|z| !open(*z));
                    all.push((low, top.unwrap()));
                }
            }
        }
        all
    }

    #[test]
    fn neither_floor_nor_roof_is_level() {
        for lake in [0.0, 5.0] {
            let hall = hall(lake);
            let all = walked(&hall);
            assert!(all.len() > 200, "{}", all.len());
            let spread = |v: Vec<f64>| {
                let mut v = v;
                v.sort_by(f64::total_cmp);
                v[v.len() * 9 / 10] - v[v.len() / 10]
            };
            let floor = spread(all.iter().map(|a| a.0).collect());
            let roof = spread(all.iter().map(|a| a.1).collect());
            println!("floor {floor:.1} m, roof {roof:.1} m");
            assert!(floor > 4.0 && roof > 9.0, "{floor} {roof}");
        }
    }

    #[test]
    fn it_stays_where_there_is_rock_for_it() {
        let hall = hall(0.0);
        let (up, down) = hall.shape.reaches(&hall);
        for i in -12..=12 {
            for j in -12..=12 {
                let flat = DVec2::new(f64::from(i), f64::from(j)) * 4.0;
                for z in [up + 1.0, -down - 1.0] {
                    assert!(hall.shape.free(&hall, flat.extend(z)).0 < 0.0);
                }
            }
        }
    }
}
