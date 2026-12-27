//! What any body can do. No movement here is told for one beast: each reads
//! how long the legs are, how thick the belly is, where the snout ends and
//! which feet stand on the ground, and does with that what such a body does.
//! So a horse, a toad and a person walk by the same words, and each lies
//! down until it is its own body that meets the ground.
//!
//! What is a beast's own is in [`Manner`], and in the few acts at the end.

use super::super::brawn::{Gait, Going, Style};
use super::super::cling::Holds;
use super::super::frame::{Frame, HEAD, JAW, LIMB, NECK, Pose, Reach, TAIL, TAILS};
use super::super::smooth;
use super::{Act, Drive, Kind, between, swayed, tread, wave};
use glam::Vec3;
use std::array::from_fn;
use std::f32::consts::{PI, TAU};

/// How it lies when it sleeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lies {
    /// On its belly, legs folded under it, its head on the ground.
    Belly,
    /// The same, and the head laid round against its own flank.
    Round,
    /// On its side, knees drawn up.
    Side,
    /// Let down on its legs, the head tucked in behind.
    Perched,
    /// Rolled up.
    Shut,
}

/// What of a movement is its own.
#[derive(Clone, Copy, Debug)]
pub(super) struct Manner {
    /// How far its back folds and stretches when it runs.
    supple: f32,
    /// How far it rolls from side to side, and nods.
    rolls: f32,
    nods: f32,
    /// How far it leans forward on two legs.
    stoops: f32,
    /// How its arms swing, if they are free.
    swings: f32,
    /// Its tail: how high it carries it, and how much that sways.
    tail: (f32, f32),
    pub(super) lies: Lies,
    /// When each foot comes down as it runs.
    falls: [f32; 4],
}

const STEPS: [f32; 4] = [0.0, 0.5, 0.22, 0.72];
/// Three beats, as a horse goes; both hands and then both feet, as an ape;
/// and two by two across, as what lies low.
const CANTER: [f32; 4] = [0.0, 0.14, 0.42, 0.56];
const HANDS: [f32; 4] = [0.0, 0.03, 0.50, 0.56];
const ACROSS: [f32; 4] = [0.0, 0.5, 0.5, 0.0];

impl Kind {
    pub(super) fn manner(self) -> Manner {
        let quiet = Manner {
            supple: 0.3,
            rolls: 0.5,
            nods: 0.5,
            stoops: 0.0,
            swings: 0.0,
            tail: (0.0, 0.10),
            lies: Lies::Belly,
            falls: CANTER,
        };
        match self {
            Kind::CliffSquatter => Manner {
                supple: 0.15,
                rolls: 1.3,
                nods: 0.1,
                falls: ACROSS,
                ..quiet
            },
            Kind::Rollback => Manner {
                supple: 0.0,
                rolls: 0.4,
                nods: 0.2,
                tail: (0.0, 0.0),
                lies: Lies::Shut,
                falls: ACROSS,
                ..quiet
            },
            Kind::BogHorse => Manner {
                supple: 0.35,
                rolls: 0.4,
                nods: 1.0,
                tail: (0.06, 0.12),
                lies: Lies::Round,
                ..quiet
            },
            Kind::Silverleap => Manner {
                supple: 0.8,
                rolls: 0.9,
                nods: 0.4,
                tail: (0.10, 0.12),
                falls: HANDS,
                ..quiet
            },
            Kind::Condor => Manner {
                rolls: 1.2,
                nods: 1.2,
                stoops: 0.10,
                tail: (0.10, 0.0),
                lies: Lies::Perched,
                ..quiet
            },
            Kind::LizardMan | Kind::LizardWoman => Manner {
                rolls: 0.6,
                nods: 0.5,
                stoops: 0.06,
                swings: 0.7,
                tail: (0.05, 0.09),
                lies: Lies::Side,
                ..quiet
            },
            Kind::Man | Kind::Woman => Manner {
                rolls: 0.35,
                nods: 0.12,
                stoops: 0.02,
                swings: 1.0,
                lies: Lies::Side,
                ..quiet
            },
            _ => quiet,
        }
    }
}

