//! Plants that stand on the ground: where, and of what shape.
//!
//! This follows `docs/flora.md`. Of its plan, this is the first part: the
//! largest layer only (trees, and the caps of the fungal forest), three
//! species, and two of the four forms by distance.
//!
//! **Where.** The processor decides, exactly. Every face of the planet is
//! laid out in fixed cells of about two and a half metres. Each cell holds
//! one candidate, with a place and a strength that follow from the cell
//! alone. A candidate keeps its place if no stronger one lies within the
//! spacing; so plants keep their distance, the result does not depend on any
//! order, and two patches of ground always agree. Whether a candidate that
//! kept its place really stands is then decided by the ground table: by the
//! amount of the cover it belongs to, and for a cover that lies in a band of
//! the lie of the land, only inside that band.
//!
//! **What shape.** A species is a set of rules with ranges. Trees are grown
//! by rewriting rules (L-systems): a growing tip is replaced by a piece of
//! stem, side branches and new tips, a few times over, and a turtle draws
//! the result. A handful of variants of each species is made once; every
//! plant is one of them, turned and scaled by its place.

use crate::cube::PatchId;
use crate::ground::{self, LAYERS, Spread};
use crate::patch::{PATCH_CELLS, SurfacePoint};
use crate::seed::{Subsystem, derive, mix};
use glam::{DVec3, Quat, Vec3};

/// The species there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Broadleaf = 0,
    Conifer = 1,
    Cap = 2,
}

pub const SPECIES: usize = 3;
/// Shapes made in advance for each species.
pub const VARIANTS: usize = 6;
/// Of the broadleaf shapes, the first so many grew in the open.
const OPEN_GROWN: usize = 2;

/// What stands on a row of the ground table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stand {
    Nothing,
    /// Broadleaf where it is warm, conifer where it is cold.
    Trees,
    Caps,
}

/// One corner of a shape. A plant is one unit tall and stands on the origin.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: [f32; 3],
    /// 0: wood. From 1 to 2: a solid mass. From 3 to 4: a card of foliage,
    /// cut out by the leaf texture. The fraction tells one from the next.
    pub part: f32,
    /// Where in the leaf texture, for a card.
    pub on_card: [f32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u16>,
}

/// A variant of a species in its two forms: the full plant for near, and a
/// simplified one with the same outline for the middle distance.
#[derive(Clone, Debug)]
pub struct Variant {
    pub full: Shape,
    pub simple: Shape,
}

/// One plant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    /// Metres from the patch centre, on the ground.
    pub offset: [f32; 3],
    /// Metres tall.
    pub height: f32,
    /// Radians it is turned about its own axis.
    pub turn: f32,
    /// Which shape: species times `VARIANTS`, plus the variant.
    pub shape: u16,
    /// Its row of the ground table, which gives its colours.
    pub row: u8,
    /// Warmth at its height in degrees, and rain: for its colours.
    pub warmth: f32,
    pub rain: f32,
    /// From 0 to 1: tells it from its neighbours.
    pub tint: f32,
}

// ---------------------------------------------------------------- shapes

struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 = mix(self.0.wrapping_add(0x9e37_79b9_7f4a_7c15));
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }

    /// A direction, evenly from all.
    fn direction(&mut self) -> Vec3 {
        loop {
            let v = Vec3::new(
                self.between(-1.0, 1.0),
                self.between(-1.0, 1.0),
                self.between(-1.0, 1.0),
            );
            if v.length_squared() <= 1.0 && v.length_squared() > 1.0e-4 {
                return v.normalize();
            }
        }
    }
}

/// The pictures in the leaf texture: four, two by two.
#[derive(Clone, Copy)]
enum Picture {
    /// Leaves on a twig, the twig's foot at the bottom.
    Spray = 0,
    /// A needled bough, its foot at the bottom.
    Bough = 1,
    /// A whole crown of leaves, for trees in the middle distance.
    Crown = 2,
    /// A whole conifer, likewise.
    Spire = 3,
}

impl Shape {
    fn corner(&mut self, at: Vec3, part: f32) -> u16 {
        self.corners.push(Corner {
            at: at.to_array(),
            part,
            on_card: [0.0; 2],
        });
        (self.corners.len() - 1) as u16
    }

    /// A triangle that faces away from `inside`.
    fn triangle(&mut self, a: u16, b: u16, c: u16, inside: Vec3) {
        let at = |i: u16| Vec3::from(self.corners[i as usize].at);
        let facing = (at(b) - at(a)).cross(at(c) - at(a));
        if facing.dot(at(a) - inside) >= 0.0 {
            self.triangles.extend([a, b, c]);
        } else {
            self.triangles.extend([a, c, b]);
        }
    }

    /// A piece of stem from `a` to `b`, so thick at either end. A thickness
    /// of nothing at `b` closes it to a point.
    fn stem(&mut self, a: Vec3, b: Vec3, thick: (f32, f32), sides: u16, part: f32) {
        let along = (b - a).normalize_or(Vec3::Y);
        let side = along.any_orthonormal_vector();
        let ring = |shape: &mut Shape, at: Vec3, r: f32| -> Vec<u16> {
            (0..sides)
                .map(|k| {
                    let angle = std::f32::consts::TAU * f32::from(k) / f32::from(sides);
                    let out = Quat::from_axis_angle(along, angle) * side;
                    shape.corner(at + out * r, part)
                })
                .collect()
        };
        let low = ring(self, a, thick.0);
        let inside = (a + b) * 0.5;
        if thick.1 <= 0.0 {
            let tip = self.corner(b, part);
            for k in 0..sides as usize {
                self.triangle(low[k], low[(k + 1) % sides as usize], tip, inside);
            }
            return;
        }
        let high = ring(self, b, thick.1);
        for k in 0..sides as usize {
            let next = (k + 1) % sides as usize;
            self.triangle(low[k], low[next], high[next], inside);
            self.triangle(low[k], high[next], high[k], inside);
        }
    }

