//! Dead wood, where it lies and what it is put together of.
//!
//! A wood is not only what stands. Trees die standing and break, or the wind
//! lays them over with their roots, and what falls lies for a lifetime: first
//! propped on its own limbs, then settling under moss, then coming apart. The
//! pieces are in `flora/dead.rs`; here they are laid together, each place its
//! own way, so that no two places look alike:
//!
//! - one trunk, with the stump it broke from, or with its roots on their edge;
//! - a stump alone, or a few together; a broken stem still standing;
//! - a limb or two that came down;
//! - a tangle: a trunk with limbs across it, and now and then a second trunk
//!   that fell over the first;
//! - a hollow trunk, or standing hollow stems, one or a few;
//! - where the trees are tall, one great old trunk.
//!
//! **Where and how much** has causes that a place shows. Storms go through a
//! wood in swathes some hundreds of metres wide: there much lies, most of it
//! the way that storm blew, and all of it as far gone as the storm is long
//! ago. Between swathes single trees die, of any age. On a slope a trunk
//! comes to rest across it. Moss needs damp: in dry woods wood stays bare.
//! And in woods that are dry in summer what goes through is fire: there
//! black stems stand, few or many, until they fall.
//!
//! Each square of some twenty metres has its own, always the same from
//! wherever it is asked, and no piece of it lies outside it.
//!
//! One can stand on what lies and is thick enough: `trunks::Standing::floor`.
//! Left out so far: what a fallen tree does to the wood round it (the gap, the
//! young trees in it), wood that lies in water, and moss on rocks and ground.

use crate::cube::PatchId;
use crate::flora::{Dead, HERBS_WITHIN, KINDS, OPEN_GROUND, PROPPED, Plant, Stand, VARIANTS};
use crate::patch::SurfacePoint;
use crate::plates::smooth;
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use glam::{DVec3, Vec3};
use std::f64::consts::TAU;
use std::sync::Arc;

/// Cells of the plants' grid to the side of a square that has falls of its own.
const SQUARE: u32 = 8;
/// One piece, where it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    /// From the planet's middle, a length of one; and metres over the sea.
    pub to: DVec3,
    pub high: f64,
    pub dead: Dead,
    /// Which of its forms.
    pub form: u8,
    /// Metres: its length if it lies, its height if it stands.
    pub long: f32,
    /// Which way its butt-to-top line points, in radians from east.
    pub turn: f32,
    /// Which place of its square it belongs to.
    pub site: u8,
    lot: f32,
}

impl Piece {
    pub fn lies(&self) -> bool {
        KINDS[kind_of(self.dead)].build == crate::flora::Build::Log
    }

    /// Metres from its axis to its bark.
    pub fn thick(&self) -> f32 {
        0.5 / KINDS[kind_of(self.dead)].slender * self.long
    }
}

fn kind_of(dead: Dead) -> usize {
    KINDS
        .iter()
        .position(|k| k.dead == dead)
        .expect("a kind for every piece")
}

fn unit(x: u64) -> f64 {
    (mix(x) >> 11) as f64 / (1u64 << 53) as f64
}

/// East and north at a place, as the drawing code turns plants (`trunks.rs`).
fn ways(up: DVec3) -> (DVec3, DVec3) {
    let mut east = up.cross(DVec3::Y);
    if east.length_squared() < 1.0e-4 {
        east = up.cross(DVec3::X);
    }
    let east = east.normalize();
    (east, up.cross(east))
}

/// How far gone the wood of a place is.
#[derive(Clone, Copy, PartialEq)]
enum Age {
    Fresh,
    Mossed,
    Crumbling,
}

/// A place where something fell, while it is laid.
struct Site<'a> {
    planet: &'a Planet,
    square: PatchId,
    middle: DVec3,
    east: DVec3,
    north: DVec3,
    seed: u64,
    asked: std::cell::Cell<u64>,
    number: u8,
    age: Age,
    damp: bool,
    out: &'a mut Vec<Piece>,
}

