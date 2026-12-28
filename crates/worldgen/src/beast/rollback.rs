//! The rollback: an armadillo laid out on a trilobite's plan. Both roll up,
//! and it is built for that: a head shield, bands that slide over each
//! other, and a tail shield, all set along one line that is nearly straight
//! when it walks and closes to a ring when it does not. The shell is three
//! lobes from side to side, and every band ends in a spine, so that the ball
//! has spines all round.

use super::body::Part;
use super::motion::Limb;
use super::parts::Dab;
use super::{BONE, Beast, DARK, Hide, lot, smooth};
use glam::Vec3;
use std::f32::consts::TAU;

const DUST: Vec3 = Vec3::new(0.088, 0.078, 0.062);
const SEAM: Vec3 = Vec3::new(0.018, 0.022, 0.012);
const RUST: Vec3 = Vec3::new(0.076, 0.026, 0.012);
const PINK: Vec3 = Vec3::new(0.076, 0.056, 0.047);

const LICHEN: Vec3 = Vec3::new(0.135, 0.130, 0.098);
const MOSS: Vec3 = Vec3::new(0.030, 0.042, 0.016);

/// Bands between the two shields.
const BANDS: usize = 9;
/// How long the shell is along its line, in metres.
const LONG: f32 = 1.30;

/// The line along which the shell lies: a place on it from 0, the tail, to
/// 1, the front of the head; with which way is outward and which is on.
pub(super) fn line(t: f32, rolled: bool) -> (Vec3, Vec3, Vec3) {
    if rolled {
        // Once round, the head shield closing over the tail's.
        let half = LONG / TAU * 0.93;
        let turn = TAU * (0.93 - 0.985 * t);
        let out = Vec3::new(turn.cos(), turn.sin(), 0.0);
        let on = Vec3::new(turn.sin(), -turn.cos(), 0.0);
        (
            Vec3::new(0.0, half * 1.42, 0.0) + out * half * 0.12,
            out,
            on,
        )
    } else {
        // A low arch, down at either end.
        let x = LONG * (t - 0.5);
        let bend = 0.80 * (t - 0.48);
        let out = Vec3::new(bend.sin(), bend.cos(), 0.0);
        let on = Vec3::new(bend.cos(), -bend.sin(), 0.0);
        (
            Vec3::new(x * 0.94, 0.250 - 0.36 * (t - 0.48).powi(2), 0.0),
            out,
            on,
        )
    }
}

/// How wide the shell is on either side, and how high it stands over its
/// line, along it.
fn girth(t: f32) -> (f32, f32) {
    let swell = (1.0 - (2.0 * (t - 0.47)).abs().powf(2.6)).max(0.0);
    (0.150 + 0.215 * swell, 0.120 + 0.215 * swell)
}

/// A place on the shell: `across` from -1 to 1, rim to rim.
fn shell(t: f32, across: f32, lift: f32, rolled: bool) -> Vec3 {
    let (mid, out, _) = line(t, rolled);
    let (wide, high) = girth(t);
    // Three lobes: a ridge along the middle, and a furrow on either side.
    let lobes = 0.055 * smooth(0.40, 0.16, across.abs())
        - 0.030 * smooth(0.18, 0.0, (across.abs() - 0.40).abs());
    let turn = across * if rolled { 1.18 } else { 1.42 };
    let (s, c) = turn.sin_cos();
    let (wide, high) = if rolled {
        (0.300, LONG / TAU * 1.30)
    } else {
        (wide, high)
    };
    mid + out * (c * high + lobes * high * 2.4 + lift) + Vec3::Z * s * (wide + lift)
}

