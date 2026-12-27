//! The cragwing. A nuthatch goes in jerks: a hop and a stop, a look and a
//! stop. It goes down a wall head first, hammers with its whole body from
//! the hips, and spreads its wings and sways at what comes near. In the air
//! it is the other: slow beats, and long glides on stretched skin.

use super::super::brawn::{Gait, Going, Style};
use super::super::frame::{Frame, Pose, Reach, Wing};
use super::super::{lot, smooth};
use super::{Act, Drive, between, tread, wave};
use glam::Vec3;
use std::array::from_fn;

/// Metres for a pace up or down a wall, and the share of it a foot holds.
const CLIMB: (f32, f32) = (0.26, 0.62);

pub(super) fn time(going: &Going, act: Act) -> (f32, f32) {
    match act {
        Act::Walk => (going.stroll.round, 0.0),
        Act::Climb => (going.climbs, 0.0),
        Act::Hammer => (0.5 + 2.8, 0.5),
        Act::Show => (0.5 + 3.2, 0.5),
        Act::Rise => (0.72, 0.0),
        Act::Fly => (going.beats, 0.0),
        Act::Glide => (4.0, 0.0),
        Act::Land => (0.90, 0.0),
        Act::Sleep => (1.8 + 4.2, 1.8),
        _ => (5.6, 0.0),
    }
}

pub(super) fn gone(going: &Going, act: Act, t: f32) -> f32 {
    match act {
        Act::Walk => going.stroll.speed() * t,
        Act::Climb => CLIMB.0 / (CLIMB.1 * going.climbs) * t,
        _ => 0.0,
    }
}

pub(super) fn pose(frame: &Frame, going: &Going, act: Act, t: f32, drive: Drive) -> Pose {
    match act {
        Act::Walk if going.stroll.style == Style::Steps => waddle(frame, &going.stroll, t, drive),
        Act::Walk => hop(frame, &going.stroll, t, drive),
        Act::Climb => climb(frame, going.climbs, t, drive),
        Act::Hammer => hammer(t),
        Act::Show => show(t),
        Act::Rise => rise(going.beats, t),
        Act::Fly => fly(going.beats, t),
        Act::Glide => glide(t),
        Act::Land => land(t),
        Act::Sleep => sleep(t),
        _ => stand(t),
    }
}

/// Folded: the arm back along the flank, the forearm forward, and the long
/// finger laid back over both, out behind the tail.
fn folded() -> Wing {
    let v = Vec3::new;
    Wing {
        ways: [
            v(-0.86, -0.20, 0.30).normalize(),
            v(0.90, -0.30, 0.10).normalize(),
            v(-0.94, 0.28, 0.02).normalize(),
            v(-0.985, 0.02, -0.17).normalize(),
        ],
        face: v(-0.05, 0.45, 0.90).normalize(),
        grasp: (Vec3::ZERO, 0.0),
    }
}

/// Spread, so far raised, swept so far back, and the hand bent so far: 0 is
/// straight.
fn open(raised: f32, swept: f32, bent: f32) -> Wing {
    let way = |up: f32, back: f32| {
        let (s, c) = up.sin_cos();
        Vec3::new(-back, s, c).normalize()
    };
    Wing {
        ways: [
            way(raised * 1.05, 0.38 + swept),
            way(raised * 0.95, -0.42 + swept),
            way(raised * 0.90 - 0.45 * bent, 0.22 + swept + 0.55 * bent),
            way(raised * 0.80 - 0.80 * bent, 0.55 + swept + 0.75 * bent),
        ],
        face: Vec3::new(0.0, raised.cos(), -raised.sin()),
        grasp: (Vec3::ZERO, 0.0),
    }
}

fn even() -> Pose {
    Pose {
        wings: [Some(folded()); 2],
        jaw: -0.05,
        ..Pose::default()
    }
}

/// Which way it looks: held, then somewhere else at once.
fn glance(t: f32, every: f32, many: usize, salt: u64) -> f32 {
    let k = (t / every) as usize;
    let to = |k: usize| {
        if k.is_multiple_of(many) {
            0.0
        } else {
            2.0 * lot(k % many, salt) - 1.0
        }
    };
    to(k) + (to(k + 1) - to(k)) * smooth(every - 0.09, every, t - k as f32 * every)
}

