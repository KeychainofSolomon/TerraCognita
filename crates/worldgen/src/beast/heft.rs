//! The weight of the designed beasts, and what their muscles make of it.
//!
//! An act says where every joint is to be. Here the joints are weights on
//! bones of a fixed length, as heavy as the bone, muscle and fat about them
//! (`brawn.rs`): they are pulled down, blown about and thrown by their own
//! going, and muscles draw each to where the act wants it, as hard as they
//! can and no harder. So a tail comes after, ears flap, a wing gives in a
//! gust, a landing goes through the knees; and one whose muscles do nothing
//! falls down where it stands.
//!
//! Nothing holds itself up by its own hair. All that the muscles do together
//! is no more than the legs can push against the ground, the holds bear or
//! the wings press down; and with none of these it falls as a stone does.
//! What is too heavy for its legs goes down on its belly, whatever it wants.
//!
//! This is the one thing about them that is stepped through time and is no
//! formula, for it answers to what happens. It is only for those in sight:
//! where a beast is and what it does never depends on it.

use super::brawn::Brawn;
use super::frame::{BONES, CHEST, EAR, Frame, HEAD, HIPS, JAW, LIMB, NECK, TAIL, TAILS};
use super::motion::{Bone, Rod, joint};
use super::yard::Yard;
use glam::{Quat, Vec2, Vec3};

// The weights: along the back, the tail, the four roots of the limbs, four
// down each limb, and the tips of ears and jaw.
const TAILED: usize = 7;
const ROOT: usize = TAILED + TAILS;
const DOWN: usize = ROOT + 4;
const EARS: usize = DOWN + 16;
const CHIN: usize = EARS + 2;
const POINTS: usize = CHIN + 1;

const STEP: f32 = 1.0 / 120.0;
/// How quickly legs bring the whole of a body to where it is to be.
const WHOLE: f32 = 21.0;
/// What the limbs, the neck and the tail are fixed to.
const TRUNK: [usize; 8] = [0, 1, 2, 3, ROOT, ROOT + 1, ROOT + 2, ROOT + 3];

/// How a joint is moved: how quick its muscles are, how much the wind takes
/// hold of it, how thick it is where it lies on something, and how easily
/// its neighbours move it.
#[derive(Clone, Copy, Debug)]
struct Joint {
    quick: f32,
    sail: f32,
    thick: f32,
    /// How high it is when the beast stands.
    rests: f32,
    light: f32,
    /// Kilograms; and how hard its muscles can throw it, in m/s².
    mass: f32,
    throws: f32,
}

#[derive(Clone, Debug)]
pub struct Body {
    at: [Vec3; POINTS],
    was: [Vec3; POINTS],
    /// Where the act wanted them last, and when that was.
    wanted: [Vec3; POINTS],
    told: f32,
    /// How firmly each foot stands, or hand holds.
    firm: [f32; 4],
    /// How far from where the act has it each foot came down.
    plants: [Vec3; 4],
    /// What its muscles do, from 0, nothing, to 1.
    tone: f32,
    started: bool,
}

impl Default for Body {
    fn default() -> Self {
        Self {
            at: [Vec3::ZERO; POINTS],
            was: [Vec3::ZERO; POINTS],
            wanted: [Vec3::ZERO; POINTS],
            told: 0.0,
            firm: [0.0; 4],
            plants: [Vec3::ZERO; 4],
            tone: 1.0,
            started: false,
        }
    }
}

/// How the body goes after the act, the same for whatever has bones. All that
/// is to be tried out about it by eye is here and nowhere else. 1 is as it
/// was first reckoned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    /// How hard muscles draw each part to its place in the body.
    pub muscles: f32,
    /// How hard the legs draw the whole of it to where it is to be.
    pub legs: f32,
    /// How far one bone of the back may turn on the last beyond the act.
    pub spine: f32,
    /// How much hangs and swings by itself.
    pub loose: f32,
}

impl Tuning {
    /// As the owner has set it.
    pub const SET: Tuning = Tuning {
        muscles: 1.15,
        legs: 1.15,
        spine: 1.0,
        loose: 1.0,
    };
}

/// What works on it.
pub struct Works<'a> {
    pub yard: &'a Yard,
    pub tuning: Tuning,
    /// What its muscles do.
    pub tone: f32,
    /// Whether it hangs on the side of a crag.
    pub hangs: bool,
    /// What holds or wings bear of it, in newtons.
    pub borne: f32,
    /// The bodies of others that are near, piece by piece, and how heavy
    /// each of those is altogether.
    pub others: &'a [(Rod, f32)],
}

/// Between which joints each bone lies.
fn ends(bone: usize) -> (usize, usize) {
    match bone {
        0..=HEAD => (bone, bone + 1),
        JAW => (HEAD, CHIN),
        EAR..TAIL => (HEAD, EARS + bone - EAR),
        TAIL..LIMB => {
            let on = TAILED + bone - TAIL;
            (if bone == TAIL { 0 } else { on - 1 }, on)
        }
        _ => {
            let (limb, n) = ((bone - LIMB) / 4, (bone - LIMB) % 4);
            let on = DOWN + 4 * limb + n;
            (if n == 0 { ROOT + limb } else { on - 1 }, on)
        }
    }
}

