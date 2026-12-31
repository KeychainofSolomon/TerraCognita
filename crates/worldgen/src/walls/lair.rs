//! The lair of the great bird.
//!
//! The owner: "keep in mind the large roc too. it should have a dedicated cave
//! lair. there can be only one such thing every 3 km, like a 20% chance every
//! 3 km, if the mountains rise high enough anyway. a roc's lair has a large
//! bird nest befitting its size toward the back, and usually an opening in the
//! rock above it to the open sky. all of these are modular", and: "it can link
//! into cave networks but doesn't necessarily have to all of the time. give it
//! a 45% chance".
//!
//! A lair is a hole in a wall as any other is (`ledges.rs`), the greatest that
//! the wall can hold: cut, worn, drawn and walked in by the walls' own code.
//! What is its own is where it is, how large, and what lies in it.
//!
//! - **Where.** The squares that may hold a piece of cliff are taken three by
//!   three: a square of some 3.7 km. Of those, three in ten hold a lair (as
//!   many to the square kilometre as one in five of squares of 3 km), if a
//!   cliff in them is tall enough to hold it and its top stands high enough
//!   ([`HIGH`]): in the tallest-standing of them.
//! - **How large.** As wide, high and deep as the wall lets it be, each by its
//!   own lot; it turns aside a little or does not.
//! - **The sky.** In most, a shaft comes down from the ground above to where
//!   the nest lies; in some there is none.
//! - **The nest** lies under it, toward the back: a nest of sticks as birds of
//!   the rock build (`flora/homes.rs`), as wide as the place lets it be.
//! - **Caves.** In 45 of 100, if a cave has its mouth within reach, the lair
//!   is in the cliff nearest to it rather than in the tallest-standing, and
//!   [`Planet::lair_to_cave`] says from where to where a way would have to be
//!   dug. **It is not dug**: the insides of caves are another line's work.
//!
//! No bird lives in it yet.

use super::ledges::Hole;
use super::*;

/// Metres over the sea that the top of a cliff must stand for the great bird
/// to take it.
pub const HIGH: f64 = 1500.0;
/// Metres that a cliff must be tall to hold a lair.
const TALL: f64 = 50.0;
/// How many of a hundred squares that could hold a lair do.
const SOME: f64 = 0.30;
/// How many of a hundred lairs are by a cave, where there is one.
const BY_A_CAVE: f64 = 0.45;
/// Metres within which a cave's mouth is looked for.
const REACH: f64 = 1500.0;
/// How far in the nest lies, and the shaft comes down, in parts of its depth.
const BACK: f64 = 0.72;

/// A lair, and the wall that it is in.
#[derive(Clone, Debug)]
pub struct Lair {
    pub wall: PatchId,
    pub hole: Hole,
    /// The cave that it is by, if it is by one: its square.
    pub cave: Option<PatchId>,
}

impl Planet {
    /// The lair of the square of some 3.7 km that a piece of cliff lies in.
    pub fn lair_by(&self, id: PatchId) -> Arc<Option<Lair>> {
        let group = (id.face as u8, id.x / 3, id.y / 3);
        self.lairs
            .get_or(group, || self.find_lair(id.face, group.1, group.2))
    }

    /// The lair in a wall, if it holds one.
    pub fn lair_in(&self, wall: &Wall) -> Option<Hole> {
        if wall.cave.is_some() {
            return None;
        }
        (*self.lair_by(wall.id))
            .as_ref()
            .filter(|l| l.wall == wall.id)
            .map(|l| l.hole)
    }

