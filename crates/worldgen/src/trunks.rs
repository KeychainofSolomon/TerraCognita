//! The bark of plants as something to touch: where it is, which way it
//! faces, and how it moves.
//!
//! What is touched is **the very mesh that is drawn**, every bend, limb and
//! root of it, and it leans in the wind by the very numbers that the drawing
//! code uses ([`sway`] here and `sway` in `planet.wgsl` must stay alike). So
//! whoever leans on a tree leans on its bark, and whoever climbs one stays on
//! it when a gust takes the branch.
//!
//! **For whoever makes creatures climb:** [`Standing::touch`] gives the nearest
//! bark to a place, with the way it faces; [`Touch::hold`] is that spot on the
//! tree itself, which does not change as the tree moves, and
//! [`Standing::held`] tells where it is at another moment. Hold on to that,
//! and move along the bark by asking again a little further on.
//!
//! Foliage is no bark: one goes through leaves. Of fungi the whole flesh
//! counts, caps too.

use crate::flora::{Build, Dead, KINDS, Plant, VARIANTS, grow};
use glam::{DVec3, Vec3};
use std::sync::{Arc, OnceLock};

/// The solid part of one shape, in its own heights.
pub struct Wood {
    triangles: Vec<[Vec3; 3]>,
    /// The box about each eight of them, so that far ones are passed over.
    boxes: Vec<(Vec3, Vec3)>,
    /// How far it reaches from its axis.
    pub reach: f32,
    /// Dead wood: its beams, to stand on. See `flora::Shape::deck`.
    deck: Vec<Vec<(Vec3, f32)>>,
    flat: f32,
    /// A tree: the straight runs of its limbs. See `flora::Shape::boughs`.
    boughs: Vec<[(Vec3, f32); 2]>,
}

const EIGHT: usize = 8;

impl Wood {
    /// That of a shape, by its number (`Plant::shape`). Made once, when it is
    /// first asked for.
    pub fn of(shape: u16) -> Option<Arc<Wood>> {
        type Shelf = Vec<OnceLock<Option<Arc<Wood>>>>;
        static ALL: OnceLock<Shelf> = OnceLock::new();
        let all = ALL.get_or_init(|| {
            (0..KINDS.len() * VARIANTS)
                .map(|_| OnceLock::new())
                .collect()
        });
        let shape = usize::from(shape);
        all.get(shape)?
            .get_or_init(|| {
                let kind = &KINDS[shape / VARIANTS];
                if !solid(kind.build) {
                    return None;
                }
                let made = grow(kind, (shape / VARIANTS) as u64, shape % VARIANTS).full;
                let mut triangles: Vec<[Vec3; 3]> = made
                    .triangles
                    .chunks_exact(3)
                    // Below 0.5 is wood, and below 1 the flesh of a fungus.
                    .filter(|t| t.iter().all(|k| made.corners[usize::from(*k)].part < 1.0))
                    .map(|t| [0, 1, 2].map(|k| Vec3::from(made.corners[usize::from(t[k])].at)))
                    .collect();
                if triangles.is_empty() {
                    return None;
                }
                // Neighbours by height, so that the boxes are small.
                let middle = |t: &[Vec3; 3]| t[0].y + t[1].y + t[2].y;
                triangles.sort_by(|a, b| middle(a).total_cmp(&middle(b)));
                let boxes = triangles
                    .chunks(EIGHT)
                    .map(|some| {
                        some.iter().flatten().fold(
                            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
                            |(low, high), p| (low.min(*p), high.max(*p)),
                        )
                    })
                    .collect();
                let reach = triangles
                    .iter()
                    .flatten()
                    .map(|p| p.x.hypot(p.z))
                    .fold(0.0, f32::max);
                Some(Arc::new(Wood {
                    triangles,
                    boxes,
                    reach,
                    deck: made.deck,
                    flat: made.flat,
                    boughs: made.boughs,
                }))
            })
            .clone()
    }