impl Site<'_> {
    fn lot(&self) -> f64 {
        self.asked.set(self.asked.get() + 1);
        unit(self.seed ^ self.asked.get() << 24)
    }

    fn between(&self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.lot()
    }

    /// So many metres from a place, the way of an angle.
    fn from(&self, at: DVec3, turn: f64, metres: f64) -> DVec3 {
        let way = self.east * turn.cos() + self.north * turn.sin();
        (at + way * (metres / self.planet.radius)).normalize()
    }

    fn put(&mut self, dead: Dead, form: u8, to: DVec3, long: f64, turn: f64) {
        // None lies outside its square, or whoever makes the ground beside it
        // would not know of it.
        if PatchId::containing(to, self.square.level) != self.square {
            return;
        }
        // (Nor in water or at its edge: wood that lies in water is not built.)
        let (ground, water) = self.planet.ground_and_water(to, 1.0);
        let high = ground.value;
        if high < 0.5 || water.is_some_and(|w| w.deep > -0.4) {
            return;
        }
        let lot = self.lot() as f32;
        self.out.push(Piece {
            to,
            high,
            dead,
            form,
            long: long as f32,
            turn: turn.rem_euclid(TAU) as f32,
            site: self.number,
            lot,
        });
    }

    /// A trunk by how far gone the place is, and a limb.
    fn trunk(&self) -> Dead {
        match self.age {
            Age::Mossed if self.damp => Dead::Mossed,
            Age::Crumbling => Dead::Crumbling,
            _ => Dead::Windfall,
        }
    }

    fn limb(&self) -> Dead {
        if self.age != Age::Fresh && self.damp {
            Dead::MossedBranch
        } else {
            Dead::Branch
        }
    }

    /// What a trunk left standing or lying at its butt: the stump it broke
    /// from, or the roots it went over with.
    fn foot_of(&mut self, at: DVec3, turn: f64, long: f64, thick: f64) -> bool {
        let uprooted = self.age != Age::Crumbling && self.lot() < 0.35;
        if uprooted {
            let wide = (thick * self.between(7.0, 10.0)).clamp(1.6, 5.0);
            let butt = self.from(at, turn, -(0.5 * long + 0.12 * wide));
            self.put(Dead::RootPlate, 0, butt, wide, turn + 0.25 * TAU);
            return false;
        }
        let butt = self.from(at, turn, -(0.5 * long + thick + 0.3));
        let aside = self.between(0.0, TAU);
        match self.age {
            Age::Fresh if self.lot() < 0.3 => {
                let tall = (thick * 20.0 * self.between(0.8, 1.2)).clamp(2.0, 8.0);
                self.put(Dead::Snag, 0, butt, tall, aside);
            }
            Age::Fresh => {
                let tall = (thick * 2.5).clamp(0.45, 1.6);
                self.put(Dead::Stump, (self.lot() * 2.99) as u8, butt, tall, aside);
                return true;
            }
            Age::Mossed => {
                let tall = (thick * 2.3).clamp(0.45, 1.6);
                let dead = if self.damp {
                    Dead::MossedStump
                } else {
                    Dead::Stump
                };
                self.put(dead, (self.lot() * 2.99) as u8, butt, tall, aside);
            }
            Age::Crumbling => {
                let tall = (thick * 1.6).clamp(0.4, 1.2);
                self.put(Dead::Mound, 0, butt, tall, aside);
            }
        }
        false
    }

    /// Limbs that lie across a trunk, their far ends on it.
    fn across(&mut self, at: DVec3, turn: f64, long: f64, top: f64, many: usize) {
        for _ in 0..many {
            let on = self.from(at, turn, long * self.between(-0.3, 0.4));
            let side = if self.lot() < 0.5 { 1.0 } else { -1.0 };
            let way = turn + side * self.between(0.9, 2.2);
            // (As long as brings its propped end to the trunk's back.)
            let own = (top / f64::from(PROPPED[0])).clamp(2.0, 5.0) * self.between(0.85, 1.15);
            let middle = self.from(on, way, -0.40 * own);
            self.put(self.limb(), 1, middle, own, way);
        }
    }

    /// Limbs that lie about, flat.
    fn about(&mut self, at: DVec3, far: f64, many: usize) {
        for _ in 0..many {
            let (turn, away) = (self.between(0.0, TAU), self.between(0.8, far));
            let to = self.from(at, turn, away);
            let (long, way) = (self.between(1.8, 5.5), self.between(0.0, TAU));
            self.put(self.limb(), (self.lot() * 1.4) as u8 * 2, to, long, way);
        }
    }
}

impl Planet {
    fn fall_level(&self) -> u8 {
        crate::flora::cell_level(self.radius) - SQUARE.trailing_zeros() as u8
    }

    /// The dead wood of a square of the falls' own grid.
    pub fn dead_wood_in(&self, square: PatchId) -> Arc<Vec<Piece>> {
        self.falls
            .get_or((square.face as u8, square.x, square.y), || {
                self.lay_falls(square)
            })
    }

