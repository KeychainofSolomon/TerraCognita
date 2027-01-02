//! What is small: ants, termites, moles and bees.
//!
//! All of it is a formula of the moment. An ant's place on its trail is how
//! long it has gone round it; a bee's is where in its errand it is. So a hill
//! that one comes back to is as it would be had one stayed, and nothing has to
//! be stepped.
//!
//! What was taken from the living: wood ants go some centimetres a second and
//! hold to trails, out on one side and home on the other; termites keep out of
//! the light and come out at night, soldiers at the sides of the column; a mole
//! works in spells round the clock and stops at a footfall; bees fly by day,
//! over ten degrees or so, and not in a stiff wind. The numbers are round
//! figures of common knowledge and were not looked up.

use super::{Now, drawn, foot, lot, mean, smooth, turned, ways};
use crate::cube::PatchId;
use crate::flora::{HERBS_WITHIN, Home, Plant, VARIANTS};
use crate::homes::Piece;
use crate::lives::needs::Needs;
use crate::lives::table::Hours;
use crate::nesters::number;
use crate::terrain::Planet;
use crate::trunks::{Air, Standing};
use glam::{DVec3, Quat, Vec3};
use std::f64::consts::TAU;

/// The bodies that there are (`bodies.rs`). An ant and a bee have two each: legs
/// in one stride and in the other, wings up and down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Small {
    Ant,
    AntSteps,
    Termite,
    Soldier,
    Bee,
    BeeBeats,
    Mole,
    /// The egg of the great bird, one metre long.
    Egg,
}

impl Small {
    pub const ALL: [Self; 8] = [
        Self::Ant,
        Self::AntSteps,
        Self::Termite,
        Self::Soldier,
        Self::Bee,
        Self::BeeBeats,
        Self::Mole,
        Self::Egg,
    ];
}

/// One of them where it is now.
#[derive(Clone, Copy, Debug)]
pub struct Member {
    pub of: Small,
    /// From the planet's middle.
    pub at: DVec3,
    pub turn: Quat,
    pub size: f32,
}

/// Metres from which on they are too small to be seen.
pub const SEEN: f64 = 13.0;
/// The same for a mole, which is ten times as long.
const MOLE_SEEN: f64 = 45.0;
/// Metres within which a mole feels a step, and seconds until it trusts the
/// quiet again.
const FEELS: f64 = 7.0;
const TRUSTS: f64 = 14.0;
/// Seconds in which it is gone.
const GOES: f64 = 0.4;

/// A home of small ones, ready to be asked who is where.
pub struct House {
    pub id: u64,
    pub home: Home,
    pub foot: DVec3,
    up: Vec3,
    tall: f64,
    /// Degrees over a year.
    mean: f64,
    who: Who,
}

enum Who {
    Colony {
        hill: Hill,
        trails: Vec<Trail>,
    },
    /// The tops of its heaps, in the order in which it dug them; and until when
    /// it stays below.
    Mole {
        tops: Vec<DVec3>,
        hushed: f64,
    },
    Hive {
        /// Places on the comb, or on the bark about the hole, and which way each
        /// faces.
        combs: Vec<(Vec3, Vec3)>,
        /// Which way it looks; where they come and go, from its foot.
        out: Vec3,
        door: Vec3,
    },
}

/// The outside of a hill as it is drawn: at so many turns about it and so many
/// heights, where that is from its foot, and which way it faces.
struct Hill {
    skin: Vec<(Vec3, Vec3)>,
}

const AROUND: usize = 32;
const HIGH: usize = 10;

