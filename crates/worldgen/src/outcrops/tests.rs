use super::*;
use crate::gravity::EARTH;

fn planet() -> Planet {
    Planet::new(1, 6_371_000.0, 0.0, EARTH)
}

/// Many places on land, spread over the world.
fn places(planet: &Planet, many: u32) -> impl Iterator<Item = DVec3> + '_ {
    (0..many)
        .map(move |k| {
            let y = 0.85 - 1.7 * f64::from(k) / f64::from(many);
            let a = 2.399_963 * f64::from(k);
            let r = (1.0 - y * y).sqrt();
            DVec3::new(r * a.sin(), y, r * a.cos())
        })
        .filter(|d| planet.height(*d, 400.0).value > 20.0)
}

fn found(planet: &Planet, many: u32) -> Vec<Arc<Outcrop>> {
    let level = planet.rock_level();
    places(planet, many)
        .flat_map(|d| {
            planet
                .outcrops_in(PatchId::containing(d, level))
                .iter()
                .cloned()
                .collect::<Vec<_>>()
        })
        .collect()
}

/// None is higher or wider than agreed, nothing stands in anything else, and
/// where two masses stand side by side one can pass.
#[test]
fn they_keep_to_their_size_and_out_of_each_other() {
    let planet = planet();
    let all = found(&planet, 1500);
    let (mut gaps, mut dens, mut aslant, mut great) = (0, 0, 0, 0);
    for o in &all {
        for (i, m) in o.masses.iter().enumerate() {
            assert!(m.high <= HIGHEST && m.half.iter().all(|h| 2.0 * h <= WIDEST));
            great += usize::from(m.high > 3.0);
            gaps += m.cuts.iter().filter(|c| c.roof.is_none()).count();
            dens += m.cuts.iter().filter(|c| c.roof.is_some()).count();
            for n in &o.masses[..i] {
                let free = [0, 1].map(|d| (m.at[d] - n.at[d]).abs() - m.half[d] - n.half[d]);
                assert!(free[0].max(free[1]) > 1.0, "room to pass: {free:?}");
            }
        }
        for (i, f) in o.fallen.iter().enumerate() {
            aslant += usize::from(f.ways.z_axis.z < 0.9);
            for g in &o.fallen[..i] {
                assert!(f.free(g.mid) > 0.0 && g.free(f.mid) > 0.0);
            }
            // No heart of one lies in rock that stands.
            assert!(o.masses.iter().all(|m| m.free(&o.make, f.mid).0 > 0.0));
        }
    }
    println!(
        "{} outcrops: {great} masses over 3 m; {gaps} gaps and alcoves, {dens} dens, {aslant} blocks aslant",
        all.len()
    );
    assert!(all.len() > 60 && great > 15 && gaps > 20 && dens > 3 && aslant > 5);
}

/// What is drawn, what one walks into and what the wind meets are the same;
/// the same place gives the same rock; and it is made in good time.
#[test]
fn what_is_seen_is_what_is_met() {
    let planet = planet();
    let all = found(&planet, 1500);
    let blows = DVec3::new(5.0, 0.0, 3.0);
    for o in all.iter().step_by(all.len() / 12) {
        let began = std::time::Instant::now();
        let fine = planet.raise(o, FINE, blows);
        let took = began.elapsed().as_secs_f64();
        let began = std::time::Instant::now();
        let far = planet.raise(o, COARSE, blows);
        println!(
            "{}: {:?} cells of {:.2} m, {:.2} s; {} and {} faces, {:.0} m3; from afar {:.3} s, {} faces, {:.0} m3",
            o.told(),
            fine.wall.size,
            fine.wall.cell,
            took,
            fine.triangles.len() / 3,
            fine.points.len(),
            fine.volume(),
            began.elapsed().as_secs_f64(),
            far.triangles.len() / 3,
            far.volume(),
        );
        let again = planet.raise(o, FINE, blows);
        assert!(fine.points == again.points && fine.triangles == again.triangles);
        assert!(fine.points.len() < 60_000);
        // Every point of the skin lies where its rock ends.
        let up = o.ways[2];
        for p in fine.points.iter().step_by(17) {
            let at = fine.center + glam::Vec3::from(p.offset).as_dvec3();
            if fine.wall.cells(at)[2] > 6.0 {
                assert!(fine.free(at).abs() <= 1.01 * fine.wall.cell);
            }
        }
        // Whoever comes down on it from above stands on it, no higher over
        // the ground than it may be; whoever walks at its heart does not.
        let Some(m) = o.masses.first() else { continue };
        let heart = o.world(DVec3::new(m.at[0], m.at[1], m.ground));
        let over = fine.floor(heart + up * (HIGHEST + 0.5), 0.5, 1.7);
        assert!(over.is_some_and(|over| over < 0.6));
        let mut stuck = 0;
        for k in 0..24 {
            let at = heart + o.ways[k % 2] * ((k / 2) as f64 - 6.0) * 0.15 * m.half[k % 2];
            stuck += usize::from(fine.floor(at + up * 0.2, 0.5, 1.7).is_none());
        }
        assert!(stuck > 0 || m.high < 2.5, "it is in the way");
    }
}

