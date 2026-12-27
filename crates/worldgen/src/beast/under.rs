//! What is under the skin: the same body with its fat laid bare, its muscle,
//! or its bones alone. It stands and moves on the same skeleton, and is as
//! thick as `body.rs` has it: what is seen here is what holds the skin out.

use super::flesh::{Layer, Site, Stuff, layered};
use super::motion::{Limb, Rig};
use super::paint::cloud;
use super::upright::{SKULL, Upright, leg_at, of_leg};
use super::{BONE, Beast, DARK, Hide, Rib, smooth};
use glam::Vec3;
use std::f32::consts::TAU;

const RED: Vec3 = Vec3::new(0.150, 0.020, 0.016);
const YELLOW: Vec3 = Vec3::new(0.330, 0.205, 0.060);
const BLEACHED: Vec3 = Vec3::new(0.360, 0.300, 0.190);

impl Beast {
    /// It without its skin, down to a layer.
    pub fn peeled(kind: &Upright, layer: Layer) -> Self {
        let mut b = Self {
            crunched: true,
            ..Self::default()
        };
        let stuff = Stuff::of(kind);
        let whole = kind.spine();
        let spine = layered(&whole, &stuff, layer);
        if layer == Layer::Bone {
            b.bones(kind, &stuff, &whole);
        } else {
            b.flayed(kind, &stuff, &spine, layer);
        }
        let arms = [-1.0, 1.0].map(|s| kind.arm_at(s, stuff.wider()).0);
        let rig = Rig::new(kind, &whole, arms);
        b.rigged(rig, 1.0 + 0.075 * kind.tall).trimmed()
    }

    /// Muscle, or the fat over it.
    fn flayed(&mut self, kind: &Upright, stuff: &Stuff, spine: &[Rib], layer: Layer) {
        let (hide, ink) = match layer {
            Layer::Fat => (Hide::Fat, YELLOW),
            _ => (Hide::Meat, RED),
        };
        self.limb_is(Limb::Trunk);
        // The head is skull with little on it.
        self.mantle(spine, (0.0, 1.0), 16, |k, _| {
            let bare = if k >= SKULL { 0.55 } else { 0.0 };
            (hide, ink.lerp(BLEACHED, bare), 1.0)
        });
        let from = self.corners.len();
        self.jaws(kind, hide, ink.lerp(BLEACHED, 0.35));
        self.hung_from(from, kind);
        for s in [-1.0f32, 1.0] {
            let side = usize::from(s > 0.0);
            self.limb_is(Limb::Leg(side));
            let (leg, step) = leg_at(s);
            let leg = Self::fleshed(stuff, &leg, layer, of_leg);
            self.limb(&leg, 12, hide, (ink, ink), Some((0.0, 1.0)));
            self.limb_is(Limb::Foot(side));
            self.toes(s, step, 0.030, hide, ink * 0.9);
            self.limb_is(Limb::Arm(side));
            let arm = kind.arm_places(s, stuff.wider());
            let arm = Self::fleshed(stuff, &arm, layer, |_| Site::Arm);
            self.limb(&arm, 12, hide, (ink, ink), Some((0.0, 1.0)));
            self.limb_is(Limb::Hand(side));
            self.fingers(kind, stuff, s, 0.019, hide, ink * 0.9);
        }
    }

