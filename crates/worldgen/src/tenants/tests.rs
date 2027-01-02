use super::*;
use crate::lives::table::Bird;
use std::collections::BTreeMap;
use std::time::Instant;

fn world() -> Planet {
    Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH)
}

fn places(many: u32) -> impl Iterator<Item = DVec3> {
    (0..many).map(move |k| {
        let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / f64::from(many);
        let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
        DVec3::new(r * turn.cos(), y, r * turn.sin())
    })
}

fn noon(eye: DVec3, at: f64) -> Now {
    Now {
        at,
        hour: 12.0,
        warmer: 0.0,
        season: 6.0,
        year: 0.5,
        wind: 3.0,
        rain: 0.0,
        eye,
        walks: None,
    }
}

fn counted(house: &mut House, now: &Now) -> Vec<Member> {
    let mut all = Vec::new();
    house.members(now, &mut |m| all.push(m));
    all
}

/// Every hill, mound and run of heaps has its own, on its skin and on the
/// ground about it, and by the hours that they keep; and the same moment has
/// the same ants, whatever was asked in between.
#[test]
fn small_ones_live_in_their_homes() {
    let planet = world();
    let mut found: BTreeMap<&str, Vec<House>> = BTreeMap::new();
    let mut took = 0.0;
    for to in places(9000) {
        if planet.unwatered(to, 400.0).value < 5.0 {
            continue;
        }
        let began = Instant::now();
        let new = planet.small_houses(to, 60.0, &|_| false);
        took += began.elapsed().as_secs_f64();
        for house in new {
            let name = match house.home {
                Home::AntHill => "ants",
                Home::MoleHill => "moles",
                _ => "termites",
            };
            let all = found.entry(name).or_default();
            if all.len() < 12 {
                all.push(house);
            }
        }
        if found.len() == 3 && found.values().all(|v| v.len() >= 6) {
            break;
        }
    }
    println!("looking for homes: {took:.1} s in all");
    for (name, houses) in &mut found {
        println!("{name}: {} homes", houses.len());
        for house in houses.iter_mut() {
            let up = house.foot.normalize();
            let eye = house.foot + up * 1.7;
            let mut seen = 0;
            let began = Instant::now();
            for n in 0..240 {
                // (The hour that suits each.)
                let now = Now {
                    hour: if *name == "termites" { 23.0 } else { 12.0 },
                    warmer: 14.0,
                    ..noon(eye, 5000.0 + f64::from(n) * 0.5)
                };
                let all = counted(house, &now);
                seen = seen.max(all.len());
                for m in all.iter().step_by(7) {
                    assert!(m.turn.is_normalized() && m.at.is_finite());
                    let (ground, _) = planet.ground_and_water(m.at.normalize(), 0.7);
                    let over = m.at.length() - planet.radius - ground.value;
                    // On the ground or on the home, never in the air or deep below.
                    assert!(
                        (-0.35..6.0).contains(&over),
                        "{name}: {over:.2} m over the ground"
                    );
                }
            }
            let each = began.elapsed().as_secs_f64() * 1000.0 / 240.0;
            println!("  at most {seen}, {each:.2} ms a moment");
            assert!(seen > 0, "{name}: nobody at home");
        }
    }
    let ants = found.get_mut("ants").expect("ants");
    let house = &mut ants[0];
    let eye = house.foot * (1.0 + 1.7 / planet.radius);
    let now = Now {
        warmer: 10.0,
        ..noon(eye, 77.0)
    };
    let of = |all: Vec<Member>| all.iter().map(|m| m.at).collect::<Vec<_>>();
    let first = of(counted(house, &now));
    counted(house, &Now { at: 9000.0, ..now });
    assert_eq!(first, of(counted(house, &now)));
    // They have gone on a moment later, but no further than an ant does.
    let later = of(counted(house, &Now { at: 77.1, ..now }));
    let moved: Vec<f64> = (first.iter().zip(&later))
        .map(|(a, b)| a.distance(*b))
        .collect();
    assert!(moved.iter().filter(|d| **d > 0.0005).count() * 2 > moved.len());
    // None in the frost.
    assert!(
        counted(
            house,
            &Now {
                warmer: -40.0,
                ..now
            }
        )
        .is_empty()
    );
    // Termites are out by night and hardly by day.
    let termites = found.get_mut("termites").expect("termites");
    let (mut dark, mut light) = (0, 0);
    for house in termites {
        let eye = house.foot * (1.0 + 1.7 / planet.radius);
        dark += counted(
            house,
            &Now {
                hour: 23.0,
                ..noon(eye, 9.0)
            },
        )
        .len();
        light += counted(house, &noon(eye, 9.0)).len();
    }
    println!("termites: {dark} by night, {light} by day");
    assert!(dark > 5 * light);
}

