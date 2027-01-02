//! What beasts build, and where.
//!
//! The owner: "ant hills, termite mounds and bee hives depending on biome",
//! "mole hill structures too, and waterside birds nests where it makes sense",
//! "have some bird nests on mountains too, like sheer crags and stuff", and
//! "all of these should be modular". The pieces are in `flora/homes.rs`;
//! here they are put together and set where their builders live:
//!
//! - **Termites** where it is hot and not too wet: a spire with turrets about
//!   it, few or many; where it is wetter, low domes. They keep their distance
//!   from each other, so the country is set with them evenly.
//! - **Ants** in cool woods: a hill of needles, with daughter hills near it
//!   where a colony is old; in some parts of a wood many, in others none.
//! - **Moles** in mild, moist, open land with deep soil: a run of small heaps
//!   along the way it dug.
//! - **Wild bees** in great old trees. Where it is hot they build in the open:
//!   each colony one round comb along the underside of a limb, often several
//!   colonies in one tree. Where winters are cool they live in a hollow of the
//!   trunk, and only the hole that they go in by is seen.
//! - **Water birds** in the shallows of ponds: nests of reeds, one or a few.
//! - **Birds of the rock** on the ledges of high cliffs: nests of sticks, one
//!   alone in the mountains, many together over the sea.
//!
//! Each square of some sixty metres has its own, the same from wherever it is
//! asked, and nothing of it lies outside it. Nests on ledges are set where a
//! ledge was before the weather was at the wall: some hang in the air or sit
//! in the rock by a little. No beast lives in any of them yet.

use crate::cube::PatchId;
use crate::flora::homes::hold;
use crate::flora::{HERBS_WITHIN, Home, KINDS, OPEN_GROUND, Plant, Stand, VARIANTS};
use crate::patch::SurfacePoint;
use crate::plates::smooth;
use crate::seed::{Subsystem, derive, mix};
use crate::terrain::Planet;
use crate::trunks::{Air, Standing};
use glam::{DVec3, Vec3};
use std::f64::consts::TAU;
use std::sync::Arc;

/// Cells of the plants' grid to the side of a square that has its own.
const SQUARE: u32 = 32;

/// Metres tall from which a piece is seen from as far as a tree is.
const SEEN_FAR: f32 = 1.2;

/// One piece, where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    /// From the planet's middle, a length of one; and metres over the sea
    /// (over the ground, where it is fixed to something).
    pub to: DVec3,
    pub high: f64,
    pub home: Home,
    pub form: u8,
    /// Metres tall.
    pub tall: f32,
    pub turn: f32,
    /// Which place of its square it belongs to.
    pub site: u8,
    lot: f32,
}

fn kind_of(home: Home) -> usize {
    KINDS
        .iter()
        .position(|k| k.home == home)
        .expect("a kind for every piece")
}

fn unit(x: u64) -> f64 {
    (mix(x) >> 11) as f64 / (1u64 << 53) as f64
}

fn ways(up: DVec3) -> (DVec3, DVec3) {
    let mut east = up.cross(DVec3::Y);
    if east.length_squared() < 1.0e-4 {
        east = up.cross(DVec3::X);
    }
    let east = east.normalize();
    (east, up.cross(east))
}

/// A square while it is filled.
struct Square<'a> {
    planet: &'a Planet,
    id: PatchId,
    seed: u64,
    asked: std::cell::Cell<u64>,
    site: u8,
    out: Vec<Piece>,
}

impl Square<'_> {
    fn lot(&self) -> f64 {
        self.asked.set(self.asked.get() + 1);
        unit(self.seed ^ self.asked.get() << 24)
    }

    fn between(&self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.lot()
    }

    fn from(&self, at: DVec3, turn: f64, metres: f64) -> DVec3 {
        let (east, north) = ways(at);
        (at + (east * turn.cos() + north * turn.sin()) * (metres / self.planet.radius)).normalize()
    }

    /// On the ground, if that is dry land in the square and not too steep.
    fn put(&mut self, home: Home, to: DVec3, tall: f64) -> bool {
        if PatchId::containing(to, self.id.level) != self.id {
            return false;
        }
        let (ground, water) = self.planet.ground_and_water(to, 1.0);
        let slope = ground.slope.length() / self.planet.radius;
        if ground.value < 1.0 || slope > 0.35 || water.is_some_and(|w| w.deep > -0.5) {
            return false;
        }
        self.set(home, to, ground.value, tall);
        true
    }

    fn set(&mut self, home: Home, to: DVec3, high: f64, tall: f64) {
        let (form, turn, lot) = (
            (self.lot() * 2.99) as u8,
            self.between(0.0, TAU),
            self.lot(),
        );
        self.out.push(Piece {
            to,
            high,
            home,
            form,
            tall: tall as f32,
            turn: turn as f32,
            site: self.site,
            lot: lot as f32,
        });
    }
}

