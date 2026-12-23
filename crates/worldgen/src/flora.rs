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
pub const VARIANTS: usize = 5;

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
    /// 0: wood. From 1 to 2: foliage, the fraction telling one tuft from the next.
    pub part: f32,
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
}

impl Shape {
    fn corner(&mut self, at: Vec3, part: f32) -> u16 {
        self.corners.push(Corner {
            at: at.to_array(),
            part,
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

    /// A tuft of foliage: a lump with eight faces, no two alike.
    fn tuft(&mut self, middle: Vec3, turn: Quat, size: Vec3, dice: &mut Dice) {
        let part = 1.0 + dice.roll() * 0.99;
        let tips: Vec<u16> = [
            Vec3::X,
            Vec3::NEG_X,
            Vec3::Y,
            Vec3::NEG_Y,
            Vec3::Z,
            Vec3::NEG_Z,
        ]
        .into_iter()
        .map(|axis| {
            let reach = axis * size * dice.between(0.75, 1.2);
            self.corner(middle + turn * reach, part)
        })
        .collect();
        for x in [0, 1] {
            for y in [2, 3] {
                for z in [4, 5] {
                    self.triangle(tips[x], tips[y], tips[z], middle);
                }
            }
        }
    }

    /// Scales the shape to stand one unit tall, and reports how far it
    /// reaches sideways.
    fn stand_one_unit_tall(&mut self) -> f32 {
        let top = self.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
        let mut reach = 0.0f32;
        for c in &mut self.corners {
            c.at = (Vec3::from(c.at) / top).to_array();
            reach = reach.max(c.at[0].hypot(c.at[2]));
        }
        reach
    }
}

/// The rules of a tree. A growing tip, `X`, is rewritten `rounds` times; in
/// the last round it becomes a tuft of leaves. The turtle reads:
/// `F` a piece of stem; `[` and `]` begin and end a side branch;
/// `&` lean outwards; `/` turn about the stem; `L` a tuft; `B` a bough.
struct Rules {
    start: &'static str,
    tip: &'static str,
    rounds: u32,
    /// Degrees a side branch leans out, least and most.
    lean: (f32, f32),
    /// How much shorter and thinner each branch is than what bears it.
    shorter: f32,
    thinner: f32,
    /// How much the leader shortens with every piece.
    leader: f32,
}

const BROADLEAF: Rules = Rules {
    start: "FX",
    tip: "F[&X]/[&X]/X",
    rounds: 3,
    lean: (32.0, 58.0),
    shorter: 0.74,
    thinner: 0.60,
    leader: 0.86,
};

/// A conifer: whorls of boughs up a straight stem, shorter towards the top.
const CONIFER: Rules = Rules {
    start: "FX",
    tip: "F[&B]/[&B]/[&B]/[&B]/X",
    rounds: 7,
    lean: (96.0, 112.0),
    shorter: 1.0,
    thinner: 0.5,
    leader: 0.84,
};

fn rewrite(rules: &Rules) -> String {
    let mut word = rules.start.to_string();
    for _ in 0..rules.rounds {
        word = word.replace('X', rules.tip);
    }
    word.replace('X', "L")
}

#[derive(Clone, Copy)]
struct Turtle {
    at: Vec3,
    facing: Quat,
    length: f32,
    thick: f32,
}

fn grow(rules: &Rules, dice: &mut Dice) -> Shape {
    let mut shape = Shape::default();
    let mut turtle = Turtle {
        at: Vec3::ZERO,
        facing: Quat::IDENTITY,
        length: 1.0,
        thick: 0.11,
    };
    let mut stack = Vec::new();
    let conifer = rules.tip.contains('B');
    for symbol in rewrite(rules).chars() {
        match symbol {
            'F' => {
                // The stem wanders a little, as wood does.
                let wander = Quat::from_euler(
                    glam::EulerRot::XYZ,
                    dice.between(-0.10, 0.10),
                    0.0,
                    dice.between(-0.10, 0.10),
                );
                if !conifer {
                    turtle.facing *= wander;
                }
                let to = turtle.at + turtle.facing * Vec3::Y * turtle.length;
                let thin = turtle.thick * 0.78;
                let sides = if stack.is_empty() { 5 } else { 3 };
                shape.stem(turtle.at, to, (turtle.thick, thin), sides, 0.0);
                turtle.at = to;
                turtle.thick = thin;
                turtle.length *= rules.leader;
            }
            '[' => {
                stack.push(turtle);
                turtle.length *= rules.shorter;
                turtle.thick *= rules.thinner;
            }
            ']' => turtle = stack.pop().expect("every branch was begun"),
            '&' => {
                let lean = dice.between(rules.lean.0, rules.lean.1).to_radians();
                turtle.facing *= Quat::from_rotation_x(lean);
            }
            '/' => {
                // About a third of a turn for three, a quarter for four, and
                // never quite the same.
                let share = if conifer { 90.0 } else { 137.5 };
                let turn = (share + dice.between(-18.0, 18.0)).to_radians();
                turtle.facing *= Quat::from_rotation_y(turn);
            }
            'L' => {
                let size = Vec3::splat(turtle.length * dice.between(1.2, 1.8));
                let middle = turtle.at + turtle.facing * Vec3::Y * turtle.length * 0.3;
                shape.tuft(middle, turtle.facing, size * Vec3::new(1.0, 0.8, 1.0), dice);
            }
            'B' => {
                // A bough: long, flat, hanging a little.
                let reach = turtle.length * dice.between(1.5, 2.1);
                let middle = turtle.at + turtle.facing * Vec3::Y * reach * 0.5;
                let size = Vec3::new(reach * 0.34, reach * 0.55, reach * 0.16);
                shape.tuft(middle, turtle.facing, size, dice);
            }
            _ => unreachable!("the rules use no other letters"),
        }
    }
    if conifer {
        // The leading shoot.
        let top = turtle.at + Vec3::Y * turtle.length * 1.6;
        shape.stem(turtle.at, top, (turtle.length * 0.5, 0.0), 4, 1.5);
    }
    shape
}

/// The fungal forest's cap: a stem that leans, and a dome with a rim.
fn cap(dice: &mut Dice) -> Shape {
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
    shape
}

/// The same plant, reduced to its outline: a stem, and a few lumps where the
/// full plant has its foliage.
fn simplify(full: &Shape, species: Species, dice: &mut Dice) -> Shape {
    let mut shape = Shape::default();
    let leaves: Vec<Vec3> = full
        .corners
        .iter()
        .filter(|c| c.part >= 1.0)
        .map(|c| Vec3::from(c.at))
        .collect();
    let low = leaves.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    let reach = leaves.iter().map(|p| p.x.hypot(p.z)).fold(0.0, f32::max);
    let stem = if species == Species::Cap { 0.05 } else { 0.035 };
    shape.stem(
        Vec3::ZERO,
        Vec3::Y * (low + 0.08),
        (stem, stem * 0.7),
        3,
        0.0,
    );
    match species {
        Species::Conifer => {
            // Two skirts and a point.
            let mid = low + (1.0 - low) * 0.45;
            shape.stem(
                Vec3::Y * low,
                Vec3::Y * (mid + 0.1),
                (reach, reach * 0.35),
                5,
                1.3,
            );
            shape.stem(Vec3::Y * mid, Vec3::Y, (reach * 0.62, 0.0), 5, 1.7);
        }
        Species::Cap => {
            shape.stem(Vec3::Y * low, Vec3::Y, (reach, 0.0), 6, 1.5);
        }
        Species::Broadleaf => {
            // Lumps at the middles of three sectors of the crown.
            for sector in 0..3 {
                let mine: Vec<Vec3> = leaves
                    .iter()
                    .copied()
                    .filter(|p| {
                        let angle = p.z.atan2(p.x).rem_euclid(std::f32::consts::TAU);
                        (angle / std::f32::consts::TAU * 3.0) as usize % 3 == sector
                    })
                    .collect();
                if mine.is_empty() {
                    continue;
                }
                let middle = mine.iter().sum::<Vec3>() / mine.len() as f32;
                let size = mine
                    .iter()
                    .fold(Vec3::ZERO, |a, p| a.max((*p - middle).abs()));
                shape.tuft(middle, Quat::IDENTITY, size * 0.9, dice);
            }
        }
    }
    shape
}

/// Every shape there is: species after species, `VARIANTS` of each.
pub fn variants() -> Vec<Variant> {
    let mut all = Vec::new();
    for species in [Species::Broadleaf, Species::Conifer, Species::Cap] {
        for variant in 0..VARIANTS as u64 {
            // Shapes belong to the program, not to one world.
            let mut dice = Dice(mix(0xf10a ^ (species as u64) << 8 ^ variant));
            let mut full = match species {
                Species::Broadleaf => grow(&BROADLEAF, &mut dice),
                Species::Conifer => grow(&CONIFER, &mut dice),
                Species::Cap => cap(&mut dice),
            };
            full.stand_one_unit_tall();
            let simple = simplify(&full, species, &mut dice);
            all.push(Variant { full, simple });
        }
    }
    all
}

// ------------------------------------------------------------- placement

/// Metres between candidates, about.
const CELL: f64 = 2.5;
/// Cells within which the stronger candidate wins.
const SPACING: f32 = 1.3;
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
                let tall = match species {
                    Species::Broadleaf => 7.0 + 8.0 * own.lots[2],
                    Species::Conifer => 9.0 + 11.0 * own.lots[2],
                    Species::Cap => 3.0 + 6.0 * own.lots[2] * own.lots[2],
                };
                plants.push(Plant {
                    offset: offset.to_array(),
                    // Where a cover thins out, what stands is smaller.
                    height: tall * (0.65 + 0.35 * amounts[row].min(1.0)),
                    turn: own.lots[3] * std::f32::consts::TAU,
                    shape: (species as usize * VARIANTS + (own.strength as usize >> 3) % VARIANTS)
                        as u16,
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
    fn rules_grow_trees() {
        assert_eq!(rewrite(&BROADLEAF).matches('L').count(), 27);
        let all = variants();
        assert_eq!(all.len(), SPECIES * VARIANTS);
        for (k, v) in all.iter().enumerate() {
            let (full, simple) = (v.full.triangles.len() / 3, v.simple.triangles.len() / 3);
            println!("shape {k}: {full} triangles in full, {simple} simplified");
            assert!(full <= 520 && simple <= 40 && simple < full, "{k}");
            for shape in [&v.full, &v.simple] {
                let top = shape.corners.iter().map(|c| c.at[1]).fold(0.0, f32::max);
                let low = shape.corners.iter().map(|c| c.at[1]).fold(1.0, f32::min);
                // About one unit tall, standing on the ground, with wood and foliage.
                assert!(
                    top > 0.85 && top < 1.08 && low > -0.25 && low < 0.02,
                    "{k}: {low} {top}"
                );
                assert!(shape.corners.iter().any(|c| c.part == 0.0));
                assert!(shape.corners.iter().any(|c| c.part >= 1.0));
                assert!(
                    shape
                        .triangles
                        .iter()
                        .all(|i| (*i as usize) < shape.corners.len())
                );
            }
        }
        // The same every time.
        let again = variants();
        assert_eq!(all[3].full.triangles, again[3].full.triangles);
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
