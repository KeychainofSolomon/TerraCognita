//! The shapes, what each needs, and where every member belongs in it.
//!
//! All lengths in here are in halves of a member, so nothing in here depends
//! on how large they are; but for how much they bear, which is what `holds`
//! says: how many times its own weight.

use super::{Node, along};
use glam::{Quat, Vec3};
use std::f32::consts::{PI, TAU};

/// From one to the next, before and beside it, in halves of a member: they
/// are two long and lie half over each other.
const LONG: f32 = 1.45;
const WIDE: f32 = 1.05;
/// How far two that hold on to each other can bend belly to belly, in radians.
/// Their undersides rise at some 33 degrees to their ends (`build.rs` lays
/// them so), and there they touch.
const BENDS: f32 = 0.58;
/// How many of a strider are in its legs.
const IN_LEGS: f32 = 0.50;
/// How many times higher or longer than wide a shape can be before it falls
/// over or bends aside.
const SLENDER: f32 = 14.0;

/// How long the trunk of so many is, in halves of a member: those that are not
/// in legs and jaws cover it once.
pub fn trunk_long(many: usize) -> f32 {
    (1.27 * many as f32).sqrt().max(3.0)
}

/// How long each of its four legs is, in halves of a member, and how many
/// stand abreast in it. While it walks two of them bear all of it.
pub fn leg(many: usize, holds: f32) -> (f32, f32) {
    let many = many as f32;
    // One alone has nobody to hold on to from the side, and buckles.
    let abreast = (many / (2.0 * holds)).max(2.0);
    let long = many * IN_LEGS * LONG / (4.0 * abreast);
    let most = 0.55 * trunk_long(many as usize);
    let long = long.min(most);
    // What is over makes them thicker.
    (long, many * IN_LEGS * LONG / (4.0 * long))
}

/// Those above one of a tower that is so many from its top bear down on it
/// and its ring. So that all bear the same, each ring is larger than the one
/// above by its share: how deep one is under the top, and how wide it is
/// there. Half of what they can bear is kept for when it sways.
fn tower(above: f32, holds: f32) -> (f32, f32) {
    let bears = 0.5 * holds;
    let deep = bears * LONG * (1.0 + above / (3.0 * bears)).ln();
    (deep, (3.0 + above / bears) * WIDE / TAU)
}

/// How many abreast, and how many rows, for what is as strong as its feet: a
/// wheel or an arch. Its rows stand on each other from both sides, so there
/// are never more than twice as many as one bears.
fn band(many: usize, holds: f32) -> (usize, f32) {
    let most = (2.0 * holds).max(1.0);
    let abreast = (many as f32 / most).max((many as f32 / SLENDER).sqrt());
    let abreast = (abreast.ceil() as usize).max(2);
    (abreast, (many as f32 / abreast as f32).ceil())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Four legs and a head, for a long way.
    Strider,
    /// A rope, that goes where its first ones went.
    Serpent,
    /// It rolls.
    Wheel,
    /// It stands up, to feel what is above and about.
    Tower,
    /// From one place to another.
    Bridge,
    /// Flat over the rock, to graze it.
    Carpet,
    /// Shut, with its lights inside.
    Ball,
    /// Round something to eat.
    Ring,
    /// Each for itself.
    Apart,
    /// A dripstone, or what passes for one: still, in the colour of the rock,
    /// with a light here and there for whoever comes to look.
    Stone,
}

impl Form {
    pub const ALL: [Form; 10] = [
        Form::Strider,
        Form::Serpent,
        Form::Wheel,
        Form::Tower,
        Form::Bridge,
        Form::Carpet,
        Form::Ball,
        Form::Ring,
        Form::Apart,
        Form::Stone,
    ];

    /// It lies on the rock, wherever that goes.
    pub fn lies(self) -> bool {
        matches!(
            self,
            Form::Carpet | Form::Apart | Form::Ring | Form::Serpent
        )
    }

