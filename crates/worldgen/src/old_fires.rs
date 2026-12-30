//! Volcanoes whose fire went out long ago, and what has become of them.
//!
//! Where they stand follows from the plates' history (`drift.rs`): along
//! coasts and islands under which sea floor once dived, and in the chains
//! that hot spots left behind. How far each is worn follows from its age, by
//! one law of `erosion.rs` ([`crate::erosion::outlasts`]); rain and rivers
//! then cut what is left as they cut all ground.
//!
//! **On land:** first the crater opens to one side and valleys eat into the
//! cone. Then the loose flanks are gone and what was hardest stands alone:
//! the plug of the old throat as a tower, and dykes, cracks that melt once
//! filled, as walls that run out from it. Last, when the mountain itself has
//! long gone, the ring of hard rock round its emptied chamber stands out as
//! a circle of hills, with a knot of granite in the middle.
//!
//! **In the sea:** an island is planed off by rain and waves while the floor
//! under it cools and sinks. In warm water coral keeps up with that: a reef
//! round a shrinking island, then a ring with nothing in it. In cold water,
//! or once coral has fallen behind, a mountain with a flat top, drowned.
//!
//! Numbers with their sources: `docs/research/how-plates-move.md`.

use crate::field::Field;
use crate::noise::gradient;
use crate::plates::{Plates, smooth};
use crate::seed::{Subsystem, derive, mix};
use glam::DVec3;
use std::f64::consts::PI;

/// Kilometres between the places that are asked for an old volcano.
const SPACING: f64 = 74.0;
/// Million years after which nothing of one is told any more.
const FORGOTTEN: f64 = 140.0;
/// How far from the equator, as the height of its direction, reefs grow.
const WARM: f64 = 0.48;
/// Metres that a reef stands over the sea, and the lagoon under it.
const REEF: f64 = 3.0;
const LAGOON: f64 = -38.0;
/// Million years for which coral keeps up with a sinking floor.
const KEEPS_UP: f64 = 62.0;

/// One that has gone out.
#[derive(Clone, Copy, Debug)]
pub struct Old {
    pub at: DVec3,
    /// Million years since its fire went out.
    pub age: f64,
    /// Metres from its foot to its top when it burned, and from its middle to
    /// its foot.
    pub rise: f64,
    pub reach: f64,
    /// Metres that it stands higher or lower than the sea today, were nothing
    /// worn off: the floor under it has sunk.
    pub foot: f64,
    /// Built of runny lava, and flat; or a steep cone.
    pub shield: bool,
    /// Stands in the sea.
    pub wet: bool,
    seed: u64,
}

/// What an old volcano is by now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stage {
    /// A mountain still, its crater open to one side.
    Cut,
    /// A tower and walls on low hills.
    Neck,
    /// A ring of hills.
    Ring,
    /// An island being worn down.
    Island,
    /// A ring of reef, with or without an island in it.
    Atoll,
    /// A drowned mountain with a flat top.
    Tablemount,
    /// It never reached the air.
    Seamount,
}

impl Stage {
    /// In plain words, for more than one.
    pub fn name(self) -> &'static str {
        match self {
            Stage::Cut => "mountains cut open",
            Stage::Neck => "towers and walls",
            Stage::Ring => "rings of hills",
            Stage::Island => "islands wearing down",
            Stage::Atoll => "reefs and lagoons",
            Stage::Tablemount => "drowned mountains with flat tops",
            Stage::Seamount => "mountains that never reached the air",
        }
    }
}

impl Old {
    /// The metres of its cone that stood over the sea when it went out.
    fn stood_out(&self) -> f64 {
        (self.foot + self.sunk() + self.rise).max(0.0)
    }

    /// Metres that the floor has sunk under it since.
    fn sunk(&self) -> f64 {
        if self.wet {
            crate::drift::sinks(self.age)
        } else {
            0.0
        }
    }