pub(super) fn time(kind: Kind, going: &Going, act: Act) -> (f32, f32) {
    match act {
        Act::Walk => (going.stroll.round, 0.0),
        Act::Run => (going.flee.round, 0.0),
        Act::Climb if going.holds == Holds::Hands => (6.0, 0.0),
        Act::Climb => (going.creep.round, 0.0),
        Act::Feed => (0.9 + 5.0, 0.9),
        Act::Doze => (1.6 + 5.6, 1.6),
        Act::Sleep => (3.2 + 5.4, 3.2),
        Act::Sit => (1.8 + 6.0, 1.8),
        Act::Show if kind == Kind::Silverleap => (0.7 + 2.4, 0.7),
        Act::Show => (0.6 + 2.8, 0.6),
        Act::Snap => (1.4, 0.0),
        Act::Kick => (1.7, 0.0),
        Act::Curl => (0.8 + 4.0, 0.8),
        Act::Bowl => (TAU * BALL / going.flee.speed().max(1.5), 0.0),
        _ => (6.0, 0.0),
    }
}

pub(super) fn gone(going: &Going, act: Act, t: f32) -> f32 {
    match act {
        Act::Walk => going.stroll.speed() * t,
        Act::Run => going.flee.speed() * t,
        // Hand over hand, the slower the harder it is.
        Act::Climb if going.holds == Holds::Hands => 0.25 / going.climbs * t,
        Act::Climb => going.creep.speed() * t,
        Act::Bowl => going.flee.speed().max(1.5) * t,
        _ => 0.0,
    }
}

pub(super) fn pose(kind: Kind, frame: &Frame, going: &Going, act: Act, t: f32, d: Drive) -> Pose {
    let m = kind.manner();
    match act {
        Act::Walk => go(frame, &m, &going.stroll, t, d),
        Act::Run => go(frame, &m, &going.flee, t, d),
        Act::Climb if going.holds != Holds::Hands => go(frame, &m, &going.creep, t, d),
        Act::Feed => feed(frame, &m, t),
        Act::Sleep => sleep(frame, &m, t),
        Act::Sit => sit(frame, t),
        Act::Show => show(kind, frame, &m, t),
        Act::Snap => snap(frame, &m, t),
        Act::Kick => kick(frame, &m, t),
        Act::Curl => curled(frame, smooth(0.0, 0.8, t), 0.0),
        Act::Bowl => {
            let speed = going.flee.speed().max(1.5);
            curled(frame, 1.0, speed * t / BALL)
        }
        _ => stand(frame, &m, t),
    }
}

fn leg(frame: &Frame) -> f32 {
    frame.brawn.legs[0]
}

/// As it stands: free arms go with the breast, and hang.
fn even(frame: &Frame, m: &Manner) -> Pose {
    let mut p = Pose::default();
    if frame.brawn.on_two() {
        for limb in &mut p.limbs[2..] {
            limb.held = 1.0;
        }
        p.bend[0] = m.stoops;
        p.bend[4] = -0.6 * m.stoops;
        p.bend[5] = -0.4 * m.stoops;
        p.tail_level = 0.7;
    }
    p.tail_lift[0] = m.tail.0;
    p
}

fn stand(frame: &Frame, m: &Manner, t: f32) -> Pose {
    let mut p = even(frame, m);
    let breath = wave(t / 3.0);
    let look = 0.26 * wave(t / 6.0) + 0.10 * wave(t / 2.0);
    p.at.y = 0.004 * leg(frame) * breath;
    p.bend[1] -= 0.010 * breath;
    p.bend[3] += 0.010 * breath;
    p.turn[4] = 0.5 * look;
    p.turn[5] = 0.6 * look;
    p.ears = [
        (0.0, 0.5 * between(1.2, 1.9, 0.12, t)),
        (0.0, 0.5 * between(3.7, 4.3, 0.12, t)),
    ];
    p.tail_turn = swayed(0.7 * m.tail.1, t / 3.0, 0.12);
    p
}

fn go(frame: &Frame, m: &Manner, gait: &Gait, t: f32, drive: Drive) -> Pose {
    match (frame.brawn.on_two(), gait.style) {
        (false, Style::Steps) => amble(frame, m, gait, t, drive),
        (false, _) => gallop(frame, m, gait, t, drive),
        (true, Style::Bounds) => {
            let at = t / gait.round;
            let mut p = even(frame, m);
            p.bend[0] += 0.12 + 0.05 * wave(at);
            p.bend[4] -= 0.08 + 0.04 * wave(at);
            for limb in &mut p.limbs[2..] {
                limb.ball += Vec3::new(0.10, 0.05 * wave(at), 0.0) * m.swings;
            }
            gait.hopped(frame, at.fract(), drive, p)
        }
        (true, _) => stride(frame, m, gait, t, drive),
    }
}