    /// The fewest that can make it, if each bears so many times its own weight;
    /// or nothing, if there it cannot be made at all. Worked out from the size
    /// of one: all lengths are in halves of a member, as `place` lays them.
    pub fn least(self, holds: f32) -> Option<usize> {
        let up = |v: f32| v.ceil() as usize;
        // What bends no further than their bellies let them.
        let (half, whole) = ((PI / BENDS).ceil(), (TAU / BENDS).ceil());
        let (few, needs) = match self {
            Form::Apart => (1, 0.0),
            // Three times as long as it is wide, or it is no rope.
            Form::Serpent => (up(3.0 * 1.2 / LONG), 1.0),
            // One, and all those that fit round it.
            Form::Carpet => (7, 1.0),
            // They lie heads inward round something half as long as they
            // are, and side by side the circle has to close.
            Form::Ring => (up(TAU * (1.0 + 0.5) / (WIDE * 1.25)), 1.0),
            // Three hold each other up, and three such rings are the least
            // that is higher than it is wide. The lowest bears the others.
            Form::Tower => (9, 4.0),
            // In a shell each has five others about it. With twelve it is as
            // wide as one is long; with fewer it does not shut.
            Form::Ball => (12, 4.0),
            // A cone half as high again as wide, with half as many more as
            // would just cover it, so that nothing shows through.
            Form::Stone => {
                let (half, high) = (1.3f32, 3.0f32);
                (up(1.5 * PI * half * half.hypot(high) / (LONG * WIDE)), 2.0)
            }
            // Half a turn, two abreast, or it falls over.
            Form::Bridge => (2 * half as usize, 0.5 * half),
            // A whole turn, and one in nine is in its spokes.
            Form::Wheel => (up(2.0 * whole * 9.0 / 8.0), 0.5 * whole),
            // Legs that lift its belly off the ground, two abreast. How long
            // they can be is the same for any number (`Genes::crowd`), and so
            // for some worlds there is no number.
            Form::Strider => (
                up(LEG * 4.0 * 2.0 / (IN_LEGS * LONG)),
                LEG * 2.0 / (IN_LEGS * LONG),
            ),
        };
        (holds >= needs).then_some(few)
    }

    pub fn can(self, many: usize, holds: f32) -> bool {
        self.least(holds).is_some_and(|few| few <= many)
    }

    /// All shapes that so many can make there.
    pub fn of(many: usize, holds: f32) -> impl Iterator<Item = Form> {
        Form::ALL.into_iter().filter(move |f| f.can(many, holds))
    }

    /// How far it reaches, in halves of a member: how high a tower or a stone is,
    /// how wide a bridge spans, how high a wheel or a strider stands, how long
    /// a rope is, how wide what lies.
    pub fn reach(self, many: usize, holds: f32) -> f32 {
        let all = many as f32;
        match self {
            Form::Tower => tower(all, holds).0,
            Form::Bridge => 2.0 * band(many, holds).1 * LONG / PI * 1.12,
            Form::Wheel => 2.0 * band(many - many / 9, holds).1 * LONG / TAU + 2.0,
            Form::Strider => leg(many, holds).0 + 0.2 * trunk_long(many),
            Form::Serpent => all / strands(many) as f32 * LONG,
            Form::Carpet => 2.0 * all.sqrt() * 0.92 * 1.25,
            Form::Ball => 2.0 * (all / 12.0).sqrt() + 1.0,
            Form::Ring => {
                let rows = (many / 24).clamp(1, 4) as f32;
                2.0 * (all / rows * WIDE * 1.25 / TAU + rows * LONG * 0.8)
            }
            Form::Stone => {
                let part = if many < 70 { all } else { 0.6 * all };
                let (half, steep) = cone(part, holds);
                half * steep
            }
            Form::Apart => 100.0,
        }
    }

    /// Shapes that do not walk.
    pub fn stays(self) -> bool {
        matches!(
            self,
            Form::Tower | Form::Bridge | Form::Ball | Form::Ring | Form::Stone
        )
    }
}

/// The shortest legs that still lift a belly off the ground, in halves of a
/// member.
const LEG: f32 = 3.0;

/// How many run side by side in a rope of so many.
fn strands(many: usize) -> usize {
    match many {
        0..18 => 1,
        18..60 => 3,
        60..300 => 5,
        _ => 7,
    }
}

/// How wide half the foot of a cone of so many is, and how many times that it
/// is high: as steep as a dripstone, or as steep as its foot can bear.
fn cone(part: f32, holds: f32) -> (f32, f32) {
    let cover = part * LONG * WIDE / (1.5 * PI);
    let likes = (cover / 1.0f32.hypot(3.4)).sqrt();
    let half = likes.max(part * WIDE / (TAU * holds.max(0.1)));
    let slant = (cover / (half * half)).max(1.02);
    (half, (slant * slant - 1.0).sqrt())
}