    /// The dead wood within so many metres of a place.
    pub fn dead_wood_near(&self, direction: DVec3, reach: f64) -> Vec<Piece> {
        let level = self.fall_level();
        let side = std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << level);
        let (east, north) = ways(direction);
        let steps = (reach / (0.9 * side)).ceil() as i32;
        let mut seen = std::collections::HashSet::new();
        let mut all = Vec::new();
        for i in -steps..=steps {
            for j in -steps..=steps {
                let off = (east * f64::from(i) + north * f64::from(j)) * (0.9 * side);
                let square =
                    PatchId::containing((direction + off / self.radius).normalize(), level);
                if seen.insert(square) {
                    all.extend(
                        (self.dead_wood_in(square).iter())
                            .filter(|p| p.to.distance(direction) * self.radius < reach),
                    );
                }
            }
        }
        all
    }

    fn lay_falls(&self, square: PatchId) -> Vec<Piece> {
        let mut out = Vec::new();
        if !self.has_plates() {
            return out;
        }
        let up = square.direction(1, 1, 2);
        let ground = self.height(up, 6.0);
        if ground.value < 1.5 {
            return out;
        }
        let c = self.climate(up, ground.value as f32);
        let lean = ground.slope.length() / self.radius;
        let steep = (1.0 - 1.0 / (1.0 + lean * lean).sqrt()) as f32;
        let amounts = crate::ground::amounts(c, ground.value as f32, steep);
        let wooded: f32 = (crate::ground::LAYERS.iter().zip(&amounts))
            .filter(|(l, _)| l.stand == Stand::Trees)
            .map(|(_, a)| *a)
            .sum();
        let wooded = f64::from(wooded);
        if wooded < 0.25 {
            return out;
        }
        let seed = derive(self.seed, Subsystem::Deadwood, 0);
        let own = seed
            ^ mix((square.face as u64) << 60 | u64::from(square.x) << 30 | u64::from(square.y));
        // Where a storm went through, how long ago, and which way it blew: as
        // the trees that still stand are told it.
        let storm = crate::soil::Storm::at(
            up * (self.radius + ground.value),
            derive(self.seed, Subsystem::Flora, 0),
        );
        let (since, blew, storm) = (storm.since, storm.blew, storm.through);
        // How high the trees of such a country stand: so long are its trunks.
        let (rain, warmth) = (f64::from(c.rain), f64::from(c.warmth));
        let trees =
            (9.0 + 24.0 * smooth(0.40, 0.85, rain)) * (0.55 + 0.45 * smooth(-4.0, 8.0, warmth));
        // In woods that are dry in summer it is fire that goes through, not
        // wind: its swathes show black for as long as a trunk takes to moss
        // over elsewhere.
        let fire = self.burnt(up).filter(|b| b.chars());
        let burnt = fire.is_some();
        let (since, storm) = match fire {
            Some(b) => (
                b.since / 0.45,
                storm.max(b.hot * smooth(0.0, 0.3, b.within)),
            ),
            None => (since, storm),
        };
        let expected = wooded * (0.07 + 0.9 * storm * storm) * if burnt { 1.6 } else { 1.0 };
        let places = ((expected + unit(own ^ 1)) as u64).min(3);
        let (east, north) = ways(up);
        for n in 0..places {
            let seed = mix(own ^ (n + 1) << 8);
            let part = |k: u64| (8.0 + 48.0 * unit(seed ^ k)) as u32;
            let to = square.direction(part(1), part(2), 64);
            let here = self.height(to, 1.0);
            let slope = here.slope.length() / self.radius;
            if here.value < 1.0 || slope > 0.45 {
                continue;
            }
            let (_, water, sand) = self.ground_water_and_sand(to, 6.0);
            if sand > 0.3 || water.is_some_and(|w| w.deep > -0.6) {
                continue;
            }
            // In a swathe all is of the storm's day; elsewhere of any.
            let gone = if storm > 0.3 {
                since + 0.2 * (unit(seed ^ 3) - 0.5)
            } else {
                unit(seed ^ 3)
            };
            let mut site = Site {
                planet: self,
                square,
                middle: to,
                east,
                north,
                seed,
                asked: std::cell::Cell::new(8),
                number: n as u8,
                age: match gone {
                    g if g < 0.30 => Age::Fresh,
                    g if g < 0.70 => Age::Mossed,
                    _ => Age::Crumbling,
                },
                damp: rain > 0.42,
                out: &mut out,
            };
            // Which way a trunk lies: as the storm laid it; on a slope,
            // across it; else any way.
            let across = up.cross(here.slope).normalize_or_zero();
            let lies = if storm > 0.3 && site.age != Age::Crumbling {
                blew + site.between(-0.35, 0.35)
            } else if slope > 0.12 && across != DVec3::ZERO {
                across.dot(north).atan2(across.dot(east))
                    + site.between(-0.4, 0.4)
                    + if site.lot() < 0.5 { 0.0 } else { 0.5 * TAU }
            } else {
                site.between(0.0, TAU)
            };
            let tangled = site.lot() < 0.35 * storm;
            let what = site.lot();
            if burnt {
                site.lay_burnt(lies, trees);
            } else {
                site.lay(what, tangled, lies, trees);
            }
        }
        out
    }
}

