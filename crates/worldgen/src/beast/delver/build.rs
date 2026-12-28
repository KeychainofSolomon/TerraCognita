//! The body of a delver, from its genes: few faces, painted as all beasts are.
//!
//! Every corner knows what it hangs on (`Tie`), so there is one place that
//! knows how a body bends.

use super::pose::{Chain, JOINTS, Pose, Root, Waves, roots, spine_at};
use super::{CUTS, Foot, Genes, Limb, Mouth, Quirk, Skin, Sort, mix};
use crate::beast::paint::{Paint, Skin as Painted};
use crate::beast::{Beast, Corner, Dice, Hide, smooth};
use glam::{Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// How long all of them are while they are painted, in metres.
const BUILT: f32 = 1.6;
const MAW: Vec3 = Vec3::new(0.070, 0.012, 0.014);
const TOOTH: Vec3 = Vec3::new(0.300, 0.260, 0.170);
const STONE: Vec3 = Vec3::new(0.030, 0.032, 0.040);

/// What a corner hangs on, in lengths of its body.
#[derive(Clone, Copy, Debug)]
enum Tie {
    /// On the trunk: how far along, off it, and how much it swells as it
    /// breathes.
    Trunk(f32, Vec3, f32),
    /// On a jaw: where that turns, about what and how far, and off there.
    Jaw(f32, Vec3, Vec3, Vec3),
    /// On a limb: which, how far along in joints, off it.
    Limb(usize, f32, Vec2),
    /// On the skin of a wing: on which limb and how far along that, at what
    /// share of the trunk, and how far behind the arm.
    Web(usize, f32, f32, f32),
    /// On the sail: how far along, and how high.
    Sail(f32, f32),
    /// On one of a colony, in halves of that.
    Mote(Vec3),
}

#[derive(Clone)]
pub struct Delver {
    pub genes: Genes,
    pub beast: Beast,
    ties: Vec<Tie>,
    pub roots: Vec<Root>,
    /// For every corner how much light it gives, how far along the body that
    /// is, and how much light goes through it.
    pub glows: Vec<[f32; 3]>,
    /// Corners that stand for its lamps.
    pub lamps: Vec<u32>,
    /// Corners in the mouths of its chimneys.
    pub pores: Vec<u32>,
}

/// Nothing down here is clean: a dye with earth in it, and in the darker half.
fn muddy(ink: Vec3) -> Vec3 {
    let bright = ink.dot(Vec3::new(0.30, 0.59, 0.11));
    let earth = Vec3::new(1.14, 0.97, 0.76) * bright;
    let ink = ink.lerp(earth, 0.38);
    ink * (0.80 / (1.0 + bright * 1.1))
}

/// How far a trunk stands out at each of its ten corners, from below up one
/// side: a keel, a hollow flank, an edge along it. Nothing here is a tube.
const EDGES: [f32; 11] = [
    0.90, 1.00, 0.88, 1.12, 0.86, 1.20, 0.86, 1.12, 0.88, 1.00, 0.90,
];

/// The way of a limb at its joints, and its side and back there.
fn frames(c: &Chain) -> [[Vec3; 2]; JOINTS] {
    // Its side is carried on from joint to joint. Asked of each joint anew, it
    // would jump to the other side wherever the limb passes straight down.
    let mut side = Vec3::ZERO;
    std::array::from_fn(|k| {
        let d = (c.at[(k + 1).min(JOINTS - 1)] - c.at[k.saturating_sub(1)]).normalize_or(Vec3::X);
        side = if k == 0 {
            d.cross(c.up).normalize_or(d.any_orthonormal_vector())
        } else {
            (side - d * side.dot(d)).normalize_or(side)
        };
        [side, side.cross(d)]
    })
}

impl Delver {
    pub fn made(genes: Genes) -> Self {
        let mut it = Self {
            genes,
            beast: Beast::default(),
            ties: Vec::new(),
            roots: roots(&genes),
            glows: Vec::new(),
            lamps: Vec::new(),
            pores: Vec::new(),
        };
        if genes.rare.swarm > 0 {
            it.member();
        } else {
            it.trunk();
            it.head();
            for n in 0..it.roots.len() {
                it.limb(n);
            }
            it.few_have();
            it.hair();
        }
        let rest = it.bent(&Pose::shown(&genes, 0.0, 0.0, 0.0, &Waves::default(), 0.0));
        // One of a colony is painted as if it were a beast by itself.
        let whole = match genes.rare.swarm {
            0 => BUILT,
            _ => 0.5 * BUILT / genes.rare.mote,
        };
        for (c, p) in it.beast.corners.iter_mut().zip(rest) {
            c.at = p * (whole / genes.long);
        }
        it.beast = std::mem::take(&mut it.beast).trimmed();
        it
    }

    pub fn painted(&self, side: usize) -> Painted {
        self.beast.painted(Paint {
            clean: 0.0,
            mixes: false,
            side,
            plates: match self.genes.coat.skin {
                Skin::Scales => 0.040,
                Skin::Hide => 0.075,
                _ => 0.050,
            },
            face: 1.3,
            marks: None,
        })
    }

    /// The same, face by face.
    pub fn faces(&self, p: &Pose) -> Vec<[f32; 3]> {
        let at = self.bent(p);
        let corners = self.beast.triangles.iter();
        corners.map(|c| at[*c as usize].to_array()).collect()
    }

    /// Where all its corners are, in metres.
    pub fn bent(&self, p: &Pose) -> Vec<Vec3> {
        let long = self.genes.long;
        let frames: Vec<_> = p.limbs.iter().map(frames).collect();
        let on_limb = |n: usize, t: f32, off: Vec2| {
            let k = (t as usize).min(JOINTS - 2);
            let u = t - k as f32;
            let (c, f) = (&p.limbs[n], &frames[n]);
            let side = f[k][0].lerp(f[k + 1][0], u);
            let back = f[k][1].lerp(f[k + 1][1], u);
            c.at[k].lerp(c.at[k + 1], u) + (side * off.x + back * off.y) * long
        };
        self.ties
            .iter()
            .map(|t| match *t {
                Tie::Trunk(f, off, swells) => {
                    let off = off * (1.0 + 0.035 * swells * p.breath);
                    spine_at(&p.spine, f).put(off * long)
                }
                Tie::Jaw(f, hinge, turn, off) => {
                    let q = Quat::from_scaled_axis(turn * p.jaw);
                    spine_at(&p.spine, f).put((hinge + q * off) * long)
                }
                Tie::Limb(n, t, off) => on_limb(n, t, off),
                Tie::Web(n, t, f, back) => {
                    // It hangs back from its arm, and sags a little.
                    let to = spine_at(&p.spine, f).turn * Vec3::new(-1.0, 0.10, 0.0);
                    on_limb(n, t, Vec2::ZERO) + to * back * long
                }
                Tie::Sail(f, high) => {
                    let up = self.genes.cut(f)[0];
                    let y = up * 0.9 + high * mix(0.25, 1.0, p.sail);
                    let lies = Vec3::new(-0.5 * high * (1.0 - p.sail), y, 0.0);
                    spine_at(&p.spine, f).put(lies * long)
                }
                Tie::Mote(off) => off * self.genes.rare.mote * long,
            })
            .collect()
    }

    fn put(&mut self, tie: Tie, tint: Vec3, hide: Hide, on: [f32; 2]) -> u32 {
        let tint = muddy(tint) * if hide == Hide::Ray { 0.72 } else { 1.0 };
        self.ties.push(tie);
        self.glows.push([0.0, 0.0, 0.0]);
        self.beast.point(Corner {
            at: Vec3::ZERO,
            tint,
            hide,
            on_hide: on,
            on_marks: [0.0; 3],
        })
    }

    /// What follows from here on gives light, and lets some through.
    fn shines(&mut self, from: usize, much: f32, along: f32, thin: f32) {
        for g in &mut self.glows[from..] {
            *g = [g[0].max(much), along, g[2].max(thin)];
        }
    }

    fn face(&mut self, t: [u32; 3]) {
        self.beast.triangles.extend(t);
    }

    /// A face that is seen from both sides.
    fn leaf(&mut self, t: [u32; 3]) {
        self.face(t);
        self.face([t[0], t[2], t[1]]);
    }

    fn hide(&self) -> Hide {
        match self.genes.coat.skin {
            Skin::Wet => Hide::Wet,
            Skin::Shell => Hide::Bands,
            Skin::Hide => Hide::Cracks,
            Skin::Fleece => Hide::Coat,
            Skin::Scales => Hide::Feathers,
        }
    }

    /// Its colour at a share of its length, `s` up its side from -1 to 1.
    fn ink(&self, f: f32, s: f32) -> Vec3 {
        let c = &self.genes.coat;
        let ink = c
            .flank
            .lerp(c.belly, smooth(-0.05, -0.65, s))
            .lerp(c.back, smooth(0.10, 0.75, s));
        // What is in it shows through its side.
        let gut =
            smooth(0.62, 0.05, (s + 0.10).abs()) * smooth(0.20, 0.32, f) * smooth(0.92, 0.72, f);
        let ink = ink.lerp(c.gut, gut * c.glass);
        let ink = if c.bands > 0.0 {
            let t = (f * c.bands).fract();
            if t < c.banded && f > 0.10 {
                c.band
            } else {
                ink
            }
        } else {
            ink
        };
        ink.lerp(c.head, smooth(0.20, 0.08, f))
    }

    /// A tube on ties: `rings` each with where it is and half how wide it is
    /// aside and up; and its colour.
    fn tube(
        &mut self,
        rings: &[(f32, Vec2, Vec3)],
        sides: usize,
        hide: Hide,
        on: impl Fn(f32, Vec2) -> Tie,
    ) {
        let mut last: Vec<u32> = Vec::new();
        for (k, (t, half, ink)) in rings.iter().enumerate() {
            let ring: Vec<u32> = (0..=sides)
                .map(|n| {
                    let (s, c) = (n as f32 / sides as f32 * TAU).sin_cos();
                    let off = Vec2::new(c * half.x, s * half.y);
                    self.put(
                        on(*t, off),
                        *ink,
                        hide,
                        [n as f32 / sides as f32 * 0.3, k as f32 * 0.1],
                    )
                })
                .collect();
            if !last.is_empty() {
                self.beast.join(&ring, &last);
            }
            last = ring;
        }
        let (t, _, ink) = rings[rings.len() - 1];
        let m = self.put(
            on(t, Vec2::ZERO),
            ink,
            hide,
            [0.15, rings.len() as f32 * 0.1],
        );
        for n in 0..sides {
            self.face([last[n + 1], last[n], m]);
        }
    }

    fn trunk(&mut self) {
        let g = self.genes;
        let hide = self.hide();
        // The cuts: at each ring one that stands out and one that lies in.
        let mut cuts: Vec<(f32, f32)> = Vec::new();
        let rings = g.trunk.rings.round() as usize;
        if rings > 0 {
            cuts.push((0.0, 1.0));
            for n in 0..rings {
                let at = |t: f32| 0.05 + 0.95 * (n as f32 + t) / rings as f32;
                cuts.push((at(0.0), 1.0 - g.trunk.deep));
                cuts.push((at(0.12), 1.0));
                cuts.push((at(0.90), 1.0 + g.trunk.plates));
            }
            cuts.push((1.0, 0.8));
        } else {
            cuts.extend((0..=CUTS * 2 - 2).map(|k| (k as f32 / (CUTS * 2 - 2) as f32, 1.0)));
        }
        let sides = 10;
        let mut last: Vec<u32> = Vec::new();
        let many = cuts.len();
        for (k, (f, wide)) in cuts.into_iter().enumerate() {
            let [up, down, side, _] = g.cut(f);
            // Ribs, where it has no rings.
            let bare = rings == 0 && k % 2 == 1 && (0.28..0.80).contains(&f);
            let wide = if bare { 0.90 } else { wide };
            let sharp = match g.coat.skin {
                Skin::Wet => 0.65,
                _ => 1.0,
            };
            let ring: Vec<u32> = (0..=sides)
                .map(|n| {
                    let a = n as f32 / sides as f32 * TAU - PI * 0.5;
                    let (s, c) = a.sin_cos();
                    let low = wide < 0.99;
                    // Plates stand out over the back, and not under it.
                    let wide = if s < -0.2 { wide.min(1.0) } else { wide };
                    let edge = if g.trunk.round {
                        [1.10, 0.88][n % 2]
                    } else {
                        EDGES[n]
                    };
                    let wide = wide * mix(1.0, edge, sharp);
                    let y = s * if s > 0.0 { up } else { down } * wide;
                    let off = Vec3::new(0.0, y, c * side * wide);
                    let hollow = if edge < 0.89 { 0.70 } else { 1.0 };
                    let round = n as f32 / sides as f32;
                    let ink = self.ink(f, s) * hollow * if low { 0.55 } else { 1.0 };
                    let id = self.put(
                        Tie::Trunk(f, off, smooth(0.1, 0.4, f)),
                        ink,
                        hide,
                        [round * 1.2, f * BUILT],
                    );
                    self.glows[id as usize] = [0.0, f, g.coat.glass];
                    id
                })
                .collect();
            if last.is_empty() || k + 1 == many {
                // Shut before and behind, a little rounded.
                let ends = if last.is_empty() { 0.018 } else { -0.018 };
                let m = self.put(
                    Tie::Trunk(f, Vec3::new(ends, 0.0, 0.0), 0.0),
                    self.ink(f, 0.0),
                    hide,
                    [0.6, f * BUILT - ends * 4.0],
                );
                for n in 0..sides {
                    let t = [ring[n], ring[n + 1], m];
                    self.face(if last.is_empty() {
                        t
                    } else {
                        [t[1], t[0], t[2]]
                    });
                }
            }
            if !last.is_empty() {
                self.beast.join(&last, &ring);
            }
            last = ring;
        }
        self.spots();
        if let Some(light) = g.glow.filter(|_| g.way.quirk == Quirk::Angles) {
            // A lantern in its hind end.
            let from = self.ties.len();
            let rings: Vec<(f32, Vec2, Vec3)> = [(0.93, 0.6), (0.97, 1.25), (1.0, 0.9)]
                .iter()
                .map(|(f, w)| (*f, Vec2::splat(g.cut(*f)[2] * w), g.coat.spots))
                .collect();
            self.tube(&rings, 6, Hide::Bare, |f, off| {
                Tie::Trunk(f, Vec3::new(0.0, off.y, off.x), 0.0)
            });
            self.shines(from, light.bulbs, 0.0, 1.0);
            self.lamps.push(from as u32 + 9);
        }
    }

    /// Spots, and with them lights.
    fn spots(&mut self) {
        let g = self.genes;
        let c = &g.coat;
        let mut dice = Dice(0x5eed ^ (g.long * 1000.0) as u64);
        for _ in 0..c.strewn as usize {
            let f = 0.12 + 0.80 * dice.roll();
            let a = PI * (0.10 + 0.80 * dice.roll());
            let half = c.spot * (0.6 + 0.8 * dice.roll());
            let [up, down, side, _] = g.cut(f);
            let on = |f: f32, a: f32| {
                let (s, co) = a.sin_cos();
                let y = s * if s > 0.0 { up } else { down } * (1.02 + g.trunk.plates);
                Tie::Trunk(
                    f,
                    Vec3::new(0.0, y, co * side * (1.02 + g.trunk.plates)),
                    1.0,
                )
            };
            let from = self.ties.len();
            let m = self.put(on(f, a), c.spots, Hide::Bare, [0.0; 2]);
            let turn = half / side.max(up).max(0.01);
            let rim: Vec<u32> = (0..5)
                .map(|k| {
                    let (s, co) = (k as f32 / 5.0 * TAU).sin_cos();
                    let r = 0.75 + 0.5 * dice.roll();
                    self.put(
                        on(f + co * half * r, a + s * turn * r),
                        c.spots,
                        Hide::Bare,
                        [co, s],
                    )
                })
                .collect();
            for k in 0..5 {
                self.leaf([m, rim[k], rim[(k + 1) % 5]]);
            }
            if let Some(l) = g.glow.filter(|l| l.spots > 0.0) {
                self.shines(from, l.spots, f, 0.0);
            }
        }
    }

    /// A cone on a jaw or on the trunk.
    fn cone(
        &mut self,
        tie: impl Fn(Vec3) -> Tie,
        foot: Vec3,
        tip: Vec3,
        half: f32,
        ink: (Vec3, Vec3),
    ) {
        let d = (tip - foot).normalize_or(Vec3::Y);
        let a = d.any_orthonormal_vector();
        let b = d.cross(a);
        let ring: Vec<u32> = (0..3)
            .map(|k| {
                let (s, c) = (k as f32 / 3.0 * TAU).sin_cos();
                self.put(
                    tie(foot + (a * c + b * s) * half),
                    ink.0,
                    Hide::Horn,
                    [c, s],
                )
            })
            .collect();
        let t = self.put(tie(tip), ink.1, Hide::Horn, [0.0; 2]);
        for k in 0..3 {
            self.leaf([ring[k], ring[(k + 1) % 3], t]);
        }
    }

    fn head(&mut self) {
        let g = self.genes;
        let h = g.head;
        let [up, down, side, _] = g.cut(0.03);
        let gape = h.gape;
        match h.mouth {
            Mouth::Under => {}
            Mouth::Fangs => {
                for z in [-1.0f32, 1.0] {
                    let hinge = Vec3::new(0.030, -0.25 * down, 0.62 * side * z);
                    let on = move |p: Vec3| Tie::Jaw(0.0, hinge, Vec3::Y * -0.75 * z, p);
                    // Each bends in to the other.
                    let elbow = Vec3::new(0.62 * gape, -0.10 * gape, 0.30 * gape * z);
                    let tip = Vec3::new(1.05 * gape, -0.22 * gape, -0.42 * side * z);
                    let ink = (g.coat.head * 0.6, Vec3::new(0.05, 0.03, 0.02));
                    self.cone(
                        on,
                        Vec3::ZERO,
                        elbow * 1.15,
                        0.20 * gape,
                        (g.coat.head, ink.0),
                    );
                    self.cone(on, elbow * 0.85, tip, 0.13 * gape, ink);
                }
                self.hole(
                    Vec3::new(0.020, -0.30 * down, 0.0),
                    Vec2::new(0.40 * side, 0.35 * down),
                );
            }
            Mouth::Jaws => self.jaws(),
            Mouth::Ring => {
                let half = Vec2::new(side, 0.5 * (up + down)) * gape;
                let mid = Vec3::new(0.024, 0.5 * (up - down), 0.0);
                self.hole(mid, half);
                for k in 0..9 {
                    let a = k as f32 / 9.0 * TAU;
                    let (s, c) = a.sin_cos();
                    let foot = mid + Vec3::new(0.004, s * half.y, c * half.x);
                    let to = Vec3::new(0.012, -s * half.y * 0.55, -c * half.x * 0.55);
                    let turn = Vec3::new(0.0, c, -s) * 0.9;
                    let on = move |p: Vec3| Tie::Jaw(0.0, foot, turn, p);
                    self.cone(on, Vec3::ZERO, to, 0.16 * half.x, (g.coat.head, TOOTH));
                }
            }
            Mouth::Rasp => {
                let mid = Vec3::new(0.026, -0.62 * down, 0.0);
                self.hole(mid, Vec2::new(0.62 * side, 0.30 * down) * gape);
                // Lips that feel, one on each side.
                for z in [-1.0f32, 1.0] {
                    let on = move |p: Vec3| Tie::Jaw(0.0, mid, Vec3::Y * -0.3 * z, p);
                    let ink = (g.coat.head, g.coat.belly);
                    self.cone(
                        on,
                        Vec3::Z * 0.6 * side * z,
                        Vec3::new(0.05, -0.6 * down, 0.9 * side * z),
                        0.022,
                        ink,
                    );
                }
            }
        }
        self.eyes();
        for n in 0..h.pits {
            for z in [-1.0f32, 1.0] {
                let f = 0.035 + 0.026 * n as f32;
                let [up, down, side, _] = g.cut(f);
                let p = Vec3::new(0.0, 0.22 * up - 0.12 * down, 0.99 * side * z);
                let r = 0.22 * side.min(0.06);
                self.pit(f, p, Vec3::new(0.25, 0.1, z).normalize(), r);
            }
        }
        if h.ears > 0.0 {
            self.ears();
        }
    }

    /// A dark dent with a rim.
    fn pit(&mut self, f: f32, at: Vec3, out: Vec3, half: f32) {
        let a = out.any_orthonormal_vector();
        let b = out.cross(a);
        let tint = self.genes.coat.head * 1.25;
        let m = self.put(
            Tie::Trunk(f, at - out * half * 0.1, 0.0),
            MAW * 0.35,
            Hide::Bare,
            [0.0; 2],
        );
        let ring = |it: &mut Self, r: f32, o: f32, ink: Vec3| -> Vec<u32> {
            (0..6)
                .map(|k| {
                    let (s, c) = (k as f32 / 6.0 * TAU).sin_cos();
                    let p = at + (a * c + b * s) * half * r + out * half * o;
                    it.put(Tie::Trunk(f, p, 0.0), ink, Hide::Bare, [c * r, s * r])
                })
                .collect()
        };
        let inner = ring(self, 0.62, 0.22, MAW * 0.6);
        let outer = ring(self, 1.1, -0.05, tint);
        for k in 0..6 {
            let j = (k + 1) % 6;
            self.leaf([inner[k], inner[j], m]);
            self.leaf([outer[k], outer[j], inner[k]]);
            self.leaf([inner[k], outer[j], inner[j]]);
        }
    }

    /// The dark of a mouth, on the front of its head.
    fn hole(&mut self, mid: Vec3, half: Vec2) {
        let m = self.put(Tie::Trunk(0.0, mid, 0.0), MAW * 0.4, Hide::Bare, [0.0; 2]);
        let rim: Vec<u32> = (0..8)
            .map(|k| {
                let (s, c) = (k as f32 / 8.0 * TAU).sin_cos();
                let p = mid + Vec3::new(-0.004, s * half.y, c * half.x);
                self.put(Tie::Trunk(0.0, p, 0.0), MAW * 1.6, Hide::Bare, [c, s])
            })
            .collect();
        for k in 0..8 {
            self.leaf([rim[k], rim[(k + 1) % 8], m]);
        }
    }

    /// Two jaws before its head: a wedge each, with teeth along the rim.
    fn jaws(&mut self) {
        let g = self.genes;
        let [up, down, side, _] = g.cut(0.02);
        let gape = g.head.gape;
        let hide = self.hide();
        for (y, turn) in [(1.0f32, 0.12f32), (-1.0, -0.70)] {
            let thick = if y > 0.0 { up } else { 0.8 * down };
            let hinge = Vec3::new(-0.01, -0.10 * down, 0.0);
            let on = move |p: Vec3| Tie::Jaw(0.0, hinge, Vec3::Z * turn, p);
            let mut last: Vec<u32> = Vec::new();
            let ink = self.ink(0.0, y * 0.8);
            for k in 0..=3 {
                let t = k as f32 / 3.0;
                let (w, h) = (side * (1.0 - 0.62 * t * t), thick * (1.0 - 0.72 * t));
                let ring: Vec<u32> = (0..=5)
                    .map(|n| {
                        let (s, c) = (n as f32 / 5.0 * PI).sin_cos();
                        let p = Vec3::new(gape * t, y * (s * h + 0.002), c * w * y);
                        self.put(on(p), ink, hide, [n as f32 * 0.1, -t * gape * BUILT])
                    })
                    .collect();
                if !last.is_empty() {
                    self.beast.join(&ring, &last);
                    let maw = |it: &mut Self, from: u32| {
                        let tie = it.ties[from as usize];
                        it.put(tie, MAW, Hide::Bare, [0.0; 2])
                    };
                    let flat = [last[0], last[5], ring[0], ring[5]].map(|k| maw(self, k));
                    self.leaf([flat[0], flat[1], flat[3]]);
                    self.leaf([flat[0], flat[3], flat[2]]);
                }
                last = ring;
            }
            let m = self.put(
                on(Vec3::new(gape * 1.06, y * thick * 0.12, 0.0)),
                ink,
                hide,
                [0.25, -gape * BUILT],
            );
            for n in 0..5 {
                self.leaf([last[n], last[n + 1], m]);
            }
            for k in 0..5 {
                for z in [-1.0f32, 1.0] {
                    let t = 0.30 + 0.17 * k as f32;
                    let w = side * (1.0 - 0.62 * t * t) * 0.92;
                    let foot = Vec3::new(gape * t, 0.0, w * z);
                    let long = 0.30 * gape * (0.55 + 0.9 * ((k * 3 % 4) as f32 / 3.0));
                    let tip = foot + Vec3::new(-0.2 * long, -y * long, 0.1 * long * z);
                    self.cone(on, foot, tip, 0.045 * gape, (TOOTH * 0.7, TOOTH));
                }
            }
        }
    }

    fn eyes(&mut self) {
        let g = self.genes;
        let h = g.head;
        for n in 0..h.eyes {
            // In pairs; and one odd one between them, on top.
            let odd = h.eyes % 2 == 1 && n + 1 == h.eyes;
            let z = if odd {
                0.0
            } else if n % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let f = 0.055 + 0.030 * (n / 2) as f32;
            let [up, _, side, _] = g.cut(f);
            let a: f32 = if odd {
                PI * 0.5
            } else {
                0.62 + 0.22 * (n / 2) as f32
            };
            let out = Vec3::new(0.18, a.sin(), a.cos() * z).normalize();
            let at = Vec3::new(0.0, a.sin() * up, a.cos() * side * z);
            let half = h.eye * mix(0.75, 1.0, h.sees);
            // What does not see any more is a scar in the skin.
            let ball = g.coat.head.lerp(h.iris, h.sees) * mix(0.55, 1.0, h.sees);
            let (p, q) = (
                out.any_orthonormal_vector(),
                out.cross(out.any_orthonormal_vector()),
            );
            let mut last: Vec<u32> = Vec::new();
            for (r, o, ink) in [
                (1.15f32, -0.15f32, g.coat.head * 0.7),
                (0.92, 0.22, ball * 0.6),
                (0.45, 0.52, ball),
            ] {
                let o = o * mix(0.35, 1.0, h.sees);
                let ring: Vec<u32> = (0..=6)
                    .map(|k| {
                        let (s, c) = (k as f32 / 6.0 * TAU).sin_cos();
                        let place = at + (p * c + q * s) * half * r + out * half * o;
                        self.put(Tie::Trunk(f, place, 0.0), ink, Hide::Bare, [c * r, s * r])
                    })
                    .collect();
                if !last.is_empty() {
                    self.beast.join(&last, &ring);
                }
                last = ring;
            }
            let dark = Vec3::splat(0.004).lerp(ball * 0.6, 1.0 - h.sees);
            let m = self.put(
                Tie::Trunk(f, at + out * half * mix(0.35, 0.60, h.sees), 0.0),
                dark,
                Hide::Bare,
                [0.0; 2],
            );
            for k in 0..6 {
                self.face([last[k], last[k + 1], m]);
            }
            if h.sees > 0.25 && !odd {
                // A ridge of bone over it, so that it looks out from under.
                let ahead = Vec3::X;
                let over = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
                let ink = g.coat.head * 0.75;
                let on = |p: Vec3| Tie::Trunk(f, at + p * half, 0.0);
                let a = self.put(
                    on(ahead * 1.7 + over * 0.35 + out * 0.5),
                    ink,
                    Hide::Horn,
                    [0.0; 2],
                );
                let b = self.put(
                    on(ahead * -1.9 + over * 1.7 + out * 0.9),
                    ink * 1.2,
                    Hide::Horn,
                    [0.05, 0.0],
                );
                let c = self.put(on(over * 1.9 - out * 0.4), ink, Hide::Horn, [0.0, 0.05]);
                let d = self.put(
                    on(over * 0.75 + out * 1.35),
                    ink * 0.8,
                    Hide::Horn,
                    [0.05; 2],
                );
                self.leaf([a, d, c]);
                self.leaf([d, b, c]);
            }
        }
    }

    /// Leaves of skin that stand up behind its head.
    fn ears(&mut self) {
        let g = self.genes;
        let long = g.head.ears;
        let [up, _, side, _] = g.cut(0.10);
        for z in [-1.0f32, 1.0] {
            let root = Vec3::new(0.0, 0.70 * up, 0.60 * side * z);
            let way = Vec3::new(-0.30, 0.80, 0.62 * z).normalize();
            let wide = Vec3::new(0.85, 0.25, 0.10 * z);
            let from = self.ties.len();
            let mut last: Option<[u32; 3]> = None;
            for k in 0..=5 {
                let t = k as f32 / 5.0;
                let w = long * 0.24 * (t * PI * 0.92 + 0.22).sin();
                let mid = root + way * long * t + Vec3::new(-0.10, 0.0, 0.10 * z) * long * t * t;
                let cup = way.cross(wide) * w * 0.55 * z;
                let on = |p: Vec3| Tie::Trunk(0.10, p, 0.0);
                let red = g.coat.head.lerp(Vec3::new(0.16, 0.045, 0.040), 0.45);
                let row = [
                    self.put(on(mid + wide * w), g.coat.head, Hide::Ray, [t, 0.0]),
                    self.put(on(mid - cup), red, Hide::Ray, [t, 0.1]),
                    self.put(on(mid - wide * w), g.coat.head, Hide::Ray, [t, 0.2]),
                ];
                if let Some(p) = last {
                    for n in 0..2 {
                        self.leaf([p[n], p[n + 1], row[n + 1]]);
                        self.leaf([p[n], row[n + 1], row[n]]);
                    }
                }
                last = Some(row);
            }
            self.shines(from, 0.0, 0.1, 0.7);
        }
    }

    fn limb(&mut self, n: usize) {
        let g = self.genes;
        let r = self.roots[n];
        let l = g.limbs[r.sort].expect("a root is of a limb");
        let shell = matches!(g.coat.skin, Skin::Shell);
        let hide = match l.sort {
            Sort::Gill | Sort::Oar | Sort::Wing => Hide::Ray,
            Sort::Thread | Sort::Whip => Hide::Bare,
            _ => self.hide(),
        };
        let from = self.ties.len();
        let end = (JOINTS - 1) as f32;
        let at = |t: f32| {
            (
                mix(l.thick[0], l.thick[1], t / end),
                l.root.lerp(l.tip, t / end),
            )
        };
        let on = move |t: f32, off: Vec2| Tie::Limb(n, t, off);
        // The hind ones of many are smaller.
        match l.sort {
            Sort::Walk | Sort::Grasp => {
                let stops: &[f32] = &[
                    0.0, 0.75, 1.0, 1.35, 2.3, 2.85, 3.0, 3.25, 4.2, 4.85, 5.0, 5.3, 6.0,
                ];
                let rings: Vec<(f32, Vec2, Vec3)> = stops
                    .iter()
                    .map(|t| {
                        let (half, ink) = at(*t);
                        let joint = [1.0, 3.0, 5.0].iter().any(|j| (t - j).abs() < 0.05);
                        let near = [0.75, 2.85, 4.85].iter().any(|j| (t - j).abs() < 0.05);
                        // Shell is pinched where it bends and thick before
                        // it; flesh swells between.
                        let swell = match (shell, joint, near) {
                            (true, true, _) => 0.62,
                            (true, _, true) => 1.22,
                            (false, true, _) => 1.06,
                            (false, _, false) => 1.12,
                            _ => 1.0,
                        };
                        let ink = if joint {
                            ink * if shell { 0.55 } else { 0.85 }
                        } else {
                            ink
                        };
                        let half = if *t >= end { half * 0.55 } else { half * swell };
                        (*t, Vec2::new(half * 0.74, half * 1.16), ink)
                    })
                    .collect();
                self.tube(&rings, 4, hide, on);
                self.spurs(n, &l);
                if l.thorns > 0.0 {
                    self.thorns(n, &l);
                }
            }
            Sort::Stub | Sort::Trunk => {
                let rings: Vec<(f32, Vec2, Vec3)> = (0..=12)
                    .map(|k| {
                        let t = k as f32 * 0.5;
                        let (half, ink) = at(t);
                        let ring = if k % 2 == 0 { 1.10 } else { 0.90 };
                        (
                            t,
                            Vec2::splat(half * ring),
                            ink * if k % 2 == 0 { 1.0 } else { 0.72 },
                        )
                    })
                    .collect();
                self.tube(&rings, 6, hide, on);
            }
            Sort::Whip => {
                let rings: Vec<(f32, Vec2, Vec3)> = (0..=9)
                    .map(|k| {
                        let t = k as f32 / 9.0 * end;
                        let (half, ink) = at(t);
                        (
                            t,
                            Vec2::splat(half),
                            ink * if k % 2 == 0 { 1.0 } else { 0.7 },
                        )
                    })
                    .collect();
                self.tube(&rings, 3, hide, on);
            }
            Sort::Oar => {
                let mut last: Option<[u32; 2]> = None;
                for k in 0..=5 {
                    let t = k as f32 / 5.0;
                    let w = l.thick[0]
                        * (0.45 + 1.1 * (t * PI * 0.8).sin())
                        * if k == 5 { 0.5 } else { 1.0 };
                    let ink = l.root.lerp(l.tip, t);
                    let row = [-1.0f32, 1.0].map(|s| {
                        self.put(
                            on(t * end, Vec2::new(w * s, 0.0)),
                            ink,
                            hide,
                            [s * 0.1, t * 0.5],
                        )
                    });
                    if let Some(p) = last {
                        self.leaf([p[0], p[1], row[1]]);
                        self.leaf([p[0], row[1], row[0]]);
                    }
                    last = Some(row);
                }
                self.shines(from, 0.0, r.along, 0.6);
            }
            Sort::Gill => {
                // A quill with threads on both sides.
                const ROWS: usize = 8;
                for k in 0..ROWS {
                    let (a, b) = (
                        k as f32 / ROWS as f32 * end,
                        (k as f32 + 0.75) / ROWS as f32 * end,
                    );
                    let w = l.thick[0] * (1.0 - 0.55 * k as f32 / ROWS as f32);
                    let ink = l.root.lerp(l.tip, k as f32 / ROWS as f32);
                    let foot = [a, b]
                        .map(|t| self.put(on(t, Vec2::ZERO), ink * 0.7, hide, [0.0, t * 0.1]));
                    for s in [-1.0f32, 1.0] {
                        let t = (b + 0.55).min(end);
                        let tip = self.put(
                            on(t, Vec2::new(w * s, w * 0.35)),
                            ink,
                            hide,
                            [0.2 * s, t * 0.1],
                        );
                        self.leaf([foot[0], foot[1], tip]);
                    }
                }
                self.shines(from, 0.0, r.along, 0.8);
            }
            Sort::Wing => self.wing(n, &l),
            Sort::Thread => {
                let half = l.thick[0];
                let rings: Vec<(f32, Vec2, Vec3)> = (0..=6)
                    .map(|k| (k as f32, Vec2::splat(half), l.root))
                    .collect();
                self.tube(&rings, 3, hide, on);
                let light = g.glow.map_or(0.0, |l| l.edges);
                self.shines(from, 0.25 * light, r.along, 0.9);
                // Drops on it, that hold what touches them.
                for k in 0..7 {
                    let t = 0.9 + k as f32 * 0.8;
                    let from = self.ties.len();
                    let w = half * (3.4 + 1.6 * ((k * 5 + n) % 3) as f32);
                    let steps = [(-0.12, 0.0), (0.0, 1.0), (0.13, 0.0)];
                    let rings: Vec<(f32, Vec2, Vec3)> = steps
                        .iter()
                        .map(|(d, r)| ((t + d).min(end), Vec2::splat(w * r + 1e-4), l.tip))
                        .collect();
                    self.tube(&rings, 4, hide, on);
                    self.shines(from, 0.55 * light, t / end, 1.0);
                }
            }
        }
        self.foot(n, &l);
    }

    /// Bone that stands out where a limb bends.
    fn spurs(&mut self, n: usize, l: &Limb) {
        for (t, long) in [(3.0f32, 3.4f32), (5.0, 2.6)] {
            let half = mix(l.thick[0], l.thick[1], t / (JOINTS - 1) as f32);
            let ink = l.root.lerp(l.tip, t / 6.0) * 0.8;
            let on = |t: f32, x: f32, y: f32| Tie::Limb(n, t, Vec2::new(x, y) * half);
            let a = self.put(on(t - 0.22, 0.0, 0.8), ink, Hide::Horn, [0.0; 2]);
            let b = self.put(on(t + 0.12, 0.7, 0.8), ink, Hide::Horn, [0.05, 0.0]);
            let c = self.put(on(t + 0.12, -0.7, 0.8), ink, Hide::Horn, [0.0, 0.05]);
            let tip = self.put(on(t + 0.10, 0.0, long), TOOTH * 0.7, Hide::Horn, [0.05; 2]);
            for (p, q) in [(a, b), (b, c), (c, a)] {
                self.leaf([p, q, tip]);
            }
        }
    }

    fn thorns(&mut self, n: usize, l: &Limb) {
        let grasp = l.sort == Sort::Grasp;
        let many = if grasp { 9 } else { 5 };
        for k in 0..many {
            let t = if grasp {
                1.6 + 0.48 * k as f32
            } else {
                2.2 + 0.7 * k as f32
            };
            let half = mix(l.thick[0], l.thick[1], t / (JOINTS - 1) as f32);
            let s = if k % 2 == 0 { 1.0 } else { -1.0 };
            // Those of an arm look in, to the other arm.
            let out = if grasp {
                Vec2::new(-0.75 * self.roots[n].side, -0.55 + 0.4 * s).normalize()
            } else {
                Vec2::new(0.6 * s, 0.8).normalize()
            };
            let long = l.thorns * (0.7 + 0.6 * ((k * 7 % 5) as f32 / 4.0));
            let foot = out * half * 0.6;
            let across = Vec2::new(-out.y, out.x) * half * 0.4;
            let ink = l.root * 0.6;
            let a = self.put(
                Tie::Limb(n, t - 0.10, foot + across),
                ink,
                Hide::Horn,
                [0.0; 2],
            );
            let b = self.put(
                Tie::Limb(n, t + 0.10, foot - across),
                ink,
                Hide::Horn,
                [0.0; 2],
            );
            let c = self.put(
                Tie::Limb(n, t + 0.18, foot + out * long),
                TOOTH * 0.8,
                Hide::Horn,
                [0.0; 2],
            );
            self.leaf([a, b, c]);
        }
    }

    /// Skin from the arm of the wing to the body.
    fn wing(&mut self, n: usize, l: &Limb) {
        let g = self.genes;
        let r = self.roots[n];
        let f = mix(l.from, l.to, r.along);
        let from = self.ties.len();
        let end = (JOINTS - 1) as f32;
        const OVER: usize = 3;
        let mut last: Vec<u32> = Vec::new();
        for k in 0..=6 {
            let t = k as f32 / 6.0;
            // The hind rim is cut in between its rays.
            let reach =
                l.long * 0.42 * (1.0 - 0.80 * t * t) * [1.0, 0.62, 0.94, 0.70, 1.0, 0.55, 0.9][k];
            let row: Vec<u32> = (0..=OVER)
                .map(|m| {
                    let u = m as f32 / OVER as f32;
                    let ink = l.root.lerp(l.tip, (0.3 * u + 0.7 * t).min(1.0));
                    // Barred, and dark along its rim.
                    let bar = [1.0, 0.45, 1.0, 0.75][(k + m) % 4];
                    let ink = ink * bar * if m == OVER { 0.4 } else { 1.0 };
                    let id = self.put(
                        Tie::Web(n, t * end, f, u * reach),
                        ink,
                        Hide::Ray,
                        [u * 0.4, t * 0.8],
                    );
                    if let Some(l) = g.glow.filter(|l| l.edges > 0.0 && m == OVER) {
                        self.glows[id as usize][0] = l.edges;
                    }
                    id
                })
                .collect();
            if !last.is_empty() {
                for m in 0..OVER {
                    self.leaf([last[m], last[m + 1], row[m + 1]]);
                    self.leaf([last[m], row[m + 1], row[m]]);
                }
            }
            last = row;
        }
        self.shines(from, 0.0, r.along, 0.75);
        let rings: Vec<(f32, Vec2, Vec3)> = (0..=6)
            .map(|k| {
                let half = mix(l.thick[0], l.thick[1], k as f32 / 6.0);
                (k as f32, Vec2::splat(half), l.root * 0.8)
            })
            .collect();
        self.tube(&rings, 4, self.hide(), move |t, off| Tie::Limb(n, t, off));
        // A thumb, to climb and hang by.
        let w = l.thick[0];
        let thumb = [
            (2.8, Vec2::new(w, 0.0)),
            (3.2, Vec2::new(-w, 0.0)),
            (3.1, Vec2::new(0.0, w * 3.5)),
        ]
        .map(|(t, off)| self.put(Tie::Limb(n, t, off), TOOTH * 0.5, Hide::Bare, [0.0; 2]));
        self.leaf(thumb);
    }

    fn foot(&mut self, n: usize, l: &Limb) {
        let end = (JOINTS - 1) as f32;
        let w = l.thick[1];
        let on = |t: f32, off: Vec2| Tie::Limb(n, t, off);
        match l.foot {
            Foot::None | Foot::Point => {}
            Foot::Pad => {
                // A disc that lies on the rock.
                let m = self.put(on(end, Vec2::ZERO), l.tip, Hide::Wet, [0.0; 2]);
                let rim: Vec<u32> = (0..6)
                    .map(|k| {
                        let (s, c) = (k as f32 / 6.0 * TAU).sin_cos();
                        let off = Vec2::new(c, 0.0) * w * 2.6;
                        self.put(
                            on(end - 0.35 * (0.5 + 0.5 * s), off),
                            l.tip * 0.8,
                            Hide::Wet,
                            [c, s],
                        )
                    })
                    .collect();
                for k in 0..6 {
                    self.leaf([rim[k], rim[(k + 1) % 6], m]);
                }
            }
            Foot::Claw => {
                for s in [-1.0f32, 0.0, 1.0] {
                    let a = self.put(
                        on(end - 0.30, Vec2::new(w * (s - 0.4), 0.0)),
                        l.tip,
                        Hide::Horn,
                        [0.0; 2],
                    );
                    let b = self.put(
                        on(end - 0.30, Vec2::new(w * (s + 0.4), w)),
                        l.tip,
                        Hide::Horn,
                        [0.0; 2],
                    );
                    let c = self.put(
                        on(end, Vec2::new(w * s * 4.4, w * 2.6)),
                        TOOTH * 0.5,
                        Hide::Horn,
                        [0.0; 2],
                    );
                    self.leaf([a, b, c]);
                }
            }
            Foot::Web => {
                // Four toes, the outer ones shorter, each with a ridge; and
                // between them skin that reaches two thirds of the way.
                let from = self.ties.len();
                let toe = |k: usize| {
                    let s = (k as f32 - 1.5) / 1.5;
                    (s, end - 0.22 * s * s)
                };
                let place = |s: f32, t: f32, low: f32| {
                    let far = ((t - (end - 1.0)) / 1.0).max(0.0);
                    on(t, Vec2::new(w * s * (0.75 + 3.0 * far), w * low))
                };
                for k in 0..4 {
                    let (s, tip) = toe(k);
                    let ink = l.tip * (0.86 + 0.08 * (k % 2) as f32);
                    let root = end - 0.95;
                    let a = self.put(place(s - 0.26, root, 0.0), ink * 0.8, Hide::Wet, [0.0; 2]);
                    let b = self.put(place(s + 0.26, root, 0.0), ink * 0.8, Hide::Wet, [0.1; 2]);
                    let up = self.put(
                        place(s, mix(root, tip, 0.45), 0.75),
                        ink,
                        Hide::Wet,
                        [0.05, 0.1],
                    );
                    let c = self.put(place(s, tip, 0.0), l.tip * 1.1, Hide::Wet, [0.05, 0.2]);
                    self.leaf([a, up, c]);
                    self.leaf([up, b, c]);
                    self.leaf([a, b, up]);
                }
                let skin = l.root * Vec3::new(0.95, 0.62, 0.60);
                let web = self.ties.len();
                for k in 0..3 {
                    let ((s, tip), (z, top)) = (toe(k), toe(k + 1));
                    let root = end - 0.95;
                    let m = self.put(
                        place(0.5 * (s + z), root + 0.05, 0.05),
                        skin * 0.8,
                        Hide::Ray,
                        [0.1, 0.0],
                    );
                    let a = self.put(place(s, tip - 0.28, 0.05), skin, Hide::Ray, [0.0, 0.2]);
                    let b = self.put(place(z, top - 0.28, 0.05), skin, Hide::Ray, [0.2, 0.2]);
                    let low = self.put(
                        place(0.5 * (s + z), end - 0.52, 0.05),
                        skin * 1.1,
                        Hide::Ray,
                        [0.1, 0.15],
                    );
                    self.leaf([m, a, low]);
                    self.leaf([m, low, b]);
                }
                self.shines(from, 0.0, 0.0, 0.35);
                self.shines(web, 0.0, 0.0, 0.9);
            }
            Foot::Fan => {
                for k in 0..5 {
                    let s = (k as f32 - 2.0) / 2.0;
                    let a = self.put(
                        on(end - 1.2, Vec2::new(w * 0.4 * s, 0.0)),
                        l.root,
                        Hide::Ray,
                        [0.0; 2],
                    );
                    let b = self.put(
                        on(end - 0.2, Vec2::new(w * 2.4 * (s - 0.18), 0.0)),
                        l.tip,
                        Hide::Ray,
                        [0.1, 0.2],
                    );
                    let c = self.put(
                        on(end, Vec2::new(w * 2.4 * (s + 0.18), 0.0)),
                        l.tip,
                        Hide::Ray,
                        [0.2, 0.2],
                    );
                    self.leaf([a, b, c]);
                }
            }
            Foot::Bulb => {
                let from = self.ties.len();
                let rings: Vec<(f32, Vec2, Vec3)> = [(5.55, 0.7), (5.8, 2.1), (6.0, 1.4)]
                    .iter()
                    .map(|(t, r)| (*t, Vec2::splat(w * r), l.tip))
                    .collect();
                self.tube(&rings, 5, Hide::Bare, on);
                let much = self.genes.glow.map_or(0.0, |g| g.bulbs);
                self.shines(from, much, 0.0, 1.0);
                if much > 0.0 {
                    self.lamps.push(from as u32);
                }
            }
        }
    }

    fn few_have(&mut self) {
        let g = self.genes;
        let rare = g.rare;
        if rare.shell > 0.0 {
            self.shell();
        }
        if rare.sail > 0.0 {
            self.sail();
        }
        if rare.fin > 0.0 {
            self.fin();
        }
        if rare.horns > 0.0 {
            self.antlers();
        }
        if rare.spines > 0.0 {
            for n in 0..11 {
                let f = 0.14 + 0.07 * n as f32;
                let up = g.cut(f)[0];
                let long = rare.spines * (0.6 + 0.4 * (n as f32 * 0.29 * PI).sin().abs());
                let foot = Vec3::Y * up * 0.92;
                let on = move |p: Vec3| Tie::Trunk(f, p, 1.0);
                self.cone(
                    on,
                    foot,
                    foot + Vec3::new(-0.6, 1.0, 0.0).normalize() * long,
                    0.010,
                    (g.coat.back * 0.6, TOOTH),
                );
            }
        }
        if rare.shards > 0.0 {
            self.shards();
        }
        if rare.vents > 0.0 {
            self.vents();
        }
        if rare.drips > 0.0 {
            self.drips();
        }
        if rare.stone > 0.0 {
            self.stone();
        }
    }

    /// A fold of skin that begins low on its back, stands highest over the
    /// tail, goes round the end of that as a leaf, and runs out under it. One
    /// can see through it, and its rim is frayed.
    fn fin(&mut self) {
        let g = self.genes;
        let high = g.rare.fin;
        const STEPS: usize = 30;
        // How much of the way is over the tail, and how far the leaf stands
        // out behind.
        const TOP: f32 = 0.52;
        let out = high * 1.75;
        let from = self.ties.len();
        let red = Vec3::new(0.60, 0.16, 0.13);
        let mut last: Option<[u32; 3]> = None;
        for k in 0..=STEPS {
            let t = k as f32 / STEPS as f32;
            let frays = if k % 2 == 1 { 0.87 } else { 1.0 };
            // Where it is rooted, which way it stands there, and how high.
            let (f, way, h) = if t < TOP {
                let u = t / TOP;
                let h = smooth(0.0, 0.62, u) * mix(1.0, 0.80, smooth(0.75, 1.0, u));
                (mix(0.44, 1.0, u), Vec3::new(-0.30 - 0.35 * u, 1.0, 0.0), h)
            } else if t < 1.0 - 0.36 {
                let u = (t - TOP) / (1.0 - 0.36 - TOP);
                let a = mix(0.95, -0.95, u);
                let long = mix(0.95, 1.75, (1.0 - (2.0 * u - 1.0).abs()).powf(0.7));
                (1.0, Vec3::new(-a.cos(), a.sin(), 0.0), long)
            } else {
                let u = (t - 0.64) / 0.36;
                let h = smooth(1.0, 0.35, u) * 0.72;
                (mix(1.0, 0.64, u), Vec3::new(-0.65 + 0.35 * u, -1.0, 0.0), h)
            };
            let [up, down, _, _] = g.cut(f);
            let way = way.normalize();
            let foot = Vec3::Y * if way.y > 0.0 { up } else { -down } * way.y.abs() * 0.85;
            let reach = if f >= 1.0 { out / 1.75 } else { high };
            let row = [0.0, 0.60, 1.0].map(|v: f32| {
                let off = foot + way * reach * h * v * if v == 1.0 { frays } else { 1.0 };
                let ink = match (v * 2.0) as usize {
                    0 => g.coat.back * 0.92,
                    1 => g.coat.back.lerp(red, 0.30),
                    _ => red.lerp(g.coat.flank, if k % 2 == 1 { 0.10 } else { 0.45 }),
                };
                self.put(Tie::Trunk(f, off, 0.0), ink, Hide::Ray, [t * 2.4, v * 0.3])
            });
            if let Some(p) = last {
                for n in 0..2 {
                    self.leaf([p[n], p[n + 1], row[n + 1]]);
                    self.leaf([p[n], row[n + 1], row[n]]);
                }
            }
            last = Some(row);
        }
        self.shines(from, 0.0, 0.5, 0.85);
    }

    /// The horns of a stag beetle: forward, out and in again, with tines on
    /// the inside, and as rough as bark.
    fn antlers(&mut self) {
        let g = self.genes;
        let [up, _, side, _] = g.cut(0.05);
        let long = g.rare.horns;
        for z in [-1.0f32, 1.0] {
            let place = move |t: f32| {
                let out = (t * 2.6).sin() * 0.42 - 0.10 * t * t;
                Vec3::new(
                    0.02 + long * (0.95 * t - 0.12 * t * t),
                    0.55 * up + long * (0.16 * t + 0.52 * t * t),
                    z * (0.62 * side + long * out),
                )
            };
            let rings: Vec<(f32, Vec2, Vec3)> = (0..=6)
                .map(|k| {
                    let t = k as f32 / 6.0;
                    // Knuckled, and no wider than it has to be.
                    let knot = if k % 2 == 1 { 1.18 } else { 0.90 };
                    let half = long * 0.115 * knot * (1.04 - t);
                    let ink = g.coat.back.lerp(Vec3::new(0.055, 0.042, 0.032), t);
                    (t, Vec2::new(half, half * 0.72), ink)
                })
                .collect();
            let on = move |t: f32, off: Vec2| {
                let ahead = (place(t + 0.02) - place(t - 0.02)).normalize();
                let a = ahead.cross(Vec3::Y).normalize_or(Vec3::Z);
                Tie::Trunk(0.05, place(t) + a * off.x + a.cross(ahead) * off.y, 0.0)
            };
            self.tube(&rings, 5, Hide::Horn, on);
            for (t, size) in [(0.34f32, 0.24f32), (0.56, 0.30), (0.78, 0.17)] {
                let foot = place(t);
                let tip = foot + Vec3::new(0.35, 0.55, -0.75 * z).normalize() * size * long;
                let on = |p: Vec3| Tie::Trunk(0.05, p, 0.0);
                let ink = (g.coat.back * 0.8, TOOTH * 0.55);
                self.cone(on, foot, tip, 0.045 * long, ink);
            }
        }
    }

    /// Two wing cases that no longer open: broad, nearly flat, thick at the
    /// rim, with a seam between them and earth caught in their ridges. Over
    /// its neck a shield of its own.
    fn shell(&mut self) {
        let g = self.genes;
        let mut dice = Dice(0x5e11);
        let (rim, soil) = (g.coat.back * 1.5, Vec3::new(0.062, 0.056, 0.032));
        const LONG: usize = 7;
        const WIDE: [f32; 5] = [0.03, 0.34, 0.66, 0.90, 1.0];
        for z in [-1.0f32, 1.0] {
            let mut last: Option<Vec<u32>> = None;
            for k in 0..=LONG {
                let t = k as f32 / LONG as f32;
                let f = 0.30 + 0.62 * t;
                let own = 1.0 + 0.09 * (dice.roll() - 0.5) * (t * 9.0).min(1.0);
                let mut row: Vec<u32> = Vec::new();
                for (n, w) in WIDE.iter().enumerate() {
                    let mut p = g.shelf(f, w * z * own);
                    // Ridge and furrow, a bump here and there.
                    p.y += if n % 2 == 1 { 0.007 } else { -0.003 };
                    p.y += 0.006 * (dice.roll() - 0.5);
                    if n == 4 {
                        p.y -= 0.010;
                    }
                    let ink = if n == 4 {
                        rim
                    } else {
                        g.coat.back.lerp(soil, 0.25 + 0.6 * dice.roll())
                    };
                    row.push(self.put(
                        Tie::Trunk(f, p, 0.4),
                        ink * (0.75 + 0.45 * dice.roll()),
                        Hide::Horn,
                        [t * 0.9, w * 0.3],
                    ));
                }
                // Its rim is thick, and folds under.
                let p = g.shelf(f, z * own);
                for (y, w, dark) in [(-0.036, 1.02, 0.55), (-0.044, 0.72, 0.30)] {
                    let p = Vec3::new(0.0, p.y + y, p.z * w);
                    let on = Tie::Trunk(f, p, 0.4);
                    row.push(self.put(on, rim * dark, Hide::Horn, [t * 0.9, 0.4]));
                }
                if let Some(l) = &last {
                    for n in 0..row.len() - 1 {
                        self.leaf([l[n], l[n + 1], row[n + 1]]);
                        self.leaf([l[n], row[n + 1], row[n]]);
                    }
                }
                last = Some(row);
            }
        }
        // The shield over its neck, with a corner drawn out on either side.
        let mut last: Option<Vec<u32>> = None;
        for (k, (f, high, wide)) in [
            (0.115f32, 0.074f32, 0.44f32),
            (0.165, 0.088, 0.66),
            (0.235, 0.092, 0.80),
            (0.315, 0.090, 0.84),
        ]
        .into_iter()
        .enumerate()
        {
            let row: Vec<u32> = [-1.0f32, -0.62, -0.22, 0.22, 0.62, 1.0]
                .into_iter()
                .map(|w| {
                    let drawn = if w.abs() > 0.9 { 0.050 } else { 0.0 };
                    let y = high - 0.050 * w * w - 0.4 * drawn;
                    let p = Vec3::new(
                        if k == 0 { drawn } else { -drawn * 0.5 },
                        y,
                        w * wide * g.rare.shell,
                    );
                    let ink = if w.abs() > 0.9 {
                        rim
                    } else {
                        g.coat.back * 1.15
                    };
                    let ink = ink * (0.75 + 0.45 * dice.roll());
                    self.put(Tie::Trunk(f, p, 0.2), ink, Hide::Horn, [f, w * 0.2])
                })
                .collect();
            if let Some(l) = &last {
                for n in 0..5 {
                    self.leaf([l[n], l[n + 1], row[n + 1]]);
                    self.leaf([l[n], row[n + 1], row[n]]);
                }
            }
            last = Some(row);
        }
    }

    /// Broken plates that stand up along its back and flanks, each over the
    /// next, and no two the same.
    fn shards(&mut self) {
        let g = self.genes;
        let mut dice = Dice(0x5a4d ^ (g.long * 911.0) as u64);
        let rows = 9;
        for row in 0..rows {
            let f = 0.12 + 0.74 * row as f32 / (rows - 1) as f32;
            let [up, down, side, _] = g.cut(f);
            let around: Vec<f32> = if g.trunk.round {
                (0..5)
                    .map(|k| (k as f32 + 0.5 * (row % 2) as f32) * TAU / 5.0)
                    .collect()
            } else {
                [0.16, 0.34, 0.5, 0.66, 0.84].map(|a| a * PI).to_vec()
            };
            for a in around {
                let size = g.rare.shards * (0.55 + 0.9 * dice.roll()) * (1.15 - 0.6 * f);
                let (s, c) = (a + 0.12 * (dice.roll() - 0.5)).sin_cos();
                let out = Vec3::new(0.0, s, c);
                let along = Vec3::new(0.0, -c, s);
                let y = s * if s > 0.0 { up } else { down };
                let root = Vec3::new(0.0, y, c * side);
                let ink = self.ink(f, s) * (0.65 + 0.4 * dice.roll());
                let on = |p: Vec3| Tie::Trunk(f, root + p * size, 1.0);
                let ahead = self.put(
                    on(Vec3::X * 0.55 - out * 0.05),
                    ink * 0.6,
                    Hide::Horn,
                    [0.0; 2],
                );
                let l = self.put(
                    on(along * 0.55 - Vec3::X * 0.2),
                    ink * 0.6,
                    Hide::Horn,
                    [0.0, 0.05],
                );
                let r = self.put(
                    on(along * -0.55 - Vec3::X * 0.2),
                    ink * 0.6,
                    Hide::Horn,
                    [0.05, 0.0],
                );
                let lean = Vec3::new(-0.95, 0.0, 0.0) + out * (0.55 + 0.5 * dice.roll());
                let tip = self.put(on(lean), ink * 1.5, Hide::Horn, [0.05; 2]);
                self.leaf([ahead, l, tip]);
                self.leaf([ahead, tip, r]);
                self.leaf([l, r, tip]);
            }
        }
    }

    /// Short chimneys along its back, each open at its end: what it is too hot
    /// for leaves it there as steam.
    fn vents(&mut self) {
        let g = self.genes;
        let mut dice = Dice(0x7e47);
        for row in 0..8 {
            let f = 0.16 + 0.60 * row as f32 / 7.0;
            let [up, _, side, _] = g.cut(f);
            for a in [0.20f32, 0.37, 0.63, 0.80] {
                let (s, c) = (a * PI + 0.16 * (dice.roll() - 0.5)).sin_cos();
                let size = g.rare.vents * (0.65 + 0.7 * dice.roll()) * (1.15 - 0.5 * f);
                let out = Vec3::new(-0.45, s, c).normalize();
                let root = Vec3::new(0.0, s * up * 0.93, c * side * 0.93);
                let (p, q) = (out.cross(Vec3::X).normalize(), Vec3::X);
                let ink = self.ink(f, s) * (0.6 + 0.4 * dice.roll());
                let burnt = Vec3::new(0.012, 0.009, 0.008);
                let mut last: Vec<u32> = Vec::new();
                // Foot, neck, lip, and down into its dark.
                for (high, half, ink) in [
                    (0.0, 0.52, ink * 0.6),
                    (0.62, 0.30, ink),
                    (1.0, 0.36, ink * 1.5),
                    (0.96, 0.20, burnt * 2.0),
                    (0.55, 0.12, burnt),
                ] {
                    let ring: Vec<u32> = (0..=5)
                        .map(|k| {
                            let (s, c) = (k as f32 / 5.0 * TAU).sin_cos();
                            let at = root + (out * high + (p * c + q * s) * half) * size;
                            let on = [k as f32 * 0.03, high * 0.1];
                            self.put(Tie::Trunk(f, at, 1.0), ink, Hide::Horn, on)
                        })
                        .collect();
                    if !last.is_empty() {
                        self.beast.join(&last, &ring);
                    }
                    last = ring;
                }
                self.pores.push(last[0]);
            }
        }
    }

    /// Tallow that ran down its flanks and set.
    fn drips(&mut self) {
        let g = self.genes;
        let mut dice = Dice(0xd219);
        for n in 0..34 {
            let z = if n % 2 == 0 { 1.0 } else { -1.0 };
            let f = 0.08 + 0.80 * (n as f32 / 33.0);
            let [_, down, side, _] = g.cut(f);
            let high = 0.35 * down * dice.roll();
            let root = Vec3::new(0.0, high, side * 1.02 * z);
            let long = g.rare.drips * (0.5 + dice.roll());
            let ink = (self.ink(f, 0.0), self.ink(f, 0.0) * 1.35);
            let on = move |p: Vec3| Tie::Trunk(f, p, 0.5);
            self.cone(
                on,
                root,
                root + Vec3::new(0.0, -long, 0.22 * long * z),
                0.013,
                ink,
            );
        }
    }

    fn sail(&mut self) {
        let g = self.genes;
        let high = g.rare.sail;
        const RAYS: usize = 12;
        let from = self.ties.len();
        let mut last: Option<[u32; 3]> = None;
        for k in 0..=RAYS {
            let t = k as f32 / RAYS as f32;
            let f = mix(0.17, 0.90, t);
            let h = high * (t * PI).sin().max(0.0).powf(0.6) * if k % 2 == 1 { 0.86 } else { 1.0 };
            let c = &g.coat;
            let inks = [c.back, c.band, c.band * 0.45];
            let row = [0.0, 0.55, 1.0].map(|v: f32| {
                self.put(
                    Tie::Sail(f, h * v),
                    inks[(v * 2.0) as usize],
                    Hide::Ray,
                    [t * 1.2, v * 0.3],
                )
            });
            if let Some(p) = last {
                for n in 0..2 {
                    self.leaf([p[n], p[n + 1], row[n + 1]]);
                    self.leaf([p[n], row[n + 1], row[n]]);
                }
            }
            last = Some(row);
        }
        self.shines(from, 0.0, 0.5, 0.8);
        // Its rays stand out of it.
        for k in (2..RAYS).step_by(2) {
            let t = k as f32 / RAYS as f32;
            let f = mix(0.17, 0.90, t);
            let h = high * (t * PI).sin().max(0.0).powf(0.6);
            // Each is hollow, and blunt where the steam comes out.
            let row = [
                (f - 0.011, h * 0.80, 0.45),
                (f + 0.011, h * 0.80, 0.45),
                (f + 0.005, h * 1.12, 0.60),
                (f + 0.021, h * 1.12, 0.60),
                (f + 0.004, h * 1.17, 0.10),
                (f + 0.024, h * 1.17, 0.10),
            ]
            .map(|(f, h, ink)| self.put(Tie::Sail(f, h), TOOTH * ink, Hide::Horn, [f, h]));
            for n in [0, 2] {
                self.leaf([row[n], row[n + 1], row[n + 3]]);
                self.leaf([row[n], row[n + 3], row[n + 2]]);
            }
            self.pores.push(row[4]);
        }
        if let Some(l) = g.glow.filter(|l| l.edges > 0.0) {
            for k in 0..=RAYS {
                self.glows[from + k * 3 + 1][0] = l.edges;
            }
        }
    }

    /// A piece of hewn stone on its back, open in front, with a lamp in it.
    /// There is nothing on it that looks like writing: every sign in the
    /// world is true.
    fn stone(&mut self) {
        let g = self.genes;
        let s = g.rare.stone;
        let f = 0.60;
        let up = g.cut(f)[0];
        let tilt = Quat::from_rotation_z(0.16) * Quat::from_rotation_x(0.07);
        let base = Vec3::Y * up * 0.75;
        let on = |p: Vec3| Tie::Trunk(f, base + tilt * p * s, 0.0);
        // Its walls in steps, from the foot up: a foot, a shaft, a lintel.
        let rows = [
            (0.0, 0.56),
            (0.12, 0.56),
            (0.14, 0.46),
            (0.80, 0.43),
            (0.82, 0.56),
            (0.98, 0.56),
            (1.04, 0.40),
        ];
        let mut last: Vec<u32> = Vec::new();
        for (y, w) in rows {
            let ring: Vec<u32> = (0..=4)
                .map(|k| {
                    let (a, b) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][k % 4];
                    // One corner is broken off.
                    let y = if k == 1 && y > 0.8 { y - 0.16 } else { y };
                    let p = Vec3::new(a * w * 0.9, y, b * w);
                    self.put(
                        on(p),
                        STONE,
                        Hide::Cracks,
                        [k as f32 * w * s * 2.0 * BUILT, y * s * BUILT],
                    )
                })
                .collect();
            if !last.is_empty() {
                self.beast.join(&last, &ring);
            }
            last = ring;
        }
        let m = self.put(on(Vec3::Y * 1.05), STONE, Hide::Cracks, [0.5, 1.2]);
        for k in 0..4 {
            self.leaf([last[k], last[k + 1], m]);
        }
        // The niche, on both sides, and what burns in it.
        for z in [-1.0f32, 1.0] {
            let from = self.ties.len();
            let q = |x: f32, y: f32| Vec3::new(x, y, z * 0.462);
            let ink = Vec3::new(0.30, 0.17, 0.05);
            let c: Vec<u32> = [
                q(-0.20, 0.24),
                q(0.20, 0.24),
                q(0.22, 0.56),
                q(0.0, 0.70),
                q(-0.22, 0.56),
            ]
            .iter()
            .map(|p| self.put(on(*p), ink, Hide::Bare, [p.x, p.y]))
            .collect();
            for k in 1..4 {
                self.leaf([c[0], c[k], c[k + 1]]);
            }
            self.shines(from, g.glow.map_or(0.0, |l| l.bulbs), 0.0, 0.0);
            self.lamps.push(from as u32 + 3);
        }
    }

    /// Hair: blades that hang from its back and sides.
    fn hair(&mut self) {
        let g = self.genes;
        let long = g.coat.fur;
        if long <= 0.0 {
            return;
        }
        let mut dice = Dice(0xfa1);
        for row in 0..13 {
            let f = 0.07 + 0.90 * row as f32 / 12.0;
            let [up, down, side, _] = g.cut(f);
            for k in 0..15 {
                let a = PI * (-0.10 + 1.20 * (k as f32 + 0.8 * dice.roll()) / 15.0);
                let (s, c) = a.sin_cos();
                let y = s * if s > 0.0 { up } else { down };
                let root = Vec3::new(0.0, y, c * side) * 0.97;
                let out = Vec3::new(0.0, s, c);
                let falls = Vec3::new(-0.62, 0.12 * s - 0.55 * (1.0 - s), c * 0.30);
                let l = long * (0.7 + 0.6 * dice.roll());
                let tip = root + (out * 0.35 + falls).normalize() * l;
                let mid = root + (out * 0.75 + falls * 0.5).normalize() * l * 0.5;
                let wide = Vec3::new(0.0, -c, s) * l * 0.16;
                let ink = self.ink(f, s);
                let ids = [
                    self.put(
                        Tie::Trunk(f, root + wide, 1.0),
                        ink * 0.5,
                        Hide::Coat,
                        [0.0, 0.0],
                    ),
                    self.put(
                        Tie::Trunk(f, root - wide, 1.0),
                        ink * 0.5,
                        Hide::Coat,
                        [0.08, 0.0],
                    ),
                    self.put(
                        Tie::Trunk(f, mid + wide * 0.8, 1.0),
                        ink,
                        Hide::Coat,
                        [0.0, 0.1],
                    ),
                    self.put(
                        Tie::Trunk(f, mid - wide * 0.8, 1.0),
                        ink,
                        Hide::Coat,
                        [0.08, 0.1],
                    ),
                    self.put(Tie::Trunk(f, tip, 1.0), ink * 1.35, Hide::Coat, [0.04, 0.2]),
                ];
                self.leaf([ids[0], ids[1], ids[3]]);
                self.leaf([ids[0], ids[3], ids[2]]);
                self.leaf([ids[2], ids[3], ids[4]]);
            }
        }
    }

    /// One of a colony. It is drawn as often as there are of them.
    fn member(&mut self) {
        let c = self.genes.coat;
        let on = Tie::Mote;
        // Ahead is x; it is two long and a little over one wide.
        let mut last: Vec<u32> = Vec::new();
        for (x, h, w, dark) in [
            (0.98f32, 0.05f32, 0.10f32, 0.5f32),
            (0.80, 0.20, 0.28, 0.9),
            (0.58, 0.22, 0.22, 0.4),
            (0.50, 0.38, 0.46, 1.0),
            (0.12, 0.46, 0.52, 1.0),
            (0.06, 0.38, 0.44, 0.35),
            (-0.02, 0.50, 0.58, 1.0),
            (-0.55, 0.46, 0.50, 0.9),
            (-1.0, 0.08, 0.10, 0.5),
        ] {
            let ring: Vec<u32> = (0..=6)
                .map(|k| {
                    let (s, co) = ((k as f32 + 0.5) / 6.0 * TAU).sin_cos();
                    // Flat below, and with a keel.
                    let s = if s < 0.0 { 0.55 * s } else { s };
                    let ink = c.belly.lerp(c.back, smooth(-0.3, 0.3, s)) * dark;
                    let p = Vec3::new(x, 0.42 + s * h, co * w);
                    self.put(on(p), ink, Hide::Bands, [k as f32 * 0.12, x * 0.4])
                })
                .collect();
            if !last.is_empty() {
                self.beast.join(&ring, &last);
            }
            last = ring;
        }
        // What gives light in one that has any: the end of its body.
        let from = self.ties.len();
        let lamp = [(-0.60f32, 0.52f32), (-0.80, 0.40), (-0.98, 0.14)];
        let mut last: Vec<u32> = Vec::new();
        for (x, r) in lamp {
            let ring: Vec<u32> = (0..=4)
                .map(|k| {
                    let a = PI * (0.18 + 0.64 * k as f32 / 4.0);
                    let p = Vec3::new(x, 0.42 + a.sin() * r, a.cos() * r * 0.9);
                    self.put(on(p), c.belly * 0.8, Hide::Horn, [k as f32 * 0.05, x])
                })
                .collect();
            for k in 0..last.len().saturating_sub(1) {
                self.leaf([last[k], last[k + 1], ring[k + 1]]);
                self.leaf([last[k], ring[k + 1], ring[k]]);
            }
            last = ring;
        }
        let light = self.genes.glow.map_or(0.0, |l| l.spots);
        self.shines(from, light, 0.0, 0.5);
        for z in [-1.0f32, 1.0] {
            for (x, ahead) in [(0.42f32, 0.42f32), (0.22, 0.02), (0.02, -0.46)] {
                let hip = Vec3::new(x, 0.32, 0.36 * z);
                let knee = Vec3::new(x + ahead * 0.55, 0.62, 0.86 * z);
                let foot = Vec3::new(x + ahead, -0.10, 1.18 * z);
                for (a, b, w) in [(hip, knee, 0.085), (knee, foot, 0.055)] {
                    let side = Vec3::X * w;
                    let ids = [a - side, a + side, b].map(|p| {
                        let ink = c.back.lerp(c.belly, 0.4) * (0.5 + 0.3 * (p.y + 0.2));
                        self.put(on(p), ink, Hide::Horn, [p.x * 0.2, p.z * 0.2])
                    });
                    self.leaf(ids);
                }
            }
            // A jaw, and a feeler.
            for (a, b, w) in [
                (
                    Vec3::new(0.88, 0.36, 0.14 * z),
                    Vec3::new(1.20, 0.30, 0.03 * z),
                    0.07,
                ),
                (
                    Vec3::new(0.84, 0.52, 0.14 * z),
                    Vec3::new(1.45, 0.86, 0.46 * z),
                    0.03,
                ),
            ] {
                let side = Vec3::new(0.3, 0.0, z).normalize() * w;
                let ids = [a - side, a + side, b]
                    .map(|p| self.put(on(p), TOOTH * 0.35, Hide::Horn, [p.x * 0.2, p.z * 0.2]));
                self.leaf(ids);
            }
        }
    }
}
