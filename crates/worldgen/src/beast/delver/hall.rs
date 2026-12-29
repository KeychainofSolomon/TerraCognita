//! A hall under the ground for delvers to live in, one of the countries that
//! `countries.rs` tells apart. All rock is one field: how far a place is from
//! the nearest of it. Floor, wall and roof are the same to whoever holds on,
//! and which way is off the rock is the way that field grows.
//!
//! It is a stage of a size to be looked at, and not a cave of the world: those
//! come from `chamber.rs`.

use super::{Country, mix, mushroom};
use crate::beast::paint::cloud;
use crate::beast::{Dice, smooth};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// How far apart the places are at which the field is known.
const CELL: f32 = 0.5;
const MANY: [usize; 3] = [84, 30, 60];
const LOW: Vec3 = Vec3::new(-21.0, -3.5, -15.0);
/// Where its floor is lowest.
const DEEPEST: f32 = -1.8;
/// Where the day falls in, if it does.
const SHAFT: [f32; 2] = [4.0, 0.0];

/// A thing that stands on the floor and grows.
#[derive(Clone, Copy, Debug)]
pub struct Cap {
    pub at: Vec3,
    pub high: f32,
    /// Which of `mushroom::SORTS`.
    pub sort: usize,
}

impl Cap {
    /// How far a place is from it, below nought within; and the way out.
    /// Beneath its cap there is only the stalk.
    pub fn off(&self, p: Vec3) -> (f32, Vec3) {
        let [stalk, cap, under] = mushroom::girth(self.sort).map(|v| v * self.high);
        let d = p - self.at;
        let flat = Vec3::new(d.x, 0.0, d.z);
        let far = flat.length();
        let out = flat.normalize_or(Vec3::X);
        if d.y > self.high {
            return (far.hypot(d.y - self.high), Vec3::Y);
        }
        if d.y > under {
            return (far - cap, out);
        }
        let beside = far - stalk;
        // Close beneath the cap it is that which is near.
        let over = (under - d.y).hypot((far - cap).max(0.0));
        (beside.min(over), out)
    }
}

/// One of the many small lights of a roof, too far off to be more than that.
#[derive(Clone, Copy, Debug)]
pub struct Star {
    pub at: Vec3,
    pub size: f32,
}

/// A hole in porous rock: water ate it out of limestone, or gas left it in lava.
#[derive(Clone, Copy, Debug)]
pub struct Pore {
    pub at: Vec3,
    pub up: Vec3,
    pub half: f32,
}

/// Where a colony lives: rock like a sponge, and at times a hollow behind it
/// that the largest of its holes lead to.
pub struct Nest {
    pub at: Vec3,
    pub up: Vec3,
    pub pores: Vec<Pore>,
    /// The way in for somebody who crawls, and the hollow at its end.
    pub crawl: Option<Vec<Vec3>>,
}

impl Nest {
    pub fn den(&self) -> Option<Vec3> {
        self.crawl.as_ref().map(|c| c[c.len() / 2])
    }

    /// How many that are half as long as `size` fit into its holes.
    pub fn room(&self, size: f32) -> usize {
        self.pores.iter().map(|p| p.takes(size)).sum()
    }
}

impl Pore {
    pub fn takes(&self, size: f32) -> usize {
        ((self.half / (0.7 * size)).powi(2) as usize).min(9)
    }
}

pub struct Hall {
    pub country: Country,
    /// Of the water, in metres.
    pub level: f32,
    /// Where the day falls in.
    pub shaft: Option<Vec3>,
    pub caps: Vec<Cap>,
    pub stars: Vec<Star>,
    /// What they give at each place the field is known at: how much from all
    /// round, and how much from where on the whole.
    starlight: Vec<[f32; 4]>,
    /// A web that all share: its middle, and its threads.
    pub web: Option<Vec3>,
    pub threads: Vec<[Vec3; 2]>,
    pub nest: Option<Nest>,
    field: Vec<f32>,
    pub seed: u64,
    /// How many times as wide as the stage it is, and the places its field is known
    /// at apart: 1 for the stage itself. A great room of a real cave is more.
    wide: f32,
    /// Whether it is a room of a cave of the world.
    real: bool,
}

fn index(i: usize, j: usize, k: usize) -> usize {
    (i * MANY[1] + j) * MANY[2] + k
}

fn soft_min(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    mix(b, a, h) - k * h * (1.0 - h)
}

/// What stands in it: a cone from floor or roof, or a square pillar.
enum Post {
    /// Where, how wide at its root, where that is, and how far it reaches,
    /// down if below nought.
    Cone([f32; 2], f32, f32, f32),
    Pillar([f32; 2], f32),
    /// A flat rock that stands out of the water by itself: where, how wide,
    /// how high its top lies, and which way it is long.
    Isle([f32; 2], f32, f32, f32),
}

impl crate::colony::Rock for Hall {
    fn near(&self, p: Vec3) -> (f32, Vec3) {
        Hall::near(self, p)
    }
}