impl Planet {
    fn homes_level(&self) -> u8 {
        crate::flora::cell_level(self.radius) - SQUARE.trailing_zeros() as u8
    }

    /// What beasts have built in a square of their own grid.
    pub fn homes_in(&self, square: PatchId) -> Arc<Vec<Piece>> {
        self.homes
            .get_or((square.face as u8, square.x, square.y), || {
                self.lay_homes(square)
            })
    }

    /// What beasts have built within so many metres of a place.
    pub fn homes_near(&self, direction: DVec3, reach: f64) -> Vec<Piece> {
        if !self.has_plates() {
            return Vec::new();
        }
        let level = self.homes_level();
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
                        (self.homes_in(square).iter())
                            .filter(|p| p.to.distance(direction) * self.radius < reach),
                    );
                }
            }
        }
        all
    }

    fn lay_homes(&self, id: PatchId) -> Vec<Piece> {
        let up = id.direction(1, 1, 2);
        let ground = self.height(up, 6.0);
        if !self.has_plates() || ground.value < 1.0 {
            return Vec::new();
        }
        let seed = derive(self.seed, Subsystem::Homes, 0)
            ^ mix((id.face as u64) << 60 | u64::from(id.x) << 30 | u64::from(id.y));
        let mut square = Square {
            planet: self,
            id,
            seed,
            asked: std::cell::Cell::new(0),
            site: 0,
            out: Vec::new(),
        };
        let c = self.climate(up, ground.value as f32);
        let (rain, warmth) = (f64::from(c.rain), f64::from(c.warmth));
        let lean = ground.slope.length() / self.radius;
        let steep = (1.0 - 1.0 / (1.0 + lean * lean).sqrt()) as f32;
        let amounts = crate::ground::amounts(c, ground.value as f32, steep);
        let wooded: f64 = (crate::ground::LAYERS.iter().zip(&amounts))
            .filter(|(l, _)| l.stand == Stand::Trees)
            .map(|(_, a)| f64::from(*a))
            .sum();
        // Nobody digs where the ground stands full of water, or of tar.
        let sodden: f64 = (crate::ground::LAYERS.iter().zip(&amounts))
            .filter(|(l, _)| l.stand == Stand::Marsh || l.liquid.is_some())
            .map(|(_, a)| f64::from(*a))
            .sum();
        let firm = 1.0 - smooth(0.04, 0.15, sodden);
        let part = |s: &Square| (6.0 + 52.0 * s.lot()) as u32;
        let place = |s: &Square| {
            let (i, j) = (part(s), part(s));
            id.direction(i, j, 64)
        };
        // Where a colony is old there are many; elsewhere few or none.
        let colony = |k: u64| {
            smooth(
                0.05,
                0.5,
                crate::noise::value(
                    up * (self.radius / 380.0),
                    derive(self.seed, Subsystem::Homes, k),
                ),
            )
        };

        // ---- Termites.
        let hot = smooth(16.0, 20.0, warmth);
        let termites = hot * smooth(0.16, 0.26, rain) * (1.0 - smooth(0.70, 0.85, rain));
        if termites > 0.0 && square.lot() < 0.75 * termites * firm {
            let at = place(&square);
            let wet = rain > 0.52;
            let tall = if wet {
                square.between(0.6, 1.6)
            } else {
                square.between(1.6, 5.5)
            };
            if square.put(if wet { Home::Dome } else { Home::Spire }, at, tall) {
                // Its turrets: the older the mound, the more.
                let many = (square.lot() * square.lot() * 6.0 * tall / 4.0) as usize;
                for _ in 0..many {
                    let (turn, away) = (square.between(0.0, TAU), tall * square.between(0.35, 1.1));
                    let to = square.from(at, turn, away);
                    let own = tall * square.between(0.15, 0.5);
                    square.put(if wet { Home::Dome } else { Home::Turret }, to, own);
                }
            }
            square.site += 1;
        }

        // ---- Ants.
        let cool = smooth(-6.0, -2.0, warmth) * (1.0 - smooth(10.0, 14.0, warmth));
        let ants = cool * smooth(0.3, 0.6, wooded) * (0.04 + 0.55 * colony(1));
        if ants > 0.0 && square.lot() < ants * firm {
            let at = place(&square);
            let tall = square.between(0.5, 1.6);
            if square.put(Home::AntHill, at, tall) {
                let many = (square.lot() * 3.6 * colony(1)) as usize;
                for _ in 0..many {
                    let (turn, away) = (square.between(0.0, TAU), square.between(4.0, 13.0));
                    let to = square.from(at, turn, away);
                    let own = tall * square.between(0.3, 0.8);
                    square.put(Home::AntHill, to, own);
                }
            }
            square.site += 1;
        }

        // ---- Moles.
        let mild = smooth(1.0, 5.0, warmth) * (1.0 - smooth(15.0, 19.0, warmth));
        let moles = mild
            * smooth(0.36, 0.46, rain)
            * (1.0 - smooth(0.78, 0.9, rain))
            * (1.0 - smooth(0.2, 0.45, wooded))
            * (1.0 - smooth(0.08, 0.16, lean));
        if moles > 0.0 && square.lot() < 0.35 * moles * firm {
            let mut at = place(&square);
            let mut way = square.between(0.0, TAU);
            for _ in 0..4 + (square.lot() * 9.0) as usize {
                let tall = square.between(0.16, 0.42);
                square.put(Home::MoleHill, at, tall);
                way += square.between(-0.8, 0.8);
                at = square.from(at, way, square.between(1.0, 2.6));
            }
            square.site += 1;
        }

        // ---- Water birds, in the shallows of a pond.
        if warmth > -4.0 {
            for pond in self.ponds_near(up, 150.0) {
                // (The pond's own lots, so that every square it touches finds
                // the same nests.)
                let of = |k: u64| {
                    unit(mix(pond.at.x.to_bits() ^ pond.at.y.to_bits().rotate_left(17)) ^ k << 12)
                };
                let many = (of(0) * of(0) * 4.0 * (pond.long / 30.0).min(1.5)) as u64;
                for n in 0..many.min(4) {
                    let turn = TAU * of(10 + n);
                    // Out from its middle to where the water is a hand deep.
                    let (mut wet, mut dry) = (0.0, pond.long * 1.7 + 5.0);
                    for _ in 0..12 {
                        let half = 0.5 * (wet + dry);
                        let to = square.from(pond.at, turn, half);
                        let deep = self.ground_and_water(to, 1.0).1.map_or(-9.0, |w| w.deep);
                        if deep > 0.12 {
                            wet = half;
                        } else {
                            dry = half;
                        }
                    }
                    let to = square.from(pond.at, turn, wet);
                    if PatchId::containing(to, id.level) != id || wet == 0.0 {
                        continue;
                    }
                    let tall = 0.25 + 0.25 * of(20 + n);
                    // (Its foot on the bed, its rim over the water.)
                    let bed = self.ground_and_water(to, 1.0).0.value;
                    square.set(Home::ReedNest, to, bed, tall + (pond.level - bed).max(0.0));
                }
                square.site += 1;
            }
        }

        // ---- The great bird's nest, in its lair (`walls/lair.rs`).
        for wall in self.cliffs_near(up, 260.0) {
            let Some((nest, wide)) = self.lair_nest(&wall) else {
                continue;
            };
            let to = nest.normalize();
            if PatchId::containing(to, id.level) != id {
                continue;
            }
            // (As tall as a nest so wide is: `flora/homes.rs`.)
            let slender = f64::from(KINDS[kind_of(Home::StickNest)].slender);
            square.set(
                Home::StickNest,
                to,
                nest.length() - self.radius - 0.2,
                wide * slender,
            );
            // The form with no eggs in it: hers comes and goes with the year, and
            // is laid in it by those that live there (`tenants/birds.rs`).
            if let Some(nest) = square.out.last_mut() {
                nest.form = 2;
            }
            square.site += 1;
        }

        // ---- Birds of the rock, on the ledges of high cliffs.
        if lean > 0.3 {
            for wall in self.cliffs_near(up, 70.0) {
                if wall.high < 22.0 || !self.ledges(&wall).0.is_some_and(|l| !l.climbs()) {
                    continue;
                }
                let of =
                    |k: u64| unit(mix(u64::from(wall.id.x) << 32 | u64::from(wall.id.y)) ^ k << 12);
                // Over the sea they nest together; in the mountains alone, and
                // only on some walls.
                let many = if wall.shore {
                    2 + (of(0) * 9.0) as usize
                } else if ground.value > 500.0 && of(0) < 0.5 {
                    1 + usize::from(of(1) < 0.25)
                } else {
                    0
                };
                let ledge = self.along_ledge(&wall, 24);
                for n in 0..many.min(ledge.len()) {
                    let spot =
                        ledge[(of(10 + n as u64) * ledge.len() as f64) as usize % ledge.len()];
                    let to = spot.normalize();
                    if PatchId::containing(to, id.level) != id {
                        continue;
                    }
                    let tall = 0.35 + 0.5 * of(40 + n as u64) * if wall.shore { 0.6 } else { 1.0 };
                    square.set(
                        Home::StickNest,
                        to,
                        spot.length() - self.radius - 0.25,
                        tall,
                    );
                }
                square.site += 1;
            }
        }
        square.out
    }
}