/// How much room its knees have under its hips, in metres.
fn room(frame: &Frame) -> f32 {
    (frame.from[LIMB].y - frame.from[LIMB + 1].y).max(0.0)
}

/// Hind feet lifted no higher than the knees over them have room.
fn within(frame: &Frame, mut limbs: [Reach; 4]) -> [Reach; 4] {
    let much = (room(frame) / (0.35 * leg(frame))).clamp(0.3, 1.0);
    for limb in &mut limbs[..2] {
        limb.ball.y *= much;
    }
    limbs
}

/// How far it has to come down so that legs which are nearly straight as it
/// stands reach the ground at both ends of a pace.
fn stoops(frame: &Frame, gait: &Gait) -> f32 {
    let limbs = if frame.brawn.on_two() { 0..2 } else { 0..4 };
    let low = limbs.map(|k| {
        let first = LIMB + 4 * k;
        let (hip, hock) = (frame.from[first], frame.from[first + 2]);
        let whole = 0.99 * (frame.long(first) + frame.long(first + 1));
        let off = (hip.x - hock.x).abs() + 0.5 * gait.pace;
        (hip.y - hock.y) - (whole * whole - off * off).max(0.0).sqrt()
    });
    // As far as its knees have room under its hips.
    let most = 0.5 * room(frame);
    low.fold(0.0, f32::max).min(most).min(0.16 * leg(frame))
}

/// One foot after another, over stiff legs.
fn amble(frame: &Frame, m: &Manner, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let (at, leg) = (t / gait.round, leg(frame));
    let mut p = even(frame, m);
    p.limbs = within(frame, gait.limbs(frame, STEPS, at, drive));
    let roll = wave(at - 0.07) * m.rolls;
    p.at = Vec3::new(
        0.0,
        -0.022 * leg * wave(2.0 * at + 0.1) - stoops(frame, gait),
        -0.045 * leg * roll,
    );
    p.lean = [-0.07 * roll, 0.02 * roll, 0.05 * roll, 0.0, 0.0, 0.0];
    let swing = wave(at + 0.20) * m.rolls;
    let steer = 0.13 * drive.turn;
    p.turn = [
        0.08 * swing,
        -0.05 * swing + steer,
        -0.06 * swing + steer,
        0.03 * swing + steer,
        steer,
        0.0,
    ];
    let nod = wave(2.0 * at + 0.05) * m.nods;
    p.bend[3] += 0.015 * nod;
    p.bend[4] += 0.03 - 0.045 * nod;
    p.bend[5] += 0.030 * nod;
    p.tail_turn = swayed(m.tail.1, at - 0.1, 0.12);
    p
}

/// In bounds, the back folding and stretching as far as it can.
fn gallop(frame: &Frame, m: &Manner, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let (at, leg) = (t / gait.round, leg(frame));
    let mut p = even(frame, m);
    // It leads with the feet on the side it turns to, or it would fall over
    // them. That side it keeps when it goes straight again: 0 has a sign.
    let [a, b, c, d] = m.falls;
    let falls = if drive.turn.is_sign_negative() {
        [b, a, d, c]
    } else {
        m.falls
    };
    p.limbs = within(frame, gait.limbs(frame, falls, at, drive));
    let fold = wave(at + 0.20) * m.supple;
    let thrown = 0.030 * leg + 0.5 * gait.rises;
    p.at.y = thrown + 0.02 * leg + thrown * wave(at - 0.42) - stoops(frame, gait);
    p.bend = [
        -0.16 * fold,
        0.20 * fold,
        0.16 * fold,
        -0.04 * fold,
        -0.04 - 0.14 * fold - 0.05 * m.nods * wave(at),
        -0.04 * fold + 0.03 * m.nods * wave(at),
    ];
    let steer = 0.12 * drive.turn;
    p.turn = [0.0, steer, steer, steer, steer, 0.0];
    let over = gait.lies_over(drive.turn);
    // The higher it stands, the more it has to lie over.
    let lies = 0.40 * (leg / 0.6).clamp(1.0, 2.4);
    p.lean[0] = lies * over;
    p.lean[4] = -0.6 * lies * over;
    p.at.z += 0.6 * lies * leg * over;
    p.ears = [(0.7, 0.0); 2];
    p.tail_lift = from_fn(|k| if k < 2 { m.tail.0 + 0.16 } else { -0.02 });
    p.tail_turn = swayed(0.3 * m.tail.1, at, 0.1);
    p
}

