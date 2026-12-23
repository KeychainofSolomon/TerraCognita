//! Sun, the broken moon and tides.
//!
//! Everything here follows from a few settings and the time. The moon was
//! struck by a giant laser long ago. What that did is worked out once, in
//! [`Heavens::new`]:
//!
//! 1. Part of the beam boils rock away. Energy and beam width give the pit
//!    and the mass lost. The vapour leaves like the exhaust of a rocket; its
//!    recoil changes the moon's velocity, and that gives a new orbit (Kepler).
//! 2. The rest of the beam runs through the moon as a shock. If it exceeds
//!    the energy that holds the moon together, the moon breaks. The pieces are
//!    the cells around a few points inside it, cut out of the sphere.
//! 3. The largest pieces stay together: they share the orbit and circle the
//!    largest of them, each turning the same face to it, as close companions do.
//! 4. The others left with a speed of their own, and follow their own orbits.
//!
//! Directions use the planet's own frame: the y axis is its axis of spin.

pub mod air;
pub mod sun;

use crate::seed::{Subsystem, derive, mix};
use glam::{DMat3, DQuat, DVec3};
use std::f64::consts::{PI, TAU};

const G: f64 = 6.674_30e-11;
/// Energy to heat and boil a kilogram of rock, in joules.
const BOILING_ROCK: f64 = 1.6e7;
/// Share of the beam that boils rock out of the pit. The rest becomes a shock.
const PLUME_SHARE: f64 = 0.3;
/// Share of the energy left after breaking the moon that became motion of the
/// pieces. Nearly all of it ended as heat. Chosen, not derived.
const MOTION_SHARE: f64 = 5.0e-4;
/// Small pieces besides the large ones.
const SHARDS: usize = 3;
pub const MAX_PIECES: usize = 8;

#[derive(Clone, Copy, Debug)]
pub struct MoonSettings {
    /// Metres.
    pub radius: f64,
    /// Kilograms per cubic metre.
    pub density: f64,
    /// Radius of the round orbit before the strike, in metres.
    pub distance_before: f64,
    /// Average distance today, in metres. The direction of the beam is chosen to give it.
    pub distance_now: f64,
    /// Energy of the beam, in joules.
    pub strike_energy: f64,
    /// Radius at which the beam has faded to about a third, in metres.
    pub beam_width: f64,
    /// Speed at which the vapour left, in metres per second.
    pub plume_speed: f64,
    /// Large pieces the moon breaks into, if the beam is strong enough.
    pub pieces: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub seed: u64,
    /// Seconds for one turn of the planet against the stars.
    pub day: f64,
    /// Seconds for one orbit of the sun.
    pub year: f64,
    /// Tilt of the planet's axis, in radians.
    pub tilt: f64,
    pub planet_radius: f64,
    /// Gravity at the planet's surface, in m/s².
    pub gravity: f64,
    /// Distance of the sun and its radius, in metres, and its mass in kilograms.
    pub sun_distance: f64,
    pub sun_radius: f64,
    pub sun_mass: f64,
    /// 1 is what physics gives.
    pub tide_strength: f64,
    pub moon: MoonSettings,
}

/// What the strike did, for display and tests.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    pub mass_lost: f64,
    /// Share of the moon's mass that was boiled away.
    pub mass_share: f64,
    /// Depth of the pit at its middle, in metres.
    pub pit_depth: f64,
    /// Change of the moon's velocity, in m/s.
    pub kick: f64,
    /// Angle between the beam and the old orbit's axis, in radians.
    pub beam_angle: f64,
    /// Energy that held the moon together, and the energy of the shock, in joules.
    pub binding_energy: f64,
    pub shock_energy: f64,
    pub broken: bool,
    /// Typical speed at which stray pieces left, in m/s.
    pub stray_speed: f64,
    pub semi_major_axis: f64,
    pub eccentricity: f64,
    /// Tilt of the new orbit to the planet's equator, in radians.
    pub inclination: f64,
    pub perigee: f64,
    pub apogee: f64,
    /// Seconds for one orbit.
    pub period: f64,
}

/// A path around the planet.
#[derive(Clone, Copy, Debug)]
pub struct Orbit {
    /// Towards perigee, along the orbit's axis, and the third direction.
    pub axes: [DVec3; 3],
    pub a: f64,
    pub e: f64,
    /// Radians per second, and the angle when the clock reads zero.
    pub mean_motion: f64,
    pub start: f64,
}

impl Orbit {
    /// The orbit that belongs to a position and a velocity.
    fn from_state(position: DVec3, velocity: DVec3, mu: f64) -> Self {
        let h = position.cross(velocity);
        let towards_perigee = velocity.cross(h) / mu - position.normalize();
        let a = 1.0 / (2.0 / position.length() - velocity.length_squared() / mu);
        let w = h.normalize();
        let e = towards_perigee.length();
        let p = if e > 1.0e-9 {
            towards_perigee / e
        } else {
            position.normalize()
        };
        Self {
            axes: [p, w, w.cross(p)],
            a,
            e,
            mean_motion: (mu / a.abs().powi(3)).sqrt(),
            start: 0.0,
        }
    }