    /// The nearest place on it within a distance, and which way it faces.
    fn nearest(&self, to: Vec3, within: f32) -> Option<(Vec3, Vec3)> {
        let mut best = within * within;
        let mut found: Option<(Vec3, Vec3, f32)> = None;
        for (some, (low, high)) in self.triangles.chunks(EIGHT).zip(&self.boxes) {
            if to.clamp(*low, *high).distance_squared(to) > best {
                continue;
            }
            for t in some {
                let at = on_triangle(to, t);
                let far = at.distance_squared(to);
                let faces = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
                // Of faces that meet in an edge, the one that looks at us most
                // tells whether we are within.
                let looks = (to - at).normalize_or_zero().dot(faces).abs();
                if far < best - 1.0e-9 || found.is_some_and(|f| far <= best + 1.0e-9 && looks > f.2)
                {
                    best = best.min(far);
                    found = Some((at, faces, looks));
                }
            }
        }
        found.map(|f| (f.0, f.1))
    }
}

/// What has bark or flesh to stand in one's way.
fn solid(build: Build) -> bool {
    matches!(
        build,
        Build::Grown
            | Build::Whorled
            | Build::Palm
            | Build::Cane
            | Build::Log
            | Build::Cap
            | Build::Stump
            | Build::Home
    )
}

/// The point of a triangle nearest to another.
fn on_triangle(p: Vec3, [a, b, c]: &[Vec3; 3]) -> Vec3 {
    let (ab, ac, ap) = (*b - *a, *c - *a, p - *a);
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return *a;
    }
    let bp = p - *b;
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return *b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return *a + ab * (d1 / (d1 - d3));
    }
    let cp = p - *c;
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return *c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return *a + ac * (d2 / (d2 - d6));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 {
        return *b + (*c - *b) * ((d4 - d3) / ((d4 - d3) + (d5 - d6)));
    }
    let whole = 1.0 / (va + vb + vc);
    *a + ab * (vb * whole) + ac * (vc * whole)
}

/// How strongly wind stirs things was judged by the wind ten metres up over
/// open ground; the wind that is asked for here is the one at the plant.
fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The height over its foot at which a corner asks for its wind, in metres.
pub fn asks_wind_at(corner_high: f32, tall: f32) -> f32 {
    (0.7 * corner_high.abs() * tall).clamp(0.8, 12.0)
}

/// How far the wind moves one corner of wood, in metres. **The drawing
/// code's `sway`, number for number**, for what is wood or a fungus's flesh.
///
/// `foot`: from the planet's middle; `corner`: in the plant's own heights;
/// `own`: the turn of the plant; `wind`: at [`asks_wind_at`], in m/s;
/// `finer`: whether the moving air near the eye is known (then `wind` is as
/// weak as it is close to the ground); `seconds`: the clock of the drawing
/// code, which begins anew after 4096.
#[allow(clippy::too_many_arguments)]
pub fn sway(
    foot: DVec3,
    up: Vec3,
    corner: Vec3,
    tall: f32,
    own: f32,
    wind: Vec3,
    finer: bool,
    seconds: f32,
) -> Vec3 {
    let at = asks_wind_at(corner.y, tall);
    let grows = if finer {
        5.3 / ((at + 0.05) / 0.05).ln()
    } else {
        1.0
    };
    let speed = wind.length() * grows;
    let along = if speed < 0.01 {
        (up.cross(Vec3::Y) + Vec3::new(1.0e-4, 0.0, 0.0)).normalize()
    } else {
        wind / wind.length().max(0.01)
    };
    let strong = smooth(0.0, 18.0, speed);
    let t = seconds * (std::f32::consts::TAU / 4096.0);
    let heading = (along + Vec3::splat(1.0e-4)).signum();
    let spot = foot.rem_euclid(DVec3::splat(1024.0)).as_vec3();
    let roll = (spot * heading).element_sum() * (std::f32::consts::TAU / 64.0);
    let gust = 0.5
        + 0.35 * (roll - t * 391.0 + 1.3 * (roll * 0.37 + t * 97.0).sin()).sin()
        + 0.15 * (roll * 4.0 - t * 1103.0 + own).sin();
    let flutter = (t * 1630.0 + own * 7.0).sin() * 0.6 + (t * 2609.0 + own * 3.0).sin() * 0.4;
    let gives = (1.2 / tall.max(0.1)).clamp(0.03, 1.0)
        * smooth(0.03, 0.25, corner.x.hypot(corner.z))
        * smooth(7.0, 20.0, speed);
    let high = corner.y * corner.y;
    let lean = (0.05 + 0.40 * strong * gust) + flutter * (0.02 + 0.05 * strong);
    let side = up.cross(along);
    let moved = (along * lean + side * flutter * 0.025) * high * tall * gives;
    moved - up * moved.dot(moved) / (2.0 * corner.y.abs() * tall).max(0.05)
}

