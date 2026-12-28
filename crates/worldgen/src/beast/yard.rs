//! The ground the designed beasts go about on, as far as they need to know
//! it: crags and the ledges on them, where the sun and the wind come from,
//! what stands in between, and how hard everything is pulled down.

use super::{lot, smooth};
use crate::gravity::Pull;
use glam::{Vec2, Vec3};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

/// Something to hold on to: the upper edge of a course of stone that stands
/// out from the side of a crag.
#[derive(Clone, Copy, Debug)]
pub struct Ledge {
    pub side: usize,
    pub high: f32,
    /// Along the side, from the middle of it; and how far to both ends.
    pub mid: f32,
    pub half: f32,
    /// How far it stands out.
    pub deep: f32,
}

/// A crag: an upright block with so many flat sides. Some of them are sheer,
/// and some are broken into ledges.
#[derive(Clone, Debug)]
pub struct Crag {
    pub at: Vec2,
    /// From its middle to each of its sides.
    pub half: f32,
    pub high: f32,
    pub ledges: Vec<Ledge>,
}

/// A place a claw can hook on: where, and how far the stone stands out.
#[derive(Clone, Copy, Debug)]
pub struct Hold {
    pub at: Vec3,
    pub deep: f32,
}

impl Crag {
    pub const SIDES: usize = 6;

    pub fn new(at: Vec2, half: f32, high: f32, seed: u64) -> Self {
        let mut crag = Self {
            at,
            half,
            high,
            ledges: Vec::new(),
        };
        let wide = crag.wide();
        let sheer = (lot(1, seed) * Self::SIDES as f32) as usize;
        for side in 0..Self::SIDES {
            // Two sides of six are as smooth as if they were cut.
            if side == sheer || side == (sheer + 2) % Self::SIDES {
                continue;
            }
            let own = |n: usize, salt: u64| lot(side * 97 + n, seed ^ (salt << 9));
            let (mut high, mut n) = (0.45 + 0.3 * own(0, 2), 1);
            while high < crag.high - 0.25 {
                // A course runs on for a while, and has gaps.
                let mut from = -wide + 0.5 * wide * own(n, 3);
                while from < wide - 0.12 {
                    let long = 0.35 + 0.95 * own(n, 4);
                    let to = (from + long).min(wide);
                    crag.ledges.push(Ledge {
                        side,
                        high: high + 0.05 * (own(n, 5) - 0.5),
                        mid: 0.5 * (from + to),
                        half: 0.5 * (to - from),
                        deep: 0.030 + 0.085 * own(n, 6),
                    });
                    from = to + 0.10 + 0.55 * own(n, 7) * own(n, 8);
                    n += 1;
                }
                high += 0.27 + 0.24 * own(n, 9);
                n += 1;
            }
        }
        crag
    }

    /// Which way a side looks, and which way along it is up the count.
    pub fn side(k: usize) -> Vec3 {
        let (s, c) = (k as f32 / Self::SIDES as f32 * TAU).sin_cos();
        Vec3::new(c, 0.0, s)
    }

    pub fn along(k: usize) -> Vec3 {
        let out = Self::side(k);
        Vec3::new(-out.z, 0.0, out.x)
    }

    /// From its middle to its edges, and half the width of a side.
    pub fn edge(&self) -> f32 {
        self.half / (PI / Self::SIDES as f32).cos()
    }

    pub fn wide(&self) -> f32 {
        self.half * (PI / Self::SIDES as f32).tan()
    }

    pub fn on(&self, side: usize, along: f32, high: f32) -> Vec3 {
        Vec3::new(self.at.x, high, self.at.y)
            + Self::side(side) * self.half
            + Self::along(side) * along
    }

    /// The nearest hold to a point on a side, no further from it than that.
    pub fn hold(&self, side: usize, near: Vec3, reach: f32) -> Option<Hold> {
        let from = near - self.on(side, 0.0, 0.0);
        let (along, high) = (from.dot(Self::along(side)), from.y);
        let mut best = (reach, None);
        for l in self.ledges.iter().filter(|l| l.side == side) {
            let most = (l.half - 0.025).max(0.0);
            let on = along.clamp(l.mid - most, l.mid + most);
            let far = (on - along).hypot(l.high - high);
            if far < best.0 {
                let at = self.on(side, on, l.high) + Self::side(side) * l.deep * 0.7;
                best = (far, Some(Hold { at, deep: l.deep }));
            }
        }
        best.1
    }

