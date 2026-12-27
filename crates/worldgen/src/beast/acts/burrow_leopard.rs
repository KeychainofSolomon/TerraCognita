//! The burrow leopard. It walks as a wombat does, rolling, its rump swinging
//! behind low shoulders; it stalks, runs and leaps as a leopard; and when it
//! is pressed it does what no leopard would: it turns its back.

use super::super::brawn::{Gait, Going, Leap, Style};
use super::super::frame::{Frame, Pose, Reach};
use super::super::smooth;
use super::{Act, Drive, between, swayed, wave};
use glam::Vec3;
use std::array::from_fn;
use std::f32::consts::PI;

/// When each foot comes down, as a share of a round: stepping, feeling its
/// way, and in bounds.
const STEPS: [f32; 4] = [0.0, 0.5, 0.22, 0.72];
const FEELS: [f32; 4] = [0.0, 0.5, 0.25, 0.75];
const BOUNDS: [f32; 4] = [0.0, 0.09, 0.46, 0.56];

/// When it leaves the ground in a leap, and when it is down, as it is drawn;
/// how long that is in truth the leap says.
const LEAP: (f32, f32) = (0.80, 1.28);
/// Metres over which its legs push.
const THROWS: f32 = 0.26;

pub(super) fn time(going: &Going, act: Act) -> (f32, f32) {
    match act {
        Act::Walk => (going.stroll.round, 0.0),
        Act::Stalk => (going.creep.round, 0.0),
        Act::Run => (going.flee.round, 0.0),
        Act::Pounce => (2.3 + going.leap.air - (LEAP.1 - LEAP.0), 0.0),
        Act::Dig => (0.6 + 2.4, 0.6),
        Act::Block => (0.7 + 2.0, 0.7),
        Act::Sleep => (2.4 + 4.6, 2.4),
        _ => (6.0, 0.0),
    }
}

pub(super) fn gone(going: &Going, act: Act, t: f32) -> f32 {
    match act {
        Act::Walk => going.stroll.speed() * t,
        Act::Stalk => going.creep.speed() * t,
        Act::Run => going.flee.speed() * t,
        Act::Pounce => going.leap.far * ((t - LEAP.0) / going.leap.air).clamp(0.0, 1.0),
        _ => 0.0,
    }
}

pub(super) fn pose(frame: &Frame, going: &Going, act: Act, t: f32, drive: Drive) -> Pose {
    match act {
        Act::Walk => go(frame, &going.stroll, t, drive),
        Act::Run => go(frame, &going.flee, t, drive),
        Act::Stalk => stalk(frame, &going.creep, t, drive),
        Act::Pounce => pounce(&going.leap, t),
        Act::Dig => dig(t),
        Act::Block => block(t),
        Act::Sleep => sleep(t),
        _ => stand(t),
    }
}

fn go(frame: &Frame, gait: &Gait, t: f32, drive: Drive) -> Pose {
    match gait.style {
        Style::Steps => walk(frame, gait, t, drive),
        Style::Bounds | Style::Runs => run(frame, gait, t, drive),
    }
}

fn even() -> Pose {
    Pose {
        ears: [(0.0, 0.1); 2],
        ..Pose::default()
    }
}

/// It breathes, looks about, and the end of its tail is never still.
fn stand(t: f32) -> Pose {
    let breath = wave(t / 3.0);
    let look = 0.30 * wave(t / 6.0) + 0.10 * wave(t / 2.0);
    let mut p = even();
    p.at.y = 0.004 * breath;
    p.bend = [
        0.0,
        0.008 * breath,
        0.0,
        0.0,
        -0.05,
        0.04 + 0.05 * wave(t / 6.0 + 0.2),
    ];
    p.turn = [0.0, 0.0, 0.0, 0.0, 0.5 * look, 0.6 * look];
    p.ears = [
        (0.0, 0.5 * between(1.2, 1.9, 0.12, t)),
        (0.0, 0.5 * between(3.7, 4.2, 0.12, t)),
    ];
    p.tail_turn = swayed(0.11, t / 3.0, 0.13);
    p.tail_lift[4] = 0.12 * wave(t / 2.0);
    p
}