/// How thick a body is about a joint.
fn thick(frame: &Frame, k: usize) -> f32 {
    match k {
        0..=5 => frame.girth[k],
        6 => 0.02,
        TAILED..ROOT => frame.thick[k - TAILED + 1],
        ROOT..DOWN => 0.10,
        DOWN..EARS if frame.winged && k >= DOWN + 8 => 0.02,
        DOWN..EARS => [0.07, 0.04, 0.02, 0.015][(k - DOWN) % 4],
        _ => 0.01,
    }
}

fn joints(frame: &Frame, tuning: Tuning) -> [Joint; POINTS] {
    let brawn: &Brawn = &frame.brawn;
    let throws = brawn.throws(frame);
    let (mut mass, mut most) = ([0.0f32; POINTS], [0.0f32; POINTS]);
    for (bone, (on, throws)) in brawn.on.iter().zip(throws).enumerate() {
        let (a, b) = ends(bone);
        mass[a] += 0.5 * on;
        mass[b] += 0.5 * on;
        // What is thrown from the hip is all of the leg, foot and all.
        let hip = bone >= LIMB && !(bone - LIMB).is_multiple_of(4);
        most[b] = if hip { throws.max(most[a]) } else { throws };
    }
    most[0] = throws[0];
    // Hips and shoulders carry a part of the trunk.
    for (limb, on) in [(0, 0), (1, 0), (2, CHEST), (3, CHEST)] {
        let part = 0.18 * mass[on];
        mass[ROOT + limb] += part;
        mass[on] -= part;
        most[ROOT + limb] = throws[on];
    }
    // The heavier a body the slower it is, all of it.
    let pace = (70.0 / brawn.mass).powf(1.0 / 6.0) * tuning.muscles.max(0.05).sqrt();
    std::array::from_fn(|k| {
        let mass = mass[k].max(0.002 * brawn.mass);
        // How easily its neighbours move it: between the truth and all alike,
        // or the bones would need a hundred rounds to come to rest.
        let light = (0.02 * brawn.mass / mass).sqrt();
        let (quick, wind) = match k {
            0..=3 => (32.0, 0.030),
            4 => (24.0, 0.015),
            5 => (21.0, 0.015),
            6 => (19.0, 0.010),
            TAILED..ROOT => {
                let t = (k - TAILED) as f32 / (TAILS - 1) as f32;
                (15.0 - 8.0 * t, 0.015)
            }
            ROOT..DOWN => (32.0, 0.010),
            DOWN..EARS => {
                let (limb, n) = ((k - DOWN) / 4, (k - DOWN) % 4);
                if frame.winged && limb >= 2 {
                    let quick = [27.0, 21.0, 15.0, 11.0][n];
                    // A quarter of the wing on each, and more out where it is wide.
                    let part = [0.15, 0.25, 0.35, 0.25][n] * 0.5 * brawn.wing;
                    (quick, part)
                } else {
                    (34.0, 0.010)
                }
            }
            EARS..CHIN => (15.0, 0.012),
            _ => (30.0, 0.0),
        };
        Joint {
            quick: quick * pace,
            // Half the air's weight against the wind it stops.
            sail: 0.6 * wind / mass,
            thick: thick(frame, k),
            rests: if let DOWN..EARS = k {
                let (limb, n) = ((k - DOWN) / 4, (k - DOWN) % 4);
                frame.to[LIMB + 4 * limb + n].y
            } else {
                0.0
            },
            light,
            mass,
            // Ears are gristle, and hold themselves.
            throws: most[k].clamp(40.0, 400.0) * tuning.muscles,
        }
    })
}

/// Which joints are how far apart: `stiff` ones exactly, the others no
/// nearer than that.
fn bones_of(frame: &Frame) -> Vec<(usize, usize, f32, bool)> {
    let rest = points(frame, &frame.stand(&frame.at_rest()));
    let mut out = Vec::new();
    let mut tie = |a: usize, b: usize, share: f32, stiff: bool| {
        out.push((a, b, rest[a].distance(rest[b]) * share, stiff));
    };
    for k in 0..6 {
        tie(k, k + 1, 1.0, true);
    }
    // A joint of the back gives so far and no further, whatever pulls at it:
    // the neck most, the trunk little.
    for (k, gives) in [0.65f32, 0.65, 0.75, 1.15, 1.25].into_iter().enumerate() {
        let (a, b) = (rest[k + 1] - rest[k], rest[k + 2] - rest[k + 1]);
        let bent = (a.angle_between(b) + gives).min(2.6);
        let least =
            a.length_squared() + b.length_squared() + 2.0 * a.length() * b.length() * bent.cos();
        tie(
            k,
            k + 2,
            least.max(0.0).sqrt() / rest[k].distance(rest[k + 2]),
            false,
        );
    }
    tie(0, 3, 0.80, false);
    for (hind, on) in [(0, [0, 1]), (2, [CHEST, CHEST + 1])] {
        tie(ROOT + hind, ROOT + hind + 1, 1.0, true);
        for side in 0..2 {
            for k in on {
                tie(ROOT + hind + side, k, 1.0, true);
            }
        }
    }
    tie(ROOT, ROOT + 2, 0.85, false);
    tie(ROOT + 1, ROOT + 3, 0.85, false);
    tie(0, TAILED, 1.0, true);
    for k in TAILED..ROOT - 1 {
        tie(k, k + 1, 1.0, true);
    }
    for limb in 0..4 {
        tie(ROOT + limb, DOWN + 4 * limb, 1.0, true);
        for n in 0..3 {
            tie(DOWN + 4 * limb + n, DOWN + 4 * limb + n + 1, 1.0, true);
        }
        if !(frame.winged && limb >= 2) {
            // Nor do the joints of a foot fold back on themselves.
            tie(DOWN + 4 * limb, DOWN + 4 * limb + 2, 0.50, false);
            tie(DOWN + 4 * limb + 1, DOWN + 4 * limb + 3, 0.88, false);
        }
        // A knee does not fold quite shut.
        tie(ROOT + limb, DOWN + 4 * limb + 1, 0.45, false);
    }
    for k in EARS..POINTS {
        tie(HEAD, k, 1.0, true);
        // An ear stays off the snout, and a jaw may shut.
        tie(HEAD + 1, k, if k < CHIN { 0.8 } else { 0.2 }, false);
    }
    out
}

