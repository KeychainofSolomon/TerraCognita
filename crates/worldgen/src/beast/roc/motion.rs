//! How the roc holds its limbs, at any moment: standing on all fours, in the
//! leap from its arms, and on the wing.
//!
//! Its wing is a walking limb, as in the great pterosaurs: a short upper
//! arm, a long forearm, a very long hand on whose knuckles it stands, and one
//! finger that carries the long feathers and is folded up behind the elbow.
//!
//! **The launch**, as Habib (2008) set it out for those animals and as
//! vampire bats do it: it crouches; the hind legs push first and tip it
//! forward onto its arms; the arms, which have by far the most muscle, throw
//! it up and on; and once clear of the ground the wings snap open into the
//! first stroke. (Padian and others, 2021, hold that they leapt from the hind
//! legs alone. `flight.rs` reckons both.)
//!
//! All measures are those of `roc.rs`, before it is made great. The right
//! side is meant (z away from the body); the left mirrors it.

use super::super::smooth;
use super::super::wings::{Wings, turn_of};
use super::GREAT;
use crate::gravity::Pull;
use glam::Vec3;

/// Upper arm, forearm, hand, and the finger that is the wing.
pub const ARM: [f32; 4] = [0.42, 0.72, 0.60, 0.55];
/// Thigh, shank, foot: nearly straight under the hip, so that they bear their
/// share without effort.
pub const LEG: [f32; 3] = [0.42, 0.54, 0.24];
/// Where the shoulder and the hip are on the trunk, when that lies level.
const SHOULDER: Vec3 = Vec3::new(0.33, 0.06, 0.125);
const HIP: Vec3 = Vec3::new(-0.25, -0.03, 0.080);
/// Until when the hind feet, and the hands, are on the ground in a launch.
const FEET_LEAVE: f32 = 0.63;
const HANDS_LEAVE: f32 = 0.727;

/// What the roc is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moment {
    Stands,
    /// From 0, standing, to 1, on the wing.
    Launches(f32),
    /// On the wing, its wings and body as they are said to be.
    Flies(Wings),
}

/// Where everything is.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub body: Vec3,
    /// How far the trunk is raised at its front.
    pub pitch: f32,
    /// From the end of the trunk to the nape.
    pub neck: Vec3,
    /// Shoulder, elbow, wrist, knuckles, and the end of the finger.
    pub arm: [Vec3; 5],
    /// Which way the wing's feathers trail from each of the four bones.
    pub trails: [Vec3; 4],
    /// Folded at 0, spread at 1.
    pub open: f32,
    /// How far the long feathers bend, upwards from root to end.
    pub bend: f32,
    /// Hip, knee, heel, and the ball of the foot.
    pub leg: [Vec3; 4],
    /// Toes flat on the ground at 0, shut at 1.
    pub shut: f32,
}

/// Where its shoulders are when it flies, and at the end of a launch.
pub const FLIES: Vec3 = Vec3::new(0.33, 1.10, 0.0);
pub const LAUNCHED: Vec3 = Vec3::new(1.73, 2.457, 0.0);
/// Seconds that a launch takes, from standing to the first stroke: down, a
/// moment's stay, the push, and a throw through the air, slower and slower
/// upwards, as weight has it.
pub const TAKES: f32 = 1.65;
/// How fast it leaves the ground, in measures of this page a second: what its
/// muscle comes to (`Flight::leaps`).
pub const LEAPS: Vec3 = Vec3::new(1.98, 3.17, 0.0);
/// Seconds in the air before the first stroke.
pub const HANGS: f32 = (1.0 - HANDS_LEAVE) * TAKES;

const MANY: usize = 46;
/// Which way the finger lies when it is shut: up along the arm, and back.
const FOLDED: Vec3 = Vec3::new(-0.52, 0.85, 0.10);

impl Held {
    pub fn turned(&self, p: Vec3) -> Vec3 {
        let (s, c) = self.pitch.sin_cos();
        self.body + Vec3::new(p.x * c - p.y * s, p.x * s + p.y * c, p.z)
    }

    fn numbers(&self) -> [f32; MANY] {
        let mut all = [0.0; MANY];
        let points = [self.body, self.neck]
            .into_iter()
            .chain(self.arm)
            .chain(self.trails)
            .chain(self.leg[1..].iter().copied());
        let mut n = 0;
        for v in points {
            all[n..n + 3].copy_from_slice(&v.to_array());
            n += 3;
        }
        all[n..n + 4].copy_from_slice(&[self.pitch, self.open, self.shut, self.bend]);
        all
    }

