//! What is drawn on a web, a fin or a frill: a figure of its bearer's own, by
//! which it is known before its colours are.
//!
//! It is laid in three. The figure is of one of six kinds, with every measure
//! of it rolled. A second marking goes over it, at the rim or the root. And
//! last come a few great spots, set down anywhere, each side for itself: no
//! two bearers have them in the same places, so even two of one kind and one
//! colour are told apart, as by a face.

use super::{Dice, smooth};
use crate::seed::mix;
use glam::Vec2;

#[derive(Clone, Copy)]
enum Kind {
    Eyes,
    Bands,
    Rays,
    Net,
    Blots,
    Zigzag,
}

#[derive(Clone, Copy)]
enum Second {
    /// The rim in the spots' colour, or dark; the root likewise.
    Rim(bool),
    Root(bool),
    None,
}

/// A great spot: where, how large, how much longer than wide, turned by how
/// much, and whether it is dark.
#[derive(Clone, Copy)]
struct Spot {
    at: Vec2,
    half: f32,
    long: f32,
    turn: f32,
    dark: bool,
}

pub(super) struct Figure {
    kind: Kind,
    second: Second,
    /// Rolled measures, each from 0 to 1.
    own: [f32; 6],
    spots: [Spot; 7],
    salt: u64,
}

/// A web is thought to be so high, in metres, whatever it is: a low fin shows
/// the whole of the figure too.
const HIGH: f32 = 0.40;

impl Figure {
    pub(super) fn new(seed: u64) -> Self {
        let mut dice = Dice(mix(seed ^ 0xf19_0e5));
        let kinds = [
            Kind::Eyes,
            Kind::Bands,
            Kind::Rays,
            Kind::Net,
            Kind::Blots,
            Kind::Zigzag,
        ];
        let kind = kinds[(dice.roll() * 6.0) as usize % 6];
        let dark = dice.roll() < 0.7;
        let second = match (dice.roll() * 5.0) as usize {
            0 | 1 => Second::Rim(dark),
            2 | 3 => Second::Root(dark),
            _ => Second::None,
        };
        let own = std::array::from_fn(|_| dice.roll());
        // Set down in turn along the web, so that some fall on every part.
        let spots = std::array::from_fn(|n| Spot {
            at: Vec2::new(
                -1.0 + (n as f32 + dice.roll()) * 2.0 / 7.0,
                HIGH * (0.15 + 0.80 * dice.roll()),
            ),
            half: 0.030 + 0.062 * dice.roll().powi(2),
            long: 1.0 + 1.1 * dice.roll().powi(2),
            turn: std::f32::consts::PI * dice.roll(),
            dark: dice.roll() < 0.5,
        });
        Self {
            kind,
            second,
            own,
            spots,
            salt: mix(seed),
        }
    }

    /// Soft noise from 0 to 1 over a web.
    fn cloud(&self, p: Vec2, size: f32, salt: u64) -> f32 {
        let q = p / size + Vec2::splat(64.0);
        let (i, t) = (q.floor(), q - q.floor());
        let t = t * t * (Vec2::splat(3.0) - 2.0 * t);
        let at = |a: u64, b: u64| self.lot(i.x as u64 + a, i.y as u64 + b, salt);
        let low = at(0, 0) + (at(1, 0) - at(0, 0)) * t.x;
        let high = at(0, 1) + (at(1, 1) - at(0, 1)) * t.x;
        low + (high - low) * t.y
    }

    fn lot(&self, a: u64, b: u64, salt: u64) -> f32 {
        let k = mix(self.salt ^ a ^ (b << 20) ^ (salt << 40));
        (k >> 40) as f32 / (1u64 << 24) as f32
    }