impl Hill {
    fn of(plant: &Plant, foot: DVec3, up: Vec3) -> Option<Self> {
        // (What is lower than a knee has no bark to touch, for one steps over
        // it. It is the same shape, so it is touched larger and made small.)
        let large = Plant {
            height: plant.height.max(1.0),
            ..*plant
        };
        let by = plant.height / large.height;
        let standing = Standing::of(&large, foot)?;
        let still = Air {
            wind: &|_| (Vec3::ZERO, false),
            seconds: 0.0,
        };
        let (east, north) = ways(up.as_dvec3());
        let mut skin = Vec::with_capacity(AROUND * HIGH);
        for n in 0..AROUND * HIGH {
            let turn = TAU * (n % AROUND) as f64 / AROUND as f64;
            let high = f64::from(large.height) * 0.93 * (n / AROUND) as f64 / (HIGH - 1) as f64;
            let out = east * turn.cos() + north * turn.sin();
            // From outside straight in, as far each time as there is room.
            let mut off = f64::from(standing.reach) + 0.4;
            let mut found = None;
            for _ in 0..14 {
                let at = foot + up.as_dvec3() * high + out * off;
                let Some(touch) = standing.touch(at, standing.reach + 1.0, &still) else {
                    break;
                };
                found = Some(touch);
                if touch.away < 0.004 || off <= 0.0 {
                    break;
                }
                off -= f64::from(touch.away);
            }
            let touch = found?;
            let faces = if touch.faces.dot(out.as_vec3()) < -0.3 {
                -touch.faces
            } else {
                touch.faces
            };
            skin.push((
                (touch.at - foot).as_vec3() * by,
                faces.lerp(up, 0.25).normalize_or(up),
            ));
        }
        Some(Self { skin })
    }

    /// The place there: `turn` in whole turns, `high` from 0 to 1.
    fn at(&self, turn: f64, high: f64) -> (Vec3, Vec3) {
        let a = turn.rem_euclid(1.0) * AROUND as f64;
        let h = high.clamp(0.0, 1.0) * (HIGH - 1) as f64;
        let (i, j) = (a as usize % AROUND, (h as usize).min(HIGH - 2));
        let (u, v) = ((a - a.floor()) as f32, (h - j as f64) as f32);
        let of = |i: usize, j: usize| self.skin[j * AROUND + i % AROUND];
        let along = |j: usize| {
            let (p, q) = (of(i, j), of(i + 1, j));
            (p.0.lerp(q.0, u), p.1.lerp(q.1, u))
        };
        let (p, q) = (along(j), along(j + 1));
        (p.0.lerp(q.0, v), p.1.lerp(q.1, v).normalize_or(Vec3::Y))
    }
}

/// A trail from a door in the hill, down it and out over the ground.
struct Trail {
    /// Places from the foot, which way is up there, and metres from its start.
    line: Vec<(Vec3, Vec3, f32)>,
}

impl Trail {
    /// From a hill, that way out, so many metres over the ground.
    fn laid(planet: &Planet, hill: &Hill, foot: DVec3, seed: u64, turn: f64, far: f64) -> Self {
        const STEP: f64 = 0.35;
        let up = foot.normalize();
        let (east, north) = ways(up);
        let mut line: Vec<(Vec3, Vec3, f32)> = Vec::new();
        let add = |at: Vec3, up: Vec3, line: &mut Vec<(Vec3, Vec3, f32)>| {
            let from = line.last().map_or(0.0, |l| l.2 + l.0.distance(at));
            line.push((at, up, from));
        };
        for k in 0..8 {
            let (at, faces) = hill.at(turn, 0.78 * (1.0 - f64::from(k) / 7.0));
            add(at, faces, &mut line);
        }
        let mut at = line[7].0.as_dvec3();
        let mut way = TAU * turn;
        for k in 0..(far / STEP) as u64 {
            way += 0.55 * (lot(seed, 40 + k) - 0.5);
            let next = at + (east * way.cos() + north * way.sin()) * STEP;
            let to = (foot + next).normalize();
            let (ground, water) = planet.ground_and_water(to, 0.7);
            let on = to * (planet.radius + ground.value) - foot;
            // Not into water, nor over what is as steep as a wall.
            if water.is_some_and(|w| w.deep > 0.0) || (on - at).length() > 1.5 * STEP {
                break;
            }
            add(on.as_vec3(), up.as_vec3(), &mut line);
            at = on;
        }
        Self { line }
    }

    fn long(&self) -> f64 {
        self.line.last().map_or(0.0, |l| f64::from(l.2))
    }

