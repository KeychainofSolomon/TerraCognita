//! The roc: a carrion bird grown past what a bird can be, with a jackdaw's
//! nape and a vulturine parrot's bare, hooked face, and built as the great
//! pterosaurs were: it walks on its folded wings, throws itself into the air
//! with them, and is little more than hollow bone, air and feather. It is as
//! large as can still fly here; `flight.rs` reckons that it can, and
//! `roc/motion.rs` says how it moves.
//!
//! One body serves standing, launching and flying, face for face, and wears
//! one painted skin. Its measures are written small: [`GREAT`] times that is
//! what it is.

pub(super) mod motion;

pub use motion::{FLIES, HANGS, LAUNCHED, LEAPS, Moment, TAKES};

use super::body::Part;
use super::flier::Flier;
use super::flight::Flight;
use super::parts::Dab;
use super::wings::Wings;
use super::{Beast, DARK, Hide, Rib, lot, smooth};
use crate::gravity::Pull;
use glam::{Quat, Vec3};
use motion::{ARM, Held, along};

/// The jackdaw's black, cold and glossy, is what the bird is. Nothing red may
/// be mixed into it: so dark, a trace of it turns the whole bird brown.
const BLACK: Vec3 = Vec3::new(0.0030, 0.0040, 0.0066);
/// The parrot's red glows out from under it: on the belly, beneath the wings,
/// at the roots of the feathers near the body.
const SCARLET: Vec3 = Vec3::new(0.0900, 0.0060, 0.0048);
const BLOOD: Vec3 = Vec3::new(0.052, 0.013, 0.010);
/// And one thing on it is not: the ruff.
const WHITE: Vec3 = Vec3::new(0.93, 0.95, 1.00);
const FACE: Vec3 = Vec3::new(0.046, 0.025, 0.022);
const FOOT: Vec3 = Vec3::new(0.044, 0.030, 0.024);

/// From the rump, up the breast, to the root of the beak: how wide it is and
/// how far it reaches up and down. Where its trunk and neck lie follows from
/// how it holds itself; its head is drawn where it stands here, and moved.
const PERCHED: [Rib; 17] = [
    (-0.520, 0.500, 0.000, 0.009, 0.009, 0.009, 0.000),
    (-0.470, 0.515, 0.000, 0.053, 0.037, 0.035, 0.000),
    (-0.370, 0.550, 0.000, 0.093, 0.067, 0.067, 0.000),
    (-0.240, 0.605, 0.000, 0.127, 0.091, 0.107, 0.000),
    (-0.100, 0.675, 0.000, 0.157, 0.111, 0.144, 0.000),
    (0.040, 0.755, 0.000, 0.178, 0.128, 0.186, 0.000),
    (0.170, 0.848, 0.000, 0.180, 0.139, 0.190, 0.000),
    (0.275, 0.945, 0.000, 0.163, 0.135, 0.169, 0.000),
    (0.350, 1.030, 0.000, 0.138, 0.121, 0.130, 0.000),
    (0.412, 1.090, 0.000, 0.126, 0.117, 0.120, 0.000),
    (0.474, 1.136, 0.000, 0.109, 0.103, 0.101, 0.000),
    (0.540, 1.160, 0.000, 0.104, 0.090, 0.092, 0.000),
    (0.605, 1.168, 0.000, 0.100, 0.074, 0.086, 0.200),
    (0.665, 1.162, 0.000, 0.090, 0.060, 0.078, 0.350),
    (0.715, 1.150, 0.000, 0.070, 0.048, 0.066, 0.250),
    (0.750, 1.140, 0.000, 0.042, 0.030, 0.040, 0.000),
    (0.760, 1.136, 0.000, 0.004, 0.004, 0.004, 0.000),
];
/// How many times as large as the numbers of this page it is.
pub const GREAT: f32 = 1.95;

