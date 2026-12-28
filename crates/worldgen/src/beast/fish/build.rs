//! The body of a fish, from its genes: few faces, painted as the beasts are.
//!
//! Every corner knows what it hangs on (`Tie`). At rest that says where it
//! is; and in motion the same says where it goes, so that there is one place
//! that knows how a fin is spread, and not two.

mod odd;

use super::swim::{Bent, MIDDLE, Motion, squeezed};
use super::{Fin, Genes, STATIONS, Slot, mix};
use crate::beast::paint::Paint;
use crate::beast::parts::Dab;
use crate::beast::{BONE, Beast, Corner, DARK, Dice, Hide, Skin, smooth};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// How long all of them are while they are painted, in metres: grain and
/// dirt are as fine on a small one, for its size, as on a large one.
const BUILT: f32 = 1.6;
const MAW: Vec3 = Vec3::new(0.060, 0.012, 0.012);
/// Squares across the widest fins.
const MOST: usize = 16;
/// Places along an arm, and arms, of which the last two are the long ones.
const JOINTS: usize = 15;
const ARMS: usize = 10;

/// What a corner hangs on. All in lengths of its body, x forward.
#[derive(Clone, Copy, Debug)]
enum Tie {
    /// On the skin, or standing off a place on it; and how much of the lower
    /// jaw's turn it has.
    On {
        root: Vec3,
        off: Vec3,
        jaw: f32,
    },
    Fin(FinTie),
    /// On the tail fin: how far across it is, how far along its ray in
    /// shares, and in lengths.
    Tail(f32, f32, f32),
    /// The tip of a spine, which way it stands and which way it lies.
    Spine {
        root: Vec3,
        up: Vec3,
        lies: Vec3,
    },
    /// On the funnel under its mantle: how far along, and off its middle.
    Funnel(f32, f32, f32),
    /// On a lobe: which, on which side, how far along and how far out.
    Lobe(usize, f32, f32, f32),
    /// On a claw: on which side, how far along, and off its middle.
    Claw(f32, f32, f32, f32),
    /// On an arm: which, how far along, and off its middle.
    Arm(usize, f32, f32, f32),
}

/// On a fin: which, on which side, how far across, how far along its ray in
/// shares, and in lengths.
#[derive(Clone, Copy, Debug)]
struct FinTie {
    slot: Slot,
    side: f32,
    u: f32,
    v: f32,
    out: f32,
}

/// A fish that can be drawn.
#[derive(Clone)]
pub struct Fish {
    pub genes: Genes,
    pub beast: Beast,
    ties: Vec<Tie>,
    /// For every corner how much light it gives, from 0 to 1, and how far
    /// along the body it is when the light runs there.
    pub glows: Vec<[f32; 2]>,
    hinge: Vec3,
    /// A corner at the end of its funnel, if it has one.
    pub spout: Option<u32>,
    /// What a lamp can hang on: where it grows, where it ends, and whether
    /// on the jaw.
    tips: Vec<(Vec3, Vec3, f32)>,
}

fn x(f: f32) -> f32 {
    MIDDLE - f
}

/// Whether it has a shield on its head and one on its shoulders.
fn plated(g: &Genes) -> bool {
    g.rare.armour > 0.25 && g.rare.arms <= 0.0 && g.rare.horns == 0.0
}

/// From where to where the bands on its body go.
fn bands(g: &Genes) -> impl Iterator<Item = (f32, f32)> + use<> {
    let many = g.coat.bands.round() as usize;
    let gap = 0.74 / (many.max(2) - 1) as f32;
    let half = 0.5 * gap.min(0.30) * g.coat.banded;
    (0..many).map(move |n| {
        let mid = 0.19 + gap * n as f32;
        (mid - half, (mid + half).min(0.985))
    })
}

/// A place on its skin: how far back, and how far round from under it, a
/// half being the back. And which way the skin looks there.
fn skin(g: &Genes, f: f32, turn: f32) -> (Vec3, Vec3) {
    let [back, belly, side] = g.trunk.at(f);
    let (s, c) = ((turn - 0.25) * TAU).sin_cos();
    let high = if s > 0.0 { back } else { belly };
    (
        Vec3::new(x(f), g.trunk.axis(f) + s * high, c * side),
        Vec3::new(0.0, s * side, c * high).normalize_or(Vec3::Y),
    )
}

/// Which way a ray of a paired fin goes: `lean` back, `open` off the body.
fn ray_of(fin: &Fin, u: f32, side: f32, m: &Motion) -> Vec3 {
    // The one on the inside of a turn is put out, and the other laid back.
    let fold = (m.fold - 0.5 * side * m.curve).clamp(0.0, 1.0);
    let laid = |lean: f32| mix(lean, 1.42 + 0.10 * lean, fold) + 0.25 * m.trail * fin.veil * u;
    let up = (fin.high - 0.25) * TAU * 0.7;
    // As a wing, it beats up and down about its root.
    let beat = up + m.flap * (m.rows - TAU * m.ripples * u).sin() * (1.0 - 0.8 * fold);
    let out = Vec3::new(0.0, beat.sin(), beat.cos() * side);
    let lean = laid(mix(fin.lean[0], fin.lean[1], u));
    let wing = out * lean.cos() - Vec3::X * lean.sin();
    if fin.stands <= 0.0 {
        return wing;
    }
    // As a paddle, it is a fan that is swung from the flank.
    let half = 0.5 * (fin.lean[1] - fin.lean[0]) * (1.0 - 0.45 * fold);
    let fan = half * (1.0 - 2.0 * u);
    let own = 1.1 * m.flap * (m.phase * 0.5 + 1.1 * side - 1.2 * u).sin();
    let open = mix(0.85, 0.15, fold) + own * (1.0 - fold);
    let paddle = Vec3::new(
        -fan.cos() * open.cos(),
        fan.sin(),
        fan.cos() * open.sin() * side,
    );
    wing.lerp(paddle, fin.stands).normalize_or(paddle)
}

/// Rays that go on beyond the skin between them.
fn frayed(u: f32, v: f32, fringe: f32, rays: f32) -> f32 {
    // Of a much torn one every second ray is a spine with hardly any skin.
    let apart = if fringe > 0.3 { 0.25 } else { 0.5 };
    let ray = (u * rays * TAU * apart).cos().abs();
    1.0 + fringe * 2.2 * v * v * (ray - 0.5)
}

/// How many squares across a fin.
fn across(fringe: f32) -> usize {
    if fringe > 0.055 { MOST } else { 8 }
}

impl Fish {
    pub fn made(genes: Genes) -> Self {
        let g = &genes;
        let hinge = Vec3::new(
            x(g.jaw.long),
            {
                let [back, belly, _] = g.trunk.at(g.jaw.long);
                let line = g.jaw.line;
                g.trunk.axis(g.jaw.long) + line * if line > 0.0 { back } else { belly }
            },
            0.0,
        );
        let mut fish = Self {
            genes,
            beast: Beast::default(),
            ties: Vec::new(),
            glows: Vec::new(),
            hinge,
            tips: Vec::new(),
            spout: None,
        };
        fish.trunk();
        fish.mouth();
        fish.eyes();
        if plated(&genes) {
            fish.plates();
        }
        fish.fins();
        fish.few_have();
        fish.odd();
        fish.spots();
        fish.lights();
        fish.glows.resize(fish.ties.len(), [0.0; 2]);
        let rest = fish.places(&Motion::REST);
        for (c, p) in fish.beast.corners.iter_mut().zip(rest) {
            c.at = p * BUILT;
        }
        fish.beast = fish.beast.trimmed();
        fish
    }

    /// Its skin, on a square of so many dots.
    pub fn painted(&self, side: usize) -> Skin {
        let scales = self.genes.coat.scales;
        self.beast.painted(Paint {
            clean: 0.0,
            mixes: false,
            side,
            plates: if scales > 0.0 {
                scales * BUILT / 1.5
            } else {
                0.050
            },
            face: 1.35,
            marks: None,
        })
    }

    /// Where all its corners are, in metres from the middle of its weight.
    pub fn bent(&self, m: &Motion) -> Vec<Vec3> {
        let mut out = self.places(m);
        for p in &mut out {
            *p *= self.genes.long;
        }
        out
    }

    /// Where the wound is of one that is not whole, in metres, and half how
    /// wide.
    pub fn stump(&self, m: &Motion) -> Option<(Vec3, f32)> {
        let g = &self.genes;
        let [back, belly, _] = g.trunk.at(m.cut);
        let mid = Vec3::new(x(m.cut), g.trunk.axis(m.cut) + 0.5 * (back - belly), 0.0);
        let at = Bent::of(g, m).bend(mid) * g.long;
        (m.part > 0).then_some((at, (0.55 * (back + belly) + 0.02) * g.long))
    }

    fn put(&mut self, tie: Tie, tint: Vec3, hide: Hide, on: [f32; 2]) -> u32 {
        self.ties.push(tie);
        self.beast.point(Corner {
            at: Vec3::ZERO,
            tint,
            hide,
            on_hide: on,
            on_marks: [0.0; 3],
        })
    }

    /// What was built with the tools of the beasts hangs on a place.
    fn hang(&mut self, from: usize, root: Vec3, jaw: f32) {
        for c in &self.beast.corners[from..] {
            self.ties.push(Tie::On {
                root,
                off: c.at / BUILT - root,
                jaw,
            });
        }
    }

