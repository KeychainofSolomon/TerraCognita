//! One square of ground, worked out point by point.

use crate::cube::PatchId;
use crate::terrain::Planet;
use glam::DVec3;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// Squares along one side of a patch.
pub const PATCH_CELLS: u32 = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfacePoint {
    /// Metres from the patch centre. Under water, this is the sea surface.
    pub offset: [f32; 3],
    /// Direction the ground faces. Under water, this is the sea floor's.
    pub normal: [f32; 3],
    /// Metres above sea level; negative under water.
    pub height: f32,
    /// The parent patch's ground at the same spot: metres from `offset`,
    /// its direction, and the difference in height. A piece of cliff
    /// (`walls.rs`) has no parent, and puts here how much of the sky the point
    /// sees, and a 1.
    pub parent_offset: [f32; 3],
    pub parent_normal: [f32; 3],
    pub parent_height: f32,
    /// What grows here follows from these: warmth at sea level in degrees,
    /// rain, strangeness, crystal, pocket and kind (see `biome::Climate`).
    /// Then what the ground is made of where a volcano built it: from 0 to
    /// 1, how much it is that volcano's rock, and how fresh that rock is.
    /// Last, how much of the steps in its layers of rock the ground is too
    /// coarse here to hold.
    pub climate: [f32; 14],
    /// Metres of river water over this ground, below nought how far it
    /// stands out of the water ([`DRY`] where no river is near); then which
    /// way the water runs, in metres a second.
    pub river: [f32; 4],
    /// How much silt that water carries, from 0 to 1.
    pub mud: f32,
    /// From 1, all blown sand, to -1, where the wind has left only stones.
    pub blown: f32,
    /// From 0 to 1: how black fire has left the ground (`burns.rs`).
    pub burnt: f32,
}

impl SurfacePoint {
    /// One that shows nothing.
    pub(crate) fn speck() -> Self {
        Self {
            offset: [0.0; 3],
            normal: [0.0, 1.0, 0.0],
            height: 100.0,
            parent_offset: [0.0, 1.0, 0.0],
            parent_normal: [0.0, 1.0, 0.0],
            parent_height: 0.0,
            climate: [0.0; 14],
            river: [DRY, 0.0, 0.0, 0.0],
            mud: 0.0,
            blown: 0.0,
            burnt: 0.0,
        }
    }
}

/// What stands for "no river near".
pub const DRY: f32 = -40.0;

#[derive(Clone, Debug)]
pub struct PatchData {
    pub id: PatchId,
    /// Metres from the planet's centre.
    pub center: DVec3,
    /// Rows of `PATCH_CELLS + 1` points, then the skirt: a copy of each edge, lowered.
    pub points: Vec<SurfacePoint>,
    /// Its triangles, if its ground bends so much that the shared list
    /// (`PatchData::triangles`) would show teeth; laid out in the same way.
    pub triangles: Option<Vec<u16>>,
    /// Where pieces of cliff with an inside stand on it (`walls.rs`): which
    /// they are, and its triangles without the squares that they take the
    /// place of. After those of the others follow the squares beside the
    /// hole once more, facing down.
    pub open: Option<(Vec<PatchId>, Vec<u16>)>,
    /// What stands on it, if its ground is fine enough to carry plants;
    /// sorted by shape. See `flora.rs`.
    pub plants: Vec<crate::flora::Plant>,
    /// What lives on it, where it lies under the sea. See `sea/place.rs`.
    pub life: Vec<crate::flora::Plant>,
    /// The far wood on it, by step and then by sort.
    pub wood: Vec<crate::flora::Clump>,
}

/// Ground worked out in full precision, before it is stored.
#[derive(Clone, Copy)]
pub(crate) struct Ground {
    position: DVec3,
    normal: DVec3,
    height: f64,
    river: [f32; 4],
    mud: f32,
    blown: f32,
}

/// The points of the patches made last. Finer ground is made soon after the
/// coarser under it, and needs its points; making them anew was a sixth of
/// the work.
#[derive(Default)]
pub(crate) struct Lately(Mutex<VecDeque<Points>>);

/// Whose points, in what state of the ground, and the points.
type Points = (PatchId, u64, Arc<Vec<Ground>>);

impl Lately {
    /// How many are kept: some half a megabyte each.
    const MOST: usize = 96;

    fn of(&self, id: PatchId, state: u64) -> Option<Arc<Vec<Ground>>> {
        let kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        kept.iter()
            .find(|k| k.0 == id && k.1 == state)
            .map(|k| k.2.clone())
    }

