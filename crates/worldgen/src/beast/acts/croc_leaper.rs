//! The croc leaper. At speed it is a kangaroo: both feet at once, the tail
//! beating against them. Slow, it walks upright, one foot after the other. Flat
//! on the ground it is a crocodile, and so is all that its jaws do.

use super::super::brawn::{Gait, Going, Style};
use super::super::frame::{Frame, Pose, Reach};
use super::super::smooth;
use super::{Act, Drive, between, swayed, tread, wave};
use glam::Vec3;
use std::array::from_fn;

pub(super) fn time(going: &Going, act: Act) -> (f32, f32) {
    match act {
        Act::Walk => (going.stroll.round, 0.0),
        Act::Run => (going.flee.round, 0.0),
        Act::Feed => (0.8 + 5.2, 0.8),
        Act::Kick => (1.9, 0.0),
        Act::Snap => (1.5, 0.0),
        Act::Scratch => (0.6 + 3.0, 0.6),
        Act::Bask => (2.6 + 6.0, 2.6),
        Act::Sleep => (2.8 + 5.5, 2.8),
        _ => (6.0, 0.0),
    }
}

pub(super) fn gone(going: &Going, act: Act, t: f32) -> f32 {
    match act {
        Act::Walk => going.stroll.speed() * t,
        Act::Run => going.flee.gathers(t),
        _ => 0.0,
    }
}

pub(super) fn pose(frame: &Frame, going: &Going, act: Act, t: f32, drive: Drive) -> Pose {
    match act {
        Act::Walk => go(frame, &going.stroll, t, drive),
        Act::Run => go(frame, &going.flee.gathering(t), t, drive),
        Act::Feed => feed(t),
        Act::Kick => kick(t),
        Act::Snap => snap(t),
        Act::Scratch => scratch(t),
        Act::Bask => bask(t),
        Act::Sleep => sleep(t),
        _ => stand(t),
    }
}

fn go(frame: &Frame, gait: &Gait, t: f32, drive: Drive) -> Pose {
    match gait.style {
        Style::Steps => stride(frame, gait, t, drive),
        Style::Bounds | Style::Runs => hop(frame, gait, t, drive),
    }
}

/// The arms are held before the breast and go with it.
fn even() -> Pose {
    let arm = Reach {
        held: 1.0,
        ..Reach::default()
    };
    Pose {
        jaw: -0.14,
        tail_level: 1.0,
        limbs: [Reach::default(), Reach::default(), arm, arm],
        ..Pose::default()
    }
}

/// How far each ear is turned, one hearing here and the other there.
fn hearing(t: f32) -> [(f32, f32); 2] {
    [
        (
            0.0,
            0.9 * between(0.8, 2.6, 0.15, t) - 0.3 * between(4.2, 5.2, 0.12, t),
        ),
        (
            0.0,
            1.0 * between(2.9, 4.6, 0.15, t) + 0.4 * between(5.0, 5.7, 0.10, t),
        ),
    ]
}

/// Up on its feet and tail, listening.
fn stand(t: f32) -> Pose {
    let breath = wave(t / 3.0);
    let look = 0.42 * between(1.0, 2.9, 0.35, t) - 0.38 * between(3.4, 5.4, 0.35, t);
    let mut p = even();
    p.bend = [-0.04, -0.03, -0.03 + 0.012 * breath, -0.02, -0.02, 0.10];
    p.turn = [0.0, 0.0, 0.06 * look, 0.10 * look, 0.40 * look, 0.45 * look];
    p.ears = hearing(t);
    p.limbs[2].ball = Vec3::new(-0.06, -0.05 + 0.008 * breath, 0.0);
    p.limbs[3].ball = Vec3::new(-0.05, -0.07 + 0.008 * breath, 0.0);
    p.tail_turn = swayed(0.035, t / 6.0, 0.10);
    p
}

/// Bent down until the hands stand on the ground.
fn on_five() -> Pose {
    let mut p = even();
    p.at = Vec3::new(-0.05, -0.03, 0.0);
    p.bend = [0.72, 0.24, 0.16, 0.02, -0.34, -0.60];
    p.ears = [(0.15, 0.2); 2];
    for k in 0..2 {
        p.limbs[2 + k] = hand(0.16, 0.0, k);
    }
    p
}

