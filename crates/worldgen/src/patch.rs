//! One square of ground, worked out point by point.

use crate::cube::PatchId;
use crate::terrain::Planet;
use glam::DVec3;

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
    /// its direction, and the difference in height.
    pub parent_offset: [f32; 3],
    pub parent_normal: [f32; 3],
    pub parent_height: f32,
    /// What grows here follows from these: warmth at sea level in degrees,
    /// rain, strangeness, crystal, pocket and kind (see `biome::Climate`).
    /// Then what the ground is made of where a volcano built it: from 0 to
    /// 1, how much it is that volcano's rock, and how fresh that rock is.
    pub climate: [f32; 13],
    /// Metres of river water over this ground, below nought how far it
    /// stands out of the water ([`DRY`] where no river is near); then which
    /// way the water runs, in metres a second.
    pub river: [f32; 4],
    /// How much silt that water carries, from 0 to 1.
    pub mud: f32,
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
    /// What stands on it, if its ground is fine enough to carry plants;
    /// sorted by shape. See `flora.rs`.
    pub plants: Vec<crate::flora::Plant>,
    /// What lives on it, where it lies under the sea. See `sea/place.rs`.
    pub life: Vec<crate::flora::Plant>,
}

/// Ground worked out in full precision, before it is stored.
#[derive(Clone, Copy)]
struct Ground {
    position: DVec3,
    normal: DVec3,
    height: f64,
    river: [f32; 4],
    mud: f32,
}

impl Ground {
    fn at(planet: &Planet, direction: DVec3, spacing: f64) -> Self {
        let (h, water) = planet.ground_and_water(direction, spacing);
        // A river's water is the surface, as the sea's is.
        let over = water.map_or(0.0, |w| w.deep.max(0.0));
        Self {
            mud: water.map_or(0.0, |w| w.mud as f32),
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

    fn between(a: Self, b: Self) -> Self {
        Self {
            position: (a.position + b.position) * 0.5,
            normal: a.normal + b.normal,
            height: (a.height + b.height) * 0.5,
            river: a.river,
            mud: a.mud,
        }
    }
}

impl PatchData {
    pub fn generate(planet: &Planet, id: PatchId) -> Self {
        const N: u32 = PATCH_CELLS;
        let spacing = PatchId::spacing(id.level, N) * planet.radius;
        let center = Ground::at(planet, id.direction(1, 1, 2), spacing).position;

        // The parent has every second point of this patch.
        let half = N / 2 + 1;
        let parent: Vec<Ground> = if id.level == 0 {
            Vec::new()
        } else {
            (0..half * half)
                .map(|k| id.direction(k % half * 2, k / half * 2, N))
                .map(|direction| Ground::at(planet, direction, spacing * 2.0))
                .collect()
        };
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

        let mut points = Vec::with_capacity(((N + 1) * (N + 1)) as usize);
        let mut grounds = Vec::with_capacity(points.capacity());
        for j in 0..=N {
            for i in 0..=N {
                let towards = id.direction(i, j, N);
                let own = Ground::at(planet, towards, spacing);
                grounds.push(own);
                let c = crate::biome::climate(towards.as_vec3(), 0.0, planet.pull())
                    .beside_water(own.river[0]);
                let up = if id.level == 0 { own } else { parent_at(i, j) };
                points.push(SurfacePoint {
                    offset: (own.position - center).as_vec3().to_array(),
                    normal: own.normal.as_vec3().to_array(),
                    height: own.height as f32,
                    parent_offset: (up.position - own.position).as_vec3().to_array(),
                    parent_normal: crate::cube::unit(up.normal).as_vec3().to_array(),
                    parent_height: (up.height - own.height) as f32,
                    river: own.river,
                    mud: own.mud,
                    climate: {
                        let [rock, fresh, silica] = planet.rock(towards);
                        let beds = planet.beds(towards, spacing);
                        [
                            c.warmth,
                            c.rain,
                            c.strange,
                            c.crystal,
                            c.pocket,
                            c.kind,
                            rock,
                            fresh,
                            silica,
                            planet.heat(towards),
                            beds.fold as f32,
                            beds.crystalline as f32,
                            beds.basalt as f32,
                        ]
                    },
                });
            }
        }
        let across = |i: u32, j: u32| {
            let at = |i: u32, j: u32| grounds[(j * (N + 1) + i) as usize];
            Ground::cut_across([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)])
        };
        let triangles = (0..N * N)
            .any(|k| across(k % N, k / N))
            .then(|| Self::cut(across));
        // Nothing grows without air, and this airless ground has no sea.
        // (It asks "is this a moon's ground?" where it means "is there air and
        // water here?": the green moon will need a better question.)
        let on_a_moon = planet.moon_land().is_some();
        let plants = if on_a_moon {
            Vec::new()
        } else {
            let mut plants = crate::flora::stand(
                planet.seed,
                planet.radius,
                planet.pull(),
                id,
                center,
                &points,
            );
            // Nothing of the land grows in a river, nor on the lip of its bank.
            if points.iter().any(|p| p.river[0] > -0.4) {
                plants.retain(|plant| {
                    let at = (center + glam::Vec3::from(plant.offset).as_dvec3()).normalize();
                    planet
                        .ground_and_water(at, spacing)
                        .1
                        .is_none_or(|w| w.deep < -0.35)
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
            plants
        };
        let life = if on_a_moon {
            Default::default()
        } else {
            crate::sea::place::stand(planet, id, center, &points)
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
            plants,
            life,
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