    /// How deep a point is in it, and which way out is nearest.
    pub fn within(&self, p: Vec3) -> Option<(f32, Vec3)> {
        if p.y > self.high {
            return None;
        }
        let from = p - Vec3::new(self.at.x, p.y, self.at.y);
        (0..Self::SIDES)
            .map(|k| (self.half - from.dot(Self::side(k)), Self::side(k)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|w| w.0 > 0.0)
    }
}

/// Flat ground, as far as the beasts on it go.
#[derive(Clone, Debug)]
pub struct Yard {
    pub crags: Vec<Crag>,
    pub reach: f32,
    pub pull: Pull,
    /// The wind over open ground, in metres a second.
    pub wind: Vec2,
    /// Open country has this in place of an edge.
    pub land: Option<Arc<Relief>>,
}

/// Where one cannot go in open country: a square of points, and of each how
/// bad it is there, from 0 to 1: water, and what is too steep.
#[derive(Clone, Debug, Default)]
pub struct Relief {
    pub mid: Vec2,
    pub cell: f32,
    pub across: usize,
    pub bad: Vec<f32>,
    /// And the rock that stands about in it (`outcrops.rs`).
    pub stones: Stones,
}

/// A piece of rock in open country, as wide as a beast needs to know it:
/// round, and so high over the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stone {
    pub at: Vec2,
    pub half: f32,
    pub high: f32,
}

/// Many of them, found by where they are.
#[derive(Clone, Debug, Default)]
pub struct Stones {
    kept: HashMap<(i32, i32), Vec<Stone>>,
}

impl Stones {
    /// Metres to the side of the squares that they are kept by; none is
    /// wider than half of that.
    const SIDE: f32 = 4.0;

    pub fn of(all: impl IntoIterator<Item = Stone>) -> Self {
        let mut kept: HashMap<_, Vec<Stone>> = HashMap::new();
        for stone in all {
            let q = (stone.at / Self::SIDE).floor();
            kept.entry((q.x as i32, q.y as i32))
                .or_default()
                .push(stone);
        }
        Self { kept }
    }

    /// Those whose rock comes within so many metres of a place.
    pub fn near(&self, p: Vec2, reach: f32) -> impl Iterator<Item = &Stone> {
        let far = reach + 0.5 * Self::SIDE;
        let (a, b) = ((p - far) / Self::SIDE, (p + far) / Self::SIDE);
        let (a, b) = (a.floor(), b.floor());
        let none = self.kept.is_empty();
        (a.y as i32..=b.y as i32)
            .flat_map(move |y| (a.x as i32..=b.x as i32).map(move |x| (x, y)))
            .take_while(move |_| !none)
            .filter_map(|q| self.kept.get(&q))
            .flatten()
            .filter(move |s| s.at.distance(p) < reach + s.half)
    }

    /// Whether a line from one point to another runs into one. (Asked at
    /// every half metre of it.)
    fn between(&self, a: Vec3, b: Vec3) -> bool {
        let many = (a.distance(b) / 0.5).ceil().max(1.0) as usize;
        !self.kept.is_empty()
            && (0..=many).any(|k| {
                let p = a.lerp(b, k as f32 / many as f32);
                self.near(Vec2::new(p.x, p.z), 0.0).any(|s| p.y < s.high)
            })
    }
}

impl Relief {
    /// Outside it nothing is known, and so nothing is in the way.
    pub fn bad(&self, p: Vec2) -> f32 {
        if self.bad.is_empty() {
            return 0.0;
        }
        let q = (p - self.mid) / self.cell + 0.5 * (self.across - 1) as f32;
        let q = q.round();
        if q.min_element() < 0.0 || q.max_element() > (self.across - 1) as f32 {
            return 0.0;
        }
        self.bad[q.y as usize * self.across + q.x as usize]
    }
}

impl Yard {
    /// Whether a line from one point to another runs into a crag.
    pub fn between(&self, a: Vec3, b: Vec3) -> bool {
        if self.land.as_ref().is_some_and(|l| l.stones.between(a, b)) {
            return true;
        }
        self.crags.iter().any(|c| {
            let (p, d) = (Vec2::new(a.x, a.z), Vec2::new(b.x - a.x, b.z - a.z));
            let long = d.length_squared().max(1e-6);
            let near = ((c.at - p).dot(d) / long).clamp(0.0, 1.0);
            let far = (p + d * near).distance(c.at);
            let round = c.half * 0.98;
            // Where it goes in, for from there on it may be over the top.
            let into = ((round * round - far * far).max(0.0) / long).sqrt();
            let into = (near - into).max(0.0);
            far < round && a.y + (b.y - a.y) * into < c.high
        })
    }