/// The middle line of its trunk when that lies level, from the tail on.
const TRUNK: [(f32, f32); 9] = [
    (-0.640, 0.010),
    (-0.590, 0.010),
    (-0.470, 0.005),
    (-0.310, 0.000),
    (-0.130, 0.000),
    (0.055, 0.000),
    (0.225, 0.005),
    (0.370, 0.015),
    (0.490, 0.030),
];

/// Where the ruff ends and the bare face begins.
const NAPE: f32 = 10.2;

impl Flier {
    /// The roc, as its launch hands it over: its wings up, still rising.
    pub fn launched(flight: Flight, pull: Pull, air: f64) -> Self {
        let up = LEAPS * GREAT;
        let falls = pull.get() * f64::from(HANGS);
        let height = f64::from(LAUNCHED.y * GREAT);
        Self::thrown(
            flight,
            pull,
            air,
            height,
            up.x.into(),
            f64::from(up.y) - falls,
        )
    }
}

impl Beast {
    /// The roc at a moment, its beak towards x. In a launch it moves on and
    /// up from where it stood. Its faces are the same ones at all times.
    pub(super) fn roc(crunched: bool, moment: Moment) -> Self {
        let held = Held::at(moment, 1);
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        // The spine as it is bent now.
        let mut spine = PERCHED;
        for (k, r) in spine.iter_mut().enumerate().take(TRUNK.len()) {
            let at = held.turned(Vec3::new(TRUNK[k].0, TRUNK[k].1, 0.0));
            (r.0, r.1) = (at.x, at.y);
        }
        let end = TRUNK.len() - 1;
        let base = Vec3::new(spine[end].0, spine[end].1, 0.0);
        let nape = base + held.neck;
        // The neck leaves the trunk the way that lies, and comes level.
        let (s, c) = held.pitch.sin_cos();
        let bow = base + Vec3::new(c, s, 0.0) * held.neck.length() * 0.45;
        for (k, t) in [(end + 1, 0.36f32), (end + 2, 0.70)] {
            let at = base.lerp(bow, t).lerp(bow.lerp(nape, t), t);
            (spine[k].0, spine[k].1) = (at.x, at.y);
        }
        let first = PERCHED[end + 3];
        let head = nape - Vec3::new(first.0, first.1, 0.0);
        for r in &mut spine[end + 3..] {
            r.0 += head.x;
            r.1 += head.y;
        }
        b.roc_body(&spine, head);
        for s in [-1.0f32, 1.0] {
            let held = Held::at(moment, usize::from(s > 0.0));
            b.roc_wing(&held, s);
            b.hind_leg(&held, s);
        }
        let root = held.turned(Vec3::new(-0.560, 0.012, 0.0));
        let way = held.turned(Vec3::new(-1.560, -0.030, 0.0)) - root;
        b.tail(root, way.normalize(), 0.075 + 0.125 * held.open);
        if let Moment::Flies(w) = moment {
            b.leans(&w, held.turned(Vec3::ZERO), base.x);
        }
        b.weathered(0.0).sized(GREAT)
    }

    /// Leant over into a turn, all but the head, which stays level and looks
    /// where it likes; and the tail twisted against the rest.
    fn leans(&mut self, w: &Wings, middle: Vec3, neck: f32) {
        let turned = |p: Vec3| {
            let q = p - middle;
            let near = smooth(0.42, 0.30, q.z.abs());
            let head = near * smooth(neck, neck + 0.36, p.x);
            let tail = near * smooth(-0.55, -1.05, q.x);
            let roll = Quat::from_rotation_x(w.banks * (1.0 - 0.88 * head) + w.steers * tail);
            let hinge = Vec3::new(neck + 0.10 - middle.x, 0.0, 0.0);
            let look = Quat::from_rotation_y(w.looks * head);
            middle + roll * (hinge + look * (q - hinge))
        };
        for c in &mut self.corners {
            c.at = turned(c.at);
        }
        for r in &mut self.solid {
            r.ends = r.ends.map(turned);
        }
    }