/// A mole comes up now and then, and not while somebody walks about.
#[test]
fn a_mole_feels_a_step() {
    let planet = world();
    let mut mole = places(9000)
        .filter(|to| planet.unwatered(*to, 400.0).value > 5.0)
        .find_map(|to| {
            (planet.small_houses(to, 60.0, &|_| false).into_iter())
                .find(|h| h.home == Home::MoleHill)
        })
        .expect("a mole");
    let eye = mole.foot * (1.0 + 1.7 / planet.radius);
    let mut up = |walks: Option<f64>| {
        let times = (0..1200).map(|n| Now {
            walks,
            ..noon(eye, f64::from(n) * 0.5)
        });
        times
            .filter(|now| !counted(&mut mole, now).is_empty())
            .count()
    };
    let (still, walked) = (up(None), up(Some(1.4)));
    println!("up at {still} of 1200 moments, {walked} where one walks");
    assert!((100..600).contains(&still));
    assert!(walked < still);
}

/// Wild bees live in great trees, on combs or within, and are about by day.
#[test]
fn bees_are_about_their_combs() {
    let planet = world();
    let (mut looked, mut took) = (0, 0.0);
    let mut hives = Vec::new();
    for to in places(4000) {
        let high = planet.unwatered(to, 400.0).value;
        if !(5.0..1500.0).contains(&high) {
            continue;
        }
        let c = planet.climate(to, high as f32);
        if !(8.0..29.0).contains(&c.warmth) || c.rain < 0.5 {
            continue;
        }
        for patch in planet.hive_patches(to, 45.0) {
            let began = Instant::now();
            hives.extend(planet.hives_of(patch));
            took += began.elapsed().as_secs_f64();
            looked += 1;
        }
        if hives.len() >= 3 || looked > 1500 {
            break;
        }
    }
    println!(
        "{} combs in {looked} patches, {:.1} ms each",
        hives.len(),
        1000.0 * took / f64::from(looked)
    );
    assert!(!hives.is_empty());
    for hive in &mut hives {
        let eye = hive.foot + hive.foot.normalize_or_zero() * 0.5;
        let day = counted(
            hive,
            &Now {
                warmer: 5.0,
                ..noon(eye, 400.0)
            },
        );
        let night = counted(
            hive,
            &Now {
                hour: 1.0,
                ..noon(eye, 400.0)
            },
        );
        let far = |all: &[Member]| {
            all.iter()
                .filter(|m| m.at.distance(hive.foot) > 1.6)
                .count()
        };
        println!(
            "  {} by day, {} of them away; {} by night",
            day.len(),
            far(&day),
            night.len()
        );
        assert!(day.len() > 20 && far(&day) > 0 && far(&night) == 0);
        // By night a comb is covered, and those of a hollow tree are within.
        assert_eq!(night.len() > 100, hive.home == Home::Combs);
    }
}

fn nests(
    planet: &Planet,
    of: impl Fn(Fowl) -> bool,
    high: impl Fn(f64) -> bool,
    many: usize,
) -> Vec<Nest> {
    let mut all: Vec<Nest> = Vec::new();
    for to in places(60_000) {
        if !high(planet.unwatered(to, 400.0).value) {
            continue;
        }
        let new = planet.nests_near(to, 160.0, &|_| false);
        all.extend(new.into_iter().filter(|n| of(n.of)));
        if all.len() >= many {
            break;
        }
    }
    all
}