/// Where the joints are when the bones stand so.
fn points(frame: &Frame, bones: &[Bone; BONES]) -> [Vec3; POINTS] {
    let end = |b: usize| bones[b].at + bones[b].turn * (frame.to[b] - frame.from[b]);
    std::array::from_fn(|k| match k {
        0..=5 => bones[k].at,
        6 => end(HEAD),
        TAILED..ROOT => end(TAIL + k - TAILED),
        ROOT..DOWN => bones[LIMB + 4 * (k - ROOT)].at,
        DOWN..EARS => end(LIMB + k - DOWN),
        EARS..CHIN => end(EAR + k - EARS),
        _ => end(JAW),
    })
}

impl Body {
    /// Throws it, at a place on it, with so many newton seconds.
    pub fn shove(&mut self, frame: &Frame, on: Vec3, with: Vec3) {
        for (at, was) in self.at.iter().zip(&mut self.was) {
            let near = (-at.distance_squared(on) / 0.16).exp();
            *was -= with / frame.brawn.mass * (0.6 + 1.8 * near) * STEP;
        }
    }

    /// Its back, tail and limbs, as others come up against them; if it was
    /// there a moment ago.
    pub fn rods(&self, frame: &Frame, now: f32) -> Vec<(Rod, f32)> {
        if !self.started || !(0.0..0.4).contains(&(now - self.told).abs()) {
            return Vec::new();
        }
        let tailed = |bone: &usize| frame.tailed || !(TAIL..LIMB).contains(bone);
        (0..BONES)
            .filter(|bone| !(JAW..TAIL).contains(bone))
            .filter(tailed)
            .map(|bone| {
                let (a, b) = ends(bone);
                let rod = Rod {
                    bone,
                    from: self.at[a],
                    to: self.at[b],
                    thick: (thick(frame, a), thick(frame, b)),
                };
                (rod, frame.brawn.mass)
            })
            .collect()
    }

    /// The middle of its trunk.
    pub fn trunk(&self) -> Vec3 {
        self.at[2]
    }

    /// Takes the bones as the act wants them in the world, and gives them as
    /// they are.
    pub fn follow(
        &mut self,
        frame: &Frame,
        want: &[Bone; BONES],
        now: f32,
        works: &Works,
    ) -> [Bone; BONES] {
        let to = points(frame, want);
        let since = now - self.told;
        let far = self.wanted[0].distance(to[0]);
        if !self.started || !(0.0..0.4).contains(&since) || far > 1.5 {
            *self = Self {
                at: to,
                was: to,
                wanted: to,
                told: now,
                started: true,
                tone: works.tone,
                ..Self::default()
            };
        }
        let steps = ((now - self.told) / STEP) as usize;
        if steps > 0 {
            let from = self.wanted;
            let long = steps as f32 * STEP;
            let joints = joints(frame, works.tuning);
            let ties = &frame.ties;
            // The air is asked for at every joint: one wing may be out in the
            // wind and the other behind a crag.
            let air: [Vec3; POINTS] = std::array::from_fn(|k| works.yard.air(self.at[k], now));
            let speed: [Vec3; POINTS] = std::array::from_fn(|k| (to[k] - from[k]) / long);
            for n in 1..=steps {
                let t = n as f32 / steps as f32;
                let aim: [Vec3; POINTS] = std::array::from_fn(|k| from[k].lerp(to[k], t));
                self.step(frame, &joints, ties, &aim, &speed, &air, works);
            }
            self.wanted = to;
            self.told += long;
        }
        self.bones(frame, want, &to, works.tuning)
    }