impl Hall {
    pub fn new(country: Country, seed: u64) -> Self {
        let mut dice = Dice(seed.wrapping_mul(0x9e37_79b9) ^ 0xca4e);
        let salt = seed % 97;
        let hewn = country == Country::Ruins;
        let low = move |x: f32, z: f32| {
            let p = Vec3::new(x, 0.0, z);
            let y = DEEPEST
                + 2.9 * smooth(-11.0, 5.0, x + 2.0 * (z * 0.25).sin())
                + 1.0 * (cloud(p, 5.0, 300 + salt) - 0.5)
                + 0.35 * (cloud(p, 1.4, 301) - 0.5);
            // What was built is in steps.
            let steps = ((y / 0.45).round() * 0.45).max(-1.2);
            if hewn { steps } else { y }
        };
        let high = move |x: f32, z: f32| {
            let p = Vec3::new(x, 0.0, z);
            let r = ((x / 19.0).powi(2) + (z / 13.0).powi(2)).sqrt();
            let dome = if r < 1.0 {
                (1.0 - r * r).sqrt()
            } else {
                (1.0 - r) * 3.0
            };
            DEEPEST
                + 9.2 * dome
                + 2.4 * (cloud(p, 4.0, 302 + salt) - 0.5)
                + 0.8 * (cloud(p, 1.2, 303) - 0.5)
        };
        let mut posts = Vec::new();
        let many = match country {
            Country::Dripstone => 34,
            Country::LakeShore | Country::IcePocket => 14,
            Country::FloodZone | Country::Skylight | Country::HotRoom => 7,
            Country::Slime | Country::FungusWood | Country::Sour => 5,
            Country::Ruins | Country::Bare => 0,
        };
        for n in 0..many {
            let at = [30.0 * (dice.roll() - 0.5), 19.0 * (dice.roll() - 0.5)];
            let (y0, y1) = (low(at[0], at[1]), high(at[0], at[1]));
            let room = y1 - y0;
            if room < 2.0 {
                continue;
            }
            let half = 0.45 + 0.55 * dice.roll();
            let reach = room * (0.25 + 0.30 * dice.roll());
            match n % 5 {
                0 => {
                    // Grown together.
                    posts.push(Post::Cone(at, half * 1.2, y0 - 0.3, room * 0.9));
                    posts.push(Post::Cone(at, half * 1.2, y1 + 0.3, -room * 0.9));
                }
                1 | 2 => posts.push(Post::Cone(at, half, y1 + 0.3, -reach)),
                _ => posts.push(Post::Cone(at, half, y0 - 0.3, reach)),
            }
        }
        // Flat rocks in the lake, with water all round them.
        let level = DEEPEST + country.is_like().1;
        let isles = match country {
            Country::LakeShore => 3,
            Country::FloodZone => 2,
            _ => 0,
        };
        let mut own = Dice(seed ^ 0x151e);
        for _ in 0..200 {
            let there = |p: &&Post| matches!(p, Post::Isle(..));
            if posts.iter().filter(there).count() >= isles {
                break;
            }
            let at = [-15.0 + 13.0 * own.roll(), 16.0 * (own.roll() - 0.5)];
            let half = 0.85 + 0.45 * own.roll();
            let round = |a: f32| {
                low(
                    at[0] + a.cos() * (half + 1.3),
                    at[1] + a.sin() * (half + 1.3),
                )
            };
            let alone = (0..12).all(|k| round(k as f32 / 12.0 * TAU) < level - 0.25);
            let free = posts.iter().all(|p| match p {
                Post::Cone(o, w, ..) | Post::Pillar(o, w) => {
                    (o[0] - at[0]).hypot(o[1] - at[1]) > half + w + 0.7
                }
                Post::Isle(o, w, ..) => (o[0] - at[0]).hypot(o[1] - at[1]) > half + w + 1.8,
            });
            if alone && free {
                let top = level + 0.16 + 0.12 * own.roll();
                posts.push(Post::Isle(at, half, top, own.roll() * PI));
            }
        }
        if hewn {
            for x in [-3.0f32, 3.0, 9.0] {
                posts.extend([-4.5f32, 4.5].map(|z| Post::Pillar([x, z], 0.62)));
            }
        }
        // Large enough for a person to crawl into, now and then.
        let nests = matches!(
            country,
            Country::FungusWood | Country::Bare | Country::Ruins
        );
        let large = nests && (country == Country::FungusWood || dice.roll() < 0.6);
        let crawl: Vec<Vec3> = if large {
            let way = [
                [11.0f32, 6.0f32],
                [13.6, 8.6],
                [16.4, 10.4],
                [18.3, 7.4],
                [16.0, 3.6],
            ];
            let y = low(11.5, 6.5).max(low(16.0, 3.6)) + 0.55;
            way.iter().map(|[x, z]| Vec3::new(*x, y, *z)).collect()
        } else {
            Vec::new()
        };
        let open = country == Country::Skylight;
        let at =
            |i: usize, j: usize, k: usize| LOW + Vec3::new(i as f32, j as f32, k as f32) * CELL;
        let mut raw = vec![0.0f32; MANY.iter().product()];
        for i in 0..MANY[0] {
            for k in 0..MANY[2] {
                let p = at(i, 0, k);
                let (y0, y1) = (low(p.x, p.z), high(p.x, p.z));
                for j in 0..MANY[1] {
                    let p = at(i, j, k);
                    let rough = 0.30 * (cloud(p, 0.9, 304) - 0.5);
                    let mut d = soft_min(p.y - y0, y1 - p.y, 1.2) + rough;
                    if open {
                        let r = (p.x - SHAFT[0]).hypot(p.z - SHAFT[1]);
                        d = d.max((2.3 - r).min(p.y - 2.0));
                    }
                    for post in &posts {
                        let far = match *post {
                            Post::Cone([x, z], half, root, reach) => {
                                let t = (p.y - root) / reach;
                                let r = (p.x - x).hypot(p.z - z);
                                let thin = half * (1.0 - t.clamp(0.0, 1.0)).powf(0.8);
                                (r - thin).max((t - 1.0) * reach.abs())
                            }
                            Post::Pillar([x, z], half) => {
                                (p.x - x).abs().max((p.z - z).abs()) - half
                            }
                            Post::Isle([x, z], half, top, turn) => {
                                let (s, c) = turn.sin_cos();
                                let (u, v) = (p.x - x, p.z - z);
                                let (u, v) = ((u * c + v * s) / 1.25, (v * c - u * s) / 0.85);
                                let (r, a) = (u.hypot(v), v.atan2(u));
                                let edge = half * (1.0 + 0.10 * (3.0 * a + turn).sin());
                                // It widens on its way down, and lies a
                                // little lower at its rim.
                                let side = r - edge - 0.45 * (top - p.y).max(0.0);
                                side.max(p.y - top + 0.10 * (r / half).powi(2))
                            }
                        };
                        d = d.min(far);
                    }
                    // The way behind the wall, and the hollow there.
                    for w in crawl.windows(2) {
                        let along = w[1] - w[0];
                        let t = (p - w[0]).dot(along) / along.length_squared();
                        let far = p.distance(w[0] + along * t.clamp(0.0, 1.0));
                        d = d.max(0.62 - far + 0.5 * rough);
                    }
                    if let Some(den) = crawl.get(crawl.len() / 2) {
                        let q = (p - *den) / Vec3::new(1.0, 0.72, 1.0);
                        d = d.max(1.75 - q.length() + rough);
                    }
                    raw[index(i, j, k)] = d;
                }
            }
        }
        // As far as it is steep, so far off is the rock.
        let mut field = raw.clone();
        for i in 1..MANY[0] - 1 {
            for j in 1..MANY[1] - 1 {
                for k in 1..MANY[2] - 1 {
                    let slope = Vec3::new(
                        raw[index(i + 1, j, k)] - raw[index(i - 1, j, k)],
                        raw[index(i, j + 1, k)] - raw[index(i, j - 1, k)],
                        raw[index(i, j, k + 1)] - raw[index(i, j, k - 1)],
                    );
                    let steep = slope.length() / (2.0 * CELL);
                    field[index(i, j, k)] = raw[index(i, j, k)] / steep.clamp(0.6, 4.0);
                }
            }
        }
        let mut it = Hall {
            country,
            level: DEEPEST + country.is_like().1,
            shaft: open.then(|| Vec3::new(SHAFT[0], 0.0, SHAFT[1])),
            caps: Vec::new(),
            stars: Vec::new(),
            starlight: Vec::new(),
            web: None,
            threads: Vec::new(),
            nest: None,
            field,
            seed,
            wide: 1.0,
            real: false,
        };
        it.shaft = it.shaft.map(|p| it.floor_under(p + Vec3::Y * 3.0));
        it.grown(&mut dice);
        if !it.stars.is_empty() {
            it.shines();
        }
        if nests {
            it.nests(crawl, &mut dice);
        }
        it
    }