/// The air at a moment, for whoever touches what it moves.
pub struct Air<'a> {
    /// The wind at a place, in m/s, and whether it is told finely there.
    pub wind: &'a dyn Fn(DVec3) -> (Vec3, bool),
    pub seconds: f32,
}

/// A plant where it stands.
#[derive(Clone, Copy, Debug)]
pub struct Standing {
    /// From the planet's middle; a little within the ground, as it is drawn.
    pub foot: DVec3,
    pub up: Vec3,
    pub tall: f32,
    pub turn: f32,
    pub shape: u16,
    x: Vec3,
    z: Vec3,
    /// Metres that its wood reaches from its axis.
    pub reach: f32,
}

/// A place on bark.
#[derive(Clone, Copy, Debug)]
pub struct Touch {
    /// From the planet's middle.
    pub at: DVec3,
    /// Which way the bark faces there.
    pub faces: Vec3,
    /// Metres from the place asked for; less than nothing if that lies within
    /// the wood.
    pub away: f32,
    /// The spot on the plant itself, which stays as it moves.
    pub hold: Vec3,
}

impl Standing {
    /// None for what has no wood to touch.
    pub fn of(plant: &Plant, center: DVec3) -> Option<Self> {
        // (What is lower than a knee one steps over; dead wood one steps on.)
        let least = if plant.kind().dead == Dead::No {
            0.9
        } else {
            0.4
        };
        if !solid(plant.kind().build) || plant.height < least {
            return None;
        }
        let wood = Wood::of(plant.shape)?;
        let ground = center + Vec3::from(plant.offset).as_dvec3();
        let up = ground.normalize();
        // (As `plant_point` in planet.wgsl turns it.)
        let mut east = up.cross(DVec3::Y);
        if east.length_squared() < 1.0e-4 {
            east = up.cross(DVec3::X);
        }
        let (up, east) = (up.as_vec3(), east.normalize().as_vec3());
        let north = up.cross(east);
        let (s, c) = plant.turn.sin_cos();
        let x = east * c + north * s;
        Some(Self {
            foot: ground - up.as_dvec3() * f64::from((plant.height * 0.08).min(0.25)),
            up,
            tall: plant.height,
            turn: plant.turn,
            shape: plant.shape,
            x,
            z: x.cross(up),
            reach: wood.reach * plant.height,
        })
    }

    /// Its own two ways along the ground: where its length and its width point.
    pub fn axes(&self) -> (Vec3, Vec3) {
        (self.x, self.z)
    }

    /// The straight runs of a tree's limbs in still air: from where to where,
    /// from the planet's middle, and half the thickness of the thinner end.
    pub fn boughs(&self) -> Vec<(DVec3, DVec3, f32)> {
        let Some(wood) = Wood::of(self.shape) else {
            return Vec::new();
        };
        let place = |p: Vec3| {
            self.foot + ((self.x * p.x + self.up * p.y + self.z * p.z) * self.tall).as_dvec3()
        };
        (wood.boughs.iter())
            .map(|[a, b]| (place(a.0), place(b.0), a.1.min(b.1) * self.tall))
            .collect()
    }