/// Sets what beasts built on a patch among its plants.
pub(crate) fn lay(
    planet: &Planet,
    id: PatchId,
    center: DVec3,
    points: &[SurfacePoint],
    plants: &mut Vec<Plant>,
) {
    let Some(cells) = crate::flora::cells_across(planet.radius, id) else {
        return;
    };
    if !planet.has_plates() || points.iter().all(|p| p.height < 1.0) {
        return;
    }
    // What is small is seen from near by only, as herbs are; a spire or the
    // great bird's nest from as far as a tree.
    let near_by = cells <= HERBS_WITHIN;
    let level = planet.homes_level();
    let mut squares = vec![id];
    while squares[0].level < level {
        squares = squares.iter().flat_map(|s| s.children()).collect();
    }
    while squares[0].level > level {
        squares = vec![squares[0].parent().expect("a square above")];
    }
    let near = &points[points.len() / 2];
    let plant = |at: DVec3, home: Home, form: u8, tall: f32, turn: f32, lot: f32| Plant {
        offset: (at - center).as_vec3().to_array(),
        height: tall,
        turn,
        shape: (kind_of(home) * VARIANTS + usize::from(form).min(VARIANTS - 1)) as u16,
        row: OPEN_GROUND,
        warmth: near.climate[0],
        rain: near.climate[1].clamp(0.0, 0.98),
        tint: lot * 0.99,
        clad: false,
        far: false,
        stone: [0; 4],
    };
    if near_by {
        bees(planet, center, plants, &plant);
    }
    for square in squares {
        for piece in planet.homes_in(square).iter() {
            if PatchId::containing(piece.to, id.level) != id || !(near_by || piece.tall > SEEN_FAR)
            {
                continue;
            }
            let at = piece.to * (planet.radius + piece.high);
            // Nothing grows out of a mound.
            let wide = f64::from(0.5 / KINDS[kind_of(piece.home)].slender * piece.tall) + 0.1;
            // (What a mole throws up buries the grass about it.)
            let wide = if piece.home == Home::MoleHill {
                2.0 * wide
            } else {
                wide
            };
            plants.retain(|p| {
                p.height > 2.5
                    || p.kind().stiff()
                    || (center + Vec3::from(p.offset).as_dvec3()).distance(at) > wide
            });
            plants.push(plant(
                at, piece.home, piece.form, piece.tall, piece.turn, piece.lot,
            ));
        }
    }
}

