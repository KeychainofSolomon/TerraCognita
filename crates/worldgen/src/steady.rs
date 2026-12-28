//! Whether ground holds.
//!
//! One question for every kind of ground: how many times over does what
//! holds it outweigh what drives it? Above 1 it stands; at 1 it goes. What
//! holds is grip, stickiness, roots, the strength of stone. What drives is
//! weight, and with it water, wind, snow, ash and whoever stands on it. The
//! pull is the world's own, so a light world holds steeper and longer.
//!
//! Nothing falls here: this page only tells how near a thing is to falling,
//! and what weakens it. The sums are those in common use (see
//! `docs/research/ground-that-slides.md`, section 3 and 9a). The strengths
//! of soils and stones are round numbers from general knowledge.

use crate::gravity::Pull;
use crate::terrain::Planet;
use glam::DVec3;

/// Kilograms in a cubic metre: soil that is dry, water, stone, and air at
/// the sea on a world like Earth.
pub const SOIL: f64 = 1600.0;
pub const WATER: f64 = 1000.0;
pub const STONE: f64 = 2500.0;
pub const AIR: f64 = 1.2;
/// The share of soil that is gaps, which rain can fill.
const GAPS: f64 = 0.35;

/// Loose cover on a slope: soil, ash, snow, what has fallen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    /// How far the ground leans from level, in radians.
    pub lean: f64,
    /// Metres deep.
    pub deep: f64,
    /// The angle at which its grains slide on each other, in radians.
    pub grip: f64,
    /// How it sticks together, in pascals: nothing for sand, some
    /// thousands for clay.
    pub sticks: f64,
    /// What roots add to that, in pascals: some 5000 for grass, 15,000 for
    /// forest.
    pub roots: f64,
    /// How much of its gaps water fills, from 0 to 1.
    pub soaked: f64,
    /// What lies on it, in kilograms a square metre: snow, ash.
    pub laden: f64,
    /// How much of the ground trees cover, from 0 to 1. They hand the wind
    /// down to the soil.
    pub trees: f64,
    /// The wind, in m/s.
    pub wind: f64,
}

/// How many times over cover holds on its slope.
///
/// A sheet of it as wide as the hillside, sliding on the ground below. Its
/// weight presses it down, which is what grip works by, and draws it along.
/// Water adds to its weight and bears part of it, so that the grains press
/// less on each other: that is why rain sets slopes going.
pub fn cover(c: &Cover, pull: Pull) -> f64 {
    let soaked = c.soaked.clamp(0.0, 1.0);
    let (sin, cos) = (libm::sin(c.lean.abs()), libm::cos(c.lean));
    let weight = ((SOIL + GAPS * soaked * WATER) * c.deep + c.laden) * pull.get();
    let bears = soaked * WATER * c.deep * pull.get();
    // The wind's drag on a wood, over the ground it stands on. Gusts press
    // some three times as hard as the wind they come in.
    let drag = 3.0 * 0.01 * AIR * c.wind * c.wind * c.trees.clamp(0.0, 1.0);
    let holds = c.sticks + c.roots + (weight - bears).max(0.0) * cos * cos * libm::tan(c.grip);
    let drives = weight * sin * cos + drag;
    over(holds, drives)
}

/// What holds over what drives. Where nothing drives, it holds for good.
fn over(holds: f64, drives: f64) -> f64 {
    if drives <= 0.0 {
        FOR_GOOD
    } else {
        (holds / drives).min(FOR_GOOD)
    }
}

/// So many times over stands for "whatever comes".
pub const FOR_GOOD: f64 = 100.0;

/// How hard one can pull on a stone's face before it breaks, in pascals,
/// for its hardness from 0 to 1 (`rock::Layer::hard`), as it stands in a
/// cliff with its flaws: some 50,000 for the softest mudstone, over a million
/// for the hardest. Wet stone is weaker by up to three tenths.
pub fn tears(hard: f64, wet: f64) -> f64 {
    let h = hard.clamp(0.0, 1.0);
    (5.0e4 + 1.15e6 * h * h * h) * (1.0 - 0.3 * wet.clamp(0.0, 1.0))
}