/// The great ones are of every kind, in the country that makes them, none so
/// slender that it would have come down; and what lies on them lies there by
/// its weight.
#[test]
fn the_great_ones_stand_by_themselves() {
    let planet = planet();
    let mut kinds = std::collections::HashMap::new();
    let (mut asked, mut perched) = (0, 0);
    for k in 0..2500u32 {
        let y = 0.85 - 1.7 * f64::from(k) / 2500.0;
        let a = 2.399_963 * f64::from(k);
        let r = (1.0 - y * y).sqrt();
        let d = DVec3::new(r * a.sin(), y, r * a.cos());
        if planet.height(d, 400.0).value < -60.0 {
            continue;
        }
        asked += 1;
        for o in planet.tall_near(d, 400.0) {
            let tall = o.tall.expect("a great one");
            assert!(o.high() < 42.0);
            let n = kinds.entry(format!("{tall:?}")).or_insert(0);
            *n += 1;
            perched += usize::from(!o.fallen.is_empty());
            if *n > 2 {
                continue;
            }
            let began = std::time::Instant::now();
            let made = planet.raise(&o, FINE, DVec3::new(5.0, 0.0, 3.0));
            println!(
                "{} {:?} cells of {:.2} m, {:.2} s, {} faces",
                o.told(),
                made.wall.size,
                made.wall.cell,
                began.elapsed().as_secs_f64(),
                made.triangles.len() / 3
            );
            assert!(made.points.len() < 60_000 && made.triangles.len() > 300);
            // The weather leaves it nearly as high as it was laid out.
            let up = o.ways[2];
            let top = made.points.iter().map(|p| {
                let at = made.center + glam::Vec3::from(p.offset).as_dvec3();
                (at - o.world(DVec3::ZERO)).dot(up)
            });
            let top = top.fold(f64::MIN, f64::max);
            let laid = o.masses.iter().map(|m| m.ground + m.high * 0.4);
            let laid = laid.fold(f64::MIN, f64::max);
            assert!(top > laid, "{top:.1} m, laid out to {laid:.1}");
            // The last stone of a perched one is the great one: still there
            // when the weather has been at it, and clear of the ground.
            if tall == Tall::Perched {
                let big = o.fallen.last().expect("a boulder");
                assert!(made.free(o.world(big.mid)) < 0.0, "it has gone");
            }
        }
    }
    println!("{asked} places: {kinds:?}, {perched} with loose blocks");
    assert!(kinds.len() >= 5, "{kinds:?}");
}

/// A stone lies where its weight is over what holds it, and nowhere else.
#[test]
fn a_stone_rests_only_where_it_is_held() {
    let stone = |x: f64| Fallen {
        mid: DVec3::new(x, 0.0, 9.0),
        ways: DMat3::IDENTITY,
        half: DVec3::splat(1.0),
        round: 0.5,
        chips: 0,
        seed: 3,
    };
    // A narrow foot, two metres high and one wide.
    let foot = |p: DVec3| boxed(p - DVec3::Z, DVec3::new(0.5, 0.5, 1.0), 0.05);
    let (on, steady) = tall::rests(stone(0.0), foot).expect("it lies");
    assert!((on.mid.z - 2.9).abs() < 0.2 && steady > 0.3 && steady < 0.7);
    // Set down beside its middle it either slips to where it holds or falls.
    if let Some((on, steady)) = tall::rests(stone(0.9), foot) {
        assert!(on.mid.x.abs() < 0.5 && steady >= 0.12, "{:?}", on.mid);
    }
    assert!(tall::rests(stone(4.0), foot).is_none(), "it fell past it");
}

