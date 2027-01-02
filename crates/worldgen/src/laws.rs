//! The laws of the world, and who answers to them.
//!
//! The owner, on 26 December 2026: "anything added in should automatically
//! answer to gravity", "it shouldn't require it to be specified. the only
//! thing that requires specification is an exception".
//!
//! So nothing is wired to gravity, and what does not answer to it is written
//! down:
//!
//! - **The gate.** Whatever is put into the world to stand, hang or lie in it
//!   goes through [`settle`], last of all, and is made as tall as the pull of
//!   that world lets it be. Who adds a kind need not know of it.
//! - **The exceptions** ([`EXCEPT`]), each with its reason. There is no other
//!   way out.
//! - **The proof.** [`report`] does not ask what anybody says of himself: it
//!   changes a law and measures whether the thing changes with it. A test
//!   goes through every kind there is and every page of source, and fails
//!   for one that neither answers nor is excepted.
//!
//! The rest of physics (strength, friction, pressure, floating, motion, light,
//! sound, charge, chemistry, time) stands in `physics.rs`.
//!
//! The other laws (wind, heat, water) are held to the same way for what is
//! listed here, but have no gate yet. What is known to be missing stands in
//! [`State::Owes`], in words, and is shown in red.

use crate::erosion::{self, Here};
use crate::flora::{Build, KINDS, Plant, VARIANTS};
use crate::flowing::Matter;
use crate::gravity::{EARTH, Pull};
use crate::steady;
use glam::{DVec3, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Law {
    Gravity,
    Wind,
    Heat,
    Water,
    /// What it takes to break it.
    Strength,
    /// Rubbing, and how steep a thing lies.
    Rest,
    Pressure,
    Floating,
    /// How it moves, and what happens where it strikes.
    Motion,
    Light,
    Sound,
    Charge,
    /// What dissolves, burns, rusts and rots.
    Chemistry,
    /// What the ages do.
    Time,
}

impl Law {
    pub const ALL: [Self; 14] = [
        Self::Gravity,
        Self::Wind,
        Self::Heat,
        Self::Water,
        Self::Strength,
        Self::Rest,
        Self::Pressure,
        Self::Floating,
        Self::Motion,
        Self::Light,
        Self::Sound,
        Self::Charge,
        Self::Chemistry,
        Self::Time,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Gravity => "Gravity",
            Self::Wind => "Wind",
            Self::Heat => "Temperature",
            Self::Water => "Water",
            Self::Strength => "Strength",
            Self::Rest => "Friction",
            Self::Pressure => "Pressure",
            Self::Floating => "Floating",
            Self::Motion => "Motion",
            Self::Light => "Light",
            Self::Sound => "Sound",
            Self::Charge => "Charge",
            Self::Chemistry => "Chemistry",
            Self::Time => "Time",
        }
    }

    /// What is done to it to see who heeds it.
    pub fn trial(self) -> &'static str {
        match self {
            Self::Gravity => "half the pull",
            Self::Wind => "a gale for a breeze",
            Self::Heat => "colder or hotter",
            Self::Water => "wetter or drier",
            Self::Strength => "harder stuff",
            Self::Rest => "a rougher bed, or a steeper one",
            Self::Pressure => "more on top of it",
            Self::Floating => "lighter or heavier",
            Self::Motion => "faster",
            Self::Light => "sun for shade",
            Self::Sound => "louder",
            Self::Charge => "a storm's charge",
            Self::Chemistry => "other stuff",
            Self::Time => "a hundred times as long",
        }
    }
}

// ---- The gate.

/// How a kind may be let off gravity, and why.
pub const EXCEPT: [(Build, &str); 3] = [
    (
        Build::Pad,
        "floats: water bears it, and water answers for it",
    ),
    (
        Build::Stone,
        "its own block has been worn and let fall by the world's pull already",
    ),
    (
        Build::Crystal,
        "grew in still water that bore it, as large as its hollow let it",
    ),
];

pub fn excepted(build: Build) -> Option<&'static str> {
    EXCEPT.iter().find(|e| e.0 == build).map(|e| e.1)
}

/// How many times as tall as on Earth a stem of one shape stands under a
/// pull: a column that buckles by its own weight (Greenhill, 1881; see
/// `strand::stands`), with its thickness kept.
pub fn stands_taller(pull: Pull) -> f32 {
    ((EARTH / pull.get()).cbrt() as f32).clamp(0.35, 2.5)
}