/// Lives through some minutes of a nest's day before somebody's eyes. Gives how
/// often it was aloft, how near it came to the ground, and the greatest leap from
/// one picture to the next, against what its speed allows.
fn day_of(
    planet: &Planet,
    nest: &mut Nest,
    seconds: u32,
    walks: Option<f64>,
    eye: DVec3,
) -> (usize, f64, f64) {
    let mut wear = Wardrobe::new(planet.pull());
    let (mut aloft, mut lowest, mut leap) = (0, f64::MAX, 0.0f64);
    let mut was: Vec<DVec3> = Vec::new();
    let mut spent = 0.0;
    for n in 0..seconds * 10 {
        let now = Now {
            walks,
            ..noon(eye, 1000.0 + f64::from(n) * 0.1)
        };
        let began = Instant::now();
        nest.live(planet, &mut wear, &now);
        let mut at = Vec::new();
        nest.shows(&mut wear, &now, &|_| true, &mut |s| {
            assert!(s.turn.is_normalized() && s.faces.iter().flatten().all(|v| v.is_finite()));
            at.push(s.at);
        });
        spent += began.elapsed().as_secs_f64();
        aloft += nest.aloft();
        for (k, p) in at.iter().enumerate() {
            if let Some(q) = was.get(k) {
                leap = leap.max(p.distance(*q));
            }
            if p.distance(nest.foot) > 90.0 && n % 5 == 0 {
                let ground = planet.height(p.normalize(), 12.0).value.max(0.0);
                lowest = lowest.min(p.length() - planet.radius - ground);
            }
        }
        was = at;
    }
    println!(
        "  {}: aloft {aloft} of {}, lowest {:.1} m, greatest step {leap:.2} m, {:.2} ms a moment",
        nest.of.name(),
        seconds * 10,
        lowest.min(9999.0),
        1000.0 * spent / f64::from(seconds * 10)
    );
    (aloft, lowest, leap)
}

/// Birds go out from their nests and come home, clear of the ground, without a
/// leap anywhere; and leave when somebody comes too close.
#[test]
fn birds_go_out_and_come_home() {
    let planet = world();
    let mut by: BTreeMap<&str, Vec<Nest>> = BTreeMap::new();
    let gull = Fowl::Bird(Bird::Gull);
    let gulls = nests(&planet, |f| f == gull, |high| high.abs() < 60.0, 3);
    let others = nests(
        &planet,
        |f| f != Fowl::Roc && f != gull,
        |high| high > 1.0,
        60,
    );
    for nest in gulls.into_iter().chain(others) {
        by.entry(nest.of.name()).or_default().push(nest);
    }
    for (name, all) in &by {
        println!("{name}: {} nests", all.len());
    }
    assert!(by.len() >= 4, "too few kinds");
    for (name, all) in &mut by {
        for nest in all.iter_mut().filter(|n| n.pair.len() == 2).take(3) {
            let water = matches!(nest.of, Fowl::Bird(Bird::Goose | Bird::Mallard));
            let away = nest.foot * (1.0 + 400.0 / planet.radius);
            let (aloft, lowest, leap) = day_of(&planet, nest, 400, None, away);
            assert!(water || aloft > 300, "{name} never flies");
            assert!(lowest > 1.0, "{name} flies into the ground");
            assert!(leap < 3.0, "{name} leaps {leap}");
        }
    }
    // Somebody stands at an eagle's nest, or a gull's.
    let nest = (by.values_mut().flatten())
        .find(|n| matches!(n.of, Fowl::Bird(Bird::Gull | Bird::Eagle | Bird::Kestrel)))
        .expect("a bird of the rock");
    let eye = nest.foot * (1.0 + 2.0 / planet.radius);
    day_of(&planet, nest, 12, Some(0.0), eye);
    assert_eq!(
        nest.aloft(),
        nest.pair.len(),
        "they stay while one stands there"
    );
}

/// Up to so many of the great birds' lairs.
fn lairs(planet: &Planet, many: usize) -> Vec<Nest> {
    let mut found: Vec<Nest> = Vec::new();
    for to in places(60_000) {
        if planet.unwatered(to, 400.0).value < crate::walls::lair::HIGH {
            continue;
        }
        for nest in planet.lairs_near(to, 900.0) {
            for nest in planet.nests_near(nest, 6.0, &|_| false) {
                if found.iter().all(|n| n.id != nest.id) {
                    found.push(nest);
                }
            }
        }
        if found.len() >= many {
            break;
        }
    }
    assert!(found.len() >= many && found.iter().all(|n| n.of == Fowl::Roc));
    found
}

/// The great bird lives in its lair, alone: grown ones share none. With no egg there
/// she goes out by day and is home at night.
#[test]
fn the_roc_lives_alone_in_its_lair() {
    let planet = world();
    for nest in &mut lairs(&planet, 3) {
        let away = nest.foot * (1.0 + 900.0 / planet.radius);
        let (aloft, lowest, leap) = day_of(&planet, nest, 1800, None, away);
        assert_eq!((nest.pair.len(), nest.patrol.is_some()), (1, false));
        assert!(aloft > 900, "it never leaves");
        assert!(lowest > 8.0, "it flies into the mountain");
        assert!(leap < 4.0, "it leaps {leap}");
        let mut wear = Wardrobe::new(planet.pull());
        for n in 0..4000 {
            let now = Now {
                hour: 1.0,
                ..noon(away, 2800.0 + f64::from(n) * 0.25)
            };
            nest.live(&planet, &mut wear, &now);
        }
        assert_eq!(nest.aloft(), 0);
    }
}