impl Site<'_> {
    /// Where a fire went through: black stems that stand, a few together or
    /// one, and now and then one of them down.
    fn lay_burnt(&mut self, lies: f64, trees: f64) {
        let at = self.middle;
        let many = 1 + (self.lot() * self.lot() * 5.0) as usize;
        for k in 0..many {
            let to = if k == 0 {
                at
            } else {
                let (turn, away) = (self.between(0.0, TAU), self.between(1.5, 6.0));
                self.from(at, turn, away)
            };
            let (tall, turn) = (trees * self.between(0.25, 0.6), self.between(0.0, TAU));
            self.put(
                Dead::CharredSnag,
                (self.lot() * 2.99) as u8,
                to,
                tall.clamp(3.0, 14.0),
                turn,
            );
        }
        if self.lot() < 0.4 {
            let (turn, away) = (self.between(0.0, TAU), self.between(2.0, 5.0));
            let to = self.from(at, turn, away);
            let long = (trees * self.between(0.3, 0.6)).clamp(5.0, 16.0);
            self.put(
                Dead::CharredTrunk,
                (self.lot() * 1.4) as u8 * 2,
                to,
                long,
                lies,
            );
        }
    }

    /// One place, by lot: see the list at the head of this file.
    fn lay(&mut self, what: f64, tangled: bool, lies: f64, trees: f64) {
        let at = self.middle;
        let long = (trees * self.between(0.35, 0.75)).clamp(5.0, 24.0);
        let slender = |dead: Dead| f64::from(KINDS[kind_of(dead)].slender);
        if tangled || (0.68..0.80).contains(&what) {
            // A tangle.
            let dead = self.trunk();
            let thick = 0.5 / slender(dead) * long;
            let top = if dead == Dead::Crumbling {
                1.0 * thick
            } else {
                1.75 * thick
            };
            self.put(dead, 0, at, long, lies);
            self.foot_of(at, lies, long, thick);
            if self.age != Age::Crumbling && self.lot() < 0.45 {
                // A second trunk, fallen over the first.
                let on = self.from(at, lies, long * self.between(-0.2, 0.3));
                let way = lies + self.between(0.5, 1.3) * if self.lot() < 0.5 { 1.0 } else { -1.0 };
                let own = (top / f64::from(PROPPED[0])).clamp(5.0, 14.0);
                let middle = self.from(on, way, -0.40 * own);
                self.put(self.trunk(), 1, middle, own, way);
            }
            let many = 1 + (self.lot() * 3.5) as usize;
            self.across(at, lies, long, top, many);
            let more = (self.lot() * 3.0) as usize;
            self.about(at, 0.4 * long, more);
        } else if what < 0.34 {
            // One trunk; half of them with what they broke from.
            let dead = self.trunk();
            let thick = 0.5 / slender(dead) * long;
            let hung = self.lot() < 0.5 && {
                let first = self.out.len();
                let stump = self.foot_of(at, lies, long, thick);
                // (On its stump still, if that is high enough to carry it.)
                stump
                    && self.out.len() > first
                    && f64::from(self.out[first].long) > 0.8 * f64::from(PROPPED[1]) * long
            };
            self.put(
                dead,
                if hung && dead == Dead::Windfall { 2 } else { 0 },
                at,
                long,
                lies,
            );
        } else if what < 0.52 {
            // Stumps: one, or a few together.
            let many = if self.lot() < 0.75 {
                1
            } else {
                2 + (self.lot() * 1.99) as usize
            };
            for k in 0..many {
                let to = if k == 0 {
                    at
                } else {
                    let (turn, away) = (self.between(0.0, TAU), self.between(1.5, 4.0));
                    self.from(at, turn, away)
                };
                let turn = self.between(0.0, TAU);
                let form = (self.lot() * 2.99) as u8;
                match self.age {
                    Age::Fresh if self.lot() < 0.3 => {
                        let tall = self.between(2.5, 7.5);
                        self.put(Dead::Snag, form, to, tall, turn);
                    }
                    Age::Crumbling => {
                        let tall = self.between(0.4, 1.0);
                        self.put(Dead::Mound, 0, to, tall, turn);
                    }
                    Age::Mossed if self.damp => {
                        let tall = self.between(0.5, 1.4);
                        self.put(Dead::MossedStump, form, to, tall, turn);
                    }
                    _ => {
                        let tall = self.between(0.5, 1.3);
                        self.put(Dead::Stump, form, to, tall, turn);
                    }
                }
            }
        } else if what < 0.68 {
            let many = 1 + usize::from(self.lot() < 0.4);
            self.about(at, 3.0, many);
        } else if what < 0.88 {
            // Hollow: a trunk, or stems that stand, one or a few.
            if self.lot() < 0.55 {
                let long = self.between(4.0, 9.0);
                self.put(Dead::Hollow, (self.lot() * 2.99) as u8, at, long, lies);
            } else {
                let many = if self.lot() < 0.6 {
                    1
                } else {
                    2 + (self.lot() * 1.99) as usize
                };
                for k in 0..many {
                    let to = if k == 0 {
                        at
                    } else {
                        let (turn, away) = (self.between(0.0, TAU), self.between(2.0, 5.0));
                        self.from(at, turn, away)
                    };
                    let (tall, turn) = (self.between(3.0, 6.5), self.between(0.0, TAU));
                    self.put(Dead::HollowSnag, (self.lot() * 2.99) as u8, to, tall, turn);
                }
            }
        } else if trees > 24.0 {
            // A great old one, and what it took down with it.
            let long = self.between(14.0, 22.0);
            let top = 1.6 * 0.5 / slender(Dead::Great) * long;
            self.put(Dead::Great, (self.lot() * 1.4) as u8 * 2, at, long, lies);
            if self.lot() < 0.5 {
                let on = self.from(at, lies, long * self.between(0.0, 0.3));
                let way = lies + self.between(0.6, 1.4) * if self.lot() < 0.5 { 1.0 } else { -1.0 };
                let own = (top / f64::from(PROPPED[0])).clamp(6.0, 14.0);
                let middle = self.from(on, way, -0.40 * own);
                self.put(self.trunk(), 1, middle, own, way);
            }
            let more = (self.lot() * 4.0) as usize;
            self.about(at, 0.5 * long, more);
        } else {
            self.about(at, 3.0, 1);
        }
    }
}