    /// A hall that is already there, as a room of a cave of the world: `free`
    /// says how far the nearest rock is from a place, below nought within it.
    /// Its floor's middle lies at nought, and up is y. Beyond the box that is
    /// known here all counts as rock.
    /// `wide` is how many times as wide as the stage that box is to be.
    pub fn of(
        country: Country,
        seed: u64,
        level: f32,
        wide: f32,
        free: impl Fn(Vec3) -> f32,
    ) -> Self {
        let mut field = vec![0.0f32; MANY.iter().product()];
        for i in 0..MANY[0] {
            for j in 0..MANY[1] {
                for k in 0..MANY[2] {
                    let p = Vec3::new(i as f32, j as f32, k as f32);
                    let last = Vec3::from(MANY.map(|m| m as f32 - 1.0));
                    let edge = p.min(last - p).min_element() * CELL * wide - 0.6;
                    field[index(i, j, k)] =
                        free((LOW + p * CELL) * wide).clamp(-3.0, 3.0).min(edge);
                }
            }
        }
        let mut dice = Dice(seed ^ 0xca4e);
        let mut it = Hall {
            country,
            level,
            shaft: (country == Country::Skylight).then_some(Vec3::ZERO),
            caps: Vec::new(),
            stars: Vec::new(),
            starlight: Vec::new(),
            web: None,
            threads: Vec::new(),
            nest: None,
            field,
            seed,
            wide,
            real: true,
        };
        if matches!(
            country,
            Country::FungusWood | Country::Bare | Country::Ruins
        ) {
            it.nests(Vec::new(), &mut dice);
        }
        it
    }