    fn from_numbers(v: [f32; MANY]) -> Self {
        let at = |k: usize| Vec3::new(v[3 * k], v[3 * k + 1], v[3 * k + 2]);
        let mut h = Self {
            body: at(0),
            neck: at(1),
            arm: [2, 3, 4, 5, 6].map(at),
            trails: [7, 8, 9, 10].map(|k| at(k).normalize_or(-Vec3::X)),
            leg: [Vec3::ZERO, at(11), at(12), at(13)],
            pitch: v[42],
            open: v[43],
            shut: v[44],
            bend: v[45],
        };
        h.leg[0] = h.turned(HIP);
        // Bones keep their lengths, whatever lies between two moments.
        h.arm[0] = h.turned(SHOULDER);
        for (k, long) in ARM.into_iter().enumerate() {
            let way = (h.arm[k + 1] - h.arm[k]).normalize_or(Vec3::Z);
            h.arm[k + 1] = h.arm[k] + way * long;
        }
        for (k, long) in LEG.into_iter().enumerate() {
            let way = (h.leg[k + 1] - h.leg[k]).normalize_or(-Vec3::Y);
            h.leg[k + 1] = h.leg[k] + way * long;
        }
        h
    }

    /// The trunk put where the shoulder has to be.
    fn hung(shoulder: Vec3, pitch: f32, neck: (f32, f32)) -> Self {
        let mut h = Self {
            body: Vec3::ZERO,
            pitch,
            neck: Vec3::new(neck.0, neck.1, 0.0),
            arm: [Vec3::ZERO; 5],
            trails: [-Vec3::X; 4],
            open: 0.0,
            bend: 0.0,
            leg: [Vec3::ZERO; 4],
            shut: 0.0,
        };
        let off = h.turned(SHOULDER);
        h.body = Vec3::new(shoulder.x - off.x, shoulder.y - off.y, 0.0);
        h.arm[0] = h.turned(SHOULDER);
        h.leg[0] = h.turned(HIP);
        h
    }

    /// The hand is on the ground there: the arm bends to reach it.
    fn hands_at(&mut self, ground: Vec3) {
        let hand = Vec3::new(0.10, -0.99, 0.0).normalize();
        let wrist = ground - hand * ARM[2];
        let elbow = bends(
            self.arm[0],
            wrist,
            ARM[0],
            ARM[1],
            Vec3::new(-0.75, 0.10, 0.75),
        );
        let wrist = elbow + (wrist - elbow).normalize() * ARM[1];
        let hand = (ground - wrist).normalize();
        self.arm[1] = elbow;
        self.arm[2] = wrist;
        self.arm[3] = wrist + hand * ARM[2];
    }

    fn feet_at(&mut self, ground: Vec3) {
        let heel = ground + Vec3::new(-0.60, 0.80, 0.0).normalize() * LEG[2];
        let knee = bends(
            self.leg[0],
            heel,
            LEG[0],
            LEG[1],
            Vec3::new(0.95, 0.1, 0.22),
        );
        let heel = knee + (heel - knee).normalize() * LEG[1];
        let foot = (ground - heel).normalize();
        self.leg = [self.leg[0], knee, heel, heel + foot * LEG[2]];
    }

    /// The finger folded up behind the elbow, its feathers along it.
    fn folded(&mut self) {
        let finger = FOLDED.normalize();
        self.arm[4] = self.arm[3] + finger * ARM[3];
        self.trails = [
            Vec3::new(-0.45, -0.88, 0.05),
            Vec3::new(-0.96, -0.22, 0.02),
            Vec3::new(-0.99, -0.08, 0.0),
            Vec3::new(0.85, 0.52, 0.0),
        ]
        .map(Vec3::normalize);
    }

    fn shifted(&mut self, by: Vec3) {
        self.body += by;
        for p in self.arm.iter_mut().chain(&mut self.leg) {
            *p += by;
        }
    }

    fn legs(&mut self, ways: [Vec3; 3]) {
        for k in 0..3 {
            self.leg[k + 1] = self.leg[k] + ways[k].normalize() * LEG[k];
        }
    }

    fn arms(&mut self, ways: [Vec3; 4]) {
        for k in 0..4 {
            self.arm[k + 1] = self.arm[k] + ways[k].normalize() * ARM[k];
        }
    }

