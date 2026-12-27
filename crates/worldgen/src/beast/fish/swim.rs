//! How a fish swims, from its shape.
//!
//! What it weighs is the water it would displace, and what it can do comes of
//! the muscle behind its head, against the skin and the fins it has to drag
//! along. A tail can only push as fast as it can beat, and a small one beats
//! faster: so a small fish is quick for its size and a large one is quick.
//! Under water the pull of the world is nearly nothing to it, for the water
//! bears it; it only asks how much heavier than water it is. Above water it
//! asks all of it.
//!
//! And how it is bent while it does so: a wave that runs from head to tail,
//! which is a table of places along its back for this moment (`Bent`).

use super::life::{DIES, Kills};
use super::{Genes, STATIONS, Slot, mix};
use crate::beast::smooth;
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Kilograms in a cubic metre: of sea water, of flesh, and of air.
pub const SEA: f32 = 1025.0;
const AIR: f32 = 1.2;
/// Watts from a kilogram of muscle that is spent at once, and how much of
/// that a tail makes into going forward.
const SPENT: f32 = 110.0;
const WELL: f32 = 0.55;
/// How far a tail swings to both sides for each metre it goes on, times how
/// often: what everything that swims by beating has come to.
const STROUHAL: f32 = 0.30;

/// What a body can do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Able {
    /// Kilograms, and square metres of skin and of all fins.
    pub mass: f32,
    pub skin: f32,
    pub fins: f32,
    /// Watts, in a burst.
    pub power: f32,
    /// Metres in a second: all day, and in a burst.
    pub cruise: f32,
    pub burst: f32,
    /// Beats in a second at most.
    pub beats: f32,
    /// How fast it is seen to go round, in radians a second.
    pub seen: f32,
    /// How much of a turn in a second it can do, for each length it goes on;
    /// and standing.
    pub turns: f32,
    pub pivots: f32,
    /// How wide it can open its mouth, and how thick it is, in metres.
    pub gape: f32,
    pub thick: f32,
    /// Newtons that water holds it back with at a metre in a second, and how
    /// much of its power goes into going forward.
    pub drags: f32,
    pub well: f32,
    /// Square metres that carry it in the air.
    pub wings: f32,
    /// How well it passes from afar for a harmless fish, from 0 to 1: that
    /// takes arms to hide, an eye where none is, and a fin on its back.
    pub fools: f32,
    /// How it kills.
    pub kills: Kills,
    /// Newtons it bites with at the front of its mouth, and newtons its arms
    /// hold with.
    pub bite: f32,
    pub holds: f32,
}

/// Newtons that a square metre of an arm's muscle pulls with: measured in a
/// longfin squid's tentacles, 315 kPa.
const PULLS: f32 = 3.0e5;

/// How hard one bites at the front of its mouth, in newtons.
///
/// The force of a muscle goes with its cut, so a bite goes with the mass to
/// the power of 2/3. Measured and reckoned ones, as newtons for one kilogram:
/// spiny dogfish 22, blacktip shark 33, lemon shark 58, horn shark 78,
/// sevengill 123, sheepshead 270, striped burrfish 1190. A long jaw is a long
/// lever against its own muscle; who cracks shells has far more of that. For
/// a *Dunkleosteus* of 4.1 m, over 6000 N have been reckoned at the tip,
/// which is what is had here for one of that size.
///
/// But that muscle has to be in its head: a long neck with a small one on it
/// bites no harder than what there is room for.
fn bite(g: &Genes, mass: f32) -> f32 {
    let of_one = match Kills::by(g) {
        Kills::Crushes => 40.0 / g.jaw.long.max(0.04),
        // Not known of any large squid: a guess.
        Kills::Grasps => 12.0,
        // Thin jaws for a wide mouth.
        Kills::Snags => 2.6 / g.jaw.long.max(0.04),
        _ => 4.0 / g.jaw.long.max(0.04),
    };
    let [back, belly, side] = g.trunk.at(1.2 * g.jaw.long);
    let head = PI * 0.5 * (back + belly) * side * g.long * g.long;
    // Of the newtons that a square metre of muscle has, what is left of the
    // cut of a head when a third of it is muscle, on a lever of one in five.
    let room = PULLS / 15.0
        * match Kills::by(g) {
            // Puffers have most of their cheeks full of it.
            Kills::Crushes => 20.0,
            _ => 1.0,
        };
    (of_one * mass.powf(2.0 / 3.0)).min(room * head)
}