    /// What lives there and does not move.
    fn grown(&mut self, dice: &mut Dice) {
        let many = match self.country {
            Country::FungusWood => 46,
            Country::Skylight | Country::Slime => 8,
            _ => 0,
        };
        for _ in 0..many {
            let p = self.somewhere_low(dice);
            let high = 0.35 + 2.3 * dice.roll() * dice.roll();
            if self.near(p).1.y > 0.75 && p.y > self.level {
                // They stand in drifts, each of one sort.
                let drift = (p.x * 0.31).sin() + (p.z * 0.37 + 1.0).cos();
                let sorts = mushroom::of(self.country, self.seed);
                self.caps.push(Cap {
                    at: p,
                    high: high * if drift.abs() < 0.35 { 0.6 } else { 1.0 },
                    sort: sorts[((drift + 2.0) * 0.75) as usize % 3],
                });
            }
        }
        let many = match self.country {
            Country::LakeShore => 520,
            Country::FloodZone | Country::FungusWood => 60,
            _ => 0,
        };
        for _ in 0..many {
            let from = Vec3::new(26.0 * (dice.roll() - 0.6), 1.6, 18.0 * (dice.roll() - 0.5));
            let way = Vec3::new(0.5 * (dice.roll() - 0.5), 1.0, 0.5 * (dice.roll() - 0.5));
            if self.near(from).0 < 0.3 {
                continue;
            }
            if let Some(at) = self.hit(from, way.normalize()) {
                self.stars.push(Star {
                    at: at + self.near(at).1 * 0.05,
                    size: 0.35 + 0.65 * dice.roll() * dice.roll(),
                });
            }
        }
        if self.country == Country::Sour {
            // Between floor and wall, where it is narrow.
            let mid = Vec3::new(9.5, 2.0, -4.5);
            let mut ends = Vec::new();
            for _ in 0..90 {
                let a = TAU * dice.roll();
                let y = 1.6 * (dice.roll() - 0.5);
                let from = mid + Vec3::new(a.cos(), y * 0.4, a.sin()) * 0.4;
                let way = Vec3::new(a.cos(), y, a.sin()).normalize();
                if let Some(p) = self.hit(from, way).filter(|p| p.distance(mid) < 6.5) {
                    ends.push(p);
                }
            }
            for (n, p) in ends.iter().enumerate() {
                let inner = mid + (*p - mid) * 0.12 * dice.roll();
                self.threads.push([*p, inner]);
                // And across, from one to the next.
                let q = ends[(n * 7 + 3) % ends.len()];
                let t = 0.25 + 0.6 * dice.roll();
                if q.distance(*p) < 5.0 {
                    self.threads.push([mid.lerp(*p, t), mid.lerp(q, t)]);
                }
            }
            self.web = Some(mid);
        }
    }

    /// Rock like a sponge: many small holes, fewer large ones.
    fn nests(&mut self, crawl: Vec<Vec3>, dice: &mut Dice) {
        let (from, way) = match crawl.first() {
            Some(p) => (*p + Vec3::new(-1.6, 0.6, -1.4), Vec3::new(0.75, 0.25, 0.60)),
            None => (Vec3::new(9.0, 1.8, 3.0), Vec3::new(0.55, 0.10, 0.80)),
        };
        let Some(at) = self.hit(from, way.normalize()) else {
            return;
        };
        let at = self.settled(at);
        let up = self.near(at).1;
        let mut pores: Vec<Pore> = Vec::new();
        let den = crawl.get(crawl.len() / 2).copied();
        for n in 0..1100 {
            // Half of them open to the hall, half to the hollow.
            let inside = den.filter(|_| n % 2 == 0);
            let (a, y) = (TAU * dice.roll(), 2.0 * dice.roll() - 1.0);
            let r = (1.0 - y * y).sqrt();
            let way = Vec3::new(r * a.cos(), y, r * a.sin());
            let from = match inside {
                Some(den) => den,
                None => at + up * 1.3,
            };
            let Some(p) = self.hit(from, way) else {
                continue;
            };
            let p = self.settled(p);
            // They are thickest where water ran, and gone a few steps on.
            let far = p.distance(at) / 2.6;
            if inside.is_none() && dice.roll() < far * far {
                continue;
            }
            let half = 0.011 / (0.06 + 0.94 * dice.roll()).powf(0.85);
            let apart = |o: &Pore| o.at.distance(p) > (o.half + half) * 1.15;
            if pores.iter().all(apart) {
                let up = self.near(p).1;
                pores.push(Pore { at: p, up, half });
            }
        }
        self.nest = Some(Nest {
            at,
            up,
            pores,
            crawl: (!crawl.is_empty()).then_some(crawl),
        });
    }

    /// The light of all the stars of its roof, worked out once: they never
    /// move. Each goes by the square of how far it is, and none stops short.
    fn shines(&mut self) {
        // As large as a glow is: nearer than that it grows no brighter.
        const WIDE: f32 = 0.12;
        self.starlight = vec![[0.0; 4]; self.field.len()];
        for i in 0..MANY[0] {
            for j in 0..MANY[1] {
                for k in 0..MANY[2] {
                    let n = index(i, j, k);
                    if self.field[n] < -1.0 {
                        continue;
                    }
                    let p = self.place(i, j, k);
                    let (mut all, mut from) = (0.0, Vec3::ZERO);
                    for s in &self.stars {
                        let d = s.at - p;
                        let far = d.length_squared() + WIDE;
                        let much = s.size / far;
                        all += much;
                        from += d * (much / far.sqrt());
                    }
                    self.starlight[n] = [all, from.x, from.y, from.z];
                }
            }
        }
    }

