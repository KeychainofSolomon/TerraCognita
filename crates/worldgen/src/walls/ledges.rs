//! What makes a cliff more than a flat wall: a ledge that one can walk on,
//! under a roof, and hard beds that reach out over nothing.
//!
//! A thin soft bed between two hard ones goes first. It falls back, the bed
//! under it stays as a floor and the one over it as a roof. Beds lie nearly
//! level, so such a ledge leads along the wall. Seldom the soft place is an
//! old slip that runs slanting through the rock, and then there is a way from
//! the foot of the wall to its top. (`docs/research/steep-rock.md`)
//!
//! And there are holes in the wall, at any height. Water that has sunk into the
//! rock comes out again where a crack meets a tight bed, and eats its way out
//! wide: most in lime, seldom in hard old rock. No way need lead there: one
//! that no ledge happens to pass is never reached but by wings or rope.
//!
//! None of it is safe from what works on a cliff: it is laid into the block
//! before the weather is let at it (`Planet::hew`), and what cannot bear
//! itself falls there as everywhere.

use super::*;

/// A soft place that has fallen back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ledge {
    /// How high it runs at the two ends of the wall, in parts of its height.
    pub ends: [f64; 2],
    /// Metres that it goes in, and up to its roof.
    pub deep: f64,
    pub head: f64,
}

impl Ledge {
    /// Whether it leads from the foot of the wall to its top.
    pub fn climbs(&self) -> bool {
        (self.ends[0] - self.ends[1]).abs() > 0.9
    }
}

/// A hard bed that reaches out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nose {
    /// Where along the wall, and how high, in parts.
    pub along: f64,
    pub up: f64,
    /// Metres: half its width, how thick, and how far out.
    pub half: f64,
    pub thick: f64,
    pub juts: f64,
}

/// A hole in the face of a wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    /// Where along the wall, and how high its floor lies, in parts.
    pub along: f64,
    pub up: f64,
    /// Metres: half its width at the mouth, how high, how deep.
    pub half: f64,
    pub tall: f64,
    pub deep: f64,
    /// How far it turns aside on its way in, in metres.
    pub turns: f64,
    /// Half as wide as the shaft is that comes down into its far end from the
    /// ground above, or nought.
    pub shaft: f64,
}

/// The cells at the ends of a wall along which no ledge runs.
pub(super) const END: f64 = 7.0;

/// What a place of the wall is made to be.
pub(super) enum Shaped {
    /// Filled so far, for good: it is firm rock.
    Firm(f64),
    Air,
}

pub(super) struct Ledges {
    ledge: Option<Ledge>,
    noses: Vec<Nose>,
    holes: Vec<Hole>,
    /// Metres above the sea of the wall's foot.
    foot: f64,
    high: f64,
    cell: f64,
    long: f64,
}

impl Ledges {
    /// Metres above the sea at which the ledge runs, at a cell along the wall.
    fn runs(&self, ledge: &Ledge, x: f64) -> f64 {
        let t = ((x - END) / (self.long - 2.0 * END)).clamp(0.0, 1.0);
        self.foot + self.high * (ledge.ends[0] + (ledge.ends[1] - ledge.ends[0]) * t)
    }