    /// Its trunk, neck and head.
    fn roc_body(&mut self, spine: &[Rib], head: Vec3) {
        let b = self;
        let crunched = b.crunched;
        let sides = if crunched { (12, 5) } else { (18, 8) };
        let ink = |k: usize, s: f32| {
            let k = k as f32;
            let front = smooth(0.35, -0.25, s);
            let red = smooth(7.0, 3.6, k) * front;
            let tint = BLACK.lerp(SCARLET, 0.85 * red);
            // Down under the ruff, so that nothing dark shows through it.
            let tint = tint.lerp(WHITE * 0.45, smooth(8.0, 8.9, k));
            let tint = tint.lerp(FACE, smooth(NAPE, NAPE + 1.0, k));
            let hide = if k > NAPE {
                Hide::Cracks
            } else {
                Hide::Feathers
            };
            (hide, tint, 0.0)
        };
        b.mantle(spine, (0.16, 0.84), sides.0, ink);
        b.mantle(spine, (-0.16, 0.16), sides.1, ink);
        b.trunk(spine);
        // The beak: deep, black, hooked well past the lower one, and open.
        let beak = [
            (head + Vec3::new(0.690, 1.150, 0.0), 0.064),
            (head + Vec3::new(0.755, 1.146, 0.0), 0.062),
            (head + Vec3::new(0.820, 1.124, 0.0), 0.053),
            (head + Vec3::new(0.872, 1.078, 0.0), 0.038),
            (head + Vec3::new(0.892, 1.016, 0.0), 0.020),
            (head + Vec3::new(0.872, 0.950, 0.0), 0.0),
        ];
        b.tube(&beak, 8, Hide::Horn, (DARK * 1.1, DARK * 0.6));
        b.bone(Part::Trunk, &beak[..5]);
        let lower = [
            (head + Vec3::new(0.640, 1.098, 0.0), 0.048),
            (head + Vec3::new(0.725, 1.050, 0.0), 0.042),
            (head + Vec3::new(0.785, 1.016, 0.0), 0.028),
            (head + Vec3::new(0.815, 1.010, 0.0), 0.0),
        ];
        b.tube(&lower, 7, Hide::Horn, (DARK * 1.0, DARK * 0.6));
        b.bone(Part::Trunk, &lower[..3]);
        // The jaw it sits in: skin that runs from the throat to the horn, so
        // that the lower beak grows out of the head and does not hang on it.
        let jaw = [
            (head + Vec3::new(0.505, 1.110, 0.0), 0.060),
            (head + Vec3::new(0.575, 1.122, 0.0), 0.084),
            (head + Vec3::new(0.640, 1.102, 0.0), 0.068),
            (head + Vec3::new(0.690, 1.074, 0.0), 0.050),
            (head + Vec3::new(0.722, 1.054, 0.0), 0.036),
        ];
        b.tube(&jaw, 9, Hide::Cracks, (BLACK * 1.3, FACE));
        b.bone(Part::Trunk, &jaw);
        // The mouth within, and the tongue.
        b.tube(
            &[
                (head + Vec3::new(0.660, 1.106, 0.0), 0.046),
                (head + Vec3::new(0.735, 1.080, 0.0), 0.030),
                (head + Vec3::new(0.775, 1.058, 0.0), 0.016),
                (head + Vec3::new(0.798, 1.050, 0.0), 0.0),
            ],
            6,
            Hide::Globe,
            (BLOOD * 0.25, BLOOD * 0.9),
        );
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            let set = |x: f32, y: f32, z: f32| head + at(x, y, z);
            // The corner of the gape.
            b.lips(&[
                (set(0.735, 1.086, 0.046), 0.004),
                (set(0.690, 1.092, 0.062), 0.008),
                (set(0.645, 1.098, 0.078), 0.008),
                (set(0.612, 1.106, 0.086), 0.003),
            ]);
            let on = |k: f32, turn: f32, high: f32| {
                let (p, out) = Self::on_skin(spine, k, 0.5 + s * turn);
                (p + out * high, out)
            };
            // The eye of a thing that hunts: no round in it but the pupil,
            // cut off above by one straight edge of bone that falls towards
            // the beak, and from below by the lid that rises to meet it.
            let (eye, out) = on(13.0, 0.196, 0.000);
            b.hunting_eye(
                (eye, (out + Vec3::X * 0.22).normalize()),
                0.037,
                Vec3::new(0.185, 0.120, 0.022),
                (FACE * 0.50, BLOOD * 0.40),
            );
            // Raw skin behind the eye.
            b.dabs.push(Dab {
                at: on(12.35, 0.215, 0.0).0,
                half: 0.034,
                ink: BLOOD * 0.75,
            });
            b.hole(
                set(0.748, 1.176, 0.048),
                at(0.2, 0.5, 0.9).normalize(),
                0.010,
            );
        }
        // The bare head is warty and scabbed, as a carrion bird's is.
        for n in 0..40 {
            let k = 10.6 + 3.2 * lot(n, 95);
            let turn = 0.5 + 0.62 * (lot(n, 96) - 0.5);
            // Not on its eyes.
            if (12.1..13.8).contains(&k) && ((turn - 0.5).abs() - 0.2).abs() < 0.085 {
                continue;
            }
            let (p, out) = Self::on_skin(spine, k, turn);
            let half = 0.007 + 0.009 * lot(n, 97);
            let ink = [BLOOD * 1.2, FACE * 1.5, DARK][n % 3];
            b.wart(p, out, half, half * 0.9, ink);
        }
        // Dried blood and dust on breast and back, and where it is worn.
        for n in 0..22 {
            let (k, turn) = (2.5 + 6.0 * lot(n, 98), lot(n, 99));
            let ink = [BLOOD * 0.9, BLACK * 0.5, BLACK][n % 3];
            b.dabs.push(Dab {
                at: Self::on_skin(spine, k, turn).0,
                half: 0.022 + 0.040 * lot(n, 100),
                ink,
            });
        }
        b.roc_ruff(spine);
    }

    /// The tail: long, stiff, and spread by so much.
    fn tail(&mut self, root: Vec3, way: Vec3, fan: f32) {
        for n in 0..5 {
            let f = n as f32 - 2.0;
            self.feather(
                root + Vec3::new(0.0, -0.006 * f.abs(), 0.026 * f),
                (way + Vec3::Z * fan * f).normalize(),
                Vec3::new(way.y, -way.x, 0.10 * f),
                (
                    (0.45 - 0.022 * f.abs()) * [0.92, 1.0, 0.74, 0.98, 0.82][n],
                    0.040 + 0.10 * fan,
                ),
                (BLACK, BLACK * 1.5),
            );
        }
    }

    /// Two rows of loose, hackled feathers round the neck, that stand off it.
    fn roc_ruff(&mut self, spine: &[Rib]) {
        for (row, (k, many, long)) in [(8.4, 14, 0.235), (9.4, 13, 0.195)].into_iter().enumerate() {
            for n in 0..many {
                let own = lot(20 * row + n, 91);
                let turn = (n as f32 + 0.5 * row as f32 + 0.3 * own) / many as f32;
                let (root, out) = Self::on_skin(spine, k, turn);
                let tint = WHITE * (0.70 + 0.30 * own);
                let way = (Vec3::new(-0.62, -0.42, 0.0) + out * 1.05).normalize();
                self.feather(
                    root - out * 0.012,
                    way,
                    out,
                    (long * (0.8 + 0.4 * own), 0.050),
                    (tint * 0.40, tint),
                );
            }
        }
    }

    /// A wing, from folded to spread. All of it is laid out along the bones
    /// of the arm: so far out, so far behind them, so far above.
    fn roc_wing(&mut self, held: &Held, s: f32) {
        let side = |p: Vec3| Vec3::new(p.x, p.y, p.z * s);
        let open = held.open;
        let end: f32 = ARM.iter().sum();
        let knuckles = end - ARM[3];
        let set = |far: f32, behind: f32, above: f32| {
            let (at, _, trail, up) = along(held, far);
            side(at + trail * behind + up * above)
        };
        // How far behind the bones the small feathers lie: gathered in when
        // it is shut.
        let thins = |far: f32| 1.0 - 0.97 * smooth(knuckles, end, far);
        let cover = |far: f32| {
            let whole = 0.42 - 0.26 * smooth(knuckles * 0.85, end, far);
            let shut = 0.24 - 0.17 * smooth(knuckles * 0.70, knuckles, far);
            (shut + (whole - shut) * open) * thins(far)
        };
        let grid = if self.crunched { (3, 12) } else { (5, 20) };
        let above = |u: f32, far: f32| {
            let front = (0.030 + 0.040 * open) * thins(far);
            let behind = -front + (front + cover(far)) * u;
            let bulge = (std::f32::consts::PI * u.powf(0.7)).sin();
            (
                behind,
                (0.034 + (0.026 + 0.022 * open) * bulge) * (0.3 + 0.7 * thins(far)),
            )
        };
        self.sheet(grid, Hide::Feathers, |u, v| {
            let far = v * end;
            let (behind, h) = above(u, far);
            // Black, with more gloss where the bones are.
            let near = 1.0 - far / end;
            let tint = BLACK * (1.0 + 0.6 * near * (1.0 - u));
            (set(far, behind, h), tint)
        });
        // The red is on the underside, and is seen from below.
        self.sheet(grid, Hide::Feathers, |u, v| {
            let far = v * end;
            let (behind, h) = above(u, far);
            let near = 1.0 - far / end;
            (
                set(far, behind, h * 0.35 - 0.050 * (1.0 - u)),
                BLACK.lerp(SCARLET, 0.85 * smooth(0.25, 0.85, near)),
            )
        });
        // The bones: thin for what they carry, being hollow, and stoutest
        // where a leap would break them.
        let at = |k: usize| side(held.arm[k]);
        let part = |a: usize, t: f32| at(a).lerp(at(a + 1), t);
        let upper = [
            (at(0), 0.100),
            (part(0, 0.45), 0.094),
            (at(1), 0.062),
            (part(1, 0.25), 0.070),
            (part(1, 0.75), 0.048),
            (at(2), 0.050),
        ];
        self.tube(&upper, 7, Hide::Feathers, (BLACK * 1.5, BLACK));
        // The hand is bare, scaled as a foot is, for it walks on it.
        let hand = [
            (part(1, 0.94), 0.042),
            (at(2), 0.052),
            (part(2, 0.30), 0.040),
            (part(2, 0.80), 0.040),
            (at(3), 0.054),
        ];
        self.plated(&hand, 7, 5.0, (FOOT * 0.8, FOOT));
        self.tube(
            &[(at(3), 0.030), (part(3, 0.5), 0.018), (at(4), 0.0)],
            6,
            Hide::Feathers,
            (BLACK * 1.3, BLACK),
        );
        let limb = Part::Limb(4 + u8::from(s > 0.0));
        self.bone(limb, &upper);
        self.bone(limb, &hand[1..]);
        // Three fingers that are left free: short, clawed, spread on the
        // ground and shut in the air.
        let knuckle = at(3);
        for (aside, long) in [(-0.62f32, 0.110), (0.0, 0.140), (0.62, 0.115)] {
            let flat = Vec3::new(aside.cos(), -0.05, aside.sin() * s);
            let shut = side(held.arm[3] - held.arm[2]).normalize() * 0.8
                + Vec3::new(-0.3, -0.4, aside * 0.5 * s);
            let way = flat.lerp(shut, held.shut).normalize();
            let toe = [
                (knuckle, 0.030),
                (knuckle + way * long * 0.6 + Vec3::Y * 0.008, 0.026),
                (knuckle + way * long, 0.020),
            ];
            self.plated(&toe, 6, 6.0, (FOOT * 0.9, FOOT * 0.7));
            let curl = way.cross(Vec3::Z * s).normalize_or(Vec3::Y) * 0.9;
            self.claw(toe[2].0, way, curl, 0.019, 0.085);
        }
        // The feathers that carry it: along the arm close by each other,
        // and on the finger spread like fingers, bent up by the weight; when
        // it is shut they lie along the finger in one bundle.
        for n in 0..12 {
            let own = lot(n + if s > 0.0 { 20 } else { 0 }, 131);
            let far = 0.05 + (knuckles - 0.08) * n as f32 / 11.0;
            let (at, bone, trail, up) = along(held, far);
            // Shut, those of the arm hang and those of the hand are drawn up,
            // clear of the ground it walks on.
            let hand = smooth(0.55, 1.0, far / knuckles);
            let lean = (0.55 - 1.30 * hand) * (1.0 - open);
            let way = (trail * lean.cos() + bone * lean.sin() - up * 0.02).normalize();
            let long = (0.44 + 0.08 * own) * (open + (0.95 - 0.40 * hand) * (1.0 - open));
            let root = at + trail * cover(far) * 0.66 + up * 0.018;
            self.bent_feather(
                held.bend * 0.35,
                side(root),
                side(way),
                side(up),
                (long, 0.105),
                (
                    BLACK.lerp(SCARLET, 0.75 * smooth(0.45, 0.80, 1.0 - far / end)),
                    BLACK * (0.9 + 0.8 * own),
                ),
            );
        }
        for n in 0..9 {
            let f = n as f32 / 8.0;
            let which = n + if s > 0.0 { 20 } else { 0 };
            let far = knuckles + ARM[3] * (0.01 + 0.99 * f);
            let (at, bone, trail, up) = along(held, far);
            let turn = (0.18 + 1.24 * f) * open + (1.36 + 0.16 * f) * (1.0 - open);
            // Some of them have been broken.
            let whole = [1.0, 0.98, 0.86, 1.0, 0.97, 1.0, 0.90, 1.0][(which * 3) % 8];
            let long = (0.58 + 0.40 * (std::f32::consts::PI * (0.18 + 0.60 * f)).sin()) * whole;
            let way = trail * turn.cos() + bone * turn.sin() + up * (0.04 + 0.13 * f) * open;
            let root = at + trail * 0.05 * (1.0 - f) + up * 0.015;
            self.bent_feather(
                held.bend * (0.5 + 0.7 * f),
                side(root),
                side(way.normalize()),
                side(up),
                (long, 0.058 - 0.012 * f),
                (BLACK * 1.4, BLACK * 0.8),
            );
        }
    }

    /// A hind leg. It carries what the arms do not: a thigh that is part of
    /// the flank, a feathered calf, and a broad foot, set down almost flat.
    fn hind_leg(&mut self, held: &Held, s: f32) {
        let side = |p: Vec3| Vec3::new(p.x, p.y, p.z * s);
        let at = |k: usize| side(held.leg[k]);
        let part = |a: usize, t: f32| at(a).lerp(at(a + 1), t);
        let limb = Part::Limb(u8::from(s > 0.0));
        let thigh = [
            (part(0, -0.22), 0.070),
            (part(0, 0.12), 0.118),
            (part(0, 0.60), 0.100),
            (at(1), 0.074),
            (part(1, 0.26), 0.072),
            (part(1, 0.62), 0.046),
            (part(1, 0.86), 0.030),
        ];
        self.tube(
            &thigh,
            9,
            Hide::Feathers,
            (BLACK.lerp(SCARLET, 0.35), BLACK),
        );
        self.bone(limb, &thigh);
        // Hackles down the back of thigh and calf, longest at the top.
        for n in 0..8 {
            let f = n as f32 / 7.0;
            let (k, t) = if f < 0.4 {
                (0, 0.45 + f)
            } else {
                (1, (f - 0.4) * 1.25)
            };
            let down = (held.leg[k + 1] - held.leg[k]).normalize();
            let back =
                (-Vec3::X * (1.0 - held.shut) - Vec3::Y * held.shut + down * 0.2).normalize();
            let out = (back + Vec3::Z * (0.9 * (n % 3) as f32 - 0.7)).normalize();
            let own = lot(n + if s > 0.0 { 20 } else { 0 }, 93);
            self.feather(
                side(held.leg[k].lerp(held.leg[k + 1], t) + out * (0.070 - 0.040 * f)),
                side((out * 0.30 + down).normalize()),
                side(out),
                ((0.20 - 0.08 * f) * (0.8 + 0.4 * own), 0.034),
                (BLACK, BLACK.lerp(SCARLET, 0.30 * own)),
            );
        }
        let shank = [
            (part(1, 0.76), 0.033),
            (part(1, 0.94), 0.033),
            (at(2), 0.042),
            (part(2, 0.45), 0.036),
            (at(3), 0.044),
        ];
        self.plated(&shank, 7, 5.0, (FOOT * 0.8, FOOT * 0.75));
        self.bone(limb, &shank);
        let foot = at(3);
        let back = side(held.leg[3] - held.leg[2]).normalize();
        for (turn, long) in [
            (-0.46f32, 0.165),
            (0.04, 0.200),
            (0.52, 0.170),
            (2.95, 0.095),
        ] {
            let flat = Vec3::new(turn.cos(), 0.0, turn.sin() * s);
            let shut = back + Vec3::new(0.0, -0.35, 0.35 * turn.sin() * s);
            let way = flat.lerp(shut, held.shut).normalize();
            let toe = [
                (foot, 0.038),
                (foot + way * long * 0.5 + Vec3::Y * 0.012, 0.033),
                (foot + way * long - Vec3::Y * 0.012, 0.026),
            ];
            self.plated(&toe, 6, 6.0, (FOOT * 0.8, FOOT * 0.6));
            if held.shut < 0.5 {
                self.bone(limb, &toe);
            }
            self.claw(
                toe[2].0 + Vec3::Y * 0.004,
                way,
                Vec3::Y * (0.9 - 1.6 * held.shut),
                0.024,
                0.110,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It is in balance. Standing, its weight falls between its hands and its
    /// feet, the most of it on the arms, which have the most muscle. On the
    /// wing it hangs under where the wings are lifted, a quarter behind their
    /// front edge, or it would tip over.
    #[test]
    fn it_is_in_balance() {
        let held = Held::at(Moment::Stands, 1);
        let middle = Beast::roc(true, Moment::Stands).middle() / GREAT;
        let arms = (middle.x - held.leg[3].x) / (held.arm[3].x - held.leg[3].x);
        println!("{:.0} parts in a hundred on its arms", arms * 100.0);
        assert!((0.50..0.72).contains(&arms));
        let held = Held::at(Moment::Flies(Wings::STILL), 1);
        let middle = Beast::roc(true, Moment::Flies(Wings::STILL)).middle() / GREAT;
        let end: f32 = ARM.iter().sum();
        let lifted = (0..40)
            .map(|n| along(&held, end * (n as f32 + 0.5) / 40.0).0.x - 0.12)
            .sum::<f32>()
            / 40.0;
        println!("weight at {:.2}, lifted at {lifted:.2}", middle.x);
        assert!((middle.x - lifted).abs() < 0.08);
    }
}