    /// So many metres along it: where, which way up, and which way on.
    fn at(&self, far: f64) -> (Vec3, Vec3, Vec3) {
        let far = far as f32;
        let k = self.line.partition_point(|l| l.2 <= far);
        let k = k.clamp(1, self.line.len() - 1);
        let (a, b) = (self.line[k - 1], self.line[k]);
        let t = ((far - a.2) / (b.2 - a.2).max(1.0e-4)).clamp(0.0, 1.0);
        (
            a.0.lerp(b.0, t),
            a.1.lerp(b.1, t).normalize_or(Vec3::Y),
            (b.0 - a.0).normalize_or(Vec3::X),
        )
    }
}

impl House {
    fn colony(planet: &Planet, piece: &Piece) -> Option<Self> {
        let foot = foot(planet, piece);
        let up = piece.to.as_vec3();
        let id = number(planet, foot);
        let hill = Hill::of(
            &drawn(piece.home, piece.form, piece.tall, piece.turn),
            foot,
            up,
        )?;
        let tall = f64::from(piece.tall);
        let ants = piece.home == Home::AntHill;
        let many = if ants {
            2 + (2.0 * lot(id, 1) * tall) as u64
        } else {
            1 + (2.5 * lot(id, 1)) as u64
        };
        let first = lot(id, 2);
        let trails = (0..many)
            .map(|k| {
                let turn = first + (k as f64 + 0.5 * lot(id, 3 + k)) / many as f64;
                let far = if ants {
                    3.0 + 8.0 * lot(id, 10 + k) * tall.min(1.5)
                } else {
                    1.0 + 2.5 * lot(id, 10 + k)
                };
                Trail::laid(planet, &hill, foot, id ^ (k << 20), turn, far)
            })
            .collect();
        Some(Self {
            id,
            home: piece.home,
            foot,
            up,
            tall,
            mean: mean(planet, foot),
            who: Who::Colony { hill, trails },
        })
    }

    /// A comb that hangs in a tree, as the patch has laid it.
    fn hive(planet: &Planet, plant: &Plant, center: DVec3) -> Option<Self> {
        let foot = center + Vec3::from(plant.offset).as_dvec3();
        let up = foot.normalize().as_vec3();
        let large = Plant {
            height: plant.height.max(1.0),
            offset: [0.0; 3],
            ..*plant
        };
        let by = plant.height / large.height;
        let standing = Standing::of(&large, foot)?;
        let still = Air {
            wind: &|_| (Vec3::ZERO, false),
            seconds: 0.0,
        };
        let (side, out) = standing.axes();
        let hole = plant.kind().home == Home::BeeHole;
        let hold = crate::flora::homes::hold(usize::from(plant.shape) % VARIANTS);
        let tall = large.height;
        // A comb is covered on both its sides, a trunk has one.
        let sides: &[f32] = if hole { &[1.0] } else { &[1.0, -1.0] };
        let half = if hole { 0.45 } else { 0.96 * hold.half };
        let mut combs = Vec::new();
        for n in 0..84 * sides.len() {
            let out = out * sides[n / 84];
            let (u, v) = (
                half * ((n % 12) as f32 - 5.5) / 5.5,
                0.03 + 0.94 * (n % 84 / 12) as f32 / 6.0,
            );
            // (Its upper edge is within the limb.)
            if !hole && v > hold.high + hold.slope * u - 0.10 {
                continue;
            }
            let from = up * (v * tall) + side * (u * tall);
            // From before it straight in.
            let mut off = 0.6 * tall;
            for _ in 0..16 {
                let at = foot + (from + out * off).as_dvec3();
                let Some(touch) = standing.touch(at, 1.2 * tall, &still) else {
                    break;
                };
                if touch.away < 0.005 {
                    let faces = touch.faces * touch.faces.dot(out).signum();
                    combs.push(((touch.at - foot).as_vec3() * by, faces));
                    break;
                }
                off -= touch.away;
                if off < 0.0 {
                    break;
                }
            }
        }
        // They leave from the lower part of a comb, or through the hole.
        let high = if hole { 0.5 } else { 0.3 * hold.high };
        let door = up * (high * plant.height - (0.08 * plant.height).min(0.25));
        (combs.len() > 5).then(|| Self {
            id: number(planet, foot),
            home: plant.kind().home,
            foot,
            up,
            tall: f64::from(plant.height),
            mean: mean(planet, foot),
            who: Who::Hive { combs, out, door },
        })
    }