    /// What they make of a cell so many along the wall, at a height over the
    /// sea. `within`: how many metres it lies behind the face of the wall at
    /// that height, asked only where it matters.
    pub(super) fn at(&self, x: f64, height: f64, within: impl Fn(f64) -> f64) -> Option<Shaped> {
        if x < END || x > self.long - END {
            return None;
        }
        if let Some(ledge) = &self.ledge {
            let up = height - self.runs(ledge, x);
            if (-2.0 * self.cell..ledge.head + 3.0).contains(&up) {
                let inside = within(height - up);
                if up < 0.5 * self.cell {
                    if (-0.8..ledge.deep + 2.0).contains(&inside) {
                        return Some(Shaped::Firm(0.5 - up / self.cell));
                    }
                } else if up < ledge.head {
                    // (Its back is round: the roof comes down to it.)
                    let round = 1.0 - (up / ledge.head).powi(3);
                    // (Not on through a hill that stands across from it.)
                    if inside > -8.0 * self.cell && inside < ledge.deep * round.max(0.2) {
                        return Some(Shaped::Air);
                    }
                } else if (0.0..ledge.deep + 2.0).contains(&inside) {
                    return Some(Shaped::Firm(1.0));
                }
            }
        }
        for hole in &self.holes {
            if hole.shaft > 0.0 {
                // Straight down from the top, where two cracks cross.
                let up = height - (self.foot + self.high * hole.up);
                let aside = (x - hole.along * self.long) * self.cell - 0.5 * hole.turns;
                if up > 0.3 * hole.tall && aside.abs() < hole.shaft {
                    let back = within(height - up) - 0.72 * hole.deep;
                    if aside.hypot(back) < hole.shaft {
                        return Some(Shaped::Air);
                    }
                }
            }
            let up = height - (self.foot + self.high * hole.up);
            let aside = (x - hole.along * self.long) * self.cell;
            let reach = hole.half + hole.turns.abs() + self.cell;
            if up < -self.cell || up > hole.tall + 2.5 || aside.abs() > reach {
                continue;
            }
            // (Asked at its own floor's height: it goes straight in.)
            let inside = within(height - up);
            let way = inside / hole.deep;
            if !(-0.6..1.15).contains(&way) {
                continue;
            }
            let t = way.clamp(0.0, 1.0);
            // Wide and high behind its mouth, then ever lower to its end.
            let wide = hole.half * (1.0 + 0.5 * t) * (1.0 - t * t * t);
            let tall = hole.tall * (1.0 + 0.3 * t) * (1.0 - t * t).max(0.0);
            let off = aside - hole.turns * t * t;
            // An arch over a floor that is nearly flat.
            let side = off.abs() / wide.max(0.1);
            let arch = tall * (1.0 - side * side).max(0.0).sqrt();
            if side < 1.0 && up > 0.0 && up < arch {
                return Some(Shaped::Air);
            }
        }
        for nose in &self.noses {
            let up = height - (self.foot + self.high * nose.up);
            let aside = ((x - nose.along * self.long) * self.cell).abs();
            if up.abs() > 0.5 * nose.thick + self.cell || aside > nose.half + self.cell {
                continue;
            }
            let inside = within(height - up);
            // It is narrower and thinner towards its end.
            let out = (-inside / nose.juts).clamp(0.0, 1.0);
            let side = nose.half * (1.0 - 0.45 * out) - aside;
            let thin = 0.5 * nose.thick * (1.0 - 0.35 * out);
            let end = nose.juts + inside;
            let fills = side.min(thin - up.abs()).min(end) / self.cell + 0.5;
            if fills > 0.0 && inside < nose.juts + 2.0 {
                return Some(Shaped::Firm(fills));
            }
        }
        None
    }
}