fn walk(frame: &Frame, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let at = t / gait.round;
    let mut p = even();
    p.limbs = gait.limbs(frame, STEPS, at, drive);
    // The hind foot at negative z bears from 0 to a half: over it he rolls.
    let roll = wave(at - 0.07);
    p.at = Vec3::new(0.0, 0.004 - 0.012 * wave(2.0 * at + 0.1), -0.026 * roll);
    p.lean = [-0.085 * roll, 0.03 * roll, 0.055 * roll, 0.0, 0.0, 0.0];
    let swing = wave(at + 0.20);
    let steer = 0.16 * drive.turn;
    p.turn = [
        0.085 * swing,
        -0.05 * swing + steer,
        -0.06 * swing + steer,
        0.03 * swing + steer,
        steer,
        0.015 * swing,
    ];
    // Nodding, each time a forefoot takes the weight.
    let nod = wave(2.0 * at + 0.05);
    p.bend = [0.0, 0.0, 0.0, 0.02 * nod, 0.06 - 0.035 * nod, 0.03 * nod];
    p.tail_turn = swayed(0.16, at - 0.1, 0.12);
    p
}

/// The belly near the ground, the head still as if hung on a thread, and
/// each paw felt with before it is trusted.
fn stalk(frame: &Frame, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let at = t / gait.round;
    let mut p = even();
    p.limbs = gait.limbs(frame, FEELS, at, drive);
    let steer = 0.14 * drive.turn;
    p.at = Vec3::new(0.02, -0.135 + 0.006 * wave(2.0 * at), -0.010 * wave(at));
    // The shoulders stand up out of it by turns.
    p.lean = [
        -0.03 * wave(at),
        0.0,
        0.0,
        0.09 * wave(at + 0.1),
        -0.05 * wave(at + 0.1),
        0.0,
    ];
    p.bend = [0.03, 0.0, -0.02, 0.10, -0.02, -0.10];
    p.turn = [0.0, steer, steer, steer, steer, 0.0];
    for limb in &mut p.limbs {
        limb.out = 0.35;
    }
    p.ears = [(-0.10, -0.15); 2];
    p.tail_lift = [0.05, -0.10, 0.0, 0.0, 0.05, 0.10];
    p.tail_turn = [0.0, 0.0, 0.0, 0.05, 0.10, 0.30].map(|k| k * wave(2.0 * at));
    p
}

fn run(frame: &Frame, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let at = t / gait.round;
    let mut p = even();
    p.limbs = gait.limbs(frame, BOUNDS, at, drive);
    // It folds when the hind feet come under it, and is long between.
    let fold = wave(at + 0.20);
    // Thrown up by the forefeet, and caught by the hind feet.
    let thrown = 0.020 + 0.5 * gait.rises;
    p.at = Vec3::new(0.0, thrown + 0.015 + thrown * wave(at - 0.42), 0.0);
    p.bend = [
        -0.16 * fold,
        0.20 * fold,
        0.16 * fold,
        -0.04 * fold,
        -0.02 - 0.14 * fold,
        -0.04 * fold,
    ];
    let steer = 0.12 * drive.turn;
    p.turn = [0.0, steer, steer, steer, steer, 0.0];
    let over = gait.lies_over(drive.turn);
    p.lean[0] = 0.40 * over;
    p.lean[4] = -0.25 * over;
    p.at.z += 0.16 * over;
    p.ears = [(0.9, 0.0); 2];
    p.jaw = 0.10;
    p.tail_lift = from_fn(|k| {
        if k < 2 {
            0.26 + 0.10 * fold
        } else {
            -0.02 - 0.05 * fold
        }
    });
    p.tail_turn = swayed(0.03, at, 0.1).map(|k| k - 0.12 * drive.turn);
    p
}