/// On two legs, by turns: a walk, or a run if both are off the ground in
/// between.
fn stride(frame: &Frame, m: &Manner, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let (at, leg) = (t / gait.round, leg(frame));
    let runs = gait.style == Style::Runs;
    let mut p = even(frame, m);
    // A foot drawn up under it as it passes, the more the faster it goes.
    for k in 0..2 {
        let foot = tread(at + 0.5 * k as f32, gait.bears);
        let lift = if runs {
            0.16 * leg + 0.5 * gait.rises
        } else {
            0.09 * leg
        };
        p.limbs[k] = foot.reach(frame, k, gait.pace, lift, drive);
        p.limbs[k].heel *= if runs { 0.9 } else { 1.0 - 0.5 * foot.high };
    }
    let over = wave(at + 0.5 * gait.bears - 0.25);
    // Over a stiff leg it is highest in the middle of a step; on springs it
    // is lowest there, and thrown from one foot to the other.
    let up = if runs {
        let half = (at * 2.0).fract() * 0.5;
        let air = 0.5 - gait.bears;
        if half < gait.bears || air < 0.01 {
            let deep = if air < 0.01 {
                0.02 * leg
            } else {
                4.0 * gait.rises * gait.bears / (PI * air)
            };
            -deep.min(0.10 * leg) * (half / gait.bears * PI).sin()
        } else {
            let u = (half - gait.bears) / air;
            4.0 * gait.rises * u * (1.0 - u)
        }
    } else {
        0.018 * leg * wave(2.0 * at + gait.bears - 0.25)
    };
    p.at = Vec3::new(0.0, up - 0.022 * leg, 0.035 * leg * over * m.rolls);
    let lie = gait.lies_over(drive.turn);
    p.lean = [
        0.05 * over * m.rolls + 0.6 * lie,
        -0.02 * over * m.rolls,
        -0.02 * over * m.rolls,
        0.0,
        -0.3 * lie,
        0.0,
    ];
    let swing = wave(at + 0.25);
    let steer = 0.08 * drive.turn;
    // Hips go with the foot that is ahead, and shoulders against them.
    p.turn = [
        -0.10 * swing * m.rolls,
        0.05 * swing * m.rolls + steer,
        0.07 * swing * m.rolls + steer,
        0.05 * swing * m.swings + steer,
        -0.05 * swing * m.swings + steer,
        steer,
    ];
    if runs {
        p.bend[0] += 0.10;
        p.bend[4] -= 0.05;
    }
    let nod = wave(2.0 * at + 0.1) * m.nods;
    p.bend[4] += 0.04 * nod;
    p.bend[5] -= 0.04 * nod;
    for k in 0..2 {
        let s = if k == 0 { -1.0 } else { 1.0 };
        let go = s * swing * m.swings;
        let much = if runs { 0.30 } else { 0.20 } * leg;
        let raised = if runs { 0.30 * leg * m.swings } else { 0.0 };
        p.limbs[2 + k].ball += Vec3::new(
            much * go + 0.5 * raised,
            raised + 0.25 * much * go.max(0.0),
            0.0,
        );
    }
    p.tail_lift[0] += if runs { 0.14 } else { 0.06 };
    p.tail_turn = swayed(m.tail.1, at + 0.25, 0.10).map(|k| k + 0.05 * drive.turn);
    p
}

/// How high over the ground its snout ends.
fn snout(frame: &Frame, p: &Pose) -> f32 {
    frame.lowest(&frame.stand(p), |k| k == HEAD || k == JAW)
}

/// Bends its back, neck first and then all of it, until the snout is so high
/// over the ground; and how far that was, from 0 to 1.
fn bowed(frame: &Frame, from: &Pose, high: f32) -> (Pose, f32) {
    let two = frame.brawn.on_two();
    let rest = frame.to[HEAD] - frame.from[HEAD];
    let held = (-rest.y).atan2(rest.x);
    let bent = |much: f32| {
        let mut p = *from;
        let neck = much.min(0.6) / 0.6;
        let back = ((much - 0.35) / 0.65).max(0.0);
        p.bend[4] += 0.85 * neck;
        p.bend[3] += 0.35 * neck;
        p.bend[0] += if two { 1.0 } else { 0.28 } * back;
        p.bend[1] += 0.20 * back;
        p.bend[2] += 0.15 * back;
        // Its snout points at the ground, and not back under it.
        let down = held + p.bend[..5].iter().sum::<f32>();
        p.bend[5] += (1.15 - down).clamp(-0.95, 0.45) * neck;
        if !two {
            // It gives in its forelegs, if the neck is too short.
            p.at.y -= 0.12 * leg(frame) * back;
        }
        p
    };
    let (mut a, mut b) = (0.0f32, 1.0f32);
    for _ in 0..9 {
        let mid = 0.5 * (a + b);
        if snout(frame, &bent(mid)) > high {
            a = mid;
        } else {
            b = mid;
        }
    }
    (bent(a), a)
}