impl Planet {
    /// The ledge and the noses of a wall, before the weather is at them.
    pub fn ledges(&self, wall: &Wall) -> (Option<Ledge>, Vec<Nose>) {
        let lot = |k: u64| {
            unit(derive(
                self.seed,
                Subsystem::Rock,
                0x1ed9_e000 ^ k ^ (u64::from(wall.id.x) << 32) ^ u64::from(wall.id.y),
            ))
        };
        let to = crate::cube::unit(wall.middle());
        let foot = wall.foot;
        let stone = self.beds(to, 2.0).at(foot + 0.5 * wall.high);
        if stone.kind == Kind::Mudstone {
            return (None, Vec::new());
        }
        let layered = matches!(stone.kind, Kind::Limestone | Kind::Sandstone);
        let deep = (1.9 + 2.2 * lot(2)).max(2.2 * wall.cell);
        let head = (2.6 + 1.6 * lot(3)).max(2.6 * wall.cell);
        // How steep a way up would be: nobody walks up a stair of 40 degrees.
        let long = (LONG as f64 - 2.0 * END) * wall.cell;
        let ends = if wall.rib.is_none() && lot(1) < 0.16 && wall.high < 0.62 * long {
            Some(if lot(4) < 0.5 { [0.0, 1.0] } else { [1.0, 0.0] })
        } else if lot(1) < if layered { 0.55 } else { 0.28 } {
            let up = 0.22 + 0.5 * lot(5);
            let leans = 0.16 * (lot(6) - 0.5);
            Some([up - leans, up + leans])
        } else {
            None
        };
        let ledge = ends.map(|ends| Ledge { ends, deep, head });
        let many = (4.2 * lot(10) * stone.hard) as u64;
        let noses = (0..many)
            .filter_map(|k| {
                let lot = |i: u64| lot(20 + 10 * k + i);
                let thick = (2.0 + 6.0 * lot(0) * lot(0)).min(0.3 * wall.high);
                let most = crate::steady::reaches(thick, stone.hard, self.pull());
                let juts = most * (0.35 + 0.65 * lot(1));
                let up = 0.35 + 0.6 * lot(2);
                // (None grows over the way up: whoever climbs would find it shut.)
                let shut = ledge.is_some_and(|l| {
                    l.climbs() || (l.ends[0] - up).abs() * wall.high < head + thick
                });
                (juts > 1.5 * wall.cell && !shut).then_some(Nose {
                    along: 0.16 + 0.68 * lot(3),
                    up,
                    half: 1.5 * wall.cell + 7.0 * lot(4) * lot(4),
                    thick,
                    juts,
                })
            })
            .collect();
        (ledge, noses)
    }

    /// The holes in a wall's face, before the weather is at them.
    pub fn holes_in(&self, wall: &Wall) -> Vec<Hole> {
        let lot = |k: u64| {
            unit(derive(
                self.seed,
                Subsystem::Rock,
                0x401e_0000 ^ k ^ (u64::from(wall.id.x) << 32) ^ u64::from(wall.id.y),
            ))
        };
        let to = crate::cube::unit(wall.middle());
        let foot = wall.foot;
        let beds = self.beds(to, 2.0);
        let rain = f64::from(self.climate(to, (foot + 0.5 * wall.high) as f32).rain);
        let (ledge, _) = self.ledges(wall);
        // The great bird's, if it has one here; and the others keep clear of it.
        let lair = self.lair_in(wall);
        let apart = |hole: &Hole| {
            lair.is_none_or(|l| {
                let x = (hole.along - l.along) * LONG as f64 * wall.cell;
                let z = (hole.up - l.up) * wall.high;
                x.abs() > hole.half + 1.6 * l.half + 4.0
                    || z > l.tall + 4.0
                    || z < -(hole.tall + 4.0)
            })
        };
        let others = (0..7u64)
            .filter_map(|k| {
                let lot = |i: u64| lot(20 * k + i);
                let up = 0.06 + 0.78 * lot(1);
                let stone = beds.at(foot + up * wall.high);
                let common = match stone.kind {
                    Kind::Limestone => 0.42,
                    Kind::Sandstone => 0.22,
                    Kind::Basalt => 0.14,
                    Kind::Granite => 0.08,
                    Kind::Mudstone => 0.0,
                };
                if lot(0) >= common * (0.5 + crate::erosion::seeps(rain)) {
                    return None;
                }
                // How far the water has got, and it is seldom far.
                let far = crate::erosion::eaten_by_seeping(rain, stone.hard, 1.0);
                let deep = (2.5 + 16.0 * lot(2) * lot(2) * far).min((RIM - 5.0) * wall.cell);
                let half = (1.3 * wall.cell).max(0.8 + 0.22 * deep * (0.6 + 0.8 * lot(3)));
                let tall = (1.7 * wall.cell).max(half * (0.8 + 0.9 * lot(4)));
                // (Never where it would cut the floor or the roof of a ledge.)
                let along = 0.14 + 0.72 * lot(5);
                let clear = ledge.is_none_or(|l| {
                    let runs = l.ends[0] + (l.ends[1] - l.ends[0]) * along;
                    let off = (up - runs) * wall.high;
                    off > l.head + 3.0 || off < -(tall + 3.0) || off.abs() < 0.6
                });
                (clear && tall < 0.4 * wall.high).then_some(Hole {
                    along,
                    up,
                    half,
                    tall,
                    deep,
                    turns: 0.5 * deep * (lot(6) - 0.5),
                    // (Rain falls on the ground above, and sinks as well.)
                    shaft: if deep > 6.0 && lot(7) < 0.4 && ledge.is_none_or(|l| !l.climbs()) {
                        1.3 * wall.cell + 0.8 * lot(8)
                    } else {
                        0.0
                    },
                })
            })
            .filter(apart);
        lair.into_iter().chain(others).collect()
    }