    fn within(&self, world: Vec3) -> Vec3 {
        Vec3::new(world.dot(self.x), world.dot(self.up), world.dot(self.z)) / self.tall
    }

    fn sways(&self, corner: Vec3, air: &Air) -> Vec3 {
        if KINDS[usize::from(self.shape) / VARIANTS].stiff() {
            return Vec3::ZERO;
        }
        // (The drawing code counts from the ground, not from the sunk foot.)
        let ground = self.foot + self.up.as_dvec3() * f64::from((self.tall * 0.08).min(0.25));
        let at = f64::from(asks_wind_at(corner.y, self.tall));
        let (wind, finer) = (air.wind)(ground + self.up.as_dvec3() * at);
        sway(
            ground,
            self.up,
            corner,
            self.tall,
            self.turn,
            wind,
            finer,
            air.seconds,
        )
    }

    /// Where a spot on the plant is at a moment.
    pub fn held(&self, hold: Vec3, air: &Air) -> DVec3 {
        let still = (self.x * hold.x + self.up * hold.y + self.z * hold.z) * self.tall;
        self.foot + (still + self.sways(hold, air)).as_dvec3()
    }

    /// Whether a place lies within one of its beams, if it is dead wood. The
    /// beams are the very lines that the drawn wood is built on, a little
    /// within its faces; stubs, splinters and roots are left out, so that
    /// whoever walks on it meets nothing that is not plainly there. Nor is
    /// what is thinner than an arm.
    fn in_a_beam(&self, wood: &Wood, at: DVec3) -> bool {
        let p = self.within((at - self.foot).as_vec3());
        wood.deck.iter().any(|beam| {
            beam.windows(2).any(|pair| {
                let ((a, wide), (b, narrow)) = (pair[0], pair[1]);
                // (What is thinner than an arm one treads down, or steps over.)
                if wide.max(narrow) * self.tall < 0.10 {
                    return false;
                }
                let along = b - a;
                let t = ((p - a).dot(along) / along.length_squared().max(1.0e-12)).clamp(0.0, 1.0);
                let mut off = p - (a + along * t);
                off.y /= wood.flat.max(0.05);
                off.length() < 0.96 * (wide + (narrow - wide) * t)
            })
        })
    }

    /// Dead wood under someone whose feet are at a place: the top of it in
    /// metres above the feet, or below them; `None` if it is in their way,
    /// and minus infinity if none of it is under them, or it is no dead
    /// wood. See [`crate::solid::footing`].
    pub fn floor(&self, feet: DVec3, step: f64, tall: f64) -> Option<f64> {
        let none = Some(f64::MIN);
        let Some(wood) = Wood::of(self.shape).filter(|w| !w.deck.is_empty()) else {
            return none;
        };
        let to = (feet - self.foot).as_vec3();
        let high = to.dot(self.up);
        if (to - self.up * high).length() > self.reach + 0.5 || high > self.tall + 0.5 {
            return none;
        }
        let there = |at: DVec3| self.in_a_beam(&wood, at);
        let low = -f64::from(high) - 0.3;
        crate::solid::footing(there, self.up.as_dvec3(), feet, step, tall, low)
    }