impl Beast {
    /// The rollback, in metres, its head towards x: walking, or rolled up.
    pub(super) fn rollback_made(crunched: bool, rolled: bool, shuts: f32) -> Self {
        let mut b = Self {
            crunched,
            shuts,
            ..Self::default()
        };
        let across = if crunched { 14 } else { 22 };
        // From how far on each plate lies to how far: the tail shield, the
        // bands, the wide shield over the shoulders, the head's.
        let mut cuts = vec![(0.015, 0.215)];
        for k in 0..BANDS {
            let from = 0.200 + 0.043 * k as f32;
            cuts.push((from, from + 0.056));
        }
        cuts.push((0.585, 0.815));
        for (k, (from, to)) in cuts.iter().enumerate() {
            let own = lot(k, 81);
            let dye = DUST * (0.86 + 0.28 * own);
            let rows = if to - from > 0.1 { 4 } else { 1 };
            // Each lies over the one behind it: high at its hind edge.
            let place = |u: f32, v: f32| {
                let t = from + (to - from) * v;
                let side = 2.0 * u - 1.0;
                let at = shell(t, side, 0.034 * (1.0 - v), rolled);
                let furrow = smooth(0.13, 0.0, (side.abs() - 0.40).abs());
                let tint = dye.lerp(SEAM, 0.85 * smooth(0.45, 0.76, v) + 0.45 * furrow);
                let tint = tint.lerp(RUST, 0.55 * smooth(0.80, 1.0, side.abs()));
                (at, tint)
            };
            b.sheet((across, rows), Hide::Bosses, place);
            // Its hind edge is as thick as a finger.
            b.sheet((across, 1), Hide::Cracks, |u, v| {
                let side = 2.0 * u - 1.0;
                let lift = 0.034 - 0.040 * v;
                (shell(*from, side, lift, rolled), DARK.lerp(SEAM, 0.5))
            });
            // A spine at either rim, swept back.
            for s in [-1.0f32, 1.0] {
                let t = from + (to - from) * 0.45;
                let foot = shell(t, s, -0.004, rolled);
                let (_, out, on) = line(t, rolled);
                let long = 0.120 + 0.060 * smooth(0.0, 0.5, t) + 0.02 * own;
                let way = if rolled {
                    (Vec3::Z * s * 0.80 + out * 0.45 - on * 0.35).normalize()
                } else {
                    (Vec3::Z * s * 0.80 - on * 0.58 - out * 0.10).normalize()
                };
                b.tube(
                    &[
                        (foot - way * 0.03, 0.032),
                        (foot + way * long * 0.5, 0.020),
                        (foot + way * long - on * 0.02, 0.0),
                    ],
                    5,
                    Hide::Horn,
                    (RUST * 0.9, BONE * 0.42),
                );
            }
        }
        // Behind, under the rim of the tail's shield, it is flesh.
        if !rolled {
            let mid = line(0.015, false).0;
            b.sheet((across, 2), Hide::Bands, |u, v| {
                let rim = shell(0.015, 2.0 * u - 1.0, 0.004, false);
                let deep = Vec3::new(-0.018, -0.030, 0.0) * v;
                (rim.lerp(mid, v) + deep, PINK * (0.42 + 0.35 * v))
            });
        }
        // What has grown on it, and where it has been struck.
        for n in 0..34 {
            let (t, side) = (0.05 + 0.72 * lot(n, 86), 1.7 * (lot(n, 87) - 0.5));
            let ink = match n % 4 {
                0 => LICHEN,
                1 => RUST * 0.8,
                2 => MOSS,
                _ => DARK * 1.4,
            };
            b.dabs.push(Dab {
                at: shell(t, side, 0.015, rolled),
                half: 0.018 + 0.036 * lot(n, 88),
                ink,
            });
        }
        for n in 0..26 {
            let (t, side) = (0.04 + 0.76 * lot(n, 89), 1.5 * (lot(n, 90) - 0.5));
            let (_, out, _) = line(t, rolled);
            let half = 0.012 + 0.014 * lot(n, 94);
            let ink = if n % 3 == 0 { LICHEN } else { DUST * 0.7 };
            b.wart(shell(t, side, 0.020, rolled), out, half, half * 0.8, ink);
        }
        b.head_shield(rolled);
        if rolled {
            let (mid, _, _) = line(0.0, true);
            // One round body, and what is left of the sides is dark.
            for s in [-1.0f32, 1.0] {
                b.tube(
                    &[
                        (mid + Vec3::Z * s * 0.05, 0.235),
                        (mid + Vec3::Z * s * 0.225, 0.200),
                        (mid + Vec3::Z * s * 0.272, 0.070),
                    ],
                    12,
                    Hide::Bosses,
                    (DUST * 0.7, DUST * 0.55),
                );
            }
            b.solid.push(super::body::Rod {
                part: Part::Trunk,
                ends: [mid - Vec3::Z * 0.10, mid + Vec3::Z * 0.10],
                half: [0.325, 0.325],
            });
            return b.grounded().weathered(0.16).trimmed();
        }
        b.under_and_legs();
        b.grounded().weathered(0.16).trimmed()
    }

