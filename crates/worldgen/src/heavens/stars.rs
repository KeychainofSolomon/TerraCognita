//! The stars, each with a place of its own, so that one can find the way by them.
//!
//! The owner: "i want you to simulate the paths of stars so people can navigate
//! by them in our night sky".
//!
//! ## One sky, told twice alike
//!
//! The drawing code (`storybook` in `mood.wgsl`) lays a grid through space about
//! the eye and asks of each cell whether a star lies in it. Here the same cells
//! are asked by the same sums. They are sums of whole numbers, which come out
//! the same on every card and on every processor; so no list has to be handed
//! over, and what is told here of a star is true of the one that is seen.
//! **[`lot`] here and `star_lot` there must stay alike.**
//!
//! ## What moves them
//!
//! Nothing: they stand still, and the planet turns under them, once in a day
//! by the stars ([`Heavens::settings`], `day`), some four minutes sooner than
//! the sun comes round. So every star goes about the pole on a circle of its own,
//! always the same: it rises at the same point of the horizon all year, and comes
//! to the same height; only the hour at which it does so moves on through the year.
//!
//! ## What is chosen
//!
//! A world's sky follows from its seed. Of the skies that it could have, the first is taken
//! in which bright pairs point to both of its poles.
//!
//! The owner: "make the main world have a bright pole star, other worlds are up to
//! chance". So on the main world ([`MAIN`]) one goes on looking until a bright star
//! stands by the north pole as well. On any other there is one as seldom as chance has it,
//! and those who live there steer by the pairs.
//!
//! ## What is left out
//!
//! The axis does not sway (Earth's does, once in 26,000 years), stars have no
//! motion of their own, and the air does not lift those that stand low (by half
//! a degree at the horizon). There are no planets of other orbits yet.

use super::Heavens;
use crate::seed::{Subsystem, derive, mix};
use glam::{DMat3, DVec3};
use std::f64::consts::TAU;

/// Cells to the distance at which the brighter stars lie. (The drawing code has two
/// finer grids besides, for faint ones that nobody could name.) And a half: so the poles
/// lie in the middle of a cell's height, and not at its side.
const DENSE: f64 = 33.5;
/// How many of the cells hold one.
const EMPTY: f32 = 0.78;
/// How bright the faintest are, and by which power they grow rarer: for every step in
/// brightness (2.512 times) there are three times as many.
const LEAST: f64 = 0.19;
const RARER: f64 = -0.84;
/// A star keeps so far from its cell's sides, or part of it would not be drawn.
const CLEAR: f64 = 0.08;
/// The seed of the main world, that the program starts with.
pub const MAIN: u64 = 1;
/// How near its pole the pole star stands, as a sine, and how bright it is at least.
const BY_THE_POLE: f64 = 0.021;
const POLE_STAR: f64 = 4.0;
/// Stars that have a name of their own. (Seamen on Earth use 57.)
const NAMED: usize = 57;
/// Stars that figures are made of.
const IN_FIGURES: usize = 150;

#[derive(Clone, Debug, PartialEq)]
pub struct Star {
    /// Where it stands among the stars: y is the axis on which the planet turns.
    pub towards: DVec3,
    /// 1 is a plain star; the brightest have more than ten.
    pub bright: f64,
    /// From 0, blue-white, to 1, orange.
    pub warm: f64,
    pub name: Option<String>,
    /// Which of the figures it belongs to.
    pub figure: Option<usize>,
}

impl Star {
    /// Degrees that it stands north of the equator of the sky.
    pub fn north(&self) -> f64 {
        self.towards.y.clamp(-1.0, 1.0).asin().to_degrees()
    }

    pub fn colour(&self) -> &'static str {
        match self.warm {
            w if w < 0.25 => "blue-white",
            w if w < 0.75 => "white",
            w if w < 0.88 => "yellow",
            _ => "orange",
        }
    }
}

/// Bright stars that lie together, and the lines that people draw between them.
#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub name: &'static str,
    pub stars: Vec<usize>,
    pub lines: Vec<(usize, usize)>,
}

/// How a pole of the sky is found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Guide {
    /// The star that stands by it, if one does.
    pub star: Option<usize>,
    /// Go from the first of these to the second, and on, so many times as far
    /// again as they are apart: there is the pole, within `off` degrees.
    pub from: usize,
    pub to: usize,
    pub times: f64,
    pub off: f64,
}