fn stand(t: f32) -> Pose {
    let mut p = even();
    let (aside, up, lean) = (
        glance(t, 0.7, 8, 301),
        glance(t, 0.7, 8, 302),
        glance(t, 1.4, 4, 303),
    );
    p.at.y = -0.012 + 0.003 * wave(t / 1.4);
    p.bend = [-0.06, 0.0, 0.0, -0.02, 0.10 * up, 0.12 * up];
    p.turn = [0.0, 0.0, 0.0, 0.0, 0.45 * aside, 0.60 * aside];
    p.lean[5] = 0.30 * lean;
    p.tail_lift[0] = 0.45 * between(2.1, 2.35, 0.08, t) + 0.35 * between(2.4, 2.6, 0.07, t);
    p
}

/// One foot after the other, rolling from side to side; the head stays where
/// it is until the body has come after it.
fn waddle(frame: &Frame, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let at = t / gait.round;
    let mut p = even();
    for k in 0..2 {
        let foot = tread(at + 0.5 * k as f32, gait.bears);
        p.limbs[k] = foot.reach(frame, k, gait.pace, gait.lift, drive);
    }
    let roll = wave(at - 0.05);
    p.at = Vec3::new(0.0, -0.030 - 0.012 * wave(2.0 * at), -0.035 * roll);
    p.lean = [
        -0.09 * roll,
        0.02 * roll,
        0.03 * roll,
        0.0,
        0.02 * roll,
        0.02 * roll,
    ];
    p.turn = [0.05 * roll, 0.0, -0.03 * roll, 0.0, 0.0, 0.10 * drive.turn];
    let nod = wave(2.0 * at + 0.2);
    p.bend[4] = 0.07 * nod;
    p.bend[5] = -0.07 * nod;
    p.tail_lift[0] = 0.08 * nod;
    p
}

/// The head stays level while the rest is thrown.
fn hop(frame: &Frame, gait: &Gait, t: f32, drive: Drive) -> Pose {
    let at = (t / gait.round).fract();
    let mut p = even();
    let beat = wave(at - 0.02);
    p.bend[0] = 0.04 + 0.04 * beat;
    p.bend[5] = -0.04 - 0.04 * beat;
    p.turn[5] = 0.12 * drive.turn;
    p.tail_lift[0] = 0.15 + 0.12 * beat;
    gait.hopped(frame, at, drive, p)
}

/// One foot high and one low, as on a tree; the head bent back from the wall
/// to see where it goes.
fn climb(frame: &Frame, round: f32, t: f32, drive: Drive) -> Pose {
    let (pace, bears) = CLIMB;
    let at = t / round;
    let mut p = even();
    for k in 0..2 {
        let s = if k == 0 { -1.0 } else { 1.0 };
        p.limbs[k] = tread(at + 0.5 * k as f32, bears).reach(frame, k, pace, 0.075, drive);
        p.limbs[k].ball.z += 0.05 * s;
        p.limbs[k].out = 0.4;
        // It holds with its hands too.
        let grip = 0.5 + 0.5 * wave(at + 0.5 * k as f32 + 0.25);
        let mut wing = folded();
        wing.ways[0] = Vec3::new(-0.70, -0.42 - 0.12 * grip, 0.50).normalize();
        wing.ways[1] = Vec3::new(0.80, -0.46 + 0.20 * grip, 0.10).normalize();
        p.wings[k] = Some(wing);
    }
    let sway = wave(at + 0.05);
    p.at = Vec3::new(-0.02, -0.14 + 0.012 * wave(2.0 * at), -0.02 * sway);
    p.turn = [
        0.07 * sway,
        -0.03 * sway,
        -0.04 * sway,
        0.0,
        0.05 * drive.turn,
        0.0,
    ];
    p.lean[0] = -0.05 * sway;
    p.bend = [0.10, 0.04, 0.02, -0.06, -0.26, -0.18];
    p.turn[5] = 0.30 * wave(0.5 * at.floor() + 0.25) * between(0.0, 1.0, 0.12, at.fract());
    p
}