    /// On the wing, the shoulder there: its left side (0) or its right (1).
    ///
    /// A stroke runs outward: each bone does what the one before it did a
    /// little earlier, and further. On the way up the wing is drawn in, the
    /// elbow forward and the hand back, so that the air holds it less.
    fn flying(w: &Wings, side: usize, shoulder: Vec3) -> Self {
        let turn = turn_of(w);
        let wave = |late: f32, far: f32| w.power * far * (turn - late).sin();
        let rising = w.power * smooth(-0.3, 0.9, (turn - 0.35).cos());
        let drawn = (0.62 * rising + w.drawn[side] + 0.75 * w.tucks).min(1.0);
        let up = w.bobs / GREAT;
        // The neck takes up what the body does: the eyes stay level.
        let mut h = Self::hung(
            shoulder,
            0.03 + w.noses + 0.06 * w.power * (turn - 1.2).sin(),
            (0.26, 0.03 - 0.7 * up),
        );
        let way = |x: f32, up: f32| {
            let out = (1.0 - x * x).sqrt();
            Vec3::new(x, out * up.sin(), out * up.cos())
        };
        // What carries more is bent up more.
        let air = w.lifts[side] + 0.045 * w.loads;
        let ways = [
            way(
                -0.34 - 0.24 * drawn,
                0.10 + 0.6 * air + wave(0.0, 0.56) - 0.40 * w.tucks,
            ),
            way(
                0.20 + 0.42 * drawn,
                0.10 + 1.1 * air + wave(0.42, 0.57) - 0.95 * w.tucks,
            ),
            way(
                -0.18 - 0.46 * drawn,
                0.06 + 1.6 * air + wave(0.92, 0.62) - 1.25 * w.tucks,
            ),
            way(
                -0.36 - 0.36 * drawn,
                0.12 + 2.2 * air + wave(1.42, 0.68) - 1.30 * w.tucks,
            ),
        ];
        h.arms(ways);
        // On the way down the wing is turned to bite, on the way up to slip.
        let bite = -0.17 * w.power * turn.cos() + 0.5 * air;
        h.trails = [0.3, 0.6, 1.0, 1.4].map(|k| {
            let b = bite * k;
            Vec3::new(-b.cos(), b.sin(), 0.0)
        });
        h.open = 1.0 - 0.12 * drawn;
        // What the feathers carry bends them up, and more on the way down.
        h.bend = 0.13 + 1.2 * w.lifts[side] + 0.13 * w.loads - 0.10 * w.power * (turn - 0.5).cos();
        h.shut = 1.0;
        // Straight out behind, under the tail and out of the wind; they
        // swing after the body.
        let swing = 0.05 * w.power * (turn - 2.0).sin() - 0.5 * w.noses;
        h.legs([
            Vec3::new(-0.90, -0.34 + 0.5 * swing, 0.16),
            Vec3::new(-0.985, -0.15 + swing, -0.03),
            Vec3::new(-0.99, -0.06 + 1.6 * swing, 0.0),
        ]);
        h
    }