    /// Metres from its middle to where the sea met its flank: how wide the
    /// waves have planed it, or will.
    fn shore(&self) -> f64 {
        let over = self.stood_out() / self.rise;
        self.reach * (1.0 - (1.0 - over).max(0.0).sqrt())
    }

    fn reefs(&self) -> bool {
        self.at.y.abs() < WARM && self.stood_out() > 40.0 && (0.6..KEEPS_UP).contains(&self.age)
    }

    pub fn stage(&self) -> Stage {
        if self.wet {
            return if self.stood_out() <= 0.0 {
                Stage::Seamount
            } else if self.reefs() {
                Stage::Atoll
            } else if self.top() > 0.0 {
                Stage::Island
            } else {
                Stage::Tablemount
            };
        }
        match self.age {
            a if a < 6.0 => Stage::Cut,
            a if a < 30.0 => Stage::Neck,
            _ => Stage::Ring,
        }
    }

    /// Metres of its top over the sea today.
    fn top(&self) -> f64 {
        if self.wet {
            let out = self.stood_out();
            let left = out * crate::erosion::outlasts(self.age, crate::erosion::Stands::Island);
            self.foot + self.rise - out + left
        } else {
            self.foot + self.rise
        }
    }
}

/// All of a world.
pub struct OldFires {
    pub all: Vec<Old>,
    cells: Vec<Vec<u16>>,
    radius: f64,
    seed: u64,
}

const CELLS: (usize, usize) = (90, 180);

