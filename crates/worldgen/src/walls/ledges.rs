//! What makes a cliff more than a flat wall: a ledge that one can walk on,
//! under a roof, and hard beds that reach out over nothing.
//!
//! A thin soft bed between two hard ones goes first. It falls back, the bed
//! under it stays as a floor and the one over it as a roof. Beds lie nearly
//! level, so such a ledge leads along the wall. Seldom the soft place is an
//! old slip that runs slanting through the rock, and then there is a way from
//! the foot of the wall to its top. (`docs/research/steep-rock.md`)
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

/// The cells at the ends of a wall along which no ledge runs.
const END: f64 = 7.0;

/// What a place of the wall is made to be.
pub(super) enum Shaped {
    /// Filled so far, for good: it is firm rock.
    Firm(f64),
    Air,
}

pub(super) struct Ledges {
    ledge: Option<Ledge>,
    noses: Vec<Nose>,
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
                    if inside < ledge.deep * round.max(0.2) {
                        return Some(Shaped::Air);
                    }
                } else if (0.0..ledge.deep + 2.0).contains(&inside) {
                    return Some(Shaped::Firm(1.0));
                }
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
        let foot = wall.lowest(self.radius) + (8.0 - LOWEST) * wall.cell;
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

    pub(super) fn shaped(&self, wall: &Wall) -> Ledges {
        let (ledge, noses) = self.ledges(wall);
        Ledges {
            ledge,
            noses,
            foot: wall.lowest(self.radius) + (8.0 - LOWEST) * wall.cell,
            high: wall.high,
            cell: wall.cell,
            long: LONG as f64,
        }
    }

    /// Places along a wall's ledge, on its floor, from one end to the other.
    pub fn along_ledge(&self, wall: &Wall, many: usize) -> Vec<DVec3> {
        let shaped = self.shaped(wall);
        let Some(ledge) = shaped.ledge else {
            return Vec::new();
        };
        let up = wall.ways[2];
        (0..many)
            .filter_map(|k| {
                let x = END + (shaped.long - 2.0 * END) * (k as f64 + 0.5) / many as f64;
                let height = shaped.runs(&ledge, x);
                let y = (0..wall.size[1]).rev().find(|y| {
                    let at = wall.at([x, *y as f64 + 0.5, 0.0]);
                    self.height(crate::cube::unit(at), wall.cell).value > height
                })?;
                let at = wall.at([x, y as f64 + 1.0, 0.0]) - wall.ways[1] * (0.45 * ledge.deep);
                Some(crate::cube::unit(at) * (self.radius + height + 0.2) + up * 0.0)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ledge that climbs can be walked, once the weather has been at the
    /// wall, from its foot to its top; and no nose is longer than its rock
    /// bears.
    #[test]
    fn some_walls_can_be_climbed_by_their_ledge() {
        let planet = Planet::new(1, 6_371_000.0, 0.0, crate::gravity::EARTH);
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
