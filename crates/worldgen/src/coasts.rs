//! Coasts: how the shore wanders.
//!
//! The plates' history draws a shore in cells of 57 km. Below that the sea
//! found capes and bays when it last rose, with lesser ones on them, down to
//! the smallest: hard rock stands forward and soft rock lies back. Where rivers
//! had cut down to the lower sea of an ice age, or ice had filled the valleys,
//! it reaches further in, in long narrow arms. And many coasts are smooth: sand
//! has closed them, or a young range falls straight into the sea. So how ragged
//! a coast is belongs to its stretch of land.
//!
//! The shore is not dug, but moved: near a shore the ground at a place is read
//! from some kilometres beside it. So a steep coast stays steep, a shelf keeps
//! its depth, and nothing far from a shore is changed. (Dug valleys were tried:
//! they made a maze of canals with ring-shaped islands.)
//!
//! And `Coasts` measures what came of it, for no eye sees on a map of a whole
//! world that its shores are too smooth.

use crate::Planet;
use crate::atlas::{Atlas, Sample};
use crate::field::Field;
use crate::noise::{gradient, visible};
use crate::plates::{Plates, smooth};
use crate::seed::{Subsystem, derive};
use glam::DVec3;

/// How many bays to a planet's radius, the widest first: some 230 km.
const WIDEST: f64 = 28.0;
const SIZES: usize = 9;
/// From this one on they move the shore by less than some 5 km.
const LESSER: usize = 4;
/// How far a shore is moved, as a share of how wide the bay is: on the
/// smoothest coasts and, more than that, on the most ragged.
const MOVED: (f64, f64) = (0.12, 0.40);
/// Radii from a hot spot within which nothing is moved, and beyond which all.
const STILL: (f64, f64) = (0.03, 0.09);
/// How much more each lesser size moves, for its width, than the one before.
const FINER: f64 = 1.05;
/// Metres that a bend must lift the ground to be worked out, and from where on
/// it is whole.
const HAND: (f64, f64) = (0.08, 0.4);
/// The arms of the sea: how many to a radius, and how deep they lie, as crust
/// (a hundredth of it is some 5 km of a gentle shore).
const ARMS: [(f64, f64); 3] = [(75.0, 0.050), (180.0, 0.034), (450.0, 0.018)];

/// The first sizes, that move the ground by tens of kilometres, are worked out
/// once for a world and lie in its atlas.
const WIDE: std::ops::Range<usize> = 0..2;

/// Of each size: how many to a radius, and how far it moves what is moved
/// wholly, in radii.
static BENDS: std::sync::LazyLock<[(f64, f64); SIZES]> = std::sync::LazyLock::new(|| {
    std::array::from_fn(|k| {
        let many = WIDEST * libm::pow(2.07, k as f64);
        (many, 2.0 * libm::pow(FINER, k as f64) / many)
    })
});

fn noise(world: u64, direction: DVec3, many: f64, k: u64) -> Field {
    let seed = derive(world, Subsystem::Coasts, k);
    let mut n = gradient(direction * many + DVec3::splat(0.37 * many.sqrt()), seed);
    n.slope *= many;
    n
}

/// Which way one size of bend moves a place.
fn three(world: u64, direction: DVec3, size: usize) -> [Field; 3] {
    let first = 100 + 3 * size as u64;
    std::array::from_fn(|way| noise(world, direction, BENDS[size].0, first + way as u64))
}

/// What the atlas keeps of coasts for a place.
pub(crate) struct Lies {
    /// Where its ground is read from: the wide bays and capes.
    pub from: DVec3,
    /// How much its lesser ones move the shore.
    pub moved: f64,
    /// How far arms of the sea reach into the land, from 0 to some 1.3.
    pub armed: f64,
}