    /// Which way combs look, away from their tree.
    pub fn faces(&self) -> Option<DVec3> {
        match &self.who {
            Who::Hive { out, .. } => Some(out.as_dvec3()),
            _ => None,
        }
    }

    /// Who is where now. Nothing is told of what is too far off to be seen.
    pub fn members(&mut self, now: &Now, tell: &mut impl FnMut(Member)) {
        let far = now.eye.distance(self.foot);
        match &mut self.who {
            Who::Mole { tops, hushed } => {
                if far < MOLE_SEEN + 30.0 {
                    let near = tops.iter().any(|t| t.distance(now.eye) < FEELS + 1.7);
                    if near && now.walks.is_some_and(|v| v > 0.4) {
                        // (Down in a moment, and it stays down as long as it hears
                        // more of them.)
                        let least = if *hushed > now.at { GOES } else { 0.0 };
                        *hushed = hushed.max(now.at + TRUSTS - least);
                    }
                    // (A clock that was set back.)
                    if *hushed > now.at + TRUSTS {
                        *hushed = 0.0;
                    }
                    mole(self.id, self.up, tops, *hushed, now, tell);
                }
            }
            Who::Colony { hill, trails } => {
                let reach = trails.iter().map(Trail::long).fold(1.0, f64::max);
                if far < SEEN + reach {
                    let warm = self.mean + now.warmer;
                    let house = (self.id, self.foot, self.tall);
                    if self.home == Home::AntHill {
                        ants(house, warm, hill, trails, now, tell);
                    } else {
                        termites(house, warm, hill, trails, now, tell);
                    }
                }
            }
            Who::Hive { combs, out, door } => {
                if far < SEEN + 9.0 {
                    let warm = self.mean + now.warmer;
                    bees(
                        (self.id, self.foot, self.tall),
                        warm,
                        (combs, self.home == Home::BeeHole),
                        (*out, self.up, *door),
                        now,
                        tell,
                    );
                }
            }
        }
    }
}

/// Those that go up and down a trail: out on the right, home on the left.
struct Traffic {
    seed: u64,
    /// To the metre, one way; metres a second; metres between the two lanes.
    thick: f64,
    pace: f64,
    lanes: f64,
    /// How many of those that there are are out.
    share: f64,
    size: f32,
}

impl Traffic {
    fn goes(
        &self,
        trail: &Trail,
        foot: DVec3,
        now: &Now,
        body: &dyn Fn(u64, f64) -> Small,
        tell: &mut impl FnMut(Member),
    ) {
        let long = trail.long();
        if long < 0.5 {
            return;
        }
        for k in 0..(2.0 * long * self.thick) as u64 {
            let own = self.seed ^ (k << 32);
            if lot(own, 0) > self.share {
                continue;
            }
            let pace = self.pace * (0.8 + 0.4 * lot(own, 1));
            let gone = (2.0 * long * lot(own, 2) + pace * now.at).rem_euclid(2.0 * long);
            let home = gone > long;
            let far = if home { 2.0 * long - gone } else { gone };
            let (at, up, on) = trail.at(far);
            if (foot + at.as_dvec3()).distance(now.eye) > SEEN {
                continue;
            }
            let on = if home { -on } else { on };
            // Each keeps to its side, and wavers a little on it.
            let sways = 9.0 * far + TAU * lot(own, 3);
            let aside = self.lanes * (0.5 + 0.35 * sways.sin() + 0.5 * (lot(own, 4) - 0.5));
            let right = on.cross(up).normalize_or(Vec3::Z);
            let heads = (on + right * (self.lanes * 0.35 * 9.0 * sways.cos()) as f32).normalize();
            tell(Member {
                of: body(k, now.at + 7.0 * lot(own, 5)),
                at: foot + (at + right * aside as f32 + up * 0.002).as_dvec3(),
                turn: turned(heads, up),
                size: self.size * (0.85 + 0.3 * lot(own, 6) as f32),
            });
        }
    }
}

