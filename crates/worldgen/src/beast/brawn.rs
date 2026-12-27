//! What a designed beast is made of, and what it can do with that.
//!
//! Nothing here is told for one kind or another. The body that is seen is
//! cut across, bone by bone; each cut holds bone, muscle and fat, and so
//! each stretch has a weight, and a thickness of muscle that pulls so hard
//! and no harder. The pull of the world is one number that works on all of
//! that weight. How fast it walks, whether it walks at all or goes in
//! bounds, how far it leaps, whether its wings lift it and whether it can
//! stand up come out of the two; see [`Going`].
//!
//! The figures below are those of real beasts, rounded. They are the same
//! for all.

use super::Beast;
use super::cling::Holds;
use super::frame::{BONES, CHEST, EAR, Frame, HEAD, JAW, LIMB, TAIL};
use glam::{Vec3, Vec3Swizzles};
use std::f32::consts::{FRAC_PI_2, PI};

/// Kilograms in a cubic metre.
const BONE: f32 = 1850.0;
const MUSCLE: f32 = 1060.0;
const FAT: f32 = 920.0;
/// The trunk is part breath.
const INSIDE: f32 = 900.0;
/// What muscle pulls with, in newtons for every square metre of its cut.
const TENSION: f32 = 250_000.0;
/// How far from the middle of a limb its muscles take hold, as a share of
/// its half; and how much of them straightens it.
const HOLDS: f32 = 0.80;
const STRAIGHTENS: f32 = 0.60;
/// What a square metre of wing skin weighs, bones and all that is in it.
const SKIN: f32 = 1.4;
/// Air at the ground, in kilograms to the cubic metre. As thick as Earth's
/// on every world, as `gravity.rs` has it too.
const AIR: f32 = 1.2;

/// What a cut across it holds: shares of bone, muscle and fat, and of what
/// lies inside a trunk.
#[derive(Clone, Copy)]
struct Cut([f32; 4]);

impl Cut {
    fn of(bone: usize) -> Self {
        Self(match bone {
            0..=3 => [0.07, 0.36, 0.13, 0.44],
            4 => [0.10, 0.62, 0.12, 0.16],
            HEAD | JAW => [0.38, 0.30, 0.08, 0.24],
            EAR..TAIL => [0.10, 0.10, 0.10, 0.70],
            TAIL..LIMB => [0.14, 0.62, 0.24, 0.0],
            // The further down a limb, the more bone and sinew.
            _ => match (bone - LIMB) % 4 {
                0 => [0.09, 0.76, 0.15, 0.0],
                1 => [0.16, 0.72, 0.12, 0.0],
                _ => [0.40, 0.45, 0.15, 0.0],
            },
        })
    }

    fn heavy(&self) -> f32 {
        let [a, b, c, d] = self.0;
        a * BONE + b * MUSCLE + c * FAT + d * INSIDE
    }
}

/// A body, by its bones.
#[derive(Clone, Debug, Default)]
pub struct Brawn {
    /// Kilograms on each bone; and how much of that is bone, muscle and fat.
    pub on: [f32; BONES],
    pub made_of: [f32; 3],
    pub mass: f32,
    /// How hard each limb pushes against what it stands on, in newtons; and
    /// a tail that is leant on.
    pub push: [f32; 4],
    /// And a hind leg without what its tail does: so its toes close.
    pub toes: f32,
    pub props: f32,
    /// The turning force of the muscles about the root of each bone.
    pub(super) turns: [f32; BONES],
    /// From the ground to the hips, and to the shoulders.
    pub legs: [f32; 2],
    /// How much of its weight lies on the hind legs.
    pub hind: f32,
    /// Square metres of wing, and metres from tip to tip.
    pub wing: f32,
    pub span: f32,
    winged: bool,
    /// Whether it stands on its hind legs alone.
    upright: bool,
    /// And whether those go both at once.
    hops: bool,
    holds: Holds,
    spread: [(f32, f32); 2],
}