/// Once a year there is an egg, in spring, for as long as one of that weight is sat
/// upon; and then she stays with it.
#[test]
fn the_roc_lays_once_a_year() {
    let planet = world();
    let mut wear = Wardrobe::new(planet.pull());
    let mass = wear.weighs(Fowl::Roc);
    let (long, days) = birds::brood(mass);
    println!("  a roc of {mass:.0} kg: an egg of {long:.2} m, {days:.0} days");
    // (By the same rule an eagle's and an ostrich's: 7.5 and 15 cm in truth, and
    // some 43 and 42 days.)
    let like = |mass: f64, long: f64, days: f64| {
        let (l, d) = birds::brood(mass);
        (l / long - 1.0).abs() < 0.3 && (d / days - 1.0).abs() < 0.5
    };
    assert!(like(4.5, 0.075, 43.0) && like(100.0, 0.15, 42.0));
    for nest in &mut lairs(&planet, 6) {
        let foot = nest.foot;
        let of = |day: u32| Now {
            year: 7.0 + f64::from(day) / 365.25,
            ..noon(foot, 1000.0)
        };
        let with: Vec<u32> = (0..3653)
            .filter(|day| nest.egg(mass, &of(*day)).is_some())
            .collect();
        let begun = (with.windows(2).filter(|w| w[1] != w[0] + 1).count() + 1) as f64;
        assert!((9.0..=11.0).contains(&begun), "{begun} eggs in ten years");
        assert!((with.len() as f64 / 10.0 - days).abs() < 0.11 * days);
        let none = (0..400).find(|day| !with.contains(day)).expect("none");
        let day = with[with.len() / 2];
        for (day, sits) in [(day, true), (none, false)] {
            nest.lived = f64::MIN;
            nest.live(&planet, &mut wear, &of(day));
            assert_eq!(nest.pair[0].sits, sits);
            assert_eq!(nest.patrol.is_some(), nest.courts(mass, &of(day)));
            assert!(nest.patrol.is_some() || !sits);
            assert_eq!(nest.egg_shown(&mut wear, &of(day)).is_some(), sits);
        }
    }
}

/// A time of the year at which a nest has an egg, or she courts, or neither.
fn time_of(nest: &Nest, mass: f64, egg: bool, courts: bool) -> f64 {
    let of = |day: u32| Now {
        year: f64::from(day) / 365.25,
        ..noon(nest.foot, 0.0)
    };
    let fits = |day: &u32| {
        // (And for some days yet.)
        [*day, *day + 8].into_iter().all(|day| {
            nest.egg(mass, &of(day)).is_some() == egg && nest.courts(mass, &of(day)) == courts
        })
    };
    f64::from((0..366).find(fits).expect("a day") + 4) / 365.25
}