/// The neck is stiff: it swings on its hips, bill and body in one.
fn hammer(t: f32) -> Pose {
    let mut low = even();
    low.at = Vec3::new(-0.02, -0.03, 0.0);
    low.bend = [0.30, 0.06, 0.04, 0.04, 0.08, 0.06];
    let into = smooth(0.0, 0.5, t);
    let mut p = even().to(&low, into);
    let u = (t - 0.5).max(0.0);
    // Six blows, and then it looks at what it has done.
    let blows = between(0.0, 1.86, 0.06, u);
    let at = (u / 0.31).fract();
    let back = blows * smooth(0.0, 0.62, at) * smooth(1.0, 0.80, at);
    p.bend[0] -= 0.42 * back;
    p.bend[1] -= 0.06 * back;
    p.at.x -= 0.05 * back;
    let look = between(1.95, 2.72, 0.12, u);
    p.bend[4] -= 0.30 * look;
    p.bend[5] -= 0.10 * look;
    p.turn[5] = 0.40 * look * wave(u / 0.8);
    p.lean[5] = 0.35 * look;
    p.tail_lift[0] = -0.3 * back;
    p.shut = 0.55 * blows * smooth(0.80, 0.95, at);
    p
}

/// Wings wide, bill up, swaying from side to side: larger than it is.
fn show(t: f32) -> Pose {
    let into = smooth(0.0, 0.5, t);
    let at = (t - 0.5) / 3.2;
    let sway = wave(at) * smooth(0.3, 0.6, t);
    let mut wide = even();
    wide.at = Vec3::new(-0.02, -0.02, 0.0);
    wide.bend = [-0.24, -0.08, -0.06, -0.04, -0.16, -0.16];
    wide.jaw = 0.34;
    wide.wings = [Some(open(0.34, -0.10, 0.25)); 2];
    let mut p = even().to(&wide, into);
    p.at.z = 0.05 * sway;
    p.lean = [
        0.17 * sway,
        0.05 * sway,
        0.05 * sway,
        0.0,
        -0.08 * sway,
        0.10 * sway,
    ];
    p.turn = [0.0, 0.0, 0.0, 0.0, 0.16 * sway, 0.12 * sway];
    p.jaw += 0.10 * into * wave(4.0 * at);
    p.tail_lift[0] = 0.55 * into;
    // The skin trembles.
    for (k, wing) in p.wings.iter_mut().enumerate() {
        let own = 0.05 * into * wave(8.0 * at + 0.3 * k as f32);
        *wing = wing.map(|w| w.to(&open(0.34 + own * 4.0, -0.10, 0.25), 0.4 * into));
    }
    p
}

/// Its legs as it carries them in the air: back under the tail.
fn drawn_up(p: &mut Pose) {
    for (k, limb) in p.limbs[..2].iter_mut().enumerate() {
        let s = if k == 0 { -1.0 } else { 1.0 };
        *limb = Reach {
            ball: Vec3::new(-0.42, 0.30, -0.06 * s),
            heel: 1.15,
            toes: -0.9,
            held: 1.0,
            ..Reach::default()
        };
    }
}

/// Down on its legs with the wings up; then both at once.
fn rise(beats: f32, t: f32) -> Pose {
    let mut down = even();
    down.at = Vec3::new(-0.02, -0.13, 0.0);
    down.bend = [0.05, 0.0, 0.0, 0.0, -0.08, -0.06];
    down.wings = [Some(open(1.05, -0.05, 0.25)); 2];
    let mut off = even();
    off.at = Vec3::new(0.02, 0.10, 0.0);
    off.bend = [-0.30, 0.0, 0.0, 0.05, 0.10, 0.08];
    off.wings = [Some(open(-0.55, -0.10, 0.0)); 2];
    for limb in &mut off.limbs[..2] {
        limb.ball.x = -0.10;
        limb.heel = 0.8;
    }
    Pose::among(
        &[
            (0.0, even()),
            (0.32, down),
            (0.54, off),
            (0.72, fly(beats, 0.0)),
        ],
        t,
    )
}