    fn find_lair(&self, face: crate::cube::Face, x: u32, y: u32) -> Option<Lair> {
        let lot = |k: u64| {
            unit(derive(
                self.seed,
                Subsystem::Lairs,
                k ^ (face as u64) << 60 ^ u64::from(x) << 30 ^ u64::from(y),
            ))
        };
        if lot(0) >= SOME {
            return None;
        }
        let most = 1u32 << LEVEL;
        let walls: Vec<Arc<Wall>> = (0..9u32)
            .map(|k| (3 * x + k % 3, 3 * y + k / 3))
            .filter(|(x, y)| *x < most && *y < most)
            .filter_map(|(x, y)| {
                self.wall_in(PatchId {
                    face,
                    level: LEVEL,
                    x,
                    y,
                })
            })
            .filter(|w| !w.shore && w.cave.is_none() && w.high >= TALL && w.foot + w.high >= HIGH)
            .collect();
        // The cave that each is by.
        let by = |w: &Wall| {
            let to = crate::cube::unit(w.middle());
            (self.caves_near(to, REACH).iter())
                .map(|c| (c.id, c.origin.distance(w.middle())))
                .filter(|c| c.1 < REACH)
                .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        let top = |w: &Arc<Wall>| w.foot + w.high;
        let by_cave: Vec<Arc<Wall>> = if lot(1) < BY_A_CAVE {
            (walls.iter().filter(|w| by(w).is_some()).cloned()).collect()
        } else {
            Vec::new()
        };
        // The tallest-standing first; those by a cave before the others.
        let mut order: Vec<(Arc<Wall>, bool)> = (by_cave.iter().map(|w| (w.clone(), true)))
            .chain(walls.iter().map(|w| (w.clone(), false)))
            .collect();
        order.sort_by(|a, b| b.1.cmp(&a.1).then(top(&b.0).total_cmp(&top(&a.0))));
        order.into_iter().find_map(|(wall, caved)| {
            let hole = self.lair_fits(&wall, &lot)?;
            Some(Lair {
                wall: wall.id,
                hole,
                cave: if caved { by(&wall).map(|c| c.0) } else { None },
            })
        })
    }

    /// The lair that a wall can hold, if it can hold one: where its face is
    /// steep from the floor to over the roof, with rock above all of it.
    fn lair_fits(&self, wall: &Wall, lot: &dyn Fn(u64) -> f64) -> Option<Hole> {
        let cell = wall.cell;
        let long = (LONG as f64 - 2.0 * ledges::END) * cell;
        let deep = (RIM - 5.0) * cell * (0.78 + 0.22 * lot(2));
        let half = (4.5 + 3.0 * lot(3)).min(0.11 * long);
        let tall = (1.25 * half + 3.0 * lot(4)).min(0.36 * wall.high);
        let turns = if lot(5) < 0.5 {
            0.0
        } else {
            0.3 * deep * (lot(6) - 0.5)
        };
        let (ledge, _) = self.ledges(wall);
        let ground = |x: f64, y: f64| {
            self.height(crate::cube::unit(wall.at([x, y, 0.0])), cell)
                .value
        };
        // High in the wall, clear of its ledge.
        let places = (0..40u64).map(|k| {
            (
                0.3 + 0.4 * ((lot(7) + (k % 5) as f64 / 5.0) % 1.0),
                0.34 + 0.3 * ((lot(8) + (k / 5) as f64 / 8.0) % 1.0),
            )
        });
        let (along, up) = places.into_iter().find(|&(along, up)| {
            let clear = ledge.is_none_or(|l| {
                let runs = l.ends[0] + (l.ends[1] - l.ends[0]) * along;
                let off = (up - runs) * wall.high;
                off > l.head + 4.0 || off < -(tall + 4.0)
            });
            let floor = wall.foot + wall.high * up;
            clear
                && [-1.0, 0.0, 1.0].iter().all(|side| {
                    let x = along * LONG as f64 + side * half / cell;
                    let Some(face) = self.face_at(wall, x, floor) else {
                        return false;
                    };
                    // No shelf before it, a face over its mouth, rock over
                    // its length, and a floor under it.
                    self.face_at(wall, x, floor - 6.0)
                        .is_some_and(|below| below < face + 12.0 / cell)
                        && self
                            .face_at(wall, x, floor + tall + 3.0)
                            .is_some_and(|over| over > face - 0.3 * deep / cell)
                        && [0.45, 0.75, 1.0]
                            .iter()
                            .all(|t| ground(x, face - t * deep / cell) > floor + 1.3 * tall + 3.0)
                })
        })?;
        Some(Hole {
            along,
            up,
            half,
            tall,
            deep,
            turns,
            // Usually open to the sky.
            shaft: if lot(9) < 0.82 {
                (0.42 + 0.2 * lot(10)) * half
            } else {
                0.0
            },
        })
    }

    /// Where the nest lies in a wall's lair: from the planet's centre to the
    /// middle of its foot, and how many metres wide the place lets it be.
    pub fn lair_nest(&self, wall: &Wall) -> Option<(DVec3, f64)> {
        let hole = self.lair_in(wall)?;
        let height = wall.foot + wall.high * hole.up;
        let x = hole.along * LONG as f64;
        let face = self.face_at(wall, x, height).unwrap_or(RIM);
        let aside = hole.turns * BACK * BACK / wall.cell;
        let at = wall.at([x + aside, face - BACK * hole.deep / wall.cell, 0.0]);
        // (As wide as the hole is there, less room to go round it.)
        let wide = 2.0 * hole.half * (1.0 + 0.5 * BACK) * (1.0 - BACK * BACK * BACK);
        Some((crate::cube::unit(at) * (self.radius + height), 0.72 * wide))
    }

    /// From the back of a wall's lair to the mouth of the cave that it is by:
    /// where a way between them would begin and end. Nothing is dug.
    pub fn lair_to_cave(&self, wall: &Wall) -> Option<(DVec3, Arc<Cave>)> {
        let lair = (*self.lair_by(wall.id))
            .clone()
            .filter(|l| l.wall == wall.id)?;
        let cave = self.cave_in(lair.cave?)?;
        Some((self.lair_nest(wall)?.0, cave))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lairs are rare, high, in tall cliffs, no two near each other, no two
    /// alike; most are open to the sky; some are by a cave.
    #[test]
    fn the_great_bird_has_few_lairs_and_high() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let mut seen = std::collections::BTreeSet::new();
        let mut lairs: Vec<(Arc<Wall>, Lair)> = Vec::new();
        let (mut groups, mut high) = (0, 0);
        for k in 0..60_000u32 {
            let y = 0.95 - 1.9 * (f64::from(k) + 0.5) / 60_000.0;
            let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
            let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
            if planet.unwatered(to, 400.0).value < HIGH {
                continue;
            }
            let id = PatchId::containing(to, LEVEL);
            if !seen.insert((id.face as u8, id.x / 3, id.y / 3)) {
                continue;
            }
            high += 1;
            if groups >= 400 {
                continue;
            }
            groups += 1;
            if let Some(lair) = (*planet.lair_by(id)).clone() {
                let wall = planet.wall_in(lair.wall).expect("its wall");
                lairs.push((wall, lair));
            }
        }
        let open = lairs.iter().filter(|l| l.1.hole.shaft > 0.0).count();
        let by = lairs.iter().filter(|l| l.1.cave.is_some()).count();
        println!(
            "{high} squares of 3.7 km in high country; of {groups} looked at, {} hold a lair: {open} open to the sky, {by} by a cave",
            lairs.len()
        );
        assert!(lairs.len() >= 8 && lairs.len() * 100 < groups * 30);
        assert!(open * 10 >= lairs.len() * 6 && open < lairs.len());
        let mut sizes = Vec::new();
        for (wall, lair) in &lairs {
            let hole = lair.hole;
            assert!(wall.foot + wall.high >= HIGH && wall.high >= TALL && !wall.shore);
            assert!(hole.half >= 4.0 && hole.tall >= 5.0 && hole.deep >= 12.0);
            // It is among the wall's holes, and the others keep clear of it.
            let holes = planet.holes_in(wall);
            assert_eq!(holes[0], hole);
            // The nest lies within, on the floor, under the shaft.
            let (nest, wide) = planet.lair_nest(wall).expect("a nest");
            assert!((4.0..16.0).contains(&wide), "{wide}");
            let floor = wall.foot + wall.high * hole.up;
            assert!((nest.length() - planet.radius - floor).abs() < 0.01);
            let mouth = planet.place_of(wall, &hole);
            let off = nest.distance(mouth);
            assert!((0.5 * hole.deep..1.2 * hole.deep).contains(&off), "{off}");
            if lair.cave.is_some() {
                let (from, cave) = planet.lair_to_cave(wall).expect("its cave");
                assert!(from.distance(cave.origin) < 2.5 * REACH);
            }
            sizes.push((
                (hole.half * 20.0) as i64,
                (hole.tall * 20.0) as i64,
                (hole.deep * 20.0) as i64,
            ));
        }
        sizes.sort_unstable();
        sizes.dedup();
        assert_eq!(sizes.len(), lairs.len(), "two lairs alike");
        // The hole is cut: air stands where the nest lies, and rock under it.
        let (wall, lair) = &lairs[0];
        let hewn = planet.hew(wall, DVec3::ZERO);
        let (nest, _) = planet.lair_nest(wall).expect("a nest");
        let up = nest.normalize();
        // The nest lies there, in the patch that one who stands before it
        // is shown, and in the widest that carries plants.
        let level = crate::flora::cell_level(planet.radius);
        for level in [level - 4, level - 6] {
            let patch = crate::patch::PatchData::generate(
                &planet,
                PatchId::containing(nest.normalize(), level),
            );
            let nests = (patch.plants.iter())
                .filter(|p| p.kind().home == crate::flora::Home::StickNest && p.height > 1.5)
                .count();
            assert_eq!(nests, 1, "at level {level}");
        }
        // (A roof over it, unless the shaft comes down there; walls beside it.)
        let roof = nest + wall.ways[0] * (lair.hole.shaft + 2.0) + up * (lair.hole.tall + 6.0);
        assert!(
            hewn.free(roof).is_some_and(|f| f < 0.0),
            "no roof over the lair"
        );
        let beside = nest + wall.ways[0] * (1.6 * lair.hole.half + 4.0) + up * 2.0;
        assert!(
            hewn.free(beside).is_some_and(|f| f < 0.0),
            "no wall beside the nest"
        );
        assert!(
            hewn.free(nest + up * 1.8).is_some_and(|f| f > 0.0),
            "rock where the nest lies"
        );
        assert!(
            hewn.free(nest - up * 2.5).is_some_and(|f| f < 0.0),
            "no floor under the nest"
        );
    }
}