    /// A limb: one unbroken skin through a row of places, so thick at each.
    /// Rings of corners are carried along the limb without twisting, so that
    /// it has no seams where it bends.
    fn limb(&mut self, places: &[(Vec3, f32)], sides: u16) {
        let mut side = Vec3::X;
        let mut last: Vec<u16> = Vec::new();
        for k in 0..places.len() {
            let before = places[k.saturating_sub(1)].0;
            let after = places[(k + 1).min(places.len() - 1)].0;
            let along = (after - before).normalize_or(Vec3::Y);
            side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
            let (at, thick) = places[k];
            let ring: Vec<u16> = (0..sides)
                .map(|n| {
                    let angle = std::f32::consts::TAU * f32::from(n) / f32::from(sides);
                    let out = Quat::from_axis_angle(along, angle) * side;
                    self.corner(at + out * thick, 0.0)
                })
                .collect();
            if !last.is_empty() {
                let inside = (at + places[k - 1].0) * 0.5;
                for n in 0..sides as usize {
                    let next = (n + 1) % sides as usize;
                    self.triangle(last[n], last[next], ring[next], inside);
                    self.triangle(last[n], ring[next], ring[n], inside);
                }
            }
            last = ring;
        }
    }

    /// A card of foliage: a flat piece showing one picture of the leaf
    /// texture. It starts at `foot`, runs `along`, and is `across` wide;
    /// both give its size too. It is seen from both sides.
    fn card(&mut self, foot: Vec3, along: Vec3, across: Vec3, picture: Picture, dice: &mut Dice) {
        let part = 3.0 + dice.roll() * 0.99;
        let tile = Vec3::new(
            (picture as u32 % 2) as f32,
            (picture as u32 / 2) as f32,
            0.0,
        ) * 0.5;
        // A hair inside its picture, so that the neighbours do not show.
        let (near, far) = (0.006, 0.494);
        let first = self.corners.len() as u16;
        for (x, y) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let at = foot + across * (x - 0.5) + along * y;
            self.corners.push(Corner {
                at: at.to_array(),
                part,
                on_card: [
                    tile.x + near + (far - near) * x,
                    tile.y + near + (far - near) * (1.0 - y),
                ],
            });
        }
        self.triangles
            .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }

    /// Scales the shape to stand one unit tall.
    fn stand_one_unit_tall(&mut self) {
        let top = self.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
        for c in &mut self.corners {
            c.at = (Vec3::from(c.at) / top).to_array();
        }
    }
}

/// How a broadleaf tree stands: where its crown may grow, and how its
/// trunk gets there. The surroundings of a tree are meant to set these:
/// wind presses the crown to one side, neighbours cut it off below.
struct Habit {
    /// Middle and half-widths of the space the crown may fill.
    crown: (Vec3, Vec3),
    /// How far the trunk's top is pushed sideways.
    lean: Vec3,
    /// How much the trunk turns aside at each of its joints, in radians.
    /// A trunk is not one curve: it is grown in pieces of unequal length,
    /// and at every joint it may bend, before it straightens up again.
    bend: f32,
    /// How thick the trunk is for its height. A tree that grew in a forest
    /// is about 70 times as tall as its trunk is wide at breast height; one
    /// that grew in the open is squat, about 40 times.
    stout: f32,
    /// How long a spray of leaves is, in heights of the tree: about two
    /// metres on any tree, so more of the height on a low one.
    spray: f32,
    /// A dead tree: all its branches, and no leaves.
    bare: bool,
}

#[derive(Clone, Copy)]
struct Joint {
    at: Vec3,
    parent: usize,
    /// Half its thickness, from what it carries.
    thick: f32,
    /// How much it carries, and how many branches leave it.
    load: f32,
    children: u32,
}

/// Grows a tree's branches by competition for space (Runions, Lane and
/// Prusinkiewicz, 2007). Points are scattered where the crown may be. In
/// every round, each point pulls on the joint nearest to it; a joint that is
/// pulled puts out a new piece towards the middle of its pulls; points that
/// a branch has reached are used up. Branches so share the space out
/// between them, and none is a copy of another.
fn colonise(habit: &Habit, dice: &mut Dice) -> Vec<Joint> {
    const STEP: f32 = 0.03;
    const REACH: f32 = 0.20;
    const USED: f32 = 0.042;
    let (middle, size) = habit.crown;
    let joint = |at: Vec3, parent: usize| Joint {
        at,
        parent,
        thick: 0.0,
        load: 0.0,
        children: 0,
    };
    // The trunk: grown in pieces of unequal length. At each joint it turns
    // aside a little, now and then a lot, and is drawn back towards the
    // light above and towards where its crown has room.
    let top = middle.y - 0.8 * size.y;
    let mut joints = vec![joint(Vec3::ZERO, 0)];
    let mut heading = (Vec3::Y + habit.lean * 0.6).normalize();
    while joints[joints.len() - 1].at.y < top {
        let here = joints[joints.len() - 1].at;
        let kink = if dice.roll() < 0.15 { 3.0 } else { 1.0 };
        let aside = dice.direction() * Vec3::new(1.0, 0.2, 1.0) * habit.bend * kink;
        let goal = Vec3::new(habit.lean.x, top, habit.lean.z) - here;
        heading = (heading + aside + Vec3::Y * 0.20 + goal.normalize_or_zero() * 0.22).normalize();
        let pieces = (top * dice.between(0.06, 0.17) / STEP).ceil() as usize;
        for _ in 0..pieces {
            let last = joints.len() - 1;
            joints.push(joint(joints[last].at + heading * STEP, last));
        }
    }
    // Where the crown may be: more points towards its outside, where the light is.
    let mut points: Vec<Vec3> = Vec::new();
    while points.len() < 300 {
        let v = dice.direction() * dice.roll().powf(0.4);
        points.push(Vec3::new(habit.lean.x, middle.y, habit.lean.z) + v * size);
    }
    for _ in 0..110 {
        let mut pulls = vec![Vec3::ZERO; joints.len()];
        let mut pulled = false;
        for p in &points {
            let mut nearest = (REACH, usize::MAX);
            for (k, j) in joints.iter().enumerate() {
                let away = j.at.distance(*p);
                if away < nearest.0 {
                    nearest = (away, k);
                }
            }
            if nearest.1 != usize::MAX {
                pulls[nearest.1] += (*p - joints[nearest.1].at).normalize_or_zero();
                pulled = true;
            }
        }
        if !pulled {
            break;
        }
        for k in 0..pulls.len() {
            if pulls[k] == Vec3::ZERO {
                continue;
            }
            // Limbs sag a little under their own weight, and no piece
            // grows quite where it was pulled.
            let astray = dice.direction() * 0.22;
            let towards =
                (pulls[k].normalize_or_zero() + astray - Vec3::Y * 0.06).normalize_or(Vec3::Y);
            let at = joints[k].at + towards * STEP;
            if joints.iter().all(|j| j.at.distance(at) > 0.3 * STEP) {
                joints.push(joint(at, k));
            }
        }
        points.retain(|p| joints.iter().all(|j| j.at.distance(*p) > USED));
    }
    // Every limb is as thick as what it carries: the area of a limb's
    // cut is the areas of its branches added up, as Leonardo noted.
    for k in (1..joints.len()).rev() {
        let own = joints[k].load.max(1.0);
        joints[k].load = own;
        let parent = joints[k].parent;
        joints[parent].load += own;
        joints[parent].children += 1;
    }
    let whole = joints[0].load.max(1.0);
    for j in &mut joints {
        j.thick = habit.stout * (j.load.max(1.0) / whole).sqrt();
    }
    joints
}