    #[allow(clippy::too_many_arguments)]
    fn step(
        &mut self,
        frame: &Frame,
        joints: &[Joint; POINTS],
        ties: &[(usize, usize, f32, bool)],
        aim: &[Vec3; POINTS],
        speed: &[Vec3; POINTS],
        air: &[Vec3; POINTS],
        works: &Works,
    ) {
        // It takes a moment to go limp, and longer to come to.
        let pace = if works.tone < self.tone { 9.0 } else { 1.6 };
        self.tone += (works.tone - self.tone) * (pace * STEP).min(1.0);
        let down = works.yard.pull.get() as f32;
        // What stands is where the ground or a hold is.
        for (limb, firm) in self.firm.iter_mut().enumerate() {
            let winged = frame.winged && limb >= 2;
            let on = DOWN + 4 * limb + if winged { 1 } else { 2 };
            let low = !winged && aim[on].y < joints[on].rests + 0.03;
            let stands = speed[on].length() < 0.35 && (low || works.hangs) && self.tone > 0.5;
            let to = if stands { 1.0 } else { 0.0 };
            if stands && *firm < 0.05 {
                // It stands where it came down, and not where it was meant to.
                self.plants[limb] = (self.at[on] - aim[on]).with_y(0.0);
            }
            *firm += (to - *firm) * (22.0 * STEP);
            // While it bears it is set right, by a little at a time.
            let off = self.plants[limb];
            self.plants[limb] = off - off.clamp_length_max(0.6 * STEP);
        }
        self.leash(joints, aim);
        // The whole of it, by where its middle is and is to be. That is moved
        // by the legs, the holds or the wings, as far as there are any under
        // it; with none of them it flies on as it was thrown.
        let mass: f32 = joints.iter().map(|j| j.mass).sum();
        let middle = |of: &dyn Fn(usize) -> Vec3| {
            (0..POINTS).map(|k| of(k) * joints[k].mass).sum::<Vec3>() / mass
        };
        let v: [Vec3; POINTS] = std::array::from_fn(|k| (self.at[k] - self.was[k]) / STEP);
        let (is, goes) = (middle(&|k| self.at[k]), middle(&|k| v[k]));
        let (to, on) = (middle(&|k| aim[k]), middle(&|k| speed[k]));
        let most = self.stands(frame, joints, aim, speed, works) / mass * self.tone;
        let whole = WHOLE * works.tuning.legs.max(0.05).sqrt();
        let borne = (to - is) * whole * whole + (on - goes) * 2.0 * whole + Vec3::Y * down;
        let borne = borne.clamp_length_max(most);
        // And its shape, by its muscles, wherever that middle is: each part
        // is held to its place in the body, and carried with it.
        let mut pushes: [Vec3; POINTS] = std::array::from_fn(|k| {
            let j = &joints[k];
            let off = (aim[k] - to) - (self.at[k] - is);
            let slow = (speed[k] - on) - (v[k] - goes);
            // What is carried far out sags a little.
            let carried = match k {
                _ if TRUNK.contains(&k) => 1.0,
                0..TAILED => 0.93,
                _ => 0.8,
            };
            let carried = 1.0 - (1.0 - carried) * works.tuning.loose;
            let pull = off * j.quick * j.quick + slow * 1.35 * j.quick + borne * carried;
            pull.clamp_length_max(j.throws) * self.tone
        });
        // Muscles only pull one part against another: what they do together
        // is what the ground gives, and the trunk is what they pull on.
        let left = borne * self.tone - middle(&|k| pushes[k]);
        let trunk: f32 = TRUNK.iter().map(|k| joints[*k].mass).sum();
        for k in TRUNK {
            pushes[k] += left * mass / trunk;
        }
        for k in 0..POINTS {
            let j = &joints[k];
            let v = v[k];
            let gust = air[k] - v * 0.25;
            let push = pushes[k] + gust * gust.length() * j.sail - Vec3::Y * down;
            // What is limp has no spring in it.
            let v = v * (1.0 - 2.5 * STEP * (1.0 - self.tone));
            let next = self.at[k] + (v + push * STEP) * STEP;
            self.was[k] = self.at[k];
            self.at[k] = next;
        }
        let light: [f32; POINTS] = std::array::from_fn(|k| {
            let limb = k.wrapping_sub(DOWN) / 4;
            if !(DOWN..EARS).contains(&k) || !self.holds(frame, k) {
                return joints[k].light;
            }
            joints[k].light * (1.0 - self.firm[limb]).max(0.0)
        });
        for _ in 0..7 {
            for (k, aim) in aim.iter().enumerate().take(EARS).skip(DOWN) {
                if self.holds(frame, k) {
                    let limb = (k - DOWN) / 4;
                    let firm = self.firm[limb];
                    let to = *aim + self.plants[limb];
                    self.at[k] = self.at[k].lerp(to, firm * firm);
                }
            }
            for (a, b, long, stiff) in ties {
                let d = self.at[*b] - self.at[*a];
                let far = d.length();
                let all = light[*a] + light[*b];
                if far < 1e-5 || all < 1e-4 || (!stiff && far > *long) {
                    continue;
                }
                let off = d * ((far - long) / far / all);
                self.at[*a] += off * light[*a];
                self.at[*b] -= off * light[*b];
            }
            for k in 0..POINTS {
                self.lies(k, joints[k].thick, aim[k], works.yard);
            }
        }
        if !works.others.is_empty() {
            for (k, joint) in joints.iter().enumerate().take(EARS) {
                self.gives(k, joint.thick, mass, works.others);
            }
        }
    }

    /// Two bodies are not in one place: each gives way, the lighter more,
    /// and by a little at a time, for flesh is soft.
    fn gives(&mut self, k: usize, thick: f32, mass: f32, others: &[(Rod, f32)]) {
        for (rod, other) in others {
            let (core, half) = rod.near(self.at[k]);
            let off = self.at[k] - core;
            let room = thick + half;
            let far = off.length();
            if far >= room {
                continue;
            }
            let share = other / (other + mass);
            let by = off.normalize_or(Vec3::Y) * (room - far) * share * 0.25;
            self.at[k] += by;
            self.was[k] += by * 0.8;
        }
    }

