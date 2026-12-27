//! How a cragwing holds on to rock: as a bat does, with both feet and the
//! thumbs of its wings, its belly against the stone and the skin spread out
//! over it. No part of it is a pose that was made beforehand. Each foot and
//! each thumb looks for a ledge near where the body wants it and hooks on
//! there; as the body goes on they let go one by one and reach for the next.
//! Where there is no ledge there is no hold, and without holds enough for
//! its weight, and for the wind on it, it cannot stay.
//!
//! People climb by the same rule, the other way up: they stand on ledges
//! with their feet and hang from them by their fingers. It goes as it does
//! with those who climb rocks, for legs are stronger than arms: a foot is set
//! high, the leg pushes the body up over it, and only then the hand of the
//! other side reaches; and in between nothing hurries. What has a looser back
//! and a tail bends from side to side with it, as a gecko does.

use super::brawn::Going;
use super::frame::{CHEST, Frame, HEAD, HIPS, Pose, Reach, Wing};
use super::smooth;
use super::ways::Place;
use super::yard::{Crag, Hold, Yard};
use glam::Vec3;
use std::f32::consts::PI;

/// Where feet and thumbs would like to be: ahead of the middle of the body,
/// and out to their own side.
const WANTS: [(f32, f32); 4] = [(-0.46, 0.19), (-0.46, 0.19), (0.36, 0.44), (0.36, 0.44)];
/// How much higher they are after each push, for every metre of their legs.
const PUSHES: f32 = 0.27;
/// How far from there each still reaches.
const REACH: f32 = 0.33;
/// Seconds to reach for the next hold.
const SWINGS: f32 = 0.24;
/// How far its middle is from the stone.
const NEAR: f32 = 0.235;

/// With what a body holds on to rock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Holds {
    /// The hooks of feet and of thumbs, on ledges.
    Thumbs,
    /// Fingers, and feet that stand on ledges.
    Hands,
    /// Pads, on rock that is smooth.
    #[default]
    Pads,
}

/// Where someone is in their way up or down a wall: which push it is, how far
/// into it they are, and where they will be after it.
#[derive(Clone, Copy, Debug)]
pub struct Stride {
    pub many: usize,
    pub into: f32,
    pub to: Place,
}

impl Stride {
    /// How many pushes it takes for so far.
    pub fn pushes(going: &Going, far: f32) -> usize {
        ((far / (PUSHES * going.leg)).round() as usize).max(1)
    }

    /// Of so many pushes, how much is behind it when so much of its time is:
    /// the body waits for the foot, and rests while the hand reaches.
    pub fn risen(many: usize, share: f32) -> f32 {
        let at = share.clamp(0.0, 1.0) * many as f32;
        (at.floor() + smooth(0.20, 0.72, at.fract())) / many as f32
    }
}

/// When in a push the foot goes, and when the hand.
const STEPS: f32 = 0.02;
const REACHES: f32 = 0.60;