fn broadleaf(habit: &Habit, dice: &mut Dice) -> (Shape, Shape) {
    let joints = colonise(habit, dice);
    let mut full = Shape::default();
    let mut simple = Shape::default();
    // The foot of a tree spreads into its roots.
    let flare = |at: Vec3| 1.0 + 1.0 * (-at.y / 0.022).exp();
    let thinnest = habit.stout * if habit.bare { 0.16 } else { 0.29 };
    let mut branches: Vec<Vec<usize>> = vec![Vec::new(); joints.len()];
    for k in 1..joints.len() {
        branches[joints[k].parent].push(k);
    }
    // From further off, only the trunk: in two pieces, so that it keeps its lean.
    let mut fork = 0;
    while let [next] = branches[fork][..] {
        fork = next;
    }
    let half = joints[fork / 2];
    let foot = joints[0].thick * 1.8;
    simple.stem(Vec3::ZERO, half.at, (foot, half.thick), 4, 0.0);
    simple.stem(
        half.at,
        joints[fork].at,
        (half.thick, joints[fork].thick),
        4,
        0.0,
    );
    // Limbs: from each fork to the next, one unbroken skin, with a ring
    // of corners wherever it bends and at least at every third joint.
    let mut starts = vec![0usize];
    let mut tips: Vec<(Vec3, Vec3)> = Vec::new();
    while let Some(start) = starts.pop() {
        for &first in &branches[start] {
            let mut run = vec![start, first];
            while let [next] = branches[*run.last().expect("a run has joints")][..] {
                run.push(next);
            }
            let end = *run.last().expect("a run has joints");
            let mut places = vec![(
                joints[start].at,
                joints[start].thick * flare(joints[start].at),
            )];
            let mut heading = (joints[first].at - joints[start].at).normalize_or(Vec3::Y);
            let mut since = 0;
            for pair in run.windows(2).skip(1) {
                let (here, next) = (joints[pair[0]], joints[pair[1]]);
                let turned = (next.at - here.at).normalize_or(heading);
                since += 1;
                if here.thick < thinnest {
                    break;
                }
                if since >= 3 || turned.dot(heading) < 0.94 {
                    places.push((here.at, here.thick * flare(here.at)));
                    heading = turned;
                    since = 0;
                }
            }
            if joints[end].thick >= thinnest {
                places.push((joints[end].at, joints[end].thick * flare(joints[end].at)));
            }
            if places.len() >= 2 {
                let sides = if joints[start].thick > 0.7 * habit.stout {
                    6
                } else if joints[start].thick > 0.4 * habit.stout {
                    4
                } else {
                    3
                };
                full.limb(&places, sides);
            }
            if branches[end].is_empty() {
                let before = joints[joints[end].parent].at;
                tips.push((
                    joints[end].at,
                    (joints[end].at - before).normalize_or(Vec3::Y),
                ));
            }
            starts.push(end);
        }
    }
    if habit.bare {
        return (full, simple);
    }
    // Foliage: sprays of leaves at the ends of twigs, not closer together
    // than they need to be. Each is two cards: one lying, as the leaves of a
    // layer do, and one standing, so that the crown has body from the side.
    let (middle, size) = habit.crown;
    let heart = Vec3::new(habit.lean.x, middle.y, habit.lean.z);
    let mut hung: Vec<Vec3> = Vec::new();
    for (at, heading) in tips {
        if hung.iter().any(|h| h.distance(at) < 0.5 * habit.spray) {
            continue;
        }
        hung.push(at);
        let out = (at - heart).normalize_or(heading);
        let length = habit.spray * dice.between(0.8, 1.2);
        let lying = (out * Vec3::new(1.0, 0.25, 1.0)).normalize_or(Vec3::X);
        let side = lying.cross(Vec3::Y).normalize_or(Vec3::Z);
        let tilt = Quat::from_axis_angle(lying, dice.between(-0.35, 0.35));
        full.card(
            at - lying * length * 0.35,
            lying * length,
            tilt * side * length,
            Picture::Spray,
            dice,
        );
        let rising = (out + Vec3::Y * dice.between(0.5, 1.1)).normalize();
        let flat = rising.cross(dice.direction()).normalize_or(Vec3::X);
        full.card(
            at - rising * length * 0.3,
            rising * length * 0.9,
            flat * length * 0.9,
            Picture::Spray,
            dice,
        );
    }
    // From further off: three large cards that show a whole crown each.
    let wide = size.x.max(size.z) * 2.5;
    let foot = heart - Vec3::Y * size.y * 1.25;
    let turn = dice.between(0.0, 3.0);
    for k in 0..2 {
        let across = Quat::from_rotation_y(turn + 1.57 * k as f32) * Vec3::X;
        simple.card(
            foot,
            Vec3::Y * size.y * 2.6,
            across * wide,
            Picture::Crown,
            dice,
        );
    }
    simple.card(
        heart - Vec3::Z * wide * 0.5,
        Vec3::Z * wide,
        Vec3::X * wide,
        Picture::Crown,
        dice,
    );
    (full, simple)
}