/// Gathered, with the rump treading; then all of it at once; and what it has
/// caught is shaken.
fn pounce(leap: &Leap, t: f32) -> Pose {
    let t = leap.drawn(t, LEAP.0, LEAP.1);
    let mut low = even();
    low.at = Vec3::new(-0.05, -0.150, 0.0);
    low.bend = [0.10, 0.0, 0.0, 0.06, -0.06, -0.06];
    low.ears = [(-0.1, -0.2); 2];
    let mut off = even();
    off.at = Vec3::new(0.0, 0.36 * leap.high, 0.0);
    off.bend = [-0.42, 0.02, 0.0, 0.0, 0.18, 0.10];
    off.jaw = 0.35;
    off.tail_lift[0] = 0.25;
    let mut over = off;
    over.at.y = leap.high.max(0.06);
    over.bend = [-0.05, 0.10, 0.08, 0.0, -0.10, -0.12];
    over.jaw = 0.62;
    for k in 0..2 {
        off.limbs[k].ball = Vec3::new(-0.36, 0.02, 0.0);
        off.limbs[k].heel = 0.75;
        off.limbs[k + 2] = Reach {
            ball: Vec3::new(0.26, 0.30, 0.0),
            toes: 0.5,
            held: 1.0,
            heel: -0.4,
            ..Reach::default()
        };
        over.limbs[k] = Reach {
            ball: Vec3::new(-0.24, 0.10, 0.0),
            heel: 0.9,
            held: 1.0,
            ..Reach::default()
        };
        over.limbs[k + 2] = Reach {
            ball: Vec3::new(0.38, 0.24, 0.0),
            toes: 0.7,
            heel: -0.5,
            held: 1.0,
            ..Reach::default()
        };
    }
    let mut down = even();
    down.at = Vec3::new(0.0, 0.03, 0.0);
    down.bend = [0.24, 0.02, -0.04, -0.02, -0.06, 0.02];
    down.jaw = 0.55;
    for k in 0..2 {
        down.limbs[k].ball = Vec3::new(0.10, 0.10, 0.0);
        down.limbs[k + 2].ball = Vec3::new(0.16, 0.0, 0.0);
    }
    let mut held = down;
    held.at = Vec3::new(0.02, -0.13, 0.0);
    held.bend = [0.06, 0.02, 0.02, 0.06, 0.04, 0.04];
    held.jaw = 0.16;
    held.limbs[0].ball = Vec3::new(0.06, 0.0, 0.0);
    held.limbs[1].ball = Vec3::new(0.0, 0.0, 0.0);
    let keys = [
        (0.0, even()),
        (0.34, low),
        (LEAP.0, low),
        (0.92, off),
        (1.08, over),
        (1.26, down),
        (1.42, held),
        (1.95, held),
        (2.3, even()),
    ];
    let mut p = Pose::among(&keys, t);
    // Its legs throw it, and from then on it goes as anything goes that was
    // thrown: as fast up and on as it was when they left the ground.
    let up = 4.0 * leap.high / leap.air;
    let push = (2.0 * THROWS / up.max(0.3)).min(0.40);
    let (rise, on) = (
        0.5 * up * push,
        (0.5 * push * leap.far / leap.air).min(0.35),
    );
    let left = low.at.y + rise;
    let since = ((t - LEAP.0) / push + 1.0).clamp(0.0, 1.0);
    let u = (t - LEAP.0) / (LEAP.1 - LEAP.0);
    if u < 0.0 && since > 0.0 {
        p.at.y = low.at.y + rise * since * since;
        p.at.x += on * since * since;
    } else if (0.0..1.0).contains(&u) {
        p.at.y = left * (1.0 - u) + down.at.y * u + 4.0 * leap.high * u * (1.0 - u);
        p.at.x += on * (1.0 - u);
    }
    let tread = between(0.30, 0.78, 0.12, t) * wave(t / 0.16);
    p.lean[0] += 0.10 * tread;
    p.at.z += 0.018 * tread;
    let shake = between(1.42, 1.98, 0.12, t) * wave(t / 0.17);
    p.turn[3] += 0.10 * shake;
    p.turn[4] += 0.26 * shake;
    p.lean[5] += 0.30 * shake;
    p.tail_turn = swayed(0.10 * between(0.0, 2.3, 0.4, t), t / 0.7, 0.1);
    p
}

/// One forepaw and then the other, earth thrown back under it, and now and
/// then the hind feet clear it away.
fn dig(t: f32) -> Pose {
    let mut p = even();
    let into = smooth(0.0, 0.6, t);
    p.at = Vec3::new(-0.04, -0.02, 0.0) * into;
    p.bend = [0.15, 0.03, 0.0, 0.04, 0.02, -0.06].map(|b| b * into);
    let round = (t - 0.6).max(0.0) / 0.40;
    for k in 0..2 {
        let at = (round + 0.5 * k as f32).fract();
        // Down and back with force, and up and forward again.
        let rake = smooth(0.0, 0.45, at) * smooth(1.0, 0.5, at);
        let high = (PI * ((at - 0.5) / 0.5).clamp(0.0, 1.0)).sin();
        p.limbs[2 + k] = Reach {
            ball: Vec3::new(0.24 - 0.46 * rake, 0.01 + 0.13 * high, 0.0) * into,
            heel: (0.25 + 0.6 * rake) * into,
            toes: -0.3 * rake * into,
            ..Reach::default()
        };
        p.limbs[2 + k].ball.z = into * if k == 0 { 0.06 } else { -0.06 };
        p.limbs[k].ball = Vec3::new(-0.04, 0.0, if k == 0 { -0.05 } else { 0.05 }) * into;
        p.limbs[k].out = 0.3;
    }
    // The hind foot kicks the heap away, once in a round.
    let kick = between(2.05, 2.55, 0.18, t);
    p.limbs[1].ball += Vec3::new(-0.30, 0.10, 0.0) * kick;
    p.limbs[1].heel = 0.7 * kick;
    p.at.z -= 0.03 * kick;
    let work = into * wave(round);
    p.lean[3] = 0.09 * work;
    p.turn[3] = 0.05 * work;
    p.lean[5] = -0.08 * work;
    p.at.y += 0.010 * into * wave(2.0 * round);
    p.ears = [(0.7 * into, 0.0); 2];
    p.shut = 0.35 * into;
    p.tail_turn = swayed(0.06, t / 1.2, 0.1);
    p
}

