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
    assert_eq!(tc_worldgen::GENERATOR_VERSION, 10);
    assert_eq!(total, 0xf0a2_259f_aae0_1dbf, "checksum is now {total:#x}");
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
    let triangles = PatchData::triangles();
    for id in PatchId::all(1) {
        let p = PatchData::generate(&EARTH, id);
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
