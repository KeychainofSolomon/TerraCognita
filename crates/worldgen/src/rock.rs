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

use crate::atlas::Sample;
use crate::field::Field;
use crate::gravity::Pull;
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
pub fn unit(i: i32, salt: u32) -> f64 {
    f64::from(hash((i as u32) ^ salt.wrapping_mul(0x9E37_79B9)) >> 8) / 16_777_216.0
}

/// The lower edge of a formation, in even formations: shifted by its own
/// chance, so that no two are as thick.
fn edge(i: i32) -> f64 {
    f64::from(i) + UNEVEN * (unit(i, 1) - 0.5)
}

/// Which formation a bed lies in, and how far up it.
fn formation(bed: f64) -> (i32, f64) {
    let t = bed / FORMATION;
    let whole = t.floor();
    let mut i = whole as i32;
    if t < edge(i) {
        i -= 1;
    } else if t >= edge(i + 1) {
        i += 1;
    }
    (i, ((t - edge(i)) / (edge(i + 1) - edge(i))).clamp(0.0, 1.0))
}

/// Up to here a share of basalt above a half means sheets of lava that ran out
/// over land, one on another; beyond it, a floor of the sea.
pub const SHEETS: f64 = 0.85;

/// The layer at a place in the pile. `crystalline`, from 0 to 1, is how
/// much the old floor shows in place of layers; `basalt` how much the rock
/// is a sea floor's.
pub fn layer(bed: f64, crystalline: f64, basalt: f64) -> Layer {
    let (i, within) = formation(bed);
    if basalt > SHEETS {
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
    let family = FAMILIES
        [(unit(((f64::from(i) + 0.5) * FORMATION / GROUP).floor() as i32, 6) * 4.0) as usize % 4];
    let shade = |c: [f32; 3]| c.map(|x| x * (0.82 + 0.36 * tone as f32));
    if basalt > 0.5 {
        // Sheet on sheet of lava: the heart of a thick flow is as hard as any
        // rock, its rubble and the soil between two flows are soft.
        let sheets = layer(bed, crystalline, 0.0);
        return Layer {
            kind: Kind::Basalt,
            colour: shade(BASALT),
            ..sheets
        };
    }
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

/// How much harder or softer than its layer a single bed is, and whether
/// the place lies in a parting. The beds are those that are drawn lighter
/// and darker (`strata` in planet.wgsl): the light ones are the firm ones.
///
/// A parting is a seam of mud between two beds, about a metre thick: a flood
/// or a deep calm between two ages of sand or lime. It lets no water through,
/// so what has sunk into the rock comes out above it, and there the rock is
/// eaten first. Every third or fourth bed lies on one.
pub fn bed(place: f64) -> (f64, bool) {
    let along = place / BED;
    let i = along.floor();
    let parting = (along - i) * BED < 1.4 && unit(i as i32, 9) < 0.3;
    (0.30 * (unit(i as i32, 7) - 0.5), parting)
}

/// How steep a cliff stands, as its rise over its run: some 70 degrees. A
/// height map can hold no more without stretching; sheer walls wait for
/// ground turned upright (R2).
pub const CLIFF: f64 = 2.75;

/// How steep what has fallen lies at rest, as its rise over its run: some 33
/// degrees, in every picture that shows it.
pub const REST: f64 = 0.65;
/// How much of a step is hidden behind what has fallen from it.
const FALLEN: f64 = 0.42;

/// How much of a layer's own thickness the ground climbs in one step, by its
/// hardness: none of a soft one, little of most, and most of the hardest.
/// The rest lies back as a slope below it and a bench above.
pub fn stands(hard: f64) -> f64 {
    let h = ((hard - 0.45) / 0.35).clamp(0.0, 1.0);
    0.85 * h * h.sqrt()
}

/// Where wear leaves the ground among the layers, given where it would be if
/// all rock were alike.
///
/// Both are beds: metres along the pile. The two agree at every edge between
/// formations, so the land as a whole keeps its height; but on its way
/// through a hard formation the ground makes most of the climb in one step:
/// first up what has fallen, which lies at rest, then up the cliff to a
/// narrow rim. `spacing` is metres between the points of ground that will
/// show it: a step narrower than they can hold is made wider, and is let go
/// where they are too far apart to show any. `share`, from 0 to 1, is how
/// much of its step this place has.
///
/// (How steep the ground is enters as a plain number: how that itself
/// changes along the ground is not in the slope that comes back. Whoever
/// needs the direction that the ground faces measures it: see
/// `Planet::ground`.)
///
/// `pull` is the world's: a wall fails under its own weight, so the height
/// that a stone can stand to goes against the pull. On a light world the
/// same layer stands taller, on a heavy one it lies back sooner. (The slope
/// of what has fallen does not ask for it: the pull that draws a stone down
/// the heap also presses it into it.)
pub fn worn(bed: Field, climbs: f64, spacing: f64, share: f64, pull: Pull) -> Field {
    let (i, within) = formation(bed.value);
    let (foot, top) = (edge(i) * FORMATION, edge(i + 1) * FORMATION);
    let thick = top - foot;
    let mut step =
        (stands(layer(bed.value, 0.0, 0.0).hard) / pull.against_earth()).min(0.92) * share;
    // (On ground steeper than what has fallen lies at, it does not lie: it
    // has gone on down. There the step is nearly all wall.)
    let heap = {
        let t = ((climbs - REST) / REST).clamp(0.0, 1.0);
        FALLEN + (0.10 - FALLEN) * (t * t * (3.0 - 2.0 * t))
    };
    // Metres along the ground that the two parts of the step take: enough of
    // them for the points of ground to hold each part and its bends.
    let fallen = (heap * step * thick / REST).max(2.5 * spacing);
    // (The bends take a quarter of the cliff's way at less than its steepness.)
    let cliff = (1.25 * (1.0 - heap) * step * thick / CLIFF).max(3.0 * spacing);
    let run = fallen + cliff;
    let width = run * climbs / thick;
    // Ground that is as steep already has no step to make.
    step *= (1.0 - ((width - 0.7) / 0.6).clamp(0.0, 1.0)) * held(spacing);
    if step <= 0.0 {
        return bed;
    }
    let width = width.min(1.0);
    // The rim lies in the upper part of its layer.
    let rim = 0.85f64.max(width);
    let t = ((within - rim) / width + 1.0).clamp(0.0, 1.0);
    // How steep the step is along its way, in straight pieces: it bends
    // everywhere over some points of ground and never from one to the next.
    // A bend within one square of the mesh shows as a row of teeth, since
    // its line cuts the squares' triangles one way and the other.
    let bend = (0.12 * cliff).max(spacing) / run;
    let at = fallen / run;
    let (low, steep) = (heap / at, (1.0 - heap) / (1.0 - at));
    let way = [
        (0.0, 0.0),
        ((0.5 * at).min(at - bend).max(0.0), low),
        (at - bend, low),
        (at + bend, steep),
        (1.0 - 2.0 * bend, steep),
        (1.0, 0.0),
    ];
    let (mut whole, mut up, mut grows) = (0.0, 0.0, 0.0);
    for pair in way.windows(2) {
        let ((from, a), (to, b)) = (pair[0], pair[1]);
        let long = to - from;
        whole += 0.5 * (a + b) * long;
        if t >= to {
            up += 0.5 * (a + b) * long;
        } else if t > from {
            let u = (t - from) / long;
            grows = a + (b - a) * u;
            up += 0.5 * (a + grows) * (t - from);
        }
    }
    let (up, grows) = (up / whole, grows / whole);
    Field {
        value: foot + thick * ((1.0 - step) * within + step * up),
        slope: bed.slope * ((1.0 - step) + step * grows / width),
    }
}

/// How much of the steps ground holds at all whose points stand so far apart:
/// where they are half a kilometre apart, a step could only stand on the level
/// back of a fold, a swell miles wide that is on no other hill.
fn held(spacing: f64) -> f64 {
    1.0 - crate::plates::smooth(240.0, 620.0, spacing)
}

/// How much of a formation's step the ground is too coarse to hold, from 0 to 1,
/// where it climbs `climbs` metres a metre and its points stand `spacing`
/// apart: what [`worn`] lets go. The drawing paints it back (`band` in
/// planet.wgsl), so that a rim of rock is seen as far as the hill it runs round.
pub fn let_go(climbs: f64, spacing: f64) -> f64 {
    let on_steep = (((2.5 + 3.0) * spacing * climbs / FORMATION - 0.7) / 0.6).clamp(0.0, 1.0);
    1.0 - (1.0 - on_steep) * held(spacing)
}

/// Metres that the beds rise and sink in the folds of a push, either way.
const ARCHES: f64 = 2600.0;

/// How the rock lies at a place, with how that changes from place to place.
#[derive(Clone, Copy, Debug)]
pub struct Lies {
    pub fold: Field,
    /// `fold` without its crumples.
    pub smooth: Field,
    pub crystalline: Field,
    pub basalt: Field,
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
    /// Those of a push lie across it, one beside the other (`folds.rs`).
    ///
    /// `spacing` is metres between the points that will show it: crumples
    /// finer than they can hold are left out.
    pub fn beds(&self, direction: DVec3, spacing: f64) -> Beds {
        let Some(place) = self.place(direction) else {
            return Beds {
                fold: 0.0,
                crystalline: 1.0,
                basalt: 0.0,
            };
        };
        let grain = self.grain(direction).expect("a world with plates");
        let folds = self.folds(&grain);
        let lies = self.rock_lies(direction, &place, (&folds, &grain), spacing);
        Beds {
            fold: lies.fold.value,
            crystalline: lies.crystalline.value,
            basalt: lies.basalt.value,
        }
    }

    /// How far the line of a cliff stands forward at a place, in metres: in
    /// bays and headlands, buttresses and ribs. A cliff is cut back along its
    /// cracks, so its line has sharp clefts and rounded fronts between.
    pub fn cut_back(&self, direction: DVec3, spacing: f64) -> Field {
        let mut out = Field::constant(0.0);
        for (index, wave) in [640.0, 300.0, 140.0, 64.0, 30.0].into_iter().enumerate() {
            let keep = ((wave / spacing - 2.0) / 2.0).clamp(0.0, 1.0);
            if keep <= 0.0 {
                break;
            }
            let scale = self.radius / wave;
            let mut n = gradient(
                direction * scale + DVec3::splat(0.37 * index as f64),
                derive(self.seed, Subsystem::Rock, 20 + index as u64),
            );
            n.slope *= scale;
            // Sharp where the noise crosses nothing, round between.
            let front = n * n.value.signum();
            out = out + (front + -0.22) * (wave * 0.42 * keep);
        }
        out
    }

    /// `beds`, for one who has what the plates say already and wants to know
    /// how it changes along the ground.
    pub(crate) fn rock_lies(
        &self,
        direction: DVec3,
        place: &Sample,
        (folds, grain): (&crate::folds::Folds, &crate::folds::Grain),
        spacing: f64,
    ) -> Lies {
        let wave = |scale: f64, index: u64| {
            let mut n = gradient(
                direction * scale + DVec3::splat(3.7 + 5.1 * index as f64),
                derive(self.seed, Subsystem::Rock, index),
            );
            n.slope *= scale;
            n
        };
        // Where in the pile this world stands at all.
        let world = (derive(self.seed, Subsystem::Rock, 9) % 40_000) as f64;
        let (level, traps) = (grain.level + world, grain.traps);
        // Where the land was pushed one way its folds lie side by side; else,
        // and a little everywhere in a range, the rock is crumpled any way.
        let any = place.belt * (folds.much * -0.6 + 1.0);
        let folded = any * (wave(1500.0, 2) * 3500.0 + wave(4000.0, 3) * 1200.0)
            + folds.beds * folds.much * -ARCHES;
        // (Sheets of lava ran out over what was folded, and lie level.)
        let folded = folded * (traps * -1.0 + 1.0);
        // Beds that were bent are crumpled too: each wanders sideways, the
        // more in height the steeper it stands.
        let smooth = level + folded;
        let mut fold = smooth;
        let stands = (folded.slope.length() / self.radius - 0.02).min(0.6);
        if stands > 0.0 {
            fold = fold + self.cut_back(direction, spacing) * stands;
        }
        Lies {
            fold,
            smooth,
            crystalline: place.core.smoothstep(0.45, 0.70),
            basalt: (place
                .crust
                .smoothstep(-crate::plates::COAST, crate::plates::COAST)
                * -1.0
                + 1.0)
                .smoothstep(0.5, 0.8)
                + traps.smoothstep(0.3, 0.6) * (0.9 * SHEETS),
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

    /// The same hill on worlds of different pull: the lighter the world, the
    /// taller its cliffs; the heavier, the lower.
    #[test]
    fn cliffs_heed_the_pull() {
        let tallest = |pull: f64| {
            let (rise, radius) = (0.2, 6_371_000.0);
            let at = |bed: f64| {
                let bed = Field {
                    value: bed,
                    slope: DVec3::X * rise * radius,
                };
                worn(bed, rise, 0.5, 1.0, Pull(pull))
            };
            // Metres climbed at more than 45 degrees, over the whole hill.
            (0..200_000)
                .map(|i| f64::from(i) * 0.05)
                .filter(|bed| at(*bed).slope.length() / radius > 1.0)
                .map(|bed| at(bed + 0.025).value - at(bed - 0.025).value)
                .sum::<f64>()
        };
        let earth = crate::gravity::EARTH;
        let (light, own, heavy) = (tallest(0.38 * earth), tallest(earth), tallest(2.0 * earth));
        assert!(
            light > 1.2 * own && heavy < 0.8 * own,
            "{light} {own} {heavy}"
        );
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
        // Its cracks stand as far apart there as here.
        for line in [
            "vec2f(0.0, 5.0 + 40.0 * u)",
            "vec2f(1.0, 0.5)",
            "vec2f(2.0, 10.0 + 60.0 * u)",
            "vec2f(3.0, 8.0 + 30.0 * u)",
            "vec2f(4.0, 1.0)",
        ] {
            has(line.into());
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
            let dip = ((planet.beds(aside, 2000.0).fold - planet.beds(d, 2000.0).fold).abs()
                / 200.0)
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

    /// Ground worn by hardness: it keeps its height at every edge between
    /// formations and never falls where it rose; hard layers stand as
    /// cliffs, soft ones have none; and the slope that comes back is the
    /// slope there is.
    #[test]
    fn hard_layers_stand_and_soft_ones_lie_back() {
        let radius = 6_371_000.0;
        // A hillside of some eleven degrees, looked at every half metre.
        let rise = 0.2;
        let at = |bed: f64| {
            let bed = Field {
                value: bed,
                slope: DVec3::X * rise * radius,
            };
            worn(bed, rise, 0.5, 1.0, Pull(crate::gravity::EARTH))
        };
        let (mut last, mut steepest_hard, mut steepest_soft) = (f64::MIN, 0.0f64, 0.0f64);
        let step = 0.5 * rise;
        for i in 0..100_000 {
            let bed = f64::from(i) * step;
            let ground = at(bed);
            assert!(ground.value >= last - 1.0e-9, "falls at {bed}");
            assert!((ground.value - bed).abs() < FORMATION);
            let slope = (at(bed + 1.0e-4).value - at(bed - 1.0e-4).value) / 2.0e-4 * rise;
            let told = ground.slope.length() / radius;
            // (At a rim or an edge the two sides differ.)
            if (slope - told).abs() > 0.02 * told.max(0.1) {
                let near = (at(bed + 2.0e-4).slope - at(bed - 2.0e-4).slope).length() / radius;
                assert!(near > 0.01, "{slope} told as {told} at {bed}");
            }
            let l = layer(bed, 0.0, 0.0);
            if l.kind == Kind::Mudstone {
                steepest_soft = steepest_soft.max(told);
            } else {
                steepest_hard = steepest_hard.max(told);
            }
            last = ground.value;
        }
        for i in 1..100 {
            let e = edge(i) * FORMATION;
            assert!((at(e).value - e).abs() < 1.0e-6);
        }
        assert!((2.0..3.6).contains(&steepest_hard), "{steepest_hard}");
        assert!((steepest_soft - rise).abs() < 1.0e-6, "{steepest_soft}");
        // Where the points of ground are far apart there is no cliff to hold.
        let far = worn(
            Field {
                value: 500.0,
                slope: DVec3::X * rise * radius,
            },
            rise,
            2000.0,
            1.0,
            Pull(crate::gravity::EARTH),
        );
        assert_eq!(far.value, 500.0);
    }
}