    /// What goes on its own legs does not lose its way by more than a step:
    /// the rest is taken from where it is, and not from how it goes.
    fn leash(&mut self, joints: &[Joint; POINTS], aim: &[Vec3; POINTS]) {
        if self.tone < 0.9 {
            return;
        }
        let mass: f32 = joints.iter().map(|j| j.mass).sum();
        let off = (0..POINTS)
            .map(|k| (self.at[k] - aim[k]) * joints[k].mass)
            .sum::<Vec3>()
            / mass;
        let flat = off.with_y(0.0);
        let far = flat - flat.clamp_length_max(0.30);
        for (at, was) in self.at.iter_mut().zip(&mut self.was) {
            *at -= far;
            *was -= far;
        }
    }

    /// All it can push against, in newtons: each foot that is down, a tail it
    /// leans on, and what bears it otherwise.
    fn stands(
        &self,
        frame: &Frame,
        joints: &[Joint; POINTS],
        aim: &[Vec3; POINTS],
        speed: &[Vec3; POINTS],
        works: &Works,
    ) -> f32 {
        let down = |k: usize, near: f32| {
            aim[k].y < joints[k].thick + near
                && speed[k].y.abs() < 0.8
                && self.at[k].y < aim[k].y + 0.12
        };
        let feet = (0..4)
            .filter(|limb| !(frame.winged && *limb >= 2))
            .filter(|limb| {
                let on = DOWN + 4 * limb + 2;
                let hand = *limb >= 2 && frame.brawn.on_two();
                !hand && aim[on].y < joints[on].rests + 0.03 && self.at[on].y < aim[on].y + 0.12
            })
            .map(|limb| frame.brawn.push[limb])
            .sum::<f32>();
        let tail = if (TAILED + 1..ROOT).any(|k| down(k, 0.05)) {
            frame.brawn.props
        } else {
            0.0
        };
        feet + tail + works.borne
    }

    /// Whether a joint is one of those that stand still with its foot.
    fn holds(&self, frame: &Frame, k: usize) -> bool {
        let (limb, n) = ((k - DOWN) / 4, (k - DOWN) % 4);
        if frame.winged && limb >= 2 {
            n == 1
        } else {
            n >= 1
        }
    }

    /// Nothing goes into the ground or a crag, unless that is where the act
    /// has it; and what lies on something rubs.
    fn lies(&mut self, k: usize, thick: f32, aim: Vec3, yard: &Yard) {
        let least = thick.min(aim.y.max(0.0));
        if self.at[k].y < least {
            self.at[k].y = least;
            let slow = self.was[k].distance(self.at[k]) < 0.12 * STEP;
            let rub = if slow && self.tone < 0.5 { 1.0 } else { 0.35 };
            self.was[k] = self.was[k].lerp(self.at[k], rub);
        }
        for crag in &yard.crags {
            let p = self.at[k];
            let far = Vec2::new(p.x, p.z).distance_squared(crag.at);
            if far > (crag.edge() + 0.3).powi(2) {
                continue;
            }
            if let Some((deep, out)) = crag.within(p) {
                let allowed = crag.within(aim).map_or(0.0, |w| w.0);
                self.at[k] += out * (deep - allowed).max(0.0);
                self.was[k] = self.was[k].lerp(self.at[k], 0.35);
            }
        }
    }