/// Its snout on the ground, seeking, and now and then it looks up.
fn feed(frame: &Frame, m: &Manner, t: f32) -> Pose {
    let up = even(frame, m);
    let into = smooth(0.0, 0.9, t);
    let (down, _) = bowed(frame, &up, 0.05);
    let u = (t - 0.9).max(0.0) / 5.0;
    let looks = 0.55 * between(0.62, 0.80, 0.07, u);
    let mut p = up.to(&down, into * (1.0 - looks));
    let seek = into * (1.0 - looks);
    p.turn[4] += 0.16 * seek * wave(2.0 * u);
    p.turn[5] += 0.10 * seek * wave(3.0 * u);
    // It tears at it, and chews.
    p.jaw = 0.10 * into * wave(9.0 * u).max(0.0);
    p.bend[5] -= 0.05 * seek * wave(6.0 * u).max(0.0);
    p.tail_turn = swayed(m.tail.1, 2.0 * u, 0.12);
    p
}

/// It stands and cannot keep its eyes open: the head sinks, and starts up.
pub(super) fn dozed(up: &Pose, frame: &Frame, t: f32) -> Pose {
    let into = smooth(0.0, 1.6, t);
    let u = (t - 1.6).max(0.0) / 5.6;
    let starts = between(0.78, 0.90, 0.035, u);
    let much = into * (1.0 - 0.6 * starts);
    let mut p = *up;
    let two = if frame.brawn.on_two() { 0.6 } else { 1.0 };
    // What goes low has its chin on the ground before long.
    let room = (snout(frame, up) - 0.04).max(0.0);
    let long = frame.long(HEAD) + frame.long(HEAD - 1);
    let two = two * (room / (0.45 * long)).min(1.0);
    p.bend[4] += 0.34 * much * two;
    p.bend[5] += 0.22 * much * two;
    p.bend[3] += 0.05 * much;
    p.at.y -= 0.02 * leg(frame) * into;
    p.at.z += 0.012 * leg(frame) * into * wave(u);
    p.lean[0] += 0.015 * into * wave(u);
    p.ears = [(0.35 * into, 0.30 * into); 2];
    p.shut = (0.80 * into - 0.45 * starts).max(0.0);
    let breath = wave(2.0 * u) * into;
    p.bend[1] -= 0.012 * breath;
    p.bend[3] += 0.012 * breath;
    p
}

/// Down or up until the hide of those bones lies on the ground. Its hands stay
/// above that, so arms bend as it comes down, and it is asked again.
fn laid(frame: &Frame, p: &mut Pose, of: impl Fn(usize) -> bool) {
    for _ in 0..3 {
        p.at.y -= frame.lowest(&frame.stand(p), &of) + 0.008;
    }
}

/// Down until its belly lies on the ground, its legs folded beside it.
fn on_belly(frame: &Frame, m: &Manner) -> Pose {
    let mut p = even(frame, m);
    // What of it hangs lowest comes to lie.
    let low = (0..4)
        .map(|k| frame.from[k].y - frame.under[k])
        .fold(f32::MAX, f32::min);
    p.at.y = -(low - 0.01).max(0.0);
    for k in 0..4 {
        let s = if k % 2 == 0 { -1.0 } else { 1.0 };
        let hip = frame.from[LIMB + 4 * k];
        let even = frame.even(k);
        // Feet come in under the hips, and out by as much as it is wide.
        let l = leg(frame);
        let in_ = if k < 2 { 0.30 * l } else { 0.12 * l };
        let wide = (frame.aside - even.z.abs()).max(0.10 * l);
        p.limbs[k] = Reach {
            ball: Vec3::new((hip.x - even.x) * 0.4 + in_, 0.0, wide * s),
            out: 0.8,
            ..Reach::default()
        };
    }
    p.tail_lift = [0.0; TAILS];
    p
}