/// A hand on the ground, so far ahead and so high.
fn hand(ahead: f32, high: f32, k: usize) -> Reach {
    let s = if k == 0 { -1.0 } else { 1.0 };
    Reach {
        // From where it is built, before the breast, down to the ground.
        ball: Vec3::new(ahead - 0.02, 0.045 - 1.231 - 0.05 * s + high, 0.03 * s),
        heel: 0.75,
        toes: 0.55,
        yaw: 0.2 * s,
        out: 0.6,
        held: 0.0,
    }
}

/// Upright on its hind legs, one after the other: its arms are far too weak
/// to carry it. The back is held level behind a raised head, and the tail
/// goes out over the ground against the weight of both.
fn stride(frame: &Frame, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let at = t / gait.round;
    let mut p = even();
    for k in 0..2 {
        let foot = tread(at + 0.5 * k as f32, gait.bears);
        p.limbs[k] = foot.reach(frame, k, gait.pace, 0.75 * gait.lift, drive);
        // Its foot is long: heel up as it passes, the knee would go through
        // the hip.
        p.limbs[k].heel *= 1.0 - 0.85 * foot.high;
        // Under the middle of it, which lies ahead of the hips.
        p.limbs[k].ball.x += 0.06;
        p.limbs[k].out = 0.15;
    }
    // Over the foot that bears, and highest when that is under it.
    let over = wave(at + 0.5 * gait.bears - 0.25);
    let high = wave(2.0 * at + gait.bears - 0.25);
    p.at = Vec3::new(0.0, 0.060 + 0.018 * high, 0.035 * over);
    p.lean = [0.045 * over, -0.02 * over, -0.025 * over, 0.0, 0.0, 0.0];
    let swing = wave(at);
    let steer = 0.10 * drive.turn;
    p.turn = [
        0.07 * swing,
        -0.03 * swing + steer,
        -0.04 * swing + steer,
        steer,
        steer,
        steer,
    ];
    // The breast forward, and the neck back up from it: the snout stays level
    // while the body goes up and down.
    let nod = 0.020 * wave(2.0 * at + 0.1);
    p.jaw = -0.21;
    p.bend = [0.30 + nod, 0.10, 0.06, 0.0, -0.24 - nod, -0.14];
    p.ears = [(0.10, 0.25), (0.10, 0.15)];
    for k in 0..2 {
        let s = if k == 0 { -1.0 } else { 1.0 };
        p.limbs[2 + k].ball = Vec3::new(-0.07, -0.05 + 0.02 * s * swing, 0.0);
    }
    p.tail_lift = [0.16, 0.10, 0.06, 0.03, 0.0, 0.0];
    p.tail_turn = swayed(0.07, at + 0.25, 0.10).map(|k| k + 0.08 * drive.turn);
    p
}

fn hop(frame: &Frame, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let at = (t / gait.round).fract();
    let mut p = even();
    p.jaw = -0.20;
    // The tail goes down as the feet go forward, and the breast comes up.
    let beat = wave(at - 0.02);
    p.bend = [
        0.26 + 0.07 * beat,
        0.12,
        0.10,
        0.06,
        -0.24 - 0.04 * beat,
        -0.20 - 0.03 * beat,
    ];
    p.tail_lift =
        from_fn(|k| [0.22, 0.14, 0.08, 0.04, 0.0, 0.0][k] + 0.10 * wave(at - 0.05 * k as f32));
    p.ears = [(0.45, 0.0); 2];
    for k in 0..2 {
        p.limbs[2 + k].ball = Vec3::new(-0.12, -0.03 + 0.03 * beat, 0.0);
    }
    let steer = 0.05 * drive.turn;
    p.turn = [
        0.0,
        steer,
        steer,
        steer,
        0.12 * drive.turn,
        0.12 * drive.turn,
    ];
    p.tail_turn = from_fn(|_| 0.06 * drive.turn);
    gait.hopped(frame, at, drive, p)
}