/// Half as wide and half as high as it is, all along a bone.
fn halves(beast: &Beast, frame: &Frame, skin: &[bool], bone: usize) -> [(f32, f32); 3] {
    let (a, b) = (frame.from[bone], frame.to[bone]);
    let along = (b - a).normalize_or(Vec3::X);
    let side = along.any_orthonormal_vector();
    let side = (Vec3::Z - along * along.z).try_normalize().unwrap_or(side);
    let up = along.cross(side);
    let mut ends = [[f32::MAX, f32::MIN, f32::MAX, f32::MIN]; 3];
    let long = a.distance(b).max(1e-4);
    for ((c, (on, _)), skin) in beast.corners.iter().zip(&frame.hangs).zip(skin) {
        if usize::from(on[0]) != bone || *skin {
            continue;
        }
        let d = c.at - a;
        let k = ((d.dot(along) / long).clamp(0.0, 0.999) * 3.0) as usize;
        let (x, y) = (d.dot(side), d.dot(up));
        let e = &mut ends[k];
        *e = [e[0].min(x), e[1].max(x), e[2].min(y), e[3].max(y)];
    }
    let mut out = ends.map(|e| {
        if e[1] > e[0] && e[3] > e[2] {
            (0.5 * (e[1] - e[0]), 0.5 * (e[3] - e[2]))
        } else {
            (0.0, 0.0)
        }
    });
    // Where no corner lies it is as its neighbour is.
    for k in [1, 0, 2, 1] {
        if out[k].0 == 0.0 {
            let near = if k == 1 { [0, 2] } else { [1, 1] };
            out[k] = near
                .map(|n| out[n])
                .into_iter()
                .fold(out[k], |a, b| if b.0 > a.0 { b } else { a });
        }
    }
    out
}

/// Cubic metres within the hide about each bone, by many lines through
/// it: whatever lies between where a line goes in and where it comes out for
/// good belongs to the bone that is nearest.
fn within(beast: &Beast, frame: &Frame) -> [f32; BONES] {
    // A hide is open where a limb or a neck goes on into it, and up or along
    // or aside it is not equally so: the way that meets the fewest holes tells
    // best what it holds. But a shell that is open below lets every way see
    // something else; there it is the middle one of the three.
    let mut ways = [0, 1, 2].map(|way| lined(beast, frame, way));
    ways.sort_by(|a, b| a.1.total_cmp(&b.1));
    if ways[0].1 > 0.08 {
        ways.sort_by(|a, b| a.0.iter().sum::<f32>().total_cmp(&b.0.iter().sum()));
        return ways[1].0;
    }
    ways[0].0
}

/// The same by lines of one way only, and what share of them met a hole.
fn lined(beast: &Beast, frame: &Frame, way: usize) -> ([f32; BONES], f32) {
    // Turned so that the lines run along y, and back.
    let laid = |p: Vec3| [p, p.zxy(), p.yzx()][way];
    let back = |p: Vec3| [p, p.yzx(), p.zxy()][way];
    const MANY: usize = 48;
    let ends = beast.corners.iter().map(|c| laid(c.at));
    let (lo, hi) = ends.fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
    let cell = (hi - lo) / MANY as f32;
    let mut lines: Vec<Vec<(f32, i32)>> = vec![Vec::new(); MANY * MANY];
    let line = |v: f32, lo: f32, cell: f32| ((v - lo) / cell - 0.5).clamp(0.0, MANY as f32);
    for t in beast.triangles.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| laid(beast.corners[t[k] as usize].at));
        let (least, most) = (a.min(b).min(c), a.max(b).max(c));
        let from = [
            line(least.x, lo.x, cell.x).ceil() as usize,
            line(least.z, lo.z, cell.z).ceil() as usize,
        ];
        let to = [line(most.x, lo.x, cell.x), line(most.z, lo.z, cell.z)];
        for i in from[0]..MANY.min(to[0] as usize + 1) {
            for k in from[1]..MANY.min(to[1] as usize + 1) {
                let x = lo.x + cell.x * (i as f32 + 0.5);
                let z = lo.z + cell.z * (k as f32 + 0.5);
                let e = |p: Vec3, q: Vec3| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x);
                let (u, v, w) = (e(b, c), e(c, a), e(a, b));
                if (u > 0.0) == (v > 0.0) && (v > 0.0) == (w > 0.0) && u != 0.0 {
                    let all = u + v + w;
                    let y = (a.y * u + b.y * v + c.y * w) / all;
                    lines[i * MANY + k].push((y, if all > 0.0 { 1 } else { -1 }));
                }
            }
        }
    }
    let nearest = |p: Vec3| {
        let far = |k: &usize| {
            let (a, b) = (frame.from[*k], frame.to[*k]);
            let t = (p - a).dot(b - a) / (b - a).length_squared().max(1e-9);
            p.distance_squared(a.lerp(b, t.clamp(0.0, 1.0)))
        };
        let bones = (0..BONES).filter(|b| frame.tailed || !(TAIL..LIMB).contains(b));
        bones
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .expect("bones")
    };
    let mut out = [0.0; BONES];
    let (mut holes, mut met) = (0.0, 0.0f32);
    for (n, hits) in lines.iter_mut().enumerate() {
        met += f32::from(u8::from(!hits.is_empty()));
        // A line that goes in and never comes out went by a hole.
        if hits.iter().map(|h| h.1).sum::<i32>() != 0 {
            holes += 1.0;
            continue;
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut deep, mut from) = (0, 0.0);
        for (y, way) in hits {
            if deep == 0 {
                from = *y;
            }
            deep += *way;
            if deep == 0 {
                let many = ((*y - from) / 0.04).ceil().max(1.0);
                let part = (*y - from) / many;
                let x = lo.x + cell.x * ((n / MANY) as f32 + 0.5);
                let z = lo.z + cell.z * ((n % MANY) as f32 + 0.5);
                for k in 0..many as usize {
                    let p = back(Vec3::new(x, from + part * (k as f32 + 0.5), z));
                    out[nearest(p)] += part * cell.x * cell.z;
                }
            }
        }
    }
    (out, holes / met.max(1.0))
}