/// How many times over a wall of stone holds: `high` metres, leaning so
/// many radians from level (a sheer one: a quarter turn).
///
/// A wall fails when a wedge shears off its foot. The height that a face
/// can stand to goes with the stone's stickiness and against its weight.
pub fn wall(high: f64, lean: f64, hard: f64, wet: f64, pull: Pull) -> f64 {
    const GRIP: f64 = 0.65;
    if lean <= GRIP + 0.02 || high <= 0.0 {
        return FOR_GOOD;
    }
    // Stone as it stands sticks about as hard as it tears.
    let sticks = tears(hard, wet);
    let stands = 4.0 * sticks / (STONE * pull.get()) * libm::sin(lean) * libm::cos(GRIP)
        / (1.0 - libm::cos(lean - GRIP));
    (stands / high).min(FOR_GOOD)
}

/// Stone that juts out over nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lip {
    /// Metres that it juts, and metres thick at its root.
    pub juts: f64,
    pub thick: f64,
    pub hard: f64,
    pub wet: f64,
    /// Kilograms at its very edge, borne by a metre of its width: someone
    /// standing there.
    pub bears: f64,
    /// The wind up or down its face, in m/s.
    pub wind: f64,
}

/// How many times over a lip holds: a beam held at one end, that breaks at
/// the top of its root, where it is pulled apart. Its own weight pulls with
/// the square of how far it juts, so an overhang twice as long needs to be
/// four times as thick.
pub fn lip(l: &Lip, pull: Pull) -> f64 {
    let thick = l.thick.max(1.0e-3);
    let own = 3.0 * STONE * pull.get() * l.juts * l.juts / thick;
    let load = 6.0 * l.bears * pull.get() * l.juts / (thick * thick);
    let gust = 3.0 * 0.5 * AIR * 1.3 * l.wind * l.wind * l.juts * l.juts / (thick * thick);
    over(tears(l.hard, l.wet), own + load + gust)
}

/// Metres that a bed so thick and so hard can reach out over nothing for
/// ages: wet, in a storm, with someone at its end, and half as much again to
/// spare. Under a weaker pull it reaches further.
pub fn reaches(thick: f64, hard: f64, pull: Pull) -> f64 {
    let holds = |juts: f64| {
        let l = Lip {
            juts,
            thick,
            hard,
            wet: 1.0,
            bears: 200.0,
            wind: 30.0,
        };
        lip(&l, pull) > 1.5
    };
    let steps = (1..400).take_while(|k| holds(0.1 * f64::from(*k)));
    0.1 * steps.last().map_or(0.0, f64::from)
}

/// How many times over a stone that only stands on its foot, `high` metres
/// and `deep` metres through, holds against being tipped: by the wind on
/// its face, and by the ground shaken sideways with so many m/s². Its own
/// weight is all that holds it, so on a light world the wind tips more.
pub fn standing(high: f64, deep: f64, wind: f64, shaken: f64, pull: Pull) -> f64 {
    let weight = STONE * high * deep;
    let holds = weight * pull.get() * 0.5 * deep;
    let tips = (0.5 * AIR * 1.3 * wind * wind * high + weight * shaken) * 0.5 * high;
    over(holds, tips)
}

/// What is known of a place, for judging the ground there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// How far the ground leans, in radians.
    pub lean: f64,
    /// The stone under it, from 0 to 1, and how high a face of it stands
    /// here, in metres.
    pub hard: f64,
    pub face: f64,
    /// How thickly plants grow, from 0 to 1.
    pub growth: f64,
    /// How wet the ground is, how much snow lies and how much ash, each
    /// from 0 to 1.
    pub wet: f64,
    pub snow: f64,
    pub ash: f64,
    pub wind: f64,
}

/// What would go first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weakest {
    Soil,
    Snow,
    Ash,
    Rock,
}