/// Its snout on the ground, feeling; then something is in it, and as no
/// crocodile can chew, the head goes back and lets it fall.
fn feed(t: f32) -> Pose {
    let mut down = on_five();
    down.bend = [0.74, 0.25, 0.17, 0.04, -0.28, -0.56];
    down.jaw = -0.10;
    let mut got = down;
    got.jaw = 0.04;
    let mut shut = down;
    shut.jaw = -0.20;
    // To swallow it lets go of the ground: hands that stayed there would be
    // drawn out straight as the breast goes up. They hang before it, bent.
    let mut back = even();
    back.at = Vec3::new(-0.04, -0.02, 0.0);
    back.bend = [0.42, 0.14, 0.06, -0.06, -0.42, -0.74];
    back.jaw = 0.22;
    back.ears = down.ears;
    for k in 0..2 {
        back.limbs[2 + k].ball = Vec3::new(-0.05, -0.10, 0.0);
        back.limbs[2 + k].out = 0.3;
    }
    // And it is nearly down again before its hands reach for the ground.
    let mut near = back.to(&down, 0.85);
    near.limbs[2] = back.limbs[2];
    near.limbs[3] = back.limbs[3];
    let mut gulp = back;
    gulp.jaw = -0.20;
    let keys = [
        (0.0, even()),
        (0.8, down),
        (2.6, down),
        (2.75, got),
        (2.88, shut),
        (3.15, shut),
        (3.65, back),
        (3.90, gulp),
        (4.10, back),
        (4.35, gulp),
        (4.80, gulp),
        (5.55, near),
        (6.0, down),
    ];
    let mut p = Pose::among(&keys, t);
    let seek = between(0.8, 2.6, 0.3, t) + between(5.6, 6.0, 0.2, t) * 0.0;
    p.turn[4] = 0.20 * seek * wave(t / 1.8 + 0.05);
    p.turn[5] = 0.14 * seek * wave(t / 0.9);
    p.ears = [(0.25, 0.5 * between(1.4, 2.2, 0.1, t)), (0.25, 0.4)];
    p.tail_turn = swayed(0.02, t / 5.2, 0.1);
    p.shut = 0.5 * between(3.7, 4.8, 0.2, t);
    p
}

/// Hands on the other's shoulders, all of it on the tail, and both feet in
/// its belly.
fn kick(t: f32) -> Pose {
    let mut up = even();
    up.at = Vec3::new(-0.06, 0.02, 0.0);
    up.bend = [-0.12, -0.06, -0.04, 0.0, 0.10, 0.16];
    up.jaw = 0.25;
    up.ears = [(0.9, 0.0); 2];
    for k in 0..2 {
        up.limbs[2 + k].ball = Vec3::new(0.10, 0.14, 0.0);
    }
    let mut back = up;
    back.at = Vec3::new(-0.20, 0.05, 0.0);
    back.bend[0] = -0.36;
    back.tail_lift = [-0.20, 0.05, 0.10, 0.0, 0.0, 0.0];
    for k in 0..2 {
        back.limbs[k] = Reach {
            ball: Vec3::new(0.16, 0.42, 0.0),
            toes: 0.35,
            heel: -0.75,
            ..Reach::default()
        };
    }
    let mut out = back;
    out.at = Vec3::new(-0.16, 0.09, 0.0);
    out.jaw = 0.42;
    for k in 0..2 {
        out.limbs[k] = Reach {
            ball: Vec3::new(0.60, 0.66, 0.0),
            toes: 0.55,
            heel: -1.10,
            ..Reach::default()
        };
    }
    let mut landed = even();
    landed.at.y = -0.09;
    landed.bend[0] = 0.10;
    let keys = [
        (0.0, even()),
        (0.30, up),
        (0.62, back),
        (0.76, out),
        (0.96, out),
        (1.22, back),
        (1.45, landed),
        (1.9, even()),
    ];
    Pose::among(&keys, t)
}

/// Drawn back in a bend; there and shut before it is seen; and a wrench.
fn snap(t: f32) -> Pose {
    let mut drawn = even();
    drawn.at = Vec3::new(-0.05, -0.03, 0.0);
    drawn.bend = [-0.10, -0.12, -0.14, -0.18, 0.22, 0.28];
    drawn.jaw = 0.16;
    drawn.ears = [(1.0, 0.0); 2];
    let mut open = drawn;
    open.at = Vec3::new(0.05, -0.04, 0.0);
    open.bend = [0.20, 0.16, 0.14, 0.12, -0.10, -0.36];
    open.jaw = 0.55;
    let mut shut = open;
    shut.at = Vec3::new(0.09, -0.06, 0.0);
    shut.bend = [0.26, 0.18, 0.16, 0.14, -0.10, -0.34];
    shut.jaw = -0.22;
    let keys = [
        (0.0, even()),
        (0.42, drawn),
        (0.55, open),
        (0.64, shut),
        (1.05, shut),
        (1.5, even()),
    ];
    let mut p = Pose::among(&keys, t);
    let wrench = between(0.64, 1.08, 0.10, t) * wave((t - 0.64) / 0.22);
    p.lean[5] = 0.45 * wrench;
    p.turn[4] = 0.16 * wrench;
    p
}