    /// The bones: a spine of beads, ribs and pelvis, the skull, the limbs.
    fn bones(&mut self, kind: &Upright, stuff: &Stuff, spine: &[Rib]) {
        let ink = (BLEACHED, BLEACHED * 0.70);
        self.limb_is(Limb::Trunk);
        let along = |k: f32, up: f32| Self::on(spine, k, (0.0, up)).0;
        // They lie nearer the back than the belly.
        let core = |k: f32| {
            let low = along(k, -1.0);
            low.lerp(along(k, 1.0), if k < 7.0 { 0.55 } else { 0.72 })
        };
        let mut k = 0.4f32;
        while k < SKULL as f32 - 0.2 {
            let thick = 0.012 + 0.028 * smooth(0.0, 8.0, k) * smooth(24.0, 15.0, k);
            let next = k + if k < 8.0 { 0.32 } else { 0.40 };
            let (a, b) = (core(k), core(next));
            let way = (b - a) * 0.40;
            let mid = a.lerp(b, 0.5);
            self.limb(
                &[
                    (mid - way, thick * 1.10),
                    (mid, thick * 0.78),
                    (mid + way, thick * 1.10),
                ],
                9,
                Hide::Skeletal,
                ink,
                None,
            );
            // The spike on it, that muscle hangs on.
            let up = along(k, 1.0) - core(k);
            let tip = mid + up * 0.72 - way * 0.8;
            let root = mid + up.normalize_or(Vec3::Y) * thick * 0.5;
            self.limb(
                &[(root, thick * 0.55), (tip, thick * 0.20)],
                5,
                Hide::Skeletal,
                ink,
                None,
            );
            k = next;
        }
        let frame = stuff.trunk(13.0, Layer::Bone).x / stuff.trunk(13.0, Layer::Fat).x;
        for s in [-1.0f32, 1.0] {
            // From the spine round to the breastbone, and down on the way.
            for n in 0..9 {
                let cut = 10.9 + 0.52 * n as f32;
                let places: Vec<(Vec3, f32)> = (0..=6)
                    .map(|i| {
                        let t = i as f32 / 6.0;
                        let (up, aside) = (1.25 - 2.55 * t).sin_cos();
                        let slope = cut - 0.9 * (t * 1.3).min(1.0) + 0.5 * t * t;
                        let to = (aside * s * frame * 1.12, up * frame * 1.05);
                        let at = Self::on(spine, slope, to).0;
                        let at = if i == 0 { at.lerp(core(cut), 0.75) } else { at };
                        (at, 0.0125 - 0.003 * t)
                    })
                    .collect();
                self.limb(&places, 6, Hide::Skeletal, ink, None);
            }
            // A blade over them, the collarbone, and half a pelvis.
            let (arm, _) = kind.arm_at(s, stuff.wider());
            let blade = Self::on(spine, 12.2, (0.62 * s, 0.62)).0;
            let throat = Self::on(spine, 14.2, (0.10 * s, -0.30)).0;
            self.limb(
                &[
                    (arm.shoulder, 0.030),
                    (arm.shoulder.lerp(blade, 0.5), 0.042),
                    (blade, 0.012),
                ],
                6,
                Hide::Skeletal,
                ink,
                None,
            );
            self.limb(
                &[(arm.shoulder, 0.020), (throat, 0.016)],
                6,
                Hide::Skeletal,
                ink,
                None,
            );
            let hip = Vec3::new(-0.150, 1.000, 0.150 * s);
            for (cut, to, half) in [
                (9.6, (0.62 * s, 0.35), 0.026),
                (6.9, (0.25 * s, -0.30), 0.022),
                (8.6, (0.10 * s, -0.72), 0.022),
            ] {
                let end = Self::on(spine, cut, to).0;
                self.limb(
                    &[(hip, 0.040), (hip.lerp(end, 0.55), half * 1.2), (end, half)],
                    7,
                    Hide::Skeletal,
                    ink,
                    None,
                );
            }
        }
        self.bare_skull(kind, spine);
        for s in [-1.0f32, 1.0] {
            let side = usize::from(s > 0.0);
            self.limb_is(Limb::Leg(side));
            let (leg, step) = leg_at(s);
            let hip = Vec3::new(-0.150, 1.000, 0.150 * s);
            let (knee, hock, ball) = (leg[5].0, leg[9].0, leg[11].0);
            self.long_bone(hip, knee, 0.034, 0.0);
            self.long_bone(knee, hock, 0.027, 0.0);
            self.long_bone(knee, hock, 0.013, 0.030 * s);
            self.long_bone(hock, ball, 0.024, 0.0);
            self.limb_is(Limb::Foot(side));
            self.toes(s, step, 0.017, Hide::Skeletal, BLEACHED);
            self.limb_is(Limb::Arm(side));
            let (arm, _) = kind.arm_at(s, stuff.wider());
            self.long_bone(arm.shoulder, arm.elbow, 0.027, 0.0);
            self.long_bone(arm.elbow, arm.wrist, 0.016, 0.014 * s);
            self.long_bone(arm.elbow, arm.wrist, 0.014, -0.014 * s);
            self.limb_is(Limb::Hand(side));
            self.fingers(kind, stuff, s, 0.0105, Hide::Skeletal, BLEACHED);
        }
    }

