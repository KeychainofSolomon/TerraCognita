//! What a body is made of when it touches something: balls along its trunk,
//! as many as it is long for its thickness, and more on its arms, its wings,
//! its sword and the ends of its hammer.

use super::Sea;
use crate::beast::fish::swim::MIDDLE;
use crate::beast::fish::{Genes, Slot, mix};
use crate::beast::smooth;
use glam::Vec3;

/// As many as any body has.
pub(super) const MOST_BALLS: usize = 18;
/// Where along a stout one its five are.
const STOUT: [f32; 5] = [0.05, 0.20, 0.42, 0.66, 0.88];

#[derive(Clone, Copy, Debug)]
enum Of {
    Trunk,
    Arm,
    /// Of something thin that keeps its form: how far it reaches.
    Thin(f32),
}

#[derive(Clone, Copy, Debug)]
struct Ball {
    /// How far back, and how far aside.
    t: f32,
    aside: f32,
    of: Of,
}

#[derive(Clone, Copy, Debug)]
pub struct Body {
    balls: [Ball; MOST_BALLS],
    many: usize,
}

impl Body {
    pub(super) fn of(g: &Genes) -> Self {
        let none = Ball {
            t: 0.5,
            aside: 0.0,
            of: Of::Trunk,
        };
        let mut body = Body {
            balls: [none; MOST_BALLS],
            many: 0,
        };
        let mut add = |t: f32, aside: f32, of: Of| {
            if body.many < MOST_BALLS {
                body.balls[body.many] = Ball { t, aside, of };
                body.many += 1;
            }
        };
        let thick: f32 = STOUT
            .iter()
            .map(|t| g.trunk.at(*t).iter().sum::<f32>())
            .sum();
        let thick = thick / 15.0;
        if thick > 0.047 {
            for t in STOUT {
                add(t, 0.0, Of::Trunk);
            }
        } else {
            let many = (0.92 / (2.4 * thick)).clamp(6.0, 11.0) as usize;
            for k in 0..many {
                add(0.03 + 0.91 * k as f32 / (many - 1) as f32, 0.0, Of::Trunk);
            }
        }
        if g.rare.arms > 0.0 {
            add(-0.25 * g.rare.arms, 0.0, Of::Arm);
            add(-0.60 * g.rare.arms, 0.0, Of::Arm);
        }
        if g.rare.bill > 0.15 {
            for t in [0.35, 0.85] {
                add(-t * g.rare.bill, 0.0, Of::Thin(0.012));
            }
        }
        for side in [1.0, -1.0] {
            if g.rare.hammer > 0.05 {
                add(0.05, side * 0.8 * g.rare.hammer, Of::Thin(0.035));
            }
            // Fins it flies with are wide enough to be in the way.
            let wing = g.fins[Slot::Pectoral as usize];
            if let Some(w) = wing.filter(|w| g.way.flaps > 0.8 && w.long > 0.4) {
                let (mid, half) = (mix(w.from, w.to, 0.4), 0.10 * (w.to - w.from));
                let root = g.trunk.at(mid)[2];
                add(mid, side * (root + 0.25 * w.long), Of::Thin(half));
                add(mid, side * (root + 0.62 * w.long), Of::Thin(0.6 * half));
            }
        }
        body
    }
}

impl Sea {
    /// Where the balls are that one is made of.
    pub(super) fn balls(&self, n: usize) -> ([Vec3; MOST_BALLS], usize) {
        let (f, b) = (&self.fish[n], self.breed(n));
        let turn = f.turn();
        let curve = 0.5 * (f.bends[0] + f.bends[1]);
        let mut at = [Vec3::ZERO; MOST_BALLS];
        for (at, ball) in at.iter_mut().zip(&b.body.balls[..b.body.many]) {
            let x = MIDDLE - ball.t;
            // Bent in its turn as its skin is.
            let z = 0.5 * curve * x * x * x.signum() * x.signum() + ball.aside;
            *at = f.at + turn * Vec3::new(x, b.genes.trunk.axis(ball.t), z) * b.genes.long;
        }
        (at, b.body.many)
    }

    /// How far one of them reaches in a direction.
    pub(super) fn reaches(&self, n: usize, ball: usize, to: Vec3) -> f32 {
        let (f, b) = (&self.fish[n], self.breed(n));
        let Ball { t, of, .. } = b.body.balls[ball];
        let long = b.genes.long;
        match of {
            Of::Arm => return long * (0.035 + 0.10 * (1.0 - f.hard)),
            Of::Thin(half) => return long * half,
            Of::Trunk => {}
        }
        let [back, belly, side] = b.genes.trunk.at(t);
        let own = f.turn().inverse() * to;
        let high = if own.y > 0.0 { back } else { belly };
        // What it is fore and aft, it is by the balls beside this one.
        let r = Vec3::new(side.min(0.5 * (back + belly)), high, side) * own;
        let puff = f.puff * b.genes.rare.puffs * smooth(0.0, 0.12, t) * smooth(0.95, 0.75, t);
        long * mix(r.length(), 0.33, puff)
    }
}