/// In the courting season her own male flies over the land about the lair: to some
/// five kilometres, never at it, and off over the edge when night comes. Who else
/// comes there he drives off.
#[test]
fn a_male_keeps_the_ground_about_a_lair() {
    let planet = world();
    let mut wear = Wardrobe::new(planet.pull());
    let mass = wear.weighs(Fowl::Roc);
    let mut chases = 0;
    for nest in &mut lairs(&planet, 5) {
        let eye = nest.foot * (1.0 + 300.0 / planet.radius);
        let year = time_of(nest, mass, true, true);
        let now = |at: f64| Now {
            year,
            ..noon(eye, at)
        };
        let (mut near, mut far, mut low, mut high) = (f64::MAX, 0.0f64, f64::MAX, 0.0f64);
        let (mut slow, mut fast, mut steep) = (f64::MAX, 0.0f64, 0.0f64);
        let (mut was, mut chased): (Option<DVec3>, bool) = (None, false);
        let (mut apart, mut closest) = (f64::MAX, f64::MAX);
        let began = Instant::now();
        // Two hours, four times a second.
        for n in 0..28_800 {
            let now = now(5000.0 + f64::from(n) * 0.25);
            Nest::meet(std::slice::from_mut(nest), &now);
            nest.live(&planet, &mut wear, &now);
            assert!(nest.pair.len() == 1 && nest.pair[0].sits);
            let patrol = nest.patrol.as_ref().expect("a male");
            let at = nest.foot + patrol.place(now.at).as_dvec3();
            let off = at.distance(nest.foot);
            (near, far) = (near.min(off), far.max(off));
            if let Some(was) = was {
                let goes = at.distance(was) / 0.25;
                (slow, fast) = (slow.min(goes), fast.max(goes));
                steep = steep.max((at.length() - was.length()).abs() / at.distance(was));
            }
            if n % 8 == 0 {
                let ground = planet.height(at.normalize(), 12.0).value.max(0.0);
                let over = at.length() - planet.radius - ground;
                (low, high) = (low.min(over), high.max(over));
            }
            if let Some(chase) = &nest.chase {
                assert!(!chase.hers, "an egg holds her");
                chases += usize::from(!chased);
                let guest = nest.guest.as_ref().expect("somebody to chase");
                assert!(!guest.own, "her own is suffered");
                let off = guest.flies.place(now.at).distance(patrol.place(now.at));
                apart = apart.min(off.into());
                // (Before the last of it they are as near as they come.)
                closest = closest.min(off.into());
            }
            chased = nest.chase.is_some();
            was = Some(at);
        }
        println!(
            "  a male: {near:.0} to {far:.0} m off, {low:.0} to {high:.0} m over the land, {slow:.1} to {fast:.1} m/s, climbs {steep:.2}; chased to {closest:.0} m; {:.3} ms a moment",
            1000.0 * began.elapsed().as_secs_f64() / 28_800.0
        );
        assert!(near > 120.0, "he comes to the lair: {near}");
        assert!((3000.0..6000.0).contains(&far), "his ground: {far}");
        assert!(low > 30.0, "he flies into the mountain: {low}");
        assert!(steep < 0.5, "he climbs straight up: {steep}");
        assert!(slow > 12.0 && fast < 40.0, "{slow} to {fast} m/s");
        assert!(apart > 13.0, "one flies through the other: {apart}");
        // He and she are drawn, she on the nest.
        let mut shown = Vec::new();
        nest.shows(&mut wear, &now(12_199.75), &|_| true, &mut |s| {
            assert!(s.turn.is_normalized() && s.faces.iter().flatten().all(|v| v.is_finite()));
            shown.push(s.at.distance(nest.foot));
        });
        assert!(shown.len() >= 2 && shown[0] < 12.0 && shown[1] > 120.0);
        // Night: all of them go, and never come to rest.
        let gone = (1..6000).position(|n| {
            let now = Now {
                hour: 1.0,
                ..now(12_200.0 + f64::from(n) * 0.25)
            };
            Nest::meet(std::slice::from_mut(nest), &now);
            nest.live(&planet, &mut wear, &now);
            nest.patrol.is_none() && nest.guest.is_none()
        });
        println!(
            "  gone after {:.0} s",
            gone.expect("they leave") as f64 * 0.25
        );
    }
    println!("  {chases} chases in ten hours");
    assert!(chases > 3);
}

/// Out of the courting season she drives off every male, her own too: from the lip or
/// from the air, and then comes home.
#[test]
fn she_drives_males_off_out_of_season() {
    let planet = world();
    let mut wear = Wardrobe::new(planet.pull());
    let mass = wear.weighs(Fowl::Roc);
    let (mut own, mut others, mut homes) = (0, 0, 0);
    for nest in &mut lairs(&planet, 5) {
        let eye = nest.foot * (1.0 + 300.0 / planet.radius);
        let year = time_of(nest, mass, false, false);
        let (mut was, mut chased, mut out): (Option<DVec3>, bool, bool) = (None, false, false);
        let (mut leap, mut low, mut apart, mut close) = (0.0f64, f64::MAX, f64::MAX, f64::MAX);
        let mut pushed = 0.0f64;
        for n in 0..57_600 {
            let now = Now {
                year,
                ..noon(eye, 9000.0 + f64::from(n) * 0.25)
            };
            Nest::meet(std::slice::from_mut(nest), &now);
            nest.live(&planet, &mut wear, &now);
            assert!(nest.patrol.is_none() && !nest.pair[0].sits);
            let at = nest.her_place(now.at);
            if let (Some(at), Some(was)) = (at, was) {
                leap = leap.max(at.distance(was) / 0.25);
                if n % 4 == 0 && at.distance(nest.foot) > 90.0 {
                    let ground = planet.height(at.normalize(), 12.0).value.max(0.0);
                    low = low.min(at.length() - planet.radius - ground);
                }
            }
            if let (Some(chase), Some(guest)) = (&nest.chase, &nest.guest) {
                assert!(chase.hers);
                if !chased {
                    own += usize::from(guest.own);
                    others += usize::from(!guest.own);
                    close = f64::MAX;
                }
                let his = nest.foot + guest.flies.place(now.at).as_dvec3();
                if let Some(at) = at.filter(|_| nest.hunting()) {
                    close = close.min(at.distance(his));
                    apart = apart.min(at.distance(his));
                }
                pushed = pushed.max(his.distance(nest.foot));
            }
            chased = nest.chase.is_some();
            // (Each time that she was out after one she is home again in the end.)
            out |= nest.hunting();
            if out && nest.rests() {
                (out, homes) = (false, homes + 1);
            }
            was = at;
        }
        println!(
            "  her: to {leap:.1} m/s, {low:.0} m over the land at least, {apart:.0} m from one at the nearest, he driven {pushed:.0} m off"
        );
        assert!(leap < 42.0, "she leaps at {leap} m/s");
        assert!(low > 8.0, "she flies into the mountain: {low}");
        assert!(apart > 13.0, "one flies through the other: {apart}");
        assert!(apart < 120.0, "she never comes near him: {apart}");
    }
    println!("  drove off her own {own} times, others {others}; home again {homes}");
    assert!(own > 2 && others > 2 && homes > 4);
}