    fn keep(&self, id: PatchId, state: u64, points: Arc<Vec<Ground>>) {
        let mut kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        kept.retain(|k| k.0 != id);
        if kept.len() >= Self::MOST {
            kept.pop_front();
        }
        kept.push_back((id, state, points));
    }
}

impl Ground {
    fn at(planet: &Planet, direction: DVec3, spacing: f64) -> Self {
        let (h, water, blown) = planet.ground_water_and_sand(direction, spacing);
        // A river's water is the surface, as the sea's is.
        let over = water.map_or(0.0, |w| w.deep.max(0.0));
        Self {
            mud: water.map_or(0.0, |w| w.mud as f32),
            blown: blown as f32,
            river: water.map_or([DRY, 0.0, 0.0, 0.0], |w| {
                let runs = w.runs.as_vec3();
                [(w.deep as f32).max(DRY), runs.x, runs.y, runs.z]
            }),
            position: direction * (planet.radius + (h.value + over).max(0.0)),
            normal: planet.normal(direction, h),
            height: h.value,
        }
    }

    /// Which way to cut the square between four points, `a` and `c` at
    /// opposite corners, `b` and `d` at the others: from `b` to `d`, rather
    /// than from `a` to `c` as squares are cut where it hardly matters?
    ///
    /// The cut goes the way in which the ground bends least. So it runs
    /// along the rim of a cliff or the crest of a ridge. Cut across it,
    /// every square would leave a notch, and rims would be saws.
    fn cut_across([a, b, c, d]: [Self; 4]) -> bool {
        a.normal.distance(c.normal) > b.normal.distance(d.normal) + 0.06
    }

    /// This, moved a share of the way to another.
    fn towards(self, other: Self, share: f64) -> Self {
        Self {
            position: self.position.lerp(other.position, share),
            normal: self.normal.lerp(other.normal, share),
            height: self.height + (other.height - self.height) * share,
            river: self.river,
            mud: self.mud,
            blown: self.blown,
        }
    }

    fn between(a: Self, b: Self) -> Self {
        Self {
            position: (a.position + b.position) * 0.5,
            normal: a.normal + b.normal,
            height: (a.height + b.height) * 0.5,
            river: a.river,
            mud: a.mud,
            blown: a.blown,
        }
    }
}