/// Degrees over a year from which on bees build in the open.
const OPEN_FROM: f32 = 19.0;
/// Metres that a comb hangs over the ground at the least, and the most colonies
/// in one tree.
const COMB_HIGH: f64 = 3.0;
const COLONIES: f64 = 9.0;

/// Wild bees in great trees: which tree, and where in it, is the tree's own lot,
/// by where it stands.
fn bees(
    planet: &Planet,
    center: DVec3,
    plants: &mut Vec<Plant>,
    plant: &dyn Fn(DVec3, Home, u8, f32, f32, f32) -> Plant,
) {
    let seed = derive(planet.seed, Subsystem::Homes, 7);
    let mut new = Vec::new();
    for tree in plants.iter() {
        let kind = tree.kind();
        let great = kind.on == Stand::Trees
            && kind.build == crate::flora::Build::Grown
            && kind.dead == crate::flora::Dead::No
            && !kind.bare
            && !tree.far
            && tree.height > 16.0
            && (5.0..31.0).contains(&tree.warmth)
            && tree.rain > 0.3;
        if !great {
            continue;
        }
        let at = center + Vec3::from(tree.offset).as_dvec3();
        let spot = (at * 4.0).round();
        let own = seed
            ^ mix((spot.x as i64 as u64) ^ mix((spot.y as i64 as u64) ^ mix(spot.z as i64 as u64)));
        if unit(own) > 0.012 {
            continue;
        }
        // (The very limbs and bark that are drawn.)
        let Some(standing) = Standing::of(tree, center) else {
            continue;
        };
        if tree.warmth >= OPEN_FROM {
            combs(&standing, own, plant, &mut new);
        } else if !tree.clad {
            // (A climber's leaves would close it.)
            new.extend(hole(&standing, own, plant));
        }
    }
    plants.extend(new);
}