    /// Swarms of small hollows, side by side as in a sponge: in stone of
    /// grains that lets water through, sandstone most and old granite; in lime
    /// only by the sea, where the waves help: there they are wide and low, larger
    /// the nearer to the water, and break through into each other, so that
    /// chambers have windows. Not in mud. Salt does it. Damp comes to the face from within, or as
    /// spray from the sea; the wind dries it, the salt stays and grows and
    /// pushes the grains apart, and in the shade of a hollow it goes on faster
    /// than outside. So they are many where it is dry or by the sea, and most
    /// on the side that the wind blows at (`docs/research/walls-read.md`).
    pub fn swarms(&self, wall: &Wall, wind: DVec3) -> Vec<Hole> {
        let lot = |k: u64| {
            unit(derive(
                self.seed,
                Subsystem::Rock,
                0x5afa_0000 ^ k ^ (u64::from(wall.id.x) << 32) ^ u64::from(wall.id.y),
            ))
        };
        let to = crate::cube::unit(wall.middle());
        let foot = wall.foot;
        let beds = self.beds(to, 2.0);
        let rain = f64::from(self.climate(to, (foot + 0.5 * wall.high) as f32).rain);
        let meets = (-wind.dot(wall.ways[1]) / 8.0).clamp(-0.6, 1.0);
        let salt = (1.0 - rain / 0.45)
            .clamp(0.0, 1.0)
            .max(if wall.shore { 0.9 } else { 0.0 });
        let works = salt * (0.65 + 0.55 * meets);
        let mut out = Vec::new();
        for k in 0..3u64 {
            let lot = |i: u64| lot(1000 * k + i);
            let up = if wall.shore {
                0.10 + 0.5 * lot(1) * lot(1)
            } else {
                0.10 + 0.7 * lot(1)
            };
            let porous = match beds.at(foot + up * wall.high).kind {
                Kind::Sandstone => 1.0,
                Kind::Granite => 0.45,
                // (Lime of broken shells by a shore: soft, and full of holes.)
                Kind::Limestone if wall.shore => 1.0,
                _ => 0.0,
            };
            if lot(0) >= 0.9 * porous * works {
                continue;
            }
            // Longer along the bed than high.
            let along = 0.2 + 0.6 * lot(2);
            let wide = (0.05 + 0.13 * lot(3)) * (0.5 + works);
            let high = wide * LONG as f64 * wall.cell / wall.high * (0.25 + 0.35 * lot(4));
            let many = (6.0 + 26.0 * lot(5) * works) as u64;
            for i in 0..many {
                let lot = |j: u64| lot(20 + 10 * i + j);
                // Thick in the middle of the swarm, thin at its rim.
                let mid = |a: f64, b: f64| a + b - 1.0;
                let by_sea = if wall.shore { 1.9 - 1.2 * up } else { 1.0 };
                let half = (0.9 + 1.1 * lot(4) * lot(4)) * wall.cell * by_sea;
                let deep = half * (1.2 + 1.6 * lot(5));
                let hole = Hole {
                    along: (along + wide * mid(lot(0), lot(1))).clamp(0.1, 0.9),
                    up: (up + high * mid(lot(2), lot(3))).clamp(0.03, 0.92),
                    half,
                    tall: if wall.shore { 1.33 } else { 1.7 } * half,
                    deep,
                    turns: 0.0,
                    shaft: 0.0,
                };
                // (A thin wall stays between two.)
                let clear = out.iter().all(|o: &Hole| {
                    let x = (o.along - hole.along) * LONG as f64 * wall.cell;
                    let z = (o.up - hole.up) * wall.high;
                    x.hypot(z) > o.half + hole.half + 0.8 * wall.cell
                });
                // (By the sea some are through already.)
                if clear || wall.shore && lot(6) < 0.4 {
                    out.push(hole);
                }
            }
        }
        let (ledge, _) = self.ledges(wall);
        if let Some(l) = self.lair_in(wall) {
            out.retain(|h| {
                let x = (h.along - l.along) * LONG as f64 * wall.cell;
                let z = (h.up - l.up) * wall.high;
                x.abs() > h.half + 1.6 * l.half + 3.0 || z > l.tall + 3.0 || z < -(h.tall + 3.0)
            });
        }
        out.retain(|h| {
            ledge.is_none_or(|l| {
                let runs = l.ends[0] + (l.ends[1] - l.ends[0]) * h.along;
                let off = (h.up - runs) * wall.high;
                off > l.head + 3.0 || off < -(h.tall + 2.0)
            })
        });
        out
    }