impl Able {
    pub fn of(g: &Genes) -> Self {
        let l = g.long;
        // What it is thick, cut by cut.
        let (mut all, mut behind, mut skin) = (0.0, 0.0, 0.0);
        let mut thick = 0.0f32;
        for k in 1..STATIONS.len() {
            let deep = STATIONS[k] - STATIONS[k - 1];
            let cut = |k: usize| {
                let high = 0.5 * (g.trunk.back[k] + g.trunk.belly[k]);
                (PI * high * g.trunk.side[k], PI * (high + g.trunk.side[k]))
            };
            let (a, b) = (cut(k - 1), cut(k));
            let much = deep * 0.5 * (a.0 + b.0);
            all += much;
            skin += deep * 0.5 * (a.1 + b.1);
            let f = 0.5 * (STATIONS[k] + STATIONS[k - 1]);
            let clad = if f < g.rare.armour { 0.6 } else { 1.0 };
            behind += much * smooth(0.12, 0.34, f) * clad;
            thick = thick.max(g.trunk.back[k] + g.trunk.belly[k]);
        }
        // Arms are flesh too, and all of it muscle, but they only trail.
        let arms = 10.0 * PI * (0.020f32).powi(2) * 0.45 * g.rare.arms;
        let mass = SEA * (1.0 + g.way.sinks) * (all + arms) * l.powi(3);
        let (tail, high) = g.tail.size();
        let mut fins = 2.0 * tail;
        let mut wings = 0.0;
        for slot in Slot::ALL {
            if let Some(fin) = &g.fins[slot as usize] {
                let both = if slot.paired() { 2.0 } else { 1.0 };
                // What is long and soft is dragged more than its size says.
                fins += 2.0 * both * fin.area() * (1.0 + 2.0 * fin.veil);
                if slot.paired() && fin.stands < 0.5 {
                    wings += 2.0 * fin.area();
                }
            }
        }
        fins += 2.0 * tail * 2.0 * g.tail.veil + 1.2 * g.rare.arms * 0.04;
        let (skin, fins, wings) = (skin * l * l, fins * l * l, wings * l * l);
        let muscle = SEA * behind * l.powi(3) * 0.75;
        let power = muscle * SPENT;
        // A body that is short for its thickness leaves a wake.
        let blunt = 0.0035 + 0.05 * thick.powi(2) + 0.0010 * l.powf(-0.5);
        let drags = 0.5 * SEA * blunt * (skin + 1.4 * fins);
        // A tail that is too small for its body slips.
        // Without any it has still its own body to wind.
        let bites = (high / (1.1 * thick)).clamp(0.10, 1.0).sqrt();
        let by_tail = bites * (1.0 - g.way.flaps) + 0.55 * g.way.flaps;
        let well = WELL * mix(by_tail, 0.45, g.way.jets);
        let strong = (well * power / drags).cbrt();
        let beats = 6.6 * l.powf(-0.60);
        let quick = 0.20 * l * beats / STROUHAL;
        let burst = strong.min(quick * mix(1.0, 0.75, g.way.flaps.max(g.way.jets)));
        // All day it has the red flesh only, a tenth part, and spends less.
        let cruise = (burst * 0.38).min(strong * 0.40).min(0.55 + 0.9 * l);
        let mouth = g.trunk.at(g.jaw.long);
        Self {
            mass,
            skin,
            fins,
            power,
            cruise,
            burst,
            beats,
            seen: (TAU * beats).min(17.0) / (1.0 + 2.6 * g.tail.veil.max(0.15) - 0.39),
            turns: 1.6 + 3.0 * g.way.loose + 1.5 * g.way.waves * smooth(0.20, 0.08, thick),
            pivots: 0.35 + 1.1 * g.way.flaps + 0.6 * g.way.jets,
            gape: l * (1.15 * g.jaw.long).max(0.6 * mouth[2]),
            thick: thick * l,
            drags,
            well,
            wings,
            kills: Kills::by(g),
            bite: bite(g, mass),
            // Eight arms of muscle, and half of what they could pull with is
            // as much as their suckers bring to bear.
            holds: if g.rare.arms > 0.1 {
                let half = 0.018 * (g.trunk.at(0.0)[2] / 0.05).min(1.6) * l;
                0.5 * 8.0 * PULLS * PI * half.powi(2)
            } else {
                0.0
            },
            fools: g.rare.decoy
                * smooth(0.0, 0.3, g.rare.arms)
                * if g.fins[Slot::Dorsal as usize].is_some() {
                    1.0
                } else {
                    0.5
                },
        }
    }