    /// A bone with a knob at both ends.
    fn long_bone(&mut self, a: Vec3, b: Vec3, half: f32, aside: f32) {
        let off = Vec3::Z * aside;
        let at = |t: f32| a.lerp(b, t) + off * (t * (1.0 - t) * 4.0).sqrt();
        self.limb(
            &[
                (at(0.00), half * 1.25),
                (at(0.06), half * 1.45),
                (at(0.18), half * 0.85),
                (at(0.50), half * 0.72),
                (at(0.82), half * 0.85),
                (at(0.94), half * 1.40),
                (at(1.00), half * 1.15),
            ],
            8,
            Hide::Skeletal,
            (BLEACHED, BLEACHED * 0.85),
            None,
        );
    }

    /// The skull: the head without what is on it, holes for eye and nose.
    fn bare_skull(&mut self, kind: &Upright, spine: &[Rib]) {
        let bony = |(k, r): (usize, &Rib)| {
            let k = k as f32 + SKULL as f32 - 1.0;
            let by = 0.70 + 0.18 * smooth(SKULL as f32, SKULL as f32 + 6.0, k);
            // Pinched before the eyes.
            let by = by * (1.0 - 0.14 * smooth(20.5, 22.5, k) * smooth(25.0, 23.0, k));
            (r.0, r.1, r.2, r.3 * by, r.4 * (by + 0.08), r.5 * 0.9, 1.0)
        };
        let head: Vec<Rib> = spine[SKULL - 1..].iter().enumerate().map(bony).collect();
        self.mantle(&head, (0.0, 1.0), 12, |_, s| {
            (Hide::Skeletal, BLEACHED * (0.80 + 0.20 * s.max(0.0)), 0.0)
        });
        let from = self.corners.len();
        self.jaws(kind, Hide::Skeletal, BLEACHED * 0.9);
        self.limb_is(Limb::Head);
        for s in [-1.0f32, 1.0] {
            for (at, half) in [
                (Vec3::new(0.862, 1.940, 0.094 * s), 0.036),
                (Vec3::new(0.742, 1.982, 0.108 * s), 0.017),
                (Vec3::new(1.140, 1.882, 0.066 * s), 0.014),
            ] {
                let out = Vec3::new(0.0, 0.004, 0.022 * s);
                self.tube(
                    &[(at, half), (at + out, half * 0.85)],
                    10,
                    Hide::Bare,
                    (DARK * 0.5, DARK * 0.25),
                );
            }
            // All of its teeth, as nothing hides them.
            for n in 0..9 {
                let t = n as f32 / 8.0;
                let at = Vec3::new(1.165 - 0.36 * t, 1.836 + 0.030 * t, s * (0.066 + 0.050 * t));
                let grown = if n == 1 || n == 6 {
                    0.09 * kind.fangs
                } else {
                    0.0
                };
                self.fang(at, 0.034 + grown);
            }
        }
        self.hung_from(from, kind);
    }