    /// How much of the spots' colour, and how much dark, there is at a place:
    /// metres aside from the middle of the web, and from 0 at its root to 1
    /// at its edge. The kind's figure is the same on both sides of a frill,
    /// all but; the great spots are not.
    pub(super) fn at(&self, aside: f32, up: f32, mirrored: bool) -> Vec2 {
        let [a, b, c, d, e, f] = self.own;
        let whole = Vec2::new(aside, up * HIGH);
        let bend = Vec2::new(
            self.cloud(whole, 0.13, 1) - 0.5,
            self.cloud(whole, 0.13, 2) - 0.5,
        );
        let mut p = whole;
        if mirrored {
            p.x = p.x.abs();
        }
        p += bend * (0.03 + 0.05 * f);
        let v = p.y / HIGH;
        let edge = |x: f32| smooth(-0.10, 0.10, x);
        let mut spots;
        let mut dark = 0.0f32;
        match self.kind {
            Kind::Eyes => {
                let step = 0.17 + 0.17 * a;
                let k = (p.x / step + b).round();
                let level = 0.55
                    + 0.22 * (c - 0.5)
                    + if k as i32 % 2 == 0 {
                        0.0
                    } else {
                        0.32 * (d - 0.5)
                    };
                let half = 0.050 + 0.040 * e;
                let far = p.distance(Vec2::new((k - b) * step, level * HIGH)) / half;
                spots = edge(1.0 - far);
                // Its pupil, and the ring round it.
                dark = edge(0.25 + 0.30 * d - far).max(edge(far - 1.0) * edge(1.45 - far));
            }
            Kind::Bands => {
                let many = 1.2 + 2.6 * a;
                let y = v * many + b;
                spots = edge(0.09 + 0.13 * c - (y - y.floor() - 0.5).abs());
            }
            Kind::Rays => {
                let step = 0.085 + 0.130 * a;
                let y = p.x / step + b;
                let wide = (0.10 + 0.13 * c) * (1.0 + (d - 0.4) * 1.6 * (v - 0.5));
                spots = edge(wide - (y - y.floor() - 0.5).abs()) * edge(v - 0.30 * e);
            }
            Kind::Net => {
                let size = 0.085 + 0.080 * a;
                let q = Vec2::new(p.x * (0.7 + 0.6 * b), p.y) / size + Vec2::splat(64.0);
                let (mut first, mut second) = (9.0f32, 9.0f32);
                for n in 0..9 {
                    let i = q.floor() + Vec2::new((n % 3) as f32 - 1.0, (n / 3) as f32 - 1.0);
                    let own = |salt| self.lot(i.x as u64, i.y as u64, salt);
                    let far = q.distance(i + Vec2::new(own(3), own(4)));
                    (first, second) = if far < first {
                        (far, first)
                    } else {
                        (first, second.min(far))
                    };
                }
                spots = edge(0.08 + 0.09 * c - (second - first));
                dark = edge(0.16 + 0.14 * d - first);
            }
            Kind::Blots => {
                let big = self.cloud(p, 0.075 + 0.085 * a, 5);
                spots = edge((big - 0.57 - 0.08 * (b - 0.5)) * 2.6);
                dark = edge(0.13 + 0.05 * c - (big - 0.49 - 0.08 * (b - 0.5)).abs() * 3.2);
            }
            Kind::Zigzag => {
                let step = 0.11 + 0.16 * a;
                let x = p.x / step + b;
                let tooth = (x - x.floor() - 0.5).abs() * 2.0;
                let y = v * (1.2 + 1.6 * c) + tooth * (0.45 + 0.75 * d) + e;
                spots = edge(0.11 + 0.07 * a - (y - y.floor() - 0.5).abs());
            }
        }
        let mut lay = |much: f32, black: bool| {
            if black {
                dark = dark.max(much);
                spots *= 1.0 - much;
            } else {
                spots = spots.max(much);
                dark *= 1.0 - much;
            }
        };
        match self.second {
            Second::Rim(black) => lay(edge((v - 0.89 + 0.12 * f) * 3.0), black),
            Second::Root(black) => lay(edge((0.17 + 0.17 * f - v) * 3.0), black),
            Second::None => {}
        }
        for s in &self.spots {
            let to = Vec2::from_angle(s.turn).rotate(whole + bend * 0.03 - s.at);
            let far = Vec2::new(to.x / s.long, to.y).length() / s.half;
            // A thin line of the ground is left round it, so that it shows
            // on whatever it lies.
            let round = edge(1.35 - far);
            lay(round, !s.dark);
            lay(edge(1.0 - far), s.dark);
        }
        Vec2::new(spots, dark)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How much of two webs is drawn differently, from 0 to 1.
    fn apart(a: &[Vec2], b: &[Vec2]) -> f32 {
        let far = a.iter().zip(b).map(|(a, b)| (*a - *b).abs().max_element());
        far.sum::<f32>() / a.len() as f32
    }

    /// Of 300 bearers no two could be taken for each other, and each is the
    /// same every time it is drawn.
    #[test]
    fn each_is_known_by_its_figure() {
        let drawn = |seed: u64| -> Vec<Vec2> {
            let figure = Figure::new(seed);
            (0..40 * 10)
                .map(|n| figure.at((n % 40) as f32 / 20.0 - 1.0, (n / 40) as f32 / 9.0, true))
                .collect()
        };
        let all: Vec<_> = (0..300).map(drawn).collect();
        let mut least = f32::MAX;
        for (n, a) in all.iter().enumerate() {
            for b in &all[..n] {
                least = least.min(apart(a, b));
            }
        }
        println!(
            "the two most alike differ on {:.0}% of the web",
            least * 100.0
        );
        assert!(least > 0.25, "two differ on no more than {least}");
        assert_eq!(apart(&all[7], &drawn(7)), 0.0);
    }
}
