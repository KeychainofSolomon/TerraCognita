//! Many that are one: a tool for whatever is made of members that hold on to
//! each other.
//!
//! Say what one member is (`Member`), how many there are and how hard the
//! world pulls, and this says which shapes they can make (`Form::of`), how few it
//! takes (`Form::least`), how far each reaches (`Form::reach`), and where every
//! member belongs in it (`place`). `Colony` lets them walk from one shape
//! into the next, `Scouts` go out alone, and `Colony::packed` is what a graphics
//! card needs to draw one body as often as there are members: eight numbers each.
//!
//! It knows no beast, no cave and no planet. What it stands on is anything
//! that can say how far off its rock is (`Rock`). `examples/colony.rs` is a bench
//! to try it on, and `beast/delver` the first to use it.
//!
//! Two things decide what they can be.
//!
//! - **How they fit.** A ring closes from so many on; two bend no further to
//!   each other than their bellies let them; a chain must not have a gap.
//! - **What they bear.** Weight goes with the cube of a size and strength with
//!   its square, so small members bear more of their like than large ones; and
//!   weight goes with the pull of the world, and strength does not. Small
//!   members on a small world make the tallest towers.

pub mod shapes;

pub use shapes::{Form, Ground, place};

use crate::gravity::{EARTH, Pull};
use glam::{Mat3, Quat, Vec3};
use std::f32::consts::TAU;

/// The most that anybody should ask for. Everything goes with how many there
/// are, and nothing with how many pairs.
pub const MOST: usize = 1200;

/// A place, and which way ahead (x), up (y) and right (z) are there.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub at: Vec3,
    pub turn: Quat,
}

impl Node {
    pub fn looking(at: Vec3, ahead: Vec3, up: Vec3) -> Self {
        let x = ahead.normalize_or(Vec3::X);
        let z = x.cross(up).normalize_or(x.any_orthonormal_vector());
        let y = z.cross(x);
        Node {
            at,
            turn: Quat::from_mat3(&Mat3::from_cols(x, y, z)),
        }
    }

    pub fn put(&self, p: Vec3) -> Vec3 {
        self.at + self.turn * p
    }
}

/// A row of places at a share of its length.
pub fn along(row: &[Node], f: f32) -> Node {
    let at = f.clamp(0.0, 1.0) * (row.len() - 1) as f32;
    let k = (at as usize).min(row.len() - 2);
    let t = at - k as f32;
    let (a, b) = (&row[k], &row[k + 1]);
    Node {
        at: a.at.lerp(b.at, t),
        turn: a.turn.slerp(b.turn, t),
    }
}

/// What a colony stands on.
pub trait Rock {
    /// How far off it a place is, and which way is off it.
    fn near(&self, p: Vec3) -> (f32, Vec3);
}

/// Level ground.
pub struct Level;

impl Rock for Level {
    fn near(&self, p: Vec3) -> (f32, Vec3) {
        (p.y, Vec3::Y)
    }
}

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    /// Half of how long it is, in metres.
    pub half: f32,
    /// How much of the box it fits into it fills, and how heavy that is, in
    /// kilograms to a cubic metre.
    pub fills: f32,
    pub dense: f32,
    /// How many times its own weight one would walk with if it were a beetle
    /// of three grams. What it bears at its own size follows from that.
    pub strong: f32,
}

/// A beetle that was seen to walk for half an hour with thirty times its own
/// weight on it, in kilograms (`docs/research/cave-life.md`).
const BEETLE: f32 = 0.0028;

impl Member {
    /// As strong for its size as a beetle, two long, and a little over one wide
    /// and high.
    pub fn beetle(half: f32) -> Self {
        Member {
            half,
            fills: 1.3,
            dense: 1000.0,
            strong: 30.0,
        }
    }

    /// In kilograms.
    pub fn mass(&self) -> f32 {
        self.dense * self.fills * self.half.powi(3)
    }

    /// How many times its own weight it can go on bearing, where the world
    /// pulls so.
    pub fn holds(&self, pull: Pull) -> f32 {
        self.strong * (BEETLE / self.mass()).cbrt() * (EARTH / pull.get()) as f32
    }
}

/// Which way one goes that has far to go, and is `d` off the rock. As sand
/// runs: whoever stands high first comes down, those below run along the
/// ground, and they climb only where their place is over them.
fn flows(way: Vec3, d: f32, up: Vec3, size: f32) -> Vec3 {
    let rises = way.dot(up);
    let along = way - up * rises;
    let aside = along.length();
    let along = along / aside.max(1e-6);
    // How much of it is still going there, and how much is climbing.
    let goes = ((aside / size - 2.0) / 4.0).clamp(0.0, 1.0);
    let high = d - 0.5 * size;
    // On the ground it is held to it; over it, let down.
    let down = -(high / size).clamp(-1.0, 1.0);
    let runs = along * (1.0 - 0.75 * (high / (3.0 * size)).clamp(0.0, 1.0)) + up * down;
    let climbs = way.normalize_or_zero();
    (climbs + (runs - climbs) * goes).clamp_length_max(1.3)
}