#[derive(Clone, Copy, Debug)]
struct Grip {
    from: Vec3,
    to: Vec3,
    /// How far the ledge stands out; nothing where it only leans on stone.
    deep: f32,
    began: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Cling {
    grips: [Option<Grip>; 4],
    side: Option<(usize, usize)>,
    /// Which foot and which hand went last, by the count of pushes.
    gone: [usize; 2],
}

/// The crag and the side of it that a place is on.
fn side_of(yard: &Yard, place: &Place) -> Option<(usize, usize)> {
    if !place.on_wall() {
        return None;
    }
    let out = place.up();
    let far = |c: &Crag| c.at.distance_squared(place.ground());
    let crag = (0..yard.crags.len())
        .min_by(|a, b| far(&yard.crags[*a]).total_cmp(&far(&yard.crags[*b])))?;
    let side = (0..Crag::SIDES)
        .max_by(|a, b| Crag::side(*a).dot(out).total_cmp(&Crag::side(*b).dot(out)))?;
    Some((crag, side))
}

fn wants(going: &Going, place: &Place, k: usize) -> Vec3 {
    let (ahead, aside) = if going.holds == Holds::Hands {
        going.spread[k / 2]
    } else {
        WANTS[k]
    };
    let s = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    place.at + place.turn * Vec3::new(ahead, 0.0, aside * s)
}

/// What a hold bears, in newtons: the more of the claw is on it the more,
/// up to what the limb itself does.
fn bears(hold: &Hold, going: &Going, k: usize) -> f32 {
    if going.holds == Holds::Hands {
        // Two joints of a finger, or the ball of a foot, are enough.
        let limb = if k < 2 { going.foot } else { going.grasps };
        return limb * (hold.deep / 0.04).min(1.0);
    }
    (hold.deep * 5000.0).min(going.grasps)
}

/// How well it could hold on there: what its holds bear against what it has
/// to carry. From 1 on it can stay.
pub fn grip(going: &Going, yard: &Yard, place: &Place, now: f32) -> f32 {
    let Some((crag, side)) = side_of(yard, place) else {
        return 0.0;
    };
    if going.holds == Holds::Pads {
        // On pads it needs no ledge.
        let blows = yard.air(place.at, now).length();
        return PADS / (going.weight * 1.15 + 0.6 * blows * blows * 0.35);
    }
    let holds: [Option<Hold>; 4] =
        std::array::from_fn(|k| yard.crags[crag].hold(side, wants(going, place, k), REACH));
    // One above its middle at the least, or it tips out backwards.
    let above = holds.iter().flatten().any(|h| h.at.y > place.at.y + 0.12);
    if holds.iter().flatten().count() < 3 || !above {
        return 0.0;
    }
    let blows = yard.air(place.at, now).length();
    // The wind takes hold of its wings, half spread as they are.
    let needs = going.weight * 1.15 + 0.6 * blows * blows * (0.55 * going.wing).max(0.35);
    let bears = |(k, h): (usize, &Option<Hold>)| h.as_ref().map(|h| bears(h, going, k));
    holds.iter().enumerate().filter_map(bears).sum::<f32>() / needs
}

/// What the pads of a foot hold on a rock that is as smooth as if it were
/// cut, all four together, in newtons.
const PADS: f32 = 3600.0;

/// Whether a place is on the side of a crag that another is on, and not near
/// its edge or its foot.
pub fn pads_hold(yard: &Yard, on: &Place, to: Vec3) -> bool {
    let Some((crag, side)) = side_of(yard, on) else {
        return false;
    };
    let crag = &yard.crags[crag];
    let along = (to - crag.on(side, 0.0, 0.0)).dot(Crag::along(side));
    along.abs() < crag.wide() - 0.10 && (0.5..crag.high - 0.25).contains(&to.y)
}

impl Cling {
    /// Whether anything of it has hold of anything.
    pub fn holds(&self) -> usize {
        self.grips.iter().flatten().filter(|g| g.deep > 0.0).count()
    }

    /// Where each foot and thumb is now, and how far the ledge under it
    /// stands out.
    pub fn at(&self, now: f32) -> [Option<(Vec3, f32)>; 4] {
        self.grips.map(|g| g.map(|g| (g.now(now), g.deep)))
    }

    /// Lets go of what is out of reach and takes hold of what is near.
    /// `stride` is told of those who climb by hand, while they do.
    pub fn live(
        &mut self,
        going: &Going,
        yard: &Yard,
        place: &Place,
        now: f32,
        stride: Option<Stride>,
    ) {
        let Some((crag, side)) = side_of(yard, place) else {
            *self = Self::default();
            return;
        };
        if self.side != Some((crag, side)) {
            *self = Self {
                side: Some((crag, side)),
                ..Self::default()
            };
        }
        if let Some(stride) = stride {
            self.strides(going, &yard.crags[crag], side, &stride, now);
        } else {
            self.gone = [usize::MAX; 2];
        }
        let mut free = !self.grips.iter().flatten().any(|g| now - g.began < SWINGS);
        // The one that is furthest from where it would be goes first.
        let off =
            |g: &Option<Grip>, k: usize| g.map_or(9.0, |g| g.to.distance(wants(going, place, k)));
        let mut order = [0, 1, 2, 3];
        order.sort_by(|a, b| off(&self.grips[*b], *b).total_cmp(&off(&self.grips[*a], *a)));
        for k in order {
            let far = off(&self.grips[k], k);
            let leans = self.grips[k].is_some_and(|g| g.deep <= 0.0);
            // It holds on to a good hold for as long as it can; and whoever
            // climbs has let go of it in time.
            let long = if stride.is_some() { 1.9 } else { 1.05 };
            if far < if leans { 0.10 } else { REACH * long } || (!free && far < REACH * 1.6) {
                continue;
            }
            let want = wants(going, place, k);
            // It reaches ahead of itself, so that the hold lasts a while.
            let last = self.grips[k].map_or(want, |g| g.to);
            let on = want + (want - last).clamp_length_max(0.12);
            let crag = &yard.crags[crag];
            let hold = crag
                .hold(side, on, REACH * 0.92)
                .or_else(|| crag.hold(side, want, REACH));
            let next = Grip {
                from: self.grips[k].map_or(want, |g| g.now(now)),
                to: hold.map_or(want + Crag::side(side) * 0.02, |h| h.at),
                deep: hold.map_or(0.0, |h| h.deep),
                began: if self.grips[k].is_some() {
                    now
                } else {
                    now - SWINGS
                },
            };
            self.grips[k] = Some(next);
            free = false;
        }
    }