/// What has been put into the world is given over to its pull. The last thing
/// that is done to it; whoever puts something in need not know of it.
pub fn settle(all: &mut [Plant], pull: Pull) {
    let taller = stands_taller(pull);
    if (taller - 1.0).abs() < 1.0e-4 {
        return;
    }
    for one in all {
        if excepted(one.kind().build).is_none() {
            one.height *= taller;
        }
    }
}

// ---- The proof.

/// How a thing stands to a law.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    /// It was measured: a number of it as things are, and with the law
    /// changed.
    Measured(f64, f64),
    /// The law does not touch it, and why.
    Except(&'static str),
    /// It should, and does not yet.
    Owes(&'static str),
}

impl State {
    /// Whether it does what it must.
    pub fn holds(&self) -> bool {
        match self {
            Self::Measured(a, b) => {
                a.is_finite() && b.is_finite() && (a - b).abs() > 0.005 * a.abs().max(b.abs())
            }
            Self::Except(_) => true,
            Self::Owes(_) => false,
        }
    }
}

/// A thing in the world, and how it stands to each law.
#[derive(Clone, Debug)]
pub struct Row {
    pub thing: &'static str,
    /// What was measured of it.
    pub by: &'static str,
    pub laws: Vec<State>,
}

/// Everything, measured now.
pub fn report() -> Vec<Row> {
    use State::{Except, Measured, Owes};
    let (whole, half) = (Pull::EARTH, Pull(EARTH * 0.5));
    let mut all = Vec::new();
    let mut row = |thing, by, laws: [State; 4]| {
        let mut laws = laws.to_vec();
        // (The rest of physics: who is not named there owes by himself.)
        laws.extend(
            Law::ALL[4..]
                .iter()
                .map(|l| crate::physics::state(thing, *l)),
        );
        all.push(Row { thing, by, laws });
    };

    // ---- Beasts.
    let limb = |pull: Pull| f64::from(crate::beast::built_for(pull).1);
    row(
        "Beasts",
        "how thick their limbs are for their size",
        [
            Measured(limb(whole), limb(half)),
            Owes("the wind neither moves their hair nor leans on them"),
            Owes("no fat, fur or colour by how cold it is where they live"),
            Owes("they are never wet, and do not swim"),
        ],
    );

    // ---- Water.
    let river = |flow: f64, pull: Pull| crate::rivers::speed_of(flow, 0.004, pull);
    row(
        "Rivers and creeks",
        "how fast they run",
        [
            Measured(river(80.0, whole), river(80.0, half)),
            Except(
                "wrinkled by it, more where it blows against the stream: drawn, and not measured here",
            ),
            Measured(
                crate::frost::on_water(-2.0, 0.3),
                crate::frost::on_water(-20.0, 0.3),
            ),
            Measured(river(80.0, whole), river(20.0, whole)),
        ],
    );
    let waves =
        |pull: Pull, wind: f64| crate::waves::WaveField::new(1, pull.get()).typical_height(wind);
    row(
        "Waves of the sea",
        "how high they go",
        [
            Measured(waves(whole, 8.0), waves(half, 8.0)),
            Measured(waves(whole, 4.0), waves(whole, 16.0)),
            {
                // Off a frozen shore, at the end of summer and of winter.
                let up = glam::DVec3::new(0.28, 0.96, 0.0).normalize();
                let calm = |season: f64| 1.0 - crate::frost::on_sea(up, -40.0, season);
                Measured(
                    calm(30.0) * waves(whole, 8.0),
                    calm(-30.0) * waves(whole, 8.0),
                )
            },
            Except("they are water"),
        ],
    );
    let under = |pull: Pull, rain: f64| {
        let cell = |height: f64, lowest: f64, beside: [u32; 4]| crate::aquifer::Ground {
            height,
            lowest,
            rain,
            passes: 1.0,
            beside,
        };
        let cells = [
            cell(-10.0, -10.0, [0, 1, 0, 1]),
            cell(9000.0, 9000.0, [0, 2, 1, 1]),
            cell(9000.0, 9000.0, [1, 1, 2, 2]),
        ];
        crate::aquifer::table(&cells, 60_000.0, pull)[2]
    };
    row(
        "Water under the ground",
        "how high it stands inland",
        [
            Measured(under(whole, 0.4), under(half, 0.4)),
            Except(
                "the air over it is as wet as it; and what wind takes of a spring is a thousandth",
            ),
            Measured(
                crate::frost::lets_through(8.0),
                crate::frost::lets_through(-8.0),
            ),
            Measured(under(whole, 0.4), under(whole, 0.7)),
        ],
    );

    // ---- Rock and soil.
    let splits = |mean: f64| crate::frost::splits(mean, 11.0, 0.5);
    let wall = |pull: Pull, wet: f64| steady::wall(60.0, 1.4, 0.5, wet, pull);
    let lip = |pull: Pull, wind: f64| {
        let lip = steady::Lip {
            juts: 4.0,
            thick: 2.0,
            hard: 0.6,
            wet: 0.3,
            bears: 0.0,
            wind,
        };
        steady::lip(&lip, pull)
    };
    row(
        "Cliffs and overhangs",
        "how many times over they hold",
        [
            Measured(wall(whole, 0.2), wall(half, 0.2)),
            Measured(lip(whole, 3.0), lip(whole, 60.0)),
            Measured(splits(12.0), splits(-3.0)),
            Measured(wall(whole, 0.0), wall(whole, 1.0)),
        ],
    );
    let soil = |pull: Pull, wind: f64, soaked: f64| {
        let cover = steady::Cover {
            lean: 0.6,
            deep: 1.0,
            grip: 0.6,
            sticks: 3000.0,
            roots: 5000.0,
            soaked,
            laden: 0.0,
            trees: 0.7,
            wind,
        };
        steady::cover(&cover, pull)
    };
    let creep = |warmth: f64| erosion::creeps(&Here::under(0.4, warmth));
    row(
        "Soil on a slope",
        "how many times over it holds; how it creeps",
        [
            Measured(soil(whole, 3.0, 0.3), soil(half, 3.0, 0.3)),
            Measured(soil(whole, 3.0, 0.3), soil(whole, 40.0, 0.3)),
            Measured(creep(0.0), creep(18.0)),
            Measured(soil(whole, 3.0, 0.0), soil(whole, 3.0, 1.0)),
        ],
    );
    let stone = |pull: Pull, wind: f64| steady::standing(3.0, 0.8, wind, 0.3, pull);
    row(
        "Loose rocks",
        "how many times over they stand",
        [
            Measured(stone(whole, 5.0), stone(half, 5.0)),
            Measured(stone(whole, 5.0), stone(whole, 60.0)),
            Measured(splits(12.0), splits(-3.0)),
            Measured(erosion::carries(0.5, 0.004), erosion::carries(3.0, 0.004)),
        ],
    );
    let roof = |pull: Pull, wet: f64| crate::caves::widest_roof(40.0, 12.0, 0.6, wet, pull);
    let draught = |draws: f64| erosion::air_opens(draws, 14.0, 5.0, 2.0e5);
    let eaten = |rain: f64| erosion::eaten_by_seeping(rain, 0.6, 1.0);
    row(
        "Caves",
        "how wide a roof can be; how far they are eaten out",
        [
            Measured(roof(whole, 0.4), roof(half, 0.4)),
            Measured(draught(1.0), draught(8.0)),
            Measured(erosion::hungry(4.0), erosion::hungry(24.0)),
            Measured(eaten(0.3), eaten(0.8)),
        ],
    );
    let opens = |pull: Pull, flow: f64, warmth: f64| {
        erosion::water_opens(flow, 0.1, warmth, 0.6, 1.0, 1.0e5, pull)
    };
    row(
        "Water in caves",
        "how wide it opens the rock",
        [
            Measured(opens(whole, 0.05, 10.0), opens(half, 0.05, 10.0)),
            Owes("the draught neither ruffles nor dries it"),
            Measured(opens(whole, 0.05, 3.0), opens(whole, 0.05, 30.0)),
            Measured(opens(whole, 0.05, 10.0), opens(whole, 0.5, 10.0)),
        ],
    );
    let peak = |pull: Pull| pull.tallest();
    let takes = |rain: f64| erosion::rain_takes(&Here::under(rain, 14.0));
    let dust = |warmth: f64| erosion::dust_lies(&Here::under(0.28, warmth));
    row(
        "Mountains and open land",
        "how high they stand; what rain, frost and wind take",
        [
            Measured(peak(whole), peak(half)),
            Measured(erosion::loose_and_dry(0.05), erosion::loose_and_dry(0.3)),
            Measured(dust(-1.0), dust(12.0)),
            Measured(takes(0.15), takes(0.8)),
        ],
    );
    row(
        "Dunes",
        "how much sand the wind has to move",
        [
            Except(
                "how long and steep they are goes by the grain and the air, and not by the pull",
            ),
            Measured(erosion::loose_and_dry(0.05), erosion::loose_and_dry(0.3)),
            Measured(
                crate::frost::frees_sand(12.0),
                crate::frost::frees_sand(-8.0),
            ),
            Measured(erosion::sand_flies(0.02), erosion::sand_flies(0.3)),
        ],
    );

    // ---- Fire.
    let lava = Matter::lava(50.0);
    // (With what it glows away: some 190 kilowatts from each square metre.)
    let cooled = |wind: f64, rain: f64| 190.0e3 + crate::flowing::taken(1400.0, wind, rain);
    let runs = |pull: Pull, heat: f64| pull.runs(1.0, 0.1, lava.density, lava.stiffness(heat));
    row(
        "Lava",
        "how fast it runs",
        [
            Measured(runs(whole, 1400.0), runs(half, 1400.0)),
            Measured(cooled(0.0, 0.0), cooled(20.0, 0.0)),
            Measured(runs(whole, 1400.0), runs(whole, 1300.0)),
            Measured(cooled(0.0, 0.0), cooled(0.0, 30.0)),
        ],
    );
    let ash = crate::lingers::aloft;
    row(
        "Ash and smoke",
        "how much is still in the air after a day",
        [
            Measured(ash(1.0, 0.0, whole), ash(1.0, 0.0, half)),
            Except("it goes where the wind goes: drawn, and not measured here"),
            Owes("cold air does not press it down"),
            Measured(ash(1.0, 0.0, whole), ash(1.0, 0.8, whole)),
        ],
    );
    let hole =
        |pull: Pull, wet: bool| crate::falls::dig(1.0e9, 3000.0, 15_000.0, 0.8, pull, wet).width;
    row(
        "What falls from the sky",
        "how wide a hole it digs",
        [
            Measured(hole(whole, false), hole(half, false)),
            Except("at kilometres a second the wind has no time to turn it"),
            Except(
                "at such a blow it is the weight of the ground that counts, not whether it holds",
            ),
            Measured(hole(whole, false), hole(whole, true)),
        ],
    );

    // ---- Weather.
    let dries = crate::lingers::dries_in;
    row(
        "Rain and wet ground",
        "how fast drops fall; how soon it dries",
        [
            Measured(whole.falls(9.0), half.falls(9.0)),
            Measured(dries(12.0, 1.0, 0.3), dries(12.0, 12.0, 0.3)),
            Measured(dries(5.0, 3.0, 0.3), dries(25.0, 3.0, 0.3)),
            Except("it is water"),
        ],
    );
    row(
        "Snow",
        "how fast it falls; how soon it melts",
        [
            Measured(whole.falls(1.3), half.falls(1.3)),
            Measured(crate::lingers::heaps(5.0), crate::lingers::heaps(15.0)),
            Measured(
                crate::lingers::melts_in(1.0),
                crate::lingers::melts_in(12.0),
            ),
            Except(
                "ten millimetres of rain at ten degrees melt one: the warm air does it, that comes with it",
            ),
        ],
    );
    row(
        "Air and clouds",
        "where the weather ends",
        [
            Measured(whole.weather_top(), half.weather_top()),
            Except("it is the wind"),
            Owes("warm air does not rise by itself"),
            Owes("the climate's rain is given, not reckoned from the clouds"),
        ],
    );

    // ---- What grows: each way of being built that there is.
    for &build in &builds() {
        let tall = |pull: Pull| {
            let mut one = [some_plant(build)];
            settle(&mut one, pull);
            f64::from(one[0].height)
        };
        let grows = |rain: f64, warmth: f64| Here::under(rain, warmth).plants;
        let alive = !matches!(
            build,
            Build::Stone | Build::Crystal | Build::Drip | Build::Stump | Build::Home
        );
        let wind = |speed: f32| {
            let foot = DVec3::new(0.3, 0.7, 0.6).normalize() * 6.0e6;
            let up = foot.normalize().as_vec3();
            let along = up.cross(Vec3::Y).normalize() * speed;
            f64::from(
                crate::trunks::sway(
                    foot,
                    up,
                    Vec3::new(0.4, 0.8, 0.0),
                    8.0,
                    0.3,
                    along,
                    false,
                    7.0,
                )
                .length(),
            )
        };
        let no = if build == Build::Stump {
            "dead wood: it grows no more, and stands stiff until it falls"
        } else if build == Build::Home {
            "built, not grown: it stands as its builders left it"
        } else {
            "stone: neither grows nor bends"
        };
        row(
            name_of(build),
            "how tall it stands; how it bends; how thick it grows",
            [
                match excepted(build) {
                    Some(why) => Except(why),
                    None => Measured(tall(whole), tall(half)),
                },
                match build {
                    _ if !alive => Except(no),
                    Build::Log => {
                        Except("a trunk that lies rolls only from some forty metres a second on")
                    }
                    _ => Measured(wind(2.0), wind(20.0)),
                },
                match build {
                    _ if !alive => Except(no),
                    _ => Measured(grows(0.4, 14.0), grows(0.4, -8.0)),
                },
                match build {
                    _ if !alive => Except(no),
                    _ => Measured(grows(0.15, 14.0), grows(0.4, 14.0)),
                },
            ],
        );
    }

    // ---- What was built, and who walks there.
    row(
        "The builders' works",
        "nothing yet",
        [
            Owes("roofs and towers span the same on every world"),
            Owes("wind does not wear them"),
            Owes("frost does not crack them"),
            Owes("rain does not wear them by the system all else does"),
        ],
    );
    let feels = crate::warmth::feels;
    row(
        "Whoever walks there",
        "how high a leap carries; what it feels like",
        [
            Measured(
                crate::gravity::leap().powi(2) / whole.get(),
                crate::gravity::leap().powi(2) / half.get(),
            ),
            Measured(feels(12.0, 1.0, 0.5, 0.0), feels(12.0, 12.0, 0.5, 0.0)),
            Measured(feels(12.0, 1.0, 0.5, 0.0), feels(25.0, 1.0, 0.5, 0.0)),
            Measured(feels(25.0, 1.0, 0.2, 0.0), feels(25.0, 1.0, 0.9, 0.0)),
        ],
    );
    all
}

/// Every way of being built that any kind has: read from the table, so that a
/// new one is held to the laws without being named here.
fn builds() -> Vec<Build> {
    let mut all = Vec::new();
    for kind in KINDS {
        if !all.contains(&kind.build) {
            all.push(kind.build);
        }
    }
    all
}

fn some_plant(build: Build) -> Plant {
    let kind = KINDS.iter().position(|k| k.build == build).unwrap_or(0);
    Plant {
        offset: [0.0; 3],
        height: 4.0,
        turn: 0.0,
        shape: (kind * VARIANTS) as u16,
        row: 255,
        warmth: 10.0,
        rain: 0.5,
        tint: 0.0,
        clad: false,
        far: false,
        stone: [0; 4],
    }
}

fn name_of(build: Build) -> &'static str {
    match build {
        Build::Grown => "Trees",
        Build::Whorled => "Conifers",
        Build::Cap => "Fungi",
        Build::Tuft => "Grass and herbs",
        Build::Rosette => "Ferns and fronds",
        Build::Bush => "Bushes",
        Build::Mound => "Creepers",
        Build::Pad => "Water lilies",
        Build::Log => "Fallen trunks",
        Build::Stump => "Stumps and broken stems",
        Build::Home => "What beasts build",
        Build::Cane => "Canes",
        Build::Drape => "What hangs down cliffs",
        Build::Stone => "Stones and boulders",
        Build::Crystal => "Crystals",
        Build::Drip => "Dripstone",
        Build::Palm => "Palms",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every thing answers to gravity or is excepted, and whatever says that
    /// it was measured does change. What is owed is counted: when some of it
    /// is built the number here goes down, and it must never go up.
    #[test]
    fn everything_answers_or_is_excepted() {
        let (mut owed, mut rest) = (Vec::new(), 0);
        for row in report() {
            assert_eq!(row.laws.len(), Law::ALL.len());
            for (law, state) in Law::ALL.iter().zip(&row.laws) {
                match state {
                    State::Owes(what) if Law::ALL[..4].contains(law) => {
                        owed.push(format!("{}: {what}", row.thing));
                    }
                    State::Owes(_) => rest += 1,
                    state => assert!(state.holds(), "{} and {law:?}: {state:?}", row.thing),
                }
            }
        }
        println!("{} things owed:\n  {}", owed.len(), owed.join("\n  "));
        println!("and {rest} of the rest of physics");
        // (Eight, and three of the beasts, which came on 27 December 2026 and
        // answer to gravity only.)
        assert!(owed.len() <= 11, "{} owed", owed.len());
        assert!(rest <= 256, "{rest} owed of the rest");
    }

    /// Every kind of thing there is, one by one, goes through the gate.
    #[test]
    fn every_kind_stands_taller_where_less_pulls() {
        for (k, kind) in KINDS.iter().enumerate() {
            let mut one = [Plant {
                shape: (k * VARIANTS) as u16,
                ..some_plant(kind.build)
            }];
            let was = one[0].height;
            settle(&mut one, Pull::EARTH);
            assert_eq!(one[0].height, was);
            settle(&mut one, Pull(EARTH / 6.0));
            let changed = one[0].height > 1.5 * was;
            assert!(
                changed != excepted(kind.build).is_some(),
                "{} does not heed the pull",
                kind.name
            );
        }
    }

    /// Every page of source either takes the world's pull or is named here
    /// with the reason why it need not. A new page is not named: so it is
    /// held to gravity from its first day.
    #[test]
    fn every_page_heeds_gravity_or_says_why_not() {
        const NOTHING_IN_IT: &str = "sums, tables or patterns: nothing in it has weight";
        const GOES_BY_THE_GATE: &str = "what it makes goes through `settle`";
        const OF_THE_BUILDERS: &str = "owed: the builders' works";
        const AFLOAT: &str = "lives in water, which bears it (`sea/place.rs` weighs it)";
        let named: &[(&str, &[&str])] = &[
            (
                NOTHING_IN_IT,
                &[
                    "solid.rs",
                    "stopwatch.rs",
                    "fare.rs",
                    "cube.rs",
                    "leaf.rs",
                    "tongue.rs",
                    "field.rs",
                    "seed.rs",
                    "scratches.rs",
                    "reckoning.rs",
                    "bark.rs",
                    "noise.rs",
                    "handy.rs",
                    "dice.rs",
                    "liquid.rs",
                    "sun.rs",
                    "frost.rs",
                    "gate.rs",
                    "grid.rs",
                    "coasts.rs",
                ],
            ),
            (
                "how plates move: what pulls them is told against what holds them back, and \
                 both go with the pull; how high the ranges stand is `plates.rs`, by it",
                &["drift.rs", "rifts.rs", "grain.rs"],
            ),
            ("measures and maps what others made", &["tectonics.rs"]),
            (
                GOES_BY_THE_GATE,
                &[
                    "oases.rs",
                    "hollows.rs",
                    "fungi.rs",
                    "fruit.rs",
                    "deadwood.rs",
                    "dead.rs",
                    "homes.rs",
                ],
            ),
            (
                OF_THE_BUILDERS,
                &["stand.rs", "rooms.rs", "within.rs", "things.rs"],
            ),
            (
                "the roc's shape and how its wings go: what carries it is in `flight.rs` and \
                 `flier.rs`, by the pull",
                &["roc.rs", "motion.rs", "wings.rs"],
            ),
            (
                "how a creature gets its food, and what a weapon weighs and how long it is: \
                 what the pull makes of them is in `lives/needs.rs` and `lives/fight.rs`",
                &["lives.rs", "guild.rs", "arms.rs"],
            ),
            (
                AFLOAT,
                &[
                    "body.rs",
                    "moving.rs",
                    "medusa.rs",
                    "pigment.rs",
                    "dwellers.rs",
                    "senses.rs",
                    "limbs.rs",
                ],
            ),
            (
                "is handed the pull by who asks: creeks by `rivers.rs`, air by `gravity.rs`",
                &["creeks.rs", "air.rs"],
            ),
            (
                "wind among things: air as light as itself neither rises nor falls. Owed: \
                 warm air that does",
                &["airs.rs", "weather.rs"],
            ),
            (
                "bends with the wind as it is drawn: stiffness, not weight. Owed: that limbs \
                 hang lower where more pulls",
                &["trunks.rs"],
            ),
            (
                "as wide as `caves::widest_roof` lets it be, by the pull; what fell lies at \
                 rest, which no pull changes",
                &["chamber.rs"],
            ),
            (
                "the shape, coat or paint of a beast: `heft.rs` and `brawn.rs` weigh it, and \
                 `ways.rs` moves it, by the pull",
                &[
                    "beast.rs",
                    "hair.rs",
                    "flesh.rs",
                    "parts.rs",
                    "figure.rs",
                    "condor.rs",
                    "features.rs",
                    "upright.rs",
                    "cragwing.rs",
                    "clay.rs",
                    "bog.rs",
                    "anatomy.rs",
                    "human.rs",
                    "skeletons.rs",
                    "horned.rs",
                    "fit.rs",
                    "leaper.rs",
                    "rollback.rs",
                    "under.rs",
                    "robe.rs",
                    "quilled.rs",
                    "visage.rs",
                    "silverleap.rs",
                    "frame.rs",
                    "spotted.rs",
                    "squatter.rs",
                    "paint.rs",
                    "wear.rs",
                    "pose.rs",
                    "build.rs",
                    "mushroom.rs",
                    "hall.rs",
                    "touch.rs",
                ],
            ),
            (
                "what a beast does, told as places for its joints: `heft.rs` lets the pull \
                 have its say",
                &["croc_leaper.rs", "plain.rs", "burrow_leopard.rs"],
            ),
            (
                "where one lives and what it is like: warmth, rain and temper",
                &[
                    "range.rs",
                    "nature.rs",
                    "climate.rs",
                    "habits.rs",
                    "homes.rs",
                ],
            ),
            (
                AFLOAT,
                &[
                    "fish.rs",
                    "stock.rs",
                    "hybrids.rs",
                    "climes.rs",
                    "second.rs",
                    "across.rs",
                    "odd.rs",
                    "kin.rs",
                    "ancient.rs",
                    "risen.rs",
                ],
            ),
            (
                "told in halves of a member and in times its own weight: `colony.rs` has the pull",
                &["shapes.rs"],
            ),
            (
                "which bird a nest belongs to: `lives/table.rs` and `flight.rs` have the pull",
                &["nesters.rs"],
            ),
            (OF_THE_BUILDERS, &["built.rs"]),
            (
                "voices, rustling and fire: a voice goes by the weight of who has it, grass by \
                 the wind and fire by its heat; how thick the air is is told in `sound.rs`",
                &["birds.rs", "blaze.rs", "meadow.rs"],
            ),
            (
                "how much water air holds, and drops too fine to fall",
                &["vapour.rs"],
            ),
            (
                "what soil does to a wood: how deep it lies on a slope is told by `steady.rs`",
                &["soil.rs"],
            ),
            (
                "rock seen from afar, joined of pieces that were made by the pull",
                &["afar.rs"],
            ),
            (
                "owed: Wicklings fly and fall in times of their own, whatever pulls",
                &["wickling.rs"],
            ),
            (
                "owed: ants, bees and moles go at paces of their own, whatever pulls; they are \
                 so light that it would hardly tell",
                &["tenants.rs", "small.rs", "bodies.rs"],
            ),
            (
                "directions of stars and nothing that falls: the planet turns under them",
                &["stars.rs"],
            ),
            (
                "a moon's ground: its craters come from `atlas.rs`, by the pull",
                &["moonland.rs"],
            ),
        ];
        fn walk(dir: &std::path::Path, all: &mut Vec<(String, String)>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, all);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    let name = path.file_name().unwrap().to_string_lossy().to_string();
                    all.push((name, std::fs::read_to_string(&path).unwrap()));
                }
            }
        }
        let mut pages = Vec::new();
        walk(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut pages,
        );
        for (name, text) in &pages {
            let heeds = ["pull", "Pull", "gravity"].iter().any(|w| text.contains(w));
            let named = named.iter().any(|(_, n)| n.contains(&name.as_str()));
            assert!(
                heeds || named,
                "{name} does not heed gravity. Ask the world for its pull (docs/gravity.md), or \
                 name it here with the reason why it need not."
            );
        }
    }
}