    /// The head's shield: a half moon with a dome in its middle, its ends
    /// drawn out into long spines, and an eye on either side of the dome.
    fn head_shield(&mut self, rolled: bool) {
        // Its own frame: over the snout when it walks, and drawn over the
        // tail's shield, on the round of the ball, when it is shut.
        let ahead = if rolled { 0.985 } else { 0.835 };
        let (mid, out, on) = line(ahead, rolled);
        let foot = mid + out * 0.155 - on * 0.03;
        let at = move |u: f32, v: f32| {
            // `u` from ear to ear, `v` from the neck to the brim.
            let turn = (u - 0.5) * TAU * 0.5;
            let (s, c) = turn.sin_cos();
            let dome = smooth(
                0.62,
                0.10,
                ((s * v * 1.55).powi(2) + (c * v * 0.95 - 0.36).powi(2)).sqrt(),
            );
            if rolled {
                let t = 0.800 + 0.235 * c * v;
                return shell(t, s * v * 1.02, 0.030 + 0.050 * dome, true);
            }
            let sink = 0.215 * (1.0 - (1.0 - v * v).max(0.0).sqrt() * 0.55 - 0.45 * (1.0 - v));
            foot + on * (c * v * 0.270)
                + Vec3::Z * s * v * 0.375
                + out * (0.085 - sink + 0.105 * dome)
        };
        let (across, along) = if self.crunched { (16, 6) } else { (24, 9) };
        self.sheet((across, along), Hide::Bosses, |u, v| {
            let brim = smooth(0.82, 1.0, v);
            let tint = (DUST * 1.05).lerp(SEAM, 0.30 * smooth(0.45, 0.62, v) * (1.0 - brim));
            (at(u, v), tint.lerp(RUST, 0.55 * brim))
        });
        // Under the brim.
        self.sheet((across, 1), Hide::Bare, |u, v| {
            (
                at(u, 1.0 - 0.35 * v) - out * 0.022 * v - out * 0.05 * v,
                DARK.lerp(PINK, 0.3 * v),
            )
        });
        if !rolled {
            let within = |u: f32| (at(u, 0.45) - out * 0.115, 0.105);
            self.bone(Part::Trunk, &[within(0.12), within(0.5), within(0.88)]);
        }
        for s in [-1.0f32, 1.0] {
            // The cheek spines run back along the shell.
            let root = at(0.5 + 0.47 * s, 0.93);
            let way = (-on * 0.86 + Vec3::Z * s * 0.50 + out * if rolled { 0.0 } else { -0.10 })
                .normalize();
            let bent = |t: f32| {
                if rolled {
                    // Laid along the round of the ball.
                    return shell(
                        0.80 - 0.26 * t,
                        s * (0.97 - 0.10 * t),
                        0.045 + 0.05 * t,
                        true,
                    );
                }
                root + way * 0.40 * t - Vec3::Z * s * 0.09 * t * t + out * 0.02 * t
            };
            self.tube(
                &[
                    (bent(-0.10), 0.010),
                    (bent(0.14), 0.032),
                    (bent(0.62), 0.018),
                    (bent(1.0), 0.0),
                ],
                6,
                Hide::Horn,
                (RUST, BONE * 0.46),
            );
            // The eye: a turret of shell, bent like a half moon, with rows
            // of round lenses all about its outer side.
            let mid = at(0.5 + 0.235 * s, 0.52);
            let lens = |t: f32, h: f32| {
                let turn = (t - 0.5) * 3.3;
                let ring = 0.074 - 0.018 * h;
                mid + on * (turn.sin() * ring * 1.15)
                    + Vec3::Z * s * (turn.cos() * ring - 0.012)
                    + out * (0.078 * h - 0.018)
            };
            self.sheet((8, 2), Hide::Globe, |t, h| {
                (lens(t, h), Vec3::new(0.020, 0.014, 0.010))
            });
            let from = self.corners.len();
            for row in 0..3 {
                let h = 0.30 + 0.25 * row as f32;
                for n in 0..7 {
                    let t = (n as f32 + 0.5 + 0.5 * (row % 2) as f32) / 7.8;
                    let place = lens(t, h);
                    let way = place - (mid + out * (0.078 * h - 0.030));
                    let amber = Vec3::new(0.210, 0.105, 0.030) * (0.7 + 0.5 * lot(7 * row + n, 85));
                    self.wart(place, way.normalize_or(out), 0.0112, 0.0080, amber);
                }
            }
            for c in &mut self.corners[from..] {
                c.hide = Hide::Globe;
            }
            // Its roof, with a pale edge.
            self.sheet((8, 1), Hide::Bosses, |t, h| {
                let back = mid + out * 0.044 - Vec3::Z * s * 0.050 + on * (t - 0.5) * 0.14;
                let edge = lens(t, 1.0) + (lens(t, 1.0) - mid) * 0.12;
                (edge.lerp(back, h) + out * 0.004, DUST * (1.7 - 0.7 * h))
            });
            self.dabs.push(Dab {
                at: mid - Vec3::Z * s * 0.05,
                half: 0.05,
                ink: SEAM,
            });
        }
    }

