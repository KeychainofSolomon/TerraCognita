//! Rock: what the ground is made of under its cover.
//!
//! One question, asked for any point in space: which layer of rock is
//! here, how hard is it, how is it cracked, what colour is it? The ground
//! cuts through the layers, and wherever rock shows it is the layers it
//! cuts that are seen. Where the plates build mountains the layers are
//! folded, so there they stand tilted and bent, by this one rule.
//!
//! A point's place among the layers is one number, its **bed**: metres
//! along the pile, counted across the beds. Level beds: the bed is the
//! height. Folded beds: the height and what the fold adds there
//! (`Planet::beds`). The pile itself (`layer`) is the same everywhere; a
//! country differs from the next by where in the pile it stands and by how
//! its layers lie.
//!
//! The drawing code has the same pile (`rock_layer` in planet.wgsl), from
//! whole-number sums that come out alike on every machine, and a test here
//! holds the numbers of the two together.
//!
//! Read for this: `docs/research/stone-that-curls.md` and
//! `docs/research/mountains-read.md`. The kinds, their hardness and their
//! colours are from general knowledge and are not read up yet.

use crate::noise::gradient;
use crate::seed::{Subsystem, derive};
use crate::terrain::Planet;
use glam::DVec3;

/// Metres that a formation is thick on average: a run of beds of one kind.
pub const FORMATION: f64 = 90.0;
/// Metres that a single bed is thick.
pub const BED: f64 = 6.0;
/// How far a formation's edge may lie from its even place, as a share of
/// `FORMATION`: so that no two are as thick.
pub const UNEVEN: f64 = 0.35;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Sand turned to stone. Stands as cliffs; tan, red, ochre or cream.
    Sandstone,
    /// Mud turned to stone. Soft: makes slopes and hollows. Grey, green,
    /// purple or dark.
    Mudstone,
    /// Made by life in old seas. Hard, pale, and it dissolves in rain.
    Limestone,
    /// The old floor under all layers: one body with no beds.
    Granite,
    /// A sea floor's rock, and a volcano's: dark.
    Basalt,
}

/// How a rock is cracked: the upright cracks that cut it into walls, towers
/// and columns. Their spacing as a share of a wall's height sets the look
/// of everything that stands (`mountains-read.md`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cracks {
    /// Metres between upright cracks.
    pub apart: f64,
    /// How many sets cross each other: 2 gives blocks and towers, 3 gives
    /// columns of six sides.
    pub sets: u8,
}

/// One layer of rock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layer {
    pub kind: Kind,
    /// From 0, crumbles, to 1, stands for ages.
    pub hard: f64,
    pub colour: [f32; 3],
    pub cracks: Cracks,
    /// From 0 at the layer's foot to 1 at its top.
    pub within: f64,
}

/// Metres that a group of formations is thick: some fifteen of them, laid
/// down in one age and of one family of colours. It is what makes a
/// country red, or grey, or drab, and not every colour at once.
pub const GROUP: f64 = 1400.0;

/// The families of colour, and in each the colour of its sandstone, its
/// mudstone and its limestone: red beds, grey country, drab country, and
/// dark slaty country.
pub const FAMILIES: [[[f32; 3]; 3]; 4] = [
    [[0.20, 0.11, 0.07], [0.15, 0.08, 0.09], [0.23, 0.18, 0.15]],
    [[0.18, 0.18, 0.16], [0.10, 0.10, 0.11], [0.24, 0.24, 0.23]],
    [[0.20, 0.17, 0.12], [0.13, 0.14, 0.12], [0.24, 0.22, 0.18]],
    [[0.14, 0.13, 0.13], [0.07, 0.07, 0.09], [0.19, 0.19, 0.20]],
];
pub const GRANITE: [f32; 3] = [0.20, 0.18, 0.18];
pub const BASALT: [f32; 3] = [0.06, 0.06, 0.07];

/// A whole number scrambled into another: the same on every machine and in
/// the drawing code (`rock_hash`).
pub fn hash(x: u32) -> u32 {
    let v = x.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    let w = ((v >> ((v >> 28) + 4)) ^ v).wrapping_mul(277_803_737);
    (w >> 22) ^ w
}

/// From 0 to 1, for a whole number and a salt.
fn unit(i: i32, salt: u32) -> f64 {
    f64::from(hash((i as u32) ^ salt.wrapping_mul(0x9E37_79B9)) >> 8) / 16_777_216.0
}

/// Which formation a bed lies in, and how far up it: the pile cut into
/// formations whose edges are shifted, each by its own chance.
fn formation(bed: f64) -> (i32, f64) {
    let t = bed / FORMATION;
    let whole = t.floor();
    let edge = |i: i32| f64::from(i) + UNEVEN * (unit(i, 1) - 0.5);
    let mut i = whole as i32;
    if t < edge(i) {
        i -= 1;
    } else if t >= edge(i + 1) {
        i += 1;
    }
    (i, ((t - edge(i)) / (edge(i + 1) - edge(i))).clamp(0.0, 1.0))
}