impl Brawn {
    pub(super) fn of(beast: &Beast, frame: &Frame) -> Self {
        let mut on = [0.0; BONES];
        let mut made_of = [0.0; 3];
        let mut turns = [0.0; BONES];
        let mut half = [0.0; BONES];
        let mut skin = vec![false; beast.corners.len()];
        for k in frame.skin() {
            skin[k] = true;
        }
        let cuts: [_; BONES] = std::array::from_fn(|bone| halves(beast, frame, &skin, bone));
        // A round is too much for what is thin or hollowed: what there is of
        // it is measured.
        let round = |bone: usize| {
            let area: f32 = cuts[bone].iter().map(|(a, b)| PI * a * b).sum();
            frame.long(bone) * area / 3.0
        };
        let within = within(beast, frame);
        for bone in 0..BONES {
            let winged = frame.winged && bone >= LIMB + 8;
            let cut = Cut::of(bone);
            let cuts = cuts[bone];
            let share = (within[bone] / round(bone).max(1e-9)).min(1.0);
            // What of a thigh lies in the haunch is counted there, but it pulls
            // all the same.
            let pulls = if bone >= LIMB { share.max(0.8) } else { share };
            let area = cuts.map(|(a, b)| pulls * PI * a * b);
            let volume = within[bone];
            // What flies has air in its bones, and a bill is horn round air.
            let light = match bone {
                HEAD | JAW if frame.winged => 0.40,
                _ if frame.winged => 0.62,
                _ => 1.0,
            };
            on[bone] = volume * cut.heavy() * light;
            for (k, heavy) in [BONE, MUSCLE, FAT].into_iter().enumerate() {
                made_of[k] += volume * cut.0[k] * heavy * light;
            }
            // Where it is thickest its muscle is.
            let (k, most) = area
                .iter()
                .copied()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .expect("three cuts");
            half[bone] = cuts[k].0.min(cuts[k].1);
            let works = if winged { 1.0 } else { STRAIGHTENS };
            turns[bone] = most * cut.0[1] * works * TENSION * half[bone] * HOLDS;
        }
        let (wing, span) = if frame.winged {
            frame.wings()
        } else {
            (0.0, 0.0)
        };
        if frame.winged {
            for on in &mut on[LIMB + 8..] {
                *on += wing * SKIN / 8.0;
            }
        }
        let mass: f32 = on.iter().sum();
        if frame.winged {
            // A wing is thrown by the breast, a sixth of all it is, with long
            // sinews out to the tip.
            let breast = mass / 6.0 / MUSCLE / 0.15 * TENSION * 0.06 / 2.0;
            for bone in LIMB + 8..BONES {
                turns[bone] = breast * [1.0, 0.6, 0.35, 0.2][(bone - LIMB) % 4];
            }
        }
        let foot = |k: usize| frame.even(k);
        let hip = |k: usize| frame.from[LIMB + 4 * k];
        // Hands that do not come down to the ground carry nothing.
        let upright = foot(2).y > 0.3 * hip(2).y;
        let pushes: [(f32, f32); 4] = std::array::from_fn(|k| {
            let at = LIMB + 4 * k;
            // Its weight comes down from hip to foot; the further knee and
            // hock stand off that line, the longer the lever against them.
            let (a, b) = (hip(k), frame.from[at + 3]);
            let line = (b - a).normalize_or(Vec3::NEG_Y);
            // Even a leg like a post is bent some while it goes.
            let bent = 0.08 * (b - a).length();
            let off = |p: Vec3| {
                let d = p - a;
                (d - line * d.dot(line)).length()
            };
            let knee = turns[at] / off(frame.to[at]).max(bent);
            // The heel is a lever of its own, with the long sinew behind it.
            let hock = 2.2 * turns[at + 1] / off(frame.to[at + 1]).max(bent);
            // What has a tail to speak of has its strongest leg muscle in the
            // root of that, one to each side, and it draws the thigh back: as
            // hard as the rest of the leg can bear.
            let tail = if k < 2 && frame.tailed {
                0.5 * turns[TAIL] / off(frame.to[at]).max(bent)
            } else {
                0.0
            };
            // Small legs that go with a big one bear with it.
            let with = beast.oars.iter().filter(|o| k < 2 && o.1 == k).count();
            let own = 0.5 * (knee + hock);
            let with = 1.0 + with as f32;
            (own * with, tail.min(own) * with)
        });
        // The heavier, the straighter the legs it stands on: in living beasts
        // from mice to horses the lever shrinks as the weight to the 0.26th.
        let straight = (mass / 70.0).max(1.0).powf(0.26);
        // Drawn in the middle of a step one leg of two is bent and one is not.
        let both = |of: &dyn Fn(usize) -> f32, k: usize| 0.5 * straight * (of(k) + of(k ^ 1));
        let push = [0, 1, 2, 3].map(|k| both(&|k| pushes[k].0 + pushes[k].1, k));
        let toes = both(&|k| pushes[k].0, 0);
        // Where its middle lies between hind and front feet.
        let middle = (0..BONES)
            .map(|b| 0.5 * (frame.from[b] + frame.to[b]).x * on[b])
            .sum::<f32>()
            / mass;
        let (h, f) = (foot(0).x, foot(2).x);
        let two = upright || frame.winged;
        let hind = if two {
            1.0
        } else {
            // It can lean somewhat over whichever legs are the stronger.
            let lies = (f - middle) / (f - h).max(0.05);
            let best = push[0] / (push[0] + push[2]);
            best.clamp(lies - 0.2, lies + 0.2).clamp(0.2, 0.8)
        };
        Self {
            on,
            made_of,
            mass,
            push,
            toes,
            props: turns[TAIL] / 0.6,
            turns,
            legs: [hip(0).y, if two { hip(0).y } else { hip(2).y }],
            hind,
            wing,
            span,
            winged: frame.winged,
            upright: two,
            hops: frame.hops,
            // Under open hips, and as far up from the shoulders as an arm that
            // is not quite straight.
            spread: {
                let (root, leg) = (frame.from[LIMB + 8], hip(0).y);
                let arm = frame.long(LIMB + 8) + frame.long(LIMB + 9);
                let up = root.with_z(0.0).distance(frame.from[0]) + 0.62 * arm;
                [
                    (-0.64 * leg, hip(0).z.abs() + 0.28 * leg),
                    (up, root.z.abs() + 0.10 * leg),
                ]
            },
            holds: if frame.winged {
                Holds::Thumbs
            } else if frame.hands {
                Holds::Hands
            } else {
                Holds::Pads
            },
        }
    }