fn sleep(frame: &Frame, m: &Manner, t: f32) -> Pose {
    let up = even(frame, m);
    let l = leg(frame);
    let (half, mut down) = match m.lies {
        Lies::Belly | Lies::Round => {
            let low = on_belly(frame, m);
            let mut half = up.to(&low, 0.55);
            half.shut = 0.3;
            let (mut down, _) = bowed(frame, &low, 0.05);
            if m.lies == Lies::Round {
                // Not on the ground before it, but against its own side.
                down.turn = [0.0, 0.06, 0.08, 0.16, 0.95, 0.85];
                down.bend[4] *= 0.75;
            } else {
                down.turn = [0.0, 0.05, 0.05, 0.05, 0.16, 0.12];
            }
            down.tail_turn = [-0.12, -0.22, -0.28, -0.32, -0.34, -0.34];
            (half, down)
        }
        Lies::Side => {
            // First on its heels, a hand on the ground; then over on its
            // side, knees drawn up and its hands before its face.
            let mut squat = crouched(frame, m);
            squat.shut = 0.2;
            let mut down = even(frame, m);
            let hips = frame.from[0].y;
            down.at.y = -(hips - frame.aside - 0.005);
            down.lean[0] = 0.5 * PI;
            down.bend = [0.10, 0.14, 0.14, 0.12, 0.22, 0.12];
            // Its head lies on its arm.
            down.lean[4] = -0.20;
            let wide = (frame.even(1).z - frame.even(0).z - 0.10).max(0.0);
            for k in 0..2 {
                down.limbs[k] = Reach {
                    // The upper one lies on the lower.
                    ball: Vec3::new(0.34, 0.36 + 0.05 * k as f32, 0.0) * l
                        + Vec3::Z * if k == 0 { wide } else { 0.0 },
                    held: 1.0,
                    toes: -0.4,
                    ..Reach::default()
                };
                let s = if k == 0 { -1.0 } else { 1.0 };
                down.limbs[2 + k] = Reach {
                    ball: Vec3::new(0.30, 0.56 - 0.12 * k as f32, -0.10 * s) * l,
                    held: 1.0,
                    out: if k == 0 { -0.9 } else { 0.0 },
                    ..Reach::default()
                };
            }
            down.tail_level = 0.0;
            down.tail_turn = [0.0; TAILS];
            down.tail_lift = [-0.10, -0.16, -0.20, -0.22, -0.22, -0.20];
            (squat, down)
        }
        Lies::Perched => {
            let mut down = even(frame, m);
            let low = frame.from[1].y - frame.under[1];
            down.at.y = -(low - 0.05 * l).clamp(0.0, 0.62 * l);
            down.bend[4] = -0.30;
            down.bend[5] = 0.25;
            down.turn = [0.0, 0.0, 0.10, 0.25, 0.95, 1.05];
            let mut half = up.to(&down, 0.4);
            half.shut = 0.3;
            (half, down)
        }
        Lies::Shut => {
            let mut p = curled(frame, smooth(0.6, 2.4, t), 0.0);
            p.shut = smooth(1.4, 2.4, t);
            let breath = wave((t - 3.2).max(0.0) / 5.4) * smooth(2.8, 3.2, t);
            p.bend[2] -= 0.02 * breath;
            return p;
        }
    };
    // And then as far down or up as brings its hide to the ground.
    let of = |k: usize| k < NECK || k == TAIL || (m.lies == Lies::Side && k >= LIMB);
    laid(frame, &mut down, of);
    down.shut = 1.0;
    down.ears = [(0.5, 0.15); 2];
    let mut p = Pose::among(&[(0.0, up), (1.4, half), (3.2, down)], t);
    // Slow and deep, from the ribs.
    let breath = wave((t - 3.2).max(0.0) / 5.4) * smooth(2.8, 3.2, t);
    p.bend[1] -= 0.020 * breath;
    p.bend[2] += 0.020 * breath;
    p.at.y += 0.006 * l * (1.0 + breath) * smooth(2.8, 3.2, t);
    let hunts = between(6.0, 6.7, 0.1, t);
    p.limbs[0].toes += 0.25 * hunts * wave(t / 0.2).abs();
    p.ears[1].0 -= 0.4 * between(5.0, 5.4, 0.08, t);
    p
}

/// On its heels.
fn crouched(frame: &Frame, m: &Manner) -> Pose {
    let l = leg(frame);
    let mut p = even(frame, m);
    p.at = Vec3::new(-0.12, -0.46, 0.0) * l;
    p.bend[0] += 0.42;
    p.bend[1] += 0.10;
    p.bend[4] -= 0.20;
    for k in 0..2 {
        p.limbs[k] = Reach {
            heel: 0.30,
            out: 0.35,
            ..Reach::default()
        };
        p.limbs[2 + k].ball = Vec3::new(0.24, 0.08, 0.0) * l;
    }
    p
}

