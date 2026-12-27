//! How a delver is held: its spine through so many places, and each limb
//! through its joints. Whoever makes it live (`life.rs`) or shows it by itself
//! says where the spine and the feet are; the rest follows here.

use super::{CUTS, Genes, Limb, Sort, mix};
use crate::beast::smooth;
pub use crate::colony::Node;
use crate::colony::{Form, Ground, along, place};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// Places along a limb.
pub const JOINTS: usize = 7;

/// A limb, all through in metres.
#[derive(Clone, Copy, Debug)]
pub struct Chain {
    pub at: [Vec3; JOINTS],
    /// Which way its back is.
    pub up: Vec3,
}

#[derive(Clone, Debug)]
pub struct Pose {
    pub spine: [Node; CUTS],
    /// All limbs in the order of `roots`.
    pub limbs: Vec<Chain>,
    /// How far its mouth is open.
    pub jaw: f32,
    /// How it breathes, from -1 to 1.
    pub breath: f32,
    pub sail: f32,
    /// Where each of a swarm is.
    pub motes: Vec<Node>,
}

/// One limb of a body: of which sort, on which side (1 right, -1 left), how
/// far along its sort it is from 0 to 1, and which it is.
#[derive(Clone, Copy, Debug)]
pub struct Root {
    pub sort: usize,
    pub side: f32,
    pub along: f32,
    pub which: usize,
}

/// All limbs of a body, in order.
pub fn roots(g: &Genes) -> Vec<Root> {
    let mut out = Vec::new();
    for (sort, l) in g.limbs() {
        for which in 0..l.many {
            let along = if l.many > 1 {
                which as f32 / (l.many - 1) as f32
            } else {
                0.0
            };
            let one = g.trunk.round || l.sort == Sort::Trunk || l.sort == Sort::Thread;
            for side in [1.0, -1.0].into_iter().take(if one { 1 } else { 2 }) {
                out.push(Root {
                    sort,
                    side,
                    along,
                    which,
                });
            }
        }
    }
    out
}

/// Where on its trunk a limb grows, and which way it leaves it: the share of
/// the length, and both as seen from the spine there, in lengths.
pub fn rooted(g: &Genes, l: &Limb, r: &Root) -> (f32, Vec3, Vec3) {
    if g.trunk.round {
        let turn =
            TAU * r.which as f32 / l.many as f32 + if l.sort == Sort::Walk { 0.0 } else { 0.5 };
        let [up, _, side, _] = g.cut(l.from);
        let out = Vec3::new(0.0, turn.sin(), turn.cos());
        return (
            l.from,
            Vec3::new(0.0, turn.sin() * up, turn.cos() * side) * 0.85,
            out,
        );
    }
    let f = mix(l.from, l.to, r.along);
    let [up, down, side, _] = g.cut(f);
    let a = l.high * PI * 0.5;
    let one = matches!(l.sort, Sort::Trunk | Sort::Thread);
    let z = if one { 0.0 } else { a.cos() * r.side };
    let y = a.sin();
    let at = Vec3::new(0.0, y * if y > 0.0 { up } else { down }, z * side) * 0.88;
    (f, at, Vec3::new(0.0, y, z).normalize_or(Vec3::Y))
}

/// Where its foot stands when nothing is the matter, seen from the middle of
/// its trunk with the ground under it, in lengths.
pub fn home(g: &Genes, l: &Limb, r: &Root) -> Vec3 {
    let (f, at, out) = rooted(g, l, r);
    let reach = l.long * l.wide;
    if g.trunk.round {
        // (Seen as it stands: x and z on the ground.)
        return Vec3::new(-out.y, 0.0, out.z) * (reach + g.cut(l.from)[2]);
    }
    let turn = mix(l.fan[0], l.fan[1], r.along) * 1.35;
    Vec3::new(
        0.5 - f + turn.sin() * reach,
        0.0,
        at.z + turn.cos() * reach * r.side,
    )
}

/// The spine at a share of its length.
pub fn spine_at(spine: &[Node; CUTS], f: f32) -> Node {
    along(spine, f)
}