/// The layer at a place in the pile. `crystalline`, from 0 to 1, is how
/// much the old floor shows in place of layers; `basalt` how much the rock
/// is a sea floor's.
pub fn layer(bed: f64, crystalline: f64, basalt: f64) -> Layer {
    let (i, within) = formation(bed);
    if basalt > 0.5 {
        return Layer {
            kind: Kind::Basalt,
            hard: 0.8,
            colour: BASALT,
            cracks: Cracks {
                apart: 1.0,
                sets: 3,
            },
            within,
        };
    }
    if crystalline > 0.5 {
        return Layer {
            kind: Kind::Granite,
            hard: 0.9,
            colour: GRANITE,
            cracks: Cracks {
                apart: 8.0 + 30.0 * unit(i, 5),
                sets: 2,
            },
            within,
        };
    }
    let (which, tone, firm) = (unit(i, 2), unit(i, 3), unit(i, 4));
    // Its family is its group's; within it, each formation is a little
    // lighter or darker.
    let family = FAMILIES[(unit((bed / GROUP).floor() as i32, 6) * 4.0) as usize % 4];
    let shade = |c: [f32; 3]| c.map(|x| x * (0.82 + 0.36 * tone as f32));
    if which < 0.40 {
        Layer {
            kind: Kind::Sandstone,
            hard: 0.5 + 0.3 * firm,
            colour: shade(family[0]),
            cracks: Cracks {
                apart: 5.0 + 40.0 * unit(i, 5),
                sets: 2,
            },
            within,
        }
    } else if which < 0.75 {
        Layer {
            kind: Kind::Mudstone,
            hard: 0.1 + 0.2 * firm,
            colour: shade(family[1]),
            cracks: Cracks {
                apart: 0.5,
                sets: 2,
            },
            within,
        }
    } else {
        Layer {
            kind: Kind::Limestone,
            hard: 0.65 + 0.2 * firm,
            colour: shade(family[2]),
            cracks: Cracks {
                apart: 10.0 + 60.0 * unit(i, 5),
                sets: 2,
            },
            within,
        }
    }
}

/// How the rock lies at a place on a planet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beds {
    /// Metres to add to a point's height to get its bed: what the folds and
    /// the tilt of the country add here.
    pub fold: f64,
    /// From 0 to 1: how much the old floor shows in place of layers.
    pub crystalline: f64,
    /// From 0 to 1: how much the rock is a sea floor's.
    pub basalt: f64,
}

impl Beds {
    /// The layer that a point at a height here lies in.
    pub fn at(&self, height: f64) -> Layer {
        layer(height + self.fold, self.crystalline, self.basalt)
    }
}