    pub fn perigee(&self) -> f64 {
        self.a * (1.0 - self.e)
    }

    pub fn apogee(&self) -> f64 {
        self.a * (1.0 + self.e)
    }

    pub fn period(&self) -> f64 {
        TAU / self.mean_motion
    }

    /// Position at a mean anomaly (the angle that grows evenly with time).
    fn at_anomaly(&self, mean_anomaly: f64) -> DVec3 {
        // Kepler's equation: the angle E with E - e sin E = m.
        let mut x = mean_anomaly + self.e * mean_anomaly.sin();
        for _ in 0..8 {
            x -= (x - self.e * x.sin() - mean_anomaly) / (1.0 - self.e * x.cos());
        }
        let (s, c) = x.sin_cos();
        let [p, _, q] = self.axes;
        p * (self.a * (c - self.e)) + q * (self.a * (1.0 - self.e * self.e).sqrt() * s)
    }

    pub fn at(&self, clock: f64) -> DVec3 {
        self.at_anomaly(self.start + self.mean_motion * clock)
    }
}

/// How a piece moves.
#[derive(Clone, Copy, Debug)]
pub enum Motion {
    /// The largest piece: the middle of the group.
    Core,
    /// Circles the core at `distance`, once per `period`, about `axis` (in the
    /// group's own frame), always turning the same face to it.
    Companion {
        distance: f64,
        period: f64,
        axis: DVec3,
        start: f64,
    },
    /// On an orbit of its own, tumbling about `axis` once per `turn` seconds.
    Stray {
        orbit: Orbit,
        axis: DVec3,
        turn: f64,
        tilt: DQuat,
    },
}

/// One piece of the moon. Places are in the unbroken moon's own frame, in
/// metres from its centre; the beam struck at +z.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    /// The piece is all of the moon that is nearer to this point than to the
    /// others, after taking `weight` off the squared distance.
    pub point: DVec3,
    pub weight: f64,
    pub mass: f64,
    /// Its centre of gravity.
    pub center: DVec3,
    /// Radius of a ball of the same volume.
    pub size: f64,
    /// Distance from its centre of gravity at which its seas settle, or zero
    /// for a piece too small to hold air and water.
    pub sea_level: f64,
    pub motion: Motion,
}

impl Piece {
    pub fn is_stray(&self) -> bool {
        matches!(self.motion, Motion::Stray { .. })
    }
}

/// A piece at one moment, in the planet's frame.
#[derive(Clone, Copy, Debug)]
pub struct PieceNow {
    /// Where the unbroken moon's centre would be for this piece, and how its frame is turned.
    pub origin: DVec3,
    pub turn: DMat3,
    /// Its centre of gravity.
    pub center: DVec3,
    /// The middle of what it belongs to: the group, or itself.
    pub about: DVec3,
}

pub struct Heavens {
    pub settings: Settings,
    pub strike: Strike,
    /// Largest first.
    pub pieces: Vec<Piece>,
    /// The orbit of the group of pieces that stayed together.
    pub orbit: Orbit,
    planet_mass: f64,
    group_mass: f64,
    /// The group's frame when the clock reads zero; it turns once per orbit about `orbit.axes[1]`.
    face: DVec3,
    turn_at_start: f64,
    season_at_start: f64,
}

/// A body that raises a tide.
#[derive(Clone, Copy, Debug)]
pub struct Pull {
    /// Direction from the planet's centre.
    pub towards: DVec3,
    /// Greatest rise of the sea under it, in metres.
    pub height: f64,
}

/// The sky at one moment.
#[derive(Clone, Debug)]
pub struct Sky {
    /// Direction to the sun.
    pub sun: DVec3,
    /// The middle of the group of pieces, in metres from the planet's centre.
    pub moon: DVec3,
    /// In the order of `Heavens::pieces`.
    pub pieces: Vec<PieceNow>,
    /// The axis of the moon's orbit.
    pub orbit_axis: DVec3,
    /// How far the planet has turned against the stars, in radians.
    pub turn: f64,
    /// The group, each stray piece, and the sun last.
    pub pulls: Vec<Pull>,
    /// Lit share of the moon's face, from 0 (new) to 1 (full).
    pub lit: f64,
    /// True while the lit share is growing.
    pub waxing: bool,
}

impl Sky {
    /// Height of the tide in a direction from the planet's centre, in metres.
    pub fn tide(&self, up: DVec3) -> f64 {
        self.pulls
            .iter()
            .map(|p| {
                let c = up.dot(p.towards);
                p.height * (3.0 * c * c - 1.0) * 0.5
            })
            .sum()
    }

    /// The highest the tide can get with these bodies.
    pub fn highest_tide(&self) -> f64 {
        self.pulls.iter().map(|p| p.height).sum()
    }
}

fn turn_y(v: DVec3, angle: f64) -> DVec3 {
    let (s, c) = angle.sin_cos();
    DVec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c)
}