impl PatchData {
    pub fn generate(planet: &Planet, id: PatchId) -> Self {
        const N: u32 = PATCH_CELLS;
        let _t = crate::stopwatch::watch(crate::stopwatch::Part::Patch);
        let spacing = PatchId::spacing(id.level, N) * planet.radius;
        let center = Ground::at(planet, id.direction(1, 1, 2), spacing).position;

        // The parent has every second point of this patch.
        let half = N / 2 + 1;
        let coarse = crate::stopwatch::watch(crate::stopwatch::Part::Coarse);
        // (Lava that runs, and what falls, change the ground: points from
        // before that are of no use.)
        let state = planet.ground_state();
        let known = id
            .parent()
            .zip(state)
            .and_then(|(above, state)| planet.lately.of(above, state));
        let parent: Vec<Ground> = if let Some(above) = known {
            let from = |v: u32| v % 2 * (N / 2);
            let (x, y) = (from(id.x), from(id.y));
            (0..half * half)
                .map(|k| above[((y + k / half) * (N + 1) + x + k % half) as usize])
                .collect()
        } else if id.level == 0 {
            Vec::new()
        } else {
            (0..half * half)
                .map(|k| id.direction(k % half * 2, k / half * 2, N))
                .map(|direction| Ground::at(planet, direction, spacing * 2.0))
                .collect()
        };
        drop(coarse);
        // Between its points the parent is flat, its squares cut as it cuts them itself.
        let parent_at = |i: u32, j: u32| {
            let at = |i: u32, j: u32| parent[(j / 2 * half + i / 2) as usize];
            match (i % 2, j % 2) {
                (0, 0) => at(i, j),
                (1, 0) => Ground::between(at(i - 1, j), at(i + 1, j)),
                (0, 1) => Ground::between(at(i, j - 1), at(i, j + 1)),
                _ => {
                    let (a, b) = (at(i - 1, j - 1), at(i + 1, j - 1));
                    let (c, d) = (at(i + 1, j + 1), at(i - 1, j + 1));
                    if Ground::cut_across([a, b, c, d]) {
                        Ground::between(b, d)
                    } else {
                        Ground::between(a, c)
                    }
                }
            }
        };

        // Pieces of cliff that stand on it.
        let walls = if id.level >= crate::walls::OPEN_FROM {
            let reach = 0.75 * f64::from(N) * spacing;
            let _t = crate::stopwatch::watch(crate::stopwatch::Part::Cliffs);
            planet.walls_near(id.direction(1, 1, 2), reach)
        } else {
            Vec::new()
        };
        // The climate changes over kilometres: where points lie closer than
        // a hundred metres every eighth is asked, and between them it runs
        // straight. (On an edge from what lies on that edge alone, so that
        // neighbours agree.)
        const EVERY: u32 = 8;
        let across_climate = N / EVERY + 1;
        let corners = (0..across_climate * across_climate)
            .map(|k| id.direction(k % across_climate * EVERY, k / across_climate * EVERY, N));
        let fine = spacing < 100.0;
        // With each how high the country lies there at large.
        let climates: Vec<(crate::biome::Climate, f64)> = if fine {
            let _t = crate::stopwatch::watch(crate::stopwatch::Part::Makeup);
            corners
                .map(|at| {
                    let wide = planet.unwatered(at, crate::biome::COUNTRY).value;
                    (planet.climate(at, 0.0), wide)
                })
                .collect()
        } else {
            Vec::new()
        };
        let between = |i: u32, j: u32| {
            let (a, b) = (
                (i / EVERY).min(N / EVERY - 1),
                (j / EVERY).min(N / EVERY - 1),
            );
            let part = |v: u32, low: u32| (v - low * EVERY) as f32 / EVERY as f32;
            let at = |x: u32, y: u32| climates[(y * across_climate + x) as usize];
            (
                [at(a, b), at(a + 1, b), at(a, b + 1), at(a + 1, b + 1)],
                part(i, a),
                part(j, b),
            )
        };
        let climate_at = |i: u32, j: u32| {
            if !fine {
                return planet.climate(id.direction(i, j, N), 0.0);
            }
            let ([a, b, c, d], x, y) = between(i, j);
            a.0.towards(b.0, x).towards(c.0.towards(d.0, x), y)
        };
        let wide_at = |i: u32, j: u32| {
            if !fine {
                return 0.0;
            }
            let ([a, b, c, d], x, y) = between(i, j);
            let (x, y) = (f64::from(x), f64::from(y));
            (a.1 * (1.0 - x) + b.1 * x) * (1.0 - y) + (c.1 * (1.0 - x) + d.1 * x) * y
        };
        let mut points = Vec::with_capacity(((N + 1) * (N + 1)) as usize);
        let mut grounds = Vec::with_capacity(points.capacity());
        for j in 0..=N {
            for i in 0..=N {
                let towards = id.direction(i, j, N);
                let own = {
                    let _t = crate::stopwatch::watch(crate::stopwatch::Part::Points);
                    Ground::at(planet, towards, spacing)
                };
                grounds.push(own);
                let mut up = if id.level == 0 { own } else { parent_at(i, j) };
                let still = walls
                    .iter()
                    .map(|w| w.holds_still(own.position))
                    .fold(0.0, f64::max);
                if still > 0.0 {
                    up = up.towards(own, still);
                }
                points.push(SurfacePoint {
                    offset: (own.position - center).as_vec3().to_array(),
                    normal: own.normal.as_vec3().to_array(),
                    height: own.height as f32,
                    parent_offset: (up.position - own.position).as_vec3().to_array(),
                    parent_normal: crate::cube::unit(up.normal).as_vec3().to_array(),
                    parent_height: (up.height - own.height) as f32,
                    river: own.river,
                    mud: own.mud,
                    blown: own.blown,
                    burnt: 0.0,
                    climate: {
                        let rises = own.normal.dot(towards).clamp(0.05, 1.0);
                        let climbs = (1.0 - rises * rises).sqrt() / rises;
                        let _t = crate::stopwatch::watch(crate::stopwatch::Part::Makeup);
                        crate::biome::makeup_beside_water(
                            planet.makeup_in(towards, spacing, climbs, {
                                let mut c = climate_at(i, j);
                                if planet.has_plates() && own.height > 0.0 {
                                    let below = wide_at(i, j) - own.height;
                                    c = c.lying(below as f32, spacing as f32);
                                    let sunny = crate::warmth::sunny_side(towards, own.normal);
                                    let (warmer, wetter) = crate::warmth::by_the_sun(sunny);
                                    c.warmth += warmer as f32;
                                    c.rain = (c.rain + wetter as f32).clamp(0.0, 1.0);
                                }
                                c
                            }),
                            own.river[0],
                        )
                    },
                });
            }
        }
        let grounds = Arc::new(grounds);
        if let Some(state) = state {
            planet.lately.keep(id, state, grounds.clone());
        }
        let across = |i: u32, j: u32| {
            let at = |i: u32, j: u32| grounds[(j * (N + 1) + i) as usize];
            Ground::cut_across([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)])
        };
        let triangles = (0..N * N)
            .any(|k| across(k % N, k / N))
            .then(|| Self::cut(across));
        let taken = |p: DVec3| walls.iter().any(|w| w.takes(p));
        let open = {
            let _t = crate::stopwatch::watch(crate::stopwatch::Part::Cliffs);
            let mut list = triangles.clone().unwrap_or_else(Self::triangles);
            // What is ground's and what the piece's is asked of the ground as
            // the piece knows it, however coarse this patch is: were each to
            // go by its own height, there would be places that neither has.
            let (gone, covered): (Vec<bool>, Vec<bool>) = grounds
                .iter()
                .map(|g| {
                    let Some(w) = walls.iter().find(|w| w.near(g.position)) else {
                        return (false, false);
                    };
                    let to = crate::cube::unit(g.position);
                    let exact = to * (planet.radius + planet.height(to, w.cell).value);
                    (w.takes(exact), w.covers(exact))
                })
                .unzip();
            let row = N as usize + 1;
            let mut any = false;
            // Near by a square goes as soon as the piece reaches it, for the
            // piece goes on for some metres beyond; wide squares far away
            // only when they lie wholly within it, or there would be gaps.
            let near = spacing < 3.0;
            let goes = |corners: &[usize]| {
                if near {
                    corners.iter().any(|i| gone[*i]) && corners.iter().all(|i| covered[*i])
                } else {
                    corners.iter().all(|i| gone[*i])
                }
            };
            let (tops, curtains) = list.split_at_mut((N * N * 6) as usize);
            for (k, square) in tops.chunks_mut(6).enumerate() {
                let a = k / N as usize * row + k % N as usize;
                if goes(&[a, a + 1, a + row, a + row + 1]) {
                    square.fill(square[0]);
                    any = true;
                }
            }
            // With the ground go the curtains that hang from it.
            for (k, square) in curtains.chunks_mut(6).enumerate() {
                let (side, k) = (k as u32 / N, k as u32 % N);
                if goes(&[
                    edge_point(side, k) as usize,
                    edge_point(side, k + 1) as usize,
                ]) {
                    square.fill(square[0]);
                    any = true;
                }
            }
            // Where coarse ground stands higher than the piece's edge one looks
            // under it, as under a carpet: so beside the hole it has a back.
            let n = N as i32;
            let empty = |i: i32, j: i32| {
                (0..n).contains(&i) && (0..n).contains(&j) && {
                    let at = (j * n + i) as usize * 6;
                    list[at] == list[at + 1]
                }
            };
            let mut backs: Vec<u16> = Vec::new();
            for k in 0..n * n {
                let (i, j) = (k % n, k / n);
                let beside =
                    !empty(i, j) && (-3..=3).any(|dj| (-3..=3).any(|di| empty(i + di, j + dj)));
                if beside {
                    let at = k as usize * 6;
                    backs.extend(list[at..at + 6].iter().rev());
                }
            }
            list.extend(backs);
            any.then(|| (walls.iter().map(|w| w.id).collect(), list))
        };
        // Nothing grows without air, and this airless ground has no sea.
        // (It asks "is this a moon's ground?" where it means "is there air and
        // water here?": the green moon will need a better question.)
        let on_a_moon = !planet.has_plates();
        if !on_a_moon && planet.deep_land().is_none() {
            crate::burns::blacken(planet, center, &mut points);
        }
        let growing = crate::stopwatch::watch(crate::stopwatch::Part::Plants);
        let plants = if planet.deep_land().is_some() {
            let mut plants = Vec::new();
            crate::beneath::furnish(planet, id, spacing, &points, center, &mut plants);
            crate::laws::settle(&mut plants, planet.pull());
            plants
        } else if on_a_moon {
            Vec::new()
        } else {
            let standing = crate::stopwatch::watch(crate::stopwatch::Part::Stand);
            let mut plants = crate::flora::stand(
                planet.seed,
                planet.radius,
                planet.pull(),
                planet.floods as f32,
                id,
                center,
                &points,
                &|to| planet.under_soil(to),
            );
            drop(standing);
            // Hardly anything holds on to a cliff; but some things hang there.
            crate::crags::clear(planet, id, spacing, center, &points, &mut plants);
            // Nothing of the land grows in a river, nor on the lip of its bank.
            if points.iter().any(|p| p.river[0] > -0.4) {
                plants.retain(|plant| {
                    let at = (center + glam::Vec3::from(plant.offset).as_dvec3()).normalize();
                    let dry = |at: DVec3| {
                        planet
                            .ground_and_water(at, spacing)
                            .1
                            .is_none_or(|w| w.deep < -0.35)
                    };
                    if !dry(at) {
                        // A wood can stand in still shallow water: trees with
                        // wet feet, and what has fallen and drowned among
                        // them. Not in a river, which takes them along.
                        let stands = plant.kind().feet == crate::flora::Feet::Wading
                            && plant.kind().on == crate::flora::Stand::Marsh
                            && plant.height > 2.0;
                        return stands
                            && planet.ground_and_water(at, spacing).1.is_some_and(|w| {
                                w.lake.is_some() && w.deep < 0.7 && w.wide == 0.0
                            });
                    }
                    // The owner: "land shrubbery shouldn't be allowed to touch
                    // freshwater like that unless specified." What is not made
                    // for wet feet keeps off the water by its own width, however
                    // steep the bank: a bush more than a herb, a tree's trunk
                    // a stride.
                    let kind = plant.kind();
                    if kind.feet != crate::flora::Feet::Dry || kind.stiff() {
                        return true;
                    }
                    let wide = match kind.storey {
                        crate::flora::Storey::Herb => return true,
                        crate::flora::Storey::Brush => 0.5 * plant.height,
                        _ => 0.12 * plant.height,
                    }
                    .clamp(0.6, 2.5);
                    let (east, north) = at.any_orthonormal_pair();
                    [east, -east, north, -north]
                        .into_iter()
                        .all(|way| dry((at + way * (f64::from(wide) / planet.radius)).normalize()))
                });
            }
            // What belongs to fresh water: stones, reeds and lilies.
            crate::fresh::fill(planet, id, spacing, center, &mut points, &mut plants);
            crate::fresh::strew(planet, id, spacing, center, &points, &mut plants);
            crate::oases::plant(planet, id, spacing, center, &points, &mut plants);
            {
                let _t = crate::stopwatch::watch(crate::stopwatch::Part::Loose);
                crate::boulders::lay(planet, id, center, &points, &mut plants);
                crate::fairy::lay(planet, id, center, &points, &mut plants);
                crate::deadwood::lay(planet, id, center, &points, &mut plants);
                crate::homes::lay(planet, id, center, &points, &mut plants);
                crate::burns::lay(planet, center, &points, &mut plants);
            }
            // What grew where a wall has worn is gone with the ground.
            if !walls.is_empty() {
                // (Not what was built on the rock of the wall itself: `homes.rs`.)
                plants.retain(|p| {
                    p.kind().home == crate::flora::Home::StickNest
                        || !taken(center + glam::Vec3::from(p.offset).as_dvec3())
                });
            }
            // The Builders' floor stays clear before their gate.
            let gate = planet.gate().up * planet.radius;
            if (center / center.length() * planet.radius).distance(gate)
                < crate::flora::widest_patch(planet.radius) + 20.0
            {
                plants.retain(|p| {
                    let at = center + glam::Vec3::from(p.offset).as_dvec3();
                    at.normalize().distance(gate / planet.radius) * planet.radius
                        > crate::gate::stand::CLEAR
                });
            }
            // On a lava flow only so much grows as has had time to come.
            if planet.flows().is_some() {
                plants.retain(|plant| {
                    let at = (center + glam::Vec3::from(plant.offset).as_dvec3()).normalize();
                    // The owner: "make lava remove any plants in its path
                    // and in a decent range around it". Lava that runs
                    // kills by its heat what stands on it and near it.
                    let scorched = planet.live().scorched(at, planet.radius);
                    if scorched > 0.0 {
                        let lot = (plant.offset[2].to_bits()
                            ^ plant.offset[0].to_bits().rotate_left(7))
                        .wrapping_mul(0x85eb_ca6b)
                            >> 8;
                        if f64::from(lot) / f64::from(1u32 << 24) < scorched {
                            return false;
                        }
                    }
                    let Some((years, silica)) = planet.young_rock(at) else {
                        return true;
                    };
                    let grows = Planet::takes_root(
                        years,
                        silica,
                        f64::from(plant.rain),
                        f64::from(plant.height),
                    );
                    // Which ones stand is each plant's own lot.
                    let lot = (plant.offset[0].to_bits()
                        ^ plant.offset[2].to_bits().rotate_left(13))
                    .wrapping_mul(0x9e37_79b9)
                        >> 8;
                    f64::from(lot) / f64::from(1u32 << 24) < grows
                });
            }
            // Last of all: whatever came to stand here answers to the pull.
            crate::laws::settle(&mut plants, planet.pull());
            plants
        };
        drop(growing);
        let living = crate::stopwatch::watch(crate::stopwatch::Part::Life);
        let life = if on_a_moon {
            Default::default()
        } else {
            crate::sea::place::stand(planet, id, center, &points)
        };
        drop(living);
        // The woods as they are seen from kilometres off. (None on new rock.)
        let wood = if on_a_moon || planet.deep_land().is_some() {
            Vec::new()
        } else {
            let _t = crate::stopwatch::watch(crate::stopwatch::Part::Wood);
            let mut wood = crate::flora::far_wood(
                planet.seed,
                planet.radius,
                planet.pull(),
                planet.floods as f32,
                id,
                center,
                &points,
                &|to| planet.under_soil(to),
            );
            if planet.flows().is_some() {
                wood.retain(|c| {
                    let at = center + glam::Vec3::from(c.offset).as_dvec3();
                    planet.young_rock(at.normalize()).is_none()
                });
            }
            // Nor where a hot fire went through, until the wood is back.
            let burns = crate::burns::near_patch(planet, center, &points);
            if !burns.is_empty() {
                wood.retain(|c| {
                    let to = (center + glam::Vec3::from(c.offset).as_dvec3()).normalize();
                    !(burns.iter())
                        .filter_map(|b| b.over(to, planet.radius))
                        .any(|b| b.cleared())
                });
            }
            wood
        };
        // A curtain below each edge hides hairline gaps beside patches that are still coarse.
        for side in 0..4 {
            for k in 0..=N {
                let top = points[edge_point(side, k) as usize];
                let down = id.direction(1, 1, 2).as_vec3() * (spacing * -1.5) as f32;
                let offset = (glam::Vec3::from(top.offset) + down).to_array();
                points.push(SurfacePoint { offset, ..top });
            }
        }
        Self {
            id,
            center,
            points,
            triangles,
            open,
            plants,
            life,
            wood,
        }
    }

    /// Corner numbers of every triangle, for all patches without their own.
    pub fn triangles() -> Vec<u16> {
        Self::cut(|_, _| false)
    }

    /// Corner numbers of every triangle: first the squares of the ground,
    /// then the curtains. `across` says which squares are cut the other way.
    fn cut(across: impl Fn(u32, u32) -> bool) -> Vec<u16> {
        let row = PATCH_CELLS as u16 + 1;
        let mut out = Vec::with_capacity((PATCH_CELLS * PATCH_CELLS * 6) as usize);
        for j in 0..PATCH_CELLS as u16 {
            for i in 0..PATCH_CELLS as u16 {
                let a = j * row + i;
                let (b, c, d) = (a + 1, a + row + 1, a + row);
                if across(i.into(), j.into()) {
                    out.extend([a, b, d, b, c, d]);
                } else {
                    out.extend([a, b, c, a, c, d]);
                }
            }
        }
        // Curtains face outwards, away from the patch.
        for side in 0..4u32 {
            let first = (PATCH_CELLS + 1) * (PATCH_CELLS + 1) + side * (PATCH_CELLS + 1);
            for k in 0..PATCH_CELLS {
                let (mut a, mut b) = (edge_point(side, k), edge_point(side, k + 1));
                let (mut low_a, mut low_b) = (first + k, first + k + 1);
                if matches!(side, 1 | 2) {
                    (a, b, low_a, low_b) = (b, a, low_b, low_a);
                }
                out.extend([low_a, low_b, b, low_a, b, a].map(|i| i as u16));
            }
        }
        out
    }
}

/// Number of the `k`-th point along a side: bottom row, top row, left column, right column.
fn edge_point(side: u32, k: u32) -> u32 {
    const N: u32 = PATCH_CELLS;
    match side {
        0 => k,
        1 => N * (N + 1) + k,
        2 => k * (N + 1),
        _ => k * (N + 1) + N,
    }
}
