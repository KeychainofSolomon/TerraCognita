//! Outcrops as they are seen from afar: all of a wide square joined to one
//! body, each cut in cells so wide that they are about as large in the
//! picture as those near by.

use super::*;
use crate::rock::Kind;

/// How many levels wider such a square is than those that outcrops are
/// planned in: some 770 m for the low ones, some 3.4 km for the great ones.
const WIDER: u8 = 4;
const WIDER_TALL: u8 = 3;
/// Points that one body may have: its triangles count in 16 bits.
const MOST: usize = 60_000;

/// Part of a square, to be drawn as a patch of ground.
pub struct Afar {
    pub center: DVec3,
    pub points: Vec<SurfacePoint>,
    pub triangles: Vec<u16>,
}

/// How a square is to be cut.
#[derive(Clone, Copy, Debug)]
pub struct Cutting {
    /// Metres to a cell.
    pub cell: f64,
    /// Metres that a thing must stand high to be worth it.
    pub least: f64,
    /// Metres between the points of the ground that is drawn there. It is
    /// smoother than the ground is, and what stands on it stands on that.
    pub spacing: f64,
}

impl Planet {
    fn wide_level(&self, tall: bool) -> u8 {
        if tall {
            self.tall_level().saturating_sub(WIDER_TALL).max(1)
        } else {
            self.rock_level().saturating_sub(WIDER).max(1)
        }
    }

    /// Metres from the middle of a wide square to its corners.
    pub fn wide_reach(&self, tall: bool) -> f64 {
        std::f64::consts::FRAC_PI_2 * self.radius / f64::from(1u32 << self.wide_level(tall).min(31))
            * std::f64::consts::FRAC_1_SQRT_2
    }

    /// The wide squares within so many metres of a place, for the great ones
    /// or the low ones.
    pub fn wide_squares(&self, direction: DVec3, reach: f64, tall: bool) -> Vec<PatchId> {
        if !self.has_plates() {
            return Vec::new();
        }
        let level = self.wide_level(tall);
        let side = self.wide_reach(tall) * std::f64::consts::SQRT_2;
        self.squares_near(direction, reach, level, side)
    }

    /// All that is planned in a wide square.
    pub fn outcrops_of(&self, wide: PatchId, tall: bool) -> Vec<Arc<Outcrop>> {
        let level = if tall {
            self.tall_level()
        } else {
            self.rock_level()
        };
        let n = 1u32 << (level - wide.level);
        (0..n * n)
            .flat_map(|k| {
                let id = PatchId {
                    level,
                    x: wide.x * n + k % n,
                    y: wide.y * n + k / n,
                    ..wide
                };
                if tall {
                    self.tall_in(id).to_vec()
                } else {
                    self.outcrops_in(id).to_vec()
                }
            })
            .collect()
    }

    /// Cuts all that stands in a wide square and joins it.
    pub fn afar(&self, wide: PatchId, tall: bool, cutting: Cutting) -> Vec<Afar> {
        let mut out: Vec<Afar> = Vec::new();
        for plan in self.outcrops_of(wide, tall) {
            let high = if plan.masses.is_empty() {
                1.7 * plan.fallen.iter().map(|f| f.half.z).fold(0.0, f64::max)
            } else {
                plan.high()
            };
            if high < cutting.least {
                continue;
            }
            // (Drums of a metre are not seen in cells of three.)
            let cell = match plan.make.kind {
                Kind::Basalt => cutting.cell.min(1.6),
                _ => cutting.cell,
            };
            let made = self.raise(&plan, cell, DVec3::ZERO);
            if made.triangles.len() < 12 {
                continue;
            }
            let middle = plan.middle().normalize();
            let sinks =
                self.height(middle, cutting.spacing).value - self.height(middle, cell).value;
            if out
                .last()
                .is_none_or(|o| o.points.len() + made.points.len() > MOST)
            {
                out.push(Afar {
                    center: made.center,
                    points: Vec::new(),
                    triangles: Vec::new(),
                });
            }
            let Some(own) = out.last_mut() else { continue };
            let off = (made.center - own.center + middle * sinks).as_vec3();
            let first = own.points.len() as u16;
            own.points.extend(made.points.into_iter().map(|mut p| {
                p.offset = (glam::Vec3::from(p.offset) + off).to_array();
                p
            }));
            own.triangles
                .extend(made.triangles.iter().map(|t| t + first));
        }
        out
    }
}