    /// Whether the sun does not come to a place on the ground.
    pub fn shaded(&self, p: Vec2, hour: f32) -> bool {
        let from = Vec3::new(p.x, 0.4, p.y);
        self.between(from, from + sun(hour) * 24.0)
    }

    /// The air at a place and a moment, in metres a second: it comes in gusts
    /// that travel with it, and is weak behind a crag.
    ///
    /// This is the only thing the beasts know of wind. Their joints, their
    /// noses, their holds and their flights all ask it for the air where
    /// they are, so whatever comes to move the air of the whole world is put
    /// in here and nowhere else.
    pub fn air(&self, at: Vec3, now: f32) -> Vec3 {
        let way = self.wind;
        let speed = way.length();
        if speed < 0.05 {
            return Vec3::ZERO;
        }
        let d = way / speed;
        let p = Vec2::new(at.x, at.z);
        let far = p.dot(d) - speed * now;
        let gust = 0.22 * (far * 0.31).sin()
            + 0.17 * (far * 0.83 + 1.0).sin()
            + 0.11 * (far * 2.1 + p.perp_dot(d) * 0.9).sin();
        let lee = self.crags.iter().any(|c| {
            let (behind, beside) = ((p - c.at).dot(d), (p - c.at).perp_dot(d));
            behind > 0.0 && behind < 4.0 * c.half && beside.abs() < c.half && at.y < c.high
        }) || self.land.as_ref().is_some_and(|l| {
            // Some metres downwind of rock that is higher than that.
            [1.5, 3.5]
                .iter()
                .any(|back| l.stones.near(p - d * *back, 0.0).any(|s| at.y < s.high))
        });
        // Near the ground it is slowed too.
        let low = 0.55 + 0.45 * smooth(0.0, 3.0, at.y);
        let aside = 0.18 * (far * 0.57 + 2.0).sin();
        let blows = speed * (1.0 + gust) * low * if lee { 0.25 } else { 1.0 };
        let v = (d + d.perp() * aside) * blows;
        Vec3::new(v.x, 0.06 * blows * (far * 1.3).sin(), v.y)
    }
}

/// How light it is at an hour, from 0 to 1.
pub fn daylight(hour: f32) -> f32 {
    smooth(5.0, 7.5, hour) * smooth(21.0, 18.5, hour)
}

/// Where the light comes from: the sun by day and a moon by night. It is
/// never quite down, so that what is in its shade is near what throws it.
pub fn sun(hour: f32) -> Vec3 {
    if daylight(hour) < 0.03 {
        return Vec3::new(-0.5, 0.8, -0.4).normalize();
    }
    let noon = ((hour - 5.5) / 14.5 * PI).sin().max(0.0);
    let over = ((hour - 12.0) / 14.0 * PI).sin() * 1.1;
    Vec3::new(over, (0.28 + 0.9 * noon).max(0.45), 0.5).normalize()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hold_is_on_a_ledge_and_a_sheer_side_has_none() {
        for seed in 0..20 {
            let crag = Crag::new(Vec2::new(1.0, 2.0), 1.6, 6.0, seed);
            let bare = |k: &usize| !crag.ledges.iter().any(|l| l.side == *k);
            assert_eq!((0..Crag::SIDES).filter(bare).count(), 2);
            for side in 0..Crag::SIDES {
                let near = crag.on(side, 0.1, 3.0);
                let hold = crag.hold(side, near, 0.6);
                assert_eq!(hold.is_none(), bare(&side), "{seed} {side}");
                if let Some(h) = hold {
                    let out = (h.at - crag.on(side, 0.0, h.at.y)).dot(Crag::side(side));
                    assert!(out > 0.0 && out <= h.deep);
                }
            }
        }
    }

    #[test]
    fn shade_lies_away_from_the_sun() {
        let crag = Crag::new(Vec2::ZERO, 1.6, 6.0, 1);
        let yard = Yard {
            crags: vec![crag],
            reach: 12.0,
            pull: Pull::EARTH,
            wind: Vec2::new(8.0, 0.0),
            land: None,
        };
        for hour in [8.0, 12.0, 17.0] {
            let to = sun(hour);
            let to = Vec2::new(to.x, to.z).normalize() * 2.6;
            assert!(yard.shaded(-to, hour) && !yard.shaded(to, hour), "{hour}");
        }
        let at = |x: f32| yard.air(Vec3::new(x, 1.0, 0.0), 1.0).length();
        assert!(at(3.0) < 0.5 * at(-3.0), "no lee");
    }
}