/// Lays the dead wood of a patch among its plants.
pub(crate) fn lay(
    planet: &Planet,
    id: PatchId,
    center: DVec3,
    points: &[SurfacePoint],
    plants: &mut Vec<Plant>,
) {
    if crate::flora::cells_across(planet.radius, id).is_none_or(|c| c > HERBS_WITHIN)
        || !planet.has_plates()
        || points.iter().all(|p| p.height < 1.0)
    {
        return;
    }
    let level = planet.fall_level();
    // The squares that the patch lies in, or that lie in it.
    let mut squares = vec![id];
    while squares[0].level < level {
        squares = squares.iter().flat_map(|s| s.children()).collect();
    }
    while squares[0].level > level {
        squares = vec![squares[0].parent().expect("a square above")];
    }
    let near = &points[points.len() / 2];
    hollows(planet, center, near, plants);
    for square in squares {
        for piece in planet.dead_wood_in(square).iter() {
            if PatchId::containing(piece.to, id.level) != id {
                continue;
            }
            let at = piece.to * (planet.radius + piece.high);
            // Nothing small grows through wood.
            let (east, north) = ways(piece.to);
            let (turn, half) = (f64::from(piece.turn), 0.5 * f64::from(piece.long));
            let along = east * turn.cos() + north * turn.sin();
            let wide = f64::from(piece.thick()) + 0.15;
            plants.retain(|p| {
                let kind = p.kind();
                if p.height > 2.0 || kind.stiff() {
                    return true;
                }
                let off = center + Vec3::from(p.offset).as_dvec3() - at;
                let run = if piece.lies() {
                    off.dot(along).clamp(-half, half)
                } else {
                    0.0
                };
                (off - along * run).length() > wide
            });
            let kind = kind_of(piece.dead);
            plants.push(Plant {
                offset: (at - center).as_vec3().to_array(),
                height: piece.long,
                turn: piece.turn,
                shape: (kind * VARIANTS + usize::from(piece.form).min(VARIANTS - 1)) as u16,
                row: OPEN_GROUND,
                warmth: near.climate[0],
                rain: near.climate[1].clamp(0.0, 0.98),
                tint: piece.lot * 0.99,
                clad: false,
                far: false,
                stone: [0; 4],
            });
        }
    }
}