/// Down with the skin stretched, up with the hand folded.
fn fly(beats: f32, t: f32) -> Pose {
    let at = t / beats;
    let mut p = even();
    // From below, up to the top at 0.45, and down.
    let raised = 0.20 - 0.72 * (at * std::f32::consts::TAU).cos();
    let bent = 0.75 * between(0.04, 0.44, 0.16, at) + 0.05;
    let swept = 0.12 * wave(at);
    p.wings = [Some(open(raised, swept, bent)); 2];
    // The body goes against the wings.
    let heave = (at * std::f32::consts::TAU).cos();
    p.at.y = 0.055 * heave;
    p.bend = [
        0.10 - 0.05 * heave,
        0.06,
        0.04,
        0.0,
        -0.06 + 0.04 * heave,
        0.04 + 0.03 * heave,
    ];
    p.tail_lift[0] = 0.10 * heave;
    drawn_up(&mut p);
    p
}

fn glide(t: f32) -> Pose {
    let at = t / 4.0;
    let mut p = even();
    let own = |k: f32| 0.05 * wave(at + k) + 0.03 * wave(3.0 * at + k);
    p.wings = [
        Some(open(0.13 + own(0.0), 0.02, 0.06)),
        Some(open(0.13 - own(0.1), 0.02, 0.06)),
    ];
    p.bend = [0.12, 0.06, 0.04, 0.0, -0.02, 0.10 + 0.08 * wave(at)];
    p.turn[4] = 0.22 * wave(at + 0.3);
    p.turn[5] = 0.30 * wave(at + 0.3);
    p.lean[0] = 0.05 * wave(at);
    p.tail_turn = from_fn(|k| if k == 0 { 0.15 * wave(at + 0.5) } else { 0.0 });
    drawn_up(&mut p);
    p
}

/// It stands up in the air, wings before it, and reaches with its feet.
fn land(t: f32) -> Pose {
    let mut brake = even();
    brake.bend = [-0.50, -0.08, 0.0, 0.06, 0.26, 0.24];
    brake.wings = [Some(open(0.95, -0.20, 0.10)); 2];
    brake.tail_lift[0] = -0.7;
    for limb in &mut brake.limbs[..2] {
        limb.ball = Vec3::new(0.16, 0.05, 0.0);
        limb.toes = 0.5;
        limb.heel = -0.4;
        limb.held = 0.6;
    }
    let mut beat = brake;
    beat.wings = [Some(open(-0.05, -0.35, 0.0)); 2];
    let mut down = even();
    down.at.y = -0.12;
    down.bend[0] = 0.08;
    down.wings = [Some(open(0.85, 0.0, 0.5)); 2];
    let keys = [
        (0.0, glide(0.0)),
        (0.26, brake),
        (0.42, beat),
        (0.56, brake),
        (0.68, down),
        (0.90, even()),
    ];
    Pose::among(&keys, t)
}

/// The bill laid back along the spine, and the body let down on the feet.
fn sleep(t: f32) -> Pose {
    let mut down = even();
    down.at = Vec3::new(-0.01, -0.20, 0.0);
    down.bend = [-0.04, 0.0, -0.06, -0.10, -0.26, 0.10];
    down.turn = [0.0, 0.0, 0.10, 0.40, 1.10, 1.25];
    down.lean = [0.0, 0.0, 0.0, 0.0, 0.0, 0.10];
    down.shut = 1.0;
    let mut half = even().to(&down, 0.35);
    half.bend[4] = -0.40;
    let mut p = Pose::among(&[(0.0, even()), (0.7, half), (1.8, down)], t);
    let breath = wave((t - 1.8).max(0.0) / 4.2) * smooth(1.5, 1.8, t);
    p.at.y += 0.006 * breath;
    p.bend[2] += 0.02 * breath;
    p.bend[3] -= 0.02 * breath;
    p
}