    /// The square of the speed at which its fins carry it in the air.
    pub fn glides(&self, pull: f32) -> f32 {
        2.0 * self.mass * pull / (AIR * self.wings.max(1e-6) * 1.4)
    }

    /// Newtons it can push itself forward with at a speed.
    pub fn force(&self, speed: f32) -> f32 {
        self.well * self.power / speed.max(0.25 * self.burst)
    }

    /// How fast it can get along the top of the water with nothing but the
    /// end of its tail in it: then it is only air that holds it back. Flying
    /// fish do it, beating three times as fast as they can below.
    pub fn taxis(&self) -> f32 {
        let strong = (self.well * self.power / (0.004 * self.drags)).cbrt();
        strong.min(6.0 * self.burst)
    }

    /// Metres it leaps up out of the water at most.
    pub fn leaps(&self, pull: f32) -> f32 {
        self.burst * self.burst / (2.0 * pull)
    }

    /// How fast its mantle goes through its strokes, in radians a second. It
    /// breathes with the same strokes, so they never end. What is large has
    /// more water to move by a wall that is hardly quicker.
    pub fn strokes(&self, hard: f32, long: f32) -> f32 {
        TAU * (0.34 + 0.75 * hard) * long.powf(-0.45)
    }

    /// How fast its tail goes round, in radians a second, at such a speed.
    /// What is small beats faster than can be seen, and is shown as fast as
    /// can be; and long soft fins let no tail beat fast.
    pub fn beat(&self, speed: f32, long: f32) -> f32 {
        (TAU * STROUHAL * speed / (0.20 * long)).clamp(0.0, self.seen)
    }
}

/// Of a stroke of the mantle, how much is the squeeze. The rest of it the
/// mantle fills again, which cannot be hurried so.
const SQUEEZE: f32 = 0.26;

/// How far a mantle is squeezed at a place in its stroke: 0 full, 1 empty.
pub(super) fn squeezed(phase: f32) -> f32 {
    let u = (phase / TAU).rem_euclid(1.0);
    smooth(0.0, SQUEEZE, u) * smooth(1.0, SQUEEZE + 0.06, u)
}

/// How hard the water comes out then, against the mean of the whole stroke:
/// all of it while it is squeezed, and nothing while it fills.
pub fn spouts(phase: f32) -> f32 {
    let u = (phase / TAU).rem_euclid(1.0);
    if u < SQUEEZE {
        0.5 * PI / SQUEEZE * (PI * u / SQUEEZE).sin()
    } else {
        0.0
    }
}