/// A conifer: a straight stem with whorls of boughs that are shorter and
/// rise more towards the top.
fn conifer(dice: &mut Dice) -> (Shape, Shape) {
    let mut full = Shape::default();
    let mut simple = Shape::default();
    let lean = Vec3::new(dice.between(-0.04, 0.04), 0.0, dice.between(-0.04, 0.04));
    let at = |h: f32| Vec3::Y * h + lean * h * h;
    let thick = dice.between(0.0085, 0.0105);
    for k in 0..4 {
        let (a, b) = (k as f32 * 0.25, (k + 1) as f32 * 0.25);
        let taper = |h: f32| thick * (1.02 - h) * (1.0 + 1.0 * (-h / 0.022).exp());
        full.stem(at(a), at(b), (taper(a), taper(b)), 5, 0.0);
    }
    simple.stem(at(0.0), at(0.5), (thick * 1.6, thick * 0.6), 3, 0.0);
    let bare_below = dice.between(0.22, 0.50);
    let whorls = 11;
    let widest = dice.between(0.13, 0.18);
    for w in 0..whorls {
        let t = w as f32 / (whorls - 1) as f32;
        let height = bare_below + (0.93 - bare_below) * t;
        let reach = widest * (1.0 - t).powf(0.75) + 0.05;
        let boughs = if t > 0.7 { 4 } else { 5 };
        let turn = dice.between(0.0, std::f32::consts::TAU);
        for b in 0..boughs {
            let angle =
                turn + std::f32::consts::TAU * b as f32 / boughs as f32 + dice.between(-0.25, 0.25);
            let out = Vec3::new(angle.cos(), 0.0, angle.sin());
            // Low boughs hang, high ones rise.
            let droop = dice.between(0.15, 0.45) - 0.55 * t;
            let along = (out - Vec3::Y * droop).normalize() * reach * dice.between(0.85, 1.15);
            let across = out.cross(Vec3::Y) * reach * 0.62;
            let tilt = Quat::from_axis_angle(out, dice.between(-0.3, 0.3));
            full.card(at(height), along, tilt * across, Picture::Bough, dice);
        }
    }
    // The leading shoot, as two crossed cards.
    for k in 0..2 {
        let across = Quat::from_rotation_y(0.4 + 1.57 * k as f32) * Vec3::X * 0.16;
        full.card(at(0.80), Vec3::Y * 0.21, across, Picture::Bough, dice);
    }
    for k in 0..2 {
        let across = Quat::from_rotation_y(0.9 + 1.57 * k as f32) * Vec3::X * (widest * 2.3);
        simple.card(
            at(bare_below * 0.6),
            Vec3::Y * (1.0 - bare_below * 0.6),
            across,
            Picture::Spire,
            dice,
        );
    }
    (full, simple)
}

/// The fungal forest's cap: a stem that leans, and a dome with a rim.
fn cap(dice: &mut Dice) -> (Shape, Shape) {
    let mut shape = Shape::default();
    let lean = Vec3::new(dice.between(-0.12, 0.12), 0.0, dice.between(-0.12, 0.12));
    let neck = Vec3::new(0.0, 0.42, 0.0) + lean * 0.5;
    let head = Vec3::new(0.0, 0.78, 0.0) + lean;
    let thick = dice.between(0.045, 0.07);
    shape.stem(Vec3::ZERO, neck, (thick * 1.5, thick), 5, 0.0);
    shape.stem(neck, head, (thick, thick * 0.9), 5, 0.0);
    // The dome, as three rings and a crown.
    let wide = dice.between(0.36, 0.52);
    let part = 1.0 + dice.roll() * 0.99;
    let sides = 7u16;
    let rings = [(wide, -0.05), (wide * 0.86, 0.07), (wide * 0.50, 0.17)];
    let mut last: Vec<u16> = Vec::new();
    let mut rim: Vec<u16> = Vec::new();
    let inside = head + Vec3::Y * 0.05;
    for (r, lift) in rings {
        let ring: Vec<u16> = (0..sides)
            .map(|k| {
                let angle = std::f32::consts::TAU * f32::from(k) / f32::from(sides);
                let wobble = dice.between(0.9, 1.1);
                let out = Vec3::new(angle.cos(), 0.0, angle.sin()) * r * wobble;
                shape.corner(head + out + Vec3::Y * lift, part)
            })
            .collect();
        for k in 0..sides as usize {
            let next = (k + 1) % sides as usize;
            if !last.is_empty() {
                shape.triangle(last[k], last[next], ring[next], inside);
                shape.triangle(last[k], ring[next], ring[k], inside);
            }
        }
        if rim.is_empty() {
            rim.clone_from(&ring);
        }
        last = ring;
    }
    let crown = shape.corner(head + Vec3::Y * 0.22, part);
    for k in 0..sides as usize {
        shape.triangle(last[k], last[(k + 1) % sides as usize], crown, inside);
    }
    // The underside, darker: it counts as wood.
    let under = shape.corner(head - Vec3::Y * 0.01, 0.0);
    for k in 0..sides as usize {
        shape.triangle(rim[k], rim[(k + 1) % sides as usize], under, inside);
    }
    // From further off: a stem and a pointed hat.
    let mut simple = Shape::default();
    simple.stem(Vec3::ZERO, head, (thick * 1.4, thick), 3, 0.0);
    simple.stem(
        head - Vec3::Y * 0.05,
        head + Vec3::Y * 0.22,
        (wide, 0.0),
        6,
        1.5,
    );
    (shape, simple)
}