/// Legs in one stride or the other.
fn strides(at: f64) -> Small {
    if (at * 7.0).fract() < 0.5 {
        Small::Ant
    } else {
        Small::AntSteps
    }
}

/// What share of an ant hill is out: too cold they are stiff, too hot they stay
/// below; by night fewer go out; and rain keeps them in, a downpour all of them.
/// (Degrees; the hour of the day; millimetres of rain an hour.)
pub fn ants_out(warm: f64, hour: f64, rain: f64) -> f64 {
    let day = if Needs::awake(Hours::Day, hour) {
        1.0
    } else {
        0.35
    };
    smooth(4.0, 14.0, warm)
        * (1.0 - smooth(33.0, 41.0, warm))
        * day
        * (1.0 - smooth(0.3, 4.0, rain))
}

/// The same of termites. Their skin is thin: they shun the sun, and come out when
/// it is gone. Damp air suits them, so a light rain does not keep them in; a heavy
/// one washes their roads away.
pub fn termites_out(warm: f64, hour: f64, rain: f64) -> f64 {
    let dark = if Needs::awake(Hours::Day, hour) {
        smooth(17.5, 19.5, hour).max(1.0 - smooth(6.0, 7.5, hour))
    } else {
        1.0
    };
    smooth(10.0, 18.0, warm) * (0.05 + 0.95 * dark) * (1.0 - smooth(4.0, 16.0, rain))
}

/// What share of the bees is out flying: by day, when it is warm, in no more than a
/// fresh wind, and not in rain, which beats them down.
pub fn bees_fly(warm: f64, hour: f64, wind: f64, rain: f64) -> f64 {
    if !Needs::awake(Hours::Day, hour) {
        return 0.0;
    }
    smooth(9.0, 15.0, warm) * (1.0 - smooth(7.0, 11.0, wind)) * (1.0 - smooth(0.1, 1.5, rain))
}

fn ants(
    (id, foot, tall): (u64, DVec3, f64),
    warm: f64,
    hill: &Hill,
    trails: &[Trail],
    now: &Now,
    tell: &mut impl FnMut(Member),
) {
    let share = ants_out(warm, now.hour, now.rain);
    if share <= 0.0 {
        return;
    }
    for (k, trail) in trails.iter().enumerate() {
        Traffic {
            seed: id ^ (k as u64) << 8,
            thick: 24.0,
            pace: 0.035,
            lanes: 0.035,
            share,
            size: 1.0,
        }
        .goes(trail, foot, now, &|_, at| strides(at), tell);
    }
    // And those that are busy with the hill itself.
    if foot.distance(now.eye) > SEEN {
        return;
    }
    for k in 0..(380.0 * tall) as u64 {
        let own = id ^ 0xA1 ^ (k << 32);
        if lot(own, 0) > share {
            continue;
        }
        // Up and down and round, each at a pace of its own.
        let place = |at: f64| {
            let slow = 0.6 + 0.8 * lot(own, 1);
            let a = lot(own, 2) + 0.10 * (at * slow / 21.0 + TAU * lot(own, 3)).sin();
            let h = 0.42 + 0.36 * (at * slow / 27.0 + TAU * lot(own, 4)).sin();
            hill.at(a, h)
        };
        let ((p, up), (q, _)) = (place(now.at), place(now.at + 0.5));
        tell(Member {
            of: strides(now.at + 5.0 * lot(own, 5)),
            at: foot + (p + up * 0.002).as_dvec3(),
            turn: turned((q - p).normalize_or(up.any_orthonormal_vector()), up),
            size: 0.85 + 0.3 * lot(own, 6) as f32,
        });
    }
}