/// How it is held at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Where in its beat it is, and how far its tail swings, in lengths.
    pub phase: f32,
    pub sway: f32,
    /// How much its body is curved in a turn, in radians from head to tail:
    /// before the middle of it, and at its tail. A bend begins at the head and
    /// runs back, so the tail still has what the head had a moment ago.
    pub curve: f32,
    pub after: f32,
    /// From 0 to 1: its mouth, its blowing up, its paired fins laid back.
    pub jaw: f32,
    pub puff: f32,
    pub fold: f32,
    /// How far its breast fins beat up and down, in radians.
    pub flap: f32,
    /// How hard the water strokes its fins back.
    pub trail: f32,
    /// How far its arms are apart, and how far its tentacles are shot out.
    pub apart: f32,
    pub shot: f32,
    /// What its tentacles have hold of, if anything: how firmly, and how far
    /// its arms are coiled about it; where that is, in its own lengths; which
    /// way it lies there, and half how thick and how long it is.
    pub holds: f32,
    pub coils: f32,
    pub prey: Vec3,
    pub axis: Vec3,
    pub round: f32,
    pub reach: f32,
    /// How far its mantle is squeezed, or overfull, and which way the funnel
    /// under it looks: 1 forward, so that it goes backwards, and -1 back.
    pub blows: f32,
    pub aims: f32,
    /// Where its breast fins are in their beat, and how many waves run along
    /// one of them at once.
    pub rows: f32,
    pub ripples: f32,
    /// How far it is limp, and which way is down for what hangs then.
    pub limp: f32,
    pub down: Vec3,
    /// If only a part of it is there: where along it the cut is, and whether
    /// what is before it (1) or behind it (2) is left. 0 is all of it.
    pub cut: f32,
    pub part: u8,
    /// Seconds, for what is never still.
    pub time: f32,
}

impl Motion {
    /// As it was made.
    pub const REST: Motion = Motion {
        phase: 0.0,
        sway: 0.0,
        curve: 0.0,
        after: 0.0,
        jaw: 0.0,
        puff: 0.0,
        fold: 0.15,
        flap: 0.0,
        trail: 0.0,
        apart: 0.35,
        shot: 0.0,
        holds: 0.0,
        coils: 0.0,
        prey: Vec3::X,
        axis: Vec3::Z,
        round: 0.05,
        reach: 0.2,
        blows: 0.0,
        aims: 1.0,
        rows: 0.0,
        ripples: 0.13,
        limp: 0.0,
        down: Vec3::NEG_Y,
        cut: 1.0,
        part: 0,
        time: 0.0,
    };

    /// How it swims at such a speed, turning so much, by itself.
    pub fn swims(g: &Genes, able: &Able, speed: f32, curve: f32, phase: f32, time: f32) -> Self {
        let hard = (speed / able.burst).clamp(0.0, 1.0);
        let by_tail = (1.0 - g.way.flaps) * (1.0 - g.way.jets);
        Self {
            phase,
            sway: (0.030 + 0.070 * smooth(0.0, 0.5, hard)) * (0.15 + 0.85 * by_tail),
            curve,
            after: curve,
            // It breathes.
            jaw: 0.07 * (0.5 + 0.5 * (time * 2.1).sin()),
            puff: 0.0,
            fold: smooth(0.10, 0.75, hard) * (1.0 - 0.8 * g.way.flaps),
            flap: (mix(0.10, 0.62, g.way.flaps) + 0.22 * g.way.jets)
                * (1.0 - 0.5 * smooth(0.3, 0.9, hard)),
            trail: smooth(0.0, 0.8, hard),
            apart: 0.30 * (1.0 - smooth(0.0, 0.4, hard)) + 0.06,
            shot: 0.0,
            blows: g.way.jets * squeezed(phase) * (0.45 + 0.55 * smooth(0.0, 0.5, hard)),
            aims: 1.0,
            // Beside its strokes a squid has waves in its fins all the time.
            rows: mix(
                phase,
                time * (2.6 + 3.0 * hard) * g.long.powf(-0.35),
                g.way.jets.round(),
            ),
            ripples: mix(0.13, 0.95, g.way.jets),
            time,
            ..Self::REST
        }
    }

    /// How hard the cramps of one that is dying are, so many seconds after
    /// it began: they come in fits, each weaker than the last.
    pub fn cramps(t: f32, own: f32) -> f32 {
        let left = (1.0 - t / DIES).clamp(0.0, 1.0);
        left * smooth(-0.25, 0.75, (t * 3.4 + 6.0 * own + 1.2).sin())
    }