    /// How it holds its left side (0) or its right (1).
    pub fn at(moment: Moment, side: usize) -> Self {
        // Where the hands and the feet stand.
        let hands = Vec3::new(0.14, 0.050, 0.44);
        let feet = Vec3::new(-0.44, 0.050, 0.21);
        let grounded = |x: f32, y: f32, pitch: f32, neck: (f32, f32)| {
            let mut h = Self::hung(Vec3::new(x, y, 0.0), pitch, neck);
            h.hands_at(hands);
            h.folded();
            h.feet_at(feet);
            h
        };
        let stands = grounded(0.0, 1.36, 0.50, (0.28, 0.24));
        match moment {
            Moment::Stands => stands,
            Moment::Flies(w) => Self::flying(&w, side, FLIES),
            Moment::Launches(t) => {
                // It sinks down on bent arms and stays there a moment, its
                // head low and forward: all that it gives comes out of this.
                let sinks = grounded(-0.12, 0.98, 0.26, (0.32, 0.03));
                let mut crouches = grounded(-0.17, 0.86, 0.20, (0.33, -0.01));
                crouches.bend = -0.05;
                // The hind legs throw it on to its arms, the arms up.
                let mut tips = grounded(0.13, 1.07, 0.34, (0.31, 0.06));
                tips.shut = 0.1;
                // The arms are straight, the legs thrown out behind.
                let mut vaults = grounded(0.84, 1.54, 0.74, (0.31, 0.10));
                vaults.legs([
                    Vec3::new(-0.72, -0.66, 0.16),
                    Vec3::new(-0.80, -0.58, 0.0),
                    Vec3::new(-0.90, -0.42, 0.0),
                ]);
                vaults.open = 0.10;
                vaults.shut = 0.6;
                // Clear of the ground: the arms go out, the finger unfolds.
                let mut clear = Self::hung(thrown(0.17), 0.62, (0.29, 0.08));
                clear.arms([
                    Vec3::new(-0.55, 0.12, 0.80),
                    Vec3::new(0.10, -0.10, 0.96),
                    Vec3::new(-0.25, -0.12, 0.94),
                    Vec3::new(-0.80, 0.10, 0.55),
                ]);
                clear.trails = [
                    Vec3::new(-0.93, -0.34, 0.0),
                    Vec3::new(-0.93, -0.36, 0.0),
                    Vec3::new(-0.90, -0.40, 0.0),
                    Vec3::new(-0.55, -0.45, -0.60),
                ]
                .map(Vec3::normalize);
                clear.open = 0.62;
                clear.shut = 0.8;
                clear.legs([
                    Vec3::new(-0.70, -0.66, 0.18),
                    Vec3::new(-0.86, -0.50, 0.0),
                    Vec3::new(-0.95, -0.30, 0.0),
                ]);
                let reaches = Wings {
                    stroke: 0.20,
                    ..Wings::STRIKES
                };
                let mut opens = Self::flying(&reaches, side, thrown(0.30));
                opens.pitch = 0.42;
                let strikes = Self::flying(&Wings::STRIKES, side, LAUNCHED);
                let keys = [
                    (0.0, stands),
                    (0.27, sinks),
                    (0.44, crouches),
                    (FEET_LEAVE - 0.03, tips),
                    (HANDS_LEAVE, vaults),
                    (HANDS_LEAVE + 0.17 / TAKES, clear),
                    (HANDS_LEAVE + 0.30 / TAKES, opens),
                    (1.0, strikes),
                ];
                let mut h = through(&keys, t.clamp(0.0, 1.0));
                if t > HANDS_LEAVE {
                    // Nothing holds it now but how it was thrown.
                    let off = thrown((t - HANDS_LEAVE) * TAKES) - h.arm[0];
                    h.shifted(Vec3::new(off.x, off.y, 0.0));
                }
                if t < FEET_LEAVE {
                    h.feet_at(feet);
                }
                if t < HANDS_LEAVE {
                    h.hands_at(hands);
                    let finger = FOLDED.normalize();
                    h.arm[4] = h.arm[3] + finger * ARM[3];
                }
                h
            }
        }
    }
}

/// Where its shoulders are, so many seconds after its hands left the ground.
fn thrown(t: f32) -> Vec3 {
    let falls = 0.5 * Pull::EARTH.get() as f32 / GREAT;
    Vec3::new(0.84, 1.54, 0.0) + LEAPS * t - Vec3::Y * falls * t * t
}

/// Two bones from a place to a place: where the joint between them is, if
/// it bends that way. If it is too far, they lie straight.
pub fn bends(a: Vec3, b: Vec3, first: f32, second: f32, way: Vec3) -> Vec3 {
    let line = b - a;
    let far = line
        .length()
        .clamp((first - second).abs() + 1.0e-3, (first + second) * 0.999);
    let on = line.normalize_or(-Vec3::Y);
    let along = (first * first - second * second + far * far) / (2.0 * far);
    let off = (first * first - along * along).max(0.0).sqrt();
    let side = (way - on * way.dot(on)).normalize_or(on.any_orthonormal_vector());
    a + on * along + side * off
}

/// Through all of them in turn, without a halt at any.
fn through(keys: &[(f32, Held)], t: f32) -> Held {
    let k = keys
        .iter()
        .rposition(|k| k.0 <= t)
        .unwrap_or(0)
        .min(keys.len() - 2);
    let all: Vec<[f32; MANY]> = keys.iter().map(|k| k.1.numbers()).collect();
    let slope = |k: usize, n: usize| {
        if k == 0 || k + 1 == keys.len() {
            let (a, b) = if k == 0 { (0, 1) } else { (k - 1, k) };
            let whole = (all[b][n] - all[a][n]) / (keys[b].0 - keys[a].0);
            return if k == 0 { 0.0 } else { whole };
        }
        // No further than both sides go: it does not swing past.
        let before = (all[k][n] - all[k - 1][n]) / (keys[k].0 - keys[k - 1].0);
        let after = (all[k + 1][n] - all[k][n]) / (keys[k + 1].0 - keys[k].0);
        if before * after <= 0.0 {
            0.0
        } else {
            2.0 * before * after / (before + after)
        }
    };
    let wide = keys[k + 1].0 - keys[k].0;
    let u = ((t - keys[k].0) / wide).clamp(0.0, 1.0);
    let mut out = [0.0; MANY];
    for (n, v) in out.iter_mut().enumerate() {
        let (a, b) = (all[k][n], all[k + 1][n]);
        let (p, q) = (slope(k, n) * wide, slope(k + 1, n) * wide);
        let (u2, u3) = (u * u, u * u * u);
        *v = a * (2.0 * u3 - 3.0 * u2 + 1.0)
            + p * (u3 - 2.0 * u2 + u)
            + b * (3.0 * u2 - 2.0 * u3)
            + q * (u3 - u2);
    }
    Held::from_numbers(out)
}