/// How shores lie about a place. Round the hot spots nothing is bent: a
/// volcano is the shape it is.
pub(crate) fn lies(plates: &Plates, direction: DVec3) -> Lies {
    // This fades over hundreds of kilometres of sea floor. It must: where wide
    // bends faded within few, a false rim stood along the coast.
    let mut wide = smooth(-900.0, -400.0, plates.from_shore(direction));
    for spot in &plates.hot_spots {
        wide *= smooth(STILL.0, STILL.1, direction.distance(spot.at));
    }
    if wide <= 0.0 {
        let (from, moved, armed) = (direction, 0.0, 0.0);
        return Lies { from, moved, armed };
    }
    let noise = |many: f64, k: u64| noise(plates.seed, direction, many, k).value;
    // Where ice lay: towards the poles, and there not everywhere.
    let ice = smooth(0.62, 0.80, direction.y.abs() + noise(6.0, 0) * 0.12);
    let ragged = smooth(
        -0.38,
        0.30,
        noise(7.0, 1) + noise(19.0, 2) * 0.5 + ice * 0.30,
    );
    let moved = (ragged * (MOVED.1 - MOVED.0) + MOVED.0) * wide;
    let mut by = DVec3::ZERO;
    for k in WIDE {
        let (_, far) = BENDS[k];
        let [x, y, z] = three(plates.seed, direction, k).map(|n| n.value);
        by += DVec3::new(x, y, z) * (moved * far);
    }
    Lies {
        from: (direction + by).normalize(),
        moved,
        armed: smooth(0.0, 0.6, ragged + ice * 0.5 - 0.45) * (ice * 0.6 + 0.7) * wide,
    }
}

/// The bends from here on are too small for the grid of what lies close by.
const SMALL: usize = 6;
/// Metres between points from which on ground is read from that grid.
const CLOSE: f64 = 1350.0;

/// Adds some sizes of bend to how far beside a place its ground is read from, in
/// radii, each way. A bend is left out where it would move the ground by less
/// than a hand's breadth: `steep` is how many metres that rises in one radius. So
/// a wide plain asks for little, and a steep shore for all.
fn bend(
    by: &mut Beside,
    (world, direction, spacing): (u64, DVec3, f64),
    sizes: std::ops::Range<usize>,
    much: Field,
    steep: f64,
) {
    for k in sizes {
        let (many, far) = BENDS[k];
        let lifts = 0.4 * much.value * far * steep;
        let keep = visible(1.0 / (many * spacing)) * smooth(HAND.0, HAND.1, lifts);
        if keep <= 0.0 {
            break;
        }
        let much = much * (far * keep);
        for (by, n) in by.0.iter_mut().zip(three(world, direction, k)) {
            *by = *by + n * much;
        }
    }
}

/// The height that the plates alone give, and from 0 to 1 how near a shore that
/// is: the lesser bends are for the shore alone, as it lies by the wider ones.
fn by_the_shore(there: &Sample) -> (Field, Field) {
    let level = Plates::plain(there.crust) + there.relief;
    let near = level.smoothstep(-3200.0, -1200.0) * (level.smoothstep(700.0, 2000.0) * -1.0 + 1.0);
    (level, near)
}

/// What the plates built at a place, with the capes and bays of its shores as
/// far as ground can show them whose points stand `spacing` radii apart, down to
/// a size.
fn bent(world: u64, atlas: &Atlas, direction: DVec3, spacing: f64, last: usize) -> Sample {
    let [moved, _] = atlas.shores(direction);
    if moved.value <= 0.0 {
        return atlas.at(direction);
    }
    let here = (world, direction, spacing);
    let mut by = Beside::default();
    bend(&mut by, here, WIDE.end..LESSER, moved, f64::INFINITY);
    let there = by.read(|d| atlas.at(d), direction);
    let (level, near) = by_the_shore(&there);
    if near.value <= 0.0 {
        return there;
    }
    let before = by.0[0].value;
    bend(
        &mut by,
        here,
        LESSER..last,
        moved * near,
        level.slope.length(),
    );
    if by.0[0].value == before {
        return there;
    }
    by.read(|d| atlas.at(d), direction)
}

/// With those that the finer grid of what lies close by can hold.
pub(crate) fn wide_bays(world: u64, atlas: &Atlas, direction: DVec3) -> Sample {
    bent(world, atlas, direction, 0.0, SMALL)
}

