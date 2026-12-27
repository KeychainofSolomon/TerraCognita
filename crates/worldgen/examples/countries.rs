//! What lives where in a deep cave: how high its floods stand, and how much
//! of it is of each country. `-- X Y Z` is a direction to the cave.

use glam::DVec3;
use tc_worldgen::caves::Cave;
use tc_worldgen::{Planet, gravity};

fn main() {
    let v: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let planet = Planet::new(1, 6_371_000.0, 0.0, gravity::EARTH);
    // (With no place given: the first deep caves there are.)
    if v.len() < 3 {
        let caves = (0..200_000u32)
            .map(|k| {
                let y = 1.0 - 2.0 * (f64::from(k) * 0.754_877_666).fract();
                let (t, r) = (f64::from(k) * 3.580_412, (1.0 - y * y).sqrt());
                DVec3::new(r * t.cos(), y, r * t.sin())
            })
            .filter_map(|to| planet.cave_in(Planet::cave_square(to)).map(|c| (to, c)))
            .filter(|(_, c)| {
                if std::env::var("SKY").is_ok() {
                    c.halls.iter().any(|h| h.shape.open)
                } else {
                    c.deep
                }
            });
        for (to, cave) in caves.take(v.first().map_or(8, |n| *n as usize)) {
            println!("{:.6},{:.6},{:.6}", to.x, to.y, to.z);
            tell(&planet, &cave);
        }
        return;
    }
    let to = DVec3::new(v[0], v[1], v[2]).normalize();
    tell(
        &planet,
        &planet.cave_in(Planet::cave_square(to)).expect("a cave"),
    );
}

fn tell(planet: &Planet, cave: &Cave) {
    println!(
        "{}, mouth at {:.0} m, foot {:.0} m, water table {:.0} m",
        cave.name(),
        cave.base,
        cave.foot(),
        cave.table
    );
    println!("  over it: {:?}", cave.above);
    let mut all = std::collections::BTreeMap::new();
    for (k, hall) in cave.halls.iter().enumerate() {
        let stands = cave.stands(k);
        for (p, _) in &stands {
            let p = *p + DVec3::Z * 0.6;
            let place = cave.place(p, &cave.air(p));
            *all.entry(place.country().name()).or_insert(0usize) += 1;
        }
        if hall.shape.hewn {
            println!("  ruins in room {k}, {:.0} m down", -hall.at.z);
            if std::env::var("PLAN").is_ok() {
                plan(cave, hall);
            }
        }
    }
    println!("  where one can stand in its rooms: {all:?}");
    let mut ways = std::collections::BTreeMap::new();
    for k in cave.knots.iter().filter(|k| !k.shaft) {
        let p = k.at + DVec3::Z * 0.6;
        *ways
            .entry(cave.place(p, &cave.air(p)).country().name())
            .or_insert(0usize) += 1;
    }
    println!("  its passages: {ways:?}");
    for times in [1.0, 5.0, 10.0, 20.0, 40.0, 70.0] {
        println!(
            "  {times:>3} times the water: up {:.2} m",
            cave.floods(times, planet.pull())
        );
    }
}

/// A room from above, at breast height and at five metres: rock, what is a
/// cave (,) and what hands have cut (o).
fn plan(cave: &Cave, hall: &tc_worldgen::caves::Hall) {
    for high in [1.4, 5.0] {
        println!("  {high} m over its floor; one sign is a metre across, two down");
        for j in -16..=16 {
            let row: String = (-34..=34)
                .map(|i| {
                    let p = hall.at + DVec3::new(f64::from(i), f64::from(j) * 2.0, high);
                    let air = cave.air(p);
                    match () {
                        () if air.free <= 0.0 => '#',
                        () if air.hewn => 'o',
                        () => ',',
                    }
                })
                .collect();
            println!("  {row}");
        }
    }
}