/// Down on what it sits on, knees up, its hands on them.
fn sit(frame: &Frame, t: f32) -> Pose {
    let m = Kind::Man.manner();
    let l = leg(frame);
    let up = even(frame, &m);
    let mut down = even(frame, &m);
    down.at = Vec3::new(-0.16 * l, -(frame.from[0].y - frame.under[0] - 0.01), 0.0);
    down.bend = [-0.16, 0.12, 0.14, 0.08, 0.02, 0.0];
    for k in 0..2 {
        let s = if k == 0 { -1.0 } else { 1.0 };
        down.limbs[k] = Reach {
            ball: Vec3::new(0.38 - 0.06 * s, 0.0, 0.05 * s) * l,
            out: 0.35,
            ..Reach::default()
        };
        down.limbs[2 + k].ball = Vec3::new(0.38, 0.22, -0.02 * s) * l;
    }
    laid(frame, &mut down, |k| k < NECK || k == LIMB || k == LIMB + 4);
    let mut p = Pose::among(&[(0.0, up), (0.9, crouched(frame, &m)), (1.8, down)], t);
    let u = (t - 1.8).max(0.0) / 6.0;
    let on = smooth(1.5, 1.8, t);
    p.turn[4] += 0.24 * wave(u) * on;
    p.turn[5] += 0.20 * wave(u) * on;
    p.bend[1] -= 0.014 * wave(2.0 * u) * on;
    p.tail_turn = swayed(0.05 * on, u, 0.12);
    p
}

/// Larger than it is. Each after its own body: what can stand up does, what
/// has jaws opens them, and what has arms lifts them.
fn show(kind: Kind, frame: &Frame, m: &Manner, t: f32) -> Pose {
    let l = leg(frame);
    let up = even(frame, m);
    if kind == Kind::Silverleap {
        return drums(frame, m, t);
    }
    let into = smooth(0.0, 0.6, t);
    let u = (t - 0.6).max(0.0) / 2.8;
    let sway = wave(u) * into;
    let mut p = up;
    p.jaw = (0.42 + 0.10 * wave(3.0 * u)) * into;
    p.ears = [(0.9 * into, 0.0); 2];
    if frame.brawn.on_two() {
        p.at = Vec3::new(0.05, 0.02, 0.03 * sway) * l;
        p.bend[0] -= 0.06 * into;
        p.bend[4] -= 0.10 * into;
        p.lean[0] = 0.05 * sway;
        for k in 0..2 {
            let s = if k == 0 { -1.0 } else { 1.0 };
            let shakes = 0.05 * wave(4.0 * u + 0.5 * k as f32);
            p.limbs[2 + k].ball =
                Vec3::new(0.30, 0.95 + shakes, 0.30 * s) * l * into * m.swings.min(1.0);
            p.limbs[2 + k].out = 0.5 * into;
        }
        // One who has no hands to lift makes a long neck of it.
        p.turn[4] = 0.20 * sway * (1.0 - m.swings);
        p.bend[5] += 0.16 * into * (1.0 - m.swings);
    } else {
        // Up on its toes, and a forefoot that stamps.
        p.at.y = 0.05 * l * into;
        p.lean[0] = 0.05 * sway;
        p.bend[4] -= 0.10 * into;
        let stamp = between(0.30, 0.44, 0.05, u) + between(0.62, 0.76, 0.05, u);
        p.limbs[2].ball = Vec3::new(0.10, 0.26, 0.0) * l * stamp;
        p.limbs[2].heel = 0.5 * stamp;
    }
    p.tail_lift[0] += 0.20 * into;
    p.tail_turn = swayed(1.5 * m.tail.1, 2.0 * u, 0.12);
    p
}