    fn under_and_legs(&mut self) {
        // The soft body under the shell.
        let spine: Vec<super::Rib> = [
            (-0.600, 0.200, 0.030),
            (-0.500, 0.205, 0.130),
            (-0.300, 0.210, 0.215),
            (-0.050, 0.215, 0.255),
            (0.200, 0.215, 0.235),
            (0.360, 0.210, 0.170),
            (0.470, 0.195, 0.105),
        ]
        .map(|(x, y, half)| (x, y, 0.0, half, half * 0.72, half * 0.50, 0.0))
        .to_vec();
        let sides = if self.crunched { 7 } else { 12 };
        self.mantle(&spine, (-0.30, 0.30), sides, |_, s| {
            (Hide::Bands, PINK * (0.62 + 0.20 * s), 0.0)
        });
        self.trunk(&spine);
        // The shell is what one bumps into.
        let dome: Vec<super::Rib> = (0..9)
            .map(|k| {
                let t = 0.03 + 0.10 * k as f32;
                let (mid, _, _) = line(t, false);
                let (wide, high) = girth(t);
                (mid.x, mid.y, 0.0, wide, high, 0.02, 0.0)
            })
            .collect();
        self.trunk(&dome);
        // The narrow snout, below the shield.
        let snout = [
            (Vec3::new(0.430, 0.215, 0.0), 0.088),
            (Vec3::new(0.545, 0.180, 0.0), 0.080),
            (Vec3::new(0.655, 0.128, 0.0), 0.056),
            (Vec3::new(0.745, 0.084, 0.0), 0.036),
            (Vec3::new(0.785, 0.066, 0.0), 0.027),
        ];
        self.plated(&snout, 10, 4.0, (PINK * 0.9, PINK * 0.55));
        self.bone(Part::Trunk, &snout);
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            self.hole(at(0.798, 0.070, 0.013), Vec3::X, 0.008);
            // The armadillo's own: small, weak, and wet.
            self.bead(
                (at(0.655, 0.158, 0.045), at(0.30, 0.42, 0.86)),
                0.0135,
                Vec3::new(0.070, 0.036, 0.016),
                PINK * 1.5,
            );
            // Ears like cups, let hang below the brim.
            self.limb_is(Limb::Ear(usize::from(s > 0.0)));
            self.ear(
                at(0.455, 0.190, 0.105),
                at(0.400, 0.165, 0.250),
                [0.018, 0.050, 0.062, 0.045, 0.0],
                Vec3::new(0.6, -0.3, 0.0),
                (PINK * 0.8, PINK * 1.15),
            );
            // Digging arms, as strong as the rest of it together.
            let arm = [
                (at(0.260, 0.215, 0.130), 0.062),
                (at(0.310, 0.185, 0.215), 0.074),
                (at(0.355, 0.130, 0.250), 0.060),
                (at(0.410, 0.075, 0.245), 0.050),
                (at(0.450, 0.046, 0.235), 0.044),
            ];
            self.limb_of(false, s);
            self.plated(&arm, 10, 4.0, (PINK * 0.75, DUST * 0.7));
            self.bone(Part::Limb(u8::from(s > 0.0)), &arm);
            for n in 0..3 {
                let f = n as f32 - 1.0;
                let way = at(0.92, -0.16, 0.30 * f + 0.05).normalize();
                let root = arm[4].0 + at(0.022, 0.004, 0.030 * f);
                let long = if n == 1 { 0.170 } else { 0.125 };
                self.claw(root, way, Vec3::Y * 0.6, 0.020, long);
            }
            // Then a row of small jointed legs, each a little out of step.
            for n in 0..5 {
                // The last of them is a leg with bones; the others go with it
                // and with the one beside it, by turns.
                self.limb_is(Limb::Trunk);
                if n == 4 {
                    self.limb_of(true, s);
                }
                let from = self.corners.len();
                let x = 0.130 - 0.135 * n as f32;
                let step = 0.032 * (n as f32 * 2.4 + s).sin();
                let wide = girth(0.5 + x / LONG).0;
                let leg = [
                    (at(x, 0.185, wide * 0.52), 0.032),
                    (at(x - 0.010 + step * 0.5, 0.165, wide * 0.84), 0.026),
                    (at(x - 0.030 + step, 0.075, wide * 0.98), 0.018),
                    (at(x - 0.012 + step, 0.012, wide * 0.92), 0.010),
                ];
                self.plated(&leg, 6, 5.0, (RUST * 0.8, DUST * 0.5));
                self.bone(Part::Limb(2 + 2 * n as u8 + u8::from(s > 0.0)), &leg);
                let toe = leg[3].0;
                self.claw(toe, at(0.7, -0.25, 0.45).normalize(), Vec3::Y, 0.009, 0.045);
                if n < 4 {
                    let own = usize::from(s > 0.0);
                    let with = if n % 2 == 0 { own } else { 1 - own };
                    self.oars.push((from..self.corners.len(), with, 0.185));
                }
            }
            self.limb_is(Limb::Trunk);
            // Coarse bristles hang from under the rim.
            for n in 0..17 {
                let t = 0.09 + 0.040 * n as f32;
                let rim = shell(t, s * 0.97, -0.012, false);
                let own = lot(n + if s > 0.0 { 40 } else { 0 }, 83);
                self.lock(
                    rim - Vec3::Z * s * 0.02,
                    at(-0.35 - 0.3 * own, -0.8, 0.18).normalize(),
                    Vec3::new(-0.2, -0.25, 0.0),
                    Vec3::X * 0.055,
                    0.075 + 0.055 * own,
                    (PINK * 0.8, BONE * 0.6),
                );
            }
        }
    }
}