/// The board shuts the hole. It sinks, so that whatever puts its head in over
/// it has room; then its back comes up against the roof, twice, and both
/// hind feet after that.
fn block(t: f32) -> Pose {
    let into = smooth(0.0, 0.7, t);
    let at = ((t - 0.7) / 2.0).max(0.0);
    let mut p = even();
    p.at = Vec3::new(-0.02, -0.10, 0.0) * into;
    p.bend = [0.04, 0.02, 0.0, 0.04, 0.06, 0.08].map(|b| b * into);
    let up = between(0.10, 0.24, 0.05, at) + between(0.30, 0.44, 0.05, at);
    p.at.y += 0.17 * up;
    p.bend[0] += 0.14 * up;
    p.bend[3] -= 0.14 * up;
    let kick = between(0.56, 0.72, 0.05, at);
    p.at.y += 0.13 * kick;
    p.bend[0] += 0.24 * kick;
    p.bend[2] -= 0.08 * kick;
    p.bend[3] -= 0.18 * kick;
    for k in 0..2 {
        let own = between(0.56 + 0.025 * k as f32, 0.71 + 0.025 * k as f32, 0.05, at);
        p.limbs[k] = Reach {
            ball: Vec3::new(-0.36, 0.24, 0.0) * own,
            heel: 0.9 * own,
            toes: -0.3 * own,
            out: 0.2 * into,
            ..Reach::default()
        };
        p.limbs[2 + k].out = 0.3 * into;
    }
    // It looks back over its shoulder in between.
    let look = between(0.74, 1.0, 0.09, at) * 0.9;
    p.turn[3] = 0.20 * look;
    p.turn[4] = 0.50 * look;
    p.turn[5] = 0.45 * look;
    p.jaw = 0.38 * look;
    p.ears = [(0.95 * into, 0.0); 2];
    p.tail_lift = from_fn(|k| if k == 0 { 0.5 * into } else { 0.03 });
    p.tail_turn = from_fn(|_| -0.16 * into);
    p.shut = 0.15 * into;
    p
}

/// Curled up like a cat on the round belly of the other.
fn sleep(t: f32) -> Pose {
    let mut down = even();
    down.at = Vec3::new(0.0, -0.235, 0.0);
    down.bend = [0.0, 0.0, 0.0, 0.02, 0.14, -0.02];
    down.turn = [0.0, 0.10, 0.10, 0.12, 0.30, 0.25];
    down.lean = [0.0, 0.0, 0.0, 0.0, 0.0, 0.12];
    down.ears = [(0.35, 0.0); 2];
    down.tail_turn = [-0.20, -0.42, -0.42, -0.42, -0.40, -0.35];
    for k in 0..2 {
        let s = if k == 0 { -1.0 } else { 1.0 };
        down.limbs[k] = Reach {
            ball: Vec3::new(0.14, 0.0, 0.05 * s),
            out: 0.7,
            ..Reach::default()
        };
        down.limbs[2 + k] = Reach {
            ball: Vec3::new(0.10, 0.0, -0.02 * s),
            out: 0.5,
            ..Reach::default()
        };
    }
    down.shut = 1.0;
    let mut half = even().to(&down, 0.6);
    half.at.y = -0.12;
    half.shut = 0.35;
    let mut p = Pose::among(&[(0.0, even()), (1.2, half), (2.4, down)], t);
    let breath = wave((t - 2.4).max(0.0) / 4.6) * smooth(2.0, 2.4, t);
    p.bend[1] -= 0.018 * breath;
    p.bend[2] += 0.018 * breath;
    p.at.y += 0.005 * breath;
    // It hunts in its sleep.
    p.limbs[2].toes = 0.3 * between(4.5, 5.1, 0.1, t) * wave(t / 0.2).abs();
    p
}