/// Every shape there is: species after species, `VARIANTS` of each. Of the
/// broadleaf trees, the last is a dead one.
pub fn variants() -> Vec<Variant> {
    let mut all = Vec::new();
    for species in [Species::Broadleaf, Species::Conifer, Species::Cap] {
        for variant in 0..VARIANTS {
            // Shapes belong to the program, not to one world.
            let mut dice = Dice(mix(0xf10a ^ (species as u64) << 8 ^ variant as u64));
            let (mut full, mut simple) = match species {
                Species::Broadleaf => {
                    // The first two grew in the open: squat, with a wide
                    // crown on long limbs. The others grew in a forest:
                    // tall, slender, bare below, the crown high and narrow.
                    let open = variant < OPEN_GROWN;
                    let (wide, deep, middle) = if open {
                        (dice.between(0.34, 0.44), dice.between(0.15, 0.22), 0.74)
                    } else {
                        (dice.between(0.15, 0.21), dice.between(0.15, 0.20), 0.82)
                    };
                    let turn = dice.between(0.0, std::f32::consts::TAU);
                    let reach = if open {
                        dice.between(0.04, 0.18)
                    } else {
                        dice.between(0.01, 0.07)
                    };
                    let habit = Habit {
                        crown: (
                            Vec3::Y * middle,
                            Vec3::new(wide, deep, wide * dice.between(0.8, 1.0)),
                        ),
                        lean: Vec3::new(turn.cos(), 0.0, turn.sin()) * reach,
                        bend: if open {
                            dice.between(0.12, 0.22)
                        } else {
                            dice.between(0.06, 0.14)
                        },
                        // Half the trunk's width over its height: 1 in 80
                        // in the open, 1 in 130 in a forest.
                        stout: if open { 1.0 / 80.0 } else { 1.0 / 130.0 },
                        spray: if open { 0.16 } else { 0.085 },
                        bare: variant == VARIANTS - 1,
                    };
                    broadleaf(&habit, &mut dice)
                }
                Species::Conifer => conifer(&mut dice),
                Species::Cap => cap(&mut dice),
            };
            full.stand_one_unit_tall();
            simple.stand_one_unit_tall();
            all.push(Variant { full, simple });
        }
    }
    all
}

/// Pixels along one side of the leaf texture, which holds four pictures.
pub const LEAF_TEXTURE: u32 = 128;

/// The leaf texture, drawn by rule: its full size and three smaller ones
/// for far away, each as rows of pixels with red, green, blue (how light
/// that spot of a leaf is) and how solid it is.
pub fn leaf_texture() -> Vec<Vec<u8>> {
    const N: usize = LEAF_TEXTURE as usize;
    const T: usize = N / 2;
    let mut shade = vec![0.0f32; N * N];
    let mut solid = vec![0.0f32; N * N];
    // One leaf: a pointed oval from `foot` towards `tip`, with a dark rib.
    let mut leaf =
        |tile: (usize, usize), foot: (f32, f32), tip: (f32, f32), wide: f32, light: f32| {
            let (dx, dy) = (tip.0 - foot.0, tip.1 - foot.1);
            let long = (dx * dx + dy * dy).sqrt().max(1.0e-3);
            for y in 0..T {
                for x in 0..T {
                    let (px, py) = (
                        (x as f32 + 0.5) / T as f32 - foot.0,
                        (y as f32 + 0.5) / T as f32 - foot.1,
                    );
                    let along = (px * dx + py * dy) / (long * long);
                    let off = (px * dy - py * dx).abs() / long;
                    if !(0.0..=1.0).contains(&along)
                        || off
                            > wide
                                * (4.0 * along * (1.0 - along)).sqrt().min(1.0)
                                * (1.25 - 0.5 * along)
                    {
                        continue;
                    }
                    // The picture's top row is the far end of the card.
                    let at = (tile.1 * T + (T - 1 - y)) * N + tile.0 * T + x;
                    solid[at] = 1.0;
                    shade[at] =
                        light * (0.72 + 0.28 * along) * if off < 0.012 { 0.72 } else { 1.0 };
                }
            }
        };
    let mut dice = Dice(0x1eaf);
    // Leaves on a twig: side shoots up the twig, each with a few leaves;
    // the twig's foot at the bottom.
    for k in 0..10 {
        let h = 0.05 + 0.088 * k as f32;
        for side in [-1.0f32, 1.0] {
            let lift = dice.between(0.07, 0.14);
            let out = side * dice.between(0.24, 0.40) * (1.0 - 0.5 * (k as f32 / 9.0));
            let (foot, tip) = ((0.5, h), (0.5 + out, h + lift));
            for n in 1..=3 {
                let f = n as f32 / 3.0 * 0.8;
                let at = (foot.0 + (tip.0 - foot.0) * f, foot.1 + (tip.1 - foot.1) * f);
                let turn = dice.between(0.2, 1.1);
                let to = (at.0 + side * 0.11 * turn.sin(), at.1 + 0.11 * turn.cos());
                leaf((0, 0), at, to, 0.045, dice.between(0.74, 1.0));
            }
            leaf((0, 0), foot, tip, 0.01, 0.5);
        }
    }
    leaf((0, 0), (0.5, 0.0), (0.5, 0.95), 0.012, 0.45);
    // A needled bough: twigs off a stem, each a narrow blade, closer and
    // shorter towards the tip.
    for k in 0..15 {
        let h = 0.03 + 0.062 * k as f32;
        for side in [-1.0f32, 1.0] {
            let out = side * (0.40 * (1.0 - h * 0.85) + 0.03) * dice.between(0.8, 1.05);
            leaf(
                (1, 0),
                (0.5, h),
                (0.5 + out, h + 0.10 + 0.06 * dice.roll()),
                0.036,
                dice.between(0.7, 1.0),
            );
        }
    }
    leaf((1, 0), (0.5, 0.0), (0.5, 0.99), 0.022, 0.6);
    // A whole crown: many leaves in a rough oval, thinner at the rim.
    for _ in 0..150 {
        let (a, r) = (dice.between(0.0, std::f32::consts::TAU), dice.roll().sqrt());
        let (cx, cy) = (0.5 + 0.44 * r * a.cos(), 0.55 + 0.40 * r * a.sin());
        if cy < 0.10 + 0.5 * (cx - 0.5).abs() {
            continue;
        }
        let turn = dice.between(0.0, std::f32::consts::TAU);
        leaf(
            (0, 1),
            (cx, cy),
            (cx + 0.085 * turn.cos(), cy + 0.085 * turn.sin()),
            0.05,
            (0.62 + 0.5 * cy).min(1.0) * dice.between(0.85, 1.0),
        );
    }
    // A whole conifer: tiers of hanging boughs, narrowing to the top.
    for tier in 0..11 {
        let h = 0.04 + 0.085 * tier as f32;
        let reach = 0.44 * (1.0 - h * 0.95) + 0.02;
        for side in [-1.0f32, 1.0] {
            for part in 0..3 {
                let f = (part as f32 + 1.0) / 3.0;
                leaf(
                    (1, 1),
                    (0.5, h + 0.05),
                    (0.5 + side * reach * f, h - 0.03 + 0.03 * dice.roll()),
                    0.05,
                    dice.between(0.65, 1.0) * (0.7 + 0.3 * h),
                );
            }
        }
    }
    leaf((1, 1), (0.5, 0.0), (0.5, 0.99), 0.03, 0.55);

    // Smaller copies for far away. A leaf that is half there still counts,
    // or crowns would thin out with distance.
    let mut sizes = Vec::new();
    let (mut size, mut shade, mut solid) = (N, shade, solid);
    for _ in 0..4 {
        let mut bytes = Vec::with_capacity(size * size * 4);
        for k in 0..size * size {
            let light = (shade[k] / solid[k].max(1.0e-3)).clamp(0.0, 1.0);
            let level = (light * 255.0) as u8;
            bytes.extend([level, level, level, (solid[k].min(1.0) * 255.0) as u8]);
        }
        sizes.push(bytes);
        let half = size / 2;
        let mut next = (vec![0.0f32; half * half], vec![0.0f32; half * half]);
        for y in 0..half {
            for x in 0..half {
                let four =
                    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| (2 * y + j) * size + 2 * x + i);
                next.0[y * half + x] = four.iter().map(|k| shade[*k]).sum::<f32>() / 4.0 * 1.35;
                next.1[y * half + x] = four.iter().map(|k| solid[*k]).sum::<f32>() / 4.0 * 1.35;
            }
        }
        (size, shade, solid) = (half, next.0, next.1);
    }
    sizes
}