/// A leg with a knee, from its root to where its foot stands. The knee goes
/// up and out; the foot comes down steeper than the shin.
/// `out` is away from its body: it bends that way, wherever its foot is, or it
/// would turn over whenever that passes below its root.
pub fn leg(root: Vec3, foot: Vec3, out: Vec3, up: Vec3, l: &Limb, long: f32) -> Chain {
    let sizes = l.parts.map(|p| p * l.long * long);
    let to = foot - root;
    let level = |v: Vec3| v - up * v.dot(up);
    let out = level(out).normalize_or(up.any_orthonormal_vector());
    let away = level(to);
    let away = away + out * (0.45 * l.long * long - away.dot(out).min(0.0));
    let flat = away.normalize_or(out);
    let hip = root + (flat * 0.92 + up * 0.25).normalize() * sizes[0];
    // A hand with skin between its toes lies flat; others stand on their tips.
    let (rise, back) = if l.foot == super::Foot::Web {
        (0.28, 0.96)
    } else {
        (0.93, 0.30)
    };
    let ankle = foot + (up * rise - flat * back).normalize() * sizes[3];
    let d = ankle - hip;
    let (a, b) = (sizes[1], sizes[2]);
    let far = d.length().clamp((a - b).abs() + 1e-4, (a + b) * 0.999);
    let along = d.normalize_or(-up);
    let bend = (up - along * up.dot(along)).normalize_or(flat);
    let x = (a * a - b * b + far * far) / (2.0 * far);
    let y = (a * a - x * x).max(0.0).sqrt();
    let knee = hip + along * x + bend * y;
    let ankle = hip + along * far;
    Chain {
        at: [
            root,
            hip,
            hip.lerp(knee, 0.5),
            knee,
            knee.lerp(ankle, 0.5),
            ankle,
            // It reaches its foot, or the foot has to be lifted soon.
            ankle + (foot - ankle).clamp_length_max(sizes[3] * 1.35),
        ],
        up: flat.cross(up).cross(flat).normalize_or(up),
    }
}

/// A soft limb from its root to its end, `out` at first and bulging `by`.
pub fn soft(root: Vec3, out: Vec3, end: Vec3, up: Vec3, long: f32) -> Chain {
    let far = root.distance(end).min(long);
    let end = root + (end - root).normalize_or(out) * far;
    let slack = (long * long - far * far).max(0.0).sqrt() * 0.55;
    let mid = root.lerp(end, 0.45) + (out + up * 0.5).normalize_or(out) * slack;
    Chain {
        at: std::array::from_fn(|k| {
            let t = k as f32 / (JOINTS - 1) as f32;
            let a = root.lerp(mid, t);
            a.lerp(mid.lerp(end, t), t)
        }),
        up,
    }
}

/// What a limb does that does not bear anything.
#[derive(Clone, Copy, Debug, Default)]
pub struct Waves {
    pub time: f32,
    /// How far it is in its stroke, for oars and wings; and how hard.
    pub beat: f32,
    pub hard: f32,
    /// How far its arms are shot out, from 0 folded to 1.
    pub strikes: f32,
    /// Folded, for wings.
    pub folds: f32,
    /// How fast it swims, from 0 adrift to 1 in flight; and how it turns, left
    /// above nought.
    pub fast: f32,
    pub turn: f32,
}

/// How far aside the spine of a swimmer lies there, in lengths, to its right.
/// A wave runs down it and grows on the way: the head hardly swings, and the
/// tail drives. To turn it bends both its ends that way, as a bow.
/// `much`: how much of the wave there is.
pub fn sways(f: f32, w: &Waves, much: f32) -> f32 {
    let swing = mix(0.012, 0.115, f * f) * mix(0.25, 1.0, w.hard) * mix(0.8, 1.15, w.fast);
    let bow = 0.62 * (f - 0.42) * (f - 0.42) * w.turn.clamp(-1.0, 1.0);
    much * swing * (w.beat - f * TAU * 1.05).sin() - bow
}

