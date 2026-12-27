//! Promises about whole patches.

use glam::{DVec3, Vec3};
use std::collections::HashMap;
use tc_worldgen::{PATCH_CELLS, PatchData, PatchId, Planet};

/// One world for all tests: making one takes seconds.
static EARTH: std::sync::LazyLock<Planet> =
    std::sync::LazyLock::new(|| Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH));

fn checksum(p: &PatchData) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for point in &p.points {
        for v in point
            .offset
            .iter()
            .chain(&point.normal)
            .chain([&point.height, &point.parent_height])
        {
            for b in v.to_le_bytes() {
                h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    h
}

fn samples() -> Vec<PatchId> {
    PatchId::all(3)
        .step_by(29)
        .chain(PatchId::all(6).step_by(3001))
        .collect()
}

/// The same numbers on every computer. If this fails after a deliberate change
/// to generation, raise GENERATOR_VERSION and store the new number.
#[test]
fn world_matches_stored_checksum() {
    let total = samples()
        .into_iter()
        .map(|id| checksum(&PatchData::generate(&EARTH, id)))
        .fold(0u64, |a, b| a.rotate_left(7) ^ b);
    assert_eq!(tc_worldgen::GENERATOR_VERSION, 15);
    assert_eq!(total, 0xc274_9b55_35a5_46e0, "checksum is now {total:#x}");
}

/// Finer ground made right after the coarser under it takes that one's points
/// over. It must come out as if it had been made alone.
#[test]
fn ground_made_after_its_parent_is_the_same() {
    let land = (0..400)
        .map(|k| {
            let (y, a) = (0.8 - 0.004 * f64::from(k), 2.399_963 * f64::from(k));
            let r = (1.0 - y * y).sqrt();
            DVec3::new(r * a.sin(), y, r * a.cos())
        })
        .filter(|d| EARTH.height(*d, 400.0).value > 10.0)
        .take(4);
    for at in land {
        for level in [9, 14, 17] {
            let child = PatchId::containing(at, level);
            // (Its own points are those of the ground over it by now, if at
            // all: the parent's are not kept yet.)
            let alone = checksum(&PatchData::generate(&EARTH, child));
            PatchData::generate(&EARTH, PatchId::containing(at, level - 1));
            let after = checksum(&PatchData::generate(&EARTH, child));
            assert_eq!(alone, after, "{child:?}");
        }
    }
}

#[test]
fn order_and_threads_do_not_matter() {
    let ids = samples();
    let forward: Vec<u64> = ids
        .iter()
        .map(|id| checksum(&PatchData::generate(&EARTH, *id)))
        .collect();
    let mut threaded: Vec<(usize, u64)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..4)
            .map(|t| {
                let ids = &ids;
                s.spawn(move || {
                    let mine = (0..ids.len()).rev().filter(|i| i % 4 == t);
                    mine.map(|i| (i, checksum(&PatchData::generate(&EARTH, ids[i]))))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    threaded.sort();
    assert_eq!(
        forward,
        threaded.into_iter().map(|(_, c)| c).collect::<Vec<_>>()
    );
    let other = Planet::new(2, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    assert_ne!(
        forward[0],
        checksum(&PatchData::generate(&other, ids[0])),
        "seeds make a difference"
    );
}

/// Along every shared edge, both patches must have exactly the same ground.
#[test]
fn patches_meet_without_cracks() {
    let mut borders: HashMap<[i64; 3], (DVec3, f32, [f32; 3], u32)> = HashMap::new();
    let n = PATCH_CELLS;
    for id in PatchId::all(1) {
        let p = PatchData::generate(&EARTH, id);
        for j in 0..=n {
            for i in 0..=n {
                if i % n != 0 && j % n != 0 {
                    continue;
                }
                let d = id.direction(i, j, n);
                let point = p.points[(j * (n + 1) + i) as usize];
                let key = (d * 1e9).round().as_i64vec3().to_array();
                let entry = borders
                    .entry(key)
                    .or_insert((d, point.height, point.normal, 0));
                assert_eq!(
                    (entry.0, entry.1, entry.2),
                    (d, point.height, point.normal),
                    "{id:?} {i} {j}"
                );
                entry.3 += 1;
            }
        }
    }
    assert!(
        borders.values().all(|b| b.3 >= 2),
        "every border point belongs to at least two patches"
    );
}

#[test]
fn triangles_face_away_from_the_planet() {
    for id in PatchId::all(1) {
        let p = PatchData::generate(&EARTH, id);
        let triangles = p.triangles.clone().unwrap_or_else(PatchData::triangles);
        let surface = (PATCH_CELLS * PATCH_CELLS * 6) as usize;
        for t in triangles[..surface].chunks(3).step_by(97) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(p.points[usize::from(i)].offset));
            assert!((b - a).cross(c - a).dot(p.center.as_vec3()) > 0.0, "{id:?}");
        }
        // Curtains face away from the middle of the patch.
        for t in triangles[surface..].chunks(3) {
            let [a, b, c] = [t[0], t[1], t[2]].map(|i| Vec3::from(p.points[usize::from(i)].offset));
            assert!((b - a).cross(c - a).dot(a + b + c) > 0.0, "{id:?} {t:?}");
        }
    }
}

/// Where a cliff's rim crosses the mesh, squares are cut along it: a patch
/// has its own triangles there, that cover the same squares and face the same
/// way. And a finer patch that takes its parent's shape bends where the
/// parent is cut, not where a plain patch would be.
#[test]
fn squares_are_cut_along_rims() {
    let n = PATCH_CELLS;
    let plain = PatchData::triangles();
    // The steepest of many places on land.
    let steep = (0..60_000u32)
        .map(|i| {
            let y = 1.0 - 2.0 * (f64::from(i) + 0.5) / 60_000.0;
            let turn = f64::from(i) * 2.399_963_229_728_653;
            let ring = (1.0 - y * y).sqrt();
            DVec3::new(ring * libm::cos(turn), y, ring * libm::sin(turn))
        })
        .filter(|d| EARTH.height(*d, 30.0).value > 50.0)
        .max_by(|a, b| EARTH.shape(*a).lean.total_cmp(&EARTH.shape(*b).lean))
        .unwrap();
    let coarse = PatchData::generate(&EARTH, PatchId::containing(steep, 16));
    let own = coarse.triangles.as_ref().expect("a cliff has its own cuts");
    assert_eq!(own.len(), plain.len());
    let surface = (n * n * 6) as usize;
    assert_eq!(own[surface..], plain[surface..]);
    let at = |i: u16| Vec3::from(coarse.points[usize::from(i)].offset);
    let mut cut = 0;
    for (a, b) in own[..surface].chunks(6).zip(plain[..surface].chunks(6)) {
        cut += i32::from(a != b);
        let corners = |t: &[u16]| t.iter().copied().collect::<std::collections::BTreeSet<_>>();
        assert_eq!(corners(a), corners(b));
        for t in a.chunks(3) {
            let [a, b, c] = [at(t[0]), at(t[1]), at(t[2])];
            assert!((b - a).cross(c - a).dot(coarse.center.as_vec3()) > 0.0);
        }
    }
    assert!(cut > 20, "{cut}");
    let fine = PatchData::generate(&EARTH, coarse.id.children()[0]);
    for j in (1..n).step_by(2) {
        for i in (1..n).step_by(2) {
            let square = ((j / 2 * n + i / 2) * 6) as usize;
            // The two corners that both triangles share are the cut's ends.
            let (one, two) = (&own[square..square + 3], &own[square + 3..square + 6]);
            let ends: Vec<_> = one.iter().filter(|c| two.contains(c)).collect();
            let half = (at(*ends[0]) + at(*ends[1])) * 0.5;
            let p = fine.points[(j * (n + 1) + i) as usize];
            let morphed = fine.center - coarse.center
                + (Vec3::from(p.offset) + Vec3::from(p.parent_offset)).as_dvec3();
            assert!(morphed.distance(half.as_dvec3()) < 0.01, "{i} {j}");
        }
    }
}

/// A patch that has fully taken its parent's shape must lie exactly on it.
#[test]
fn patches_can_take_their_parents_shape() {
    let n = PATCH_CELLS;
    for parent in PatchId::all(9).step_by(171_717) {
        let coarse = PatchData::generate(&EARTH, parent);
        for (k, child) in parent.children().into_iter().enumerate() {
            let fine = PatchData::generate(&EARTH, child);
            let (di, dj) = ((k as u32 % 2) * n / 2, (k as u32 / 2) * n / 2);
            for j in (0..=n).step_by(2) {
                for i in (0..=n).step_by(2) {
                    let p = fine.points[(j * (n + 1) + i) as usize];
                    let q = coarse.points[((dj + j / 2) * (n + 1) + di + i / 2) as usize];
                    let at = |c: DVec3, o: [f32; 3]| c + Vec3::from(o).as_dvec3();
                    let morphed =
                        at(fine.center, p.offset) + Vec3::from(p.parent_offset).as_dvec3();
                    let gap = (morphed - at(coarse.center, q.offset)).length();
                    assert!(gap < 0.01, "{child:?} {i} {j}: {gap} m");
                    let turn = Vec3::from(p.parent_normal).distance(Vec3::from(q.normal));
                    assert!(turn < 1e-5, "{child:?} {i} {j}: {turn}");
                }
            }
        }
    }
}