/// Metres of soil on ground that leans so far, in radians, under so much
/// growth: some two metres on the level, three quarters of one on a wooded
/// slope of 35 degrees, none past 45.
pub fn soil(lean: f64, growth: f64) -> f64 {
    let steep = (lean / 0.785).clamp(0.0, 1.0);
    2.0 * (1.0 - steep * steep) * (0.35 + 0.65 * growth.clamp(0.0, 1.0))
}

/// How high water stands in soil that leans so far, against how high it
/// would on gentle ground. It seeps off downhill the faster the steeper, so
/// for the same rain it stands lower by the sine of the slope; up to some
/// ten degrees the soil fills to the top. Hollows, where the water of a
/// whole hillside meets, are not told apart: they go sooner than this says.
pub fn stands_in(lean: f64) -> f64 {
    (0.18 / libm::sin(lean.abs()).max(0.18)).min(1.0)
}

/// How the ground at a place holds, and what of it would go first.
///
/// Soil lies thinner the steeper the ground, and none lies past some 45
/// degrees: what could lie there has slid already. So country holds in dry
/// weather nearly everywhere, and it is rain that makes the difference.
pub fn at(p: &Place, pull: Pull) -> (f64, Weakest) {
    let base = Cover {
        lean: p.lean,
        deep: 0.0,
        grip: 0.575,
        sticks: 0.0,
        roots: 0.0,
        soaked: p.wet * stands_in(p.lean),
        laden: 0.0,
        trees: p.growth,
        wind: p.wind,
    };
    let mut found = (FOR_GOOD, Weakest::Rock);
    let mut try_one = |holds: f64, what: Weakest| {
        if holds < found.0 {
            found = (holds, what);
        }
    };
    let soil = soil(p.lean, p.growth);
    if soil > 0.05 {
        let c = Cover {
            deep: soil,
            sticks: 500.0,
            // Roots hold the top metre; deeper there are few.
            roots: 15_000.0 * p.growth * libm::exp(-soil),
            // Snow and ash lie on it.
            laden: 120.0 * p.snow + 200.0 * p.ash,
            ..base
        };
        try_one(cover(&c, pull), Weakest::Soil);
    }
    // Snow a metre deep where it covers all, a tenth or three of water.
    if p.snow > 0.1 {
        let c = Cover {
            deep: 0.15 * p.snow,
            grip: 0.61,
            sticks: 700.0,
            soaked: 0.0,
            trees: 0.0,
            ..base
        };
        try_one(cover(&c, pull), Weakest::Snow);
    }
    // Ash: loose, and it sheds water rather than letting it in.
    if p.ash > 0.05 {
        let c = Cover {
            deep: 0.25 * p.ash,
            grip: 0.58,
            sticks: 150.0,
            trees: 0.0,
            ..base
        };
        try_one(cover(&c, pull), Weakest::Ash);
    }
    if p.face > 0.0 {
        try_one(wall(p.face, p.lean, p.hard, p.wet, pull), Weakest::Rock);
    }
    found
}

/// What of the weather, or of what it left, weakens a place most: the one
/// thing without which it would hold best. `None` where that would change
/// next to nothing.
pub fn weakened_by(p: &Place, pull: Pull) -> Option<&'static str> {
    let now = at(p, pull).0;
    [
        ("water in the ground", Place { wet: 0.0, ..*p }),
        ("the snow on it", Place { snow: 0.0, ..*p }),
        ("the ash on it", Place { ash: 0.0, ..*p }),
        ("the wind", Place { wind: 0.0, ..*p }),
    ]
    .into_iter()
    .map(|(what, without)| (at(&without, pull).0, what))
    .max_by(|a, b| a.0.total_cmp(&b.0))
    .filter(|(better, _)| *better > 1.03 * now)
    .map(|(_, what)| what)
}