    /// The bark nearest to a place, if there is any within so many metres.
    pub fn touch(&self, at: DVec3, within: f32, air: &Air) -> Option<Touch> {
        let to = (at - self.foot).as_vec3();
        let high = to.dot(self.up);
        let aside = (to - self.up * high).length();
        // (What sways comes some way further.)
        let slack = within + 0.12 * self.tall;
        if high < -within || high > self.tall + within || aside > self.reach + slack {
            return None;
        }
        let wood = Wood::of(self.shape)?;
        // Where on the still plant that is: what the wind does there is taken
        // back. It changes little over a hand's breadth, so three looks do.
        let mut still = self.within(to);
        for _ in 0..3 {
            still = self.within(to - self.sways(still, air));
        }
        let (hold, faces) = wood.nearest(still, within / self.tall)?;
        let bark = self.held(hold, air);
        let faces = self.x * faces.x + self.up * faces.y + self.z * faces.z;
        let gap = (at - bark).as_vec3();
        // Wood is wound so that its faces look out.
        let side = if gap.dot(faces) < 0.0 { -1.0 } else { 1.0 };
        Some(Touch {
            at: bark,
            faces,
            away: gap.length() * side,
            hold,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standing(name: &str, tall: f32, turn: f32) -> Standing {
        let kind = KINDS.iter().position(|k| k.name == name).expect(name);
        let plant = Plant {
            offset: [0.0; 3],
            height: tall,
            turn,
            shape: (kind * VARIANTS + 1) as u16,
            row: 255,
            warmth: 10.0,
            rain: 0.6,
            tint: 0.0,
            clad: false,
            far: false,
            stone: [0; 4],
        };
        Standing::of(&plant, DVec3::new(0.4, 0.5, 0.77).normalize() * 6_371_000.0).expect("wood")
    }

    /// Round a trunk, every place just outside is outside, its axis is
    /// within, and what is touched lies on the bark.
    #[test]
    fn a_trunk_is_touched_where_its_bark_is() {
        let still = Air {
            wind: &|_| (Vec3::ZERO, false),
            seconds: 0.0,
        };
        for name in ["oak", "pine", "redwood", "elm"] {
            let Some(_) = KINDS.iter().find(|k| k.name == name) else {
                continue;
            };
            let tree = standing(name, 18.0, 1.1);
            let mut touched = 0;
            for k in 0..64 {
                let a = std::f32::consts::TAU * k as f32 / 64.0;
                let out = tree.x * a.cos() + tree.z * a.sin();
                let from = tree.foot + ((out * 2.5) + tree.up * 1.6).as_dvec3();
                let Some(t) = tree.touch(from, 3.0, &still) else {
                    continue;
                };
                touched += 1;
                assert!(t.away > 0.0, "{name}: {t:?}");
                // From the bark a hand further in one is within.
                let inside = t.at - t.faces.as_dvec3() * 0.05;
                let again = tree.touch(inside, 1.0, &still).unwrap();
                assert!(again.away < 0.0, "{name}: {again:?}");
                assert!(tree.held(t.hold, &still).distance(t.at) < 1.0e-3);
            }
            assert!(touched > 60, "{name}: {touched}");
        }
    }

    /// In a gale limbs move, the hold moves with them, and what is touched
    /// at each moment lies on the moved bark.
    #[test]
    fn a_hold_goes_with_the_branch() {
        let tree = standing("oak", 16.0, 0.4);
        let wood = Wood::of(tree.shape).unwrap();
        let gale = tree.x * 24.0;
        // The outermost limb there is.
        let limb = wood
            .triangles
            .iter()
            .map(|t| (t[0] + t[1] + t[2]) / 3.0)
            .max_by(|a, b| a.x.hypot(a.z).total_cmp(&b.x.hypot(b.z)))
            .unwrap();
        let mut far: f64 = 0.0;
        let at = |seconds: f32, hold: Vec3| {
            let wind = move |_: DVec3| (gale, false);
            tree.held(
                hold,
                &Air {
                    wind: &wind,
                    seconds,
                },
            )
        };
        let first = at(0.0, limb);
        for k in 0..80 {
            let seconds = 0.25 * k as f32;
            let wind = move |_: DVec3| (gale, false);
            let air = Air {
                wind: &wind,
                seconds,
            };
            let bark = at(seconds, limb);
            far = far.max(bark.distance(first));
            let t = tree.touch(bark, 0.5, &air).expect("bark");
            assert!(t.away.abs() < 0.02, "at {seconds}: {t:?}");
        }
        println!("the limb went {far:.2} m to and fro");
        assert!(far > 0.05);
        // The trunk itself stands.
        let foot = Vec3::new(0.0, 0.1, 0.0);
        assert!(at(0.0, foot).distance(at(3.0, foot)) < 1.0e-4);
    }
}