    /// One that is dying, or is dead: it cramps, gasps, and goes limp.
    pub fn dies(g: &Genes, t: f32, own: f32, time: f32) -> Self {
        let left = (1.0 - t / DIES).clamp(0.0, 1.0);
        let fit = Self::cramps(t, own);
        let side = if own < 0.5 { -1.0 } else { 1.0 };
        let gasps = (t * 2.7).sin().abs();
        Self {
            phase: 26.0 * t,
            sway: 0.006 + 0.10 * fit,
            curve: side * mix(0.38, 0.95, fit) * (0.3 + 0.7 * smooth(0.0, 1.0, t))
                + 0.05 * (time * 0.6).sin(),
            after: side
                * mix(0.38, 0.95, Self::cramps((t - 0.1).max(0.0), own))
                * (0.3 + 0.7 * smooth(0.0, 1.0, t)),
            jaw: mix(0.32, 0.35 + 0.55 * gasps, left),
            fold: mix(0.55, 0.05, fit),
            flap: 0.55 * fit,
            apart: 0.25 + 0.5 * fit,
            // A mantle flutters, and then stays slack.
            blows: g.way.jets * mix(0.35, 0.5 + 0.5 * (t * 9.0).sin(), left),
            rows: time * 9.0,
            limp: smooth(0.8, DIES, t),
            time: time * mix(0.25, 1.6, fit),
            ..Self::REST
        }
    }
}

/// The line along its back at one moment, seen from above: so many places
/// from its nose to the end of its tail fin, and which way each looks.
pub(super) struct Bent {
    at: [(Vec2, Vec2); NODES],
    step: f32,
}

const NODES: usize = 28;
/// Where along it its weight is, which stays where it is.
pub(super) const MIDDLE: f32 = 0.42;

impl Bent {
    pub fn of(g: &Genes, m: &Motion) -> Self {
        let whole = 1.0 + g.tail.long + 0.02;
        let step = whole / (NODES - 1) as f32;
        // How far aside a place swings, and the slope of that.
        let swing = |f: f32| {
            let much = mix(g.way.loose, 1.0, (f / 1.05).clamp(0.0, 1.3).powi(2));
            m.sway * much * (m.phase - TAU * g.way.waves * f).sin()
        };
        let way = |f: f32| {
            let slope = (swing(f + 0.01) - swing(f - 0.01)) / 0.02;
            let bends = mix(m.curve, m.after, smooth(MIDDLE - 0.1, 1.0, f));
            let turned = bends * (f - MIDDLE) * smooth(0.0, 0.5, f.max(0.25));
            let (s, c) = (slope.atan() + turned).sin_cos();
            Vec2::new(-c, s)
        };
        let mut at = [(Vec2::ZERO, Vec2::X); NODES];
        let start = (MIDDLE / step) as usize;
        let first = Vec2::new(0.0, swing(MIDDLE));
        let off = start as f32 * step - MIDDLE;
        at[start] = (first + way(MIDDLE) * off, way(start as f32 * step));
        for k in start + 1..NODES {
            let f = k as f32 * step;
            at[k] = (at[k - 1].0 + way(f - 0.5 * step) * step, way(f));
        }
        for k in (0..start).rev() {
            let f = k as f32 * step;
            at[k] = (at[k + 1].0 - way(f + 0.5 * step) * step, way(f));
        }
        Self { at, step }
    }

    /// Where a place is that lay straight: x forward from its middle.
    pub fn bend(&self, p: Vec3) -> Vec3 {
        let f = (MIDDLE - p.x) / self.step;
        let k = (f.max(0.0) as usize).min(NODES - 2);
        let t = f - k as f32;
        let (a, b) = (self.at[k], self.at[k + 1]);
        let (mid, along) = if f < 0.0 {
            (a.0 + a.1 * f * self.step, a.1)
        } else {
            (a.0.lerp(b.0, t), a.1.lerp(b.1, t.min(1.0)).normalize())
        };
        // Aside, seen from above.
        let aside = Vec2::new(along.y, -along.x);
        let q = mid + aside * p.z;
        Vec3::new(q.x, p.y, q.y)
    }
}