    /// The lower jaw, as a plain trough.
    fn jaws(&mut self, kind: &Upright, hide: Hide, ink: Vec3) {
        let thin = if hide == Hide::Skeletal { 0.72 } else { 0.95 };
        let rows = [
            (0.690, 1.858, 0.150, 0.120),
            (0.850, 1.862, 0.130, 0.080),
            (1.030, 1.838, 0.098, 0.050),
            (1.170, 1.812, 0.064, 0.030),
            (1.192, 1.808, 0.020, 0.010),
        ]
        .map(|(x, y, w, d)| (x, y - 0.004 * kind.fangs, w * thin, d * thin));
        self.limb_is(Limb::Jaw);
        self.shut_jaw(&rows, hide, (ink, ink * 0.9));
        for s in [-1.0f32, 1.0] {
            for n in 0..6 {
                let t = n as f32 / 5.0;
                let at = Vec3::new(1.150 - 0.27 * t, 1.812 + 0.040 * t, s * (0.060 + 0.034 * t));
                self.fang(at, -0.026);
            }
        }
    }

    /// The head hangs where the hunch has it.
    fn hung_from(&mut self, from: usize, kind: &Upright) {
        for c in &mut self.corners[from..] {
            c.at += kind.hang();
        }
    }

    fn toes(&mut self, s: f32, step: f32, half: f32, hide: Hide, ink: Vec3) {
        for (turn, long) in [
            (-0.50f32, 0.175f32),
            (0.0, 0.215),
            (0.50, 0.185),
            (2.75, 0.080),
        ] {
            let turn = (turn + 0.10) * s;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let root = Vec3::new(0.010 + step, 0.050, 0.252 * s) + out * 0.030;
            let mid = root + out * long * 0.55 + Vec3::Y * 0.010;
            let end = root + out * long - Vec3::Y * 0.012;
            self.limb(
                &[
                    (root, half * 1.15),
                    (root.lerp(mid, 0.5), half * 0.8),
                    (mid, half * 1.1),
                    (end, half * 0.7),
                ],
                7,
                hide,
                (ink, ink * 0.9),
                Some((0.0, 1.0)),
            );
            self.claw(end, out, Vec3::NEG_Y, 0.020, 0.080);
        }
    }

    fn fingers(&mut self, kind: &Upright, stuff: &Stuff, s: f32, half: f32, hide: Hide, ink: Vec3) {
        let (arm, _) = kind.arm_at(s, stuff.wider());
        let across = arm.palm.cross(arm.along) * s;
        let curl = if s < 0.0 { 0.50 } else { 0.34 };
        for n in 0..5 {
            let f = n as f32 / 3.0 - 0.5;
            let (root, way, long) = if n == 4 {
                let way = arm.along * 0.70 + across * 0.75 + arm.palm * 0.35;
                (arm.wrist + across * 0.020, way.normalize(), 0.165)
            } else {
                let way = (arm.along + across * f * 0.42).normalize();
                (arm.wrist + across * f * 0.040, way, 0.315)
            };
            let one = root + way * long * 0.62;
            let bent = (way + arm.palm * curl).normalize();
            let two = one + bent * long * 0.25;
            let last = (bent + arm.palm * curl).normalize();
            let three = two + last * long * 0.15;
            self.limb(
                &[
                    (root, half * 1.1),
                    (root.lerp(one, 0.35), half * 1.35),
                    (one, half * 1.15),
                    (two, half),
                    (three, half * 0.7),
                ],
                6,
                hide,
                (ink, ink * 0.9),
                Some((0.0, 1.0)),
            );
            self.claw(three, last, arm.palm, 0.014, 0.072);
        }
    }
}