    /// The bones between the joints: each turned from where the act has it
    /// by as much as its joints are off.
    fn bones(
        &self,
        frame: &Frame,
        want: &[Bone; BONES],
        to: &[Vec3; POINTS],
        tuning: Tuning,
    ) -> [Bone; BONES] {
        // A little on from the last step, to where they are by now.
        let p = &self.at;
        let mut out = *want;
        let swing = |was: Vec3, is: Vec3| {
            let (a, b) = (was.normalize_or(Vec3::X), is.normalize_or(Vec3::X));
            Quat::from_rotation_arc(a, b)
        };
        // Back: and how far hips and shoulders are rolled over.
        let rolled = |a: usize, b: usize, l: usize| {
            let axis = (p[b] - p[a]).normalize_or(Vec3::X);
            let by = swing(to[b] - to[a], p[b] - p[a]);
            let flat =
                |v: Vec3| (v - axis * v.dot(axis)).normalize_or(axis.any_orthonormal_vector());
            let was = flat(by * (to[l + 1] - to[l]));
            let is = flat(p[l + 1] - p[l]);
            axis.dot(was.cross(is)).atan2(was.dot(is))
        };
        let (hips, chest) = (rolled(0, 1, ROOT), rolled(3, 4, ROOT + 2));
        // The short way between the two.
        let chest = hips + (chest - hips + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        for k in HIPS..=HEAD {
            let share = [0.0, 0.33, 0.67, 1.0, 0.8, 0.6][k];
            let is = p[k + 1] - p[k];
            let roll = hips + (chest - hips) * share;
            out[k] = Bone {
                at: p[k],
                turn: Quat::from_axis_angle(is.normalize_or(Vec3::X), roll)
                    * swing(to[k + 1] - to[k], is)
                    * want[k].turn,
            };
        }
        // However hard it is thrown, one bone of the back does not turn on the
        // last by more than this beyond what is asked of it.
        for k in HIPS + 1..=HEAD {
            let on = out[k - 1].turn;
            let asked = want[k - 1].turn.inverse() * want[k].turn;
            let is = on.inverse() * out[k].turn;
            let over = is.angle_between(asked);
            let most = if k < NECK { 0.55 } else { 0.75 } * tuning.spine;
            if over > most {
                out[k].turn = on * asked.slerp(is, most / over);
                out[k].at = out[k - 1].at + on * (frame.from[k] - frame.from[k - 1]);
            }
        }
        let put =
            |on: &Bone, k: usize, bone: usize| on.at + on.turn * (frame.from[bone] - frame.from[k]);
        for (bone, tip) in [(EAR, EARS), (EAR + 1, EARS + 1)] {
            let at = put(&out[HEAD], HEAD, bone);
            let rest = out[HEAD].turn * want[HEAD].turn.inverse() * (to[tip] - want[bone].at);
            out[bone] = Bone {
                at,
                turn: swing(rest, p[tip] - at)
                    * out[HEAD].turn
                    * want[HEAD].turn.inverse()
                    * want[bone].turn,
            };
        }
        // A jaw is a hinge, and so is a beak: it opens and shuts, and does not
        // go aside, however it is thrown.
        {
            let skull = out[HEAD].turn;
            let at = put(&out[HEAD], HEAD, JAW);
            let within = |v: Vec3, of: Quat| (of.inverse() * v).with_z(0.0).normalize_or(Vec3::X);
            let asked = within(to[CHIN] - want[JAW].at, want[HEAD].turn);
            let is = within(p[CHIN] - at, skull);
            let open = asked.cross(is).z.atan2(asked.dot(is)).clamp(-0.30, 0.12);
            out[JAW] = Bone {
                at,
                turn: skull
                    * Quat::from_rotation_z(open)
                    * want[HEAD].turn.inverse()
                    * want[JAW].turn,
            };
        }
        let mut at = put(&out[HIPS], HIPS, TAIL);
        for k in 0..TAILS {
            let bone = TAIL + k;
            let tip = p[TAILED + k];
            let turn = swing(to[TAILED + k] - want[bone].at, tip - at) * want[bone].turn;
            out[bone] = Bone { at, turn };
            at += turn * (frame.to[bone] - frame.from[bone]);
        }
        for limb in 0..4 {
            let (first, down) = (LIMB + 4 * limb, DOWN + 4 * limb);
            let on = frame.root(limb);
            let hip = put(&out[on], on, first);
            let firm = self.firm[limb] * self.firm[limb];
            // To where it stands, over a knee where the weights have it.
            let hock = p[down + 1].lerp(to[down + 1] + self.plants[limb], firm);
            let long = (frame.long(first), frame.long(first + 1));
            let (knee, hock) = joint(hip, hock, long, p[down] - hip.lerp(hock, 0.5));
            let ends = [knee, hock, p[down + 2], p[down + 3]];
            let mut at = hip;
            for n in 0..4 {
                let bone = first + n;
                let was = to[down + n] - want[bone].at;
                let is = if n < 2 {
                    ends[n] - at
                } else {
                    let free = ends[n] - p[down + n - 1];
                    let firm = if frame.winged && limb >= 2 { 0.0 } else { firm };
                    free.lerp(was, firm)
                };
                let turn = swing(was, is) * want[bone].turn;
                out[bone] = Bone { at, turn };
                at += turn * (frame.to[bone] - frame.from[bone]);
            }
        }
        out
    }
}

/// What a frame keeps of this, so that it is reckoned once.
pub(super) fn ties(frame: &Frame) -> Vec<(usize, usize, f32, bool)> {
    bones_of(frame)
}

#[cfg(test)]
mod tests {
    use super::super::acts::{Act, Drive, Kind};
    use super::*;
    use crate::gravity::Pull;

    fn open(wind: f32) -> Yard {
        Yard {
            crags: Vec::new(),
            reach: 20.0,
            pull: Pull::EARTH,
            wind: Vec2::new(0.0, wind),
            land: None,
        }
    }

    /// One act for so long, with the wind and the tone as they are told, and
    /// how far each joint is from where it is wanted at the end.
    fn after(
        kind: Kind,
        act: Act,
        seconds: f32,
        wind: f32,
        tone: f32,
        shove: f32,
    ) -> (Vec<f32>, [Vec3; POINTS], f32) {
        under(Pull::EARTH.get(), kind, act, seconds, wind, tone, shove)
    }

    fn under(
        pull: f64,
        kind: Kind,
        act: Act,
        seconds: f32,
        wind: f32,
        tone: f32,
        shove: f32,
    ) -> (Vec<f32>, [Vec3; POINTS], f32) {
        let beast = kind.made(true);
        let frame = beast.frame.as_ref().expect("bones");
        let yard = Yard {
            pull: Pull(pull),
            ..open(wind)
        };
        let going = frame.brawn.going(pull as f32);
        let (mut body, mut most) = (Body::default(), 0.0f32);
        let mut off = Vec::new();
        for n in 0..(seconds * 60.0) as usize {
            let now = n as f32 / 60.0;
            let (want, _) = kind.moved(frame, &going, act, now, Drive::AHEAD);
            if n == 30 && shove > 0.0 {
                body.shove(frame, body.at[2], Vec3::Z * shove);
            }
            let works = Works {
                yard: &yard,
                tuning: Tuning::SET,
                tone: if now < 0.4 { 1.0 } else { tone },
                hangs: false,
                borne: 0.0,
                others: &[],
            };
            let is = body.follow(frame, &want, now, &works);
            assert!(is.iter().all(|b| b.at.is_finite() && b.turn.is_finite()));
            let to = points(frame, &want);
            off = (0..POINTS).map(|k| body.at[k].distance(to[k])).collect();
            most = most.max(off[2]);
        }
        (off, body.at, most)
    }