/// The same in words, for the panel.
pub fn note(p: &Place, pull: Pull) -> String {
    let (holds, what) = at(p, pull);
    let what = match what {
        Weakest::Soil => "soil",
        Weakest::Snow => "snow",
        Weakest::Ash => "ash",
        Weakest::Rock => "rock face",
    };
    let mut note = match holds {
        h if h >= 10.0 => return "Ground: firm".into(),
        h if h >= 3.0 => format!("Ground: firm; the {what} holds {h:.0} times over"),
        h if h >= 1.5 => format!("Ground: the {what} holds {h:.1} times over"),
        h if h >= 1.1 => format!("Ground: the {what} only just holds, {h:.1} times over"),
        h if h >= 1.0 => format!("Ground: the {what} is about to go"),
        _ => format!("Ground: the {what} cannot hold here"),
    };
    if let Some(by) = weakened_by(p, pull) {
        note += &format!("; weakened by {by}");
    }
    note
}

/// The shape of the ground at a place, as far as holding goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    /// In radians from level.
    pub lean: f64,
    /// How high the rock face here is, in metres: none on a slope that soil
    /// can lie on.
    pub face: f64,
    /// How hard its stone is, from 0 to 1: of a face, all its layers together.
    pub hard: f64,
}

impl Planet {
    /// How the ground lies in a direction: read off the ground itself, so
    /// whatever shaped it (wear, a crater, lava) counts.
    pub fn shape(&self, direction: DVec3) -> Shape {
        const APART: f64 = 2.0;
        /// Steeper than this is a face.
        const FACE: f64 = 0.87;
        let here = self.height(direction, APART);
        let normal = self.normal(direction, here);
        let lean = libm::acos(normal.dot(direction).clamp(-1.0, 1.0));
        let beds = self.beds(direction, APART);
        // A wall that goes shears through all its layers, so what counts is
        // their strength together, and that goes with the cube of `hard`.
        let cubed = |height: f64| beds.at(height).hard.powi(3);
        let mut strong = (cubed(here.value), 1.0);
        let mut face = 0.0;
        if lean > FACE {
            // Up and down from here for as long as it stays that steep.
            let down = (normal - direction * normal.dot(direction)).normalize_or_zero();
            for way in [-1.0, 1.0] {
                let mut last = here.value;
                for i in 1..=40 {
                    let to = direction + down * (way * APART * f64::from(i) / self.radius);
                    let next = self.height(to.normalize(), APART).value;
                    let rise = (last - next) * way;
                    if rise < APART * libm::tan(FACE) {
                        break;
                    }
                    face += rise;
                    strong = (strong.0 + cubed(next), strong.1 + 1.0);
                    last = next;
                }
            }
        }
        let hard = libm::cbrt(strong.0 / strong.1);
        Shape { lean, face, hard }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gravity::EARTH;

    const HOME: Pull = Pull(EARTH);

    fn soil(degrees: f64, roots: f64, soaked: f64) -> Cover {
        Cover {
            lean: degrees.to_radians(),
            deep: 1.5,
            grip: 33f64.to_radians(),
            sticks: 0.0,
            roots,
            soaked,
            laden: 0.0,
            trees: 0.0,
            wind: 0.0,
        }
    }

    /// As it is on real hills: bare soil lies at 30 degrees while dry and
    /// not at 35; grass holds it there until it is soaked; a wood holds it
    /// even then.
    #[test]
    fn rain_sets_slopes_going_and_roots_hold_them() {
        assert!(cover(&soil(30.0, 0.0, 0.0), HOME) > 1.0);
        assert!(cover(&soil(35.0, 0.0, 0.0), HOME) < 1.0);
        assert!(cover(&soil(25.0, 0.0, 1.0), HOME) < 1.0);
        assert!(cover(&soil(35.0, 5000.0, 0.0), HOME) > 1.1);
        assert!(cover(&soil(35.0, 5000.0, 1.0), HOME) < 1.0);
        assert!(cover(&soil(35.0, 15_000.0, 1.0), HOME) > 1.2);
        // Dry sand does not ask how deep it is nor what world it is on: it
        // lies at its own angle.
        let sand = cover(&soil(33.0, 0.0, 0.0), HOME);
        assert!((sand - 1.0).abs() < 1.0e-9);
        assert!((cover(&soil(33.0, 0.0, 0.0), Pull(1.62)) - 1.0).abs() < 1.0e-9);
        // Thin rooted cover holds where deep cover goes.
        let deep = |deep: f64| {
            cover(
                &Cover {
                    deep,
                    ..soil(35.0, 5000.0, 1.0)
                },
                HOME,
            )
        };
        assert!(deep(0.5) > 1.0 && deep(2.0) < 1.0);
    }

    /// Weight on it, and wind in its trees, never help a steep slope held
    /// by roots; and a gale does less than rain.
    #[test]
    fn weather_weakens() {
        let calm = soil(35.0, 15_000.0, 0.5);
        let base = cover(&calm, HOME);
        let wood = Cover {
            trees: 1.0,
            wind: 35.0,
            ..calm
        };
        let snowed = Cover {
            laden: 200.0,
            ..calm
        };
        let rained = Cover {
            soaked: 1.0,
            ..calm
        };
        assert!(cover(&wood, HOME) < base);
        assert!(cover(&snowed, HOME) < base);
        assert!(cover(&rained, HOME) < cover(&wood, HOME));
    }

    /// Light worlds hold more, heavy ones less: slopes with roots, walls
    /// and lips alike.
    #[test]
    fn all_heed_the_pull() {
        let lip_of = |pull| {
            lip(
                &Lip {
                    juts: 3.0,
                    thick: 1.5,
                    hard: 0.6,
                    wet: 0.0,
                    bears: 0.0,
                    wind: 0.0,
                },
                pull,
            )
        };
        let soil_of = |pull| cover(&soil(38.0, 5000.0, 1.0), pull);
        let wall_of = |pull| wall(80.0, 1.2, 0.6, 0.0, pull);
        let kinds: [&dyn Fn(Pull) -> f64; 3] = [&soil_of, &wall_of, &lip_of];
        for f in kinds {
            let (light, home, heavy) = (f(Pull(1.62)), f(HOME), f(Pull(2.0 * EARTH)));
            assert!(light > home && home > heavy, "{light} {home} {heavy}");
        }
        // Wind does not get lighter with the world: it tips more there.
        assert!(standing(3.0, 0.6, 30.0, 0.0, Pull(1.62)) < standing(3.0, 0.6, 30.0, 0.0, HOME));
    }

    /// Someone on its edge is nothing to a roof of stone and much to a thin
    /// lip: only one that is nearly gone already breaks for them.
    #[test]
    fn a_walker_breaks_only_what_is_nearly_gone() {
        let of = |juts: f64, thick: f64, bears: f64| {
            lip(
                &Lip {
                    juts,
                    thick,
                    hard: 0.6,
                    wet: 0.0,
                    bears,
                    wind: 0.0,
                },
                HOME,
            )
        };
        // A walker of 80 kg, borne by half a metre of width.
        let walker = 160.0;
        let (roof, laden) = (of(5.0, 10.0, 0.0), of(5.0, 10.0, walker));
        assert!(laden > 1.0 && laden > 0.97 * roof, "{roof} {laden}");
        let (thin, stood_on) = (of(0.8, 0.2, 0.0), of(0.8, 0.2, walker));
        assert!(thin > 1.0 && stood_on < 0.6 * thin, "{thin} {stood_on}");
        assert!(stood_on < 1.0);
        // Twice as long asks four times as thick.
        assert!((of(2.0, 4.0, 0.0) - of(1.0, 1.0, 0.0)).abs() < 1.0e-9);
    }

    /// A gale tips a thin slab and leaves a thick one; a quake asks only
    /// for its shape.
    #[test]
    fn wind_tips_thin_slabs() {
        assert!(standing(3.0, 0.2, 40.0, 0.0, HOME) < 1.0);
        assert!(standing(3.0, 1.0, 40.0, 0.0, HOME) > 5.0);
        let shaken = |high: f64, deep: f64| standing(high, deep, 0.0, 3.0, HOME);
        assert!((shaken(2.0, 1.0) - shaken(4.0, 2.0)).abs() < 1.0e-9);
        assert!(shaken(6.0, 1.0) < 1.0 && shaken(2.0, 1.0) > 1.0);
    }

    /// The cliffs that wear makes are cliffs that stand: at the full height
    /// of a layer, at the steepness they are given, wet or dry. Mudstone
    /// could not.
    #[test]
    fn the_worlds_cliffs_stand() {
        let steep = libm::atan(crate::rock::CLIFF);
        for i in 0..3000 {
            let l = crate::rock::layer(f64::from(i) * 45.0, 0.0, 0.0);
            let high = crate::rock::FORMATION * 1.35 * crate::rock::stands(l.hard);
            if high > 1.0 {
                assert!(
                    wall(high, steep, l.hard, 1.0, HOME) > 1.0,
                    "{l:?} at {high} m"
                );
            }
        }
        assert!(wall(90.0, steep, 0.2, 0.0, HOME) < 1.0);
    }

    /// Whole places: level ground holds in any weather; a wooded slope in
    /// rain holds less than in the dry; ash on a steep slope goes first.
    #[test]
    fn places_in_weather() {
        let p = Place {
            lean: 0.45,
            hard: 0.6,
            face: 0.0,
            growth: 0.6,
            wet: 0.0,
            snow: 0.0,
            ash: 0.0,
            wind: 5.0,
        };
        let (dry, _) = at(&p, HOME);
        let (wet, what) = at(&Place { wet: 1.0, ..p }, HOME);
        assert!(dry > wet && wet > 1.0, "{dry} {wet}");
        assert_eq!(what, Weakest::Soil);
        assert!(
            at(
                &Place {
                    lean: 0.02,
                    wet: 1.0,
                    wind: 40.0,
                    ..p
                },
                HOME
            )
            .0 > 10.0
        );
        let ashen = at(
            &Place {
                lean: 0.66,
                ash: 1.0,
                wet: 1.0,
                ..p
            },
            HOME,
        );
        assert_eq!(ashen.1, Weakest::Ash);
        assert!(ashen.0 < 1.0);
        assert_eq!(
            at(
                &Place {
                    lean: 0.8,
                    snow: 1.0,
                    ..p
                },
                HOME
            )
            .1,
            Weakest::Snow
        );
    }

    /// The whole world. In dry, calm weather its ground stands: it has had
    /// all of time to come down. After days of rain some of its steep
    /// ground gives way, and level land never does. Its cliffs stand.
    #[test]
    fn the_world_stands_until_it_rains() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, EARTH);
        let (mut land, mut steep, mut dry, mut wet, mut faces, mut fell) = (0, 0, 0, 0, 0, 0);
        for i in 0..60_000u32 {
            let y = 1.0 - 2.0 * (f64::from(i) + 0.5) / 60_000.0;
            let turn = f64::from(i) * 2.399_963_229_728_653;
            let ring = (1.0 - y * y).sqrt();
            let up = DVec3::new(ring * libm::cos(turn), y, ring * libm::sin(turn));
            let height = planet.height(up, 30.0).value;
            if height < 5.0 {
                continue;
            }
            land += 1;
            let shape = planet.shape(up);
            let c = crate::biome::climate(up.as_vec3(), height as f32, planet.pull());
            let calm = Place {
                lean: shape.lean,
                hard: shape.hard,
                face: shape.face,
                growth: c.growth(),
                wet: 0.0,
                snow: 0.0,
                ash: 0.0,
                wind: 4.0,
            };
            let soaked = at(
                &Place {
                    wet: 1.0,
                    wind: 25.0,
                    ..calm
                },
                planet.pull(),
            );
            steep += i32::from(shape.lean > 0.44);
            dry += i32::from(at(&calm, planet.pull()).0 < 1.0);
            wet += i32::from(soaked.0 < 1.0);
            if shape.face > 0.0 {
                faces += 1;
                fell += i32::from(soaked.0 < 1.0 && soaked.1 == Weakest::Rock);
            }
            if shape.lean < 0.2 {
                assert!(soaked.0 > 1.5, "{shape:?} {soaked:?}");
            }
        }
        println!(
            "land {land}, steep {steep}, goes dry {dry}, goes soaked {wet}; faces {faces}, fall {fell}"
        );
        assert!(dry * 1000 <= land);
        assert!(wet > 0 && wet < steep);
    }
}