/// Still air: where a tree stands when nothing moves it.
const STILL: Air = Air {
    wind: &|_| (Vec3::ZERO, false),
    seconds: 0.0,
};

/// The turn of a plant whose own first way points so.
fn turn_to(up: DVec3, way: DVec3) -> f32 {
    let (east, north) = ways(up);
    way.dot(north).atan2(way.dot(east)).rem_euclid(TAU) as f32
}

/// Metres that a plant so tall is drawn below its place.
fn sunk(tall: f64) -> f64 {
    (0.08 * tall).min(0.25)
}

/// Whether a limb still holds in a storm what hangs from the middle of it: a limb
/// bends in the wind and a comb does not, so that on a thin one it would hang in the
/// air beside it. Bees choose limbs that stand firm.
fn steady(standing: &Standing, middle: DVec3) -> bool {
    let (east, north) = ways(standing.foot.normalize());
    [east, north, -east, -north].iter().all(|way| {
        let wind = way.as_vec3() * 24.0;
        // (Gusts come and go: three moments far from each other.)
        [0.0, 11.0, 23.0].iter().all(|seconds| {
            let air = Air {
                wind: &|_| (wind, false),
                seconds: *seconds,
            };
            standing
                .touch(middle, 1.0, &air)
                .is_some_and(|t| t.away < 0.0)
        })
    })
}