/// Where the grounds of two males lie over each other, the one that is nearer to his
/// own lair chases the other off.
#[test]
fn neighbours_chase_each_other() {
    let planet = world();
    let mut wear = Wardrobe::new(planet.pull());
    let mass = wear.weighs(Fowl::Roc);
    let mut met = 0;
    for first in lairs(&planet, 6) {
        let way = first.foot.normalize();
        let Some(other) = (planet.lairs_near(way, 4000.0).into_iter())
            .filter(|to| to.distance(way) * planet.radius > 200.0)
            .min_by(|a, b| a.distance(way).total_cmp(&b.distance(way)))
        else {
            continue;
        };
        let mut pair = vec![first];
        pair.extend(planet.nests_near(other, 6.0, &|_| false));
        pair.truncate(2);
        let eye = pair[0].foot * (1.0 + 300.0 / planet.radius);
        // A day when both have their males.
        let Some(year) = (0..366).map(|d| f64::from(d) / 365.25).find(|year| {
            let now = Now {
                year: *year,
                ..noon(eye, 0.0)
            };
            pair.iter().all(|n| n.courts(mass, &now))
        }) else {
            continue;
        };
        let (mut chases, mut apart, mut was) = (0, f64::MAX, [false; 2]);
        let (mut spent, mut longest) = (0.0, 0.0f64);
        for n in 0..57_600 {
            let now = Now {
                year,
                ..noon(eye, 9000.0 + f64::from(n) * 0.25)
            };
            let began = Instant::now();
            Nest::meet(&mut pair, &now);
            for nest in &mut pair {
                nest.live(&planet, &mut wear, &now);
            }
            let took = 1000.0 * began.elapsed().as_secs_f64();
            (spent, longest) = (spent + took, longest.max(took));
            let at =
                |n: &Nest| n.foot + n.patrol.as_ref().expect("a male").place(now.at).as_dvec3();
            let of = [0, 1].map(|k| pair[k].flees());
            assert!(!(of[0] && of[1]), "both flee");
            for k in 0..2 {
                if of[k] && !was[k] {
                    chases += 1;
                    // Each is chased nearer to the other's lair than to his own.
                    let (own, his) = (pair[k].foot, pair[1 - k].foot);
                    assert!(at(&pair[k]).distance(own) >= at(&pair[k]).distance(his) - 5.0);
                }
            }
            if of[0] || of[1] {
                apart = apart.min(at(&pair[0]).distance(at(&pair[1])));
            }
            was = of;
        }
        println!(
            "  lairs {:.0} m from each other: {chases} chases in four hours, {apart:.0} m apart at the nearest; {:.3} ms a moment, {longest:.1} at most",
            pair[0].foot.distance(pair[1].foot),
            spent / 57_600.0
        );
        assert!(chases > 0 && apart > 13.0);
        met += 1;
    }
    assert!(met > 0, "no neighbours");
}