fn termites(
    (id, foot, _): (u64, DVec3, f64),
    warm: f64,
    hill: &Hill,
    trails: &[Trail],
    now: &Now,
    tell: &mut impl FnMut(Member),
) {
    let share = termites_out(warm, now.hour, now.rain);
    for (k, trail) in trails.iter().enumerate() {
        let seed = id ^ (k as u64) << 8;
        // Workers in a close column; one in some fifteen is a soldier.
        Traffic {
            seed,
            thick: 26.0,
            pace: 0.018,
            lanes: 0.022,
            share,
            size: 1.0,
        }
        .goes(trail, foot, now, &|_, _| Small::Termite, tell);
        Traffic {
            seed: seed ^ 0x50,
            thick: 1.8,
            pace: 0.012,
            lanes: 0.075,
            share,
            size: 1.0,
        }
        .goes(trail, foot, now, &|_, _| Small::Soldier, tell);
    }
    if foot.distance(now.eye) > SEEN {
        return;
    }
    // Where the mound is being mended: a crowd that hardly stirs.
    let (turn, high) = (lot(id, 60), 0.10 + 0.35 * lot(id, 61));
    for k in 0..70u64 {
        let own = id ^ 0xB2 ^ (k << 32);
        if lot(own, 0) > share {
            continue;
        }
        let stirs = |n: u64| 0.012 * (now.at / (4.0 + 5.0 * lot(own, n)) + TAU * lot(own, n)).sin();
        let a = turn + 0.09 * (lot(own, 1) + lot(own, 2) - 1.0) + 0.4 * stirs(3);
        let h = high + 0.16 * (lot(own, 4) + lot(own, 5) - 1.0) + stirs(6);
        let (p, up) = hill.at(a, h);
        let spin = Quat::from_axis_angle(up, (TAU * lot(own, 7) + 30.0 * stirs(8)) as f32);
        tell(Member {
            of: Small::Termite,
            at: foot + (p + up * 0.002).as_dvec3(),
            turn: turned(spin * up.any_orthonormal_vector(), up),
            size: 0.85 + 0.3 * lot(own, 9) as f32,
        });
    }
}

/// How far a mole is out of its heap, from 0 to 1, and which heap that is.
/// It pushes earth up in spells: first at one heap, then at another.
fn digs(id: u64, many: usize, at: f64) -> (f64, usize) {
    let round = 34.0 + 22.0 * lot(id, 1);
    let turn = at / round + lot(id, 2);
    let (n, t) = (turn.floor(), turn.fract() * round);
    let which = lot(id ^ (n as i64 as u64) << 16, 3) * many as f64;
    let out = smooth(0.0, 1.4, t) * (1.0 - smooth(10.0, 11.2, t));
    (out, which as usize % many)
}

fn mole(id: u64, up: Vec3, tops: &[DVec3], hushed: f64, now: &Now, tell: &mut impl FnMut(Member)) {
    let (out, which) = digs(id, tops.len(), now.at);
    // Quick to go, slow to come back.
    let left = hushed - now.at;
    let hides = smooth(0.0, 2.0, left) * (1.0 - smooth(TRUSTS - GOES, TRUSTS, left));
    let out = out * (1.0 - hides);
    let top = tops[which];
    if out <= 0.0 || top.distance(now.eye) > MOLE_SEEN {
        return;
    }
    // Snout first, shoving: twice a second it heaves.
    let heaves = 0.012 * (now.at * 11.0).sin().max(0.0) + 0.006 * (now.at * 3.1).sin();
    let rises = -0.17 + 0.14 * out + heaves * out;
    let (east, north) = ways(up.as_dvec3());
    let looks = TAU * lot(id, 7 + which as u64) + 0.5 * (now.at * 0.7).sin();
    let aside = (east * looks.cos() + north * looks.sin()).as_vec3();
    let ahead = (up + aside * 0.45).normalize();
    tell(Member {
        of: Small::Mole,
        at: top + up.as_dvec3() * rises,
        // (Its back to the side that it leans away from.)
        turn: turned(ahead, (up * 0.45 - aside).normalize()),
        size: 1.0,
    });
}