    /// A foot, and later the other side's hand, to where they are wanted when
    /// this push is done; or left where it is, if there is nothing better.
    fn strides(&mut self, going: &Going, crag: &Crag, side: usize, stride: &Stride, now: f32) {
        let foot = stride.many % 2;
        for (n, (limb, when)) in [(foot, STEPS), (3 - foot, REACHES)].into_iter().enumerate() {
            if stride.into < when || self.gone[n] == stride.many {
                continue;
            }
            self.gone[n] = stride.many;
            let want = wants(going, &stride.to, limb);
            let Some(hold) = crag.hold(side, want, REACH) else {
                continue;
            };
            let was = self.grips[limb];
            if was.is_some_and(|g| g.to.distance(hold.at) < 0.06) {
                continue;
            }
            self.grips[limb] = Some(Grip {
                from: was.map_or(want, |g| g.now(now)),
                to: hold.at,
                deep: hold.deep,
                began: now,
            });
        }
    }

    /// The pose that goes with it: `act` says what head, neck and lids do,
    /// and the rest is where the holds are.
    pub fn pose(&self, frame: &Frame, going: &Going, act: &Pose, place: &Place, now: f32) -> Pose {
        let off = self.hangs(going, place, now);
        if going.holds == Holds::Hands {
            return self.climbs(frame, act, place, now);
        }
        let mut p = *act;
        let into = place.turn.inverse();
        let up = into * Vec3::Y;
        let swing = act.bend[0];
        p.at = Vec3::new(off.x, NEAR - frame.from[0].y, off.z);
        p.bend = [
            0.15,
            0.04,
            0.14,
            0.12,
            act.bend[4] - 0.16,
            act.bend[5] - 0.30,
        ];
        if act.shut > 0.9 {
            p.bend[4] = -0.10;
            p.bend[5] = -0.16;
        } else if swing > 0.12 {
            // The blow comes from the neck, for the hips are at the stone.
            p.bend[4] += 0.30 * smooth(0.0, 0.30, swing);
            p.bend[5] += 0.10 * smooth(0.0, 0.30, swing);
        }
        // The body turns a little towards the side that hangs lower.
        p.turn[0] = act.turn[0] - 0.5 * self.slant(place, now);
        p.turn[2] = act.turn[2] + 0.5 * self.slant(place, now);
        p.lean = [0.0, 0.0, 0.0, 0.0, act.lean[4], act.lean[5]];
        for k in 0..4 {
            let s = if k % 2 == 0 { -1.0 } else { 1.0 };
            let Some(g) = &self.grips[k] else { continue };
            let on = into * (g.now(now) - place.at);
            if k < 2 {
                let toes = up.z.atan2(up.x);
                let limb = &mut p.limbs[k];
                limb.held = 0.0;
                limb.ball = on + Vec3::Y * 0.02 - frame.even(k);
                // The toes go up over the edge, and hook in behind it.
                limb.yaw = toes - 0.25 * s * up.x.signum();
                limb.heel = 0.35;
                limb.toes = if g.deep > 0.0 { -0.55 } else { 0.05 };
                limb.out = 0.9;
            } else {
                // The long finger lies back along the stone beside it.
                let v = Vec3::new;
                let lift = 0.04 + 0.05 * smooth(0.0, 0.12, on.y);
                p.wings[k - 2] = Some(Wing {
                    ways: [
                        v(0.0, 0.4, 0.9),
                        v(0.7, -0.5, 0.4),
                        v(-0.72, lift, 0.66).normalize(),
                        v(-0.97, 0.02, -0.08).normalize(),
                    ],
                    face: v(0.0, 1.0, 0.12).normalize(),
                    grasp: (on + Vec3::Y * 0.045, 1.0),
                });
            }
        }
        p
    }