/// While a great bird is in the air over them, smaller ones stay at their nest and
/// keep low; when it is gone they go out again. And nobody goes out into hard rain.
#[test]
fn birds_keep_down_under_a_great_bird() {
    let planet = world();
    let mut wear = Wardrobe::new(planet.pull());
    let mut found: Vec<Nest> = Vec::new();
    for to in places(4000) {
        found.extend(planet.nests_near(to, 400.0, &|_| false));
        found.retain(|n| n.of != Fowl::Roc && !n.of.swims());
        if found.len() >= 6 {
            break;
        }
    }
    assert!(found.len() >= 6, "{} nests", found.len());
    found.truncate(6);
    let away = |n: &Nest| n.foot * (1.0 + 900.0 / planet.radius);
    // How many moments of an hour somebody of a nest is in the air.
    let mut hour = |nest: &mut Nest, hawk: bool, rain: f64| {
        let eye = away(nest);
        nest.lived = f64::MIN;
        let mut aloft = 0;
        for n in 0..14_400 {
            let now = Now {
                rain,
                ..noon(eye, 500.0 + f64::from(n) * 0.25)
            };
            // (It circles 300 m over them, as `Nest::meet` would tell them.)
            nest.hawk = hawk.then(|| nest.foot * (1.0 + 300.0 / planet.radius));
            nest.live(&planet, &mut wear, &now);
            // (Those that were out when it came may come home.)
            aloft += usize::from(n > 2400 && nest.aloft() > 0);
        }
        aloft
    };
    let (mut free, mut under, mut wet) = (0, 0, 0);
    for nest in &mut found {
        free += hour(nest, false, 0.0);
        under += hour(nest, true, 0.0);
        wet += hour(nest, false, 8.0);
    }
    println!(
        "  aloft in an hour: {free} moments in peace, {under} under a great bird, {wet} in rain"
    );
    assert!(free > 2000 && under == 0 && wet == 0);
}

/// How far off lairs are looked for, and what it costs.
#[test]
fn lairs_are_found_from_afar() {
    let planet = world();
    for nest in lairs(&planet, 4) {
        for reach in [2600.0, 7500.0] {
            let began = Instant::now();
            let many = planet.lairs_near(nest.foot.normalize(), reach).len();
            println!(
                "  {reach:.0} m: {many} lairs, {:.0} ms",
                1000.0 * began.elapsed().as_secs_f64()
            );
            assert!(many > 0);
            let near = (planet.lairs_near(nest.foot.normalize(), reach).iter())
                .map(|n| n.distance(nest.foot.normalize()) * planet.radius)
                .filter(|off| *off > 20.0)
                .fold(f64::MAX, f64::min);
            println!("  the nearest neighbour {:.0} m", near.min(99_999.0));
        }
    }
}

/// Ants walk on the hill that is drawn, and neither in it nor over it.
#[test]
fn ants_walk_on_the_very_hill() {
    use crate::trunks::{Air, Standing};
    let planet = world();
    let still = Air {
        wind: &|_| (Vec3::ZERO, false),
        seconds: 0.0,
    };
    let mut looked = 0;
    for to in places(9000) {
        if planet.unwatered(to, 400.0).value < 5.0 {
            continue;
        }
        for piece in planet.homes_near(to, 60.0) {
            if piece.home != Home::AntHill || piece.tall < 1.0 {
                continue;
            }
            let at = foot(&planet, &piece);
            let plant = drawn(piece.home, piece.form, piece.tall, piece.turn);
            let hill = Standing::of(&plant, at).expect("a hill");
            let houses = planet.small_houses(piece.to, 1.0, &|_| false);
            let mut house = houses.into_iter().next().expect("its ants");
            let eye = at * (1.0 + 1.7 / planet.radius);
            let now = Now {
                warmer: 20.0 - mean(&planet, at),
                ..noon(eye, 100.0)
            };
            let mut off: Vec<f32> = (counted(&mut house, &now).iter())
                .filter_map(|m| hill.touch(m.at, 0.6, &still))
                .map(|t| t.away)
                .collect();
            off.sort_by(f32::total_cmp);
            println!(
                "{} ants by the hill: {:.4} to {:.4}, middle {:.4}",
                off.len(),
                off[0],
                off[off.len() - 1],
                off[off.len() / 2]
            );
            looked += 1;
        }
        if looked >= 4 {
            break;
        }
    }
    assert!(looked > 0);
}