/// One hand on its own breast, and the look of one who has nothing to do.
fn scratch(t: f32) -> Pose {
    let into = smooth(0.0, 0.6, t);
    let rub = into * between(0.6, 2.7, 0.2, t) * wave(t / 0.21);
    let mut p = stand(t.min(0.0));
    p.bend[0] -= 0.10 * into;
    p.bend[2] -= 0.05 * into;
    p.bend[5] += 0.10 * into;
    p.turn[4] = -0.16 * into;
    p.turn[5] = -0.10 * into;
    p.lean[5] = 0.18 * into;
    p.jaw = -0.14 - 0.04 * into;
    p.ears = [(0.5 * into, 0.0), (0.3 * into, 0.5 * into)];
    let on = Vec3::new(-0.22, 0.0, -0.12) * into + Vec3::new(0.03, 0.09, 0.0) * rub;
    p.limbs[3].ball = p.limbs[3].ball.lerp(on, into);
    p.limbs[3].heel = 0.3 * into + 0.2 * rub;
    p.limbs[3].out = 0.5 * into;
    p.shut = 0.65 * between(0.5, 3.4, 0.4, t);
    // It ends as it goes round: with the hand at rest there.
    p
}

/// Flat on its belly, knees up on both sides.
fn flat() -> Pose {
    let mut p = even();
    p.at = Vec3::new(-0.06, -0.415, 0.0);
    p.bend = [0.95, 0.05, -0.03, -0.02, -0.25, -0.70];
    for k in 0..2 {
        let s = if k == 0 { -1.0 } else { 1.0 };
        p.limbs[k] = Reach {
            ball: Vec3::new(0.04, 0.0, 0.16 * s),
            out: 2.6,
            yaw: 0.35 * s,
            ..Reach::default()
        };
        p.limbs[2 + k] = Reach {
            ball: Vec3::new(0.10, 0.045 - 1.231 - 0.05 * s, 0.16 * s),
            heel: 0.35,
            toes: 0.2,
            yaw: 0.6 * s,
            out: 1.0,
            held: 0.0,
        };
    }
    p.tail_lift = [0.0; 6];
    p.ears = [(0.5, 0.2); 2];
    p
}

fn bask(t: f32) -> Pose {
    let mut open = flat();
    open.bend[4] = -0.42;
    open.bend[5] = -0.92;
    open.jaw = 0.34;
    let mut low = on_five();
    low.at.y = -0.20;
    let mut p = Pose::among(&[(0.0, even()), (0.9, low), (1.9, flat()), (2.6, open)], t);
    let on = smooth(2.2, 2.6, t);
    let breath = wave((t - 2.6).max(0.0) / 6.0) * on;
    p.at.y += 0.006 * breath;
    p.bend[2] += 0.012 * breath;
    p.bend[3] -= 0.012 * breath;
    p.jaw += 0.025 * wave((t - 2.6) / 3.0) * on;
    p.ears[0].1 += 0.8 * between(4.0, 4.4, 0.08, t);
    p.ears[1].1 += 0.8 * between(6.1, 6.5, 0.08, t);
    p.tail_turn = swayed(0.035 * on, (t - 2.6) / 6.0, 0.12);
    p.shut = 0.62 * on;
    p
}

fn sleep(t: f32) -> Pose {
    let mut down = flat();
    down.bend[4] = -0.20;
    down.bend[5] = -0.62;
    down.turn = [0.0, 0.05, 0.06, 0.08, 0.14, 0.12];
    down.jaw = -0.20;
    down.ears = [(1.1, 0.0); 2];
    down.tail_turn = [-0.10, -0.24, -0.30, -0.34, -0.36, -0.36];
    down.shut = 1.0;
    let mut low = on_five();
    low.at.y = -0.20;
    low.shut = 0.3;
    let mut p = Pose::among(&[(0.0, even()), (1.0, low), (2.8, down)], t);
    let breath = wave((t - 2.8).max(0.0) / 5.5) * smooth(2.5, 2.8, t);
    p.at.y += 0.007 * breath;
    p.bend[2] += 0.014 * breath;
    p.bend[3] -= 0.014 * breath;
    p.ears[1].0 -= 0.7 * between(5.0, 5.4, 0.08, t);
    p
}