    /// How far its middle, which hangs from what holds it, is from where it
    /// would be.
    fn hangs(&self, going: &Going, place: &Place, now: f32) -> Vec3 {
        let into = place.turn.inverse();
        let (mut off, mut many) = (Vec3::ZERO, 0.0);
        for (k, g) in self.grips.iter().enumerate() {
            if let Some(g) = g {
                off += into * (g.now(now) - wants(going, place, k));
                many += 1.0;
            }
        }
        if many > 0.0 { off / many * 0.45 } else { off }
    }

    /// Someone who climbs: the back along the stone, whichever way it goes at
    /// rest, the face up, the toes on ledges and the fingers over them.
    fn climbs(&self, frame: &Frame, act: &Pose, place: &Place, now: f32) -> Pose {
        let into = place.turn.inverse();
        let rest = |a: Vec3, b: Vec3| (b - a).y.atan2((b - a).x);
        let back = rest(frame.from[HIPS], frame.from[CHEST]);
        let head = rest(frame.from[HEAD], frame.to[HEAD]) - back;
        let leg = frame.brawn.legs[0];
        // Where each of the four is, how much hangs on it just now, and how
        // far out on its way it is.
        let at: [Vec3; 4] = std::array::from_fn(|k| {
            let there = self.grips[k].map_or(place.at, |g| g.now(now));
            into * (there - place.at)
        });
        let swings: [f32; 4] = std::array::from_fn(|k| {
            let t = self.grips[k].map_or(1.0, |g| (now - g.began) / SWINGS);
            if t < 1.0 { 4.0 * t * (1.0 - t) } else { 0.0 }
        });
        let bears = |k: usize| 1.05 - swings[k];
        // What ends in a tail has a looser back.
        let loose = frame.tailed;
        // The weight goes over the foot that stands, and most over the one
        // that is set high, for that is the one that pushes.
        let over = |a: usize, b: usize, by: f32| {
            let (p, q) = (bears(a), bears(b));
            let high = ((at[b].x - at[a].x) * by).clamp(-0.45, 0.45);
            let (p, q) = (p * (0.5 - high), q * (0.5 + high));
            (at[a].z * p + at[b].z * q) / (p + q).max(0.05)
        };
        let hips = if loose { 0.25 } else { 0.50 } * over(0, 1, 1.2);
        let chest = 0.45 * over(2, 3, 0.4);
        // No lower than its legs reach, and no higher than its arms do.
        let low = (0..2).map(|k| -at[k].x - 0.93 * leg).fold(0.0, f32::max);
        let arm = frame.from[CHEST].distance(frame.from[HIPS]) + 0.62 * leg;
        let high = (2..4).map(|k| at[k].x - arm).fold(0.0, f32::max);
        // A stiff back turns one hip in to the stone; a loose one bends from
        // side to side.
        let (bends, turns) = if loose { (0.95, 0.10) } else { (0.40, 0.34) };
        let tilt = |a: usize, b: usize| ((at[b].x - at[a].x) / leg).clamp(-0.6, 0.6) * bends;
        let (below, above) = (tilt(0, 1), tilt(2, 3));
        // The hip on the side of the hand that is out goes in.
        let aside = turns * (swings[3] - swings[2]);
        // One that stands is measured from the side.
        let belly = frame.girth[0].max(frame.girth[1]).min(0.9 * frame.aside);
        let mut p = Pose {
            at: Vec3::new(
                0.6 * high - low - frame.from[HIPS].x,
                belly + if loose { 0.05 } else { 0.08 } - frame.from[HIPS].y,
                hips,
            ),
            jaw: act.jaw,
            shut: act.shut,
            ears: act.ears,
            twist: aside,
            tail_level: 1.0,
            // The tail goes the other way, against the stone.
            tail_turn: std::array::from_fn(|k| {
                0.10 * act.tail_turn[k] + if loose { 0.16 * below } else { 0.0 }
            }),
            ..Pose::default()
        };
        p.bend[0] = back;
        // Between moves it hangs back a little from arms that are long.
        let hangs = 0.07 * (1.0 - swings[2].max(swings[3]));
        p.bend[1] = -hangs;
        p.bend[2] = -hangs;
        // The face is lifted off the stone as far as the neck lets it.
        let lifts = (0.18 + 2.0 * hangs - head).clamp(0.0, 1.5) / 3.0;
        for k in 3..6 {
            p.bend[k] = -lifts;
        }
        let long = frame.from[CHEST].distance(frame.from[HIPS]);
        p.turn[0] = -below + (0.5 * (chest - hips) / long).clamp(-0.25, 0.25);
        for k in 1..4 {
            p.lean[k] = (below - above) / 3.0;
            p.turn[k] = 0.25 * aside;
        }
        // And it looks where the hand goes.
        let looks = 0.35 * (swings[3] - swings[2]);
        p.turn[4] = act.turn[4] + looks;
        p.turn[5] = act.turn[5] + looks;
        p.lean[4] = -0.4 * (below - above);
        let trunk = frame.stand(&p);
        for k in 0..4 {
            if self.grips[k].is_none() {
                continue;
            }
            // Where that is to a body that hangs so.
            let bone = if k < 2 { HIPS } else { CHEST };
            let (on, root) = (trunk[bone], frame.from[bone]);
            let ball = at[k] + Vec3::Y * (0.03 + 0.07 * swings[k]);
            // The higher a foot stands the further out its knee goes.
            let knee = 0.8 + 1.6 * smooth(-0.80 * leg, -0.35 * leg, at[k].x);
            let elbow = if loose { 1.3 } else { 0.6 };
            p.limbs[k] = Reach {
                // Toes a little out, as the hips are open.
                yaw: if k < 2 { [-0.5, 0.5][k] } else { 0.0 },
                ball: root + on.turn.inverse() * (ball - on.at) - frame.even(k),
                held: 1.0,
                out: if k < 2 { knee } else { elbow },
                // Hands hang down at rest, and here they are turned up.
                heel: if k < 2 { 0.12 } else { PI },
                toes: if k < 2 { 0.0 } else { -PI },
            };
        }
        p
    }