    /// One of the places its field is known at.
    fn place(&self, i: usize, j: usize, k: usize) -> Vec3 {
        (LOW + Vec3::new(i as f32, j as f32, k as f32) * CELL) * self.wide
    }

    /// That light at a place: how much from all round, and from where.
    pub fn starlit(&self, p: Vec3) -> (f32, Vec3) {
        if self.starlight.is_empty() {
            return (0.0, Vec3::ZERO);
        }
        let top = Vec3::from(MANY.map(|m| m as f32)) - 1.001;
        let c = ((p - LOW * self.wide) / (CELL * self.wide)).clamp(Vec3::ZERO, top);
        let (i, j, k) = (c.x as usize, c.y as usize, c.z as usize);
        let t = c - c.floor();
        let mut sum = [0.0f32; 4];
        for n in 0..8 {
            let (a, b, c) = (n & 1, n >> 1 & 1, n >> 2);
            let part = |on: usize, t: f32| if on == 1 { t } else { 1.0 - t };
            let much = part(a, t.x) * part(b, t.y) * part(c, t.z);
            let of = self.starlight[index(i + a, j + b, k + c)];
            sum.iter_mut().zip(of).for_each(|(s, v)| *s += v * much);
        }
        (sum[0], Vec3::new(sum[1], sum[2], sum[3]))
    }

    /// And on rock that looks that way.
    fn falls_on(&self, p: Vec3, n: Vec3) -> f32 {
        let (all, from) = self.starlit(p + n * 0.15);
        0.22 * all + 0.78 * from.dot(n).max(0.0)
    }

    /// How far off the nearest rock is; below nought, it is in it.
    pub fn off(&self, p: Vec3) -> f32 {
        let q = (p - LOW * self.wide) / (CELL * self.wide);
        let top = Vec3::new(MANY[0] as f32, MANY[1] as f32, MANY[2] as f32) - 1.001;
        let c = q.clamp(Vec3::ZERO, top);
        let (i, j, k) = (c.x as usize, c.y as usize, c.z as usize);
        let t = c - c.floor();
        let at = |a: usize, b: usize, c: usize| self.field[index(i + a, j + b, k + c)];
        let along = |b, c| mix(at(0, b, c), at(1, b, c), t.x);
        mix(
            mix(along(0, 0), along(1, 0), t.y),
            mix(along(0, 1), along(1, 1), t.y),
            t.z,
        )
    }

    /// That, and which way is off it.
    pub fn near(&self, p: Vec3) -> (f32, Vec3) {
        const H: f32 = 0.30;
        let by = |d: Vec3| self.off(p + d * H) - self.off(p - d * H);
        let n = Vec3::new(by(Vec3::X), by(Vec3::Y), by(Vec3::Z));
        (self.off(p), n.normalize_or(Vec3::Y))
    }

    /// The rock nearest to a place.
    pub fn settled(&self, mut p: Vec3) -> Vec3 {
        for _ in 0..3 {
            let (d, n) = self.near(p);
            p -= n * d;
        }
        p
    }

    /// Where one that goes straight on comes to rock.
    pub fn hit(&self, from: Vec3, way: Vec3) -> Option<Vec3> {
        let mut p = from;
        for _ in 0..80 {
            let d = self.off(p);
            if d < 0.03 {
                return Some(p);
            }
            p += way * (d * 0.8).clamp(0.03, 1.0);
        }
        None
    }

    pub fn floor_under(&self, p: Vec3) -> Vec3 {
        self.hit(p, Vec3::NEG_Y).unwrap_or(p)
    }

    /// Where the thickest stone hangs from the roof: the place of its root and
    /// half how wide it is there. A stone is known by rock beside which there
    /// is air all round, right under the roof.
    pub fn roof_stone(&self) -> Option<(Vec3, f32)> {
        let mut best: Option<(Vec3, f32)> = None;
        for i in 4..MANY[0] - 4 {
            for k in 4..MANY[2] - 4 {
                let p = self.place(i, 0, k);
                for y in 0..14 {
                    let p = p.with_y(self.level.max(0.0) + 1.6 + 0.35 * y as f32);
                    if self.off(p) > -0.05 {
                        continue;
                    }
                    // From within, so many ways out, all of them short.
                    let out = |a: f32, high: f32| {
                        let way = Vec3::new(a.cos(), 0.0, a.sin());
                        (1..10)
                            .map(|n| n as f32 * 0.14)
                            .find(|r| self.off(p + Vec3::Y * high + way * *r) > 0.03)
                    };
                    let ring = |high: f32| -> Option<f32> {
                        let all: Option<Vec<f32>> =
                            (0..8).map(|n| out(n as f32 / 8.0 * TAU, high)).collect();
                        let all = all?;
                        let (lo, hi) = (
                            all.iter().copied().fold(f32::MAX, f32::min),
                            all.iter().copied().fold(0.0, f32::max),
                        );
                        (hi < 2.2 * lo + 0.15).then(|| all.iter().sum::<f32>() / 8.0)
                    };
                    let Some(half) = ring(0.0) else {
                        continue;
                    };
                    // Wider above, and air some way below it.
                    let hangs =
                        ring(0.5).is_none_or(|h| h > half) && self.off(p + Vec3::Y * 1.6) < 0.1;
                    let better = best.is_none_or(|(b, h)| half + 0.10 * p.y > h + 0.10 * b.y);
                    if hangs && (0.16..0.60).contains(&half) && better {
                        best = Some((p, half));
                    }
                }
            }
        }
        best
    }