/// What the plates built at a place, with the capes and bays of its shores
/// that are too small for the atlas; and how the land there was pushed.
pub(crate) fn wandered(
    world: u64,
    atlas: &Atlas,
    direction: DVec3,
    spacing: f64,
    radius: f64,
) -> (Sample, crate::folds::Grain) {
    let (there, grain, armed) = if spacing * radius < CLOSE {
        let close = atlas.near(world, direction);
        let ([moved, armed], mut there) = (close.shores, close.place);
        if moved.value > 0.0 {
            let (level, near) = by_the_shore(&there);
            // (Some hundred kilometres inland nothing is left of the smallest.)
            let near = near * (there.crust.smoothstep(0.20, 0.30) * -1.0 + 1.0);
            let mut by = Beside::default();
            if near.value > 0.0 {
                let here = (world, direction, spacing);
                let steep = level.slope.length();
                bend(&mut by, here, SMALL..SIZES, moved * near, steep);
            }
            if by.0[0].value != 0.0 {
                there = by.read(|d| atlas.near(world, d).place, direction);
            }
        }
        (there, close.grain, armed)
    } else {
        let there = bent(world, atlas, direction, spacing, SIZES);
        (there, atlas.grain(direction), atlas.shores(direction)[1])
    };
    if armed.value <= 0.0 {
        return (there, grain);
    }
    let (_, near) = by_the_shore(&there);
    let mut crust = there.crust;

    // Arms run along the lines where a noise is nought, pointed at their heads:
    // a little lower than the land, they are sea only where that is low.
    let armed = armed * near;
    if armed.value > 0.0 && (0.12..0.28).contains(&crust.value) {
        // (Not on the land behind, where they would be a maze of hollows.)
        let land = crust.smoothstep(0.12, 0.16) * (crust.smoothstep(0.20, 0.28) * -1.0 + 1.0);
        for (k, (many, deep)) in ARMS.into_iter().enumerate() {
            let keep = visible(1.0 / (3.0 * many * spacing));
            if keep <= 0.0 {
                break;
            }
            let k = 40 + 2 * k as u64;
            let winds = noise(world, direction, many, k)
                + noise(world, direction, 2.6 * many, k + 1) * 0.35;
            let arm = winds.round_ridge(4.5);
            crust = crust + arm * armed * land * (-deep * keep);
        }
    }
    (Sample { crust, ..there }, grain)
}

/// How far beside a place its ground is read from, in radii, each way.
#[derive(Default)]
struct Beside([Field; 3]);

impl Beside {
    /// What the plates built there, with its slopes as they are here.
    fn read(&self, at: impl Fn(DVec3) -> Sample, direction: DVec3) -> Sample {
        let [x, y, z] = &self.0;
        let there = at((direction + DVec3::new(x.value, y.value, z.value)).normalize());
        let bent = |f: Field| Field {
            value: f.value,
            slope: f.slope + x.slope * f.slope.x + y.slope * f.slope.y + z.slope * f.slope.z,
        };
        Sample {
            crust: bent(there.crust),
            relief: bent(there.relief),
            belt: bent(there.belt),
            volcanic: bent(there.volcanic),
            core: bent(there.core),
            chains: bent(there.chains),
            rough: bent(there.rough),
        }
    }
}

/// One stretch of coast, as measured.
#[derive(Clone, Copy, Debug)]
pub struct Stretch {
    pub at: DVec3,
    /// How many times as long the shore is by a ruler of 1 km as by one of 16.
    pub grows: f64,
}

/// The coasts of a world, by a sample of them.
#[derive(Clone, Debug)]
pub struct Coasts {
    /// From the smoothest to the most ragged.
    pub all: Vec<Stretch>,
}

/// Kilometres that a stretch is wide, and the long ruler.
const WINDOW: usize = 192;
const LONG: usize = 16;