/// The paint of meat: fibres along it, that gather into pale sinew where a
/// muscle ends, and dark clefts between one muscle and the next. `on` is how
/// far round and how far along it lies.
pub(super) fn meat_of(p: Vec3, n: Vec3, tint: Vec3, on: Vec3, deep: f32) -> Vec3 {
    let round = on.x * TAU;
    let (up, aside) = ((on.x - 0.25) * TAU).sin_cos();
    // Each muscle is a stretch along and a part of the way round, askew.
    let row = on.y * 5.0 + 0.35 * (round * 2.0).sin();
    let strand = on.x * 7.0 + 0.8 * (row * 1.7).sin();
    let (cleft, end) = (strand - strand.floor(), row - row.floor());
    let edge = smooth(0.13, 0.02, cleft.min(1.0 - cleft));
    let sinew = smooth(0.13, 0.03, end.min(1.0 - end)) * cloud(p, 0.035, 72);
    // A pale line runs down the belly.
    let line = smooth(0.10, 0.03, aside.abs()) * smooth(-0.6, -0.9, up);
    let fibre = cloud(Vec3::new(on.x * 46.0, on.y * 9.0, 0.0) + p * 0.6, 0.42, 71);
    let ink = tint * (0.42 + 1.15 * fibre) * (0.80 + 0.45 * cloud(p, 0.11, 73));
    let ink = ink.lerp(BONE * 0.95, 0.62 * sinew.max(0.8 * line));
    let ink = ink * (1.0 - 0.72 * edge);
    ink * (0.85 + 0.20 * n.y) * (1.0 - 0.60 * deep)
}

/// Fat: lobes pressed together, wet and uneven.
pub(super) fn fat_of(p: Vec3, n: Vec3, tint: Vec3, deep: f32) -> Vec3 {
    let lobe = cloud(p, 0.016, 74) * 0.55 + cloud(p, 0.036, 75) * 0.45;
    let seam = smooth(0.40, 0.30, lobe);
    let ink = tint * (0.55 + 0.80 * lobe) * Vec3::ONE.lerp(Vec3::new(0.85, 0.52, 0.34), seam);
    let red = smooth(0.62, 0.80, cloud(p, 0.10, 76));
    let ink = ink.lerp(ink * Vec3::new(0.95, 0.60, 0.45), red);
    ink * (0.85 + 0.20 * n.y) * (1.0 - 0.60 * deep)
}

/// Bone: worn on its knobs, brown where something still clings.
pub(super) fn bone_of(p: Vec3, n: Vec3, tint: Vec3, deep: f32) -> Vec3 {
    let grime = smooth(0.45, 0.75, cloud(p, 0.05, 77));
    let pit = smooth(0.66, 0.80, cloud(p, 0.012, 78));
    let ink = tint * (0.72 + 0.40 * cloud(p, 0.024, 79));
    let ink = ink * Vec3::ONE.lerp(Vec3::new(0.62, 0.48, 0.34), 0.75 * grime);
    ink * (1.0 - 0.35 * pit) * (0.82 + 0.26 * n.y) * (1.0 - 0.72 * deep)
}

#[cfg(test)]
mod tests {
    use super::super::{Flesh, Race};
    use super::*;

    /// Bones and meat lie within the skin, and move on the same skeleton.
    #[test]
    fn it_can_be_peeled() {
        for (race, female) in [(Race::Umber, true), (Race::Slate, false)] {
            let kind = Upright {
                flesh: Flesh::default(),
                ..Upright::new(race, female)
            };
            let skin = Beast::upright(&kind, true);
            let bounds = |b: &Beast| {
                let far = |f: fn(f32, f32) -> f32, z: f32| {
                    b.corners.iter().map(|c| c.at.z.abs()).fold(z, f)
                };
                far(f32::max, 0.0)
            };
            for layer in [Layer::Bone, Layer::Muscle, Layer::Fat] {
                let b = Beast::peeled(&kind, layer);
                println!("{race:?} {layer:?}: {} faces", b.triangles.len() / 3);
                assert!(b.triangles.len() / 3 < 6500);
                assert!(b.corners.iter().all(|c| c.at.is_finite() && c.at.y > -0.02));
                assert!(bounds(&b) < bounds(&skin) + 0.01);
                assert_eq!(b.rig.expect("bones").hangs.len(), b.corners.len());
            }
        }
    }
}
