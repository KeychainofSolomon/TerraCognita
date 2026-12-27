//! What only one or two of them have: a sword, a hammer, a spiral of teeth,
//! horns, scutes, lobes to swim with, claws, a shell. Each is told by one
//! number and grows where the trunk under it is, so that any other can have
//! it too.

use super::{BUILT, Dab, Fish, JOINTS, Tie, mix, skin, smooth, x};
use crate::beast::fish::{Genes, Motion};
use crate::beast::{BONE, Dice, Hide};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// Pairs of lobes along its sides.
pub(super) const LOBES: usize = 11;

/// Where on the end of a hammer its eye is, and which way that looks.
pub(super) fn hammer_eye(g: &Genes) -> (Vec3, Vec3) {
    let at = hammer_at(g, 0.94, 0.25);
    (at + Vec3::Z * 0.006, Vec3::new(0.25, 0.10, 1.0).normalize())
}

/// A place on a hammer: how far out, and how far round its edge from in
/// front, over the top, to behind and back below.
fn hammer_at(g: &Genes, u: f32, round: f32) -> Vec3 {
    let wide = g.rare.hammer * u;
    let (s, c) = (round * TAU).sin_cos();
    let deep = 0.018 + 0.22 * g.rare.hammer;
    let deep = deep * (1.0 - 0.25 * u.abs().powi(3));
    let high = 0.34 * deep.min(0.09) * (1.0 - 0.35 * u.abs());
    // Its front edge is a bow, with a dent in the middle.
    let bow = -0.055 * u * u + 0.010 * (3.0 * PI * u.abs()).sin();
    let [back, belly, _] = g.trunk.at(0.04);
    let mid = g.trunk.axis(0.04) + 0.35 * (back - belly);
    Vec3::new(x(0.045) + bow + c * deep, mid + s * high, wide)
}

/// Where a place on a lobe is: `u` along it from front to back, `v` out.
pub(super) fn lobe_at(g: &Genes, n: usize, side: f32, (u, v): (f32, f32), m: &Motion) -> Vec3 {
    let t = n as f32 / (LOBES - 1) as f32;
    let f = mix(0.17, 0.88, t);
    let (mut root, _) = skin(g, f, 0.215);
    root.z *= side;
    let long = g.rare.lobes * (0.42 + 0.58 * (PI * (t * 0.80 + 0.14)).sin());
    // One after the other, from behind to in front, as oars in a long boat.
    let beat = (m.phase - 0.62 * n as f32).sin();
    let up = mix(-0.55, -0.15, m.limp) + 0.62 * beat * (1.0 - m.limp);
    let back = 0.55 + 0.35 * (m.phase - 0.62 * n as f32 + 0.5 * PI).sin() * (1.0 - m.limp);
    let way = Vec3::new(-back, up.sin(), up.cos() * side).normalize();
    // Its end comes after.
    let trails = Vec3::new(-0.20, -0.16 * beat, 0.0) * v * v * long;
    let chord = 0.115 * (1.0 - 0.62 * v * v);
    root + way * long * v + trails - Vec3::X * (u - 0.35) * chord
}

/// Where a place on a claw is: so far along it, and off its middle.
pub(super) fn claw_at(g: &Genes, side: f32, t: f32, (a, b): (f32, f32), m: &Motion) -> Vec3 {
    let [_, belly, wide] = g.trunk.at(0.02);
    let low = g.trunk.axis(0.02) - 0.45 * belly;
    let mut at = Vec3::new(x(0.03), low, side * 0.42 * wide);
    // Held out half open, thrown wide with the mouth, and then rolled in.
    let idles = 0.12 * (m.time * 1.3 + side).sin();
    let curl = mix(1.75, 0.35, smooth(0.05, 0.6, m.jaw)) + idles + 0.6 * m.limp;
    let step = g.rare.claws / JOINTS as f32;
    let mut way = Vec3::X;
    let whole = t * JOINTS as f32;
    for k in 0..JOINTS {
        let u = k as f32 / JOINTS as f32;
        let down = 0.10 + curl * u.powf(1.4) + 0.25 * m.limp;
        way = Vec3::new(down.cos(), -down.sin(), side * 0.16 * (1.0 - u)).normalize();
        let part = (whole - k as f32).clamp(0.0, 1.0);
        at += way * step * part;
        if part < 1.0 {
            break;
        }
    }
    let aside = Vec3::Z;
    let up = aside.cross(way).normalize_or(Vec3::Y);
    at + aside * a + up * b
}