/// Where they all are.
#[derive(Clone, Debug, Default)]
pub struct Colony {
    pub at: Vec<Node>,
}

impl Colony {
    /// Each goes to its place, as fast as six small legs take it, in metres a
    /// second: down whatever it stands on, along the rock, and up the others
    /// where it has to be. `size` is half as long as one is.
    pub fn goes<R: Rock>(
        &mut self,
        to: impl Fn(usize) -> Node,
        many: usize,
        fast: f32,
        (rock, size): (&R, f32),
        dt: f32,
    ) {
        if self.at.is_empty() {
            self.at = (0..many).map(to).collect();
            return;
        }
        // Some were lost, or some more came out of it.
        self.at.truncate(many);
        while self.at.len() < many {
            self.at.push(self.at[self.at.len() / 2]);
        }
        let near = 1.0 - (-9.0 * dt).exp();
        let turns = 1.0 - (-10.0 * dt).exp();
        for (n, is) in self.at.iter_mut().enumerate() {
            let to = to(n);
            let way = to.at - is.at;
            let far = way.length();
            // Not all are equally quick, and whoever is far behind runs.
            let own = 0.75 + 0.5 * (n as f32 * 0.618).fract();
            let most = fast * own * (1.0 + 0.5 * far) * dt;
            let (step, up) = if far > 3.0 * size {
                let (d, up) = rock.near(is.at);
                (flows(way, d, up, size) * most, up)
            } else {
                (way * (far * near).min(most) / far.max(1e-6), Vec3::ZERO)
            };
            is.at += step;
            let turn = if far > 3.0 * size {
                Node::looking(is.at, step, up).turn
            } else {
                to.turn
            };
            // As good as a turn on the shortest way, for so small a step.
            is.turn = is.turn.lerp(turn, turns);
        }
    }

    /// They keep to the rock, `over` metres off it, wherever they are not.
    pub fn clings(&mut self, rock: &impl Rock, over: f32, dt: f32) {
        for m in &mut self.at {
            let (d, up) = rock.near(m.at);
            if d > over {
                m.at += up * (over - d) * (28.0 * dt).min(1.0);
            }
            // Belly down; but not one that is on its way into a hole.
            if d > 0.5 * over {
                let flat = Node::looking(m.at, m.turn * Vec3::X, up).turn;
                m.turn = m.turn.slerp(flat, (14.0 * dt).min(1.0));
            }
        }
    }

    /// For drawing one body many times: of each where it is, how it is turned,
    /// and a number of its own from 0 to 1 that stays its own.
    pub fn packed(&self, out: &mut Vec<f32>) {
        out.clear();
        out.reserve(self.at.len() * 8);
        for (n, m) in self.at.iter().enumerate() {
            let own = ((n * 40_503) >> 5) % 997;
            out.extend(m.at.to_array());
            out.extend(m.turn.to_array());
            out.push(own as f32 / 997.0);
        }
    }
}

/// One that goes its own way, far out.
#[derive(Clone, Copy, Debug)]
pub struct Scout {
    pub at: Node,
    /// What it found, once it did; then it goes home to tell.
    pub found: Option<Vec3>,
    /// How long it goes on yet; below nought it goes home.
    pub left: f32,
    pub own: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Scouts {
    pub out: Vec<Scout>,
}

/// What scouts have to know of where they are.
pub struct Land<'a, R: Rock> {
    pub rock: &'a R,
    /// Below this it is wet, and they turn back.
    pub level: f32,
    /// What there is to eat close to a place.
    pub food: &'a dyn Fn(Vec3) -> Option<Vec3>,
    /// Half of how long they are.
    pub half: f32,
    pub time: f32,
}

impl Scouts {
    /// How many of so many go out.
    pub fn of(many: usize) -> usize {
        if many < 12 {
            0
        } else {
            (many / 40).clamp(1, 20)
        }
    }

    /// One more, that way: `own` from 0 to 1.
    pub fn sends(&mut self, from: Node, own: f32, left: f32) {
        let turn = Quat::from_axis_angle(from.turn * Vec3::Y, own * TAU) * from.turn;
        let at = Node { at: from.at, turn };
        self.out.push(Scout {
            at,
            found: None,
            left,
            own,
        });
    }