/// What the shape is built on.
pub struct Ground<'a> {
    /// Half of how long a member is, in metres; and how many times its own
    /// weight it bears there.
    pub size: f32,
    pub holds: f32,
    /// On the ground in the middle of it, looking ahead.
    pub here: Node,
    /// For a strider: its spine from the nose on, its legs from the hip down, and
    /// how far its trunk reaches up, down and aside at a share of its length, in
    /// metres. `Walker` makes them for whoever has no beast of its own.
    pub spine: &'a [Node],
    pub legs: &'a [&'a [Vec3]],
    pub trunk: &'a dyn Fn(f32) -> [f32; 3],
    pub time: f32,
    /// How far it has gone, in metres.
    pub gone: f32,
    /// Where it has been, the last first, a tenth of a metre apart.
    pub trail: &'a [Vec3],
}

/// Where the `n`th of `all` belongs.
pub fn place(form: Form, n: usize, all: usize, g: &Ground) -> Node {
    let mut at = laid(form, n, all, g);
    // They are animals, and no weaver laid them: each a little off its place
    // and askew, and never quite still.
    let own = |s: f32| (n as f32 * s).sin();
    let fidgets = 0.10 * (g.time * (1.5 + own(1.9)) + n as f32).sin();
    let off = Vec3::new(0.15 * own(7.7), 0.10 * own(3.3), 0.16 * own(5.9)) * g.size;
    at.at += at.turn * off;
    at.turn *=
        Quat::from_rotation_y(0.26 * own(12.9) + fidgets) * Quat::from_rotation_x(0.12 * own(4.1));
    at
}