    /// Standing in still air it stands as it is told, but for the sag of
    /// what hangs.
    #[test]
    fn it_can_carry_itself() {
        for kind in Kind::ALL {
            let (off, ..) = after(kind, Act::Stand, 2.0, 0.0, 1.0, 0.0);
            println!("{kind:?}: {:.3?}", off);
            assert!(off[..7].iter().all(|o| *o < 0.06), "{kind:?}: {off:.3?}");
            assert!(off.iter().all(|o| *o < 0.13), "{kind:?}: {off:.3?}");
        }
    }

    /// With no strength in it, it falls, and lies still, in one piece.
    #[test]
    fn it_falls_when_it_goes_limp() {
        for kind in Kind::ALL {
            let beast = kind.made(true);
            let frame = beast.frame.as_ref().expect("bones");
            let (_, stood, _) = after(kind, Act::Stand, 0.4, 0.0, 1.0, 0.0);
            let (_, a, _) = after(kind, Act::Stand, 5.0, 0.0, 0.0, 0.0);
            let (_, b, _) = after(kind, Act::Stand, 5.5, 0.0, 0.0, 0.0);
            let high = |p: &[Vec3; POINTS]| p[..6].iter().map(|p| p.y).sum::<f32>() / 6.0;
            assert!(
                // What lies low has not far to fall.
                high(&a) < 0.55 * high(&stood) + 0.02,
                "{kind:?} stands on: {} {}",
                high(&a),
                high(&stood)
            );
            let still = (0..POINTS).map(|k| a[k].distance(b[k])).fold(0.0, f32::max);
            assert!(still < 0.12, "{kind:?} does not come to rest: {still}");
            for (p, q, long, stiff) in &frame.ties {
                let far = b[*p].distance(b[*q]);
                assert!(
                    !stiff || (far - long).abs() < 0.06 * long + 0.01,
                    "{kind:?} {p} {q}: {far} {long}"
                );
            }
        }
    }

    /// The same shove moves the heavy one less; and wind takes hold of a
    /// wing and hardly of a trunk.
    #[test]
    fn weight_and_sail_tell() {
        let moved = |kind: Kind| after(kind, Act::Stand, 1.5, 0.0, 1.0, 300.0).2;
        let [leopard, leaper, cragwing] =
            [Kind::BurrowLeopard, Kind::CrocLeaper, Kind::Cragwing].map(moved);
        println!("shoved {leopard:.3} {leaper:.3} {cragwing:.3}");
        assert!(cragwing > 1.5 * leopard && cragwing > 1.5 * leaper);
        let blown = |wind: f32| after(Kind::Cragwing, Act::Show, 2.0, wind, 1.0, 0.0).1;
        let (still, windy) = (blown(0.0), blown(12.0));
        let tip = DOWN + 4 * 3 + 3;
        let (wing, trunk) = (windy[tip].distance(still[tip]), windy[1].distance(still[1]));
        println!("blown: wing {wing:.3}, trunk {trunk:.3}");
        assert!(wing > 3.0 * trunk && wing > 0.035);
    }

    /// Run at another number of pictures a second it comes out the same.
    #[test]
    fn it_does_not_mind_how_often_it_is_asked() {
        let kind = Kind::CrocLeaper;
        let beast = kind.made(true);
        let frame = beast.frame.as_ref().expect("bones");
        let yard = open(0.0);
        let going = frame.brawn.going(yard.pull.get() as f32);
        let run = |every: f32| {
            let mut body = Body::default();
            for n in 0..=(2.0 / every).round() as usize {
                let now = n as f32 * every;
                let (want, _) = kind.moved(frame, &going, Act::Run, now, Drive::AHEAD);
                let works = Works {
                    yard: &yard,
                    tuning: Tuning::SET,
                    tone: 1.0,
                    hangs: false,
                    borne: 0.0,
                    others: &[],
                };
                body.follow(frame, &want, now, &works);
            }
            body.at
        };
        let (a, b) = (run(1.0 / 30.0), run(1.0 / 60.0));
        // A foot that swings goes a third of a metre from one picture to the
        // next; the body does not.
        let far = (0..TAILED).map(|k| a[k].distance(b[k])).fold(0.0, f32::max);
        assert!(far < 0.10, "{far}");
    }

    /// The pull alone decides who stands: each goes down on its belly in a
    /// world where it is too heavy for its legs, and stands in one where it
    /// is not; and nothing in here tells it so.
    #[test]
    fn what_is_too_heavy_goes_down() {
        for kind in Kind::ALL {
            // These two have their bellies on the ground as it is.
            if matches!(kind, Kind::CliffSquatter | Kind::Rollback) {
                continue;
            }
            let beast = kind.made(true);
            let brawn = &beast.frame.as_ref().expect("bones").brawn;
            let most = f64::from(brawn.push[0] + brawn.push[1])
                + if brawn.on_two() {
                    f64::from(brawn.props)
                } else {
                    f64::from(brawn.push[2] + brawn.push[3])
                };
            let limit = most / f64::from(brawn.mass);
            let sunk = |pull: f64| under(pull, kind, Act::Stand, 2.5, 0.0, 1.0, 0.0).0[1];
            let (light, heavy) = (sunk(0.25 * limit), sunk(1.6 * limit));
            println!("{kind:?}: stands up to {limit:.0} m/s2; sinks {light:.3} and {heavy:.3}");
            assert!(
                light < 0.10 && heavy > 0.06 + light,
                "{kind:?} {light} {heavy}"
            );
        }
    }