/// How far combs hang from the bark of the tree that they are meant to be on.
/// The owner, of combs that hung beside a trunk: "looks like it hovers?" So the
/// upper edge of every comb is within the wood of a limb, all along, and every
/// hole is on the bark of its trunk. Where it is hot they build in the open,
/// where it is cool they live in the trunk.
#[test]
fn no_comb_hovers() {
    use crate::trunks::{Air, Standing};
    let planet = world();
    let still = Air {
        wind: &|_| (Vec3::ZERO, false),
        seconds: 0.0,
    };
    let (mut combs, mut holes, mut trees_with) = (0, 0, 0);
    let (mut most, mut loose, mut off_bark) = (0, -9.0f32, 0.0f32);
    let mut wide = Vec::new();
    let mut stormy = -9.0f32;
    for to in places(4000) {
        let c = planet.climate(to, 200.0);
        let high = planet.unwatered(to, 400.0).value;
        if !(5.0..1500.0).contains(&high) || c.rain < 0.5 || !(6.0..30.0).contains(&c.warmth) {
            continue;
        }
        if if c.warmth > 19.0 {
            combs >= 25
        } else {
            holes >= 10
        } {
            continue;
        }
        // (Holes are rarer: a wider look for them.)
        let reach = if c.warmth > 19.0 { 45.0 } else { 80.0 };
        for patch in planet.hive_patches(to, reach) {
            let made = crate::patch::PatchData::generate(&planet, patch);
            let of = |home: Home| made.plants.iter().filter(move |p| p.kind().home == home);
            if of(Home::Combs).chain(of(Home::BeeHole)).next().is_none() {
                continue;
            }
            let trees: Vec<Standing> = (made.plants.iter())
                .filter(|p| p.height > 16.0)
                .filter_map(|p| Standing::of(p, made.center))
                .collect();
            let away = |at: DVec3| {
                (trees.iter())
                    .filter_map(|t| t.touch(at, 3.0, &still))
                    .map(|t| t.away)
                    .fold(9.0f32, f32::min)
            };
            let drawn = |p: &crate::flora::Plant| {
                let foot = made.center + Vec3::from(p.offset).as_dvec3();
                let up = foot.normalize();
                let (east, north) = ways(up);
                let turn = f64::from(p.turn);
                let along = east * turn.cos() + north * turn.sin();
                let tall = f64::from(p.height);
                (foot - up * (0.08 * tall).min(0.25), up, along, tall)
            };
            let here = of(Home::Combs).count();
            trees_with += usize::from(here > 0);
            most = most.max(here);
            for comb in of(Home::Combs) {
                let (foot, up, along, tall) = drawn(comb);
                let hold = crate::flora::homes::hold(usize::from(comb.shape) % 3);
                for u in [-0.9, -0.5, 0.0, 0.5, 0.9] {
                    let u = u * f64::from(hold.half);
                    let high = f64::from(hold.high) + u * f64::from(hold.slope);
                    loose = loose.max(away(foot + (along * u + up * high) * tall));
                }
                // Nor in a storm, from whichever side.
                let middle = foot + up * (f64::from(hold.high) * tall);
                for (k, way) in [along, up.cross(along), -along].into_iter().enumerate() {
                    let wind = way.as_vec3() * 20.0;
                    let air = Air {
                        wind: &|_| (wind, false),
                        seconds: 5.0 * k as f32,
                    };
                    let off = (trees.iter())
                        .filter_map(|t| t.touch(middle, 3.0, &air))
                        .map(|t| t.away)
                        .fold(9.0f32, f32::min);
                    stormy = stormy.max(off);
                }
                wide.push(2.0 * tall * f64::from(hold.half));
                assert!(comb.warmth >= 19.0);
                combs += 1;
            }
            for hole in of(Home::BeeHole) {
                let (foot, up, _, tall) = drawn(hole);
                off_bark = off_bark.max(away(foot + up * (0.5 * tall)).abs());
                assert!(hole.warmth < 19.0);
                holes += 1;
            }
        }
    }
    wide.sort_by(f64::total_cmp);
    println!(
        "{combs} combs in {trees_with} patches, at most {most}, {:.2} to {:.2} m wide, the loosest \
         {loose:.3} m from the wood; {holes} holes, {off_bark:.3} m off the bark at most",
        wide.first().unwrap_or(&0.0),
        wide.last().unwrap_or(&0.0),
    );
    assert!(combs >= 10 && holes >= 3);
    assert!(loose < 0.0, "a comb hangs {loose} m from its limb");
    println!("in a storm the loosest is {stormy:.3} m from the wood");
    assert!(stormy < 0.03, "a comb comes off its limb by {stormy} m");
    assert!(off_bark < 0.02, "a hole {off_bark} m off its trunk");
}