// ------------------------------------------------------------- placement

/// Metres: the tallest a broadleaf tree and a conifer of these kinds grow,
/// on the best ground. As tall beeches and spruces do.
const TALLEST_BROADLEAF: f32 = 34.0;
const TALLEST_CONIFER: f32 = 44.0;
/// Metres between candidates, about.
const CELL: f64 = 2.5;
/// Cells within which the stronger candidate wins.
const SPACING: f32 = 1.6;
/// A patch carries plants if it is at most so many cells wide.
const WIDEST: u32 = 64;
/// Up to this width in cells, plants are drawn in full.
pub const FULL_WITHIN: u32 = 32;

/// The level at which a face's patches are one cell wide.
fn cell_level(radius: f64) -> u8 {
    (std::f64::consts::FRAC_PI_2 * radius / CELL).log2().ceil() as u8
}

/// How many cells wide a patch is, if it carries plants.
pub fn cells_across(radius: f64, id: PatchId) -> Option<u32> {
    let level = cell_level(radius);
    let wide = 1u32.checked_shl(u32::from(level.checked_sub(id.level)?))?;
    (wide <= WIDEST).then_some(wide)
}

/// Metres across the widest patch that carries plants.
pub fn widest_patch(radius: f64) -> f64 {
    let cell = std::f64::consts::FRAC_PI_2 * radius / (1u64 << cell_level(radius)) as f64;
    cell * f64::from(WIDEST)
}

/// What a cell's candidate is like. All of it follows from the cell.
struct Candidate {
    /// Where in its cell, from 0 to 1 each way.
    at: (f32, f32),
    strength: u32,
    /// Numbers from 0 to 1 for what else is decided by chance.
    lots: [f32; 4],
}

fn candidate(seed: u64, face: u64, x: i64, y: i64) -> Candidate {
    let h = mix(seed
        ^ face.wrapping_mul(0xa24b_aed4_963e_e407)
        ^ mix(x as u64)
        ^ mix(y as u64).rotate_left(21));
    let part = |n: u32| ((mix(h ^ u64::from(n)) >> 40) as f32) / (1u64 << 24) as f32;
    Candidate {
        at: (0.15 + 0.7 * part(1), 0.15 + 0.7 * part(2)),
        strength: (h >> 32) as u32,
        lots: [part(3), part(4), part(5), part(6)],
    }
}