impl Fish {
    /// All of these that it has.
    pub(super) fn odd(&mut self) {
        let rare = self.genes.rare;
        if rare.bill > 0.0 {
            self.bill();
        }
        if rare.hammer > 0.0 {
            self.hammer();
        }
        if self.genes.jaw.whorl > 0.0 {
            self.whorl();
        }
        if rare.anvil > 0.0 {
            self.anvil();
        }
        if rare.horns != 0.0 {
            self.horns();
        }
        if rare.scutes > 0.0 {
            self.scutes();
        }
        if rare.lobes > 0.0 {
            self.lobes();
        }
        if rare.claws > 0.0 {
            self.claws();
        }
        if rare.whiskers > 0.0 {
            self.whiskers();
        }
    }

    fn on(&mut self, root: Vec3, off: Vec3, jaw: f32, ink: Vec3, hide: Hide, on: [f32; 2]) -> u32 {
        self.put(Tie::On { root, off, jaw }, ink, hide, on)
    }

    /// The upper jaw drawn out to a flat sword.
    fn bill(&mut self) {
        let g = self.genes;
        let [back, _, wide] = g.trunk.at(0.0);
        let mid = Vec3::new(x(0.012), g.trunk.axis(0.0) + 0.35 * back, 0.0);
        let mut last: Vec<u32> = Vec::new();
        for k in 0..=6 {
            let t = k as f32 / 6.0;
            // A sword is thin at once; a short snout is a blunt cone.
            let blunt = smooth(0.20, 0.05, g.rare.bill);
            let half = mix(
                1.15 * wide.max(0.012),
                0.0015,
                t.powf(mix(0.75, 2.2, blunt)),
            );
            let high = mix(0.80 * back.max(0.010), 0.0012, t.powf(mix(0.6, 1.8, blunt)));
            let ring: Vec<u32> = (0..=6)
                .map(|n| {
                    let (s, c) = (n as f32 / 6.0 * TAU).sin_cos();
                    let off = Vec3::new(g.rare.bill * t, s * high, c * half);
                    let ink = self.ink(0.02, 0.8 * s + 0.1) * mix(1.0, 0.75, t);
                    let on = [n as f32 * 0.02, t * g.rare.bill * BUILT];
                    self.on(mid, off, 0.0, ink, Hide::Wet, on)
                })
                .collect();
            if !last.is_empty() {
                self.beast.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// A head like the head of a hammer, with an eye at either end.
    fn hammer(&mut self) {
        let g = self.genes;
        let mut last: Vec<u32> = Vec::new();
        let many = 12;
        for k in 0..=many {
            let u = 2.0 * k as f32 / many as f32 - 1.0;
            let ends = k == 0 || k == many;
            let ring: Vec<u32> = (0..=8)
                .map(|n| {
                    let round = n as f32 / 8.0;
                    let mut at = hammer_at(&g, u, round);
                    if ends {
                        let mid = hammer_at(&g, u, 0.25).lerp(hammer_at(&g, u, 0.75), 0.5);
                        at = at.lerp(mid, 0.45);
                    }
                    let ink = self.ink(0.03, 0.9 * (round * TAU).sin());
                    let on = [u * 0.4, round * 0.25];
                    self.on(at, Vec3::ZERO, 0.0, ink, self.hide(0.03), on)
                })
                .collect();
            if !last.is_empty() {
                self.beast.join(&last, &ring);
            } else {
                self.shut(&ring);
            }
            if k == many {
                self.shut(&ring);
            }
            last = ring;
        }
    }

    /// A lid on the end of a tube.
    fn shut(&mut self, ring: &[u32]) {
        for n in 1..ring.len() - 2 {
            let t = [ring[0], ring[n], ring[n + 1]];
            self.beast.triangles.extend(t);
        }
    }

    /// The teeth of its lower jaw in one spiral, that fills the whole of it
    /// from the joint to the chin. New ones come up behind and
    /// push the old over the top, down in front, and in. What stands out
    /// above the jaw and before it is the edge of a round saw.
    fn whorl(&mut self) {
        let g = self.genes;
        let r = g.jaw.whorl;
        let f = 0.55 * g.jaw.long;
        let (rim, _) = skin(&g, f, self.line());
        let mid = Vec3::new(rim.x + 0.10 * r, rim.y - 0.22 * r, 0.0);
        let own = 1.0;
        // The gum it sits in, and then the teeth, each a blade with its edge
        // outward.
        let turns = 2.35;
        let many = 36;
        for n in 0..many {
            let t = n as f32 / many as f32;
            let a = 2.75 - turns * TAU * t;
            let size = mix(1.0, 0.16, t.powf(0.8));
            let (s, c) = a.sin_cos();
            let way = Vec3::new(c, s, 0.0);
            // What goes round below stays inside the chin.
            let inside = |size: f32| {
                let tip = mid + way * r * size;
                let f = (x(0.0) - tip.x).max(0.0);
                tip.y > g.trunk.axis(f) - 0.86 * g.trunk.at(f)[1]
            };
            let steps = (0..20).map(|k| size * (1.0 - 0.04 * k as f32));
            let size = steps
                .take_while(|_| s < 0.0)
                .find(|k| inside(*k))
                .unwrap_or(size);
            let side = Vec3::new(-s, c, 0.0);
            let high = 0.42 * r * size;
            let foot = way * (r * size - high);
            let wide = 0.215 * r * size;
            let thick = 0.085 * r * size + 0.01 * r;
            let mut put =
                |off: Vec3, lit: f32| self.on(mid, off, own, BONE * lit, Hide::Bare, [0.0; 2]);
            let a = put(foot + side * wide, 0.62);
            let b = put(foot - side * wide, 0.62);
            let l = put(foot + Vec3::Z * thick, 0.80);
            let q = put(foot - Vec3::Z * thick, 0.80);
            let tip = put(way * r * size + side * wide * 0.35, 1.32);
            self.beast
                .triangles
                .extend([a, l, tip, l, b, tip, b, q, tip, q, a, tip]);
        }
        let gum = Vec3::new(0.115, 0.036, 0.034);
        for side in [1.0f32, -1.0] {
            let hub = Vec3::Z * side * 0.13 * r;
            let hub = self.on(mid, hub, own, gum * 0.6, Hide::Wet, [0.0; 2]);
            let ring: Vec<u32> = (0..=12)
                .map(|n| {
                    let (s, c) = (n as f32 / 12.0 * TAU).sin_cos();
                    let off = Vec3::new(c * 0.66 * r, s * 0.66 * r, side * 0.05 * r);
                    self.on(mid, off, own, gum, Hide::Wet, [0.0; 2])
                })
                .collect();
            for n in 0..12 {
                self.beast.triangles.extend([ring[n], ring[n + 1], hub]);
            }
        }
    }

    /// A post on its back with a board on it, set with small teeth; and a
    /// patch of the same on its brow.
    fn anvil(&mut self) {
        let g = self.genes;
        let high = g.rare.anvil;
        let (at, _) = skin(&g, 0.30, 0.5);
        let dark = self.ink(0.3, 0.8);
        let up = Vec3::new(-0.22, 1.0, 0.0).normalize();
        let mut last: Vec<u32> = Vec::new();
        for (t, long, wide) in [
            (-0.10f32, 0.62f32, 0.16f32),
            (0.35, 0.40, 0.11),
            (0.75, 0.38, 0.13),
            (0.90, 0.86, 0.26),
            (1.0, 0.92, 0.29),
            (1.04, 0.80, 0.22),
        ] {
            let ring: Vec<u32> = (0..=8)
                .map(|n| {
                    let (s, c) = (n as f32 / 8.0 * TAU).sin_cos();
                    let off = up * t * high + Vec3::new(c * long, 0.10 * c * t, s * wide) * high;
                    let ink = dark * mix(1.0, 1.35, t.max(0.0));
                    self.on(at, off, 0.0, ink, Hide::Wet, [n as f32 * 0.05, t * 0.2])
                })
                .collect();
            if !last.is_empty() {
                self.beast.join(&last, &ring);
            }
            last = ring;
        }
        self.shut(&last);
        let mut dice = Dice(0xa_2711);
        let tooth = (BONE * 0.45, BONE * 1.1);
        for _ in 0..34 {
            let (a, r) = (TAU * dice.roll(), dice.roll().sqrt());
            let off = up * 1.02 + Vec3::new(a.cos() * 0.80 * r, 0.08 * a.cos(), a.sin() * 0.24 * r);
            let from = self.beast.corners.len();
            let foot = (at + off * high) * BUILT;
            let long = high * 0.16 * BUILT;
            self.beast
                .quill(foot, up, long, long * 0.30, Hide::Bare, tooth);
            self.hang(from, at, 0.0);
        }
        for n in 0..20 {
            let f = 0.045 + 0.10 * dice.roll();
            let (at, out) = skin(&g, f, 0.5 + 0.07 * (dice.roll() - 0.5) * 2.0);
            let from = self.beast.corners.len();
            let long = high * (0.10 + 0.05 * (n % 3) as f32) * BUILT;
            let way = (out - Vec3::X * 0.5).normalize();
            self.beast
                .quill(at * BUILT, way, long, long * 0.32, Hide::Bare, tooth);
            self.hang(from, at, 0.0);
        }
    }

    /// Two horns: forward from the brow, or, below 0, back from the corners
    /// of the shield of its head; or soft ones beside the mouth of one that
    /// flies with its breast fins and has no armour.
    fn horns(&mut self) {
        let g = self.genes;
        let long = g.rare.horns;
        let soft = g.rare.armour <= 0.0 && g.way.flaps > 0.8 && long > 0.0;
        for side in [1.0f32, -1.0] {
            let (f, turn, way) = if long < 0.0 {
                (
                    (g.rare.armour - 0.015).max(0.10),
                    0.262,
                    Vec3::new(-1.0, 0.0, 0.10 * side),
                )
            } else if soft {
                (0.012, 0.25, Vec3::new(1.0, -0.10, -0.05 * side))
            } else {
                (0.075, 0.415, Vec3::new(1.0, 0.34, 0.16 * side))
            };
            let (mut at, _) = skin(&g, f, turn);
            at.z *= side * if soft { 0.86 } else { 0.97 };
            let ink = if soft {
                (self.ink(0.05, 0.9), self.ink(0.05, 0.2))
            } else {
                (self.ink(f, 0.3), g.coat.belly * 1.15)
            };
            let half = long.abs() * if long < 0.0 { 0.20 } else { 0.13 };
            let mut last: Vec<u32> = Vec::new();
            for k in 0..=5 {
                let t = k as f32 / 5.0;
                let wide = if soft {
                    1.7 * half * (1.0 - 0.85 * t.powi(4))
                } else {
                    half * (1.0 - t.powf(1.3)) + 0.0006
                };
                // Rolled a little inward, as a scoop.
                let curl = if soft {
                    Vec3::new(0.0, -0.18 * t * t, -0.16 * side * t * t)
                } else {
                    Vec3::new(0.0, 0.05 * t * t, -0.06 * side * t * t)
                };
                let mid = (way * t + curl) * long.abs() - way * 0.02;
                let ring: Vec<u32> = (0..=5)
                    .map(|n| {
                        let (s, c) = (n as f32 / 5.0 * TAU).sin_cos();
                        let flat = if soft { 0.28 } else { 1.0 };
                        let off = mid + Vec3::new(0.0, s * wide, c * wide * flat);
                        self.on(
                            at,
                            off,
                            0.0,
                            ink.0.lerp(ink.1, t),
                            Hide::Wet,
                            [0.0, t * 0.2],
                        )
                    })
                    .collect();
                if !last.is_empty() {
                    self.beast.join(&last, &ring);
                }
                last = ring;
            }
        }
    }

    /// Plates of bone in five rows from head to tail, each with a hook.
    fn scutes(&mut self) {
        let g = self.genes;
        for (turn, size, many) in [
            (0.5f32, 1.0f32, 13),
            (0.325, 0.62, 22),
            (0.675, 0.62, 22),
            (0.13, 0.55, 11),
            (0.87, 0.55, 11),
        ] {
            for n in 0..many {
                let t = (n as f32 + 0.5) / many as f32;
                let f = mix(0.17, if turn == 0.5 { 0.80 } else { 0.95 }, t);
                let (at, out) = skin(&g, f, turn);
                let half = g.rare.scutes * size * mix(1.0, 0.6, t);
                let aside = out.cross(Vec3::X).normalize_or(Vec3::Z);
                let pale = self.ink(f, 0.3).lerp(BONE, 0.45);
                let foot = -out * half * 0.12;
                let rim = [Vec3::X * 1.15, aside * 0.62, -Vec3::X * 1.0, -aside * 0.62];
                let rim = rim
                    .map(|d| self.on(at, d * half + foot, 0.0, pale * 0.5, Hide::Bare, [0.0; 2]));
                let tip = out * half * 0.85 - Vec3::X * half * 0.75;
                let tip = self.on(at, tip, 0.0, pale * 1.25, Hide::Bare, [0.0; 2]);
                for k in 0..4 {
                    self.beast.triangles.extend([rim[k], rim[(k + 1) % 4], tip]);
                }
            }
        }
    }

    fn lobes(&mut self) {
        let g = self.genes;
        for n in 0..LOBES {
            for side in [1.0f32, -1.0] {
                let mut last: Vec<u32> = Vec::new();
                for j in 0..=3 {
                    let v = j as f32 / 3.0;
                    let ring: Vec<u32> = (0..=2)
                        .map(|i| {
                            let u = i as f32 / 2.0;
                            let ink = g.coat.flank.lerp(g.coat.back, 0.7 * v);
                            let ink = ink * if i == 0 { 0.55 } else { 1.05 };
                            let tie = Tie::Lobe(n, side, u, v);
                            let k = self.put(tie, ink, Hide::Ray, [u * 0.2, v * 0.4]);
                            let much = g.glow.map_or(0.0, |g| g.veins) * v * v;
                            self.lit(k, much, n as f32 / LOBES as f32);
                            k
                        })
                        .collect();
                    if !last.is_empty() {
                        self.beast.join(&last, &ring);
                    }
                    last = ring;
                }
            }
        }
    }

    /// Two limbs before its mouth, in joints, with two rows of spines.
    fn claws(&mut self) {
        let g = self.genes;
        let ink = g.coat.back.lerp(g.coat.flank, 0.35);
        for side in [1.0f32, -1.0] {
            let mut last: Vec<u32> = Vec::new();
            for k in 0..=26 {
                // Every joint is a little wider at its end than the next is
                // where that begins.
                let t = (k / 2 + k % 2) as f32 / 13.0;
                let step = if k % 2 == 0 { 0.84 } else { 1.0 };
                let half = 0.026 * (1.0 - 0.80 * t) * step * (g.rare.claws / 0.30).min(1.4);
                let ring: Vec<u32> = (0..=6)
                    .map(|n| {
                        let (s, c) = (n as f32 / 6.0 * TAU).sin_cos();
                        let tie = Tie::Claw(side, t, c * half * 0.75, s * half * 1.15);
                        let lit = if k % 2 == 0 { 0.55 } else { 1.15 };
                        self.put(tie, ink * lit, Hide::Horn, [n as f32 * 0.03, t * 0.5])
                    })
                    .collect();
                if !last.is_empty() {
                    self.beast.join(&last, &ring);
                }
                last = ring;
            }
            for n in 0..12 {
                let t = 0.12 + 0.86 * n as f32 / 12.0;
                let half = 0.026 * (1.0 - 0.80 * t) * (g.rare.claws / 0.30).min(1.4);
                let long = half * if n % 2 == 0 { 2.5 } else { 1.7 };
                let d = 0.012;
                let pale = ink.lerp(BONE, 0.5);
                let a = self.put(
                    Tie::Claw(side, t - d, 0.0, -half),
                    ink,
                    Hide::Horn,
                    [0.0; 2],
                );
                let b = self.put(
                    Tie::Claw(side, t + d, 0.0, -half),
                    ink,
                    Hide::Horn,
                    [0.0; 2],
                );
                for z in [-0.55f32, 0.55] {
                    let tip = Tie::Claw(side, t + 0.5 * d, z * long, -half - long);
                    let tip = self.put(tip, pale, Hide::Bare, [0.0; 2]);
                    self.beast.triangles.extend([a, b, tip]);
                }
            }
        }
    }

    /// Long feelers from the corners of its upper lip, and short ones below.
    fn whiskers(&mut self) {
        let g = self.genes;
        for side in [1.0f32, -1.0] {
            let (mut at, _) = skin(&g, 0.018, self.line() + 0.03);
            at.z *= side;
            let ink = (self.ink(0.04, 0.6), self.ink(0.04, -0.4));
            let way = Vec3::new(0.50, 0.12, 0.85 * side).normalize();
            self.thread(at, way, g.rare.whiskers, 0.0064, 0.0, ink);
            for (f, long) in [(0.035f32, 0.30f32), (0.055, 0.24)] {
                let (mut at, _) = skin(&g, f, 0.12);
                at.z *= side;
                let way = Vec3::new(0.0, -1.0, 0.35 * side).normalize();
                self.thread(at, way, g.rare.whiskers * long, 0.0040, 1.0, ink);
            }
        }
    }

    /// Growth lines and zigzags on a shell.
    pub(super) fn shell_marks(&mut self) {
        let g = self.genes;
        for n in 0..26 {
            let f = mix(0.20, 0.97, (n as f32 / 25.0).powf(0.85));
            for k in 0..14 {
                let turn = k as f32 / 14.0;
                let zig = 0.010 * (turn * 7.0 * TAU).sin();
                self.beast.dabs.push(Dab {
                    at: skin(&g, (f + zig).min(0.99), turn).0 * BUILT,
                    half: 0.0052 * BUILT * mix(1.2, 0.6, f),
                    ink: g.coat.spots,
                });
            }
        }
    }
}