    /// The same body, but so heavy altogether.
    pub(super) fn weighing(mut self, kilos: f32) -> Self {
        let by = kilos / self.mass;
        self.mass = kilos;
        self.on.iter_mut().for_each(|on| *on *= by);
        self.made_of.iter_mut().for_each(|of| *of *= by);
        self
    }

    /// Whether it goes on two legs.
    pub fn on_two(&self) -> bool {
        self.upright
    }

    /// What it weighs there, in newtons.
    pub fn weighs(&self, pull: f32) -> f32 {
        self.mass * pull
    }

    /// What of its strength it takes only to stand there. Over 1 it cannot.
    pub fn standing(&self, pull: f32) -> f32 {
        let on = if self.upright { 2 } else { 4 };
        self.weighs(pull) / self.push[..on].iter().sum::<f32>()
    }
}

/// How it carries itself on its feet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Over stiff legs, one after another, never off the ground.
    Steps,
    /// On springs, thrown up and caught.
    Bounds,
    /// On springs too, but from one foot to the other: who runs on two legs.
    Runs,
}

/// A way of going: seconds for a round, metres for a pace, the share of the
/// round a foot is on the ground, how high the feet go and how high the body
/// is thrown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    pub style: Style,
    pub round: f32,
    pub pace: f32,
    pub bears: f32,
    pub lift: f32,
    pub rises: f32,
    /// How far it lies over in a turn, for each radian it turns in a metre:
    /// its own speed throws it out, and only its weight holds against that.
    pub leans: f32,
}