    /// Any place on the floor.
    pub(super) fn somewhere_low(&self, dice: &mut Dice) -> Vec3 {
        for _ in 0..30 {
            let from =
                Vec3::new(32.0 * (dice.roll() - 0.5), 1.8, 21.0 * (dice.roll() - 0.5)) * self.wide;
            if self.off(from) > 0.5 {
                return self.floor_under(from);
            }
        }
        self.floor_under(Vec3::new(0.0, 1.8, 0.0))
    }

    /// And any place in the air.
    pub(super) fn somewhere_high(&self, dice: &mut Dice) -> Vec3 {
        for _ in 0..30 {
            let p = Vec3::new(
                28.0 * (dice.roll() - 0.5),
                1.2 + 4.0 * dice.roll(),
                18.0 * (dice.roll() - 0.5),
            ) * self.wide;
            if self.off(p) > 1.0 {
                return p;
            }
        }
        Vec3::new(0.0, 2.5, 0.0)
    }

    /// Any place in its water, if there is enough of it to swim in.
    pub(super) fn somewhere_wet(&self, dice: &mut Dice) -> Option<Vec3> {
        for _ in 0..60 {
            let p = Vec3::new(
                // (The stage has its water on one side, a real room in the middle.)
                (-17.0 + if self.real { 34.0 } else { 16.0 } * dice.roll()) * self.wide,
                self.level - 0.15 - 1.2 * dice.roll(),
                18.0 * (dice.roll() - 0.5) * self.wide,
            );
            if self.off(p) > 0.16 {
                return Some(p);
            }
        }
        None
    }

    /// Places on top of rocks that stand out of its water by themselves: flat,
    /// low enough to be climbed, and with water all round. Whatever is joined
    /// to the shore is not one.
    pub fn isles(&self) -> Vec<Vec3> {
        let (wide, deep) = (MANY[0], MANY[2]);
        let at = |n: usize| self.place(n / deep, 0, n % deep).with_y(self.level + 0.02);
        let dry: Vec<bool> = (0..wide * deep).map(|n| self.off(at(n)) < 0.0).collect();
        let mut seen = vec![false; dry.len()];
        let mut out = Vec::new();
        for from in 0..dry.len() {
            if !dry[from] || seen[from] {
                continue;
            }
            // All that hangs together with it.
            let (mut land, mut next) = (vec![from], 0);
            seen[from] = true;
            while let Some(n) = land.get(next).copied() {
                next += 1;
                let (i, k) = (n / deep, n % deep);
                for (a, b) in [
                    (i.wrapping_sub(1), k),
                    (i + 1, k),
                    (i, k.wrapping_sub(1)),
                    (i, k + 1),
                ] {
                    if a < wide && b < deep && dry[a * deep + b] && !seen[a * deep + b] {
                        seen[a * deep + b] = true;
                        land.push(a * deep + b);
                    }
                }
            }
            if land.len() > 60 {
                continue;
            }
            out.extend(land.into_iter().filter_map(|n| {
                let top = self.floor_under(at(n) + Vec3::Y * 1.2);
                let flat = self.near(top + Vec3::Y * 0.05).1.y > 0.80;
                let open = self.off(top + Vec3::Y * 0.6) > 0.35;
                let low = (0.04..0.60).contains(&(top.y - self.level));
                (flat && open && low).then_some(top)
            }));
        }
        out
    }

    /// The hall as faces: of every corner where it is, its colour, and how
    /// much light it gives.
    /// How far off the rock is at each place it is known at, and how many
    /// places there are along x, y and z; z changes first. The first lies at
    /// the lowest corner, and each half a metre from the next.
    pub fn known(&self) -> (&[f32], [usize; 3], Vec3) {
        (&self.field, MANY, LOW)
    }

    /// How many corners of `faces` are rock: what follows stands on it.
    pub fn rock_corners(&self) -> usize {
        let mut out = Vec::new();
        self.rock(&mut out);
        out.len()
    }

    pub fn faces(&self) -> Vec<[f32; 7]> {
        let mut out = Vec::new();
        self.rock(&mut out);
        self.standing(&mut out);
        out
    }