/// A place along the wing, so many metres out from the shoulder: where, along
/// which bone, which way the feathers trail, and which way is up on it. At
/// the joints one runs over into the next.
pub fn along(h: &Held, far: f32) -> (Vec3, Vec3, Vec3, Vec3) {
    let mut from = 0.0;
    let mut k = 0;
    while k < 3 && far > from + ARM[k] {
        from += ARM[k];
        k += 1;
    }
    let way = |k: usize| (h.arm[k + 1] - h.arm[k]).normalize_or(Vec3::Z);
    let on = far - from;
    let at = h.arm[k] + way(k) * on;
    // The trailing side, blended within a hand's breadth of a joint.
    let near = 0.14;
    let mut trail = h.trails[k];
    if k > 0 && on < near {
        trail = h.trails[k - 1].lerp(trail, 0.5 + 0.5 * smooth(0.0, near, on));
    } else if k < 3 && ARM[k] - on < near {
        trail = h.trails[k + 1].lerp(trail, 0.5 + 0.5 * smooth(0.0, near, ARM[k] - on));
    }
    let bone = way(k);
    let trail = (trail - bone * trail.dot(bone) * (1.0 - h.open)).normalize_or(-Vec3::X);
    let up = trail.cross(bone).normalize_or(Vec3::Y);
    (at, bone, trail, up)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From the first moment to the last no joint jumps, no bone changes its
    /// length, and nothing goes through the ground.
    #[test]
    fn a_launch_is_one_movement() {
        let steps = 400;
        let mut last = Held::at(Moment::Launches(0.0), 1);
        for n in 1..=steps {
            let t = n as f32 / steps as f32;
            let h = Held::at(Moment::Launches(t), 1);
            for (a, b) in h
                .arm
                .iter()
                .chain(&h.leg)
                .zip(last.arm.iter().chain(&last.leg))
            {
                assert!(a.distance(*b) < 0.13, "{t}: {:.3}", a.distance(*b));
                assert!(a.y > 0.02, "{t}: {a}");
            }
            for (k, long) in ARM.into_iter().enumerate() {
                assert!((h.arm[k].distance(h.arm[k + 1]) - long).abs() < 0.01);
            }
            last = h;
        }
        // The hind feet leave before the hands do.
        let feet = Held::at(Moment::Launches(FEET_LEAVE + 0.06), 1);
        assert!(feet.leg[3].y > 0.08 && feet.arm[3].y < 0.12);
    }

    /// A launch runs on into flight, and in two minutes of it nothing jumps:
    /// hard strokes and gentle ones, a circle, a gust.
    #[test]
    fn a_flight_is_one_movement() {
        use super::super::super::{Course, Flier, Shape, Wants};
        let pull = Pull::EARTH;
        let flight = Shape::RocAloft.grown(true, pull).flight(pull, 1.2);
        assert!((thrown(HANGS) - LAUNCHED).length() < 0.01);
        for side in 0..2 {
            let up = Held::at(Moment::Launches(1.0), side);
            let mut f = Flier::launched(flight, pull, 1.2);
            let mut last = Held::at(Moment::Flies(Wings::of(&f)), side);
            for (a, b) in up.arm.iter().zip(&last.arm) {
                assert!((*a - LAUNCHED).distance(*b - FLIES) < 0.03);
            }
            let mut fastest = 0.0f32;
            for n in 1..=3600 {
                f.step(
                    1.0 / 30.0,
                    &Wants {
                        height: 25.0,
                        rising: if n > 1800 { 1.5 } else { 0.0 },
                        course: if n > 1800 {
                            Course::Soars
                        } else {
                            Course::To(0.6)
                        },
                    },
                );
                let h = Held::at(Moment::Flies(Wings::of(&f)), side);
                fastest = fastest.max(h.arm[4].distance(last.arm[4]) * 30.0);
                last = h;
            }
            println!("the end of its hand moves at up to {fastest:.1} a second");
            assert!(fastest < 14.0);
        }
    }
}