impl Gait {
    /// How far it lies over in such a turn, in radians.
    pub fn lies_over(&self, turn: f32) -> f32 {
        (self.leans * turn).atan()
    }

    /// Where the body is beside the even curve it goes along, towards where
    /// it turns: nothing turns in the air. It flies straight, and all of the
    /// turn is made while its feet are down.
    pub fn beside(&self, turn: f32, at: f32) -> f32 {
        let far = self.speed() * self.round;
        let (stands, flies) = (0.5 * self.bears * far, 0.5 * (1.0 - self.bears) * far);
        let tight = 1.0 / self.bears - 1.0;
        let mid = 0.25 * turn * (flies * flies + tight * stands * stands);
        let at = at.rem_euclid(1.0);
        if at < self.bears {
            let x = (at - 0.5 * self.bears) * far;
            0.5 * turn * tight * x * x - mid
        } else {
            let x = (at - 0.5 * (1.0 + self.bears)) * far;
            mid - 0.5 * turn * x * x
        }
    }

    pub fn speed(&self) -> f32 {
        self.pace / (self.bears * self.round)
    }

    /// What of its full pace it has in a round, from a stand: no legs give a
    /// body all of its speed at one push.
    fn grown(k: usize) -> f32 {
        [0.30, 0.55, 0.80].get(k).copied().unwrap_or(1.0)
    }

    /// How far it has come by then, from a stand. Its speed changes while its
    /// feet are down, and in the air it stays as it is.
    pub fn gathers(&self, t: f32) -> f32 {
        let rounds = (t / self.round).max(0.0);
        let far = self.speed() * self.round;
        let one = |k: usize, u: f32| {
            let (is, next) = (Self::grown(k), Self::grown(k + 1));
            far * (is * u.min(self.bears) + 0.5 * (is + next) * (u - self.bears).max(0.0))
        };
        let whole = rounds as usize;
        let first: f32 = (0..whole.min(4)).map(|k| one(k, 1.0)).sum();
        first + far * whole.saturating_sub(4) as f32 + one(whole, rounds.fract())
    }

    /// The gait as it is then, while it gathers speed.
    pub fn gathering(&self, t: f32) -> Self {
        let rounds = (t / self.round).max(0.0);
        let (k, u) = (rounds as usize, rounds.fract());
        let (is, next) = (Self::grown(k), Self::grown(k + 1));
        let swings = ((u - self.bears) / (1.0 - self.bears)).clamp(0.0, 1.0);
        let much = is + (next - is) * swings;
        Self {
            pace: self.pace * much,
            leans: self.leans * much * much,
            ..*self
        }
    }
}

/// A leap: seconds in the air, metres far and high.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leap {
    pub air: f32,
    pub far: f32,
    pub high: f32,
}

impl Leap {
    /// The leap that just goes so far, thrown up half as fast as it is thrown
    /// altogether.
    pub fn over(far: f32, pull: f32) -> Self {
        let thrown = far * pull / 0.87;
        let high = 0.25 * thrown / (2.0 * pull);
        Self {
            air: 2.0 * (2.0 * high / pull).sqrt(),
            far,
            high,
        }
    }
}

/// How a body goes in a world with such a pull: of all the ways it could,
/// at each speed, the one that costs it least and that it is strong enough
/// for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Going {
    pub pull: f32,
    /// What it weighs there, in newtons, how much of that one foot or hand
    /// can hang on to, and the wing the wind takes hold of.
    pub weight: f32,
    pub grasps: f32,
    pub wing: f32,
    /// With what it holds on to rock; what one foot bears there, in newtons;
    /// and how long its legs are.
    pub holds: Holds,
    pub foot: f32,
    pub leg: f32,
    /// Where its feet and its hands are on a wall: how far above its hips,
    /// and how far out to their side.
    pub spread: [(f32, f32); 2],
    /// Of its strength, what standing takes.
    pub load: f32,
    pub stroll: Gait,
    pub creep: Gait,
    pub flee: Gait,
    pub leap: Leap,
    /// Seconds for one round of climbing.
    pub climbs: f32,
    /// How fast it leaves the ground against how fast its wings begin to
    /// carry it: over 1 it flies. And that speed, and the seconds of a beat.
    pub flight: f32,
    pub flies_at: f32,
    pub beats: f32,
}