    /// What colour its skin is at a place.
    fn ink(&self, f: f32, s: f32) -> Vec3 {
        let c = &self.genes.coat;
        // The dark of the back comes lower on the head and on the tail.
        let down = c.down - 0.25 * smooth(0.75, 1.0, f);
        let over = smooth(down - 0.22, down + 0.28, s);
        let under = smooth(c.up + 0.25, c.up - 0.25, s);
        let ink = c.flank.lerp(c.belly, under).lerp(c.back, over);
        if bands(&self.genes).any(|(from, to)| f > from && f < to) {
            return c.band * mix(0.8, 1.0, smooth(-1.0, 0.2, s));
        }
        let head = c.head * mix(0.75, 1.0, smooth(0.9, -0.3, s));
        ink.lerp(head, c.masked * smooth(0.27, 0.17, f))
    }

    fn hide(&self, f: f32) -> Hide {
        let g = &self.genes;
        if g.rare.shell > 0.5 && f > 0.176 {
            Hide::Horn
        } else if f < g.rare.armour {
            Hide::Cracks
        } else if g.coat.scales > 0.0 && f > 0.20 {
            Hide::Feathers
        } else {
            Hide::Wet
        }
    }

    /// The cuts of its trunk: how far back each is, how much wider than the
    /// trunk there, and how dark. Where the gills open, or an armour or a
    /// mantle ends, one edge stands over what comes after or before it.
    fn cuts(&self) -> Vec<(f32, f32, f32)> {
        let g = &self.genes;
        let mut cuts: Vec<(f32, f32, f32)> = STATIONS.map(|f| (f, 1.0, 1.0)).to_vec();
        let edge = if g.rare.arms > 0.0 {
            // The rim of a mantle looks forward.
            [(0.170, 0.96, 0.45), (0.176, 1.20, 0.9), (0.215, 1.10, 1.0)]
        } else {
            let at = if g.rare.armour > 0.0 {
                g.rare.armour
            } else {
                0.205 + 0.35 * (g.jaw.long - 0.08).clamp(0.0, 0.06)
            };
            let lip = if g.rare.armour > 0.0 { 1.07 } else { 1.035 };
            [
                (at - 0.012, lip, 0.95),
                (at, lip * 0.99, 0.40),
                (at + 0.010, 0.985, 0.62),
            ]
        };
        // Between the shield of the head and that of the trunk is a joint.
        let neck = 0.655 * g.rare.armour;
        let edge: Vec<_> = if plated(g) {
            let joint = [
                (neck - 0.010, 1.02, 0.95),
                (neck, 0.975, 0.30),
                (neck + 0.012, 1.035, 0.80),
            ];
            joint.into_iter().chain(edge).collect()
        } else {
            edge.to_vec()
        };
        cuts.retain(|c| edge.iter().all(|e| (e.0 - c.0).abs() > 0.014) || c.0 == 0.0);
        cuts.extend(edge);
        cuts.retain(|c| c.0 == 0.0 || (c.0 - g.jaw.long).abs() > 0.012);
        cuts.push((g.jaw.long, 1.0, 1.0));
        // A band has a hard edge on either side.
        for (from, to) in bands(g) {
            cuts.retain(|c| (c.0 - from).abs() > 0.008 && (c.0 - to).abs() > 0.008);
            for at in [from, to] {
                cuts.push((at - 0.0015, 1.0, 1.0));
                cuts.push((at + 0.0015, 1.0, 1.0));
            }
        }
        // One that winds like an eel needs more joints for it.
        if g.way.waves > 1.2 {
            let far = STATIONS.windows(2).filter(|w| w[0] > 0.3);
            cuts.extend(far.map(|w| (0.5 * (w[0] + w[1]), 1.0, 1.0)));
        }
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        cuts
    }

    /// Where the line of its mouth runs round it, on the right.
    fn line(&self) -> f32 {
        0.25 + self.genes.jaw.line.clamp(-0.95, 0.95).asin() / TAU
    }

    /// How much of the turn of the lower jaw a place has.
    fn jaws(&self, f: f32) -> f32 {
        smooth(self.genes.jaw.long * 1.02, self.genes.jaw.long * 0.72, f)
    }

    fn trunk(&mut self) {
        let g = self.genes;
        let cuts = self.cuts();
        let line = self.line();
        let fine = g.way.shoals < 20.0;
        let (over, under) = if fine { (9, 7) } else { (6, 4) };
        for (upper, from, to, sides) in [
            (true, line, 1.0 - line, over),
            (false, 1.0 - line, 1.0 + line, under),
        ] {
            let mut last: Vec<u32> = Vec::new();
            for &(f, wide, dark) in &cuts {
                let ring: Vec<u32> = (0..=sides)
                    .map(|n| {
                        let turn = mix(from, to, n as f32 / sides as f32);
                        let mid = Vec3::new(x(f), g.trunk.axis(f), 0.0);
                        let (at, _) = skin(&g, f, turn);
                        let mut at = mid + (at - mid) * wide;
                        // A hook: the snout comes down over the lower jaw,
                        // and that up.
                        let tip = g.jaw.hook * smooth(0.05, 0.0, f);
                        at.y -= tip * 0.045 * if upper { 1.0 } else { -0.6 };
                        if g.jaw.blade > 0.0 && !upper {
                            // The snout stands over the lower jaw.
                            at.x -= 0.016 * smooth(0.07, 0.0, f);
                        }
                        let s = ((turn - 0.25) * TAU).sin();
                        let tie = Tie::On {
                            root: at,
                            off: Vec3::ZERO,
                            jaw: if upper { 0.0 } else { self.jaws(f) },
                        };
                        let round = (turn - 0.5) * TAU * g.trunk.at(f)[2].max(0.02);
                        let mut lit = self.ink(f, s) * dark;
                        if g.eye.both > 0.5 {
                            // What lies on the ground has no colour.
                            let below = 0.85 * smooth(-0.01, 0.02, at.z);
                            lit = lit.lerp(Vec3::new(0.78, 0.76, 0.70), below);
                        }
                        self.put(tie, lit, self.hide(f), [round * BUILT, f * BUILT])
                    })
                    .collect();
                if !last.is_empty() {
                    self.beast.join(&last, &ring);
                }
                // Shut in front and behind.
                if f == 0.0 {
                    self.snout(&ring, upper);
                } else if f == 1.0 {
                    let on = |t: &Tie| match t {
                        Tie::On { root, .. } => *root,
                        _ => Vec3::ZERO,
                    };
                    let all = &self.ties[ring[0] as usize..=ring[sides] as usize];
                    let mid = all.iter().map(on).sum::<Vec3>() / (sides + 1) as f32;
                    let tie = Tie::On {
                        root: mid - Vec3::X * 0.005,
                        off: Vec3::ZERO,
                        jaw: 0.0,
                    };
                    let ink = self.ink(f, if upper { 0.6 } else { -0.6 });
                    let m = self.put(tie, ink, self.hide(f), [0.0, -0.02]);
                    for n in 0..sides {
                        let t = [ring[n], ring[n + 1], m];
                        self.beast.triangles.extend(t);
                    }
                    let t = [ring[sides], ring[0], m];
                    self.beast.triangles.extend(t);
                }
                last = ring;
            }
        }
    }

    /// How far the front of its snout stands out before its first cut: the
    /// blunter it is, the more, so that no head ends as a barrel does.
    fn bulge(&self) -> f32 {
        let g = &self.genes;
        (0.55 * g.trunk.side[0]).clamp(0.010, 0.034)
    }

    /// The front of its snout: from the first cut round to the middle of its
    /// mouth, above it or below. `across` is where on the mouth, or how far
    /// from its middle, from 0 to 1.
    fn front(&self, across: f32) -> f32 {
        self.bulge() * (1.0 - across * across)
    }

    fn snout(&mut self, ring: &[u32], upper: bool) {
        let (first, sides) = (ring[0] as usize, ring.len() - 1);
        let roots: Vec<Vec3> = self.ties[first..=first + sides]
            .iter()
            .map(|t| match t {
                Tie::On { root, .. } => *root,
                _ => Vec3::ZERO,
            })
            .collect();
        // The middle of its lip, to which all of it draws together.
        let lip = 0.5 * (roots[0] + roots[sides]);
        let inks: Vec<Vec3> = (first..=first + sides)
            .map(|k| self.beast.corners[k].tint)
            .collect();
        let on: Vec<[f32; 2]> = (first..=first + sides)
            .map(|k| self.beast.corners[k].on_hide)
            .collect();
        let jaw = if upper { 0.0 } else { 1.0 };
        let mut last: Vec<u32> = ring.to_vec();
        for across in [0.78f32, 0.45, 0.0] {
            let next: Vec<u32> = (0..=sides)
                .map(|n| {
                    let mut root = lip.lerp(roots[n], across);
                    root.x += self.front(across);
                    let tie = Tie::On {
                        root,
                        off: Vec3::ZERO,
                        jaw,
                    };
                    let far = (1.0 - across) * lip.distance(roots[n]);
                    let on = [on[n][0] * across, on[n][1] - far * BUILT];
                    self.put(tie, inks[n], self.hide(0.0), on)
                })
                .collect();
            // From front to back, as the trunk is, or it is inside out.
            self.beast.join(&next, &last);
            last = next;
        }
    }

