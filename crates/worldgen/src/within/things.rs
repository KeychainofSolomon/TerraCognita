//! The things that stand in the rooms of the ancient builders.
//!
//! All are made of the same few parts, so that they belong together:
//! eight-sided stone, stepped slabs, the chain along the foot, black
//! crystal that grows and grips, and light held in it.

use super::{Frame, Light, STEP, eight, figure, square, steps, way_frame};
use crate::built::{Chance, Mark, Shape, Stuff, crystal, shard};
use glam::DVec3;
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Well,
    /// Shelves of black disks.
    Rack,
    /// A stand that reads a disk.
    Reader,
    Bed,
    /// A bed closed for good.
    Tomb,
    /// One who sleeps standing, behind crystal.
    Pod,
    Table,
    /// A mouth of black crystal in a wall that makes what is asked of it.
    Replicator,
    /// Water that shows a far place.
    Pool,
    Seat,
    Figure,
    Crates,
    Cistern,
    Couch,
    Vat,
    Forge,
    Desk,
    Loom,
    Garden,
    Bars,
    Stela,
    Orrery,
    Land,
    Altar,
    Scales,
    Clock,
    Ring,
    Throne,
    Organ,
    Gong,
    Bell,
    Statue,
    Shrine,
    /// Crystals in a basin, a block hung over them.
    Root,
    Eggs,
    Sphere,
    Knot,
    Cubes,
    Hand,
    Nowhere,
    Sealed,
    Arch,
    Mirror,
    Chair,
    Tree,
    Eyes,
}

/// Where a thing is made, and what it is made into.
pub(super) struct Pen<'a> {
    pub at: DVec3,
    /// The way it faces.
    pub way: DVec3,
    pub side: DVec3,
    /// Metres from its floor to the ceiling.
    pub top: f64,
    /// The light of what is great on this floor.
    pub great: [f32; 3],
    pub c: Chance,
    pub shape: &'a mut Shape,
    pub lights: &'a mut Vec<Light>,
}

use Stuff::{Chain, Diamond, Glow, Script, Sight, Skin, Water};