    /// Its rock is drawn from places twice as close as those the field is
    /// known at, so that what walks by the field walks on what is seen.
    fn rock(&self, out: &mut Vec<[f32; 7]>) {
        const STEP: f32 = CELL / 2.0;
        let many = MANY.map(|m| m * 2 - 1);
        let index = |i: usize, j: usize, k: usize| (i * many[1] + j) * many[2] + k;
        let at =
            |i: usize, j: usize, k: usize| LOW + Vec3::new(i as f32, j as f32, k as f32) * STEP;
        let mut field = vec![0.0f32; many.iter().product()];
        for i in 0..many[0] {
            for j in 0..many[1] {
                for k in 0..many[2] {
                    field[index(i, j, k)] = self.off(at(i, j, k));
                }
            }
        }
        // One corner in every cell the skin of the rock goes through.
        let mut corners = vec![None::<Vec3>; field.len()];
        for i in 0..many[0] - 1 {
            for j in 0..many[1] - 1 {
                for k in 0..many[2] - 1 {
                    let one = field[index(i, j, k)];
                    if one.abs() > 2.0 {
                        continue;
                    }
                    let (mut sum, mut cuts) = (Vec3::ZERO, 0.0);
                    for axis in 0..3 {
                        for (u, v) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                            let mut a = [i, j, k];
                            a[(axis + 1) % 3] += u;
                            a[(axis + 2) % 3] += v;
                            let mut b = a;
                            b[axis] += 1;
                            let da = field[index(a[0], a[1], a[2])];
                            let db = field[index(b[0], b[1], b[2])];
                            if (da > 0.0) != (db > 0.0) {
                                let t = da / (da - db);
                                sum += at(a[0], a[1], a[2]).lerp(at(b[0], b[1], b[2]), t);
                                cuts += 1.0;
                            }
                        }
                    }
                    if cuts > 0.0 {
                        corners[index(i, j, k)] = Some(sum / cuts);
                    }
                }
            }
        }
        for i in 1..many[0] - 1 {
            for j in 1..many[1] - 1 {
                for k in 1..many[2] - 1 {
                    let here = field[index(i, j, k)] > 0.0;
                    for axis in 0..3 {
                        let mut b = [i, j, k];
                        b[axis] += 1;
                        if (field[index(b[0], b[1], b[2])] > 0.0) == here {
                            continue;
                        }
                        let ring = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(u, v)| {
                            let mut c = [i, j, k];
                            c[(axis + 1) % 3] -= u;
                            c[(axis + 2) % 3] -= v;
                            corners[index(c[0], c[1], c[2])]
                        });
                        let [Some(a), Some(b), Some(c), Some(d)] = ring else {
                            continue;
                        };
                        // Seen from where the air is.
                        let q = if here {
                            [a, c, b, a, d, c]
                        } else {
                            [a, b, c, a, c, d]
                        };
                        for t in q.chunks_exact(3) {
                            let mid = (t[0] + t[1] + t[2]) / 3.0;
                            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y);
                            let ink = self.ink(mid, n);
                            // (Below nought: light that falls on it, and not its own.)
                            let lit = |p: Vec3| {
                                if self.stars.is_empty() {
                                    0.0
                                } else {
                                    -self.falls_on(p, self.near(p).1)
                                }
                            };
                            let corner = |p: &Vec3| [p.x, p.y, p.z, ink.x, ink.y, ink.z, lit(*p)];
                            out.extend(t.iter().map(corner));
                        }
                    }
                }
            }
        }
    }

    /// The colour of its rock: two stones, and what lies or grows on them.
    fn ink(&self, p: Vec3, n: Vec3) -> Vec3 {
        let c = |r: f32, g: f32, b: f32| Vec3::new(r, g, b);
        let (rock, other, crust, much) = match self.country {
            Country::Ruins => (
                c(0.110, 0.100, 0.088),
                c(0.075, 0.070, 0.066),
                c(0.050, 0.044, 0.034),
                0.5,
            ),
            Country::Skylight => (
                c(0.115, 0.108, 0.090),
                c(0.080, 0.080, 0.070),
                c(0.045, 0.070, 0.022),
                0.2,
            ),
            Country::IcePocket => (
                c(0.240, 0.300, 0.340),
                c(0.120, 0.160, 0.200),
                c(0.420, 0.460, 0.470),
                0.6,
            ),
            Country::FloodZone => (
                c(0.085, 0.078, 0.062),
                c(0.055, 0.052, 0.046),
                c(0.070, 0.050, 0.030),
                0.7,
            ),
            Country::Sour => (
                c(0.150, 0.135, 0.095),
                c(0.080, 0.070, 0.055),
                c(0.360, 0.300, 0.075),
                0.5,
            ),
            Country::Slime => (
                c(0.090, 0.075, 0.060),
                c(0.055, 0.048, 0.044),
                c(0.170, 0.100, 0.030),
                0.7,
            ),
            Country::HotRoom => (
                c(0.120, 0.062, 0.042),
                c(0.060, 0.036, 0.032),
                c(0.300, 0.230, 0.170),
                0.35,
            ),
            Country::LakeShore => (
                c(0.078, 0.074, 0.072),
                c(0.048, 0.050, 0.056),
                c(0.095, 0.080, 0.060),
                0.4,
            ),
            Country::FungusWood => (
                c(0.085, 0.066, 0.050),
                c(0.055, 0.044, 0.040),
                c(0.075, 0.050, 0.030),
                0.8,
            ),
            Country::Dripstone => (
                c(0.230, 0.180, 0.120),
                c(0.130, 0.095, 0.066),
                c(0.340, 0.290, 0.210),
                0.5,
            ),
            Country::Bare => (
                c(0.090, 0.088, 0.090),
                c(0.060, 0.058, 0.062),
                c(0.100, 0.085, 0.070),
                0.3,
            ),
        };
        let salt = self.seed % 89;
        // Water that ran down it left streaks.
        let runs = cloud(Vec3::new(p.x, p.y * 0.15, p.z), 0.7, 310);
        let ink = rock.lerp(other, smooth(0.35, 0.65, cloud(p, 2.2, 311 + salt)));
        let lies = (0.45 + 0.55 * n.y) * smooth(0.35, 0.65, cloud(p, 1.3, 312 + salt));
        let lies = lies.max(smooth(0.60, 0.75, runs) * 0.8);
        let mut ink = ink.lerp(crust, (lies * much * 1.4).clamp(0.0, 1.0));
        if let Some(day) = self.shaft {
            // Green where the day comes to, and no further.
            let r = (p - day).length();
            ink = ink.lerp(
                c(0.060, 0.120, 0.024),
                0.9 * smooth(7.0, 2.0, r) * (0.4 + 0.6 * n.y.max(0.0)),
            );
        }
        // Wet to a little above the water.
        ink * mix(0.55, 1.0, smooth(self.level + 0.05, self.level + 0.6, p.y))
            * (0.75 + 0.5 * cloud(p, 0.35, 313))
    }

    /// How its rock looks at a place, for whoever wants to look like it.
    pub fn looks(&self, p: Vec3) -> Vec3 {
        self.ink(p, self.near(p).1)
    }

    /// What stands about in it.
    fn standing(&self, out: &mut Vec<[f32; 7]>) {
        let mut dice = Dice(self.seed ^ 0x57a);
        let mut face = |t: [Vec3; 3], ink: Vec3, glow: f32| {
            let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or(Vec3::Y);
            let glow = if glow > 0.0 || self.stars.is_empty() {
                glow
            } else {
                -self.falls_on(t[0], n).max(self.falls_on(t[0], -n))
            };
            out.extend(t.map(|p| [p.x, p.y, p.z, ink.x, ink.y, ink.z, glow]));
        };
        for (n, cap) in self.caps.iter().enumerate() {
            mushroom::draws(cap.sort, cap.at, Vec3::Y, cap.high, n as u64, &mut face);
        }
        // Crystals: of salt where it is hot, of ice where it is cold.
        let (many, ink) = match self.country {
            Country::HotRoom => (46, Vec3::new(0.330, 0.260, 0.190)),
            Country::IcePocket => (90, Vec3::new(0.300, 0.380, 0.430)),
            Country::Sour => (24, Vec3::new(0.380, 0.330, 0.110)),
            _ => (0, Vec3::ZERO),
        };
        for n in 0..many {
            let way = Vec3::new(
                dice.roll() - 0.5,
                if n % 2 == 0 { 0.8 } else { -0.8 },
                dice.roll() - 0.5,
            );
            let from = self.somewhere_high(&mut dice);
            let Some(p) = self.hit(from, way.normalize()) else {
                continue;
            };
            let up = self.near(p).1;
            for _ in 0..4 {
                let lean = Vec3::new(dice.roll() - 0.5, dice.roll() - 0.5, dice.roll() - 0.5);
                let way = (up + lean).normalize_or(up);
                let long = 0.25 + 1.1 * dice.roll() * dice.roll();
                let half = long * 0.13;
                let a = way.any_orthonormal_vector() * half;
                let b = way.cross(a);
                let foot = p + lean * 0.3 - way * 0.1;
                let at = |k: usize, t: f32| {
                    let (s, c) = (k as f32 / 4.0 * TAU).sin_cos();
                    foot + a * c + b * s + way * long * t
                };
                for k in 0..4 {
                    let own = ink * (0.55 + 0.7 * dice.roll());
                    face([at(k, 0.0), at(k, 0.8), at(k + 1, 0.0)], own, 0.0);
                    face([at(k + 1, 0.0), at(k, 0.8), at(k + 1, 0.8)], own, 0.0);
                    face(
                        [at(k, 0.8), foot + way * long, at(k + 1, 0.8)],
                        own * 1.3,
                        0.0,
                    );
                }
            }
        }
        if let Some(nest) = &self.nest {
            let rock = self.looks(nest.at);
            for (n, p) in nest.pores.iter().enumerate() {
                let a = p.up.any_orthonormal_vector();
                let b = p.up.cross(a);
                let at = |k: usize, r: f32, high: f32| {
                    let (s, c) = (k as f32 / 6.0 * TAU).sin_cos();
                    let own = 0.8 + 0.4 * ((n * 7 + k % 6 * 13) % 11) as f32 / 10.0;
                    p.at + (a * c + b * s) * p.half * r * own + p.up * high
                };
                let lip = 0.014 + 0.10 * p.half;
                for k in 0..6 {
                    let (i, j) = (at(k, 0.85, lip), at(k + 1, 0.85, lip));
                    face([p.at + p.up * lip * 0.9, i, j], Vec3::splat(0.0012), 0.0);
                    let (o, q) = (at(k, 1.5, -0.03), at(k + 1, 1.5, -0.03));
                    let own = rock * (0.8 + 0.5 * dice.roll());
                    face([i, o, j], own, 0.0);
                    face([j, o, q], own, 0.0);
                }
            }
        }
        for [a, b] in &self.threads {
            let side = (*b - *a).cross(Vec3::Y).normalize_or(Vec3::X) * 0.007;
            let ink = Vec3::new(0.42, 0.40, 0.34);
            // It hangs through.
            let mid = a.lerp(*b, 0.5) - Vec3::Y * 0.05 * a.distance(*b);
            for (p, q) in [(*a, mid), (mid, *b)] {
                face([p - side, p + side, q + side], ink, 0.02);
                face([p - side, q + side, q - side], ink, 0.02);
            }
        }
    }
}