impl Planet {
    /// How the rock lies in a direction.
    ///
    /// Far from where plates meet, layers lie nearly level: a country leans
    /// a degree or so one way, the next another, and the whole sags and
    /// arches over thousands of kilometres. Where the plates build
    /// mountains the layers are folded, at four kilometres and at one and a
    /// half, the more the harder the belt is built: there they stand at
    /// any angle up to on end. In the old middles of continents the layers
    /// are long worn off and the floor under them shows.
    ///
    /// (Folds do not yet run along their belt: they have no direction.)
    pub fn beds(&self, direction: DVec3) -> Beds {
        let Some(place) = self.place(direction) else {
            return Beds {
                fold: 0.0,
                crystalline: 1.0,
                basalt: 0.0,
            };
        };
        let wave = |scale: f64, index: u64| {
            gradient(
                direction * scale + DVec3::splat(3.7 + 5.1 * index as f64),
                derive(self.seed, Subsystem::Rock, index),
            )
            .value
        };
        // Where in the pile this world stands at all.
        let world = (derive(self.seed, Subsystem::Rock, 9) % 40_000) as f64;
        let level = world + wave(3.0, 0) * 400.0 + wave(40.0, 1) * 1500.0;
        let folded = place.belt.value * (wave(1500.0, 2) * 3500.0 + wave(4000.0, 3) * 1200.0);
        Beds {
            fold: level + folded,
            crystalline: ((place.core.value - 0.45) / 0.25).clamp(0.0, 1.0),
            basalt: 1.0
                - ((crate::plates::Plates::continent_of(place.crust.value) - 0.2) / 0.3)
                    .clamp(0.0, 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pile is the same each time, has formations of unlike thickness
    /// around the average, and holds every kind of layered rock in about
    /// its share.
    #[test]
    fn the_pile_of_layers() {
        let (mut edges, mut last, mut counts) = (Vec::new(), None, [0usize; 3]);
        for step in 0..400_000 {
            let bed = f64::from(step) * 0.25 - 20_000.0;
            let l = layer(bed, 0.0, 0.0);
            assert_eq!(l, layer(bed, 0.0, 0.0));
            assert!((0.0..=1.0).contains(&l.within) && (0.0..=1.0).contains(&l.hard));
            let i = formation(bed).0;
            if last != Some(i) {
                edges.push(bed);
                last = Some(i);
                counts[match l.kind {
                    Kind::Sandstone => 0,
                    Kind::Mudstone => 1,
                    _ => 2,
                }] += 1;
            }
        }
        // (The first edge is where the looking began, not a formation's.)
        let thick: Vec<f64> = edges[1..].windows(2).map(|w| w[1] - w[0]).collect();
        let mean = thick.iter().sum::<f64>() / thick.len() as f64;
        assert!((mean - FORMATION).abs() < 2.0, "{mean}");
        let (least, most) = thick
            .iter()
            .fold((f64::MAX, 0.0f64), |(a, b), t| (a.min(*t), b.max(*t)));
        assert!(
            least > 0.6 * FORMATION && most < 1.4 * FORMATION,
            "{least} {most}"
        );
        assert!(most > 1.2 * least);
        let all = counts.iter().sum::<usize>() as f64;
        for (count, share) in counts.iter().zip([0.40, 0.35, 0.25]) {
            assert!((*count as f64 / all - share).abs() < 0.05, "{counts:?}");
        }
        // Soft and hard: mudstone is the soft one.
        let hard = |kind: Kind| {
            (0..2000)
                .map(|i| layer(f64::from(i) * 45.0, 0.0, 0.0))
                .filter(|l| l.kind == kind)
                .map(|l| l.hard)
                .fold(0.0, f64::max)
        };
        assert!(hard(Kind::Mudstone) < 0.31 && hard(Kind::Sandstone) > 0.7);
        // The old floor and the sea's floor have no layers.
        assert_eq!(layer(123.0, 1.0, 0.0).kind, Kind::Granite);
        assert_eq!(layer(123.0, 0.0, 1.0).kind, Kind::Basalt);
    }

    /// The drawing code has the same pile: the same numbers and colours.
    #[test]
    fn the_drawing_code_has_the_same_pile() {
        let drawn = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../render/src/planet.wgsl"
        ))
        .unwrap();
        let has = |line: String| assert!(drawn.contains(&line), "planet.wgsl lacks: {line}");
        has(format!("const ROCK_FORMATION = {FORMATION:?};"));
        has(format!("const ROCK_BED = {BED:?};"));
        has(format!("const ROCK_UNEVEN = {UNEVEN:?};"));
        has("747796405u".into());
        has("2891336453u".into());
        has("277803737u".into());
        let colour = |c: [f32; 3]| format!("vec3f({:?}, {:?}, {:?})", c[0], c[1], c[2]);
        has(format!("const ROCK_GROUP = {GROUP:?};"));
        for c in FAMILIES.iter().flatten().chain([&GRANITE, &BASALT]) {
            has(colour(*c));
        }
        // And the scramble gives what it gives there, by its own sums.
        assert_eq!(hash(0), 129_708_002);
    }

    /// On a world: layers lie nearly level in quiet country and are folded
    /// steeply where mountains are built.
    #[test]
    fn layers_lie_level_in_quiet_country_and_fold_in_belts() {
        let planet = Planet::new(7, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let (mut quiet, mut built) = (Vec::new(), Vec::new());
        for i in 0..4000u32 {
            let (a, b) = (
                f64::from(i) * 0.618_034 % 1.0,
                f64::from(i) * 0.754_877 % 1.0,
            );
            let lat = (b * 2.0 - 1.0).asin();
            let d = DVec3::new(
                lat.cos() * (a * std::f64::consts::TAU).cos(),
                lat.sin(),
                lat.cos() * (a * std::f64::consts::TAU).sin(),
            );
            let place = planet.place(d).unwrap();
            if crate::plates::Plates::continent_of(place.crust.value) < 0.8 {
                continue;
            }
            // The beds' slope: the change of the fold over 200 m of ground.
            let aside = (d + d.any_orthonormal_vector() * (200.0 / planet.radius)).normalize();
            let dip = ((planet.beds(aside).fold - planet.beds(d).fold).abs() / 200.0)
                .atan()
                .to_degrees();
            if place.belt.value < 0.02 {
                quiet.push(dip);
            } else if place.belt.value > 0.6 {
                built.push(dip);
            }
        }
        assert!(
            quiet.len() > 50 && built.len() > 20,
            "{} {}",
            quiet.len(),
            built.len()
        );
        quiet.sort_by(f64::total_cmp);
        built.sort_by(f64::total_cmp);
        let (level, steep) = (quiet[quiet.len() / 2], built[built.len() / 2]);
        assert!(level < 3.0, "quiet country's beds dip {level} degrees");
        assert!(steep > 10.0, "a belt's beds dip {steep} degrees");
    }
}