/// The leg of one that swims, as a newt's: at leisure it rows, each with the
/// one across from it, the hand spread on its way back and folded forward.
/// In haste all lie along its flanks, for the tail does it then. When it turns
/// the arm on the inside is held out, and it goes round that.
fn paddles(node: Node, root: Vec3, l: &Limb, r: &Root, long: f32, w: &Waves) -> [Vec3; JOINTS] {
    let across = r.side * if r.sort.is_multiple_of(2) { 1.0 } else { -1.0 };
    let phase = w.beat * 0.5 + if across > 0.0 { 0.0 } else { PI };
    let much = mix(0.35, 1.0, w.hard);
    let sweep = |late: f32| -0.20 + 0.80 * much * (phase - late).cos();
    let open = mix(0.5, smooth(-0.35, 0.45, phase.sin()), much);
    let (a, b, c) = (sweep(0.0), sweep(0.55), sweep(1.15));
    let wide = 0.50 + 0.50 * open;
    let rows = [
        Vec3::new(a.sin(), -0.30, a.cos() * wide),
        Vec3::new(
            b.sin() - 0.45 * (1.0 - open),
            -0.62 + 0.27 * open,
            b.cos() * wide * 0.8,
        ),
        Vec3::new(c.sin() - 0.55 * (1.0 - open), -0.30, c.cos() * wide),
    ];
    let folded = [
        Vec3::new(-0.86, -0.16, 0.40),
        Vec3::new(-0.98, 0.02, 0.06),
        Vec3::new(-1.00, 0.05, 0.02),
    ];
    let braced = [
        Vec3::new(0.10, -0.12, 0.98),
        Vec3::new(0.42, -0.30, 0.86),
        Vec3::new(0.55, -0.05, 0.84),
    ];
    let inside = if l.from < 0.4 {
        (-r.side * w.turn * 1.4).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let way: [Vec3; 3] = std::array::from_fn(|k| {
        let d = rows[k].lerp(folded[k], w.fast).lerp(braced[k], inside);
        node.turn * Vec3::new(d.x, d.y, d.z * r.side).normalize()
    });
    let sizes = l.parts.map(|p| p * l.long * long);
    let hip = root + way[0] * sizes[0];
    let knee = hip + way[0] * sizes[1];
    let ankle = knee + way[1] * sizes[2];
    let tip = ankle + way[2] * sizes[3];
    [
        root,
        hip,
        hip.lerp(knee, 0.5),
        knee,
        knee.lerp(ankle, 0.5),
        ankle,
        tip,
    ]
}

/// How a limb without a foot on the ground is held. `aims`: what it reaches
/// for, if anything.
pub fn waved(
    g: &Genes,
    l: &Limb,
    r: &Root,
    spine: &[Node; CUTS],
    w: &Waves,
    aims: Option<Vec3>,
) -> Chain {
    let (f, at, out) = rooted(g, l, r);
    let node = spine_at(spine, f);
    let root = node.put(at * g.long);
    let long = l.long * g.long;
    let own = r.which as f32 * 1.7 + r.side;
    let up = node.turn * Vec3::Y;
    let turn = mix(l.fan[0], l.fan[1], r.along) * 1.35;
    let way = Vec3::new(turn.sin(), out.y, turn.cos() * out.z).normalize_or(out);
    let from = |d: Vec3| node.turn * d;
    let bent = |tip: Vec3, hump: f32| {
        // Two arcs: out, and over to where it ends.
        let mid = root + from(way * 0.5 + Vec3::Y * hump) * long;
        std::array::from_fn(|k| {
            let t = k as f32 / (JOINTS - 1) as f32;
            root.lerp(mid, t).lerp(mid.lerp(tip, t), t)
        })
    };
    let places: [Vec3; JOINTS] = match l.sort {
        Sort::Whip => {
            let sweeps = 0.55 * (w.time * 1.3 + own * 2.1).sin();
            let dips = -0.10 + 0.22 * (w.time * 1.9 + own).sin();
            let ahead = Vec3::new(way.x + 0.25, dips, way.z + sweeps * r.side * 0.8);
            let tip = root + from(ahead.normalize()) * long * 0.86;
            let tip = aims.map_or(tip, |a| root + (a - root).clamp_length_max(long * 0.95));
            bent(tip, 0.34)
        }
        Sort::Grasp => {
            // Folded before its face as a mantis has them; shot out, straight.
            let folded = Vec3::new(
                0.34,
                -0.06 + 0.02 * (w.time * 1.1 + own).sin(),
                0.16 * r.side,
            );
            let reach = aims.map_or(from(Vec3::new(0.95, -0.12, 0.10 * r.side)) * long, |a| {
                (a - root).clamp_length_max(long * 0.98)
            });
            let tip = root + (from(folded) * long).lerp(reach, w.strikes);
            let elbow = from(Vec3::new(
                0.30,
                if l.high < -0.2 { -0.22 } else { 0.20 },
                0.52 * r.side,
            )) * long
                * (1.0 - w.strikes);
            let elbow = root.lerp(tip, 0.5) + elbow;
            std::array::from_fn(|k| match k {
                0..=3 => root.lerp(elbow, k as f32 / 3.0),
                _ => elbow.lerp(tip, (k - 3) as f32 / 3.0),
            })
        }
        Sort::Oar => {
            // One after the other, from the hind end forward.
            let phase = w.beat + r.along * TAU * 1.5;
            let swing = 0.55 * w.hard * phase.sin();
            let lift = 0.22 * w.hard * phase.cos();
            let d = Vec3::new(way.x - 0.25 + swing, way.y + lift, way.z);
            let tip = root + from(d.normalize()) * long;
            let lag = from(Vec3::X) * long * 0.22 * w.hard * phase.cos();
            std::array::from_fn(|k| {
                let t = k as f32 / (JOINTS - 1) as f32;
                root.lerp(tip, t) + lag * t * t
            })
        }
        Sort::Gill => std::array::from_fn(|k| {
            let t = k as f32 / (JOINTS - 1) as f32;
            let sway = 0.16 * t * (w.time * 1.7 + own + t * 2.0).sin();
            let d = Vec3::new(way.x - 0.45 * t, way.y + 0.30 + sway, way.z);
            root + from(d.normalize()) * long * t
        }),
        Sort::Wing => {
            let hind = r.along;
            let phase = w.beat - 0.9 * hind;
            let flap = mix(0.15 + 0.75 * phase.sin(), -0.10, w.folds);
            let sweep = mix(way.x + 0.20 * phase.cos(), -1.6 - 0.5 * hind, w.folds);
            let d = Vec3::new(sweep, flap, way.z.signum()).normalize();
            let tip = Vec3::new(sweep - 0.55, flap * 1.5 - 0.15, way.z.signum()).normalize();
            std::array::from_fn(|k| {
                let t = k as f32 / (JOINTS - 1) as f32;
                root + from(d.lerp(tip, t * t * 0.7)) * long * t
            })
        }
        Sort::Trunk => {
            let sways = Vec3::new(
                0.62,
                -0.42 + 0.10 * (w.time * 0.9).sin(),
                0.30 * (w.time * 0.6 + own).sin(),
            );
            let tip = root + from(sways) * long;
            let tip = aims.map_or(tip, |a| root + (a - root).clamp_length_max(long * 0.9));
            bent(tip, 0.10)
        }
        Sort::Thread => {
            let a = own * 2.399;
            let ring = (0.35 + 0.65 * ((own * 0.618).fract())) * 0.16 * g.long;
            // A thread hangs down, whichever way its owner sits.
            let foot = root + from(Vec3::new(a.cos() * ring * 2.2, 0.0, a.sin() * ring));
            let long = long * (0.45 + 0.55 * (own * 0.377).fract()) * (1.0 - 0.85 * w.strikes);
            let sway = Vec3::new(
                (w.time * 0.7 + own).sin(),
                0.0,
                (w.time * 0.6 + own * 2.0).cos(),
            );
            std::array::from_fn(|k| {
                let t = k as f32 / (JOINTS - 1) as f32;
                foot + Vec3::NEG_Y * long * t + sway * long * 0.035 * t * t
            })
        }
        Sort::Walk if g.way.goes == super::Goes::Water => paddles(node, root, l, r, g.long, w),
        Sort::Walk | Sort::Stub => {
            // In the air or the water it trails.
            let kick = 0.3 * w.hard * (w.beat * 0.5 + own * 1.6).sin();
            let tip = root + from(Vec3::new(-0.45 + kick, -0.35, 0.45 * way.z.signum())) * long;
            bent(tip, 0.05)
        }
    };
    Chain { at: places, up }
}

impl Pose {
    /// One that stands by itself on level ground, at rest or on its way:
    /// `gone` metres so far, `curve` its turn, on a floor at height 0.
    pub fn shown(g: &Genes, gone: f32, going: f32, curve: f32, w: &Waves, jaw: f32) -> Pose {
        Self::formed(g, gone, going, curve, w, jaw, Form::Strider)
    }

    /// The same, of a colony in one of its shapes.
    pub fn formed(
        g: &Genes,
        gone: f32,
        going: f32,
        curve: f32,
        w: &Waves,
        jaw: f32,
        form: Form,
    ) -> Pose {
        let long = g.long;
        let high = g.way.stands * long;
        let floats = matches!(g.way.goes, super::Goes::Water | super::Goes::Air);
        let wave = if floats && g.trunk.rings < 1.0 {
            1.0
        } else {
            0.0
        };
        let spine: [Node; CUTS] = std::array::from_fn(|k| {
            let f = k as f32 / (CUTS - 1) as f32;
            if g.trunk.round {
                let y = high + (0.5 - f) * long;
                return Node::looking(Vec3::Y * y, Vec3::Y, Vec3::NEG_X);
            }
            let bend = curve * (1.0 - g.way.stiff) + 0.25 * curve;
            let side = |f: f32| {
                if g.way.goes == super::Goes::Water && g.trunk.rings < 1.0 {
                    return sways(f, w, 1.0);
                }
                bend * (f - 0.5).powi(2) * 0.9
                    + wave * going.min(1.0) * 0.07 * (0.3 + f) * (w.beat - f * 5.0).sin()
            };
            let at =
                |f: f32| Vec3::new((0.5 - f) * long, high + g.cut(f)[3] * long, side(f) * long);
            Node::looking(at(f), at(f - 0.05) - at(f + 0.05), Vec3::Y)
        });
        let roots = roots(g);
        let limbs: Vec<Chain> = roots
            .iter()
            .enumerate()
            .map(|(n, r)| {
                let l = g.limbs[r.sort].as_ref().expect("a root is of a limb");
                if !matches!(l.sort, Sort::Walk | Sort::Stub) || floats {
                    return waved(g, l, r, &spine, w, None);
                }
                let (f, at, out) = rooted(g, l, r);
                let node = spine_at(&spine, f);
                let root = node.put(at * long);
                let stride = g.way.stride * l.long * long * going.clamp(0.0, 1.0);
                let t = (gone / (2.0 * g.way.stride * l.long * long).max(1e-4) + turn_of(g, r, n))
                    .rem_euclid(1.0);
                let (ahead, lift) = step(t);
                let home = home(g, l, r) * long;
                let foot = home + Vec3::X * ahead * stride + Vec3::Y * lift * stride * 0.7;
                if l.sort == Sort::Walk {
                    leg(root, foot, node.turn * out, Vec3::Y, l, long)
                } else {
                    Chain {
                        up: Vec3::Y,
                        ..soft(root, node.turn * out, foot, Vec3::ZERO, l.long * long)
                    }
                }
            })
            .collect();
        let legs: Vec<&[Vec3]> = limbs.iter().map(|c| &c.at[..]).collect();
        let trunk = |f: f32| g.trunk_at(f);
        let ground = Ground {
            size: g.rare.mote * g.long,
            holds: g.rare.holds,
            here: Node::looking(Vec3::ZERO, Vec3::X, Vec3::Y),
            spine: &spine,
            legs: &legs,
            trunk: &trunk,
            time: w.time,
            gone,
            trail: &[],
        };
        let all = g.rare.swarm;
        let motes = (0..all).map(|n| place(form, n, all, &ground)).collect();
        Pose {
            spine,
            limbs,
            jaw,
            breath: (w.time * 1.4).sin(),
            sail: 1.0,
            motes,
        }
    }
}

/// Where in its step a foot is: how far ahead of its home, from -1 to 1, and
/// how high it is lifted. It stands for two thirds of the time.
pub fn step(t: f32) -> (f32, f32) {
    const STANDS: f32 = 0.66;
    if t < STANDS {
        (1.0 - 2.0 * t / STANDS, 0.0)
    } else {
        let u = (t - STANDS) / (1.0 - STANDS);
        (-1.0 + 2.0 * smooth(0.0, 1.0, u), (u * PI).sin())
    }
}

/// When in the round of all legs one has its turn. Neighbours and opposites
/// never lift at once; many legs go as a wave from behind.
pub fn turn_of(g: &Genes, r: &Root, _n: usize) -> f32 {
    let l = g.limbs[r.sort].as_ref().expect("a root is of a limb");
    if g.trunk.round {
        return r.which as f32 / l.many as f32;
    }
    let side = if r.side > 0.0 { 0.0 } else { 0.5 };
    let next = if l.many > 4 { 0.16 } else { 0.5 };
    (r.which as f32 * next + side + r.sort as f32 * 0.25).fract()
}