    /// They go on. What one that came home had found, if one did.
    pub fn go<R: Rock>(&mut self, home: Vec3, land: &Land<R>, dt: f32) -> Option<Vec3> {
        let mut told = None;
        self.out.retain_mut(|s| {
            s.left -= dt;
            let to = home - s.at.at;
            if s.found.is_none() {
                s.found = (land.food)(s.at.at);
            }
            let back = s.found.is_some() || s.left < 0.0;
            if back && to.length() < 0.35 {
                told = told.or(s.found);
                return false;
            }
            let t = land.time * 0.9 + s.own * 60.0;
            let mut way = s.at.turn * Vec3::new(1.0, 0.0, 0.9 * t.sin() * (t * 0.37).cos());
            if back {
                way = to.normalize_or(way) + way * 0.35;
            }
            if s.at.at.y < land.level + 0.08 {
                way += Vec3::new(1.0, 1.0, 0.0) * 2.0;
            }
            let (d, up) = land.rock.near(s.at.at);
            let old = s.at.turn * Vec3::X;
            let ahead = (way - up * way.dot(up)).normalize_or(old);
            let ahead = old.lerp(ahead, (4.0 * dt).min(1.0));
            let at = s.at.at + ahead * 30.0 * land.half * dt + up * (0.5 * land.half - d);
            s.at = Node::looking(at, ahead, up);
            // Too long away: it is lost.
            s.left > -40.0
        });
        told
    }
}

/// A strider for whoever has no beast of its own: a trunk and four legs that
/// walk on level ground.
pub struct Walker {
    pub spine: Vec<Node>,
    pub legs: Vec<Vec<Vec3>>,
    long: f32,
}

impl Walker {
    /// `gone`: how far it has come, in metres; `going`: how much of a stride it
    /// takes, from 0 to 1.
    pub fn new(many: usize, half: f32, holds: f32, gone: f32, going: f32) -> Self {
        let long = shapes::trunk_long(many) * half;
        let leg = shapes::leg(many, holds).0 * half;
        let high = 0.80 * leg + 0.09 * long;
        let spine = (0..9)
            .map(|k| {
                let f = k as f32 / 8.0;
                let head = 0.05 * long * (1.0 - f * 4.0).max(0.0);
                Node::looking(
                    Vec3::new((0.5 - f) * long, high + head, 0.0),
                    Vec3::X,
                    Vec3::Y,
                )
            })
            .collect();
        let stride = 0.35 * leg * going;
        let legs = (0..4)
            .map(|k| {
                let (fore, side) = (k < 2, if k % 2 == 0 { 1.0 } else { -1.0 });
                let x = if fore { 0.20 } else { -0.24 } * long;
                let own = if fore == (side > 0.0) { 0.0 } else { 0.5 };
                let t = (gone / (3.0 * stride).max(1e-4) + own).rem_euclid(1.0);
                // Two thirds of the time it stands, and is left behind.
                let (ahead, lift) = if t < 0.66 {
                    (1.0 - 2.0 * t / 0.66, 0.0)
                } else {
                    let u = (t - 0.66) / 0.34;
                    (2.0 * u - 1.0, (u * TAU * 0.5).sin())
                };
                let hip = Vec3::new(x, high, 0.07 * long * side);
                let foot = Vec3::new(
                    x + ahead * stride,
                    lift * 0.5 * stride,
                    (0.07 * long + 0.35 * leg) * side,
                );
                let out = if fore { -0.12 } else { 0.12 };
                let knee = hip.lerp(foot, 0.5) + Vec3::new(out, 0.10, 0.22 * side) * leg;
                (0..7)
                    .map(|j| {
                        let t = j as f32 / 6.0;
                        hip.lerp(knee, t).lerp(knee.lerp(foot, t), t)
                    })
                    .collect()
            })
            .collect();
        Walker { spine, legs, long }
    }

    /// How far its trunk reaches up, down and aside at a share of its length.
    pub fn trunk(&self, f: f32) -> [f32; 3] {
        // Head, neck, barrel, and an end.
        let at = [
            0.075f32, 0.100, 0.062, 0.090, 0.105, 0.100, 0.080, 0.048, 0.015,
        ];
        let t = f.clamp(0.0, 1.0) * 8.0;
        let k = (t as usize).min(7);
        let half = (at[k] + (at[k + 1] - at[k]) * (t - k as f32)) * self.long;
        [half, half * 0.9, half * 1.1]
    }

    /// Where all of a colony by itself belong, on level ground.
    pub fn places(
        &self,
        form: Form,
        many: usize,
        half: f32,
        holds: f32,
        time: f32,
        gone: f32,
    ) -> Vec<Node> {
        let legs: Vec<&[Vec3]> = self.legs.iter().map(Vec::as_slice).collect();
        let trunk = |f: f32| self.trunk(f);
        let ground = Ground {
            size: half,
            holds,
            here: Node::looking(Vec3::ZERO, Vec3::X, Vec3::Y),
            spine: &self.spine,
            legs: &legs,
            trunk: &trunk,
            time,
            gone,
            trail: &[],
        };
        (0..many).map(|n| place(form, n, many, &ground)).collect()
    }
}