impl Going {
    /// Whether it can stand up at all.
    pub fn stands(&self) -> bool {
        self.load < 1.0
    }

    pub fn flies(&self) -> bool {
        self.flight > 1.0
    }

    /// Whether its wings carry it once it is up and has let itself fall.
    pub fn sails(&self) -> bool {
        self.flight * 1.4 > 1.0
    }

    /// How narrow it can turn at such a speed: the ground holds its feet as
    /// hard as the pull presses them on.
    pub fn bends(&self, speed: f32) -> f32 {
        speed * speed / (GRIP * self.pull)
    }
}

/// Joules of food for a newton held up through one pace, on legs that give;
/// a stiff leg bears for less.
const BEARS: f32 = 0.18;
const STIFF: f32 = 0.50;
/// Of what muscles burn, what comes out as work.
const WORK: f32 = 0.25;
/// What sinews give back of a bound.
const SPRING: f32 = 0.62;
/// How well feet grip the ground.
pub(super) const GRIP: f32 = 0.9;

impl Brawn {
    /// Joules of food for a metre, going so. None if it cannot.
    fn costs(&self, g: &Gait, pull: f32) -> Option<f32> {
        let speed = g.speed();
        let leg = self.legs[0].min(self.legs[1]);
        let weight = self.weighs(pull);
        for (share, push) in [(self.hind, self.push[0]), (1.0 - self.hind, self.push[2])] {
            // Its share of the weight, in as little time as it is down.
            let most = FRAC_PI_2 * share * weight / (2.0 * g.bears);
            // Steps give two humps and no peak.
            let most = if g.style == Style::Steps {
                most * 0.8
            } else {
                most
            };
            if most > push && share > 0.0 {
                return None;
            }
        }
        let far = speed * g.round;
        let limbs: f32 = (LIMB..BONES)
            .filter(|_| !self.winged)
            .map(|b| self.on[b])
            .sum::<f32>()
            .max(0.12 * self.mass);
        let swings = speed + g.pace / ((1.0 - g.bears) * g.round);
        let swing = 0.10 * limbs * swings * swings / far / WORK;
        // The further a foot is from under the hip the longer the lever; and
        // muscles pay more for pulling hard than for pulling long.
        let holds = BEARS * weight / g.pace
            * (1.0 + 1.7 * (g.pace / leg).powi(2))
            * (0.5 / g.bears).powf(0.4);
        Some(match g.style {
            Style::Steps => {
                // Over a stiff leg it goes in an arc. Too fast for the pull,
                // and it leaves the ground.
                if speed * speed > 0.9 * pull * leg {
                    return None;
                }
                let arc = 0.5 * self.mass * (speed * g.pace / leg).powi(2);
                STIFF * holds + swing + 0.30 * arc / g.pace / WORK
            }
            Style::Bounds | Style::Runs => {
                let throws = if g.style == Style::Runs { 2.0 } else { 1.0 };
                let thrown = throws * weight * (g.rises + 0.04 * leg) * (1.0 - SPRING);
                holds + swing + thrown / far / WORK
            }
        })
    }