/// Up on its hind legs, and its fists on its breast by turns.
fn drums(frame: &Frame, m: &Manner, t: f32) -> Pose {
    let l = leg(frame);
    let up = even(frame, m);
    let mut high = up;
    high.at = Vec3::new(0.10, 0.06, 0.0) * l;
    high.bend = [-0.62, -0.10, -0.06, 0.0, 0.16, 0.40];
    high.jaw = 0.30;
    for k in 0..2 {
        let s = if k == 0 { -1.0 } else { 1.0 };
        high.limbs[2 + k] = Reach {
            ball: Vec3::new(-0.10, 0.80, -0.30 * s) * l,
            held: 1.0,
            out: 0.9,
            heel: 0.5,
            ..Reach::default()
        };
    }
    let into = smooth(0.0, 0.7, t);
    let u = (t - 0.7).max(0.0) / 2.4;
    let mut p = up.to(&high, into);
    let beats = between(0.0, 0.70, 0.05, u);
    for k in 0..2 {
        let own = wave(7.0 * u + 0.5 * k as f32).max(0.0) * beats;
        p.limbs[2 + k].ball += Vec3::new(0.28, 0.04, 0.0) * l * own;
    }
    p.lean[0] = 0.05 * wave(u) * into;
    p.turn[4] = 0.20 * wave(u) * into * (1.0 - beats);
    p
}

/// Drawn back; there, and shut; and a wrench.
fn snap(frame: &Frame, m: &Manner, t: f32) -> Pose {
    let l = leg(frame);
    let up = even(frame, m);
    let mut drawn = up;
    drawn.at = Vec3::new(-0.35, -0.12, 0.0) * l;
    drawn.bend[4] -= 0.10;
    drawn.jaw = 0.12;
    let mut open = up;
    open.at = Vec3::new(0.55, 0.02, 0.0) * l;
    open.jaw = 0.60;
    let mut shut = open;
    shut.at.x *= 1.15;
    shut.jaw = 0.0;
    let keys = [
        (0.0, up),
        (0.45, drawn),
        (0.56, open),
        (0.66, shut),
        (0.95, shut),
        (1.4, up),
    ];
    let mut p = Pose::among(&keys, t);
    let wrench = between(0.66, 1.0, 0.08, t) * wave((t - 0.66) / 0.2);
    p.lean[5] += 0.30 * wrench;
    p.turn[4] += 0.12 * wrench;
    p
}

/// Its weight on its forefeet, and both hind feet out behind.
fn kick(frame: &Frame, m: &Manner, t: f32) -> Pose {
    let l = leg(frame);
    let up = even(frame, m);
    let mut low = up;
    low.at = Vec3::new(0.04, -0.06, 0.0) * l;
    low.bend[4] += 0.20;
    low.ears = [(1.0, 0.0); 2];
    let mut out = low;
    out.at = Vec3::new(0.06, 0.10, 0.0) * l;
    out.bend[0] = 0.26;
    out.bend[3] = -0.14;
    out.bend[4] = 0.30;
    for limb in &mut out.limbs[..2] {
        *limb = Reach {
            ball: Vec3::new(-0.66, 0.62, 0.0) * l,
            heel: 0.9,
            toes: -0.3,
            ..Reach::default()
        };
    }
    let mut drawn = out;
    for limb in &mut drawn.limbs[..2] {
        limb.ball = Vec3::new(0.05, 0.40, 0.0) * l;
    }
    let keys = [
        (0.0, up),
        (0.35, low),
        (0.60, drawn),
        (0.72, out),
        (0.86, out),
        (1.10, low),
        (1.7, up),
    ];
    Pose::among(&keys, t)
}

/// Half as wide as the ball is, in metres.
const BALL: f32 = 0.335;

/// Shut along its back until the head shield lies over the tail's, and
/// rolled so far round.
fn curled(frame: &Frame, shut: f32, rolled: f32) -> Pose {
    let mut p = Pose::default();
    // The head's half and the tail's half close by as much.
    let own = shut * 0.52;
    p.bend = [0.0, own, 1.05 * own, 1.15 * own, 1.35 * own, 1.6 * own];
    p.tail_lift = [-own; TAILS];
    p.tail_level = 0.0;
    for limb in &mut p.limbs {
        limb.held = shut;
        limb.ball = Vec3::new(0.0, 0.10, -0.0) * shut;
    }
    // The middle of the ball lies under the middle of the back by nearly its
    // own half; round that it turns.
    let hips = frame.from[0];
    let mid = hips + Vec3::new(0.05, -0.16, 0.0);
    let over = hips - mid;
    let (s, c) = (-rolled).sin_cos();
    let turned = Vec3::new(over.x * c - over.y * s, over.x * s + over.y * c, 0.0);
    p.bend[0] = rolled;
    p.at = (Vec3::new(0.0, BALL - mid.y, 0.0)) * shut + turned - over;
    p.balled = shut;
    // It is not quite round, and lies on whatever of it is lowest.
    let low = frame.lowest(&frame.stand(&p), |k| k < LIMB);
    p.at.y -= (low * shut).min(low);
    p
}
