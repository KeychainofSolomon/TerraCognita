//! Whether the systems of the world tell one story.
//!
//! The owner: "remember, congruence". `laws.rs` asks whether a thing obeys;
//! here two systems are asked the same question about the same place, and
//! their answers are laid side by side. (Some go by one number and must go on
//! doing so: beds, ground water, pull. Others have to agree by themselves.)
//! Where they differ one of them is wrong, or has made up a number of its own.
//!
//! Where it can be, what is built is asked and not what it says of itself:
//! the walls of a cave are felt for, its skin is hewn as it is drawn.

use crate::beneath;
use crate::caves::Cave;
use crate::erosion;
use crate::rock::{self, BED};
use crate::terrain::Planet;
use glam::DVec3;
use std::sync::Arc;

/// One question, and two answers.
#[derive(Clone, Debug)]
pub struct Check {
    pub asks: &'static str,
    /// Who was asked, and what he said.
    pub one: (&'static str, f64),
    pub other: (&'static str, f64),
    pub unit: &'static str,
    /// Whether that agrees.
    pub holds: bool,
}

fn same(
    asks: &'static str,
    one: (&'static str, f64),
    other: (&'static str, f64),
    unit: &'static str,
    slack: f64,
) -> Check {
    Check {
        asks,
        one,
        other,
        unit,
        holds: (one.1 - other.1).abs() <= slack,
    }
}

/// `one` may be as much as `other`, and no more.
fn at_most(
    asks: &'static str,
    one: (&'static str, f64),
    other: (&'static str, f64),
    unit: &'static str,
) -> Check {
    Check {
        asks,
        one,
        other,
        unit,
        holds: one.1 <= other.1 * 1.001 + 1.0e-6,
    }
}

/// What can be asked about any place on land.
pub fn of_place(planet: &Planet, up: DVec3) -> Vec<Check> {
    let mut all = Vec::new();
    // The account of all erosion against the ground that one stands on.
    let told = erosion::told(planet, up, 4.0);
    all.push(same(
        "How high is the ground?",
        ("the ground", told.height),
        (
            "the erosion account, added up",
            told.account.sum() + told.account.before,
        ),
        "m",
        0.05,
    ));
    let (fine, coarse) = (planet.height(up, 1.0).value, planet.height(up, 60.0).value);
    all.push(same(
        "Is far ground the same ground?",
        ("from near", fine),
        ("from far", coarse),
        "m",
        // (As much as a hollow in limestone or a gully that is too small to
        // be seen from there.)
        20.0,
    ));
    // Water in the ground, by who digs down to it.
    if let Some(down) = planet.sands().and_then(|s| s.down(up)) {
        all.push(at_most(
            "Does the water in the ground lie under it?",
            ("the ground water", fine - down),
            ("the ground", fine.max(0.0) + 20.0),
            "m",
        ));
    }
    let below = planet.beneath();
    all.push(same(
        "What does one weigh below?",
        ("the world beneath", below.gravity),
        (
            "the pull at that depth",
            planet.gravity * (planet.radius - beneath::DOWN) / planet.radius,
        ),
        "m/s\u{b2}",
        1.0e-6,
    ));
    all
}

/// What can be asked about a fire, burning or burnt out: of the fire itself,
/// and of the ground, the water, the climate and the wind where it ran.
pub fn of_burn(planet: &Planet, burn: &crate::burns::Burn) -> Vec<Check> {
    let mut all = Vec::new();
    let yes = |b: bool| if b { 1.0 } else { 0.0 };
    // A place well inside it, before the wind: a third of the way that it
    // has run so far. (Its rim is ragged by up to half.)
    let way = 0.3 * f64::from(burn.reach[0]) * burn.share;
    let inside = (burn.at + burn.before() * (way / planet.radius)).normalize();
    if burn.share > 0.2 {
        all.push(same(
            "Has it burnt where the fire says it ran?",
            (
                "the fire's own rim",
                yes(burn.over(inside, planet.radius).is_some()),
            ),
            (
                "the world's record, that ground and plants ask",
                yes(planet.burnt(inside).is_some()),
            ),
            "(1 yes, 0 no)",
            0.0,
        ));
    }
    let (ground, water) = planet.ground_and_water(inside, 30.0);
    all.push(at_most(
        "Does no fire stand in water?",
        (
            "the water where it ran",
            water.map_or(0.0, |w| w.deep).max(-ground.value).max(0.0),
        ),
        ("what a fire wades", 0.05),
        "m",
    ));
    let here = planet.climate(burn.at, planet.height(burn.at, 30.0).value as f32);
    let readily = crate::burns::burns(f64::from(here.rain), f64::from(here.warmth));
    // (A volcano's heat lights whatever can burn at all: wet country too.)
    if burn.cause != crate::burns::Cause::Heat {
        all.push(Check {
            asks: "Does the country burn where a fire began?",
            one: ("the climate's readiness to burn", readily),
            other: ("the least that lets a fire begin", 0.0),
            unit: "(0 to 1)",
            holds: readily > 0.0,
        });
    }
    let weather = crate::weather::Weather::new(crate::weather::Settings {
        seed: planet.seed,
        day: 86_400.0,
        radius: planet.radius,
    });
    let wind = weather.belt_wind(burn.at);
    let wind = wind - burn.at * wind.dot(burn.at);
    if wind.length() > 0.5 {
        all.push(at_most(
            "Did it run before the wind?",
            (
                "the fire's way against the wind of the belts",
                burn.before().angle_between(wind).to_degrees(),
            ),
            // (A day's own wind turns from the belts' by up to 43 degrees.)
            ("as far as a day's wind turns", 45.0),
            "degrees",
        ));
    }
    all.push(at_most(
        "Does its run take no longer than all its burning?",
        ("its run before the wind", burn.runs * 8766.0),
        ("all its burning", burn.lasts * 8766.0),
        "h",
    ));
    all
}

/// What can be asked about a cave.
pub fn of_cave(planet: &Planet, cave: &Arc<Cave>) -> Vec<Check> {
    let mut all = Vec::new();
    let up = cave.origin.normalize();
    let pull = planet.pull();
    // ---- Its rock is the rock of the country.
    all.push(same(
        "Which beds is it cut through?",
        ("the cave", cave.fold),
        ("the cliffs outside", planet.beds(up, 4.0).fold),
        "m",
        0.01,
    ));
    // Felt for: how far the wall lies off in firm beds and in soft ones.
    let dry = |h: &&crate::caves::Hall| h.half > 14.0 && h.high > 14.0;
    let (mut firm, mut soft) = ((0.0, 0.0), (0.0, 0.0));
    let mut rooms: Vec<_> = cave.halls.iter().filter(dry).collect();
    rooms.sort_by(|a, b| b.half.total_cmp(&a.half));
    for hall in rooms.iter().take(6) {
        for bed in 0..((0.7 * hall.high / BED) as i64) {
            let pile = cave.base + cave.fold + hall.at.z + 0.45 * hall.lake;
            let at = ((pile / BED).ceil() + bed as f64 + 0.35) * BED;
            let z = at - cave.base - cave.fold;
            let hard = rock::bed(at).0;
            for turn in 0..16u32 {
                let way = DVec3::new(
                    (f64::from(turn) * std::f64::consts::FRAC_PI_8).cos(),
                    (f64::from(turn) * std::f64::consts::FRAC_PI_8).sin(),
                    0.0,
                );
                // From outside inward, past what opens beyond.
                let far = (0..60)
                    .map(|k| hall.half * (1.25 - 0.02 * f64::from(k)))
                    .find(|r| cave.air(hall.at.with_z(z) + way * *r).free > 0.0);
                let Some(far) = far else { continue };
                // (Against how a vault narrows upward.)
                let lifts = (z - hall.at.z).max(0.0) / hall.high;
                let share = far / hall.half / (1.0 - lifts * lifts).max(0.1).sqrt();
                let side = if hard > 0.05 {
                    &mut firm
                } else if hard < -0.05 {
                    &mut soft
                } else {
                    continue;
                };
                side.0 += share;
                side.1 += 1.0;
            }
        }
    }
    if firm.1 > 40.0 && soft.1 > 40.0 {
        all.push(at_most(
            "Do firm beds stand out into its rooms?",
            ("how far off firm beds are", firm.0 / firm.1),
            ("how far off soft ones are", soft.0 / soft.1),
            "of a room",
        ));
    }
    // ---- What came down lies there.
    let (mut fell, mut lies) = (0.0, 0.0);
    for hall in &cave.halls {
        let (a, b) = hall.shape.fallen_and_lying();
        fell += a;
        lies += b;
    }
    if fell > 0.0 {
        all.push(same(
            "Is there as much rubble as is missing above?",
            ("what fell, less what water took", fell),
            ("the hills of rubble", lies),
            "m\u{b3}",
            0.02 * fell,
        ));
    }
    // ---- Its roofs hold, by the law that cliffs stand by.
    if let Some((half, holds)) = cave
        .halls
        .iter()
        .map(|h| {
            let over = planet.height(cave.world(h.at).normalize(), 4.0).value
                - cave.base
                - h.at.z
                - h.high;
            let hard = planet.beds(up, 4.0).at(cave.base + h.at.z).hard.max(0.45);
            let holds =
                crate::caves::widest_roof(200.0, over.min(12.0 + 0.10 * over), hard, 0.4, pull);
            (h.half, holds)
        })
        .max_by(|a, b| (a.0 / a.1).total_cmp(&(b.0 / b.1)))
    {
        all.push(at_most(
            "Does its widest roof hold?",
            ("half as wide as it is", half),
            ("half as wide as it could be", holds * 1.09),
            "m",
        ));
    }
    // ---- Water.
    if let Some(down) = planet.sands().and_then(|s| s.down(up))
        && cave.deep
    {
        // (In open lime it may lie lower, by the valley it drains to; never
        // higher.)
        all.push(at_most(
            "Does its water stand no higher than the country's?",
            ("the cave", cave.base + cave.table),
            (
                "the country's ground water",
                cave.base - down.clamp(0.0, cave.base.max(0.0)) + 0.5,
            ),
            "m",
        ));
    }
    let lakes: Vec<f64> = cave
        .halls
        .iter()
        .filter(|h| h.lake > 0.0)
        .map(|h| h.level)
        .collect();
    if let (Some(low), Some(top)) = (
        lakes.iter().copied().reduce(f64::min),
        lakes.iter().copied().reduce(f64::max),
    ) {
        all.push(same(
            "Do all its lakes stand level?",
            ("the lowest", low),
            ("the highest", top),
            "m",
            0.01,
        ));
        all.push(same(
            "Do they stand where the water stands?",
            ("the lakes", low),
            ("the water in the rock", cave.table),
            "m",
            0.01,
        ));
    }
    // ---- Warmth, by the cave and by the planet, where no water runs.
    if let Some(h) = cave.halls.iter().min_by(|a, b| a.at.z.total_cmp(&b.at.z)) {
        let mean = f64::from(crate::biome::climate(up.as_vec3(), cave.base as f32, pull).warmth);
        let rock = planet.warmth_below(up, mean, -h.at.z);
        all.push(at_most(
            "Is its air no hotter than its rock?",
            (
                "the air of its deepest room",
                cave.warmth(planet, h.at, h.flow),
            ),
            ("the rock there", rock.max(mean)),
            "\u{b0}",
        ));
    }
    // ---- What is drawn is what one walks on. (Asked in a hall: the piece with
    // the mouth has the open ground for a skin as well.)
    if let Some(tile) = (0..cave.tiles.len()).find(|t| {
        cave.halls
            .first()
            .is_some_and(|h| cave.off_tile(*t, cave.world(h.at)) <= 0.0)
    }) {
        let wall = Arc::new(cave.tile(tile));
        let made = planet.hew(&wall, DVec3::X);
        let middle = made.center;
        // Half a cell before each point there is air, half a cell behind rock.
        let near = 0.6 * cave.cell;
        let (mut off, mut of) = (0.0, 0.0);
        for p in made.points.iter().filter(|p| p.river[0] <= 0.0).step_by(7) {
            let at = middle + glam::Vec3::from(p.offset).as_dvec3();
            let faces = glam::Vec3::from(p.normal).as_dvec3();
            let free = |d: f64| cave.air(cave.local(at + faces * d)).free > 0.0;
            of += 1.0;
            off += f64::from(u8::from(!free(near) || free(-near)));
        }
        if of > 0.0 {
            all.push(at_most(
                "Is the wall that is drawn the wall one touches?",
                ("further off than half a cell", 100.0 * off / of),
                ("let pass, at sharp edges", 12.0),
                "of 100",
            ));
        }
    }
    // ---- It ends above the world beneath.
    let lowest = cave.knots.iter().map(|k| k.at.z).fold(0.0, f64::min);
    all.push(at_most(
        "Is there rock between it and the world beneath?",
        ("the roof of that", beneath::ROOF - beneath::DOWN),
        ("the foot of this", cave.base + lowest),
        "m",
    ));
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_systems_tell_one_story() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let mut deep = 0;
        let mut wrong = Vec::new();
        for k in 0..60_000u32 {
            let y = 1.0 - 2.0 * (f64::from(k) * 0.754_877_666).fract();
            let (t, r) = (f64::from(k) * 3.580_412, (1.0 - y * y).sqrt());
            let to = DVec3::new(r * t.cos(), y, r * t.sin());
            let Some(cave) = planet.cave_in(Planet::cave_square(to)) else {
                continue;
            };
            if !cave.deep {
                continue;
            }
            deep += 1;
            println!("---- {} at {:.0} m", cave.name(), cave.base);
            for c in of_place(&planet, cave.origin.normalize())
                .into_iter()
                .chain(of_cave(&planet, &cave))
            {
                println!(
                    "{} {}  {}: {:.2} {}; {}: {:.2} {}",
                    if c.holds { "  " } else { "NO" },
                    c.asks,
                    c.one.0,
                    c.one.1,
                    c.unit,
                    c.other.0,
                    c.other.1,
                    c.unit
                );
                if !c.holds {
                    wrong.push(c.asks);
                }
            }
            if deep == 5 {
                break;
            }
        }
        assert!(deep == 5 && wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn fire_tells_the_same_story() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let (mut fires, mut wrong) = (0, Vec::new());
        let mut seen = std::collections::BTreeSet::new();
        for k in 0..20_000u32 {
            let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 20_000.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
            if planet.unwatered(to, 400.0).value < 5.0 {
                continue;
            }
            for burn in planet.burns_near(to, 600.0) {
                if !seen.insert(burn.at.to_array().map(f64::to_bits)) {
                    continue;
                }
                fires += 1;
                for c in of_burn(&planet, &burn) {
                    if !c.holds {
                        println!(
                            "NO {}  {}: {:.2} {}; {}: {:.2} {} ({:?}, {:.0} m)",
                            c.asks,
                            c.one.0,
                            c.one.1,
                            c.unit,
                            c.other.0,
                            c.other.1,
                            c.unit,
                            burn.cause,
                            burn.reach[0]
                        );
                        wrong.push(c.asks);
                    }
                }
            }
            if fires >= 200 {
                break;
            }
        }
        println!("{fires} fires asked");
        assert!(
            fires >= 200 && wrong.is_empty(),
            "{} wrong: {wrong:?}",
            wrong.len()
        );
    }
}