/// Combs in the open: under limbs that are thick enough to carry one and not
/// too steep, away from the trunk, with nothing in their way.
fn combs(
    standing: &Standing,
    own: u64,
    plant: &dyn Fn(DVec3, Home, u8, f32, f32, f32) -> Plant,
    new: &mut Vec<Plant>,
) {
    let up = standing.foot.normalize();
    // One colony alone more often than many.
    let many = 1 + (COLONIES * unit(own ^ 1).powi(2)) as usize;
    let mut fit: Vec<(u64, Plant)> = Vec::new();
    for (n, (a, b, thick)) in standing.boughs().into_iter().enumerate() {
        let lot = mix(own ^ 0xB0 ^ ((n as u64) << 16));
        // Along the limb, uphill.
        let along = if (b - a).dot(up) < 0.0 { a - b } else { b - a };
        let rise = along.dot(up);
        let flat = along - up * rise;
        let run = flat.length();
        let middle = (a + b) * 0.5;
        let off = middle - standing.foot;
        let out = (off - up * off.dot(up)).length();
        if thick < 0.05 || run < 0.5 || out < 0.04 * f64::from(standing.tall) {
            continue;
        }
        let slope = (rise / run) as f32;
        let (form, hold) = (0..VARIANTS)
            .map(|k| (k, hold(k)))
            .min_by(|x, y| {
                (x.1.slope - slope)
                    .abs()
                    .total_cmp(&(y.1.slope - slope).abs())
            })
            .expect("three forms");
        // As wide as it likes to be, as the limb is straight, and no wider
        // than keeps its ends within the wood.
        let askew = f64::from((hold.slope - slope).abs()).max(0.01);
        let half = (0.28 + 0.27 * unit(lot))
            .min(0.46 * run)
            // (A thin limb is drawn three-sided: only half as thick, there.)
            .min(0.32 * f64::from(thick) / askew)
            .min(6.0 * f64::from(thick));
        if half < 0.22 {
            continue;
        }
        let tall = half / f64::from(hold.half);
        let foot = middle - up * (f64::from(hold.high) * tall);
        if off.dot(up) - f64::from(hold.high) * tall < COMB_HIGH {
            continue;
        }
        // Nothing of the tree in its way: below the limb the bark is far.
        let way = flat / run;
        let clear = [(0.0, 0.25), (-0.5, 0.45), (0.5, 0.65)]
            .iter()
            .all(|(u, v)| {
                let at = foot + way * (u * half) + up * (v * tall * f64::from(hold.high));
                (standing.touch(at, 0.12, &STILL)).is_none_or(|t| t.away > 0.05)
            });
        // And all its upper edge within the wood, as it is drawn.
        let held = [-0.9, -0.5, 0.0, 0.5, 0.9].iter().all(|u| {
            let at = middle + (way + up * f64::from(hold.slope)) * (u * half);
            (standing.touch(at, 1.0, &STILL)).is_some_and(|t| t.away < 0.0)
        });
        if !clear || !held || !steady(standing, middle) {
            continue;
        }
        fit.push((
            lot,
            plant(
                foot + up * sunk(tall),
                Home::Combs,
                form as u8,
                tall as f32,
                turn_to(up, way),
                unit(lot ^ 5) as f32,
            ),
        ));
    }
    fit.sort_by_key(|f| f.0);
    new.extend(fit.into_iter().take(many).map(|f| f.1));
}