/// Hollows in the feet of old living trees. Few trees have one; where the
/// wood is old, several stand near each other, elsewhere one alone. Which
/// tree, and on which side, is the tree's own lot, by where it stands: the
/// same from any size of ground.
fn hollows(planet: &Planet, center: DVec3, near: &SurfacePoint, plants: &mut Vec<Plant>) {
    let seed = derive(planet.seed, Subsystem::Deadwood, 1);
    let Some(niche) = KINDS.iter().position(|k| k.dead == Dead::Niche) else {
        return;
    };
    let mut new = Vec::new();
    for tree in plants.iter() {
        let kind = tree.kind();
        let grown = kind.on == Stand::Trees
            && kind.build == crate::flora::Build::Grown
            && kind.dead == Dead::No
            && !kind.bare
            && !tree.far
            && tree.height > 18.0;
        if !grown {
            continue;
        }
        let at = center + Vec3::from(tree.offset).as_dvec3();
        let spot = (at * 4.0).round();
        let own = seed
            ^ mix((spot.x as i64 as u64) ^ mix((spot.y as i64 as u64) ^ mix(spot.z as i64 as u64)));
        // Old woods lie in patches: there one tree in six has a hollow, elsewhere
        // one in fifty.
        let old = smooth(0.25, 0.6, crate::noise::value(at / 260.0, seed));
        if unit(own) > 0.02 + 0.15 * old {
            continue;
        }
        let up = at.normalize();
        let (east, north) = ways(up);
        let turn = TAU * unit(own ^ 1);
        let out = east * turn.cos() + north * turn.sin();
        // How thick the trunk is at its foot, flare and all.
        let thick = f64::from(0.5 / kind.slender * tree.height) * 1.25;
        let wide = (1.3 * thick).clamp(0.35, 1.4);
        let foot = at + out * (0.92 * thick);
        new.push(Plant {
            offset: (foot - center).as_vec3().to_array(),
            height: wide as f32,
            // (Its width lies along the bark, its mouth looks out.)
            turn: (turn + 0.25 * TAU).rem_euclid(TAU) as f32,
            shape: (niche * VARIANTS + (unit(own ^ 2) * 2.99) as usize) as u16,
            row: OPEN_GROUND,
            warmth: near.climate[0],
            rain: near.climate[1].clamp(0.0, 0.98),
            tint: unit(own ^ 3) as f32 * 0.99,
            clad: false,
            far: false,
            stone: [0; 4],
        });
    }
    plants.extend(new);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::PatchData;
    use crate::trunks::Standing;
    use std::collections::{BTreeMap, BTreeSet};

    fn earth() -> Planet {
        Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH)
    }

    /// A wood of the default world, and the squares about a place in it.
    const WOOD: DVec3 = DVec3::new(-0.745380, 0.649082, 0.151992);

    /// The owner: "make it modular so they dont look copy pasted & identical.
    /// some areas have several mossed over branches tangled together, others
    /// only one. same for tree hollows. varying states of decomposition."
    #[test]
    fn no_two_places_are_laid_alike() {
        let planet = earth();
        let wood = WOOD.normalize();
        let all = planet.dead_wood_near(wood, 700.0);
        // By place: what lies there.
        let mut places: BTreeMap<(i64, i64, u8), Vec<&Piece>> = BTreeMap::new();
        let level = planet.fall_level();
        for piece in &all {
            let square = PatchId::containing(piece.to, level);
            places
                .entry((i64::from(square.x), i64::from(square.y), piece.site))
                .or_default()
                .push(piece);
        }
        let how_many: Vec<usize> = places.values().map(Vec::len).collect();
        let alone = how_many.iter().filter(|n| **n == 1).count();
        let tangles = how_many.iter().filter(|n| **n >= 4).count();
        // What a place is put together of, without lengths and turns.
        let of: BTreeSet<Vec<(usize, u8)>> = (places.values())
            .map(|p| {
                let mut kinds: Vec<_> = p.iter().map(|q| (kind_of(q.dead), q.form)).collect();
                kinds.sort_unstable();
                kinds
            })
            .collect();
        let dead: BTreeSet<usize> = all.iter().map(|p| kind_of(p.dead)).collect();
        let count = |d: Dead| all.iter().filter(|p| p.dead == d).count();
        println!(
            "{} pieces at {} places within 700 m: {alone} places of one piece, {tangles} of four \
             or more, the most {}; {} ways of putting a place together; {} of 15 kinds of piece",
            all.len(),
            places.len(),
            how_many.iter().max().copied().unwrap_or(0),
            of.len(),
            dead.len()
        );
        assert!(places.len() > 60, "{}", places.len());
        assert!(alone * 4 > places.len() && tangles * 14 > places.len());
        assert!(tangles * 3 < places.len(), "{tangles} tangles");
        // Not a wood of sticks: on the average no more than a place to every
        // thirty metres each way.
        assert!(places.len() < 1700, "{}", places.len());
        // Of the places where more than one piece lies, most are put together
        // as no other is.
        let several = how_many.iter().filter(|n| **n > 1).count();
        let unlike = of.iter().filter(|k| k.len() > 1).count();
        assert!(
            unlike * 10 > several * 6,
            "{unlike} ways at {several} places"
        );
        // Every state of decay, and hollows lying and standing.
        for d in [
            Dead::Windfall,
            Dead::Mossed,
            Dead::Crumbling,
            Dead::Hollow,
            Dead::HollowSnag,
            Dead::MossedBranch,
            Dead::Mound,
        ] {
            assert!(count(d) > 0, "{d:?}");
        }
        // Hollow stems: here one, there a few.
        let stems: Vec<usize> = (places.values())
            .map(|p| p.iter().filter(|q| q.dead == Dead::HollowSnag).count())
            .filter(|n| *n > 0)
            .collect();
        println!("hollow stems by place: {stems:?}");
        // No two pieces of one kind are as long and lie the same way.
        let seen: BTreeSet<_> = (all.iter())
            .map(|p| {
                (
                    kind_of(p.dead),
                    p.form,
                    (p.long * 20.0) as i64,
                    (p.turn * 50.0) as i64,
                )
            })
            .collect();
        assert!(
            seen.len() * 100 > all.len() * 99,
            "{} of {}",
            seen.len(),
            all.len()
        );
        // Not everywhere as much: storms went through here and not there.
        let near = |at: DVec3| planet.dead_wood_near(at, 60.0).len();
        let (east, north) = ways(wood);
        let counts: Vec<usize> = (0..36)
            .map(|k| {
                let (i, j) = (f64::from(k % 6) - 2.5, f64::from(k / 6) - 2.5);
                near((wood + (east * i + north * j) * (130.0 / planet.radius)).normalize())
            })
            .collect();
        println!("pieces within 60 m, at 36 places 130 m apart: {counts:?}");
        let (least, most) = (counts.iter().min().unwrap(), counts.iter().max().unwrap());
        assert!(
            *most >= 4 * least.max(&1) && *least <= 3 && *most > 8,
            "{least} {most}"
        );
    }

    /// The same wood lies there whatever size of ground asks for it.
    #[test]
    fn the_same_from_coarse_ground_and_from_fine() {
        let planet = earth();
        let level = planet.fall_level();
        let square = (0..400)
            .map(|k| {
                let (east, north) = ways(WOOD.normalize());
                let off = east * f64::from(k % 20) + north * f64::from(k / 20);
                PatchId::containing(
                    (WOOD.normalize() + off * (19.0 / planet.radius)).normalize(),
                    level,
                )
            })
            .max_by_key(|s| planet.dead_wood_in(*s).len())
            .expect("squares");
        let laid = planet.dead_wood_in(square).len();
        assert!(laid >= 4, "{laid}");
        let dead = |id: PatchId| -> Vec<(u16, [i32; 3])> {
            let patch = PatchData::generate(&planet, id);
            let mut all: Vec<_> = (patch.plants.iter())
                .filter(|p| p.kind().dead != Dead::No)
                .map(|p| {
                    let at = patch.center + Vec3::from(p.offset).as_dvec3();
                    (p.shape, at.to_array().map(|v| (v * 10.0).round() as i32))
                })
                .collect();
            all.sort_unstable();
            all
        };
        let whole = dead(square);
        assert_eq!(whole.len(), laid);
        let mut parts: Vec<_> = square.children().into_iter().flat_map(dead).collect();
        parts.sort_unstable();
        assert_eq!(whole, parts);
        let above = dead(square.parent().expect("a patch above"));
        assert!(whole.iter().all(|p| above.contains(p)));
    }

    /// The owner: "clean collission on the walkable parts". Along every beam
    /// that lies one walks from end to end without a step, a hole or a snag;
    /// what one stands on is the wood that is drawn; and a trunk too high to
    /// step on is in the way.
    #[test]
    fn one_walks_along_what_lies() {
        let foot = DVec3::new(0.3, 0.5, 0.8).normalize() * 6_371_000.0;
        let up = foot.normalize();
        let air = crate::trunks::Air {
            wind: &|_| (Vec3::new(14.0, 0.0, 3.0), false),
            seconds: 7.0,
        };
        let (mut walked, mut in_the_way) = (0, 0);
        for (k, kind) in KINDS.iter().enumerate().filter(|k| k.1.dead != Dead::No) {
            for form in 0..VARIANTS {
                let shape = (k * VARIANTS + form) as u16;
                let made = crate::flora::grow(kind, k as u64, form).full;
                let long = kind.tallest;
                let plant = Plant {
                    offset: [0.0; 3],
                    height: long,
                    turn: 0.7,
                    shape,
                    row: OPEN_GROUND,
                    warmth: 10.0,
                    rain: 0.6,
                    tint: 0.5,
                    clad: false,
                    far: false,
                    stone: [0; 4],
                };
                let Some(stands) = Standing::of(&plant, foot) else {
                    panic!("{}: nothing to touch", kind.name);
                };
                let (x, z) = stands.axes();
                let world = |p: Vec3| {
                    stands.foot + (x * p.x + stands.up * p.y + z * p.z).as_dvec3() * f64::from(long)
                };
                for beam in &made.deck {
                    if kind.build != crate::flora::Build::Log {
                        continue;
                    }
                    let mut last: Option<f64> = None;
                    for step in 0..=60 {
                        let t = 0.04 + 0.92 * step as f32 / 60.0;
                        let s = t * (beam.len() - 1) as f32;
                        let (i, f) = ((s as usize).min(beam.len() - 2), s.fract());
                        let (a, b) = (beam[i], beam[i + 1]);
                        let (middle, thick) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                        if thick * long < 0.13 {
                            last = None;
                            continue;
                        }
                        let top = middle + Vec3::Y * thick * made.flat;
                        // Feet a hand above its back.
                        let feet = world(top) + up * 0.10;
                        let Some(floor) = stands.floor(feet, 0.7, 1.7) else {
                            panic!("{} {form}: in the way of one who stands on it", kind.name);
                        };
                        assert!(
                            (-0.17 - 0.06 * f64::from(thick * long)..=0.0).contains(&floor),
                            "{} {form}: its back lies {floor} from where it is built",
                            kind.name
                        );
                        if let Some(last) = last {
                            assert!((floor - last).abs() < 0.11, "{} {form}: a step", kind.name);
                        }
                        last = Some(floor);
                        // The bark that is drawn is what the feet are on.
                        let bark = stands.touch(world(top), 0.5, &air).expect("bark");
                        assert!(
                            bark.away.abs() < 0.05 + 0.12 * thick * long,
                            "{} {form}: bark {} from its back",
                            kind.name,
                            bark.away
                        );
                        walked += 1;
                    }
                    // From the side, at the ground: over a thin one, not through a thick.
                    let (middle, thick) = beam[beam.len() / 2];
                    let high = f64::from((middle.y + thick * made.flat) * long) - 0.25;
                    let beside = world(Vec3::new(middle.x, 0.0, middle.z)) + up * 0.25;
                    let met = stands.floor(beside, 0.7, 1.7);
                    if high > 0.75 {
                        assert!(
                            met.is_none(),
                            "{} {form}: {high} m high, and walked through",
                            kind.name
                        );
                        in_the_way += 1;
                    } else if high < 0.6 && form == 0 {
                        assert!(
                            met.is_some(),
                            "{} {form}: {high} m high, and in the way",
                            kind.name
                        );
                    }
                }
                // No wind moves it.
                let spot = Vec3::new(0.2, 0.3, 0.0);
                assert!(stands.held(spot, &air).distance(world(spot)) < 1.0e-6);
            }
        }
        println!("{walked} steps along beams; {in_the_way} beams too high to step on");
        assert!(walked > 1000 && in_the_way > 0);
    }
}