fn bees(
    (id, foot, tall): (u64, DVec3, f64),
    warm: f64,
    (combs, within): (&[(Vec3, Vec3)], bool),
    (out, up, door): (Vec3, Vec3, Vec3),
    now: &Now,
    tell: &mut impl FnMut(Member),
) {
    // On the combs, close together: more by night and in the cold, when all
    // are home.
    let flies = bees_fly(warm, now.hour, now.wind, now.rain);
    let stirs = smooth(2.0, 16.0, warm);
    // Bees that nest in the open cover their comb, bee by bee, and leave a few
    // places bare by day. Those of a hollow tree are within; by day some sit
    // about the hole, by night none.
    let (many, away) = if within {
        (34.0, 1.0 - 0.9 * flies)
    } else {
        (1700.0 * tall, 0.2 * flies)
    };
    for k in 0..many as u64 {
        let own = id ^ 0xC3 ^ (k << 32);
        if lot(own, 0) < away {
            continue;
        }
        let (at, faces) = combs[(lot(own, 1) * combs.len() as f64) as usize % combs.len()];
        let a = faces.any_orthonormal_vector();
        let b = faces.cross(a);
        let reach = 0.05 + 0.05 * lot(own, 2);
        let round = |t: f64| {
            let w = t * stirs / (5.0 + 6.0 * lot(own, 3)) + TAU * lot(own, 4);
            (a * w.cos() as f32 + b * (1.7 * w).sin() as f32) * reach as f32
        };
        let (p, q) = (round(now.at), round(now.at + 0.2));
        tell(Member {
            of: Small::Bee,
            at: foot + (at + p + faces * 0.006).as_dvec3(),
            turn: turned((q - p).normalize_or(a), faces),
            size: 0.85 + 0.2 * lot(own, 5) as f32,
        });
    }
    if flies <= 0.0 {
        return;
    }
    for k in 0..if within {
        34
    } else {
        (20.0 + 38.0 * tall) as u64
    } {
        let own = id ^ 0xD4 ^ (k << 32);
        // (From a comb they fly to both sides.)
        let out = if within || lot(own, 7) < 0.5 {
            out
        } else {
            -out
        };
        let side = out.cross(up);
        if lot(own, 0) > flies {
            continue;
        }
        // An errand: some time before the combs, then off to what flowers, and
        // back.
        let round = 9.0 + 11.0 * lot(own, 1);
        let turn = TAU * (lot(own, 2) - 0.5) * 0.42;
        let far = (out * turn.cos() as f32 + side * turn.sin() as f32) * 17.0
            + up * (5.0 * lot(own, 3) - 3.0) as f32;
        let place = |t: f64| {
            let u = (t / round + lot(own, 4)).rem_euclid(1.0);
            let gone = smooth(0.50, 0.74, u) - smooth(0.76, 1.0, u);
            let w = |n: u64, quick: f64| {
                (t * quick * (0.8 + 0.4 * lot(own, n)) + 6.0 * lot(own, n + 9)).sin()
            };
            let hangs = out * (0.22 * w(10, 1.9) + 0.05 * w(11, 7.3)) as f32
                + side * (0.42 * w(12, 1.3) + 0.06 * w(13, 8.9)) as f32
                + up * (0.26 * w(14, 1.6) + 0.04 * w(15, 6.1)) as f32;
            // At either end of the errand it goes in, or sits down.
            let home = 1.0 - smooth(0.0, 0.07, u) + smooth(0.93, 1.0, u);
            let before = out * 0.42 + hangs * (1.0 - 0.6 * gone) as f32 + far * gone as f32;
            door + before * (1.0 - home) as f32 - out * (0.03 * home) as f32
        };
        let (p, q) = (place(now.at), place(now.at + 0.05));
        let at = foot + p.as_dvec3();
        if at.distance(now.eye) > SEEN {
            continue;
        }
        let on = (q - p).normalize_or(out);
        // (It hangs from its wings, and does not stand on its head.)
        let on = (on - up * on.dot(up) * 0.7).normalize_or(out);
        tell(Member {
            of: if (now.at * 17.0 + 5.0 * lot(own, 6)).fract() < 0.5 {
                Small::Bee
            } else {
                Small::BeeBeats
            },
            at,
            turn: turned(on, up),
            size: 0.85 + 0.2 * lot(own, 5) as f32,
        });
    }
}