/// The hole of bees that live within the trunk: over the undergrowth, up to
/// some three times the height of a man, and mostly on the side that has the
/// sun, which is what they choose.
fn hole(
    standing: &Standing,
    own: u64,
    plant: &dyn Fn(DVec3, Home, u8, f32, f32, f32) -> Plant,
) -> Option<Plant> {
    let up = standing.foot.normalize();
    let (east, north) = ways(up);
    // Towards the equator the sun stands.
    let sunny = if north.y * up.y > 0.0 { -north } else { north };
    (0..12u64).find_map(|k| {
        let lot = mix(own ^ 0xB1 ^ (k << 16));
        let high = 1.8 + 3.7 * unit(lot ^ 1).powf(1.5);
        // The middle of the trunk there: it leans and bends.
        let (a, b, thick) = (standing.boughs().into_iter())
            .filter(|(a, b, _)| {
                let (a, b) = ((*a - standing.foot).dot(up), (*b - standing.foot).dot(up));
                (a.min(b)..=a.max(b)).contains(&high)
            })
            .max_by(|x, y| x.2.total_cmp(&y.2))?;
        // (A trunk thinner than this holds no combs.)
        if thick < 0.15 {
            return None;
        }
        let share = (high - (a - standing.foot).dot(up)) / (b - a).dot(up);
        let middle = a + (b - a) * share;
        let turn = 0.42 * TAU * (2.0 * unit(lot ^ 2) - 1.0) * unit(lot ^ 6);
        let out = sunny * turn.cos() + east * turn.sin();
        let from = middle + out * (2.0 * f64::from(thick) + 0.3);
        let bark = standing.touch(from, 4.0 * thick + 1.0, &STILL)?;
        let faces = bark.faces.as_dvec3();
        // (On a wart, under an overhang or beside another limb it is no hole.)
        if faces.dot(up).abs() > 0.2 || (bark.at - middle).length() > 1.6 * f64::from(thick) {
            return None;
        }
        let faces = (faces - up * faces.dot(up)).normalize();
        let tall = 0.20 + 0.12 * unit(lot ^ 3);
        Some(plant(
            bark.at - up * (0.5 * tall - sunk(tall)),
            Home::BeeHole,
            (unit(lot ^ 4) * 2.99) as u8,
            tall as f32,
            // (Its own second way looks out; that is its first, and up.)
            turn_to(up, up.cross(faces)),
            unit(lot ^ 5) as f32,
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// Each builder lives where its country is, and nowhere else; none of
    /// their works is like the next.
    #[test]
    fn each_builder_has_its_country() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let mut found: BTreeMap<&str, Vec<(f32, f32, Piece)>> = BTreeMap::new();
        let mut places: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for k in 0..5000u32 {
            let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 5000.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
            let high = planet.unwatered(to, 400.0).value;
            if high < 5.0 {
                continue;
            }
            let c = planet.climate(to, high as f32);
            let all = planet.homes_near(to, 90.0);
            let mut by_site: BTreeMap<(&str, i64, u8), usize> = BTreeMap::new();
            for piece in all {
                let name = KINDS[kind_of(piece.home)].name;
                let family = match piece.home {
                    Home::Spire | Home::Turret | Home::Dome => "termites",
                    _ => name,
                };
                found
                    .entry(family)
                    .or_default()
                    .push((c.warmth, c.rain, piece));
                let square = PatchId::containing(piece.to, planet.homes_level());
                *by_site
                    .entry((
                        family,
                        i64::from(square.x) << 32 | i64::from(square.y),
                        piece.site,
                    ))
                    .or_default() += 1;
            }
            for ((family, _, _), many) in by_site {
                places.entry(family).or_default().push(many);
            }
        }
        for (name, all) in &found {
            let warm: Vec<f32> = all.iter().map(|a| a.0).collect();
            let (low, high) = (
                warm.iter().copied().fold(f32::MAX, f32::min),
                warm.iter().copied().fold(f32::MIN, f32::max),
            );
            let sites = &places[name];
            println!(
                "{name}: {} pieces at {} places (from {} to {} at one), where it is {low:.0} to {high:.0} degrees",
                all.len(),
                sites.len(),
                sites.iter().min().unwrap(),
                sites.iter().max().unwrap()
            );
            // No two of a kind are as tall and stand the same way.
            let mut tall: Vec<(i64, i64)> = all
                .iter()
                .map(|a| ((a.2.tall * 500.0) as i64, (a.2.turn * 50.0) as i64))
                .collect();
            tall.sort_unstable();
            tall.dedup();
            assert!(tall.len() * 10 > all.len() * 8, "{name}: all alike");
        }
        let of = |name: &str| found.get(name).map_or(&[][..], |v| &v[..]);
        assert!(of("termites").len() > 30 && of("termites").iter().all(|a| a.0 > 15.0));
        assert!(of("ant hill").len() > 10 && of("ant hill").iter().all(|a| a.0 < 15.0));
        assert!(of("mole hill").len() > 20 && of("mole hill").iter().all(|a| a.1 > 0.34));
        // Here one, there many.
        for family in ["termites", "ant hill"] {
            let sites = &places[family];
            assert!(
                sites.contains(&1) && sites.iter().any(|n| *n >= 3),
                "{family}: {sites:?}"
            );
        }
        assert!(places["mole hill"].iter().any(|n| *n >= 6));
    }

    /// Nests at the water stand in its shallows; nests on the rock stand high
    /// on steep walls.
    #[test]
    fn nests_are_where_their_birds_would_build() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let (mut reeds, mut ponds) = (0, 0);
        for k in 0..2500u32 {
            let y = 0.9 - 1.8 * (f64::from(k) + 0.5) / 2500.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
            if planet.unwatered(to, 400.0).value < 20.0 {
                continue;
            }
            for pond in planet.ponds_near(to, 900.0) {
                ponds += 1;
                for nest in planet.homes_near(pond.at, pond.long * 1.8 + 10.0) {
                    if nest.home != Home::ReedNest {
                        continue;
                    }
                    reeds += 1;
                    let water = planet.ground_and_water(nest.to, 1.0).1.expect("water");
                    assert!((0.0..0.6).contains(&water.deep), "{}", water.deep);
                    // Its rim stands out of the water.
                    assert!(nest.high + f64::from(nest.tall) > pond.level + 0.1);
                }
            }
            if ponds > 150 {
                break;
            }
        }
        println!("{reeds} nests of reeds at {ponds} ponds");
        assert!(reeds * 6 > ponds && reeds < 2 * ponds);
    }
}