impl Pen<'_> {
    /// So far to its left, up, and before it.
    fn p(&self, x: f64, y: f64, z: f64) -> DVec3 {
        self.at + self.side * x + DVec3::Y * y + self.way * z
    }

    fn block(&mut self, a: [f64; 3], b: [f64; 3], stuff: Stuff) {
        Frame {
            foot: self.at,
            along: self.side,
            into: self.way,
        }
        .block(a, b, stuff, self.shape);
    }

    /// Eight-sided slabs one on another: how wide, how high, of what.
    fn slabs(&mut self, middle: DVec3, slabs: &[(f64, f64, Stuff)]) -> f64 {
        let mut y = middle.y;
        for &(r, high, stuff) in slabs {
            self.shape.block(&eight(middle, r), y, y + high, stuff);
            y += high;
        }
        y - middle.y
    }

    /// A round body: its radii and heights, from its foot up.
    fn round(&mut self, middle: DVec3, rings: &[(f64, f64)], many: usize, stuff: Stuff) {
        let on = |(r, h): (f64, f64), k: usize| {
            let a = TAU * (k % many) as f64 / many as f64;
            middle + DVec3::new(a.sin() * r, h, a.cos() * r)
        };
        for pair in rings.windows(2) {
            let axis = middle + DVec3::Y * 0.5 * (pair[0].1 + pair[1].1);
            for k in 0..many {
                let c = [
                    on(pair[0], k),
                    on(pair[0], k + 1),
                    on(pair[1], k + 1),
                    on(pair[1], k),
                ];
                let level = (pair[1].1 - pair[0].1).abs() < 1.0e-6;
                let out = if level {
                    DVec3::Y
                } else {
                    0.25 * c.iter().sum::<DVec3>() - axis
                };
                self.shape.four(c, out, stuff, 0.0);
            }
        }
    }

    /// A ring of straight pieces about an axis.
    fn hoop(&mut self, middle: DVec3, axis: DVec3, r: f64, thick: f64, many: usize, stuff: Stuff) {
        let axis = axis.normalize();
        let a = if axis.y.abs() > 0.9 {
            DVec3::X
        } else {
            DVec3::Y
        };
        let u = axis.cross(a).normalize();
        let v = axis.cross(u);
        let on = |k: usize| {
            let a = TAU * (k as f64 + 0.5) / many as f64;
            middle + (u * a.cos() + v * a.sin()) * r
        };
        for k in 0..many {
            self.shape.beam(on(k), on(k + 1), thick, stuff);
        }
    }

    /// One of their disks: a thin black plate of eight sides, one cut
    /// deeper than the rest, a hub of light in it.
    fn disk(&mut self, middle: DVec3, face: DVec3, r: f64, lit: bool) {
        let up = if face.y.abs() > 0.9 {
            self.way
        } else {
            DVec3::Y
        };
        let u = up.cross(face).normalize();
        let v = face.cross(u);
        let rim = |k: usize| {
            let a = TAU * (k as f64 + 0.5) / 8.0;
            let r = if k.is_multiple_of(8) { 0.72 * r } else { r };
            middle + (u * a.sin() + v * a.cos()) * r
        };
        let thick = face * 0.09 * r;
        for k in 0..8 {
            let (a, b) = (rim(k), rim(k + 1));
            for s in [-1.0, 1.0] {
                self.shape.three(
                    [middle, a, b].map(|p| p + thick * s),
                    face * s,
                    Diamond,
                    0.0,
                );
            }
            let c = [a - thick, b - thick, b + thick, a + thick];
            self.shape.four(c, 0.5 * (a + b) - middle, Diamond, 0.0);
        }
        // The slide at its edge, as on what one puts into a slot.
        let slide = [(-0.3, -0.92), (0.3, -0.92), (0.3, -0.5), (-0.3, -0.5)]
            .map(|(x, y)| middle + (u * x + v * y) * r + thick * 1.25);
        self.shape.four(slide, face, Skin, 0.0);
        if lit {
            let hub = [(-0.13, 0.0), (0.0, -0.13), (0.13, 0.0), (0.0, 0.13)]
                .map(|(x, y)| middle + (u * x + v * y) * r + thick * 1.3);
            self.shape.four(hub, face, Glow, 0.0);
        }
    }

    fn light(&mut self, x: f64, y: f64, z: f64, by: f32, reach: f64) {
        let at = self.p(x, y, z);
        self.lights.push(Light {
            at,
            colour: self.great.map(|c| c * by),
            reach,
        });
    }

    /// Black claws out of the floor round a place, closing over it.
    fn claws(&mut self, many: usize, r: f64, high: f64, into: f64) {
        for k in 0..many {
            let a = TAU * (k as f64 + 0.5) / many as f64;
            let out = self.side * a.sin() + self.way * a.cos();
            let foot = self.at + out * r;
            let knee = self.at + out * (r + 0.14 * high) + DVec3::Y * 0.5 * high;
            let tip = self.at + out * into + DVec3::Y * high;
            shard(foot, knee, 0.11 * high.min(2.6), self.shape);
            shard(knee, tip, 0.085 * high.min(2.6), self.shape);
        }
    }

    /// An eight-sided kerb: its outer and inner radius and its height.
    fn kerb(&mut self, outer: f64, inner: f64, high: f64, floor: f64, fill: Stuff) {
        let (a, b) = (eight(self.at, outer), eight(self.at, inner));
        let y = self.at.y;
        let up = |p: DVec3, h: f64| DVec3::new(p.x, y + h, p.z);
        for k in 0..8 {
            let j = (k + 1) % 8;
            let out = 0.5 * (a[k] + a[j]) - DVec3::new(self.at.x, 0.0, self.at.z);
            let foot = (0.55 * high).min(0.4);
            let mut four = |c: [DVec3; 4], out: DVec3, stuff: Stuff| {
                self.shape.four(c, out, stuff, 0.0);
            };
            four(
                [up(a[k], 0.0), up(a[j], 0.0), up(a[j], foot), up(a[k], foot)],
                out,
                Chain,
            );
            four(
                [
                    up(a[k], foot),
                    up(a[j], foot),
                    up(a[j], high),
                    up(a[k], high),
                ],
                out,
                Skin,
            );
            four(
                [
                    up(a[k], high),
                    up(a[j], high),
                    up(b[j], high),
                    up(b[k], high),
                ],
                DVec3::Y,
                Skin,
            );
            four(
                [
                    up(b[k], floor),
                    up(b[j], floor),
                    up(b[j], high),
                    up(b[k], high),
                ],
                -out,
                Skin,
            );
            let m = DVec3::new(self.at.x, y + floor, self.at.z);
            if fill == Sight {
                let before = self.shape.mark;
                self.shape.mark = Mark {
                    mid: self.at.x as f32,
                    foot: self.at.z as f32,
                    wide: inner as f32,
                    high: 0.0,
                    says: before.says,
                };
                self.shape
                    .three([up(b[k], floor), up(b[j], floor), m], DVec3::Y, fill, 0.0);
                self.shape.mark = before;
            } else {
                self.shape
                    .three([up(b[k], floor), up(b[j], floor), m], DVec3::Y, fill, 0.0);
            }
        }
    }

    /// A small stone seat.
    fn stool(&mut self, x: f64, z: f64) {
        let at = self.p(x, 0.0, z);
        self.slabs(
            at,
            &[(0.24, 0.08, Skin), (0.17, 0.28, Skin), (0.25, 0.09, Skin)],
        );
    }

    /// Two cheeks and a back: anything one sits in.
    fn chair(&mut self, wide: f64, high: f64) {
        let w = 0.5 * wide;
        self.block([-w, 0.0, -0.4], [w, 0.34, 0.4], Chain);
        self.block([-w + 0.1, 0.34, -0.3], [w - 0.1, 0.48, 0.44], Skin);
        for s in [-1.0, 1.0] {
            let (a, b) = (s * w, s * (w - 0.13));
            self.block([a.min(b), 0.34, -0.4], [a.max(b), 0.8, 0.34], Skin);
        }
        self.block([-w, 0.34, -0.46], [w, 0.72 * high, -0.28], Skin);
        self.block(
            [-0.68 * w, 0.72 * high, -0.44],
            [0.68 * w, high, -0.3],
            Skin,
        );
        self.block(
            [-0.6 * w, 0.86, -0.29],
            [0.6 * w, 0.70 * high, -0.265],
            Script,
        );
    }

    /// A lying-place along a wall under two ribs.
    fn cradle(&mut self) {
        self.block([-1.3, 0.0, -0.55], [1.3, 0.32, 0.5], Chain);
        self.block([-1.36, 0.32, -0.6], [1.36, 0.44, 0.56], Skin);
        for s in [-1.0, 1.0] {
            let foot = self.p(s * 1.38, 0.3, -0.45);
            let knee = self.p(s * 1.42, 1.35, -0.35);
            let tip = self.p(s * 1.0, 1.95, 0.15);
            shard(foot, knee, 0.17, self.shape);
            shard(knee, tip, 0.13, self.shape);
        }
    }

    pub fn make(&mut self, thing: Thing) {
        match thing {
            Thing::Well => {
                self.kerb(1.5, 1.1, 0.8, 0.22, Water);
                self.claws(4, 1.42, 2.7, 0.22);
                let hub = self.p(0.0, 2.72, 0.0);
                self.hoop(hub, DVec3::Y, 0.24, 0.1, 8, Diamond);
                // What is let down into it, on a rod of light.
                self.block([-0.018, 1.45, -0.018], [0.018, 2.7, 0.018], Glow);
                let pail = self.p(0.0, 1.05, 0.0);
                self.round(
                    pail,
                    &[
                        (0.0, 0.0),
                        (0.16, 0.02),
                        (0.24, 0.34),
                        (0.19, 0.34),
                        (0.0, 0.3),
                    ],
                    8,
                    Diamond,
                );
                self.light(0.0, 1.9, 0.0, 0.7, 7.0);
            }
            Thing::Rack => {
                let (w, high) = (1.35, 2.35);
                self.block([-w, 0.0, -0.6], [w, 0.4, -0.02], Chain);
                self.block([-w, 0.4, -0.6], [w, high, -0.52], Skin);
                for s in [-1.0, 0.0, 1.0] {
                    let x = s * (w - 0.05);
                    self.block([x - 0.05, 0.4, -0.54], [x + 0.05, high, -0.02], Diamond);
                }
                self.block(
                    [-w - 0.06, high, -0.62],
                    [w + 0.06, high + 0.14, 0.04],
                    Skin,
                );
                for shelf in 0..4 {
                    let y = 0.4 + 0.48 * f64::from(shelf);
                    if shelf > 0 {
                        self.block([-w, y - 0.03, -0.54], [w, y + 0.03, -0.05], Skin);
                    }
                    for k in 0..10 {
                        if self.c.yes(0.22) {
                            continue;
                        }
                        let x = -1.17 + 0.255 * f64::from(k) + if k > 4 { 0.05 } else { 0.0 };
                        let lean = self.c.between(-0.18, 0.18);
                        // Most stand on edge, one now and then faces out.
                        let turn = if self.c.yes(0.2) { 0.35 } else { 1.25 };
                        let face = (self.side * f64::sin(turn)
                            + self.way * f64::cos(turn)
                            + DVec3::Y * lean)
                            .normalize();
                        let at = self.p(x, y + 0.235, -0.27);
                        let lit = self.c.yes(0.3);
                        self.disk(at, face, 0.185, lit);
                    }
                }
                // One has fallen.
                if self.c.yes(0.5) {
                    let x = self.c.between(-1.0, 1.0);
                    let at = self.p(x, 0.03, 0.35);
                    self.disk(at, DVec3::Y, 0.185, false);
                }
                self.light(0.0, 1.5, 0.5, 0.22, 3.5);
            }
            Thing::Reader => {
                let top = self.slabs(
                    self.at,
                    &[(0.85, 0.36, Chain), (0.5, 0.42, Skin), (0.62, 0.12, Skin)],
                );
                self.claws(3, 0.58, 1.85, 0.42);
                let at = self.p(0.0, top + 0.55, 0.0);
                self.disk(at, (DVec3::Y + self.way * 0.55).normalize(), 0.42, true);
                self.block([-0.03, top, -0.03], [0.03, top + 0.4, 0.03], Glow);
                // What it reads stands over it in light.
                for k in 0..3 {
                    let r = 0.16 + 0.12 * f64::from(k);
                    let up = self.p(0.0, top + 0.95 + 0.17 * f64::from(k), 0.0);
                    self.hoop(up, DVec3::Y, r, 0.018, 8, Glow);
                }
                self.light(0.0, top + 0.9, 0.0, 0.9, 7.0);
            }
            Thing::Bed | Thing::Couch => {
                self.cradle();
                self.block([-1.2, 0.44, -0.45], [1.2, 0.52, 0.42], Skin);
                self.block([-1.12, 0.52, -0.3], [-0.72, 0.64, 0.28], Skin);
                self.block([-1.2, 0.46, 0.555], [1.2, 0.49, 0.575], Glow);
                if thing == Thing::Couch {
                    self.claws(6, 1.55, 2.3, 0.5);
                    let at = self.p(0.0, 2.2, 0.0);
                    crystal(at, -DVec3::Y, 0.8, 0.13, Glow, self.shape);
                    self.light(0.0, 1.5, 0.0, 0.9, 7.0);
                } else {
                    self.light(0.0, 0.7, 0.9, 0.2, 3.0);
                }
            }
            Thing::Tomb => {
                self.cradle();
                let ajar = if self.c.yes(0.25) { 0.38 } else { 0.0 };
                self.block([-1.25, 0.44, -0.5], [1.25, 0.86, 0.46], Script);
                self.block([-1.2, 0.861, -0.42], [1.2, 0.87, 0.4], Diamond);
                self.block([-1.32, 0.87, -0.56 + ajar], [1.32, 1.0, 0.52 + ajar], Skin);
                self.block([-1.1, 1.0, -0.36 + ajar], [1.1, 1.12, 0.32 + ajar], Skin);
            }
            Thing::Pod => {
                self.block([-0.75, 0.0, -0.6], [0.75, 0.4, 0.25], Chain);
                self.block([-0.75, 0.4, -0.6], [0.75, 2.55, -0.45], Skin);
                let up = |p: &Self, k: usize, y: f64| {
                    let a = TAU * (k as f64 - 2.0) / 12.0;
                    p.p(0.62 * a.sin(), y, -0.42 + 0.62 * a.cos())
                };
                // Bars of crystal before the one who stands there.
                for k in 0..5 {
                    let (a, b) = (up(self, k, 0.4), up(self, k, 2.5));
                    self.shape
                        .beam(a, b, if k == 2 { 0.03 } else { 0.07 }, Diamond);
                }
                self.block([-0.8, 2.5, -0.62], [0.8, 2.72, 0.3], Skin);
                let there = self.c.yes(0.7);
                if there {
                    let (at, way) = (self.p(0.0, 0.4, -0.2), self.way);
                    figure(at, way, 1.85, self.shape);
                }
                self.block([-0.5, 2.44, -0.4], [0.5, 2.5, -0.1], Glow);
                self.light(0.0, 1.9, 0.5, if there { 0.45 } else { 0.15 }, 4.0);
            }
            Thing::Table => {
                for x in [-1.15, 1.15] {
                    self.block([x - 0.3, 0.0, -0.36], [x + 0.3, 0.3, 0.36], Chain);
                    self.block([x - 0.2, 0.3, -0.26], [x + 0.2, 0.7, 0.26], Skin);
                }
                self.block([-1.95, 0.7, -0.6], [1.95, 0.84, 0.6], Skin);
                // A line of crystal let into it from end to end.
                self.block([-1.95, 0.84, -0.05], [1.95, 0.85, 0.05], Diamond);
                for x in [-1.3, 0.0, 1.3] {
                    for z in [-1.05, 1.05] {
                        if self.c.yes(0.88) {
                            let aside = self.c.between(-0.1, 0.1);
                            self.stool(x + aside, z);
                        }
                        if self.c.yes(0.6) {
                            let at = self.p(x, 0.84, 0.36 * z);
                            self.round(
                                at,
                                &[(0.05, 0.0), (0.14, 0.09), (0.11, 0.09), (0.0, 0.03)],
                                8,
                                Diamond,
                            );
                        }
                    }
                }
                let at = self.p(0.62, 0.85, 0.0);
                crystal(at, DVec3::Y, 0.32, 0.05, Glow, self.shape);
                self.light(0.62, 1.3, 0.0, 0.4, 5.0);
            }
            Thing::Replicator => {
                // A mass against the wall, stepped like their gates.
                self.block([-1.65, 0.0, -0.75], [1.65, 0.45, 0.35], Chain);
                self.block([-1.5, 0.45, -0.75], [1.5, 0.95, 0.2], Skin);
                self.block([-1.5, 0.95, -0.75], [-0.98, 2.85, 0.1], Skin);
                self.block([0.98, 0.95, -0.75], [1.5, 2.85, 0.1], Skin);
                self.block([-1.62, 2.85, -0.75], [1.62, 3.1, 0.2], Skin);
                for s in [-1.0, 1.0] {
                    let (a, b): (f64, f64) = (s * 1.08, s * 1.4);
                    self.block([a.min(b), 1.1, 0.1], [a.max(b), 2.7, 0.125], Script);
                }
                self.block([-0.98, 0.95, -0.75], [0.98, 2.85, -0.62], Diamond);
                // The mouth: three rings, each deeper and smaller.
                for (r, z, thick) in [(0.92, 0.0, 0.13), (0.78, -0.2, 0.09), (0.66, -0.4, 0.07)] {
                    let at = self.p(0.0, 1.9, z);
                    self.hoop(at, self.way, r, thick, 8, Diamond);
                }
                let back = self.p(0.0, 1.9, -0.55);
                let on = |k: usize| {
                    let a = TAU * (k as f64 + 0.5) / 8.0;
                    back + (self.side * a.sin() + DVec3::Y * a.cos()) * 0.56
                };
                let awake = self.c.yes(0.7);
                for k in 0..8 {
                    let c = [back, on(k), on(k + 1)];
                    let stuff = if awake { Glow } else { Diamond };
                    self.shape.three(c, self.way, stuff, 0.0);
                }
                // Claws that reach in from the mouth's rim, and between
                // their points what is being made, grain by grain.
                for k in 0..6 {
                    let a = TAU * f64::from(k) / 6.0 + 0.3;
                    let out = self.side * a.sin() + DVec3::Y * a.cos();
                    let from = self.p(0.0, 1.9, -0.02) + out * 0.9;
                    let to = self.p(0.0, 1.62, 0.1) + out * 0.3;
                    shard(from, to, 0.12, self.shape);
                }
                self.block([-0.7, 0.95, -0.55], [0.7, 1.04, 0.42], Skin);
                self.block([-0.5, 1.04, -0.1], [0.5, 1.05, 0.34], Diamond);
                if awake {
                    let bowl = self.p(0.0, 1.06, 0.1);
                    self.round(bowl, &[(0.08, 0.0), (0.2, 0.12), (0.23, 0.2)], 8, Diamond);
                    for k in 0..46 {
                        let t = f64::from(k) / 46.0;
                        let a = 21.0 * t;
                        let r = 0.23 * (1.0 - 0.75 * t);
                        let at = bowl
                            + DVec3::Y * (0.21 + 0.5 * t)
                            + (self.side * a.sin() + self.way * a.cos()) * r;
                        let size = 0.022 * (1.1 - 0.7 * t);
                        self.shape
                            .block(&square(at, size), at.y - size, at.y + size, Glow);
                    }
                    self.light(0.0, 1.7, 0.6, 1.0, 7.0);
                } else {
                    self.light(0.0, 1.9, 0.6, 0.12, 4.0);
                }
            }
            Thing::Pool => {
                self.kerb(1.8, 1.45, 0.62, 0.52, Sight);
                self.claws(4, 1.68, 1.3, 1.35);
                self.light(0.0, 1.0, 0.0, 0.7, 7.0);
            }
            Thing::Seat => {
                self.block([-1.3, 0.0, -0.6], [1.3, 0.38, -0.1], Chain);
                self.block([-1.35, 0.38, -0.6], [1.35, 0.48, -0.04], Skin);
            }
            Thing::Crates => {
                let many = 2 + (self.c.next() * 3.0) as usize;
                for k in 0..many {
                    let half = self.c.between(0.3, 0.46);
                    let x = -0.95 + 0.95 * (k % 3) as f64;
                    let low = if k > 2 { 0.72 } else { 0.0 };
                    let at = self.p(x, low, -0.05);
                    let y = at.y;
                    self.shape.block(&square(at, half), y, y + 0.3, Chain);
                    self.shape
                        .block(&square(at, 0.9 * half), y + 0.3, y + 0.58, Skin);
                    self.shape.block(&square(at, half), y + 0.58, y + 0.7, Skin);
                    let lock = square(at, 0.3 * half);
                    self.shape.block(&lock, y + 0.7, y + 0.72, Diamond);
                }
            }
            Thing::Cistern => {
                self.kerb(1.9, 1.55, 0.42, 0.3, Water);
                for s in [-1.0, 1.0] {
                    self.block(
                        [s * 1.5 - 0.2, 0.42, -0.4],
                        [s * 1.5 + 0.2, 0.62, 0.4],
                        Skin,
                    );
                }
                let at = self.p(0.0, 0.3, 0.0);
                crystal(at, DVec3::Y, 0.75, 0.12, Glow, self.shape);
                self.light(0.0, 1.0, 0.0, 0.8, 7.0);
            }
            Thing::Vat => {
                self.slabs(self.at, &[(0.8, 0.4, Chain), (0.66, 0.16, Skin)]);
                let high = (self.top - 0.9).clamp(2.0, 3.0);
                for k in 0..8 {
                    let a = TAU * (f64::from(k) + 0.5) / 8.0;
                    let out = DVec3::new(a.sin(), 0.0, a.cos()) * 0.56;
                    let foot = self.at + out;
                    self.shape.beam(
                        foot + DVec3::Y * 0.5,
                        foot + DVec3::Y * high,
                        0.055,
                        Diamond,
                    );
                }
                let level = self.c.between(0.55, 0.95) * high;
                let at = self.at;
                self.round(at, &[(0.46, 0.56), (0.46, level), (0.0, level)], 12, Water);
                // Something hangs in it.
                let body = self.p(0.0, 0.5 * (0.6 + level), 0.0);
                for k in 0..5 {
                    let a = TAU * f64::from(k) / 5.0;
                    let out = DVec3::new(a.sin(), 0.5 * a.cos(), a.cos());
                    shard(body, body + out * 0.42, 0.13, self.shape);
                }
                let mut cap = self.at;
                cap.y += high;
                self.slabs(cap, &[(0.7, 0.14, Skin), (0.55, 0.16, Skin)]);
                self.hoop(cap - DVec3::Y * 0.06, DVec3::Y, 0.5, 0.035, 8, Glow);
                self.light(0.0, 0.7 * high, 0.75, 0.6, 5.0);
            }
            Thing::Forge => {
                self.block([-1.4, 0.0, -1.2], [1.4, 0.4, 0.5], Chain);
                self.block([-1.25, 0.4, -1.1], [-0.6, 1.5, 0.35], Skin);
                self.block([0.6, 0.4, -1.1], [1.25, 1.5, 0.35], Skin);
                self.block([-0.6, 0.4, -1.1], [0.6, 1.5, -0.7], Skin);
                self.block([-1.4, 1.5, -1.2], [1.4, 1.75, 0.45], Skin);
                self.block([-0.6, 0.4, -0.7], [0.6, 0.52, 0.3], Glow);
                for k in 0..5 {
                    let x = -0.45 + 0.22 * f64::from(k);
                    let at = self.p(x, 0.5, -0.45);
                    let long = self.c.between(0.35, 0.75);
                    crystal(at, DVec3::Y, long, 0.08, Glow, self.shape);
                }
                for s in [-1.0, 1.0] {
                    let a = self.p(s * 1.1, 1.75, -0.4);
                    let b = self.p(s * 0.3, (self.top - 0.3).min(3.6), -0.4);
                    shard(a, b, 0.24, self.shape);
                }
                let at = self.p(0.0, 0.0, 1.35);
                self.slabs(
                    at,
                    &[
                        (0.42, 0.3, Chain),
                        (0.26, 0.34, Skin),
                        (0.44, 0.16, Diamond),
                    ],
                );
                self.light(0.0, 0.9, 0.7, 1.4, 9.0);
            }
            Thing::Desk => {
                self.block([-0.9, 0.0, -0.3], [0.9, 0.35, 0.3], Chain);
                self.block([-0.75, 0.35, -0.2], [0.75, 0.75, 0.2], Skin);
                let quad = [
                    self.p(-1.0, 0.98, -0.42),
                    self.p(1.0, 0.98, -0.42),
                    self.p(1.0, 0.75, 0.42),
                    self.p(-1.0, 0.75, 0.42),
                ];
                self.shape
                    .four(quad, DVec3::Y + self.way * 0.3, Script, 0.0);
                self.block([-1.0, 0.74, -0.42], [1.0, 0.75, 0.42], Skin);
                for s in [-1.0, 1.0] {
                    let tri = [
                        self.p(s, 0.75, -0.42),
                        self.p(s, 0.98, -0.42),
                        self.p(s, 0.75, 0.42),
                    ];
                    self.shape.three(tri, self.side * s, Skin, 0.0);
                }
                let back = [
                    self.p(-1.0, 0.75, -0.42),
                    self.p(1.0, 0.75, -0.42),
                    self.p(1.0, 0.98, -0.42),
                    self.p(-1.0, 0.98, -0.42),
                ];
                self.shape.four(back, -self.way, Skin, 0.0);
                self.stool(0.0, 0.95);
                let at = self.p(0.8, 0.95, -0.35);
                crystal(at, DVec3::Y, 0.3, 0.045, Glow, self.shape);
                self.light(0.8, 1.4, -0.2, 0.35, 4.5);
            }
            Thing::Loom => {
                self.block([-1.3, 0.0, -0.35], [1.3, 0.36, 0.35], Chain);
                for s in [-1.0, 1.0] {
                    let (a, b) = (self.p(s * 1.15, 0.36, 0.0), self.p(s * 1.05, 2.5, 0.0));
                    shard(a, b, 0.2, self.shape);
                }
                self.block([-1.25, 2.4, -0.14], [1.25, 2.6, 0.14], Skin);
                for k in 0..21 {
                    let x = -0.95 + 0.095 * f64::from(k);
                    self.block([x - 0.006, 0.36, -0.006], [x + 0.006, 2.4, 0.006], Glow);
                }
                // The cloth so far: skin, thin and dark.
                let done = self.c.between(0.8, 1.7);
                for k in 0..12 {
                    let y = 0.45 + done * f64::from(k) / 12.0;
                    let x = self.c.between(0.8, 0.97);
                    self.block([-x, y, -0.02], [x, y + 0.92 * done / 12.0, 0.02], Skin);
                }
                self.light(0.0, 1.9, 0.6, 0.6, 5.5);
            }
            Thing::Garden => {
                self.kerb(1.7, 1.45, 0.45, 0.36, Skin);
                for k in 0..26 {
                    let r = 1.3 * (f64::from(k) / 26.0).sqrt();
                    let a = 2.4 * f64::from(k);
                    let out = DVec3::new(a.sin(), 0.0, a.cos());
                    let at = self.at + out * r + DVec3::Y * 0.34;
                    let lean = (DVec3::Y + out * self.c.between(0.05, 0.4)).normalize();
                    let long = self.c.between(0.18, 0.95) * (1.25 - 0.5 * r);
                    let stuff = if self.c.yes(0.2) { Glow } else { Diamond };
                    crystal(at, lean, long, 0.07 * long + 0.025, stuff, self.shape);
                }
                self.light(0.0, 1.2, 0.0, 0.7, 6.0);
            }
            Thing::Bars => {
                self.block([-1.55, 0.0, -0.6], [1.55, 0.36, 0.55], Chain);
                self.block([-1.55, 2.7, -0.6], [1.55, 2.95, 0.55], Skin);
                let gone = (self.c.next() * 12.0) as i32;
                for k in 0..11 {
                    let x = -1.45 + 0.29 * f64::from(k);
                    if k == gone {
                        // One is broken off.
                        let (a, b) = (self.p(x, 0.36, 0.45), self.p(x + 0.05, 1.1, 0.5));
                        shard(a, b, 0.1, self.shape);
                        continue;
                    }
                    let (a, b) = (self.p(x, 0.36, 0.45), self.p(x, 2.7, 0.45));
                    self.shape.beam(a, b, 0.07, Diamond);
                }
                for s in [-1.0, 1.0] {
                    for z in [-0.35, -0.05, 0.2] {
                        let (a, b) = (self.p(s * 1.45, 0.36, z), self.p(s * 1.45, 2.7, z));
                        self.shape.beam(a, b, 0.07, Diamond);
                    }
                }
                self.block([-1.2, 0.36, -0.58], [1.2, 0.75, -0.2], Skin);
            }
            Thing::Orrery => {
                self.slabs(self.at, &[(0.9, 0.4, Chain), (0.4, 0.3, Skin)]);
                let y = (0.5 * self.top + 0.1).clamp(1.9, 2.6);
                let heart = self.p(0.0, y, 0.0);
                self.shape.beam(self.p(0.0, 0.7, 0.0), heart, 0.09, Diamond);
                let sun = heart - DVec3::Y * 0.24;
                self.round(
                    sun,
                    &[
                        (0.0, 0.0),
                        (0.17, 0.07),
                        (0.24, 0.24),
                        (0.17, 0.41),
                        (0.0, 0.48),
                    ],
                    12,
                    Glow,
                );
                for k in 0..4 {
                    let t = f64::from(k);
                    let a = 1.9 * t + self.c.between(0.0, 0.8);
                    let lean = DVec3::new(a.sin() * 0.16 * t, 1.0, a.cos() * 0.16 * t).normalize();
                    let r = 0.5 + 0.32 * t;
                    self.hoop(heart, lean, r, 0.035, 24, Diamond);
                    let b = self.c.between(0.0, TAU);
                    let u = lean.cross(DVec3::X).normalize();
                    let v = lean.cross(u);
                    let at = heart + (u * b.cos() + v * b.sin()) * r;
                    let size = 0.07 + 0.03 * f64::from((k * 2) % 3);
                    let low = at - DVec3::Y * size;
                    let ball = [
                        (0.0, 0.0),
                        (0.7 * size, 0.3 * size),
                        (size, size),
                        (0.7 * size, 1.7 * size),
                        (0.0, 2.0 * size),
                    ];
                    self.round(low, &ball, 8, if k == 2 { Glow } else { Skin });
                }
                self.light(0.0, y - 0.5, 0.0, 1.1, 9.0);
            }
            Thing::Land => {
                self.block([-1.6, 0.0, -1.2], [1.6, 0.4, 1.2], Chain);
                self.block([-1.7, 0.4, -1.3], [1.7, 0.62, 1.3], Skin);
                // A land in small, its sea water and its cities light.
                let shift = self.c.between(0.0, 50.0);
                let high = |i: i32, j: i32| {
                    let (x, z) = (f64::from(i) * 0.4 + shift, f64::from(j) * 0.4);
                    let e = (x * 1.3).sin() * (z * 1.1 + 0.4 * x).cos()
                        + 0.5 * (x * 2.9 + z * 2.1).sin()
                        + 0.25 * (x * 5.3 - z * 4.7).cos();
                    (0.64 + 0.17 * e).max(0.62)
                };
                let (nx, nz) = (20, 15);
                let at = |p: &Self, i: i32, j: i32| {
                    let edge = i == 0 || j == 0 || i == nx || j == nz;
                    p.p(
                        -1.6 + 3.2 * f64::from(i) / f64::from(nx),
                        if edge { 0.62 } else { high(i, j) },
                        -1.2 + 2.4 * f64::from(j) / f64::from(nz),
                    )
                };
                for i in 0..nx {
                    for j in 0..nz {
                        let c = [
                            at(self, i, j),
                            at(self, i + 1, j),
                            at(self, i + 1, j + 1),
                            at(self, i, j + 1),
                        ];
                        self.shape.four(c, DVec3::Y, Skin, 0.0);
                        if high(i, j) > 0.72 && self.c.yes(0.07) {
                            let long = self.c.between(0.05, 0.14);
                            crystal(c[0], DVec3::Y, long, 0.014, Glow, self.shape);
                        }
                    }
                }
                self.block([-1.55, 0.6, -1.15], [1.55, 0.635, 1.15], Water);
                self.light(0.0, 1.9, 0.0, 0.9, 7.0);
            }
            Thing::Scales => {
                self.slabs(self.at, &[(0.8, 0.4, Chain), (0.45, 0.2, Skin)]);
                let head = self.p(0.0, 2.35, 0.0);
                shard(self.p(0.0, 0.5, 0.0), head, 0.24, self.shape);
                let tip = 0.22;
                for s in [-1.0, 1.0] {
                    let end = self.p(s * 1.15, 2.35 - s * tip, 0.0);
                    self.shape.beam(head, end, 0.09, Diamond);
                    let pan = end - DVec3::Y * 1.1;
                    for a in [0.3, 2.4, 4.5] {
                        let rim = pan + DVec3::new(f64::sin(a), 0.0, f64::cos(a)) * 0.34;
                        self.shape.beam(end, rim, 0.014, Glow);
                    }
                    self.round(
                        pan - DVec3::Y * 0.08,
                        &[
                            (0.0, 0.0),
                            (0.3, 0.02),
                            (0.38, 0.1),
                            (0.32, 0.1),
                            (0.0, 0.06),
                        ],
                        8,
                        Diamond,
                    );
                    if s > 0.0 {
                        // A stone on one side, on the other only light; and
                        // it is the light that weighs more.
                        crystal(pan, DVec3::Y, 0.4, 0.07, Glow, self.shape);
                    } else {
                        let y = pan.y;
                        self.shape.block(&square(pan, 0.15), y, y + 0.26, Skin);
                    }
                }
                self.light(1.0, 1.3, 0.4, 0.8, 7.0);
            }
            Thing::Clock => {
                self.kerb(1.2, 0.95, 0.42, 0.3, Water);
                shard(
                    self.p(0.0, 0.2, 0.0),
                    self.p(0.0, 3.0, 0.0),
                    0.3,
                    self.shape,
                );
                for k in 0..5 {
                    let t = f64::from(k);
                    let a = 1.7 * t;
                    let at = self.p(0.42 * a.sin(), 0.75 + 0.48 * t, 0.42 * a.cos());
                    self.round(
                        at,
                        &[
                            (0.0, 0.0),
                            (0.2, 0.04),
                            (0.3, 0.16),
                            (0.24, 0.16),
                            (0.0, 0.1),
                        ],
                        8,
                        Skin,
                    );
                    if k > 0 {
                        // The drop on its way to the next.
                        let drop = at + DVec3::new(a.sin(), -0.2, a.cos()) * 0.26;
                        crystal(drop, -DVec3::Y, 0.09, 0.016, Glow, self.shape);
                    }
                }
                self.light(0.0, 1.9, 0.6, 0.8, 7.0);
            }
            Thing::Ring => {
                for k in 0..8 {
                    if self.c.yes(0.08) {
                        continue;
                    }
                    let a = TAU * (f64::from(k) + 0.5) / 8.0;
                    let at = self.p(1.55 * a.sin(), 0.0, 1.55 * a.cos());
                    self.slabs(
                        at,
                        &[(0.34, 0.26, Chain), (0.26, 0.12, Skin), (0.36, 0.1, Skin)],
                    );
                }
                self.slabs(self.at, &[(0.62, 0.2, Skin), (0.45, 0.14, Skin)]);
                let at = self.p(0.0, 0.34, 0.0);
                crystal(at, DVec3::Y, 0.8, 0.13, Glow, self.shape);
                self.light(0.0, 1.2, 0.0, 1.0, 8.0);
            }
            Thing::Throne => {
                self.chair(1.5, 2.7);
                for k in 0..7 {
                    let x = -0.66 + 0.22 * f64::from(k);
                    let tall = 1.0 - 0.9 * (x / 0.75).powi(2);
                    let at = self.p(x, 1.9 + 0.5 * tall, -0.44);
                    let up = (DVec3::Y + self.side * 0.35 * x).normalize();
                    crystal(at, up, 0.4 + 0.8 * tall, 0.085, Diamond, self.shape);
                }
                let at = self.p(0.0, 2.2, -0.26);
                crystal(at, DVec3::Y, 0.35, 0.06, Glow, self.shape);
                self.light(0.0, 2.0, 0.5, 1.0, 8.0);
            }
            Thing::Chair => {
                self.chair(0.95, 1.55);
                let at = self.p(0.0, self.top, 0.6);
                crystal(at, -DVec3::Y, 0.6, 0.08, Glow, self.shape);
                self.light(0.0, self.top - 1.0, 0.7, 1.1, 6.5);
            }
            Thing::Organ => {
                self.block([-1.75, 0.0, -0.75], [1.75, 0.42, 0.2], Chain);
                self.block([-1.6, 0.42, -0.75], [1.6, 0.8, 0.0], Skin);
                for k in 0..15 {
                    let x = -1.4 + 0.2 * f64::from(k);
                    let tall = 0.6 + (self.top - 1.7).min(2.6) * (x.abs() / 1.4).powf(1.3);
                    let at = self.p(x, 0.78, -0.42);
                    let stuff = if k % 5 == 2 { Glow } else { Diamond };
                    crystal(at, DVec3::Y, tall, 0.075, stuff, self.shape);
                }
                self.block([-0.7, 0.8, -0.2], [0.7, 0.9, 0.1], Script);
                self.light(0.0, 1.7, 0.4, 0.9, 7.0);
            }
            Thing::Gong => {
                for s in [-1.0, 1.0] {
                    let at = self.p(s * 1.35, 0.0, 0.0);
                    self.slabs(at, &[(0.36, 0.36, Chain)]);
                    shard(
                        at + DVec3::Y * 0.3,
                        self.p(s * 1.2, 2.9, 0.0),
                        0.22,
                        self.shape,
                    );
                }
                self.block([-1.5, 2.75, -0.14], [1.5, 2.95, 0.14], Skin);
                let heart = self.p(0.0, 1.6, 0.0);
                self.hoop(heart, self.way, 0.95, 0.1, 16, Diamond);
                let on = |r: f64, z: f64, k: usize| {
                    let a = TAU * (k % 16) as f64 / 16.0;
                    heart + (self.side * a.sin() + DVec3::Y * a.cos()) * r + self.way * z
                };
                for s in [-1.0, 1.0] {
                    for (a, b) in [((0.92, 0.0), (0.4, 0.06)), ((0.4, 0.06), (0.0, 0.15))] {
                        for k in 0..16 {
                            let c = [
                                on(a.0, s * a.1, k),
                                on(a.0, s * a.1, k + 1),
                                on(b.0, s * b.1, k + 1),
                                on(b.0, s * b.1, k),
                            ];
                            self.shape.four(c, self.way * s, Skin, 0.0);
                        }
                    }
                }
                for s in [-0.6, 0.6] {
                    let (a, b) = (self.p(s, 2.75, 0.0), self.p(s, 2.3, 0.0));
                    self.shape.beam(a, b, 0.03, Diamond);
                }
                self.light(0.0, 2.4, 1.0, 0.8, 7.0);
            }
            Thing::Bell => {
                self.claws(3, 1.4, 3.0, 0.1);
                self.slabs(self.at, &[(1.15, 0.3, Chain)]);
                let at = self.p(0.0, 0.95, 0.0);
                self.round(
                    at,
                    &[
                        (0.74, 0.0),
                        (0.84, 0.03),
                        (0.7, 0.3),
                        (0.56, 0.9),
                        (0.44, 1.25),
                        (0.18, 1.42),
                        (0.0, 1.45),
                    ],
                    16,
                    Skin,
                );
                let hang = self.p(0.0, 1.3, 0.0);
                crystal(hang, -DVec3::Y, 0.8, 0.1, Glow, self.shape);
                self.light(0.0, 0.7, 0.0, 0.8, 7.0);
            }
            Thing::Eggs => {
                self.kerb(1.3, 1.05, 0.4, 0.2, Skin);
                for k in 0..6 {
                    let a = TAU * f64::from(k) / 5.0;
                    let r = if k == 5 { 0.0 } else { 0.62 };
                    let at = self.p(r * a.sin(), 0.18, r * a.cos());
                    let s = self.c.between(0.85, 1.1) * if k == 5 { 1.35 } else { 1.0 };
                    let egg = [
                        (0.12, 0.0),
                        (0.26, 0.16),
                        (0.3, 0.36),
                        (0.23, 0.6),
                        (0.1, 0.76),
                        (0.0, 0.79),
                    ]
                    .map(|(r, h)| (r * s, h * s));
                    if k == 5 {
                        // One has opened. It is empty.
                        self.round(at, &egg[..4], 8, Diamond);
                        continue;
                    }
                    self.round(at, &egg, 8, Diamond);
                    if self.c.yes(0.6) {
                        self.hoop(at + DVec3::Y * 0.36 * s, DVec3::Y, 0.3 * s, 0.02, 8, Glow);
                    }
                }
                self.light(0.0, 1.0, 0.0, 0.55, 5.5);
            }
            Thing::Sphere => {
                self.kerb(1.3, 1.05, 0.4, 0.12, Diamond);
                let r = 0.85;
                let low = self.p(0.0, 0.95, 0.0);
                let ball: Vec<(f64, f64)> = (0..=10)
                    .map(|k| {
                        let a = std::f64::consts::PI * f64::from(k) / 10.0;
                        (r * a.sin(), r * (1.0 - a.cos()))
                    })
                    .collect();
                self.round(low, &ball, 24, Diamond);
                self.hoop(
                    low + DVec3::Y * r,
                    DVec3::new(0.3, 1.0, 0.1),
                    1.2,
                    0.02,
                    32,
                    Glow,
                );
                self.light(0.0, 0.5, 0.0, 0.6, 6.0);
            }
            Thing::Knot => {
                self.slabs(self.at, &[(0.9, 0.4, Chain), (0.55, 0.16, Skin)]);
                let heart = self.p(0.0, 1.95, 0.0);
                let on = |k: usize| {
                    let t = TAU * (k % 60) as f64 / 60.0;
                    let r = 0.58 + 0.27 * (3.0 * t).cos();
                    heart
                        + self.side * r * (2.0 * t).cos()
                        + DVec3::Y * r * (2.0 * t).sin()
                        + self.way * 0.3 * (3.0 * t).sin()
                };
                let on: Vec<DVec3> = (0..=60).map(on).collect();
                for (k, pair) in on.windows(2).enumerate() {
                    let stuff = if k % 20 == 7 { Glow } else { Diamond };
                    self.shape.beam(pair[0], pair[1], 0.17, stuff);
                }
                self.light(0.0, 1.9, 0.9, 0.9, 7.0);
            }
            Thing::Cubes => {
                self.slabs(self.at, &[(0.95, 0.4, Chain), (0.6, 0.12, Skin)]);
                for k in 0..27 {
                    let (i, j, l) = (k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1);
                    let (i, j, l) = (f64::from(i), f64::from(j), f64::from(l));
                    let off = 1.0 + 0.65 * (0.5 + 0.5 * i) * (0.5 + 0.5 * l) + 0.12 * self.c.next();
                    let at = self.p(0.36 * i * off, 1.75 + 0.36 * j * off, 0.36 * l * off);
                    let half = 0.15;
                    let stuff = if k == 13 {
                        Glow
                    } else if k % 4 == 1 {
                        Diamond
                    } else {
                        Skin
                    };
                    self.shape
                        .block(&square(at, half), at.y - half, at.y + half, stuff);
                }
                self.light(0.0, 1.75, 0.0, 1.1, 7.0);
            }
            Thing::Hand => {
                self.kerb(1.4, 1.15, 0.4, 0.3, Skin);
                self.shape
                    .beam(self.p(0.0, 0.2, 0.0), self.p(0.0, 1.35, 0.0), 0.55, Skin);
                self.block([-0.5, 1.2, -0.2], [0.5, 1.95, 0.2], Skin);
                for k in 0..5 {
                    let thumb = k == 0;
                    let x = if thumb {
                        -0.6
                    } else {
                        -0.62 + 0.27 * f64::from(k)
                    };
                    let (y, long) = if thumb {
                        (1.45, 0.42)
                    } else {
                        (1.92, 0.42 - 0.05 * (f64::from(k) - 2.4).abs())
                    };
                    let out = if thumb { -0.3 } else { 0.1 * (x / 0.5) };
                    let a = self.p(x, y, 0.0);
                    let b = self.p(x + out, y + long, 0.12);
                    let c = self.p(x + 0.7 * out, y + 1.75 * long, 0.42);
                    self.shape.beam(a, b, 0.22, Skin);
                    self.shape.beam(b, c, 0.18, Skin);
                }
                let at = self.p(0.0, 2.0, 0.5);
                crystal(at, DVec3::Y, 0.5, 0.1, Glow, self.shape);
                self.light(0.0, 2.3, 0.6, 1.0, 8.0);
            }
            Thing::Nowhere => {
                // Steps along the wall that end in the air.
                let rise = (self.top - 1.6).min(3.0);
                let (foot, half) = (self.p(-1.7, 0.0, -0.3), self.way * 0.4);
                steps(foot, self.side * 2.8, half, rise, self.shape);
                let _ = STEP;
                let at = self.p(1.35, rise + 1.0, -0.3);
                self.hoop(at, self.side, 0.7, 0.05, 8, Glow);
                self.light(1.3, rise + 0.6, 0.3, 0.8, 7.0);
            }
            Thing::Sealed => {
                let f = Frame {
                    foot: self.p(0.0, 0.0, -0.75),
                    along: self.side,
                    into: self.way,
                };
                self.block([-1.7, 0.0, -0.9], [1.7, 0.42, -0.74], Chain);
                self.block([-1.7, 0.42, -0.9], [1.7, 3.75, -0.75], Skin);
                self.block([-1.2, 0.0, -0.75], [1.2, 3.3, -0.7], Diamond);
                way_frame(&f, self.shape);
                self.block([-0.02, 0.0, -0.7], [0.02, 3.3, -0.69], Glow);
                let at = self.p(0.0, 1.6, -0.66);
                self.hoop(at, self.way, 0.42, 0.05, 8, Glow);
                self.light(0.0, 1.6, 0.2, 0.7, 6.0);
            }
            Thing::Arch => {
                self.block([-1.7, 0.0, -0.7], [1.7, 0.4, 0.7], Chain);
                let heart = self.p(0.0, 2.05, 0.0);
                self.hoop(heart, self.way, 1.55, 0.3, 8, Skin);
                self.hoop(heart, self.way, 1.34, 0.12, 8, Diamond);
                for k in 0..8 {
                    let a = TAU * f64::from(k) / 8.0;
                    let out = self.side * a.sin() + DVec3::Y * a.cos();
                    // One of the eight that should light it still does.
                    let stuff = if k == 3 { Glow } else { Diamond };
                    let long = if k == 4 { 0.1 } else { 0.42 };
                    crystal(heart + out * 1.55, out, long, 0.09, stuff, self.shape);
                }
                self.light(1.2, 1.0, 0.7, 0.5, 6.0);
            }
            Thing::Mirror => {
                self.block([-1.0, 0.0, -0.6], [1.0, 0.36, 0.0], Chain);
                self.block([-0.85, 0.36, -0.55], [0.85, 2.75, -0.3], Skin);
                self.block([-0.68, 0.5, -0.3], [0.68, 2.6, -0.285], Water);
                for (a, b) in [
                    ([-0.75, 0.42], [-0.68, 2.68]),
                    ([0.68, 0.42], [0.75, 2.68]),
                    ([-0.75, 2.6], [0.75, 2.68]),
                    ([-0.75, 0.42], [0.75, 0.5]),
                ] {
                    self.block([a[0], a[1], -0.3], [b[0], b[1], -0.24], Diamond);
                }
                if self.c.yes(0.3) {
                    // Something in it gives light. Nothing before it does.
                    self.block([0.2, 1.5, -0.284], [0.23, 1.62, -0.28], Glow);
                    self.block([0.36, 1.5, -0.284], [0.39, 1.62, -0.28], Glow);
                }
            }
            Thing::Tree => {
                self.kerb(1.5, 1.2, 0.45, 0.36, Skin);
                let high = (self.top - 0.4).min(4.6);
                let fork = self.p(0.05, 0.45 * high, 0.0);
                shard(self.p(0.0, 0.2, 0.0), fork, 0.36, self.shape);
                for k in 0..7 {
                    let a = TAU * f64::from(k) / 7.0 + self.c.between(-0.2, 0.2);
                    let out = self.side * a.sin() + self.way * a.cos();
                    let up = self.c.between(0.68, 0.85) * high;
                    let knee = self.at + out * 0.65 + DVec3::Y * up;
                    shard(fork, knee, 0.17, self.shape);
                    for s in [-0.5, 0.0, 0.5] {
                        let b = a + s;
                        let out = self.side * b.sin() + self.way * b.cos();
                        let tip = self.at
                            + out * self.c.between(1.1, 1.6)
                            + DVec3::Y * (up + self.c.between(-0.15, 0.16 * high));
                        shard(knee, tip, 0.08, self.shape);
                        if self.c.yes(0.4) {
                            crystal(tip, -DVec3::Y, 0.22, 0.035, Glow, self.shape);
                        }
                    }
                }
                self.light(0.0, 0.72 * high, 0.0, 0.9, 9.0);
            }
            Thing::Eyes => {
                for k in 0..5 {
                    let x = -1.1 + 0.55 * f64::from(k);
                    let y = 1.2 + 0.7 * self.c.next();
                    let at = self.p(x, y, -0.58);
                    let r = self.c.between(0.13, 0.22);
                    self.hoop(at, self.way, r, 0.05, 8, Diamond);
                    self.block(
                        [x - 0.1 * r, y - 0.7 * r, -0.6],
                        [x + 0.1 * r, y + 0.7 * r, -0.55],
                        Glow,
                    );
                }
                self.light(0.0, 1.5, 0.3, 0.3, 4.0);
            }
            // These are made as they were before there were rooms.
            Thing::Figure
            | Thing::Stela
            | Thing::Altar
            | Thing::Statue
            | Thing::Shrine
            | Thing::Root => {}
        }
    }
}