/// Before any have been looked for, or if there are none.
const NOBODY: Guide = Guide {
    star: None,
    from: 0,
    to: 0,
    times: 99.0,
    off: 90.0,
};

/// The way of a star over one place, day by day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Course {
    /// Never under the horizon: its lowest and highest, in degrees.
    Always {
        low: f64,
        high: f64,
    },
    Never,
    /// Bearings in degrees from north by east at which it rises and sets, its
    /// highest in degrees, and the share of a turn that it is up.
    Rises {
        at: f64,
        sets: f64,
        high: f64,
        share: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stars {
    /// The number that the drawing code makes the same sky from.
    pub salt: u32,
    /// Brightest first.
    pub all: Vec<Star>,
    pub figures: Vec<Figure>,
    /// The two poles of the sky.
    pub north: Guide,
    pub south: Guide,
}

/// Three numbers from 0 to 1 for a cell, by whole numbers only. As `star_lot` in
/// `mood.wgsl`. (After Jarzynski and Olano, 2020, as `cell_chance` in the clouds.)
fn lot(cell: [i32; 3], salt: u32) -> [f32; 3] {
    let salts = [
        salt.wrapping_mul(747_796_405),
        salt.wrapping_mul(2_891_336_453),
        salt,
    ];
    let mut v: [u32; 3] = std::array::from_fn(|d| {
        (cell[d] as u32)
            .wrapping_add(salts[d])
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223)
    });
    let stir = |v: &mut [u32; 3]| {
        v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2]));
        v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0]));
        v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1]));
    };
    stir(&mut v);
    v = v.map(|x| x ^ (x >> 16));
    stir(&mut v);
    v.map(|x| (x >> 8) as f32 / 16_777_216.0)
}

/// The star in a cell of the first grid, if it holds one that can be seen.
fn star_in(cell: [i32; 3], salt: u32) -> Option<Star> {
    let own = lot(cell, salt.wrapping_mul(8));
    if own[0] < EMPTY {
        return None;
    }
    let lies = lot(cell, salt.wrapping_mul(8) + 1);
    let at = DVec3::from_array(std::array::from_fn(|d| {
        f64::from(cell[d]) + 0.25 + 0.5 * f64::from(lies[d])
    }));
    let towards = at.normalize();
    // Where one sees it, it must lie in this very cell.
    let seen = towards * DENSE;
    let clear = (0..3).all(|d| {
        let part = seen[d] - f64::from(cell[d]);
        (CLEAR..=1.0 - CLEAR).contains(&part)
    });
    clear.then(|| Star {
        towards,
        bright: LEAST * f64::from(own[1]).max(0.004).powf(RARER),
        warm: f64::from(own[2]),
        name: None,
        figure: None,
    })
}

/// What people may see in a handful of stars: things of the sea, the house and the wood.
const SEEN: [&str; 48] = [
    "Keel",
    "Lantern",
    "Kite",
    "Ladle",
    "Heron",
    "Plough",
    "Gate",
    "Hook",
    "Weaver",
    "Stag",
    "Oar",
    "Crown",
    "Serpent",
    "Bell",
    "Hound",
    "Sickle",
    "Anchor",
    "Wheel",
    "Moth",
    "Key",
    "Archer",
    "Raft",
    "Thorn",
    "Hare",
    "Loom",
    "Tower",
    "Fish",
    "Broken Moon",
    "Harp",
    "Ferryman",
    "Snail",
    "Two Sisters",
    "Axe",
    "Swan",
    "Chair",
    "Spider",
    "Bridge",
    "Lizard",
    "Cup",
    "Feather",
    "Old Man",
    "Rudder",
    "Hive",
    "Owl",
    "Needle",
    "Ram",
    "Root",
    "Horn",
];