/// The plants that stand on a patch, given its ground. `points` are the
/// patch's rows of `PATCH_CELLS + 1` points.
pub fn stand(
    seed: u64,
    radius: f64,
    id: PatchId,
    center: DVec3,
    points: &[SurfacePoint],
) -> Vec<Plant> {
    let Some(wide) = cells_across(radius, id) else {
        return Vec::new();
    };
    let seed = derive(seed, Subsystem::Flora, 0);
    let (wide, n) = (i64::from(wide), PATCH_CELLS as usize);
    let (x0, y0) = (i64::from(id.x) * wide, i64::from(id.y) * wide);
    let face = id.face as u64;
    // Candidates of this patch and of a margin around it, wide enough for
    // the spacing.
    const MARGIN: i64 = 2;
    let side = (wide + 2 * MARGIN) as usize;
    let all: Vec<Candidate> = (0..side * side)
        .map(|k| {
            let (i, j) = ((k % side) as i64 - MARGIN, (k / side) as i64 - MARGIN);
            candidate(seed, face, x0 + i, y0 + j)
        })
        .collect();
    let at = |i: i64, j: i64| &all[((j + MARGIN) as usize) * side + (i + MARGIN) as usize];

    let rows: Vec<usize> = (0..LAYERS.len())
        .filter(|r| LAYERS[*r].stand != Stand::Nothing)
        .collect();
    let mut plants = Vec::new();
    for j in 0..wide {
        for i in 0..wide {
            let own = at(i, j);
            let (px, py) = (i as f32 + own.at.0, j as f32 + own.at.1);
            // It keeps its place if no stronger candidate is too close.
            let mut kept = true;
            'near: for dj in -MARGIN..=MARGIN {
                for di in -MARGIN..=MARGIN {
                    if (di, dj) == (0, 0) {
                        continue;
                    }
                    let other = at(i + di, j + dj);
                    let (ox, oy) = ((i + di) as f32 + other.at.0, (j + dj) as f32 + other.at.1);
                    let apart = ((ox - px) * (ox - px) + (oy - py) * (oy - py)).sqrt();
                    if apart < SPACING && other.strength > own.strength {
                        kept = false;
                        break 'near;
                    }
                }
            }
            if !kept {
                continue;
            }
            // The ground there, between the patch's own points.
            let (gx, gy) = (px / wide as f32 * n as f32, py / wide as f32 * n as f32);
            let (cx, cy) = ((gx as usize).min(n - 1), (gy as usize).min(n - 1));
            let (fx, fy) = (gx - cx as f32, gy - cy as f32);
            let corner = |a: usize, b: usize| &points[(cy + b) * (n + 1) + cx + a];
            let blend = |of: &dyn Fn(&SurfacePoint) -> f32| {
                let low = of(corner(0, 0)) * (1.0 - fx) + of(corner(1, 0)) * fx;
                let high = of(corner(0, 1)) * (1.0 - fx) + of(corner(1, 1)) * fx;
                low * (1.0 - fy) + high * fy
            };
            let height = blend(&|p| p.height);
            if height < 1.0 {
                continue;
            }
            let offset = Vec3::new(
                blend(&|p| p.offset[0]),
                blend(&|p| p.offset[1]),
                blend(&|p| p.offset[2]),
            );
            let facing = Vec3::new(
                blend(&|p| p.normal[0]),
                blend(&|p| p.normal[1]),
                blend(&|p| p.normal[2]),
            );
            let up = (center + offset.as_dvec3()).normalize().as_vec3();
            let slope = 1.0 - facing.normalize_or(up).dot(up).clamp(0.0, 1.0);
            let steep = ((slope - 0.05) / 0.15).clamp(0.0, 1.0);
            let climate = crate::biome::Climate {
                warmth: blend(&|p| p.climate[0]) - height.max(0.0) * 0.0065,
                rain: blend(&|p| p.climate[1]),
                strange: blend(&|p| p.climate[2]),
                crystal: blend(&|p| p.climate[3]),
                pocket: blend(&|p| p.climate[4]),
                kind: blend(&|p| p.climate[5]),
            };
            let amounts = ground::amounts(climate, height, steep);
            // Where on the planet, repeating as the drawing code's patterns do.
            let place = (center + offset.as_dvec3())
                .rem_euclid(DVec3::splat(1024.0))
                .as_vec3();
            let bands = ground::bands(&amounts);
            let lie = ground::lie_of_the_land(place);
            // Which cover's plant this is, if any: each takes its share of the lot.
            let mut lot = own.lots[0];
            for &row in &rows {
                let layer = &LAYERS[row];
                let share = match layer.spread {
                    Spread::Single => amounts[row],
                    Spread::Patches => {
                        let (start, width) = bands[row];
                        if lie >= start && lie <= start + width {
                            layer.fill
                        } else {
                            0.0
                        }
                    }
                };
                if lot >= share {
                    lot -= share;
                    continue;
                }
                let species = match layer.stand {
                    Stand::Caps => Species::Cap,
                    // Conifers take over as it gets cold, a few at first.
                    _ if climate.warmth + 6.0 * (own.lots[1] - 0.5) < 5.0 => Species::Conifer,
                    _ => Species::Broadleaf,
                };
                // How the tree grew: in the open where its cover is thin,
                // in a forest where it is thick. Of the broadleaf shapes
                // the last is a dead tree, and rare.
                let pick = own.strength as usize >> 3;
                let open = amounts[row] < 0.55;
                let variant = match species {
                    Species::Broadleaf if own.lots[1] < 0.04 => VARIANTS - 1,
                    Species::Broadleaf if open => pick % OPEN_GROWN,
                    Species::Broadleaf => OPEN_GROWN + pick % (VARIANTS - 1 - OPEN_GROWN),
                    _ => pick % VARIANTS,
                };
                // No tree grows taller than its kind can, and that only
                // where it is warm and wet enough. Trees in the open stay
                // lower. Most are not full-grown.
                let site = (0.6 + 0.4 * ((climate.rain - 0.4) / 0.5).clamp(0.0, 1.0))
                    * ((climate.warmth + 6.0) / 16.0).clamp(0.45, 1.0);
                let grown = 0.55 + 0.45 * own.lots[2];
                let tall = match species {
                    Species::Broadleaf if open => 0.5 * TALLEST_BROADLEAF * site * grown,
                    Species::Broadleaf => TALLEST_BROADLEAF * site * grown,
                    Species::Conifer => TALLEST_CONIFER * site * grown,
                    Species::Cap => 3.0 + 6.0 * own.lots[2] * own.lots[2],
                };
                plants.push(Plant {
                    offset: offset.to_array(),
                    height: tall,
                    turn: own.lots[3] * std::f32::consts::TAU,
                    shape: (species as usize * VARIANTS + variant) as u16,
                    row: row as u8,
                    warmth: climate.warmth,
                    rain: climate.rain,
                    tint: own.lots[1],
                });
                break;
            }
        }
    }
    plants.sort_by_key(|p| p.shape);
    plants
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::PatchData;
    use crate::terrain::Planet;

    #[test]
    fn trees_are_grown_whole_and_within_budget() {
        let all = variants();
        assert_eq!(all.len(), SPECIES * VARIANTS);
        for (k, v) in all.iter().enumerate() {
            let (full, simple) = (v.full.triangles.len() / 3, v.simple.triangles.len() / 3);
            println!("shape {k}: {full} triangles in full, {simple} simplified");
            assert!(full <= 760 && simple <= 60 && simple < full, "{k}");
            for shape in [&v.full, &v.simple] {
                let top = shape.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
                let low = shape.corners.iter().map(|c| c.at[1]).fold(1.0, f32::min);
                // One unit tall, standing on the ground, with wood.
                assert!(
                    (top - 1.0).abs() < 1.0e-3 && low > -0.25 && low < 0.02,
                    "{k}: {low} {top}"
                );
                assert!(shape.corners.iter().any(|c| c.part == 0.0));
                assert!(
                    shape
                        .triangles
                        .iter()
                        .all(|i| (*i as usize) < shape.corners.len())
                );
            }
            // All have foliage but the dead tree.
            let leafy = v.full.corners.iter().any(|c| c.part >= 1.0);
            assert_eq!(leafy, k != VARIANTS - 1, "{k}");
        }
        // The same every time.
        let again = variants();
        assert_eq!(all[3].full.triangles, again[3].full.triangles);
    }

    #[test]
    fn branches_share_the_space_out() {
        let mut dice = Dice(7);
        let habit = Habit {
            crown: (Vec3::Y * 0.75, Vec3::new(0.4, 0.2, 0.4)),
            lean: Vec3::new(0.1, 0.0, 0.0),
            bend: 0.08,
            stout: 0.011,
            spray: 0.1,
            bare: false,
        };
        let joints = colonise(&habit, &mut dice);
        let tips = joints.iter().filter(|j| j.children == 0).count();
        println!(
            "{} joints, {tips} tips, trunk {:.3} thick at the foot",
            joints.len(),
            joints[0].thick
        );
        assert!(joints.len() > 120 && tips > 25);
        for (k, j) in joints.iter().enumerate().skip(1) {
            // One tree: every joint hangs on an earlier one, a step away.
            assert!(j.parent < k);
            let step = j.at.distance(joints[j.parent].at);
            assert!(step > 0.008 && step < 0.05, "{step}");
            // Thinner than what bears it, or as thick.
            assert!(j.thick <= joints[j.parent].thick + 1.0e-6);
        }
        // The crown is filled on all sides of its middle.
        let middle = habit.crown.0 + habit.lean;
        for side in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            assert!(
                joints.iter().any(|j| (j.at - middle).dot(side) > 0.2),
                "{side}"
            );
        }
    }

    #[test]
    fn the_leaf_texture_has_four_pictures() {
        let sizes = leaf_texture();
        assert_eq!(sizes.len(), 4);
        let n = LEAF_TEXTURE as usize;
        assert_eq!(sizes[0].len(), n * n * 4);
        assert_eq!(sizes[3].len(), (n / 8) * (n / 8) * 4);
        for (tx, ty) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let mut solid = 0;
            for y in 0..n / 2 {
                for x in 0..n / 2 {
                    if sizes[0][((ty * n / 2 + y) * n + tx * n / 2 + x) * 4 + 3] > 127 {
                        solid += 1;
                    }
                }
            }
            let share = solid as f32 / (n * n / 4) as f32;
            println!("picture {tx},{ty}: {:.0}% leaf", share * 100.0);
            // Leaves with sky between them: neither empty nor a solid block.
            assert!(share > 0.12 && share < 0.75, "{share}");
        }
    }

    fn forest() -> (Planet, DVec3) {
        let planet = Planet::new(1, 6_371_000.0, 0.0, 9.81);
        (planet, DVec3::new(0.40318, 0.86938, 0.28569).normalize())
    }

    #[test]
    fn plants_keep_their_distance_and_patches_agree() {
        let (planet, d) = forest();
        let level = cell_level(planet.radius) - 5;
        let id = PatchId::containing(d, level);
        let began = std::time::Instant::now();
        let patch = PatchData::generate(&planet, id);
        let whole = began.elapsed().as_secs_f64() * 1000.0;
        let began = std::time::Instant::now();
        let again = stand(planet.seed, planet.radius, id, patch.center, &patch.points);
        let plants = began.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(again, patch.plants);
        println!("making the patch took {whole:.1} ms, of which its plants {plants:.2} ms");
        println!(
            "{} plants on a patch {} cells wide",
            patch.plants.len(),
            cells_across(planet.radius, id).unwrap()
        );
        assert!(patch.plants.len() > 20, "{}", patch.plants.len());
        let place = |p: &PatchData, plant: &Plant| p.center + Vec3::from(plant.offset).as_dvec3();
        let mut nearest = f64::MAX;
        for a in &patch.plants {
            for b in &patch.plants {
                if a != b {
                    nearest = nearest.min(place(&patch, a).distance(place(&patch, b)));
                }
            }
        }
        println!("the two closest stand {nearest:.2} m apart");
        assert!(nearest > 0.8 * CELL * f64::from(SPACING), "{nearest}");

        // The four patches of the next finer level hold the same plants, at
        // the same places within a hand's breadth, except where the finer
        // ground decides otherwise at the edge of a cover.
        let finer: Vec<PatchData> = id
            .children()
            .into_iter()
            .map(|c| PatchData::generate(&planet, c))
            .collect();
        let mut found = 0;
        for a in &patch.plants {
            let at = place(&patch, a);
            if finer.iter().any(|f| {
                f.plants
                    .iter()
                    .any(|b| place(f, b).distance(at) < 0.5 && b.shape == a.shape)
            }) {
                found += 1;
            }
        }
        let children: usize = finer.iter().map(|f| f.plants.len()).sum();
        println!(
            "{found} of {} found again among the {children} plants of the four finer patches",
            patch.plants.len()
        );
        assert!(found * 10 >= patch.plants.len() * 9);
        assert!(children.abs_diff(patch.plants.len()) * 10 <= patch.plants.len());
    }

    #[test]
    fn coarse_ground_carries_no_plants() {
        let (planet, d) = forest();
        let level = cell_level(planet.radius) - 8;
        assert!(
            PatchData::generate(&planet, PatchId::containing(d, level))
                .plants
                .is_empty()
        );
    }
}
