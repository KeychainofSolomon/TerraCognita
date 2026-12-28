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
        let fine = planet.raise(o, true, blows);
        let took = began.elapsed().as_secs_f64();
        let began = std::time::Instant::now();
        let far = planet.raise(o, false, blows);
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
        let again = planet.raise(o, true, blows);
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