    pub(super) fn shaped(&self, wall: &Wall, wind: DVec3) -> Ledges {
        let (ledge, noses) = self.ledges(wall);
        let mut holes = self.holes_in(wall);
        holes.extend(self.swarms(wall, wind));
        Ledges {
            ledge,
            noses,
            holes,
            foot: wall.foot,
            high: wall.high,
            cell: wall.cell,
            long: LONG as f64,
        }
    }

    /// How many cells out a wall's face stands at a height over the sea, before
    /// the weather is at it. (Looked for from within: a hill that stands across
    /// from it has a face of its own.)
    pub(super) fn face_at(&self, wall: &Wall, x: f64, height: f64) -> Option<f64> {
        let open = (0..wall.size[1]).find(|y| {
            let at = wall.at([x, *y as f64 + 0.5, 0.0]);
            self.height(crate::cube::unit(at), wall.cell).value <= height
        })?;
        (open > 0).then_some(open as f64)
    }

    /// The middle of a hole's mouth.
    pub fn place_of(&self, wall: &Wall, hole: &Hole) -> DVec3 {
        let shaped = self.shaped(wall, DVec3::ZERO);
        let height = shaped.foot + shaped.high * hole.up;
        let x = hole.along * shaped.long;
        let at = wall.at([x, self.face_at(wall, x, height).unwrap_or(RIM), 0.0]);
        crate::cube::unit(at) * (self.radius + height)
    }