fn cell_of(d: DVec3) -> (usize, usize) {
    let down = 0.5 - libm::asin(d.y.clamp(-1.0, 1.0)) / PI;
    let around = libm::atan2(d.z, d.x) / (2.0 * PI) + 0.5;
    (
        ((down * CELLS.0 as f64) as usize).min(CELLS.0 - 1),
        ((around * CELLS.1 as f64) as usize).min(CELLS.1 - 1),
    )
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// By how much its outline wanders in and out.
const LOBES: f64 = 0.24;

impl OldFires {
    pub fn new(plates: &Plates) -> Self {
        let seed = derive(plates.settings.seed, Subsystem::Plates, 0x01df);
        let radius = plates.settings.radius;
        let grid = crate::drift::grid::Grid::get();
        let today = &plates.today;
        let mut all = Vec::new();
        // Where less pulls, more can stand.
        let bears = crate::gravity::Pull(plates.settings.gravity).tallest()
            / crate::gravity::Pull(crate::gravity::EARTH).tallest();

        // The chains of the hot spots.
        for (i, l) in today.left.iter().enumerate() {
            let Some(spot) = plates.hot_spots.get(l.spot).filter(|_| l.age > 0.4) else {
                continue;
            };
            let h = mix(seed ^ (i as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let here = plates.at(l.at);
            // No two were fed alike: a great one now and then, small between.
            let much = 0.40 + 0.75 * libm::pow(unit(mix(h ^ 1)), 1.6);
            let built = plates.volcano(spot, here.plate);
            // The one that stands over the spot now is the plates' own.
            if l.at.distance(spot.at) * radius < 0.8 * built.reach {
                continue;
            }
            let wet = here.continent < 0.4;
            let rise = if wet {
                built.rise * much
            } else {
                (0.42 * built.rise * much).min(2300.0 * bears)
            };
            all.push(Old {
                at: l.at,
                age: l.age,
                rise,
                reach: rise / (0.045 + 0.04 * unit(mix(h ^ 2))),
                foot: here.height,
                shield: true,
                wet,
                seed: mix(h ^ 3),
            });
        }

        // Where sea floor dived, once or still: volcanoes that have gone out
        // among those that burn, and rows of them where none burns any more.
        let area = 4.0 * PI * (radius / 1000.0) * (radius / 1000.0);
        let count = ((area / (SPACING * SPACING)) as u64).clamp(2000, 120_000);
        let golden = PI * (3.0 - 5.0_f64.sqrt());
        for i in 0..count {
            let h = mix(seed ^ 0xa2c ^ i.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let y = 1.0 - 2.0 * (i as f64 + 0.1 + 0.8 * unit(mix(h ^ 9))) / count as f64;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let turn = golden * (i as f64 + 0.6 * unit(mix(h ^ 10)));
            let p = DVec3::new(r * libm::cos(turn), y, r * libm::sin(turn));
            let arc = grid.read(&today.arc, p);
            if unit(mix(h ^ 1)) >= 0.75 * smooth(500.0, 5200.0, arc) {
                continue;
            }
            // How long since the last of them here burned; this one went out
            // some time before that.
            let out = grid.read(&today.out, p).min(300.0);
            let age = out + 0.4 + 24.0 * libm::pow(unit(mix(h ^ 2)), 2.0);
            if age > FORGOTTEN {
                continue;
            }
            let here = plates.at(p);
            let rise = (900.0 + 2300.0 * libm::pow(unit(mix(h ^ 4)), 1.5)) * bears;
            all.push(Old {
                at: p,
                age,
                rise: if here.continent < 0.4 {
                    rise + 1300.0
                } else {
                    rise
                },
                reach: rise / (0.11 + 0.08 * unit(mix(h ^ 5))),
                foot: here.height,
                shield: false,
                wet: here.height < -60.0,
                seed: mix(h ^ 6),
            });
        }
        all.truncate(usize::from(u16::MAX));
        Self::of(all, radius, seed)
    }

    pub fn of(all: Vec<Old>, radius: f64, seed: u64) -> Self {
        let mut cells = vec![Vec::new(); CELLS.0 * CELLS.1];
        for (which, old) in all.iter().enumerate() {
            let high = PI / CELLS.0 as f64;
            let reach = (1.0 + LOBES) * old.reach / radius + 0.5 * high;
            let (row, column) = cell_of(old.at);
            let rows = (reach / high).ceil() as usize + 1;
            for i in row.saturating_sub(rows)..=(row + rows).min(CELLS.0 - 1) {
                let edge = (i as f64 / CELLS.0 as f64 - 0.5)
                    .abs()
                    .max(((i + 1) as f64 / CELLS.0 as f64 - 0.5).abs());
                let across = libm::cos((edge * PI).min(0.5 * PI)) * 2.0 * PI / CELLS.1 as f64;
                let columns = if across * (CELLS.1 as f64) < 4.0 * reach || across <= 0.0 {
                    CELLS.1 / 2
                } else {
                    (reach / across).ceil() as usize + 1
                };
                for step in 0..=(2 * columns).min(CELLS.1 - 1) {
                    let j = (column + 2 * CELLS.1 + step - columns) % CELLS.1;
                    cells[i * CELLS.1 + j].push(which as u16);
                }
            }
        }
        Self {
            all,
            cells,
            radius,
            seed,
        }
    }

    pub fn near(&self, direction: DVec3) -> impl Iterator<Item = &Old> {
        let (row, column) = cell_of(direction);
        let list = &self.cells[row * CELLS.1 + column];
        list.iter().map(|i| &self.all[usize::from(*i)])
    }

    /// The nearest old volcano of a stage, for whoever wants to see one.
    pub fn nearest(&self, up: DVec3, stage: Stage) -> Option<(usize, f64)> {
        (self.all.iter().enumerate())
            .filter(|(_, o)| o.stage() == stage)
            .map(|(i, o)| (i, o.at.distance(up) * self.radius))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Metres that they add to the ground in a direction, and how much of it
    /// is their rock, from 0 to 1. `metres`: how far apart the points lie
    /// that are asked for; walls thinner than that are left out.
    pub fn relief(&self, direction: DVec3, metres: f64) -> (Field, f64) {
        let mut out = Field::constant(0.0);
        let mut share: f64 = 0.0;
        for old in self.near(direction) {
            let to = direction - old.at;
            let straight = to.length() * self.radius;
            if straight >= (1.0 + LOBES) * old.reach {
                continue;
            }
            let away = self.away(old, direction, to, straight);
            if away.value >= old.reach {
                continue;
            }
            let own = if old.wet {
                self.in_the_sea(old, away)
            } else {
                self.on_land(old, direction, to, away, metres)
            };
            // Where two stand in one place the lesser adds little.
            out = if own.value > out.value {
                own + out * 0.2
            } else {
                out + own * 0.2
            };
            let near = 1.0 - away.value / old.reach;
            share = share.max(smooth(0.05, 0.4, near) * libm::exp(-old.age / 60.0));
        }
        (out, share)
    }

    /// Metres from its middle, counted longer in some directions than in
    /// others: no mountain is a turned shape.
    fn away(&self, old: &Old, direction: DVec3, to: DVec3, straight: f64) -> Field {
        let mut away = Field {
            value: straight.max(1.0),
            slope: to / to.length().max(1.0e-12) * self.radius,
        };
        for (fine, much, salt) in [(2.9, 0.62, 1u64), (8.0, 0.38, 2)] {
            let often = fine * self.radius / old.reach;
            let mut lobes = gradient(direction * often, old.seed ^ salt);
            lobes.slope *= often;
            away = away * (lobes * (much * LOBES) + 1.0);
        }
        away
    }

    fn on_land(&self, old: &Old, direction: DVec3, to: DVec3, away: Field, metres: f64) -> Field {
        use crate::erosion::{Stands, outlasts};
        let left = (away * (-1.0 / old.reach) + 1.0).at_least(0.0);
        // What is left of the mountain. A young one is hollow-sided; the
        // older, the rounder and flatter.
        let mountain = outlasts(old.age, Stands::Cone);
        let steep = left
            * left
            * if old.shield {
                Field::constant(1.0)
            } else {
                left
            };
        let round = left * left * (left * -2.0 + 3.0);
        let worn = smooth(1.0, 12.0, old.age);
        let mut out = (steep * (1.0 - worn) + round * (0.55 * worn)) * (old.rise * mountain);

        // Its crater, eaten wide and open to one side.
        let open = smooth(0.4, 3.0, old.age) * (1.0 - smooth(7.0, 16.0, old.age));
        if open > 0.0 {
            let bearing = self.bearing(old, 0);
            let wide = old.reach * (0.10 + 0.07 * unit(mix(old.seed ^ 11)));
            let along = self.along(old, direction, bearing);
            // A bowl, and a valley that leads out of it.
            let bowl = away.smoothstep(0.35 * wide, wide) * -1.0 + 1.0;
            let beside = self.along(old, direction, old.at.cross(bearing));
            let off = square(beside * (1.0 / (0.55 * wide)));
            let valley = (off * -1.0 + 1.0).at_least(0.0)
                * along.smoothstep(0.0, wide)
                * (along.smoothstep(2.0 * wide, 5.0 * wide) * -1.0 + 1.0);
            let takes = (bowl + valley * (bowl * -1.0 + 1.0) * 0.8) * (0.42 * open);
            out = out * (takes * -1.0 + 1.0);
        }

        // The plug, and the walls that run out from it.
        let bare = smooth(4.0, 9.0, old.age) * outlasts(old.age, Stands::Plug);
        if bare > 0.02 {
            let own = |k: u64| unit(mix(old.seed ^ (20 + k)));
            let plug = 130.0 + 330.0 * own(0) * own(0);
            let high = (110.0 + 330.0 * own(1)) * bare;
            let shows = 1.0 - smooth(0.6 * plug, 2.0 * plug, metres);
            if shows > 0.0 && away.value < 3.0 * plug {
                // (Its outline is its own, not the mountain's.)
                let mut ragged = gradient(direction * (self.radius / plug), old.seed ^ 77);
                ragged.slope *= self.radius / plug;
                let straight = Field {
                    value: (to.length() * self.radius).max(1.0),
                    slope: to / to.length().max(1.0e-12) * self.radius,
                };
                let edge = straight * (ragged * 0.35 + 1.0);
                let tower = edge.smoothstep(0.62 * plug, 1.05 * plug) * -1.0 + 1.0;
                let foot = edge.smoothstep(0.8 * plug, 2.6 * plug) * -1.0 + 1.0;
                out = out + (tower * 0.8 + foot * 0.2) * (high * shows);
            }
            let walls = 2 + (own(2) * 5.0) as u64;
            for k in 0..walls {
                let thick = 7.0 + 16.0 * own(30 + k);
                let shows = 1.0 - smooth(0.8 * thick, 2.5 * thick, metres);
                if shows <= 0.0 {
                    break;
                }
                let way = self.bearing(old, 40 + k);
                let along = self.along(old, direction, way);
                let long = old.reach * (0.10 + 0.22 * own(50 + k));
                if along.value <= 0.0 || along.value > long {
                    continue;
                }
                let mut sway = gradient(direction * (self.radius / 1500.0), old.seed ^ (60 + k));
                sway.slope *= self.radius / 1500.0;
                let beside = self.along(old, direction, old.at.cross(way)) + sway * 160.0;
                let wall = (square(beside * (1.0 / thick)) * -1.0 + 1.0).at_least(0.0);
                let mut broken = gradient(direction * (self.radius / 420.0), old.seed ^ (80 + k));
                broken.slope *= self.radius / 420.0;
                let runs = along.smoothstep(0.0, 1.5 * plug)
                    * (along.smoothstep(0.6 * long, long) * -1.0 + 1.0)
                    * broken.smoothstep(-0.25, 0.05);
                out = out + wall * runs * ((14.0 + 38.0 * own(70 + k)) * bare * shows);
            }
        }

        // The ring round its chamber, and the granite within.
        let ring = smooth(16.0, 34.0, old.age) * outlasts(old.age, Stands::Ring);
        if ring > 0.02 {
            let own = |k: u64| unit(mix(old.seed ^ (90 + k)));
            // (Chambers were a few kilometres wide, however far the lava ran.)
            let wide = ((0.16 + 0.16 * own(0)) * old.reach).min(2400.0 + 3600.0 * own(4));
            let thick = 0.21 * wide;
            // No ring is round: the ground gave way along the cracks it had,
            // and streams have cut in from both sides since.
            let noise = |wave: f64, k: u64| {
                let mut n = gradient(direction * (self.radius / wave), old.seed ^ k);
                n.slope *= self.radius / wave;
                n
            };
            let bent = away + noise(1.5 * wide, 96) * (0.42 * wide);
            let cut =
                noise(0.5 * wide, 97) * (0.55 * thick) + noise(0.21 * wide, 98) * (0.5 * thick);
            let off = square((bent + cut + -wide) * (1.0 / thick));
            let gaps = noise(1.3 * wide, 95).smoothstep(-0.30, 0.25);
            let crest = noise(0.4 * wide, 99) * 0.7 + 0.8;
            // (Steep on both sides: what stood round it was softer.)
            let hills = (off * -1.0 + 1.0).smoothstep(0.0, 1.0) * gaps * crest;
            let knot = (bent + cut).smoothstep(0.05 * wide, 0.42 * wide) * -1.0 + 1.0;
            let high = (240.0 + 560.0 * own(1)) * ring;
            out = out + hills * high + knot * (high * (0.3 + 0.8 * own(2)));
        }
        out
    }

    fn in_the_sea(&self, old: &Old, away: Field) -> Field {
        let left = (away * (-1.0 / old.reach) + 1.0).at_least(0.0);
        let cone = left * left * old.rise;
        let out = old.stood_out();
        if out <= 0.0 {
            return cone;
        }
        // Whatever stood over the sea of its day is worn off at that level.
        let level = old.rise - out;
        let stays = crate::erosion::outlasts(old.age, crate::erosion::Stands::Island);
        if cone.value <= level {
            return cone;
        }
        Field {
            value: level + (cone.value - level) * stays,
            slope: cone.slope * stays,
        }
    }

    /// Coral: the ground, once all is laid on it, where a reef has kept up
    /// with the sinking of what it grew on.
    pub fn reefs(&self, direction: DVec3, ground: Field) -> Field {
        if direction.y.abs() > WARM {
            return ground;
        }
        let mut out = ground;
        for old in self.near(direction).filter(|o| o.wet && o.reefs()) {
            let shore = old.shore();
            let to = direction - old.at;
            let straight = to.length() * self.radius;
            if straight > 1.7 * shore + 2500.0 {
                continue;
            }
            let away = self.away(old, direction, to, straight);
            let wide = 260.0 + 0.045 * shore;
            // The ring, higher on some sides than on others, with gaps where
            // ships could pass; a lagoon within; and a steep wall without.
            let mut gaps = gradient(
                direction * (self.radius / (0.5 * shore + 900.0)),
                old.seed ^ 7,
            );
            gaps.slope *= self.radius / (0.5 * shore + 900.0);
            let grown = smooth(0.6, 5.0, old.age);
            let crown = gaps.smoothstep(-0.28, -0.12) * (REEF + 9.0) + -9.0;
            let off = away + -shore;
            let ring = off.smoothstep(-2.2 * wide, -0.7 * wide)
                * (off.smoothstep(0.5 * wide, 1.6 * wide) * -1.0 + 1.0);
            let within = off.smoothstep(-2.2 * wide, -0.7 * wide) * -1.0 + 1.0;
            let floor = LAGOON * smooth(3.0, 30.0, old.age);
            // It only ever builds up.
            let to_level = |out: Field, level: Field, much: Field| {
                let lifts = level + out * -1.0;
                if lifts.value <= 0.0 {
                    out
                } else {
                    out + lifts * much
                }
            };
            out = to_level(out, Field::constant(floor), within * grown);
            out = to_level(out, crown, ring * grown);
        }
        out
    }

    fn bearing(&self, old: &Old, salt: u64) -> DVec3 {
        let least = if old.at.y.abs() < 0.8 {
            DVec3::Y
        } else {
            DVec3::X
        };
        let e = crate::cube::unit(old.at.cross(least));
        let n = old.at.cross(e);
        let a = 2.0 * PI * unit(mix(old.seed ^ self.seed ^ (salt << 8)));
        e * libm::cos(a) + n * libm::sin(a)
    }

    /// Metres along a bearing from its middle.
    fn along(&self, old: &Old, direction: DVec3, way: DVec3) -> Field {
        Field {
            value: (direction - old.at).dot(way) * self.radius,
            slope: way * self.radius,
        }
    }
}

fn square(f: Field) -> Field {
    f * f
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 6_371_000.0;

    fn lone(age: f64, wet: bool) -> OldFires {
        let old = Old {
            at: DVec3::X,
            age,
            rise: if wet { 6000.0 } else { 2400.0 },
            reach: if wet { 90_000.0 } else { 16_000.0 },
            foot: if wet { -5200.0 } else { 300.0 },
            shield: wet,
            wet,
            seed: 5,
        };
        OldFires::of(vec![old], R, 3)
    }

    fn at(far: f64, turn: f64) -> DVec3 {
        crate::cube::unit(DVec3::new(
            1.0,
            far / R * libm::cos(turn),
            far / R * libm::sin(turn),
        ))
    }

    fn highest(all: &OldFires, within: f64) -> f64 {
        let mut most = f64::MIN;
        for i in 0..60 {
            for j in 0..24 {
                let p = at(within * f64::from(i) / 60.0, f64::from(j) * 0.262);
                most = most.max(all.relief(p, 10.0).0.value);
            }
        }
        most
    }

    #[test]
    fn a_dead_volcano_goes_from_mountain_to_tower_to_ring() {
        let mut last = f64::MAX;
        for age in [0.5, 3.0, 8.0, 40.0, 110.0] {
            let high = highest(&lone(age, false), 16_000.0);
            println!("{age} million years: {high:.0} m");
            assert!(high < last, "{age}: {high}");
            last = high;
        }
        // The tower stands far over the hills round it.
        let neck = lone(14.0, false);
        let far = highest(&neck, 60.0) - neck.relief(at(1500.0, 1.0), 10.0).0.value;
        assert!(far > 60.0, "{far}");
        // The ring is higher than what it encloses.
        let ring = lone(45.0, false);
        let old = ring.all[0];
        let mean = |far: f64| {
            let of = |j| ring.relief(at(far, f64::from(j) * 0.1), 30.0).0.value;
            (0..63).map(of).sum::<f64>() / 63.0
        };
        let along: Vec<f64> = (5..40)
            .map(|i| mean(f64::from(i) * 0.01 * old.reach))
            .collect();
        let most = along.iter().copied().fold(f64::MIN, f64::max);
        assert!(most > along[5] + 20.0, "{along:?}");
    }

    #[test]
    fn an_island_becomes_a_ring_of_reef_and_then_drowns() {
        let ground = |all: &OldFires, p: DVec3| {
            let floor = Field::constant(all.all[0].foot);
            all.reefs(p, floor + all.relief(p, 50.0).0).value
        };
        // Four hundred metres sank for each it stood out.
        let mut young = lone(0.5, true);
        young.all[0].foot += 100.0;
        assert!(ground(&young, at(0.0, 0.0)) > 300.0);
        let mut atoll = lone(35.0, true);
        atoll.all[0].foot = -5200.0 - crate::drift::sinks(35.0) + 300.0;
        assert_eq!(atoll.all[0].stage(), Stage::Atoll);
        let shore = atoll.all[0].shore();
        let ring: Vec<f64> = (0..200)
            .map(|i| {
                let turn = f64::from(i % 20) * 0.314;
                ground(&atoll, at(shore * (0.6 + 0.004 * f64::from(i)), turn))
            })
            .collect();
        let most = ring.iter().copied().fold(f64::MIN, f64::max);
        assert!((0.5..8.0).contains(&most), "{most}");
        let middle = ground(&atoll, at(0.0, 0.0));
        assert!((-60.0..-10.0).contains(&middle), "{middle}");
        let mut drowned = lone(90.0, true);
        drowned.all[0].foot = -5200.0 - crate::drift::sinks(90.0) + 300.0;
        assert_eq!(drowned.all[0].stage(), Stage::Tablemount);
        let top = ground(&drowned, at(0.0, 0.0));
        let near = ground(&drowned, at(0.5 * drowned.all[0].shore(), 1.0));
        assert!(top < -500.0 && (top - near).abs() < 30.0, "{top} {near}");
    }

    #[test]
    fn slopes_are_told_truly() {
        for (age, wet) in [(2.0, false), (12.0, false), (50.0, false), (20.0, true)] {
            let all = lone(age, wet);
            let mut off = Vec::new();
            for i in 0..400 {
                let p = at(40.0 * f64::from(i), 0.7 * f64::from(i));
                let here = all.relief(p, 5.0).0;
                let e = crate::cube::unit(p.cross(DVec3::Z));
                let h = 0.5 / R;
                let measured = (all.relief(p + e * h, 5.0).0.value
                    - all.relief(p - e * h, 5.0).0.value)
                    / (2.0 * h);
                off.push(((measured - here.slope.dot(e)) / R).abs());
            }
            off.sort_by(f64::total_cmp);
            assert!(off[380] < 0.01, "{age} {wet}: {:?}", &off[380..]);
        }
    }
}