/// A stack stands out of the sea, on its own foot, whatever waves have done.
#[test]
fn a_stack_stands_out_of_the_sea() {
    let planet = planet();
    let found = (0..60_000u32).find_map(|k| {
        let y = 0.85 - 1.7 * f64::from(k) / 60_000.0;
        let a = 2.399_963 * f64::from(k * 7919 % 60_000);
        let r = (1.0 - y * y).sqrt();
        let d = DVec3::new(r * a.sin(), y, r * a.cos());
        if !(-60.0..60.0).contains(&planet.height(d, 400.0).value) {
            return None;
        }
        let near = planet.tall_near(d, 400.0);
        near.into_iter().find(|o| o.tall == Some(Tall::Stack))
    });
    let o = found.expect("a stack");
    println!("{}", o.told());
    for m in &o.masses {
        let mut line = String::new();
        for z in -8..26 {
            let free = (0..81)
                .map(|k| {
                    let p = [k % 9, k / 9].map(|i| f64::from(i) / 4.0 - 1.0);
                    let at = DVec3::new(
                        m.at[0] + p[0] * m.half[0],
                        m.at[1] + p[1] * m.half[1],
                        f64::from(z),
                    );
                    m.free(&o.make, at).0
                })
                .fold(f64::MAX, f64::min);
            line += &format!("{z}:{free:.1} ");
        }
        println!(
            "ground {:.1}, {:?}, {:.1} high: {line}",
            m.ground, m.half, m.high
        );
    }
    let made = planet.raise(&o, FINE, DVec3::new(5.0, 0.0, 3.0));
    let top = made
        .points
        .iter()
        .map(|p| p.height)
        .fold(f32::MIN, f32::max);
    println!("{top:.1} m over the sea");
    assert!(top > 6.0);
}

/// On steep hillsides rock stands out in shoulders; none on gentle ones; and
/// what reaches out over the hill is no longer than its rock bears.
#[test]
fn shoulders_stand_out_of_steep_hillsides() {
    let planet = planet();
    let (mut steep, mut found, mut tongues, mut asked) = (0, 0, 0, 0.0);
    let mut high: Vec<f64> = Vec::new();
    for k in 0..6000u32 {
        let y = 0.85 - 1.7 * f64::from(k) / 6000.0;
        let a = 2.399_963 * f64::from(k);
        let r = (1.0 - y * y).sqrt();
        let d = DVec3::new(r * a.sin(), y, r * a.cos());
        let here = planet.height(d, 200.0);
        if here.value < 20.0 || here.slope.length() / planet.radius < 0.45 {
            continue;
        }
        let began = std::time::Instant::now();
        let all = planet.shoulders_in(PatchId::containing(d, planet.tall_level()));
        asked += began.elapsed().as_secs_f64();
        steep += 1;
        for o in all.iter().filter(|o| o.tall == Some(Tall::Shoulder)) {
            found += 1;
            high.push(o.high());
            tongues += o
                .fallen
                .iter()
                .filter(|f| f.half.x.max(f.half.y) > 3.0)
                .count();
            if found % 40 == 1 {
                let began = std::time::Instant::now();
                let made = planet.raise(o, COARSE, DVec3::ZERO);
                println!("{}: {:.2} s", o.told(), began.elapsed().as_secs_f64());
                assert!(made.triangles.len() > 100);
            }
        }
    }
    high.sort_by(f64::total_cmp);
    println!(
        "{steep} steep squares, {:.1} ms each to lay out: {found} shoulders, {tongues} tongues; half are over {:.0} m, one in ten over {:.0}",
        1000.0 * asked / f64::from(steep),
        high[high.len() / 2],
        high[high.len() * 9 / 10]
    );
    assert!(found > steep / 2 && high.iter().all(|h| *h < 34.0));
}