impl Coasts {
    /// Measures `count` stretches strewn over all shores.
    pub fn of(planet: &Planet, count: usize) -> Self {
        const ASKED: usize = 60_000;
        let shores: Vec<DVec3> = (0..ASKED)
            .filter_map(|k| {
                // (Not at the poles, where there is ice and no shore to see.)
                let y = 0.92 - 1.84 * (k as f64 + 0.5) / ASKED as f64;
                let (r, a) = ((1.0 - y * y).sqrt(), 2.399_963 * k as f64);
                let p = DVec3::new(r * libm::sin(a), y, r * libm::cos(a));
                let q = (p + p.any_orthonormal_vector() * (30_000.0 / planet.radius)).normalize();
                let dry = |p| planet.unwatered(p, 9000.0).value > planet.sea;
                (dry(p) != dry(q)).then_some(p)
            })
            .collect();
        let step = (shores.len() / count.max(1)).max(1);
        let asked: Vec<DVec3> = shores.into_iter().step_by(step).collect();
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
        let measure = |at: &DVec3| {
            let grows = grows(planet, *at)?;
            Some(Stretch { at: *at, grows })
        };
        let mut all: Vec<Stretch> = std::thread::scope(|scope| {
            let jobs: Vec<_> = asked
                .chunks(asked.len().div_ceil(hands).max(1))
                .map(|part| scope.spawn(|| part.iter().filter_map(measure).collect::<Vec<_>>()))
                .collect();
            (jobs.into_iter())
                .flat_map(|job| job.join().expect("a coast is measured"))
                .collect()
        });
        all.sort_by(|a, b| a.grows.total_cmp(&b.grows));
        Self { all }
    }

    /// The stretch that a share of all are smoother than.
    pub fn at_share(&self, share: f64) -> Option<Stretch> {
        let last = self.all.len().checked_sub(1)?;
        Some(self.all[(share * last as f64).round() as usize])
    }

    /// The share of stretches that are as good as drawn with a pen.
    pub fn bare(&self) -> f64 {
        let bare = self.all.iter().filter(|s| s.grows < 1.12).count();
        bare as f64 / self.all.len().max(1) as f64
    }
}

/// Counts the squares that the shore crosses, small ones and large ones.
fn grows(planet: &Planet, at: DVec3) -> Option<f64> {
    let side = WINDOW + 1;
    let across = at.any_orthonormal_vector();
    let along = at.cross(across);
    let km = 1000.0 / planet.radius;
    let half = 0.5 * WINDOW as f64;
    let dry: Vec<bool> = (0..side * side)
        .map(|i| {
            let (x, y) = ((i % side) as f64 - half, (i / side) as f64 - half);
            let p = (at + (across * x + along * y) * km).normalize();
            planet.unwatered(p, 250.0).value > planet.sea
        })
        .collect();
    let crossed = |ruler: usize| {
        let mut n = 0;
        for y in (0..WINDOW).step_by(ruler) {
            for x in (0..WINDOW).step_by(ruler) {
                let first = dry[y * side + x];
                let mixed = (y..=y + ruler).any(|v| {
                    dry[v * side + x..=v * side + x + ruler]
                        .iter()
                        .any(|d| *d != first)
                });
                n += usize::from(mixed);
            }
        }
        (n * ruler) as f64
    };
    let long = crossed(LONG);
    (long > 0.5 * WINDOW as f64).then(|| crossed(1) / long)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This is what no eye saw on the map of a whole world: that its shores
    /// were as smooth as if drawn with a pen.
    #[test]
    fn shores_are_as_ragged_as_the_earths() {
        for seed in [1, 7] {
            let planet = Planet::new(seed, 6_371_000.0, 0.0, crate::gravity::EARTH);
            let coasts = Coasts::of(&planet, 48);
            assert!(coasts.all.len() > 30, "{}", coasts.all.len());
            let [smooth, middling, wild] =
                [0.1, 0.5, 0.9].map(|s| coasts.at_share(s).unwrap().grows);
            println!(
                "world {seed}: {smooth:.2}, {middling:.2}, {wild:.2}, bare {:.2}",
                coasts.bare()
            );
            assert!((1.25..1.75).contains(&middling), "{middling}");
            assert!((1.55..3.0).contains(&wild), "{wild}");
            // And not all alike: some are nearly straight.
            assert!(
                smooth < 1.3 && coasts.bare() < 0.25,
                "{smooth}, {}",
                coasts.bare()
            );
        }
    }
}