impl Planet {
    /// The homes of what is small within so many metres, but for the combs.
    pub fn small_houses(
        &self,
        direction: DVec3,
        reach: f64,
        known: &dyn Fn(u64) -> bool,
    ) -> Vec<House> {
        let pieces = self.homes_near(direction, reach);
        let mut all = Vec::new();
        // The heaps of one mole belong together: those that were thrown up in one
        // run of one square.
        let mut runs: Vec<(PatchId, u8, Vec<DVec3>)> = Vec::new();
        for piece in &pieces {
            match piece.home {
                Home::AntHill | Home::Spire | Home::Dome => {
                    if !known(number(self, foot(self, piece))) {
                        all.extend(House::colony(self, piece));
                    }
                }
                Home::MoleHill => {
                    let level = self.homes_square();
                    let square = PatchId::containing(piece.to, level);
                    let top = piece.to * (self.radius + piece.high + f64::from(piece.tall));
                    match runs.iter_mut().find(|r| (r.0, r.1) == (square, piece.site)) {
                        Some(run) => run.2.push(top),
                        None => runs.push((square, piece.site, vec![top])),
                    }
                }
                _ => {}
            }
        }
        for (square, site, _) in runs {
            // (All of its heaps, those out of reach too, so that it is the same mole
            // from wherever it is seen.)
            let tops: Vec<DVec3> = (self.homes_in(square).iter())
                .filter(|p| p.home == Home::MoleHill && p.site == site)
                .map(|p| p.to * (self.radius + p.high + f64::from(p.tall)))
                .collect();
            let Some(first) = tops.first().copied() else {
                continue;
            };
            let id = number(self, first);
            if !known(id) {
                all.push(House {
                    id,
                    home: Home::MoleHill,
                    foot: first,
                    up: first.normalize().as_vec3(),
                    tall: 0.3,
                    mean: 0.0,
                    who: Who::Mole { tops, hushed: 0.0 },
                });
            }
        }
        all
    }

    /// The level of the squares that homes are laid by.
    fn homes_square(&self) -> u8 {
        crate::flora::cell_level(self.radius) - 5
    }

    /// The patches of ground whose trees may hold combs, about a place: small ones,
    /// which are quickly laid.
    pub fn hive_patches(&self, direction: DVec3, reach: f64) -> Vec<PatchId> {
        let level = crate::flora::cell_level(self.radius) - HERBS_WITHIN.trailing_zeros() as u8;
        let side = std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << level);
        let (east, north) = ways(direction);
        let steps = (reach / (0.9 * side)).ceil() as i32;
        let mut all: Vec<PatchId> = Vec::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + north * f64::from(j)) * (0.9 * side);
                if off.length() > reach + side {
                    continue;
                }
                let to = (direction + off / self.radius).normalize();
                let id = PatchId::containing(to, level);
                if !all.contains(&id) {
                    all.push(id);
                }
            }
        }
        all
    }

    /// The combs in the trees of a patch. They hang on trees and are laid with
    /// them, so the patch has to be made to know; where no tree is great enough,
    /// or it is too cold or dry for bees, that is not done.
    pub fn hives_of(&self, patch: PatchId) -> Vec<House> {
        let up = patch.direction(1, 1, 2);
        let high = self.height(up, 12.0).value;
        let c = self.climate(up, high as f32);
        if high < 1.0 || !(4.0..32.0).contains(&c.warmth) || c.rain < 0.28 {
            return Vec::new();
        }
        let amounts = crate::ground::amounts(c, high as f32, 0.02);
        let wooded: f32 = (crate::ground::LAYERS.iter().zip(&amounts))
            .filter(|(l, _)| l.stand == crate::flora::Stand::Trees)
            .map(|(_, a)| *a)
            .sum();
        if wooded < 0.05 {
            return Vec::new();
        }
        let made = crate::patch::PatchData::generate(self, patch);
        (made.plants.iter())
            .filter(|p| matches!(p.kind().home, Home::Combs | Home::BeeHole))
            .filter_map(|p| House::hive(self, p, made.center))
            .collect()
    }
}