/// A name that can be called across a deck: two or three beats, none twice.
fn called(seed: u64, had: &mut Vec<String>) -> String {
    const HEADS: [&str; 20] = [
        "Al", "Ber", "Cas", "Dor", "El", "Fen", "Gar", "Hal", "Is", "Jor", "Kel", "Lor", "Mar",
        "Nor", "Or", "Per", "Rig", "Sar", "Tor", "Ves",
    ];
    const MIDS: [&str; 9] = ["a", "e", "i", "o", "ane", "eri", "ila", "ova", "u"];
    const TAILS: [&str; 12] = [
        "bar", "dan", "dra", "la", "mir", "nar", "phe", "ra", "ris", "sa", "vane", "wen",
    ];
    let mut n = seed;
    loop {
        n = mix(n);
        let of = |list: &[&'static str], k: u64| list[(k % list.len() as u64) as usize];
        let name = format!(
            "{}{}{}",
            of(&HEADS, n >> 8),
            of(&MIDS, n >> 24),
            of(&TAILS, n >> 40)
        );
        if !had.contains(&name) {
            had.push(name.clone());
            return name;
        }
    }
}

impl Stars {
    pub fn new(world: u64) -> Self {
        let seed = derive(world, Subsystem::Stars, 0);
        // On the main world: a sky with a bright star by its north pole.
        let by_the_pole = |salt: u32| {
            let top = DENSE as i32;
            (0..24)
                .filter_map(|k| star_in([k % 2 - 1, top - 1 + k / 8, k / 2 % 4 - 2], salt))
                .filter(|s| s.bright >= POLE_STAR && s.towards.y > 0.0)
                .map(|s| s.towards.x.hypot(s.towards.z))
                .fold(f64::MAX, f64::min)
        };
        // Then two that point to it, and two to the other, or one goes on looking.
        let mut best: Option<(f64, Self)> = None;
        for k in 0..40_000u64 {
            let salt = (mix(seed.wrapping_add(k)) >> 44) as u32;
            if world == MAIN && by_the_pole(salt) >= BY_THE_POLE {
                continue;
            }
            let sky = Self::of(salt, seed);
            let worst = (sky.north.off.max(sky.south.off) / 1.5)
                .max(sky.north.times.max(sky.south.times) / 6.0);
            if best.as_ref().is_none_or(|b| worst < b.0) {
                best = Some((worst, sky));
            }
            if worst <= 1.0 {
                break;
            }
        }
        best.map_or_else(|| Self::of(seed as u32 >> 12, seed), |b| b.1)
    }

    /// The sky of a number.
    fn of(salt: u32, seed: u64) -> Self {
        let most = DENSE as i32 + 1;
        let mut all = Vec::new();
        for x in -most..most {
            for y in -most..most {
                for z in -most..most {
                    // (Only those that the ball of the sky goes through.)
                    let far = DVec3::new(f64::from(x), f64::from(y), f64::from(z)) + 0.5;
                    if (far.length() - DENSE).abs() < 1.0 {
                        all.extend(star_in([x, y, z], salt));
                    }
                }
            }
        }
        all.sort_by(|a, b| b.bright.total_cmp(&a.bright));
        let mut had = Vec::new();
        for (k, star) in all.iter_mut().take(NAMED).enumerate() {
            star.name = Some(called(seed ^ (k as u64) << 32, &mut had));
        }
        let mut sky = Self {
            salt,
            north: NOBODY,
            south: NOBODY,
            all,
            figures: Vec::new(),
        };
        sky.draw_figures(seed);
        sky.north = Self::guide(&sky.all, 1.0);
        sky.south = Self::guide(&sky.all, -1.0);
        if let Some(k) = sky.north.star {
            sky.all[k].name = Some("the Nail".into());
        }
        sky
    }

    /// How the pole on one side is found by the brightest there are.
    fn guide(all: &[Star], side: f64) -> Guide {
        let pole = DVec3::Y * side;
        let far = |a: DVec3, b: DVec3| a.angle_between(b).to_degrees();
        let star = (0..all.len().min(400))
            .filter(|k| all[*k].bright >= 1.0 && far(all[*k].towards, pole) < 1.6)
            .min_by(|a, b| far(all[*a].towards, pole).total_cmp(&far(all[*b].towards, pole)));
        // Two bright ones near each other whose line runs by the pole.
        let mut best = (f64::MAX, 0, 0, NOBODY.times, NOBODY.off);
        // (Such as can be told of: with a name, or a place in a figure.)
        let few: Vec<usize> = (0..all.len().min(110))
            .filter(|k| Some(*k) != star && (all[*k].name.is_some() || all[*k].figure.is_some()))
            .collect();
        for &a in &few {
            for &b in &few {
                let (p, q) = (all[a].towards, all[b].towards);
                let (apart, left) = (far(p, q), far(q, pole));
                if !(3.0..=14.0).contains(&apart)
                    || !(10.0..=48.0).contains(&left)
                    || far(p, pole) < left
                {
                    continue;
                }
                // How far the line passes from the pole.
                let off = p.cross(q).normalize().dot(pole).abs().asin().to_degrees();
                let times = left / apart;
                let dim = 3.0 / all[a].bright + 3.0 / all[b].bright;
                let worth = off * 3.0 + 0.4 * times + dim;
                if worth < best.0 {
                    best = (worth, a, b, times, off);
                }
            }
        }
        Guide {
            star,
            from: best.1,
            to: best.2,
            times: best.3,
            off: best.4,
        }
    }

    /// Joins the brightest into figures: from the brightest that is free, always to
    /// the nearest, as the eye goes.
    fn draw_figures(&mut self, seed: u64) {
        let count = self.all.len().min(IN_FIGURES);
        let far = |a: usize, b: usize, all: &[Star]| {
            all[a].towards.angle_between(all[b].towards).to_degrees()
        };
        let mut names: Vec<&'static str> = SEEN.to_vec();
        let mut lot = seed;
        for first in 0..count {
            if self.all[first].figure.is_some() || names.is_empty() {
                continue;
            }
            lot = mix(lot);
            let many = 5 + (lot >> 20) as usize % 4;
            let mut stars = vec![first];
            let mut lines = Vec::new();
            while stars.len() < many {
                let next = (0..count)
                    .filter(|k| self.all[*k].figure.is_none() && !stars.contains(k))
                    .filter(|k| far(first, *k, &self.all) < 26.0)
                    .filter_map(|k| {
                        (stars.iter())
                            .map(|s| (far(*s, k, &self.all), *s, k))
                            .min_by(|a, b| a.0.total_cmp(&b.0))
                    })
                    .filter(|n| n.0 < 15.0)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                let Some((_, from, to)) = next else { break };
                stars.push(to);
                lines.push((from, to));
            }
            if stars.len() < 4 {
                continue;
            }
            let name = names.swap_remove((lot >> 40) as usize % names.len());
            for s in &stars {
                self.all[*s].figure = Some(self.figures.len());
            }
            self.figures.push(Figure { name, stars, lines });
        }
    }

    /// What a star is called: by its own name, or by its place in its figure.
    pub fn name(&self, star: usize) -> String {
        const PLACES: [&str; 8] = [
            "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth",
        ];
        let s = &self.all[star];
        if let Some(name) = &s.name {
            return name.clone();
        }
        let Some(figure) = s.figure.map(|f| &self.figures[f]) else {
            return "a star without a name".into();
        };
        let mut order = figure.stars.clone();
        order.sort_unstable();
        let at = order.iter().position(|k| *k == star).unwrap_or(0);
        format!("the {} of the {}", PLACES[at.min(7)], figure.name)
    }
}

/// Degrees over the horizon, and from north by east, at which a direction is seen from
/// a place.
pub fn seen(up: DVec3, towards: DVec3) -> (f64, f64) {
    let east = DVec3::Y.cross(up).try_normalize().unwrap_or(DVec3::X);
    let north = up.cross(east);
    let high = up.dot(towards).clamp(-1.0, 1.0).asin().to_degrees();
    let bearing = towards.dot(east).atan2(towards.dot(north)).to_degrees();
    (high, bearing.rem_euclid(360.0))
}

/// The way of a star that stands so many degrees north, over a place as far north.
pub fn course(north: f64, latitude: f64) -> Course {
    let (d, l) = (north.to_radians(), latitude.to_radians());
    let high = 90.0 - (north - latitude).abs();
    let low = (north + latitude).abs() - 90.0;
    // The angle about the pole from its highest to where it sets.
    let half = -(l.tan() * d.tan());
    if half <= -1.0 {
        return Course::Always { low, high };
    }
    if half >= 1.0 {
        return Course::Never;
    }
    let at = (d.sin() / l.cos()).clamp(-1.0, 1.0).acos().to_degrees();
    Course::Rises {
        at,
        sets: 360.0 - at,
        high,
        share: half.acos() * 2.0 / TAU,
    }
}

/// Where one stands, by the heights of three stars or more over the horizon: each is told
/// by the direction in which it stands at that moment, in the planet's frame, and
/// the degrees that were measured. Nothing if they stand too much in one line.
///
/// A height says on which circle of the ground one is, round the point over which the star
/// stands. The plane of that circle is `up · star = sin(height)`; three planes
/// meet in a point.
pub fn place_by(sights: &[(DVec3, f64)]) -> Option<DVec3> {
    let mut sum = DMat3::ZERO;
    let mut told = DVec3::ZERO;
    for (star, high) in sights {
        sum += DMat3::from_cols(*star * star.x, *star * star.y, *star * star.z);
        told += *star * high.to_radians().sin();
    }
    if sights.len() < 3 || sum.determinant().abs() < 1.0e-4 {
        return None;
    }
    (sum.inverse() * told).try_normalize()
}

impl Heavens {
    /// The direction in which a star stands at a moment, in the planet's frame.
    pub fn star_at(&self, star: &Star, clock: f64) -> DVec3 {
        super::turn_y(star.towards, -self.turned(clock))
    }

    /// Seconds from a moment until a star next rises over a place; nothing if it never
    /// does, or never sets.
    pub fn next_rise(&self, star: &Star, up: DVec3, clock: f64) -> Option<f64> {
        let latitude = up.y.clamp(-1.0, 1.0).asin().to_degrees();
        let Course::Rises { share, .. } = course(star.north(), latitude) else {
            return None;
        };
        let now = self.star_at(star, clock);
        // How far it is past its highest, as a share of a turn. (It goes from east to
        // west: against the way in which angles grow.)
        let past = (super::azimuth(up) - super::azimuth(now)) / TAU;
        Some((1.0 - 0.5 * share - past).rem_euclid(1.0) * self.settings.day)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heavens::tests::like_ours;

    fn heavens() -> Heavens {
        Heavens::new(like_ours(), DVec3::new(0.62, 0.24, 0.75))
    }

    fn places() -> [DVec3; 5] {
        [
            DVec3::new(0.3, 0.1, 0.9),
            DVec3::new(-0.6, 0.62, 0.5),
            DVec3::new(0.4, -0.55, -0.7),
            DVec3::new(0.9, 0.0, -0.2),
            DVec3::new(-0.1, 0.93, 0.2),
        ]
        .map(DVec3::normalize)
    }

    /// Every world has a sky of its own, always the same, and two stars that point to
    /// each pole; the main one a bright star by its north pole, the others by chance.
    #[test]
    fn every_world_has_a_sky_that_can_be_steered_by() {
        let one = Stars::new(MAIN);
        assert_eq!(one, Stars::new(MAIN));
        let nail = &one.all[one.north.star.expect("a star by the pole")];
        assert!(nail.north() > 88.7 && nail.bright >= POLE_STAR, "{nail:?}");
        let mut by_chance = 0;
        for world in 1..=60u64 {
            let sky = Stars::new(world);
            by_chance += usize::from(world != MAIN && sky.north.star.is_some());
            let nail = sky.north.star.map_or("no star by the pole".into(), |k| {
                let off = 90.0 - sky.all[k].north();
                format!(
                    "the Nail {off:.2} degrees off, number {} in brightness",
                    k + 1
                )
            });
            let told = |g: Guide| {
                let (a, b) = (sky.name(g.from), sky.name(g.to));
                format!("{a} and {b}, {:.1} times, {:.1} off", g.times, g.off)
            };
            println!(
                "world {world}: {} stars, {} figures; {nail}; north by {}; south by {}",
                sky.all.len(),
                sky.figures.len(),
                told(sky.north),
                told(sky.south)
            );
            for g in [sky.north, sky.south] {
                assert!(g.from != g.to && g.off <= 1.5 && g.times <= 6.0, "{g:?}");
            }
            assert!(sky.figures.len() >= 12);
            assert!((1200..3500).contains(&sky.all.len()));
            assert!(world == 1 || sky.salt != one.salt);
            // For each step in brightness some three times as many.
            let over = |b: f64| sky.all.iter().filter(|s| s.bright > b).count() as f64;
            let grows = over(0.5) / over(0.5 * 2.512);
            assert!((2.2..4.0).contains(&grows), "{grows}");
        }
        println!("{by_chance} of 59 other worlds have a star by the north pole");
        assert!(by_chance < 40);
    }

    /// Names are one's own, and lines join stars of one figure.
    #[test]
    fn figures_are_whole() {
        let sky = Stars::new(1);
        let mut names: Vec<String> = (0..NAMED).map(|k| sky.name(k)).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), NAMED);
        for (n, f) in sky.figures.iter().enumerate() {
            assert_eq!(f.lines.len() + 1, f.stars.len());
            assert!(f.stars.iter().all(|s| sky.all[*s].figure == Some(n)));
        }
    }

    /// The pole star stands as high as one is north, all night; and the course that is
    /// told of a star is the one it goes.
    #[test]
    fn stars_go_the_way_that_is_told() {
        let h = heavens();
        let day = h.settings.day;
        for up in places() {
            let latitude = up.y.asin().to_degrees();
            let nail = &h.stars.all[h.stars.north.star.expect("a pole star")];
            for k in 0..24 {
                let (high, _) = seen(up, h.star_at(nail, f64::from(k) * day / 24.0));
                assert!((high - latitude).abs() < 1.3, "{high} at {latitude}");
            }
            for star in h.stars.all.iter().take(60) {
                let steps = 7200;
                let highs: Vec<(f64, f64)> = (0..steps)
                    .map(|k| seen(up, h.star_at(star, f64::from(k) * day / f64::from(steps))))
                    .collect();
                let most = highs.iter().map(|h| h.0).fold(f64::MIN, f64::max);
                let least = highs.iter().map(|h| h.0).fold(f64::MAX, f64::min);
                match course(star.north(), latitude) {
                    Course::Never => assert!(most < 0.05),
                    Course::Always { low, high } => {
                        assert!((least - low).abs() < 0.05 && (most - high).abs() < 0.05);
                    }
                    Course::Rises {
                        at,
                        sets,
                        high,
                        share,
                    } => {
                        assert!((most - high).abs() < 0.05);
                        let up_for = highs.iter().filter(|h| h.0 > 0.0).count() as f64;
                        assert!((up_for / f64::from(steps) - share).abs() < 0.002);
                        let turn = |a: f64, b: f64| (a - b + 180.0).rem_euclid(360.0) - 180.0;
                        for k in 0..highs.len() {
                            let (a, b) = (highs[k], highs[(k + 1) % highs.len()]);
                            // (Where it hardly goes up at all the point is not sharp.)
                            let sharp = if most > 4.0 && least < -4.0 { 0.6 } else { 8.0 };
                            if a.0 < 0.0 && b.0 >= 0.0 {
                                assert!(turn(b.1, at).abs() < sharp, "{} {at}", b.1);
                            } else if a.0 >= 0.0 && b.0 < 0.0 {
                                assert!(turn(b.1, sets).abs() < sharp, "{} {sets}", b.1);
                            }
                        }
                        // And it rises when it is said to.
                        let wait = h.next_rise(star, up, 5000.0).expect("it rises");
                        let (then, _) = seen(up, h.star_at(star, 5000.0 + wait));
                        let (after, _) = seen(up, h.star_at(star, 5060.0 + wait));
                        assert!(then.abs() < 0.05 && after > then, "{then} {after}");
                    }
                }
            }
        }
    }

    /// The stars and the sun keep to one turning: a star that stands by the sun now stands
    /// by it again a year on, and half a turn off after half a year.
    #[test]
    fn stars_come_round_with_the_year() {
        let h = heavens();
        let sun = h.sun_at(0.0);
        let near = (h.stars.all.iter())
            .max_by(|a, b| {
                let to = |s: &Star| h.star_at(s, 0.0).dot(sun);
                to(a).total_cmp(&to(b))
            })
            .expect("stars");
        let off = |clock: f64| {
            h.star_at(near, clock)
                .angle_between(h.sun_at(clock))
                .to_degrees()
        };
        assert!(off(0.0) < 6.0 && off(h.year()) < 6.0);
        assert!(off(0.5 * h.year()) > 120.0);
    }

    /// Whoever measures the heights of a few stars finds where he stands.
    #[test]
    fn a_place_is_found_by_the_heights_of_stars() {
        let h = heavens();
        for (n, up) in places().into_iter().enumerate() {
            let clock = 40_000.0 * n as f64;
            let sights: Vec<(DVec3, f64)> = (h.stars.all.iter().take(NAMED))
                .map(|s| h.star_at(s, clock))
                .map(|s| (s, seen(up, s).0))
                .filter(|s| s.1 > 15.0)
                .take(5)
                .collect();
            let found = place_by(&sights).expect("a place");
            assert!(found.distance(up) * 6_371_000.0 < 1.0);
            // Measured to a tenth of a degree, one is some tens of kilometres off.
            let rough: Vec<(DVec3, f64)> = (sights.iter().enumerate())
                .map(|(k, s)| (s.0, s.1 + if k % 2 == 0 { 0.1 } else { -0.1 }))
                .collect();
            let off = place_by(&rough).expect("a place").distance(up) * 6371.0;
            println!(
                "{} stars, a tenth of a degree out: {off:.0} km off",
                rough.len()
            );
            assert!(off < 60.0, "{off}");
        }
    }
}