    /// The cheapest way at such a speed.
    fn at(&self, speed: f32, pull: f32) -> Option<(f32, Gait)> {
        let leg = self.legs[0].min(self.legs[1]);
        let mut best: Option<(f32, Gait)> = None;
        for style in [Style::Steps, Style::Bounds, Style::Runs] {
            // Four legs bound, two that are made for it hop, and all others on
            // two run; and who is light enough may hop on those too.
            if style == Style::Runs && (!self.upright || self.hops) {
                continue;
            }
            let bears = |k: usize| match style {
                Style::Steps => 0.54 + 0.03 * k as f32,
                Style::Bounds => 0.12 + 0.03 * k as f32,
                Style::Runs => 0.15 + 0.03 * k as f32,
            };
            for n in 0..11 {
                let bears = bears(n);
                for m in 0..10 {
                    let pace = leg * (0.45 + 0.07 * m as f32);
                    let round = pace / (bears * speed);
                    // A leg does not swing faster than it can.
                    let swing = (1.0 - bears) * round;
                    if swing < 0.30 * leg.sqrt() {
                        continue;
                    }
                    let air = match style {
                        Style::Steps => 0.0,
                        // Off the ground once in a round, hind and front
                        // feet down at different times.
                        Style::Bounds if self.upright => (1.0 - bears) * round,
                        Style::Bounds => (1.0 - 1.75 * bears).max(0.05) * round,
                        Style::Runs => (0.5 - bears).max(0.0) * round,
                    };
                    let rises = pull * air * air / 8.0;
                    if rises > 0.9 * leg {
                        continue;
                    }
                    let gait = Gait {
                        style,
                        round,
                        pace,
                        bears,
                        lift: leg * if style == Style::Steps { 0.16 } else { 0.30 },
                        rises,
                        leans: speed * speed / pull,
                    };
                    let Some(costs) = self.costs(&gait, pull) else {
                        continue;
                    };
                    if best.as_ref().is_none_or(|b| costs < b.0) {
                        best = Some((costs, gait));
                    }
                }
            }
        }
        best
    }

    /// What it would do there.
    pub fn going(&self, pull: f32) -> Going {
        let leg = self.legs[0].min(self.legs[1]);
        let speeds = (0..80).map(|k| 0.12 * 1.052f32.powi(k));
        let all: Vec<(f32, f32, Gait)> = speeds
            .filter_map(|v| self.at(v, pull).map(|(c, g)| (v, c, g)))
            .collect();
        // Living costs too, and the longer it is on its way the more.
        let lives = 5.8 * self.mass.powf(0.75);
        let whole = |a: &(f32, f32, Gait)| a.1 + lives / a.0;
        // Hardly able to go at all, it drags one foot after another.
        let drags = Gait {
            style: Style::Steps,
            round: 3.0,
            pace: 0.35 * leg,
            bears: 0.84,
            lift: 0.05 * leg,
            rises: 0.0,
            leans: 0.0,
        };
        // The ground holds its feet only as hard as the pull presses them on:
        // no faster than it can get round a corner, and one that has time goes
        // round narrower ones.
        let bends = (GRIP * pull * 3.2).sqrt();
        let stroll = all
            .iter()
            .filter(|a| a.0 < 0.7 * bends)
            .min_by(|a, b| whole(a).total_cmp(&whole(b)));
        let stroll = stroll.map_or(drags, |a| a.2);
        // Not all it can, for it must see its way.
        let fastest = all.last().map_or(drags.speed(), |a| a.0);
        let hurry = (0.62 * fastest).min(bends).max(stroll.speed());
        let near = |v: f32| {
            all.iter()
                .min_by(|a, b| (a.0 - v).abs().total_cmp(&(b.0 - v).abs()))
                .map_or(drags, |a| a.2)
        };
        let creep = Gait {
            style: Style::Steps,
            round: 0.46 * leg.sqrt() * (9.0 / pull).sqrt().clamp(0.7, 1.5) * 6.4,
            pace: 0.80 * leg,
            bears: 0.78,
            lift: 0.18 * leg,
            rises: 0.0,
            leans: 0.0,
        };
        // It throws itself up with both hind legs, over most of their
        // length, by what they push beyond its weight.
        let spare = (2.0 * self.push[0] - self.weighs(pull) * 0.9).max(0.0);
        let off = 2.0 * spare / self.mass * 0.70 * self.legs[0];
        let leap = Leap::over((0.87 * off / pull).min(4.0), pull);
        let (flies_at, beats) = self.flight(pull);
        // It throws itself up with its arms as well as its legs.
        let flight = if self.winged {
            2.0 * off.sqrt() / flies_at
        } else {
            0.0
        };
        Going {
            pull,
            weight: self.weighs(pull),
            // Fingers close by the muscle of the arm; claws by that of the leg.
            grasps: match self.holds {
                Holds::Hands => 0.40 * self.push[2],
                _ => 0.30 * self.toes,
            },
            holds: self.holds,
            foot: 0.5 * self.push[0],
            leg: self.legs[0],
            spread: self.spread,
            wing: self.wing,
            load: self.standing(pull),
            stroll,
            creep,
            flee: near(hurry),
            leap,
            climbs: 0.55 + 0.9 * self.standing(pull),
            flight,
            flies_at,
            beats,
        }
    }