    /// Bare bone in place of teeth, as an old skull has it. Above, on either
    /// side: a fang in front, a larger one close behind it, and a blade that
    /// bulges down behind that. Below: one fang that stands up, a deep notch,
    /// and an edge that rises again. Behind them the jaws are bare of it.
    /// What is below goes up behind what is above, and each grinds the other.
    fn blades(&mut self) {
        let g = self.genes;
        // How high it is, from the middle of the front to the corner; and
        // how thick, against the thickest.
        const ABOVE: [(f32, f32, f32); 12] = [
            (0.045, 0.16, 0.5),
            (0.075, 0.46, 0.9),
            (0.115, 0.94, 1.0),
            (0.165, 0.42, 0.7),
            (0.195, 0.50, 1.0),
            (0.245, 1.18, 1.1),
            (0.310, 0.62, 0.8),
            (0.360, 0.44, 0.7),
            (0.440, 0.62, 0.7),
            (0.530, 0.56, 0.6),
            (0.610, 0.30, 0.5),
            (0.680, 0.02, 0.4),
        ];
        const BELOW: [(f32, f32, f32); 12] = [
            (0.040, 0.14, 0.5),
            (0.065, 0.42, 0.9),
            (0.110, 1.06, 1.0),
            (0.175, 0.48, 0.9),
            (0.225, 0.14, 0.7),
            (0.300, 0.10, 0.6),
            (0.345, 0.40, 0.7),
            (0.400, 0.34, 0.6),
            (0.450, 0.50, 0.6),
            (0.530, 0.40, 0.6),
            (0.620, 0.20, 0.5),
            (0.700, 0.02, 0.4),
        ];
        // The bone of the skull itself, and worn pale where it is sharp.
        let bone = self.ink(0.05, 0.5).lerp(BONE, 0.55) * Vec3::new(1.05, 0.98, 0.86);
        for (jaw, line, up) in [(0.0f32, ABOVE, -1.0f32), (1.0, BELOW, 1.0)] {
            for side in [-1.0f32, 1.0] {
                let mut last: Vec<u32> = Vec::new();
                for (s, h, wide) in line {
                    let (at, out) = self.rim(0.5 * (1.0 + side * s));
                    let own = jaw * self.jaws(MIDDLE - at.x);
                    let high = h * g.jaw.blade;
                    let thick = 0.27 * g.jaw.blade * wide;
                    let set = mix(-0.10, -1.35, jaw) * thick;
                    // Fangs are bowed, and point a little back.
                    let back = Vec3::X * high * mix(0.16, 0.30, jaw);
                    // Those above stand under the snout and not before it.
                    let inside = Vec3::X * out.x * mix(0.010, 0.030, jaw);
                    let root = 0.30 * g.jaw.blade;
                    let y = Vec3::Y * up;
                    let ring = [
                        (out * (set - 0.4 * thick) - y * root, 0.35),
                        (out * (set + 0.5 * thick) - y * 0.1 * root, 0.50),
                        (out * (set + 0.62 * thick) + y * high * 0.45, 0.82),
                        (out * (set + 0.1 * thick) + y * high - back, 1.30),
                        (out * (set - 0.5 * thick) + y * high * 0.35, 0.55),
                        (out * (set - 0.6 * thick) - y * root, 0.30),
                    ];
                    let ring: Vec<u32> = ring
                        .iter()
                        .enumerate()
                        .map(|(n, (off, lit))| {
                            let tie = Tie::On {
                                root: at,
                                off: *off - inside,
                                jaw: own,
                            };
                            let on = [n as f32 * 0.03, s * 0.6];
                            self.put(tie, bone * *lit, Hide::Bare, on)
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

    /// A plate that lies on its armour: from cut to cut, how far down and how
    /// far up it goes, and how far it stands off.
    fn plate(&mut self, cuts: &[(f32, f32, f32)], off: f32) {
        let g = self.genes;
        for side in [1.0f32, -1.0] {
            let mut last: Vec<u32> = Vec::new();
            for (k, (f, low, high)) in cuts.iter().enumerate() {
                let ends = k == 0 || k + 1 == cuts.len();
                let ring: Vec<u32> = (0..=4)
                    .map(|n| {
                        let turn = mix(*low, *high, n as f32 / 4.0);
                        let (mut at, mut out) = skin(&g, *f, turn);
                        (at.z, out.z) = (at.z * side, out.z * side);
                        let rim = ends || n == 0 || n == 4;
                        let tie = Tie::On {
                            root: at,
                            off: out * if rim { -0.004 } else { off },
                            jaw: 0.0,
                        };
                        let s = ((turn - 0.25) * TAU).sin();
                        let ink = self.ink(*f, s) * if rim { 0.22 } else { 1.18 };
                        let on = [turn * 0.8 * BUILT, f * BUILT];
                        self.put(tie, ink, Hide::Cracks, on)
                    })
                    .collect();
                if !last.is_empty() {
                    self.beast.join(&last, &ring);
                }
                last = ring;
            }
        }
    }

    /// The plates of an armour: one on each cheek, below and behind the eye,
    /// and one on the shoulder.
    fn plates(&mut self) {
        let end = self.genes.rare.armour;
        let at = |share: f32| share * end;
        self.plate(
            &[
                (at(0.31), 0.270, 0.300),
                (at(0.35), 0.262, 0.345),
                (at(0.44), 0.210, 0.385),
                (at(0.54), 0.165, 0.400),
                (at(0.60), 0.160, 0.385),
                (at(0.63), 0.185, 0.360),
            ],
            0.020,
        );
        self.plate(
            &[
                (at(0.70), 0.300, 0.440),
                (at(0.74), 0.285, 0.470),
                (at(0.84), 0.300, 0.480),
                (at(0.93), 0.330, 0.480),
                (at(0.96), 0.360, 0.460),
            ],
            0.014,
        );
    }

    /// A place on the rim of its upper or lower jaw, `t` running from one
    /// corner of the mouth round the front to the other; and which way out.
    fn rim(&self, t: f32) -> (Vec3, Vec3) {
        let g = &self.genes;
        let side = if t < 0.5 { 1.0 } else { -1.0 };
        let near = 1.0 - (2.0 * t - 1.0).abs();
        // The sides of the mouth, and then across the front of it.
        let along = (near / 0.72).min(1.0);
        let f = g.jaw.long * (1.0 - along);
        let (mut at, _) = skin(g, f, self.line());
        at.z *= side;
        let over = ((near - 0.72) / 0.28).max(0.0);
        at.z *= 1.0 - over;
        // It follows the front of the snout.
        at.x += if over > 0.0 {
            self.front(1.0 - over)
        } else {
            0.0
        };
        let out = Vec3::new(0.2 + over, 0.0, side * (1.0 - over)).normalize();
        (at, out)
    }

    fn mouth(&mut self) {
        let g = self.genes;
        if g.rare.arms > 0.0 {
            return;
        }
        let rows = 5;
        // What is seen when it opens: a roof, and a floor.
        for (upper, deep) in [(true, 0.55), (false, -0.60)] {
            // From behind its lips on.
            let (lip, _) = skin(&g, 0.0, self.line());
            let mut last: Vec<u32> = [1.0f32, 0.45, -0.45, -1.0]
                .iter()
                .map(|z| {
                    let out = self.front(z.abs()) - 0.004;
                    let tie = Tie::On {
                        root: Vec3::new(lip.x + out, lip.y, lip.z * z * 0.97),
                        off: Vec3::ZERO,
                        jaw: if upper { 0.0 } else { 1.0 },
                    };
                    self.put(tie, MAW * 1.6, Hide::Bare, [lip.z * z * BUILT, 0.0])
                })
                .collect();
            for k in 0..=rows {
                let f = g.jaw.long * (0.02 + 1.03 * k as f32 / rows as f32);
                let ring: Vec<u32> = [1.0f32, 0.45, -0.45, -1.0]
                    .iter()
                    .map(|z| {
                        let (rim, _) = skin(&g, f, self.line());
                        let [back, belly, _] = g.trunk.at(f);
                        // Roof and floor come together where the throat is.
                        let shuts = 1.0 - (k as f32 / rows as f32).powi(3);
                        // And they are flat where the snout is low.
                        let shuts = shuts * smooth(-0.1, 1.6, k as f32);
                        let arch = (1.0 - z * z) * deep * shuts * if upper { back } else { belly };
                        let at = Vec3::new(rim.x - 0.012, rim.y + arch, rim.z * z * 0.97);
                        let tie = Tie::On {
                            root: at,
                            off: Vec3::ZERO,
                            jaw: if upper { 0.0 } else { self.jaws(f) },
                        };
                        let ink = MAW * mix(1.5, 0.12, k as f32 / rows as f32);
                        self.put(tie, ink, Hide::Bare, [at.z * BUILT, f * BUILT])
                    })
                    .collect();
                if !last.is_empty() {
                    self.beast.join(&last, &ring);
                }
                last = ring;
            }
        }
        // Lips.
        if g.jaw.lips > 0.0 {
            let ink = self
                .ink(0.05, -0.1)
                .lerp(Vec3::new(0.10, 0.045, 0.035), 0.35);
            for (jaw, low) in [(0.0, 0.35), (1.0, -0.65)] {
                let mut last: Vec<u32> = Vec::new();
                for k in 0..=10 {
                    let (at, out) = self.rim(k as f32 / 10.0);
                    let thick = g.jaw.lips * mix(0.45, 1.0, (k as f32 / 10.0 * TAU * 0.5).sin());
                    let own = jaw * self.jaws(MIDDLE - at.x);
                    let ring: Vec<u32> = [(0.0, 0.9), (0.9, 0.2), (0.0, -0.9), (-0.7, 0.0)]
                        .iter()
                        .chain([&(0.0, 0.9)])
                        .enumerate()
                        .map(|(n, (o, u))| {
                            let off = (out * o + Vec3::Y * (u + low)) * thick;
                            let tie = Tie::On {
                                root: at,
                                off,
                                jaw: own,
                            };
                            let on = [n as f32 * thick * BUILT, k as f32 * 0.02];
                            self.put(tie, ink * (1.0 + 0.15 * u), Hide::Wet, on)
                        })
                        .collect();
                    if !last.is_empty() {
                        self.beast.join(&last, &ring);
                    }
                    last = ring;
                }
            }
        }
        if g.jaw.blade > 0.0 {
            self.blades();
            return;
        }
        let many = g.jaw.many.round() as usize;
        if many == 0 || g.jaw.teeth <= 0.0 {
            return;
        }
        for (jaw, down) in [(0.0f32, -1.0f32), (1.0, 1.0)] {
            for side in [0, 1] {
                for n in 0..many {
                    // From the front to the corner of the mouth.
                    let t = 0.47 - 0.42 * (n as f32 + 0.25 * jaw) / many as f32;
                    let t = if side == 0 { t } else { 1.0 - t };
                    let (at, out) = self.rim(t);
                    let front = 1.0 - n as f32 / many as f32;
                    let long = g.jaw.teeth * (0.45 + 0.55 * front + g.jaw.front * front.powi(5));
                    // As wide as there is room for, or as is fit to be a tooth.
                    let room = 0.45 * (g.jaw.long * 2.4 / many as f32);
                    let blade = if g.rare.armour > 0.0 { 0.44 } else { 0.30 };
                    let half = (long * blade).max(0.0012).min(room);
                    let along = Vec3::new(-out.z, 0.0, out.x);
                    let own = jaw * self.jaws(MIDDLE - at.x);
                    // Those below go up behind those above.
                    let foot = at - out * (0.35 * g.jaw.lips + half * 1.3);
                    let mut tooth = |off: Vec3, tint: Vec3| {
                        let tie = Tie::On {
                            root: at,
                            off: foot - at + off,
                            jaw: own,
                        };
                        self.put(tie, tint, Hide::Bare, [0.0; 2])
                    };
                    let up = Vec3::Y * down;
                    let a = tooth(along * half - up * half, BONE * 0.55);
                    let b = tooth(-along * half - up * half, BONE * 0.55);
                    let c = tooth(out * half * 1.2 - up * half, BONE * 0.75);
                    let tip = up * long - Vec3::X * long * 0.22 - out * long * 0.08;
                    let d = tooth(tip, BONE * 1.30);
                    self.beast.triangles.extend([a, b, d, b, c, d, c, a, d]);
                }
            }
        }
    }

    fn eyes(&mut self) {
        let g = self.genes;
        for side in [1.0f32, -1.0] {
            let (mut at, mut out) = skin(&g, g.eye.at, g.eye.high);
            (at.z, out.z) = (at.z * side, out.z * side);
            if g.rare.hammer > 0.05 {
                (at, out) = odd::hammer_eye(&g);
                (at.z, out.z) = (at.z * side, out.z * side);
            } else if g.eye.both > 0.5 {
                // One of them has wandered over the brow to the other.
                let turn = if side > 0.0 { 0.335 } else { 0.215 };
                (at, out) = skin(&g, g.eye.at + 0.012 * side, turn);
                (at.z, out.z) = (-at.z, -out.z);
            }
            let out = (out + Vec3::X * 0.18).normalize();
            if g.eye.stalk > 0.0 {
                let ink = (self.ink(g.eye.at, 0.5) * 0.7, self.ink(g.eye.at, 0.2));
                self.thread(at, out, g.eye.stalk, 0.55 * g.eye.half, 0.0, ink);
                at += out * g.eye.stalk;
            }
            let from = self.beast.corners.len();
            let ring = self.ink(g.eye.at, 0.4) * 0.8;
            let sunk = at - out * g.eye.half * 0.05;
            self.beast
                .bead((sunk * BUILT, out), g.eye.half * BUILT, g.eye.iris, ring);
            self.hang(from, at, 0.0);
        }
    }

    fn fins(&mut self) {
        let g = self.genes;
        for slot in Slot::ALL {
            let Some(fin) = g.fins[slot as usize] else {
                continue;
            };
            let sides: &[f32] = if slot.paired() { &[1.0, -1.0] } else { &[0.0] };
            for side in sides {
                let side = *side;
                let tie = |u: f32, v: f32| {
                    let out = out_on(fin.ray(u), u, v, fin.fringe);
                    Tie::Fin(FinTie {
                        slot,
                        side,
                        u,
                        v,
                        out,
                    })
                };
                let size = (fin.long, 0.5 * (fin.long + fin.to - fin.from));
                self.sheet(tie, size, (fin.fringe, fin.root, fin.tip));
            }
        }
        if g.tail.long > 0.0 {
            let t = g.tail;
            let tie = |u: f32, v: f32| Tie::Tail(u, v, out_on(t.ray(u), u, v, t.fringe));
            self.sheet(tie, (t.long, t.long * t.spread), (t.fringe, t.root, t.tip));
        }
    }

    /// The skin of a fin: its rays are dark, and what is between them pale.
    fn sheet(
        &mut self,
        tie: impl Fn(f32, f32) -> Tie,
        (long, wide): (f32, f32),
        (fringe, root, tip): (f32, Vec3, Vec3),
    ) {
        let rays = across(fringe);
        let rows = if long > 0.25 { 4 } else { 3 };
        let mut last: Vec<u32> = Vec::new();
        for j in 0..=rows {
            let v = j as f32 / rows as f32;
            let ring: Vec<u32> = (0..=rays)
                .map(|i| {
                    let u = i as f32 / rays as f32;
                    let ray = if i % 2 == 0 { 0.72 } else { 1.12 };
                    let ink = root.lerp(tip, smooth(0.12, 0.95, v)) * ray;
                    let on = [u * wide * BUILT, v * long * BUILT];
                    let k = self.put(tie(u, v), ink, Hide::Ray, on);
                    // The light is in the rays, and runs out along them.
                    let ray = if i % 2 == 0 { 1.0 } else { 0.12 };
                    self.lit(k, self.veins() * ray * smooth(-0.2, 0.9, v), 0.6 + 0.6 * v);
                    k
                })
                .collect();
            if !last.is_empty() {
                self.beast.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// A thin thing that stands off a place on it.
    fn thread(
        &mut self,
        root: Vec3,
        way: Vec3,
        long: f32,
        half: f32,
        jaw: f32,
        ink: (Vec3, Vec3),
    ) -> Vec3 {
        let from = self.beast.corners.len();
        let mut at = root;
        let mut to = way;
        let mut places = Vec::new();
        for k in 0..=4 {
            let t = k as f32 / 4.0;
            places.push((at * BUILT, half * BUILT * (1.0 - 0.8 * t)));
            at += to * long / 4.0;
            to = (to - Vec3::X * 0.16).normalize();
        }
        let crunched = std::mem::replace(&mut self.beast.crunched, false);
        self.beast.tube(&places, 4, Hide::Wet, ink);
        self.beast.crunched = crunched;
        self.hang(from, root, jaw);
        places[4].0 / BUILT
    }

    /// What few have.
    fn few_have(&mut self) {
        let g = self.genes;
        let rare = g.rare;
        if rare.barbel > 0.0 {
            let (at, _) = skin(&g, 0.035, 0.0);
            let ink = (self.ink(0.05, -0.6), g.coat.belly);
            let way = Vec3::new(-0.35, -1.0, 0.0).normalize();
            let tip = self.thread(at, way, rare.barbel, 0.0050, 1.0, ink);
            self.tips.push((at, tip, 1.0));
        }
        if rare.lure > 0.0 {
            // Three rods on the head; from the foremost hangs the bait.
            for (n, (f, long)) in [(0.055, 1.0f32), (0.115, 0.95), (0.23, 0.80)]
                .iter()
                .enumerate()
            {
                let (at, _) = skin(&g, *f, 0.5);
                let way = Vec3::new([0.55, 0.0, -0.5][n], 1.0, 0.0).normalize();
                let ink = (self.ink(*f, 0.8), g.coat.belly * 0.7);
                let tip = self.thread(at, way, rare.lure * long, 0.0055, 0.0, ink);
                if n == 0 {
                    self.tips.push((at, tip, 0.0));
                }
                let tip = tip * BUILT;
                for k in 0..if n == 0 { 5 } else { 2 } {
                    let a = k as f32 * 1.26;
                    let way = Vec3::new(a.cos(), 0.5, a.sin()).normalize();
                    let from = self.beast.corners.len();
                    let pale = g.coat.belly.lerp(g.coat.head, 0.3);
                    let long = rare.lure * if n == 0 { 0.16 } else { 0.08 } * BUILT;
                    let ink = (pale * 0.7, pale * 1.2);
                    self.beast
                        .quill(tip, way, long, long * 0.22, Hide::Bare, ink);
                    self.hang(from, at, 0.0);
                }
            }
        }
        if rare.tags > 0.0 {
            let mut dice = Dice(0x7a95);
            // Round the chin, and along the flanks to the tail.
            for n in 0..34 {
                let side = if n % 2 == 0 { 1.0 } else { -1.0 };
                let t = (n / 2) as f32 / 16.0;
                let f = 0.012 + 0.86 * t;
                let (mut at, mut out) = skin(&g, f, self.line() - 0.045);
                (at.z, out.z) = (at.z * side, out.z * side);
                let jaw = self.jaws(f);
                let way = (out - Vec3::X * 0.35 - Vec3::Y * 0.4).normalize();
                let long = rare.tags * (0.7 + 0.8 * dice.roll()) * BUILT;
                let ink = (self.ink(f, -0.1), g.coat.belly * 1.15);
                let from = self.beast.corners.len();
                self.beast
                    .quill(at * BUILT, way, long, long * 0.26, Hide::Bare, ink);
                self.hang(from, at, jaw);
            }
            // And short ones on its brow.
            for _ in 0..14 {
                let (f, turn) = (0.03 + 0.4 * dice.roll(), 0.36 + 0.28 * dice.roll());
                let (at, out) = skin(&g, f, turn);
                let long = rare.tags * (0.4 + 0.5 * dice.roll()) * BUILT;
                let ink = (self.ink(f, 0.5), g.coat.belly * 0.8);
                let from = self.beast.corners.len();
                let way = (out - Vec3::X * 0.4).normalize();
                self.beast
                    .quill(at * BUILT, way, long, long * 0.22, Hide::Bare, ink);
                self.hang(from, at, 0.0);
            }
        }
        if rare.spines > 0.0 {
            self.spines();
        }
        if rare.frills > 0.0 {
            self.frills();
        }
        if rare.arms > 0.0 {
            for arm in 0..ARMS {
                self.arm(arm);
            }
            if g.way.jets > 0.2 {
                self.funnel();
            }
        }
    }

    fn spines(&mut self) {
        let g = self.genes;
        let mut dice = Dice(0x51_1e5);
        let ink = (Vec3::new(0.085, 0.070, 0.035), Vec3::new(0.36, 0.33, 0.24));
        for row in 0..11 {
            let many = 13;
            for n in 0..many {
                let f = 0.17 + 0.62 * (row as f32 + 0.5 * dice.roll()) / 11.0;
                let turn = (n as f32 + 0.5 * (row % 2) as f32 + 0.3 * dice.roll()) / many as f32;
                let (at, out) = skin(&g, f, turn);
                // Not through an eye.
                let off = (f - g.eye.at).hypot((turn - 0.5).abs() - (0.5 - g.eye.high));
                if off < g.eye.half * 1.9 {
                    continue;
                }
                let half = 0.0052;
                let along = Vec3::X;
                let aside = out.cross(along);
                // A dark blot where it comes out.
                self.beast.dabs.push(Dab {
                    at: at * BUILT,
                    half: 0.011 * BUILT,
                    ink: g.coat.spots,
                });
                let foot = [along * 1.6, aside - along * 0.6, -aside - along * 0.6].map(|d| {
                    let off = d * half - out * half * 0.5;
                    let tie = Tie::On {
                        root: at,
                        off,
                        jaw: 0.0,
                    };
                    self.put(tie, ink.0, Hide::Bare, [0.0; 2])
                });
                let long = rare_long(g.rare.spines, f);
                let tie = Tie::Spine {
                    root: at,
                    up: out * long,
                    lies: (out * 0.16 - along).normalize() * long * 0.75,
                };
                let tip = self.put(tie, ink.1, Hide::Bare, [0.0; 2]);
                self.lit(tip, self.veins(), f);
                for k in 0..3 {
                    self.beast
                        .triangles
                        .extend([foot[k], foot[(k + 1) % 3], tip]);
                }
            }
        }
    }

    /// Six collars about its throat, each with a red and ragged hem.
    fn frills(&mut self) {
        let g = self.genes;
        let red = Vec3::new(0.110, 0.024, 0.022);
        for n in 0..6 {
            let f = 0.118 + 0.013 * n as f32;
            let mut last: Vec<u32> = Vec::new();
            for k in 0..=2 {
                let v = k as f32 / 2.0;
                let ring: Vec<u32> = (0..=14)
                    .map(|i| {
                        // Round the belly from flank to flank.
                        let u = i as f32 / 14.0;
                        let turn = -0.36 + 0.72 * u;
                        let (at, out) = skin(&g, f, turn);
                        let hem = if i % 2 == 0 { 1.0 } else { 0.72 };
                        let long = g.rare.frills
                            * (1.0 - 0.09 * n as f32)
                            * (u * TAU * 0.5).sin().max(0.0).sqrt();
                        let off = (out * 0.50 - Vec3::X) * long * v * mix(1.0, hem, v);
                        let ink = self.ink(f, -0.2).lerp(red, smooth(0.4, 1.0, v));
                        let tie = Tie::On {
                            root: at,
                            off: off + out * 0.002,
                            jaw: 0.0,
                        };
                        let k = self.put(tie, ink, Hide::Wet, [u * 0.3, v * long * BUILT]);
                        self.lit(k, self.veins() * v * v, f);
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

    /// One arm: a tube of six faces, pale and set with suckers inside.
    fn arm(&mut self, arm: usize) {
        let g = self.genes;
        let long = arm >= 8;
        let sides = 6;
        let mut last: Vec<u32> = Vec::new();
        let (back, pale) = (g.coat.back.lerp(g.coat.flank, 0.5), g.coat.belly * 1.25);
        let whole = arm_long(&g, arm);
        for k in 0..=JOINTS {
            let t = k as f32 / JOINTS as f32;
            let half = arm_half(&g, arm, t);
            let ring: Vec<u32> = (0..=sides)
                .map(|n| {
                    let a = n as f32 / sides as f32 * TAU;
                    let (s, c) = a.sin_cos();
                    // Inside is where s is -1.
                    let ink = back.lerp(pale, smooth(0.1, -0.8, s));
                    let tie = Tie::Arm(arm, t, c * half, s * half);
                    self.put(tie, ink, Hide::Wet, [a * half * BUILT, t * whole * BUILT])
                })
                .collect();
            if !last.is_empty() {
                self.beast.join(&last, &ring);
            }
            last = ring;
        }
        // Suckers, in two rows: all along an arm, and on the club of a
        // tentacle.
        let many = if long { 9 } else { 11 };
        for n in 0..many {
            let u = (n as f32 + 0.5) / many as f32;
            let t = if long {
                0.80 + 0.19 * u
            } else {
                0.05 + 0.88 * u
            };
            let half = arm_half(&g, arm, t);
            for row in [-0.42f32, 0.42] {
                let size = half * 0.42;
                let ink = Vec3::new(0.27, 0.215, 0.18);
                let (mid, down) = (row * half, -half * 0.93);
                let on = whole * size.recip();
                let rim = [(1.0f32, 0.0f32), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)].map(|(a, b)| {
                    let tie = Tie::Arm(arm, t + a / on, mid + b * size, down - size * 0.45);
                    self.put(tie, ink, Hide::Bare, [0.0; 2])
                });
                let tie = Tie::Arm(arm, t, mid, down + size * 0.1);
                let hole = self.put(tie, MAW * 0.8, Hide::Bare, [0.0; 2]);
                for k in 0..4 {
                    self.beast
                        .triangles
                        .extend([rim[k], rim[(k + 1) % 4], hole]);
                }
            }
        }
    }

    /// The spout it swims by: a short hose, wide where it grows and dark
    /// inside.
    fn funnel(&mut self) {
        let g = self.genes;
        let ink = g.coat.flank.lerp(g.coat.belly, 0.6);
        let mut last: Vec<u32> = Vec::new();
        for (t, half, dark) in [
            (0.0, 0.040, 0.7),
            (0.45, 0.034, 0.9),
            (1.0, 0.024, 1.1),
            (0.96, 0.018, 0.25),
            (0.5, 0.004, 0.05),
        ] {
            let ring: Vec<u32> = (0..=7)
                .map(|n| {
                    let (s, c) = (n as f32 / 7.0 * TAU).sin_cos();
                    let tie = Tie::Funnel(t, s * half, c * half);
                    self.put(tie, ink * dark, Hide::Wet, [n as f32 * 0.03, t * 0.2])
                })
                .collect();
            if t == 1.0 {
                self.spout = Some(ring[0]);
            }
            if !last.is_empty() {
                self.beast.join(&last, &ring);
            }
            last = ring;
        }
    }

    fn lit(&mut self, corner: u32, much: f32, at: f32) {
        if much > 0.0 {
            self.glows.resize(corner as usize + 1, [0.0; 2]);
            self.glows[corner as usize] = [much, at];
        }
    }

    fn veins(&self) -> f32 {
        self.genes.glow.map_or(0.0, |g| g.veins)
    }

    /// A small lantern on the skin: a pale stud, all of it alight.
    fn stud(&mut self, f: f32, turn: f32, half: f32, much: f32) {
        let g = self.genes;
        let (at, out) = skin(&g, f, turn);
        let aside = out.cross(Vec3::X).normalize_or(Vec3::Z);
        let pale = g.coat.belly.lerp(Vec3::splat(0.25), 0.5);
        let jaw = if turn.rem_euclid(1.0) < self.line() || turn > 1.0 - self.line() {
            self.jaws(f)
        } else {
            0.0
        };
        let mut put = |off: Vec3, much: f32| {
            let tie = Tie::On { root: at, off, jaw };
            let k = self.put(tie, pale, Hide::Bare, [0.0; 2]);
            self.lit(k, much, f);
            k
        };
        let foot = -out * half * 0.3;
        let rim = [Vec3::X * 1.3, aside, -Vec3::X * 1.3, -aside];
        let rim = rim.map(|d| put(d * half + foot, much * 0.35));
        let top = put(out * half * 0.55, much);
        for k in 0..4 {
            self.beast.triangles.extend([rim[k], rim[(k + 1) % 4], top]);
        }
    }

    /// A lamp: a bulb of eight faces that hangs on something.
    fn bulb(&mut self, half: f32, at: f32, tie: impl Fn(Vec3) -> Tie) {
        let pale = Vec3::new(0.33, 0.33, 0.30);
        let ways = [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, Vec3::Y, -Vec3::Y];
        let k = ways.map(|d| {
            let k = self.put(tie(d * half), pale, Hide::Bare, [0.0; 2]);
            self.lit(k, 1.0, at);
            k
        });
        for n in 0..4 {
            let m = (n + 1) % 4;
            self.beast
                .triangles
                .extend([k[n], k[m], k[4], k[m], k[n], k[5]]);
        }
    }

    /// What of it gives light and is not fin, frill or spine.
    fn lights(&mut self) {
        let g = self.genes;
        let Some(glow) = g.glow else {
            return;
        };
        let mut dice = Dice(0x11_67);
        let rows = glow.rows.round() as usize;
        for n in 0..rows {
            let f = 0.10 + 0.86 * (n as f32 + 0.5) / rows as f32;
            let half = (0.30 / rows as f32).clamp(0.004, 0.0085);
            for (turn, much) in [(0.075, 1.0), (0.155, 0.8)] {
                // The upper row is a shorter one.
                if turn > 0.1 && !(0.2..0.75).contains(&f) {
                    continue;
                }
                self.stud(f, turn, half, much);
                self.stud(f, 1.0 - turn, half, much);
            }
        }
        for n in 0..glow.strewn.round() as usize {
            let f = 0.06 + 0.88 * dice.roll();
            let turn = 0.10 + 0.40 * dice.roll();
            let turn = if n % 2 == 0 { turn } else { 1.0 - turn };
            let half = 0.0028 + 0.0040 * dice.roll().powi(2);
            self.stud(f, turn, half, 0.5 + 0.5 * dice.roll());
        }
        if glow.band > 0.0 {
            for side in [1.0f32, -1.0] {
                let mut last: Vec<u32> = Vec::new();
                for k in 0..=16 {
                    let f = 0.20 + 0.78 * k as f32 / 16.0;
                    let wide = 0.010 * (k as f32 / 16.0 * PI).sin().max(0.0).sqrt() + 0.001;
                    let ring: Vec<u32> = [-1.0f32, 0.0, 1.0]
                        .iter()
                        .map(|w| {
                            let turn = 0.272 + 0.012 * (f * 9.0).sin();
                            let (mut at, mut out) = skin(&g, f, turn);
                            (at.z, out.z) = (at.z * side, out.z * side);
                            let off = Vec3::Y * w * wide + out * 0.004;
                            let tie = Tie::On {
                                root: at,
                                off,
                                jaw: 0.0,
                            };
                            let pale = self.ink(f, 0.1).lerp(Vec3::splat(0.25), 0.12);
                            let k = self.put(tie, pale, Hide::Bare, [0.0; 2]);
                            self.lit(k, glow.band * (1.0 - 0.7 * w.abs()), f);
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
        if glow.lamp <= 0.0 {
            return;
        }
        let half = glow.lamp;
        let mut hung = false;
        for (root, tip, jaw) in self.tips.clone() {
            hung = true;
            self.bulb(half, 0.0, |d| Tie::On {
                root,
                off: tip - root + d,
                jaw,
            });
        }
        if g.rare.arms > 0.0 {
            hung = true;
            let long = [g.rare.arms, g.rare.arms * 1.75];
            for arm in 0..ARMS {
                let own = half * if arm >= 8 { 1.0 } else { 0.6 };
                let per = long[usize::from(arm >= 8)];
                self.bulb(own, 0.3, |d| Tie::Arm(arm, 0.985 + d.x / per, d.z, d.y));
            }
        }
        if !hung {
            for side in [1.0f32, -1.0] {
                let (mut at, mut out) = skin(&g, g.eye.at + 1.2 * g.eye.half, g.eye.high - 0.10);
                (at.z, out.z) = (at.z * side, out.z * side);
                self.bulb(half, 0.1, |d| Tie::On {
                    root: at,
                    off: Vec3::new(d.x * 1.8, d.y * 0.8, d.z * 0.7) + out * half * 0.1,
                    jaw: 0.0,
                });
            }
        }
    }

    /// Spots in its skin: strewn, or, if they are few, in a row.
    fn spots(&mut self) {
        let g = self.genes;
        let c = &g.coat;
        let mut dice = Dice(0x5907);
        let many = c.strewn.round() as usize;
        let rowed = many < 20;
        for n in 0..many {
            let (f, s) = if rowed {
                (0.24 + 0.68 * (n / 2) as f32 / (many as f32 / 2.0), c.reach)
            } else {
                (
                    0.03 + 0.95 * dice.roll(),
                    mix(c.reach, 1.0, dice.roll().sqrt()),
                )
            };
            let turn = 0.25 + s.clamp(-1.0, 1.0).asin() / TAU;
            let turn = if n % 2 == 0 { turn } else { 1.0 - turn };
            let size = c.spot * if rowed { 1.0 } else { 0.6 + 0.8 * dice.roll() };
            let (at, _) = skin(&g, f, turn);
            if g.eye.both > 0.5 && at.z > 0.0 {
                continue;
            }
            if c.rings > 0.0 {
                self.beast.dabs.push(Dab {
                    at: at * BUILT,
                    half: size * BUILT * 1.6,
                    ink: self.ink(f, s).lerp(c.ring, c.rings),
                });
            }
            self.beast.dabs.push(Dab {
                at: at * BUILT,
                half: size * BUILT,
                ink: c.spots,
            });
        }
        if g.rare.shell > 0.5 {
            self.shell_marks();
        }
        // A false eye: a pale ring, and a dark pupil in it.
        if g.rare.decoy > 0.0 {
            for turn in [0.29f32, 0.71] {
                let at = skin(&g, 0.855, turn).0 * BUILT;
                let ring = Vec3::new(0.30, 0.26, 0.12);
                for (half, ink) in [(0.046, DARK), (0.039, ring), (0.023, DARK * 0.4)] {
                    let under = self.ink(0.88, 0.2);
                    self.beast.dabs.push(Dab {
                        at,
                        half: half * BUILT,
                        ink: under.lerp(ink, g.rare.decoy),
                    });
                }
            }
        }
        // Those who have many have them on their fins too.
        if many > 60 && g.rare.arms <= 0.0 {
            let rest = Motion::REST;
            for n in 0..many / 4 {
                let (u, v) = (dice.roll(), 0.15 + 0.8 * dice.roll());
                let slot = Slot::ALL[n % 7];
                let at = if n % 3 == 0 && g.tail.long > 0.0 {
                    let ray = tail_ray(&g, u, &rest);
                    ray.root + ray.way * g.tail.ray(u) * v
                } else if let Some(fin) = &g.fins[slot as usize] {
                    let side = if n % 2 == 0 { 1.0 } else { -1.0 };
                    let ray = fin_ray(&g, fin, slot, side, u, &rest);
                    ray.root + ray.way * fin.ray(u) * v
                } else {
                    continue;
                };
                self.beast.dabs.push(Dab {
                    at: at * BUILT,
                    half: c.spot * BUILT * 0.9,
                    ink: c.spots,
                });
            }
        }
        // Stripes run up a little towards its tail, and end before its head.
        let stripes = c.stripes.round() as usize;
        for n in 0..stripes {
            let t = (n as f32 + 0.5) / stripes as f32;
            // As fine as its body is thin, and of so many dots that they join.
            let [back, belly, _] = g.trunk.at(0.5);
            let half = 0.17 * (back + belly) / stripes as f32;
            let steps = (0.47 / half).clamp(30.0, 130.0) as usize;
            for k in 0..steps {
                let far = k as f32 / (steps - 1) as f32;
                let f = 0.26 + 0.70 * far;
                let turn = 0.10 + 0.36 * t + 0.03 * far;
                for turn in [turn, 1.0 - turn] {
                    self.beast.dabs.push(Dab {
                        at: skin(&g, f, turn).0 * BUILT,
                        half: half * BUILT,
                        ink: c.stripe,
                    });
                }
            }
        }
        if c.lined > 0.0 {
            for n in 0..150 {
                let t = (n / 2) as f32 / 75.0;
                let s = mix(0.42, 0.02, smooth(0.05, 0.50, t));
                let turn = 0.25 + s.asin() / TAU;
                let turn = if n % 2 == 0 { turn } else { 1.0 - turn };
                let at = skin(&g, 0.23 + 0.75 * t, turn).0;
                let ink = self.ink(0.5, s).lerp(c.line, c.lined);
                self.beast.dabs.push(Dab {
                    at: at * BUILT,
                    half: 0.0075 * BUILT,
                    ink,
                });
            }
        }
    }

    /// Where every corner is, in lengths.
    fn places(&self, m: &Motion) -> Vec<Vec3> {
        let g = &self.genes;
        let bent = Bent::of(g, m);
        let gape = m.jaw * 0.80;
        // One in armour opens its mouth with its head too; but not for a mouth that only nibbles.
        let nods = if g.rare.armour > 0.0 {
            mix(0.03, 0.32, smooth(0.05, 0.11, g.jaw.long)) * m.jaw
        } else {
            0.06 * m.jaw
        };
        let neck = Vec3::new(x(g.rare.armour.max(0.20)), 0.5 * g.trunk.at(0.3)[0], 0.0);
        let (down, up) = (Quat::from_rotation_z(-gape), Quat::from_rotation_z(nods));
        let head = |p: Vec3, jaw: f32| {
            // Most of it is behind the neck.
            if p.x < neck.x - 0.02 && jaw <= 0.0 {
                return p;
            }
            let ahead = smooth(neck.x - 0.02, neck.x + 0.04, p.x);
            let raised = p.lerp(neck + up * (p - neck), ahead * (1.0 - jaw));
            let dropped = self.hinge + down * (raised - self.hinge);
            raised.lerp(dropped, jaw)
        };
        let arms =
            (g.rare.arms > 0.0).then(|| (0..ARMS).map(|n| arm_line(g, n, m)).collect::<Vec<_>>());
        let none = Ray {
            root: Vec3::ZERO,
            way: Vec3::X,
        };
        let mut rays = [[[none; MOST + 1]; 2]; 7];
        for slot in Slot::ALL {
            if let Some(fin) = &g.fins[slot as usize] {
                let many = across(fin.fringe);
                let sides = if slot.paired() { 2 } else { 1 };
                for (k, row) in rays[slot as usize].iter_mut().enumerate().take(sides) {
                    let side = [if slot.paired() { 1.0 } else { 0.0 }, -1.0][k];
                    for (n, ray) in row.iter_mut().enumerate().take(many + 1) {
                        *ray = fin_ray(g, fin, slot, side, n as f32 / many as f32, m);
                    }
                }
            }
        }
        let mut tail = [none; MOST + 1];
        let many = across(g.tail.fringe);
        for (n, ray) in tail.iter_mut().enumerate().take(many + 1) {
            *ray = tail_ray(g, n as f32 / many as f32, m);
        }
        let one = |t: &Tie| match *t {
            Tie::On { root, off, jaw } => {
                let at = blown(g, root, m);
                // A lure is flicked, and then left alone for a while.
                let mut off = off;
                if off.y > 0.05 && g.rare.lure > 0.0 {
                    let flicks = smooth(0.2, 0.7, (m.time * 0.8).sin());
                    let bends = off.y * (0.10 + 0.9 * off.y / g.rare.lure);
                    off.x += bends * (0.30 * (m.time * 9.0).sin() * flicks - 0.5 * m.trail);
                    off.z += bends * 0.22 * (m.time * 6.1).sin() * flicks;
                }
                bent.bend(head(at + off, jaw))
            }
            Tie::Lobe(n, side, u, v) => bent.bend(odd::lobe_at(g, n, side, (u, v), m)),
            Tie::Claw(side, t, a, b) => bent.bend(head(odd::claw_at(g, side, t, (a, b), m), 0.0)),
            Tie::Spine { root, up, lies } => {
                let at = blown(g, root, m);
                // Blown up, all of them stand straight off the ball.
                let out = (at - ball(g)).normalize_or(up) * up.length();
                let way = lies.lerp(out, smooth(0.15, 0.8, m.puff));
                bent.bend(at + way)
            }
            Tie::Fin(tie) => match &g.fins[tie.slot as usize] {
                Some(fin) => {
                    let many = across(fin.fringe) as f32;
                    let side = usize::from(tie.side < 0.0);
                    let ray = rays[tie.slot as usize][side][(tie.u * many).round() as usize];
                    bent.bend(fin_at(g, fin, tie, ray, m))
                }
                None => Vec3::ZERO,
            },
            Tie::Tail(u, v, out) => {
                let many = across(g.tail.fringe) as f32;
                let ray = tail[(u * many).round() as usize];
                bent.bend(tail_at(g, (u, v, out), ray, m))
            }
            Tie::Funnel(t, a, b) => {
                let [root, way, up] = funnel(g, m);
                let at = root + way * t * FUNNEL + up * a + Vec3::Z * b;
                bent.bend(at)
            }
            Tie::Arm(n, t, a, b) => {
                let line = &arms.as_ref().expect("it has arms")[n];
                let k = ((t * JOINTS as f32) as usize).min(JOINTS - 1);
                let by = t * JOINTS as f32 - k as f32;
                let (p, q) = (&line[k], &line[k + 1]);
                let mid = p[0].lerp(q[0], by);
                // The head they grow on is bent with the rest of it.
                bent.bend(mid + p[1].lerp(q[1], by) * a + p[2].lerp(q[2], by) * b)
            }
        };
        if m.part == 0 && m.limp <= 0.0 {
            return self.ties.iter().map(one).collect();
        }
        // Of one that was cut, what is not there any more is drawn up into
        // the stump. And what is limp hangs.
        let [back, belly, _] = g.trunk.at(m.cut);
        let low = 0.5 * (back - belly);
        let stump = bent.bend(Vec3::new(x(m.cut), g.trunk.axis(m.cut) + low, 0.0));
        let hangs = |t: &Tie| {
            let (f, much) = match *t {
                Tie::On { root, .. } | Tie::Spine { root, .. } => (MIDDLE - root.x, 0.0),
                Tie::Fin(t) => {
                    let fin = g.fins[t.slot as usize].as_ref();
                    fin.map_or((0.5, 0.0), |fin| {
                        (mix(fin.from, fin.to, t.u), t.v * t.v * t.out)
                    })
                }
                Tie::Tail(_, v, out) => (1.01, 0.6 * v * v * out),
                Tie::Funnel(..) => (0.165, 0.0),
                Tie::Lobe(n, _, _, v) => {
                    let t = n as f32 / (odd::LOBES - 1) as f32;
                    (mix(0.17, 0.88, t), 0.10 * v * v)
                }
                Tie::Arm(..) | Tie::Claw(..) => (-0.01, 0.0),
            };
            let gone = match m.part {
                1 => f > m.cut,
                2 => f < m.cut,
                _ => false,
            };
            if gone {
                stump
            } else {
                one(t) + m.down * much * 0.55 * m.limp
            }
        };
        self.ties.iter().map(hangs).collect()
    }
}

fn rare_long(long: f32, f: f32) -> f32 {
    long * mix(0.65, 1.0, smooth(0.15, 0.35, f) * smooth(0.90, 0.60, f))
}

/// The middle of the ball that one is who blew itself up.
fn ball(g: &Genes) -> Vec3 {
    Vec3::new(x(0.44), g.trunk.axis(0.44) - 0.02, 0.0)
}

/// Where a place on the skin goes if it is blown up, or its mantle blows.
fn blown(g: &Genes, p: Vec3, m: &Motion) -> Vec3 {
    let f = MIDDLE - p.x;
    let mut p = p;
    if g.way.jets > 0.2 && g.rare.shell < 0.5 {
        // Full, it is wider than it was made, and its rim stands open to let
        // the water in; squeezed, it is narrow and shut about its neck.
        let mantle = smooth(0.16, 0.28, f) * smooth(1.0, 0.70, f);
        let rim = smooth(0.150, 0.176, f) * smooth(0.26, 0.19, f);
        let fills = 1.0 - m.blows;
        let wide = 1.0
            + mantle * (0.10 * fills - 0.30 * m.blows)
            + rim * (0.20 * fills * g.way.jets - 0.10 * m.blows);
        p = Vec3::new(p.x, p.y * wide, p.z * wide);
    }
    let puff = m.puff * g.rare.puffs;
    if puff <= 0.0 {
        return p;
    }
    let mid = ball(g);
    let d = p - mid;
    let out = Vec3::new(d.x * 0.62, d.y, d.z).normalize_or(Vec3::Y);
    // Its face and its tail stay what they are, and stand out of the ball.
    let far = 0.335 * smooth(1.02, 0.80, f) * smooth(-0.10, 0.12, f);
    let to = mid + out * far.max(d.length() * 0.95);
    let much = puff * smooth(0.98, 0.76, f) * smooth(-0.02, 0.14, f);
    p.lerp(to, much)
}

/// One ray of a fin at a moment: where it stands and which way it goes. All
/// places along it have that in common.
#[derive(Clone, Copy)]
struct Ray {
    root: Vec3,
    way: Vec3,
}

/// How far out a place on a fin is: that never changes.
fn out_on(long: f32, u: f32, v: f32, fringe: f32) -> f32 {
    long * v * frayed(u, v, fringe, across(fringe) as f32)
}

fn fin_ray(g: &Genes, fin: &Fin, slot: Slot, side: f32, u: f32, m: &Motion) -> Ray {
    let along = mix(fin.from, fin.to, u);
    if slot.paired() {
        let mid = 0.5 * (fin.from + fin.to);
        let (wing, _) = skin(g, along, fin.high);
        // The root of a paddle runs down the flank.
        let down = 0.5 * (fin.to - fin.from) / g.trunk.at(mid)[2].max(0.02) / TAU;
        let (paddle, _) = skin(g, mid, fin.high + down * (1.0 - 2.0 * u));
        let mut root = wing.lerp(paddle, fin.stands);
        root.z *= side;
        return Ray {
            root: blown(g, root, m),
            way: ray_of(fin, u, side, m),
        };
    }
    let up = if slot.above() { 1.0 } else { -1.0 };
    let (root, _) = skin(g, along, if slot.above() { 0.5 } else { 0.0 });
    let lean = mix(fin.lean[0], fin.lean[1], u);
    // At speed they lie back.
    let much = 0.30 * m.trail * (1.0 - fin.veil) + 0.25 * m.trail * fin.veil;
    let lean = mix(lean, 1.35, much);
    Ray {
        root: blown(g, root, m),
        way: Vec3::new(-lean.sin(), lean.cos() * up, 0.0),
    }
}

/// A place on a fin, so far out on a ray of it.
fn fin_at(g: &Genes, fin: &Fin, tie: FinTie, ray: Ray, m: &Motion) -> Vec3 {
    let FinTie {
        slot,
        side,
        u,
        v,
        out,
    } = tie;
    // What is soft lags behind what it hangs on.
    let lag = fin.veil * v * v * fin.long;
    let at = ray.root + ray.way * (out - 0.012 * (1.0 - v));
    if slot.paired() {
        if lag < 1e-5 {
            return at;
        }
        let sway = (m.phase * 0.6 + side - 3.0 * v - 2.0 * u).sin();
        return at + Vec3::new(-0.35 * m.trail, 0.22 * sway, 0.12 * sway * side) * lag;
    }
    if v <= 0.0 {
        return at;
    }
    let up = if slot.above() { 1.0 } else { -1.0 };
    let ripple = (m.time * 2.4 - 4.0 * v - 5.0 * u + up).sin();
    let along = mix(fin.from, fin.to, u);
    let beat = (m.phase - TAU * g.way.waves * (along + out)).sin();
    let aside = 0.16 * ripple + 7.2 * m.sway * beat;
    let soft = Vec3::new(-0.25 * m.trail, -0.10 * up * m.trail, aside);
    // One that sculls does it with these two.
    let sculls = g.way.flaps * smooth(0.70, 0.80, fin.from) * v;
    let scull = if sculls > 0.0 {
        let much = sculls * 0.55 * fin.long * (1.0 - g.way.waves * 0.6);
        Vec3::Z * much * (m.phase * 0.7 - 1.4 * u).sin()
    } else {
        Vec3::ZERO
    };
    at + soft * lag + scull
}

fn tail_ray(g: &Genes, u: f32, m: &Motion) -> Ray {
    let t = &g.tail;
    let [back, belly, _] = g.trunk.at(1.0);
    // A soft one closes when it is dragged.
    let spread = t.spread * (1.0 - 0.45 * m.trail * t.veil);
    let (s, c) = (spread * (1.0 - 2.0 * u)).sin_cos();
    Ray {
        root: Vec3::new(x(0.985), mix(back, -belly, u) * 0.95, 0.0),
        way: Vec3::new(-c, s, 0.0),
    }
}

fn tail_at(g: &Genes, (u, v, out): (f32, f32, f32), ray: Ray, m: &Motion) -> Vec3 {
    let t = &g.tail;
    let lag = t.veil * v * v * t.long;
    let ripple = (m.time * 2.1 - 4.5 * v + 7.0 * u).sin();
    ray.root + ray.way * out + Vec3::new(-0.15 * m.trail, 0.0, 0.17 * ripple) * lag
}

fn arm_long(g: &Genes, arm: usize) -> f32 {
    g.rare.arms
        * if arm >= 8 {
            1.75
        } else {
            [1.0, 0.92, 1.05, 0.96][arm % 4]
        }
}

fn arm_half(g: &Genes, arm: usize, t: f32) -> f32 {
    let thick = 0.030 * (g.trunk.at(0.0)[2] / 0.05).min(1.6);
    // Short ones are not so thick.
    let thick = thick * (0.25 + 1.6 * g.rare.arms).min(1.0);
    if arm >= 8 {
        // A thread with a club at its end.
        let club = smooth(0.74, 0.84, t) * smooth(1.04, 0.90, t);
        return thick * (0.30 + 0.42 * club) * smooth(1.06, 0.98, t).max(0.12);
    }
    thick * mix(1.0, 0.10, t.powf(0.8))
}

const FUNNEL: f32 = 0.105;

/// Where its funnel grows, which way it looks, and what is up for it.
fn funnel(g: &Genes, m: &Motion) -> [Vec3; 3] {
    let f = 0.165;
    let root = Vec3::new(x(f), g.trunk.axis(f) - 0.90 * g.trunk.at(f)[1], 0.0);
    // It swings round below, from forward to back.
    let turn = mix(0.24, PI - 0.42, 0.5 - 0.5 * m.aims);
    let (s, c) = turn.sin_cos();
    // Water that rushes through it lifts it a little.
    let long = 0.85 + 0.30 * m.blows;
    [root, Vec3::new(c, -s, 0.0) * long, Vec3::new(s, c, 0.0)]
}

/// The line of one arm: at each joint its middle, which way is along the
/// ring they stand in, and which way out from it.
fn arm_line(g: &Genes, arm: usize, m: &Motion) -> [[Vec3; 3]; JOINTS + 1] {
    let long = arm >= 8;
    let round = if long {
        0.25 + 0.5 * (arm - 8) as f32 + 0.04
    } else {
        (arm as f32 + 0.5) / 8.0
    };
    let [back, _, side] = g.trunk.at(0.0);
    let (s, c) = (round * TAU).sin_cos();
    // Out from the middle of the mouth, and along the ring.
    let (out, ring) = (Vec3::new(0.0, c, s), Vec3::new(0.0, -s, c));
    let mut at = Vec3::new(x(0.02), c * back * 0.62, s * side * 0.62);
    let own = arm as f32 * 2.4;
    let step = arm_long(g, arm) / JOINTS as f32;
    // Shot out, a tentacle is straight; at rest it is drawn in, in bends.
    let shot = if long { m.shot } else { 0.0 };
    let step = step * if long { mix(0.62, 1.05, shot) } else { 1.0 };
    // Streaming behind it, they are less their own.
    let calm = 1.0 - 0.60 * m.trail;
    let slow = g.long.powf(-0.35);
    let time = m.time * slow;
    // Now one of them is rolled up at its end, and now another.
    let rolls = 0.5 + 0.5 * (time * 0.55 + 1.9 * own).sin();
    let mut line = [[at, ring, out]; JOINTS + 1];
    let mut wound = 0.0;
    for (k, joint) in line.iter_mut().enumerate() {
        let t = k as f32 / JOINTS as f32;
        // They open as the mantle fills, and are swept together as it blows;
        // that runs out along them, so their ends come last, like a whip.
        let swept = squeezed(m.phase - 2.3 * t);
        let bloom = g.way.jets * (1.0 - swept) * (0.42 - 0.22 * m.trail) * (1.3 - t);
        let lash = g.way.jets * (swept - squeezed(m.phase - 2.3 * t - 0.9)) * 0.75 * t;
        // And waves of their own run down them all the while.
        let much = calm * (0.10 + 0.95 * t) * (1.0 - 0.8 * m.limp);
        let wave = (time * 1.9 + own - 6.0 * t).sin() + 0.5 * (time * 3.1 - own - 9.5 * t).sin();
        let other = (time * 1.5 + 1.7 * own - 5.2 * t).sin();
        let curl = calm * (0.5 + 2.6 * rolls) * t.powi(3) * if long { 0.5 } else { 1.0 };
        let opens = (m.apart * (1.7 - 1.4 * t) + bloom) * if long { 0.45 } else { 1.0 };
        let phi = (opens - lash + curl + 0.52 * wave * much) * (1.0 - 0.92 * shot);
        let psi = 0.62 * other * much * (1.0 - 0.9 * shot);
        let along =
            Vec3::X * phi.cos() * psi.cos() + out * phi.sin() * psi.cos() + ring * psi.sin();
        // In a turn they stay behind.
        let along = (along - Vec3::Z * 0.75 * m.after * t * (1.0 - 0.7 * shot)).normalize();
        // And without life in them they hang.
        let along = (along * (1.0 - 0.55 * m.limp) + m.down * 1.5 * m.limp * t).normalize();
        let mut along = along;
        let mut away = (ring - along * ring.dot(along))
            .normalize_or(Vec3::Z)
            .cross(along);
        let mut step = step;
        let half = arm_half(g, arm, t);
        if long && m.holds > 0.0 {
            // What the two of them have, they have: straight to it, one from
            // each side, with the inside of their clubs on its skin.
            let on = m.prey + ring * 0.0 + out * (m.round + half) * 0.95;
            let to = on - at;
            let left = (JOINTS - k) as f32 - 0.6;
            // Slack, if it is nearer than they are long, goes into a bend.
            let bow = out * (0.35 * (1.0 - t) - 0.20) * smooth(0.9, 0.2, m.prey.x - MIDDLE);
            let way = (to.normalize_or(along) + bow).normalize();
            along = along.lerp(way, m.holds).normalize_or(way);
            step = mix(step, to.length() / left.max(0.5) * 1.04, m.holds);
            away = away.lerp(out, m.holds).normalize_or(out);
        } else if m.coils > 0.0 && !long {
            // The others go round it and round it, some over and some under,
            // and along it as they go; on its skin, and not through it.
            let off = at - m.prey;
            let far = off.dot(m.axis);
            let q = off - m.axis * far;
            let from = q.length().max(1e-4);
            let q = q / from;
            let wide = m.round + half * 1.05;
            let over = if (out.y + 0.01).abs() > 0.45 {
                out.y.signum()
            } else {
                [1.0, -1.0][arm % 2]
            };
            let round = m.axis.cross(q) * over * -m.axis.z.signum();
            let goes = if m.axis.x.abs() > 0.7 {
                0.75 * -m.axis.x.signum()
            } else {
                0.55 * [1.0, -1.0, 0.45, -0.45][arm / 2]
            };
            let goes = goes * smooth(m.reach, 0.7 * m.reach, far.abs());
            let pulls = ((wide - from) / wide * 1.6).clamp(-1.4, 1.4);
            let way = (round + m.axis * goes + q * pulls).normalize_or(along);
            let much = m.coils * smooth(-0.1, 0.12, t + m.coils - 0.9);
            // Once round it is enough; what is left of an arm is its own.
            let much = much * smooth(7.6, 5.6, wound);
            wound += step * much / wide * smooth(2.0, 1.2, from / wide);
            along = along.lerp(way, much).normalize_or(way);
            // An arm that holds is drawn together a little.
            step *= 1.0 - 0.15 * much;
            away = away.lerp(q, much).normalize_or(q);
        }
        let away = (away - along * away.dot(along)).normalize_or(Vec3::Y);
        *joint = [at, along.cross(away), away];
        at += along * step;
    }
    line
}