/// The same, laid out by the rule.
fn laid(form: Form, n: usize, all: usize, g: &Ground) -> Node {
    let size = g.size;
    // One is two long and hardly more than one wide; they lie half over each
    // other.
    let (long, wide) = (size * LONG, size * WIDE);
    let holds = g.holds;
    let k = n as f32;
    let many = all as f32;
    let on = |at: Vec3, ahead: Vec3, up: Vec3| {
        let turn = g.here.turn;
        Node::looking(g.here.put(at), turn * ahead, turn * up)
    };
    match form {
        Form::Strider => strider(n, all, g, size),
        Form::Serpent => {
            let strands = strands(all);
            let (row, side) = (n / strands, n % strands);
            let far = row as f32 * long;
            let at = |far: f32| {
                let t = (far / 0.1).min(g.trail.len().saturating_sub(2) as f32);
                match g.trail {
                    [] | [_] => g.here.at - g.here.turn * Vec3::X * far,
                    t2 => t2[t as usize].lerp(t2[t as usize + 1], t.fract()),
                }
            };
            let ahead =
                (at((far - 0.05).max(0.0)) - at(far + 0.05)).normalize_or(g.here.turn * Vec3::X);
            let up = g.here.turn * Vec3::Y;
            let out = ahead.cross(up).normalize_or(Vec3::Z);
            let up = out.cross(ahead);
            // Thin at both ends, and a head that is not.
            let t = row as f32 / (many / strands as f32);
            let thick =
                size * 0.24 * strands as f32 * (0.55 + 0.75 * (PI * (0.18 + 0.80 * t)).sin());
            let thick = if strands == 1 { 0.0 } else { thick };
            let a = (side as f32 + 0.5 * (row % 2) as f32) / strands as f32 * TAU + 0.3;
            let off = (out * a.cos() + up * a.sin()) * thick;
            let out = if strands == 1 { up } else { off };
            Node::looking(at(far) + off + up * thick, ahead, out)
        }
        Form::Wheel => {
            // One in nine holds on across it, in four spokes, or in fewer
            // while there are few.
            let inner = all / 9;
            let rim = all - inner;
            let (across, rows) = band(rim, holds);
            let half = rows * long / TAU;
            if n >= rim {
                let m = n - rim;
                let each = (half / long).max(1.0) as usize;
                let spokes = (inner / each).clamp(1, 4);
                let a = TAU * (m % spokes) as f32 / spokes as f32 - g.gone / half;
                let out = Vec3::new(a.cos(), a.sin(), 0.0);
                let r = half * ((m / spokes) as f32 + 0.5) / inner.div_ceil(spokes) as f32;
                let up = Vec3::new(-a.sin(), a.cos(), 0.0);
                return on(Vec3::Y * (half + size) + out * r, out, up);
            }
            let a = TAU * (n / across) as f32 / rows - g.gone / half;
            let z = ((n % across) as f32 - 0.5 * (across - 1) as f32) * wide * 1.05;
            let out = Vec3::new(a.cos(), a.sin(), 0.0);
            on(
                Vec3::new(0.0, half + size, z) + out * half,
                Vec3::new(-a.sin(), a.cos(), 0.0),
                out,
            )
        }
        Form::Tower => {
            // All bear the same, so it is a bell and not a pole.
            let (deep, half) = tower(k, holds);
            // Where it would flare out flatter than half a right angle its
            // rings would lose each other: there it is filled, and is a heap.
            let bears = 0.5 * holds;
            let steep = bears * LONG;
            let half = if half > steep {
                let n = half * TAU / WIDE;
                let full = (n * LONG * WIDE / PI).sqrt().max(steep);
                full * (k * 0.618).fract().sqrt()
            } else {
                half
            };
            let y = (tower(many, holds).0 - deep) * size;
            let a = k * 2.399;
            let top = tower(many, holds).0 * size;
            // It bends the further the higher, but never by much.
            let bends = 0.06 * y * y / top.max(size);
            let sway = Vec3::new((g.time * 0.7).sin(), 0.0, (g.time * 0.53).cos()) * bends;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            on(
                out * half * size + sway + Vec3::Y * (y + size * 0.3),
                Vec3::Y + sway * 0.4,
                out,
            )
        }
        Form::Bridge => {
            let (across, rows) = band(all, holds);
            let t = ((n / across) as f32 + 0.5) / rows;
            let half = rows * long / PI * 1.12;
            let a = PI * t;
            let z = (n % across) as f32 - 0.5 * (across - 1) as f32
                + 0.5 * ((n / across) % 2) as f32
                - 0.25;
            // Wider at its feet.
            let z = z * wide * (0.85 + 0.6 * (a.cos()).powi(4));
            let out = Vec3::new(a.cos(), a.sin() * 0.8, 0.0);
            on(
                Vec3::new(out.x * half, out.y * half + size * 0.4, z),
                Vec3::new(-a.sin(), a.cos(), 0.0),
                out,
            )
        }
        Form::Carpet => {
            let a = k * 2.399;
            let r = (k + 0.5).sqrt() * size * 0.92;
            let wave = 0.35 * (g.time * 2.0 - r / size * 0.6).sin().max(0.0);
            on(
                Vec3::new(a.cos() * r * 1.25, size * wave, a.sin() * r),
                Vec3::X + Vec3::Z * 0.3 * (k * 1.7).sin(),
                Vec3::Y,
            )
        }
        Form::Ball => {
            let y = 1.0 - 2.0 * (k + 0.5) / many;
            let a = k * 2.399;
            let r = (1.0 - y * y).sqrt();
            let out = Vec3::new(a.cos() * r, y, a.sin() * r);
            let half = size * (many / 12.0).sqrt() * (1.0 + 0.03 * (g.time * 1.5).sin());
            // Those below bear it all, so it lies as flat as they need room.
            let foot = (many / holds.max(0.1) * LONG * WIDE / PI).sqrt() * size;
            let sits = (half * half - foot * foot).max(0.0).sqrt();
            let at = out * half + Vec3::Y * sits;
            on(
                at.with_y(at.y.max(0.0) + size * 0.3),
                Vec3::new(-a.sin(), 0.15, a.cos()),
                out,
            )
        }
        Form::Ring => {
            // Heads inward, in rows.
            // In more rows when there are more of them.
            let rows = (all / 24).clamp(1, 4);
            let row = n % rows;
            let a = (k + 0.5 * row as f32) / many * TAU;
            let r = (many / rows as f32).ceil() * wide * 1.25 / TAU + row as f32 * long * 0.80;
            let nods = 0.25 * size * (g.time * 5.0 + k).sin();
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            on(
                out * r + Vec3::Y * (row as f32 * size * 0.35 + nods),
                -out,
                Vec3::Y,
            )
        }
        Form::Stone => {
            // Three cones grown together, the members laid on them as scales;
            // while they are few, one. Each is as large as it has members for.
            let (of, part, foot, own) = if all < 70 {
                (n, many, Vec3::ZERO, 0.0)
            } else {
                match n % 10 {
                    0..6 => (n / 10 * 6 + n % 10, many * 0.6, Vec3::ZERO, 0.0),
                    6..9 => (
                        n / 10 * 3 + n % 10 - 6,
                        many * 0.3,
                        Vec3::new(0.95, 0.0, 0.62),
                        1.0,
                    ),
                    _ => (n / 10, many * 0.1, Vec3::new(-0.72, 0.0, 0.90), 2.0),
                }
            };
            let (half, steep) = cone(part, holds);
            let all_of = cone(if all < 70 { many } else { many * 0.6 }, holds).0;
            let t = ((of as f32 + 0.5) / part).min(1.0);
            let y = 1.0 - (1.0 - t).sqrt();
            let a = k * 2.399 + own;
            let r = half * (1.0 - y).powf(0.9) + 0.20;
            on(
                (foot * all_of + Vec3::new(a.cos() * r, y * half * steep, a.sin() * r)) * size,
                Vec3::Y - Vec3::new(a.cos(), 0.0, a.sin()) * 0.25,
                Vec3::new(a.cos(), 0.25, a.sin()),
            )
        }
        Form::Apart => {
            // Every one has its own way to go, and pauses on it.
            let own = |s: f32| (k * s).sin();
            let a = k * 2.399 + 0.5 * own(3.1);
            let r = 0.35 + 1.9 * (many / 480.0).sqrt() * (0.5 + 0.5 * own(1.37));
            let t = g.time * (0.10 + 0.05 * own(2.3)) + k;
            let to = |t: f32| {
                let goes = t.floor() + (t.fract() * 2.2).min(1.0);
                Vec3::new(a.cos() * r, 0.0, a.sin() * r)
                    + Vec3::new((goes * 2.4).sin(), 0.0, (goes * 3.1).cos()) * 0.45
            };
            on(to(t), to(t + 0.05) - to(t) + Vec3::X * 1e-3, Vec3::Y)
        }
    }
}