    /// Whatever they do, walking, leaping or landing, no back and no neck is
    /// broken, and none is thrown about by its own legs.
    #[test]
    fn no_neck_is_broken() {
        for kind in Kind::ALL {
            let beast = kind.made(true);
            let frame = beast.frame.as_ref().expect("bones");
            for pull in [Pull(1.62), Pull::EARTH, Pull(16.0)] {
                let going = frame.brawn.going(pull.get() as f32);
                let yard = Yard { pull, ..open(0.0) };
                for act in kind.acts().iter().filter(|a| !a.flown()) {
                    let mut body = Body::default();
                    let (mut bent, mut lost) = (0.0f32, 0.0f32);
                    for n in 0..300 {
                        let now = n as f32 / 60.0;
                        let far = kind.gone(&going, *act, now);
                        let (mut want, _) = kind.moved(frame, &going, *act, now, Drive::AHEAD);
                        for b in &mut want {
                            b.at.x += far;
                        }
                        let works = Works {
                            yard: &yard,
                            tuning: Tuning::SET,
                            tone: 1.0,
                            hangs: false,
                            borne: 0.0,
                            others: &[],
                        };
                        let is = body.follow(frame, &want, now, &works);
                        for k in HIPS + 1..=HEAD {
                            let on = |b: &[Bone; BONES]| b[k - 1].turn.inverse() * b[k].turn;
                            bent = bent.max(on(&is).angle_between(on(&want)));
                        }
                        lost = lost.max(is[2].at.distance(want[2].at));
                    }
                    println!("{kind:?} {act:?} {:.1}: {bent:.2} {lost:.2}", pull.get());
                    let size = frame.brawn.legs[0].max(0.8) / 0.8;
                    assert!(
                        bent < 0.80 && lost < 0.85 * size,
                        "{kind:?} {act:?} {bent} {lost}"
                    );
                }
            }
        }
    }

    /// It turns as it runs, and nothing of it is flung out or left behind:
    /// its trunk stays by its way, its feet come down where they are to
    /// stand, and it is thrown about no more than when it runs straight.
    #[test]
    fn it_turns_as_it_runs() {
        for (kind, act) in Kind::ALL.map(|k| (k, Act::Run)) {
            let act = if kind == Kind::Cragwing {
                Act::Walk
            } else {
                act
            };
            let beast = kind.made(true);
            let frame = beast.frame.as_ref().expect("bones");
            let size = frame.brawn.legs[0].max(frame.brawn.legs[1]).max(0.7) / 0.7;
            for pull in [Pull(1.62), Pull::EARTH, Pull(16.0)] {
                let yard = Yard { pull, ..open(0.0) };
                let going = frame.brawn.going(pull.get() as f32);
                for turn in [0.0f32, 0.2, -0.35, 0.6] {
                    // What stands high turns wider (`turns` in `ways.rs`).
                    let high = kind.is_person() || kind == Kind::BogHorse;
                    let most: f32 = if high { 0.36 } else { 1.0 };
                    // And none narrower than the pull holds its feet.
                    let speed = going.flee.speed();
                    let most = most.min(1.0 / going.bends(speed).max(1e-3));
                    let turn = turn.clamp(-most, most);
                    let mut body = Body::default();
                    let (mut lost, mut foot, mut spun) = (0.0f32, 0.0f32, 0.0f32);
                    for n in 0..360 {
                        let now = n as f32 / 60.0;
                        let far = kind.gone(&going, act, now);
                        let drive = Drive { ahead: 1.0, turn };
                        let (mut want, _) = kind.moved(frame, &going, act, now, drive);
                        let (s, c) = (far * turn).sin_cos();
                        let at = if turn == 0.0 {
                            Vec3::X * far
                        } else {
                            Vec3::new(s, 0.0, 1.0 - c) / turn
                        };
                        let round = Quat::from_rotation_y(-far * turn);
                        for b in &mut want {
                            b.at = at + round * b.at;
                            b.turn = round * b.turn;
                        }
                        let works = Works {
                            yard: &yard,
                            tuning: Tuning::SET,
                            tone: 1.0,
                            hangs: false,
                            borne: 0.0,
                            others: &[],
                        };
                        let is = body.follow(frame, &want, now, &works);
                        // The first bound is from a stand.
                        if n < 50 {
                            continue;
                        }
                        let off = |k: usize| is[k].at.distance(want[k].at);
                        lost = lost.max(off(2));
                        foot = foot.max(off(LIMB + 3)).max(off(LIMB + 7));
                        spun = spun.max(is[2].turn.angle_between(want[2].turn));
                    }
                    println!(
                        "{kind:?} {:.1} turning {turn}: {lost:.2} {foot:.2} {spun:.2}",
                        pull.get()
                    );
                    assert!(
                        lost < 0.42 * size && foot < 0.40 * size && spun < 0.40 * size,
                        "{kind:?} {turn}: {lost} {foot} {spun}"
                    );
                }
            }
        }
    }
}