    /// The slowest it can go in the air and stay there, and the seconds of a
    /// beat of its wings (Pennycuick's rule, from birds of all sizes).
    fn flight(&self, pull: f32) -> (f32, f32) {
        if !self.winged {
            return (0.0, 1.0);
        }
        // To stay up it throws air down, and the slower it goes the harder:
        // a sixth of it is breast, at 200 watts a kilogram.
        let has = 200.0 * self.mass / 6.0;
        let flat = 0.5 * PI * AIR * self.span * self.span;
        let slow = 1.2 * self.weighs(pull).powi(2) / (flat * has);
        let often = self.mass.powf(0.375)
            * pull.sqrt()
            * self.span.powf(-0.958)
            * self.wing.powf(-1.0 / 3.0)
            * AIR.powf(-0.375);
        (slow, 1.0 / often)
    }

    /// How hard the muscles can throw what hangs beyond the root of each
    /// bone, in metres to the second squared at its far end.
    pub(super) fn throws(&self, frame: &Frame) -> [f32; BONES] {
        let beyond = |bone: usize| -> Vec<usize> {
            match bone {
                0..=HEAD => (bone..=JAW).collect(),
                TAIL..LIMB => (bone..LIMB).collect(),
                LIMB.. => (bone..LIMB + 4 * ((bone - LIMB) / 4 + 1)).collect(),
                _ => vec![bone],
            }
        };
        std::array::from_fn(|bone| {
            let root = frame.from[bone];
            let holds: f32 = beyond(bone)
                .iter()
                .map(|b| {
                    let mid = 0.5 * (frame.from[*b] + frame.to[*b]);
                    self.on[*b] * mid.distance(root)
                })
                .sum();
            // The back is held up from both ends.
            let ends = if bone < CHEST { 4.0 } else { 1.0 };
            ends * self.turns[bone] / holds.max(1e-4)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::acts::Kind;
    use super::*;

    /// Prints what each is made of and how it would go under many pulls; and
    /// asks of that what is true of beasts and weight anywhere.
    #[test]
    fn the_pull_alone_decides_how_they_go() {
        for kind in Kind::ALL {
            let beast = kind.made(true);
            let b = &beast.frame.as_ref().expect("bones").brawn;
            println!(
                "{kind:?}: {:.0} kg (bone, muscle, fat {:.0?}), legs {:.2?}, pushes {:.0?} N",
                b.mass, b.made_of, b.legs, b.push
            );
            let pulls = [
                1.62,
                3.7,
                crate::gravity::EARTH as f32,
                15.0,
                20.0,
                30.0,
                50.0,
                90.0,
            ];
            let all = pulls.map(|pull| b.going(pull));
            for g in &all {
                println!(
                    "  {:5.2}: load {:.2}; strolls {:?} {:.2} m/s, thrown {:.2}; flees {:?} {:.2}; leaps {:.2} far {:.2} high; wings {:.2} at {:.1} m/s, beat {:.2}",
                    g.pull,
                    g.load,
                    g.stroll.style,
                    g.stroll.speed(),
                    g.stroll.rises,
                    g.flee.style,
                    g.flee.speed(),
                    g.leap.far,
                    g.leap.high,
                    g.flight,
                    g.flies_at,
                    g.beats
                );
                // What it throws up comes down by the pull and nothing else.
                assert!((g.pull * g.leap.air.powi(2) / 8.0 - g.leap.high).abs() < 1e-3);
                // Over stiff legs none goes faster than it falls.
                for w in [g.stroll, g.flee] {
                    let leg = b.legs[0].min(b.legs[1]);
                    assert!(w.style != Style::Steps || w.speed().powi(2) < 1.01 * g.pull * leg);
                }
            }
            for two in all.windows(2) {
                assert!(two[1].load > two[0].load && two[1].leap.high <= two[0].leap.high);
                assert!(two[1].flight <= two[0].flight);
            }
            // Where it is light it goes in bounds and where it is heavy it
            // steps, and in the end it does not get up.
            assert_ne!(all[0].flee.style, Style::Steps, "{kind:?}");
            assert_eq!(all[5].stroll.style, Style::Steps, "{kind:?}");
            assert!(all[2].stands() && all[2].load < 0.5, "{kind:?}");
        }
    }
}