    /// How much further ahead the thumb at positive z is than the other.
    fn slant(&self, place: &Place, now: f32) -> f32 {
        let into = place.turn.inverse();
        let x = |k: usize| self.grips[k].map_or(0.0, |g| (into * (g.now(now) - place.at)).x);
        ((x(3) - x(2)) * 0.6).clamp(-0.28, 0.28)
    }
}

impl Grip {
    fn now(&self, now: f32) -> Vec3 {
        let t = smooth(0.0, SWINGS, now - self.began);
        let out = 4.0 * t * (1.0 - t) * 0.07;
        let across = (self.to - self.from).normalize_or_zero();
        // Off the stone and back to it: away from the middle of both.
        let up = across.cross(Vec3::Y).cross(across).normalize_or_zero();
        self.from.lerp(self.to, t) + up * out * 0.3
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gravity::Pull;
    use glam::Vec2;

    /// On a sheer side it cannot stay; where there are ledges it can, until
    /// the wind is too much, and that is sooner on the shallow ones.
    #[test]
    fn it_needs_ledges_and_the_wind_takes_it_off() {
        let frame = super::super::acts::Kind::Cragwing.made(true).frame;
        let going = frame.expect("bones").brawn.going(Pull::EARTH.get() as f32);
        let (mut held, mut blown, mut tried) = (0, 0, 0);
        for seed in 0..12 {
            let mut yard = Yard {
                crags: vec![Crag::new(Vec2::ZERO, 1.7, 6.0, seed)],
                reach: 12.0,
                pull: Pull::EARTH,
                wind: Vec2::ZERO,
                land: None,
            };
            for side in 0..Crag::SIDES {
                let bare = !yard.crags[0].ledges.iter().any(|l| l.side == side);
                for n in 0..20 {
                    let at = yard.crags[0].on(side, 0.0, 1.6 + 0.16 * n as f32);
                    let place = Place {
                        at,
                        turn: Place::facing(Vec3::NEG_Y, Crag::side(side)),
                    };
                    yard.wind = Vec2::ZERO;
                    let still = grip(&going, &yard, &place, 0.0);
                    if bare {
                        assert!(still < 1.0, "it holds on to nothing");
                        continue;
                    }
                    tried += 1;
                    if still >= 1.0 {
                        held += 1;
                        // Straight at it, and hard.
                        let out = Crag::side(side);
                        yard.wind = -Vec2::new(out.x, out.z) * 25.0;
                        let windy = grip(&going, &yard, &place, 0.0);
                        assert!(windy < still);
                        blown += usize::from(windy < 1.0);
                    }
                }
            }
        }
        println!(
            "of {tried} places with ledges {held} hold it, and {blown} of those not in a storm"
        );
        assert!(held > tried / 3 && blown > held / 10);
    }
}