    /// Places along a wall's ledge, on its floor, from one end to the other.
    pub fn along_ledge(&self, wall: &Wall, many: usize) -> Vec<DVec3> {
        let shaped = self.shaped(wall, DVec3::ZERO);
        let Some(ledge) = shaped.ledge else {
            return Vec::new();
        };
        let up = wall.ways[2];
        (0..many)
            .filter_map(|k| {
                let x = END + (shaped.long - 2.0 * END) * (k as f64 + 0.5) / many as f64;
                let height = shaped.runs(&ledge, x);
                let y = self.face_at(wall, x, height)?;
                let at = wall.at([x, y, 0.0]) - wall.ways[1] * (0.45 * ledge.deep);
                Some(crate::cube::unit(at) * (self.radius + height + 0.2) + up * 0.0)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walls_of(planet: &Planet) -> Vec<Arc<Wall>> {
        let mut walls = Vec::new();
        for k in 0..40_000u32 {
            let y = 0.9 - 1.8 * f64::from(k) / 40_000.0;
            let a = 2.399_963 * f64::from(k);
            let r = (1.0 - y * y).sqrt();
            let to = DVec3::new(r * a.sin(), y, r * a.cos());
            let here = planet.height(to, 200.0);
            if here.value < 5.0 || here.slope.length() / planet.radius < 0.25 {
                continue;
            }
            walls.extend(planet.wall_in(PatchId::containing(to, LEVEL)));
        }
        walls
    }

    /// Some walls have holes, most of them in lime; they go in, and the
    /// weather leaves them open; and few can be walked to.
    #[test]
    fn some_walls_have_holes_out_of_reach() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let walls = walls_of(&planet);
        let with: Vec<_> = (walls.iter())
            .map(|w| (w, planet.holes_in(w)))
            .filter(|(_, h)| !h.is_empty())
            .collect();
        let all: Vec<Hole> = with.iter().flat_map(|w| w.1.clone()).collect();
        let deepest = all.iter().map(|h| h.deep).fold(0.0, f64::max);
        let high = all.iter().filter(|h| h.up > 0.2).count();
        println!(
            "{} of {} walls have {} holes, the deepest {deepest:.0} m, {high} of them out of reach",
            with.len(),
            walls.len(),
            all.len()
        );
        // Swarms: more where the wind blows at the wall than on its lee.
        let swarm = |side: f64| -> usize {
            (walls.iter())
                .map(|w| planet.swarms(w, w.ways[1] * side).len())
                .sum()
        };
        let (at, lee) = (swarm(-8.0), swarm(8.0));
        let shafts = all.iter().filter(|h| h.shaft > 0.0).count();
        println!(
            "{at} hollows in swarms with the wind against them, {lee} in its lee; {shafts} shafts"
        );
        assert!(at > 2 * lee && lee > 0 && shafts > 0);
        let (mut open, mut asked) = (0, 0);
        for (wall, holes) in with.iter().take(10) {
            let hewn = planet.hew(wall, DVec3::new(4.0, 2.0, 0.0));
            let shaped = planet.shaped(wall, DVec3::ZERO);
            for hole in holes {
                let height = shaped.foot + shaped.high * hole.up + 0.5 * hole.tall;
                let x = hole.along * shaped.long;
                let Some(y) = planet.face_at(wall, x, height) else {
                    continue;
                };
                let at = wall.at([x, y, 0.0]) - wall.ways[1] * (0.3 * hole.deep);
                let at = crate::cube::unit(at) * (planet.radius + height);
                asked += 1;
                open += usize::from(hewn.free(at).is_some_and(|f| f > 0.0));
            }
        }
        println!("{open} of {asked} are open inside");
        assert!(with.len() * 10 > walls.len() && high > 0 && deepest > 8.0);
        assert!(open * 10 > asked * 6);
    }

    /// A ledge that climbs can be walked, once the weather has been at the
    /// wall, from its foot to its top; and no nose is longer than its rock
    /// bears.
    #[test]
    fn some_walls_can_be_climbed_by_their_ledge() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
        let walls = walls_of(&planet);
        let told: Vec<_> = walls.iter().map(|w| planet.ledges(w)).collect();
        let level = told.iter().filter(|t| t.0.is_some_and(|l| !l.climbs()));
        let climbs: Vec<_> = (walls.iter().zip(&told))
            .filter(|(_, t)| t.0.is_some_and(|l| l.climbs()))
            .map(|(w, _)| w)
            .collect();
        let noses: Vec<f64> = told.iter().flat_map(|t| &t.1).map(|n| n.juts).collect();
        println!(
            "{} walls: {} with a level ledge, {} with a way up, {} noses, the longest {:.1} m",
            walls.len(),
            level.count(),
            climbs.len(),
            noses.len(),
            noses.iter().copied().fold(0.0, f64::max)
        );
        let (mut open, mut all) = (0, 0);
        for wall in climbs.iter().take(4) {
            let hewn = planet.hew(wall, DVec3::new(4.0, 2.0, 0.0));
            let way = planet.along_ledge(wall, 60);
            let stands: Vec<Option<f64>> = way
                .iter()
                .map(|p| {
                    let up = p.normalize();
                    hewn.floor(*p - up * 0.8, 1.8, 1.8).map(|f| f - 0.8)
                })
                .collect();
            let good = stands.iter().flatten().filter(|d| d.abs() < 1.6).count();
            println!(
                "{:.0} m high, cells of {:.1}: {good} of {} places of its way are open",
                wall.high,
                wall.cell,
                way.len()
            );
            open += good;
            all += way.len();
        }
        assert!(!climbs.is_empty() && climbs.len() * 4 < walls.len());
        assert!(open * 10 > all * 8, "{open} of {all}");
    }
}