fn azimuth(v: DVec3) -> f64 {
    v.x.atan2(v.z)
}

/// Depth of the pit at a distance from the beam's middle.
pub fn pit(depth: f64, width: f64, from_axis: f64) -> f64 {
    depth * (-(from_axis / width).powi(2)).exp()
}

/// A number from 0 to 1 that belongs to an address.
fn chance(seed: u64, index: u64) -> f64 {
    (mix(seed.wrapping_add(index.wrapping_mul(0x9e37_79b9_7f4a_7c15))) >> 11) as f64
        / (1u64 << 53) as f64
}

/// A direction that belongs to an address, evenly spread over the sphere.
fn direction(seed: u64, index: u64) -> DVec3 {
    let z = 2.0 * chance(seed, index) - 1.0;
    let (s, c) = (TAU * chance(seed, index + 1)).sin_cos();
    let r = (1.0 - z * z).sqrt();
    DVec3::new(r * c, r * s, z)
}

/// Which piece a place in the moon belongs to.
fn owner(points: &[(DVec3, f64)], place: DVec3) -> usize {
    let mut best = (0, f64::MAX);
    for (i, (p, weight)) in points.iter().enumerate() {
        let d = place.distance_squared(*p) - weight;
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

/// The points around which the moon breaks: large pieces, and a few shards
/// near where the beam struck.
fn fracture(seed: u64, radius: f64, large: usize) -> Vec<(DVec3, f64)> {
    // Of many tries, keep the one whose points lie furthest apart, so that no
    // large piece is a sliver.
    let spread = |try_: u64| {
        let points: Vec<DVec3> = (0..large as u64)
            .map(|i| {
                direction(seed, try_ * 64 + i * 4)
                    * radius
                    * (0.30 + 0.30 * chance(seed, try_ * 64 + i * 4 + 2))
            })
            .collect();
        let mut nearest = f64::MAX;
        for (i, a) in points.iter().enumerate() {
            for b in &points[i + 1..] {
                nearest = nearest.min(a.distance(*b));
            }
        }
        (nearest, points)
    };
    let (_, mut points) = (0..48)
        .map(spread)
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .expect("48 tries");
    // Turn the pattern so that the beam's spot lies on a crack between pieces.
    let mut out: Vec<(DVec3, f64)> = points.drain(..).map(|p| (p, 0.0)).collect();
    for i in 0..SHARDS as u64 {
        let from_axis = 0.35 + 0.45 * chance(seed, 9000 + i * 8);
        let (s, c) = (TAU * (i as f64 + chance(seed, 9001 + i * 8)) / SHARDS as f64).sin_cos();
        let d = DVec3::new(from_axis.sin() * c, from_axis.sin() * s, from_axis.cos());
        // The weight keeps a shard small: a chip under the surface.
        let reach = radius * (0.16 + 0.10 * chance(seed, 9002 + i * 8));
        out.push((d * radius * 0.97, -(radius * 0.40).powi(2) + reach * reach));
    }
    out
}

/// Mass (as a share of what is left of the moon) and centre of gravity of
/// every piece, by adding up small cubes. Rock that the beam removed is left out.
fn measure(
    points: &[(DVec3, f64)],
    radius: f64,
    pit_depth: f64,
    beam_width: f64,
) -> Vec<(f64, DVec3)> {
    const N: i32 = 44;
    let mut sums = vec![(0.0, DVec3::ZERO); points.len()];
    let mut all = 0.0;
    for i in 0..N * N * N {
        let cell = DVec3::new(
            f64::from(i % N),
            f64::from(i / N % N),
            f64::from(i / (N * N)),
        );
        let place = ((cell + 0.5) / f64::from(N) * 2.0 - 1.0) * radius;
        let across = place.truncate().length_squared();
        if place.length_squared() > radius * radius
            || place.z
                > (radius * radius - across).sqrt() - pit(pit_depth, beam_width, across.sqrt())
        {
            continue;
        }
        let own = &mut sums[owner(points, place)];
        own.0 += 1.0;
        own.1 += place;
        all += 1.0;
    }
    sums.iter()
        .map(|(n, sum)| (n / all, *sum / f64::max(*n, 1.0)))
        .collect()
}

impl Heavens {
    /// `sun_at_start` is the direction of the sun when the clock reads zero.
    pub fn new(settings: Settings, sun_at_start: DVec3) -> Self {
        let m = settings.moon;
        let seed = derive(settings.seed, Subsystem::Moon, 0);
        let planet_mass = settings.gravity * settings.planet_radius.powi(2) / G;
        let whole = m.density * 4.0 / 3.0 * PI * m.radius.powi(3);

        // 1. The pit. Each kilogram costs the energy to boil it and to throw it out.
        let per_kilogram = BOILING_ROCK + 0.5 * m.plume_speed.powi(2);
        let pit_depth = (PLUME_SHARE * m.strike_energy
            / (PI * m.beam_width.powi(2) * m.density * per_kilogram))
            .min(m.radius * 0.6);
        // Add the pit up in rings around the beam's axis.
        let mut lost = 0.0;
        const RINGS: u32 = 4000;
        for i in 0..RINGS {
            let r = (f64::from(i) + 0.5) / f64::from(RINGS) * m.radius;
            let top = (m.radius * m.radius - r * r).sqrt();
            let deep = pit(pit_depth, m.beam_width, r).min(2.0 * top);
            lost += m.density * deep * TAU * r * m.radius / f64::from(RINGS);
        }
        let left = whole - lost;

        // The recoil and the new orbit. Before the strike: a circle in the
        // plane of the planet's equator, the moon at +x and moving towards -z.
        let mu_before = G * (planet_mass + whole);
        let mu = G * (planet_mass + left);
        let position = DVec3::X * m.distance_before;
        let speed = (mu_before / m.distance_before).sqrt();
        let kick = lost * m.plume_speed / left;
        // The beam pushes against the moon's motion and out of its plane.
        let beam = |angle: f64| DVec3::Z * angle.sin() + DVec3::Y * angle.cos();
        let after = |angle: f64| DVec3::NEG_Z * speed + beam(angle) * kick;
        // The more the beam opposes the motion, the lower the new orbit.
        let (mut low, mut high) = (0.0, PI * 0.5);
        for _ in 0..60 {
            let middle = (low + high) * 0.5;
            if Orbit::from_state(position, after(middle), mu).a > m.distance_now {
                low = middle
            } else {
                high = middle
            }
        }
        let beam_angle = (low + high) * 0.5;
        let mut orbit = Orbit::from_state(position, after(beam_angle), mu);

        // 2. The shock, and whether the moon holds.
        let binding = 0.6 * G * whole * whole / m.radius;
        let shock = (1.0 - PLUME_SHARE) * m.strike_energy;
        let large = (m.pieces as usize).clamp(1, MAX_PIECES - SHARDS);
        let mut points = fracture(seed, m.radius, large);
        let mut parts = measure(&points, m.radius, pit_depth, m.beam_width);
        // Pieces keep the energy that holds each of them together.
        let needed = binding * (1.0 - parts.iter().map(|p| p.0.powf(5.0 / 3.0)).sum::<f64>());
        let broken = large > 1 && shock > needed;
        if !broken {
            points = vec![(DVec3::ZERO, 0.0)];
            parts = measure(&points, m.radius, pit_depth, m.beam_width);
        }
        let mut order: Vec<usize> = (0..points.len()).collect();
        order.sort_by(|a, b| parts[*b].0.total_cmp(&parts[*a].0));

        // 3 and 4. Who stays, and who goes: the smallest of the large pieces
        // and the smallest shard leave.
        let leaving = if !broken {
            0
        } else if large >= 5 {
            2
        } else {
            1
        };
        let is_stray = |rank: usize| {
            broken && ((large - leaving..large).contains(&rank) || rank + 1 == order.len())
        };
        let stray_mass: f64 = (0..order.len())
            .filter(|r| is_stray(*r))
            .map(|r| parts[order[r]].0 * left)
            .sum();
        let group_mass = left - stray_mass;
        let stray_speed = if stray_mass > 0.0 {
            (2.0 * MOTION_SHARE * (shock - needed) / stray_mass).sqrt()
        } else {
            0.0
        };
        // The moon as it lay when it was struck: the spot faced the beam.
        let spot = -beam(beam_angle);
        let across = DVec3::X.cross(spot).normalize();
        let struck = DMat3::from_cols(across, spot.cross(across), spot);
        let mut companions = 0.0;
        let pieces: Vec<Piece> = order
            .iter()
            .enumerate()
            .map(|(rank, &i)| {
                let (share, center) = parts[i];
                let mass = share * left;
                let s = seed.wrapping_add(1000 * (rank as u64 + 1));
                let outward = center.normalize_or(DVec3::Z);
                let motion = if rank == 0 {
                    Motion::Core
                } else if is_stray(rank) {
                    // Small pieces left faster.
                    let mean = stray_mass / (leaving + 1) as f64;
                    let mut speed = (stray_speed * (mean / mass).sqrt()).clamp(20.0, 260.0);
                    let mut own = Orbit::from_state(
                        position,
                        after(beam_angle) + struck * outward * speed,
                        mu,
                    );
                    // Keep it around the planet, and clear of it.
                    for _ in 0..16 {
                        let bound = own.a > 0.0 && own.e < 0.55;
                        if bound
                            && own.perigee() > settings.planet_radius * 12.0
                            && own.apogee() < 9.0e8
                        {
                            break;
                        }
                        speed *= 0.75;
                        own = Orbit::from_state(
                            position,
                            after(beam_angle) + struck * outward * speed,
                            mu,
                        );
                    }
                    own.start = TAU * chance(s, 1);
                    Motion::Stray {
                        orbit: own,
                        axis: direction(s, 2),
                        turn: 3600.0 * (20.0 + 50.0 * chance(s, 4)),
                        tilt: DQuat::from_axis_angle(direction(s, 5), TAU * chance(s, 7)),
                    }
                } else {
                    let distance = m.radius * (2.3 + 1.5 * companions);
                    companions += if share > 0.05 { 1.0 } else { 0.45 };
                    Motion::Companion {
                        distance,
                        period: TAU * (distance.powi(3) / (G * group_mass)).sqrt(),
                        axis: outward.cross(direction(s, 8)).normalize(),
                        start: TAU * chance(s, 10),
                    }
                };
                // The water of a piece settles around its centre of gravity:
                // a little above the lowest ground, outside or on a cut face.
                let to_outside = m.radius - center.length();
                let to_cut = points
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, (p, w))| {
                        let normal = *p - points[i].0;
                        let offset = (p.length_squared() - w - points[i].0.length_squared()
                            + points[i].1)
                            * 0.5;
                        (offset - center.dot(normal)) / normal.length()
                    })
                    .fold(f64::MAX, f64::min);
                let sea_level = if !broken {
                    m.radius
                } else if share > 0.04 {
                    to_outside.max(to_cut.min(m.radius)) + 0.07 * m.radius
                } else {
                    0.0
                };
                Piece {
                    point: points[i].0,
                    weight: points[i].1,
                    mass,
                    center,
                    size: m.radius * share.cbrt(),
                    sea_level,
                    motion,
                }
            })
            .collect();

        let strike = Strike {
            mass_lost: lost,
            mass_share: lost / whole,
            pit_depth,
            kick,
            beam_angle,
            binding_energy: binding,
            shock_energy: shock,
            broken,
            stray_speed,
            semi_major_axis: orbit.a,
            eccentricity: orbit.e,
            inclination: orbit.axes[1].angle_between(DVec3::Y),
            perigee: orbit.perigee(),
            apogee: orbit.apogee(),
            period: orbit.period(),
        };

        // The season and the hour that put the sun where it is asked to be.
        let s = sun_at_start.normalize();
        let season_at_start = (s.y / settings.tilt.sin()).clamp(-1.0, 1.0).asin();
        orbit.start = 0.0;
        let mut heavens = Self {
            settings,
            strike,
            pieces,
            orbit,
            planet_mass,
            group_mass,
            face: -orbit.axes[0],
            turn_at_start: 0.0,
            season_at_start,
        };
        heavens.turn_at_start = azimuth(heavens.sun_among_stars(0.0)) - azimuth(s);
        // Start with a moon well past half, in the evening sky.
        let wanted = 0.78;
        let sun = heavens.sun_among_stars(0.0);
        heavens.orbit.start = (0..720)
            .map(|i| f64::from(i) * TAU / 720.0)
            .min_by(|a, b| {
                let miss = |anomaly: f64| {
                    let moon = heavens.orbit.at_anomaly(anomaly);
                    let lit = (1.0 - moon.normalize().dot(sun)) * 0.5;
                    (lit - wanted).abs() + if sun.cross(moon).y > 0.0 { 0.0 } else { 1.0 }
                };
                miss(*a).total_cmp(&miss(*b))
            })
            .unwrap_or(0.0);
        heavens
    }

    fn sun_among_stars(&self, clock: f64) -> DVec3 {
        let season = self.season_at_start + TAU * clock / self.settings.year;
        let (s, c) = season.sin_cos();
        let (ts, tc) = self.settings.tilt.sin_cos();
        DVec3::new(c, s * ts, -s * tc)
    }

    pub fn group_mass(&self) -> f64 {
        self.group_mass
    }

    /// Angular radius of the sun's disc, in radians.
    pub fn sun_size(&self) -> f64 {
        (self.settings.sun_radius / self.settings.sun_distance).atan()
    }

    /// The sky `clock` seconds after the start.
    pub fn at(&self, clock: f64) -> Sky {
        let turn = self.turn_at_start + TAU * clock / self.settings.day;
        let fixed = |v: DVec3| turn_y(v, -turn);
        let fixed_frame = |q: DQuat| {
            let m = DMat3::from_quat(q);
            DMat3::from_cols(fixed(m.x_axis), fixed(m.y_axis), fixed(m.z_axis))
        };
        let sun = self.sun_among_stars(clock);
        let moon = self.orbit.at(clock);
        // The group turns once per orbit, as the whole moon did. Its frame:
        // the pit is turned towards the planet, somewhat to the side.
        let axis = self.orbit.axes[1];
        let z = (self.face + axis.cross(self.face) * 0.7 + axis * 0.3).normalize();
        let x = axis.cross(z).normalize();
        let base = DQuat::from_axis_angle(axis, self.orbit.start + self.orbit.mean_motion * clock)
            * DQuat::from_mat3(&DMat3::from_cols(x, z.cross(x), z));
        let pieces = self
            .pieces
            .iter()
            .map(|p| {
                let (frame, center, about) = match p.motion {
                    Motion::Core => (base, moon + base * p.center, moon),
                    Motion::Companion {
                        distance,
                        period,
                        axis,
                        start,
                    } => {
                        let frame =
                            base * DQuat::from_axis_angle(axis, start + TAU * clock / period);
                        (
                            frame,
                            moon + frame * (p.center.normalize_or(DVec3::Z) * distance),
                            moon,
                        )
                    }
                    Motion::Stray {
                        orbit,
                        axis,
                        turn,
                        tilt,
                    } => {
                        let at = orbit.at(clock);
                        (
                            DQuat::from_axis_angle(axis, TAU * clock / turn) * tilt,
                            at,
                            at,
                        )
                    }
                };
                PieceNow {
                    origin: fixed(center - frame * p.center),
                    turn: fixed_frame(frame),
                    center: fixed(center),
                    about: fixed(about),
                }
            })
            .collect::<Vec<_>>();
        let pull = |mass: f64, at: DVec3| {
            let r = self.settings.planet_radius;
            Pull {
                towards: at.normalize(),
                height: self.settings.tide_strength * mass / self.planet_mass
                    * (r / at.length()).powi(3)
                    * r,
            }
        };
        let mut pulls = vec![pull(self.group_mass, fixed(moon))];
        for (p, now) in self.pieces.iter().zip(&pieces) {
            if p.is_stray() {
                pulls.push(pull(p.mass, now.center));
            }
        }
        pulls.push(pull(
            self.settings.sun_mass,
            fixed(sun) * self.settings.sun_distance,
        ));
        let lit = |moon: DVec3, sun: DVec3| (1.0 - moon.normalize().dot(sun)) * 0.5;
        let soon = lit(
            self.orbit.at(clock + 600.0),
            self.sun_among_stars(clock + 600.0),
        );
        Sky {
            sun: fixed(sun),
            moon: fixed(moon),
            pieces,
            orbit_axis: fixed(axis),
            turn,
            pulls,
            lit: lit(moon, sun),
            waxing: soon > lit(moon, sun),
        }
    }

    /// Share of the sun's disc that the pieces of the moon leave uncovered,
    /// seen from `place` (metres from the planet's centre). Sun and moon are
    /// taken `size` times larger than they are, as they are drawn, and each
    /// piece as a disc.
    pub fn sun_share(&self, sky: &Sky, place: DVec3, size: f64) -> f64 {
        let sun = self.sun_size() * size;
        self.pieces
            .iter()
            .zip(&sky.pieces)
            .map(|(p, now)| {
                let middle = (now.about - place).normalize();
                let to = now.center - place;
                let far = to.length();
                let along = to.dot(middle) / far;
                let seen = (middle * along + (to / far - middle * along) * size).normalize();
                let apart = (seen - sky.sun).length();
                let disc = p.size / far * size;
                let hidden = ((disc + sun - apart) / (2.0 * disc.min(sun))).clamp(0.0, 1.0);
                1.0 - (disc * disc / (sun * sun)).min(1.0) * hidden * hidden * (3.0 - 2.0 * hidden)
            })
            .product()
    }

    /// The darkest moment of the next eclipse of the sun at `place`, by day,
    /// and the share of the sun left. Looks thirty years ahead.
    pub fn next_sun_eclipse(&self, after: f64, place: DVec3, size: f64) -> Option<(f64, f64)> {
        let up = place.normalize();
        let reach = self.settings.planet_radius / self.strike.perigee
            + (self.settings.moon.radius * 8.0 / self.strike.perigee + self.sun_size()) * size
            + 0.01;
        self.search(
            after,
            |sky| (sky.moon.normalize() - sky.sun).length() < reach,
            |clock| {
                let sky = self.at(clock);
                if sky.sun.dot(up) > 0.05 {
                    self.sun_share(&sky, place, size)
                } else {
                    1.0
                }
            },
            0.6,
        )
    }

    /// The deepest moment of the next eclipse of the moon, and how far the
    /// middle of its pieces then is from the middle of the planet's shadow, in planet radii.
    pub fn next_moon_eclipse(&self, after: f64) -> Option<(f64, f64)> {
        let miss = |sky: &Sky| {
            let behind = -sky.moon.dot(sky.sun);
            if behind < 0.0 {
                return f64::MAX;
            }
            (sky.moon + sky.sun * behind).length() / self.settings.planet_radius
        };
        self.search(
            after,
            |sky| miss(sky) < 2.5,
            |clock| miss(&self.at(clock)),
            0.75,
        )
    }

    /// Steps ahead in time. Where the sky is `near` an eclipse, looks closely
    /// for the lowest `measure`, and is content if that is under `limit`.
    fn search(
        &self,
        after: f64,
        near: impl Fn(&Sky) -> bool,
        measure: impl Fn(f64) -> f64,
        limit: f64,
    ) -> Option<(f64, f64)> {
        const STEP: f64 = 1800.0;
        // Begin outside an eclipse that is going on.
        let mut clock = after + 4.0 * 3600.0;
        let end = after + 30.0 * 365.25 * 86_400.0;
        while clock < end {
            if !near(&self.at(clock)) {
                clock += STEP;
                continue;
            }
            let mut best = (clock, f64::MAX);
            let mut t = clock - STEP;
            while t < clock + 8.0 * 3600.0 {
                let m = measure(t);
                if m < best.1 {
                    best = (t, m);
                }
                t += 30.0;
            }
            if best.1 < limit {
                return Some(best);
            }
            clock += 12.0 * 3600.0;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn like_ours(energy: f64) -> Settings {
        Settings {
            seed: 1,
            day: 86_164.1,
            year: 365.25 * 86_400.0,
            tilt: 23.44f64.to_radians(),
            planet_radius: 6_371_000.0,
            gravity: 9.81,
            sun_distance: 1.496e11,
            sun_radius: 6.957e8,
            sun_mass: 1.989e30,
            tide_strength: 1.0,
            moon: MoonSettings {
                radius: 1_737_400.0,
                density: 3344.0,
                distance_before: 384_400_000.0,
                distance_now: 354_400_000.0,
                strike_energy: energy,
                beam_width: 420_000.0,
                plume_speed: 12_000.0,
                pieces: 4,
            },
        }
    }

    fn heavens() -> Heavens {
        Heavens::new(like_ours(3.0e29), DVec3::new(0.62, 0.24, 0.75))
    }

    #[test]
    fn the_strike_explains_todays_orbit() {
        let h = heavens();
        let s = h.strike;
        println!("{s:#?}");
        println!(
            "period {:.2} days, tilt {:.1}°, beam {:.1}° from the axis",
            s.period / 86_400.0,
            s.inclination.to_degrees(),
            s.beam_angle.to_degrees()
        );
        assert!((s.semi_major_axis / 354_400_000.0 - 1.0).abs() < 1.0e-6);
        // It was struck where it then was; that place is now the far end of its orbit.
        assert!(
            (s.apogee / 384_400_000.0 - 1.0).abs() < 0.01,
            "{}",
            s.apogee
        );
        assert!((0.04..0.15).contains(&s.eccentricity));
        assert!((0.05..0.30).contains(&s.inclination));
        assert!((0.005..0.03).contains(&s.mass_share));
        // The moon's own gravity held it with about 1.2e29 joules.
        assert!(
            (s.binding_energy / 1.24e29 - 1.0).abs() < 0.03,
            "{}",
            s.binding_energy
        );
        assert!(s.broken);
        // A weaker beam leaves a pit in a moon that holds.
        let whole = Heavens::new(like_ours(0.8e29), DVec3::new(0.62, 0.24, 0.75));
        assert!(!whole.strike.broken && whole.pieces.len() == 1);
        assert!((whole.pieces[0].mass / whole.group_mass() - 1.0).abs() < 1.0e-9);
    }

    #[test]
    fn the_pieces_make_up_the_moon() {
        let h = heavens();
        let all: f64 = h.pieces.iter().map(|p| p.mass).sum();
        for p in &h.pieces {
            println!(
                "{:5.1}% of the moon, sea level {:4.0} km, {:?}",
                100.0 * p.mass / all,
                p.sea_level / 1e3,
                p.motion
            );
        }
        assert_eq!(h.pieces.len(), 4 + SHARDS);
        assert!(h.pieces.windows(2).all(|w| w[0].mass >= w[1].mass));
        // Four large pieces carry nearly everything, and none is a sliver.
        assert!(h.pieces[..4].iter().map(|p| p.mass).sum::<f64>() > 0.85 * all);
        assert!(h.pieces[3].mass > 0.06 * all);
        let strays = h.pieces.iter().filter(|p| p.is_stray()).count();
        assert_eq!(strays, 2);
        // Every place in the moon belongs to exactly one piece, so the pieces fit together.
        let points: Vec<_> = h.pieces.iter().map(|p| (p.point, p.weight)).collect();
        for (i, p) in h.pieces.iter().enumerate() {
            if p.mass > 0.02 * all {
                assert_eq!(
                    owner(&points, p.center),
                    i,
                    "a piece's centre of gravity lies in it"
                );
            }
        }
    }

    #[test]
    fn some_stay_together_and_some_go_their_own_way() {
        let h = heavens();
        let radius = h.settings.moon.radius;
        let (mut nearest, mut farthest) =
            (vec![f64::MAX; h.pieces.len()], vec![0.0f64; h.pieces.len()]);
        let mut closest_pair = f64::MAX;
        for i in 0..4000 {
            // A little over a year, in steps of about two hours.
            let sky = h.at(f64::from(i) * 8000.0);
            for (j, now) in sky.pieces.iter().enumerate() {
                let apart = now.center.distance(sky.moon);
                nearest[j] = nearest[j].min(apart);
                farthest[j] = farthest[j].max(apart);
                assert!(
                    now.center.length() > 12.0 * h.settings.planet_radius,
                    "a piece comes too close to the planet"
                );
                // A piece is carried and turned, never stretched.
                assert!((now.turn.determinant() - 1.0).abs() < 1.0e-9);
                assert!((now.origin + now.turn * h.pieces[j].center).distance(now.center) < 1.0);
                for (k, other) in sky.pieces.iter().enumerate().skip(j + 1) {
                    let large = |n: usize| !h.pieces[n].is_stray() && h.pieces[n].sea_level > 0.0;
                    if large(j) && large(k) {
                        closest_pair = closest_pair.min(now.center.distance(other.center));
                    }
                }
            }
        }
        for (j, p) in h.pieces.iter().enumerate() {
            println!(
                "piece {j}: {:.0} to {:.0} km from the middle",
                nearest[j] / 1e3,
                farthest[j] / 1e3
            );
            if p.is_stray() {
                assert!(farthest[j] > 60.0 * radius, "a stray piece drifts away");
                let Motion::Stray { orbit, .. } = p.motion else {
                    unreachable!()
                };
                assert!(orbit.e < 0.55 && orbit.apogee() < 9.0e8);
            } else {
                assert!(farthest[j] < 9.0 * radius, "the group stays together");
            }
        }
        assert!(closest_pair > 0.8 * radius, "{closest_pair}");
    }

    #[test]
    fn the_moon_keeps_to_its_orbit() {
        let h = heavens();
        let s = h.strike;
        let mut area = Vec::new();
        let (mut nearest, mut farthest) = (f64::MAX, 0.0f64);
        for i in 0..2000 {
            let anomaly = f64::from(i) * TAU / 2000.0;
            let p = h.orbit.at_anomaly(anomaly);
            let next = h.orbit.at_anomaly(anomaly + 1.0e-4);
            // Kepler's second law: equal areas in equal times.
            area.push(p.cross(next).length());
            nearest = nearest.min(p.length());
            farthest = farthest.max(p.length());
        }
        assert!(
            (nearest / s.perigee - 1.0).abs() < 1.0e-4
                && (farthest / s.apogee - 1.0).abs() < 1.0e-4
        );
        let (low, high) = area
            .iter()
            .fold((f64::MAX, 0.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
        assert!(high / low < 1.0 + 1.0e-3, "{}", high / low);
    }

    #[test]
    fn days_phases_and_tides_behave() {
        let h = heavens();
        let start = h.at(0.0);
        assert!(
            start.sun.angle_between(DVec3::new(0.62, 0.24, 0.75)) < 0.01,
            "{}",
            start.sun
        );
        assert!((start.lit - 0.78).abs() < 0.05, "{}", start.lit);
        // After one turn of the planet the sun is nearly back; after half a turn, opposite.
        let here = DVec3::new(0.62, 0.0, 0.75).normalize();
        assert!(h.at(43_082.0).sun.dot(here) < -0.8);
        assert!(h.at(86_164.0).sun.dot(here) > 0.9);
        // The sun crosses the sky from east to west.
        let east = DVec3::Y.cross(here).normalize();
        assert!(h.at(-3.0 * 3600.0).sun.dot(east) > h.at(3.0 * 3600.0).sun.dot(east));

        // A month shows every phase.
        let (mut new, mut full) = (1.0f64, 0.0f64);
        for i in 0..3000 {
            let sky = h.at(f64::from(i) * 900.0);
            new = new.min(sky.lit);
            full = full.max(sky.lit);
        }
        assert!(new < 0.03 && full > 0.97, "{new} {full}");

        // The tide: bulges that hold no water in total. Every stray piece adds its own.
        let sky = h.at(0.0);
        assert_eq!(sky.pulls.len(), 1 + 2 + 1);
        let under = sky.tide(sky.moon.normalize());
        println!(
            "tide under the moon {under:.2} m; highest possible {:.2} m",
            sky.highest_tide()
        );
        assert!(under > 0.2 && under < 1.0 && sky.highest_tide() >= under);
        let mut sum = 0.0;
        for i in 0..5000 {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 5000.0;
            let (s, c) = (f64::from(i) * 2.399_963_229_728_653).sin_cos();
            let r = (1.0 - y * y).sqrt();
            sum += sky.tide(DVec3::new(r * c, y, r * s));
        }
        assert!((sum / 5000.0).abs() < 1.0e-3);
    }

    #[test]
    fn eclipses_can_be_found() {
        let h = heavens();
        let place = DVec3::new(0.3, 0.4, 0.86).normalize() * 6_371_000.0;
        let (clock, share) = h
            .next_sun_eclipse(0.0, place, 3.0)
            .expect("an eclipse of the sun");
        println!(
            "sun: after {:.1} days, {:.0}% covered",
            clock / 86_400.0,
            100.0 * (1.0 - share)
        );
        assert!(share < 0.6);
        assert!(h.at(clock).sun.dot(place.normalize()) > 0.05);
        assert!(h.sun_share(&h.at(clock - 3600.0 * 5.0), place, 3.0) > share);
        let (clock, miss) = h.next_moon_eclipse(0.0).expect("an eclipse of the moon");
        println!(
            "moon: after {:.1} days, {miss:.2} planet radii from the middle of the shadow",
            clock / 86_400.0
        );
        assert!(h.at(clock).lit > 0.98);
    }
}