/// Its legs are pillars of members, as many abreast as have to bear it.
fn strider(n: usize, all: usize, g: &Ground, size: f32) -> Node {
    let legs = (all as f32 * IN_LEGS) as usize;
    if n < legs && !g.legs.is_empty() {
        let which = n % g.legs.len();
        let step = n / g.legs.len();
        let each = legs.div_ceil(g.legs.len());
        let abreast = (leg(all, g.holds).1.ceil() as usize).max(1);
        let rows = each.div_ceil(abreast);
        // The lowest row is full, since that one bears the rest.
        let (row, side) = (rows - 1 - step / abreast, step % abreast);
        let c = g.legs[which];
        let at = (row as f32 + 0.5) / rows as f32 * (c.len() - 1) as f32;
        let j = (at as usize).min(c.len() - 2);
        let p = c[j].lerp(c[j + 1], at - j as f32);
        let ahead = (c[j + 1] - c[j]).normalize_or(Vec3::NEG_Y);
        let out = ahead.any_orthonormal_vector();
        let a = (side as f32 + 0.5 * (row % 2) as f32) / abreast as f32 * TAU;
        let off = (out * a.cos() + ahead.cross(out) * a.sin()) * size;
        let half = (abreast as f32 * WIDE / TAU).max(0.5);
        return Node::looking(p + off * half, ahead, off);
    }
    let k = n - legs;
    let rest = all - legs;
    // Two mandibles before a head.
    let bites = (rest / 10).clamp(2, 6) * 2;
    if k < bites {
        let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let t = (k / 2) as f32 / (bites / 2 - 1) as f32;
        let node = g.spine[0];
        let at = Vec3::new(
            size * (0.6 + 0.42 * bites as f32 * t),
            -size * 1.5 * t,
            side * size * (0.19 * bites as f32) * (1.0 + 0.5 * (t * PI).sin() - 0.8 * t),
        );
        let ahead = node.turn * Vec3::new(1.0, -0.2, -0.55 * side * t);
        return Node::looking(node.put(at), ahead, node.turn * Vec3::new(0.0, 0.6, side));
    }
    let f = (k - bites) as f32 / (rest - bites) as f32;
    let [up, down, side] = (g.trunk)(f);
    let node = along(g.spine, f);
    let (s, c) = (k as f32 * 2.399).sin_cos();
    let off = Vec3::new(0.0, s * if s > 0.0 { up } else { down }, c * side);
    let out = node.turn * off;
    Node::looking(
        node.at + out,
        node.turn * Vec3::X,
        out.normalize_or(Vec3::Y),
    )
}
