//! Lava that has flowed: the sheets a volcano's last eruptions left on the
//! ground. See `docs/research/fire-made-ground.md` and `fire-that-flows.md`.
//!
//! A flow is no heap. It is a tongue that took the lowest way, as thick as
//! its melt stands on that slope, with a top that follows the ground and a
//! wall where it stopped. Flow beside flow and flow on flow make steps and
//! shelves.
//!
//! Lava follows the ground as water does, down the steepest way, but it is
//! no river. A river gathers: its branches join. Lava parts: it is thick
//! and stiff, so it rides over what is lower than itself, splits at what is
//! higher, and leaves islands of old ground between its arms; where an arm
//! stalls, a new one breaks out beside it. Those who foretell where lava
//! will go do it with a bundle of steepest ways, each over the ground
//! shaken a little, by about the flow's own thickness. So is it done here.

use crate::field::Field;
use crate::gravity::Pull;
use crate::volcano::{Source, Volcanoes};
use glam::DVec3;

/// How many of a volcano's last eruptions before today have left a flow
/// that still shows.
const LAST: u64 = 12;
/// Years: older flows are under soil and under later ones.
const OLDEST: f64 = 20_000.0;
/// How many of a volcano's coming eruptions are laid ready, and within
/// how many years.
const COMING: u64 = 2;
const AHEAD: f64 = 500.0;
/// Steps of a flow's path.
const STEPS: usize = 24;
/// Rows and columns of the grid that flows are looked up by.
const CELLS: (usize, usize) = (180, 360);

/// One arm of a flow of lava, cold or cooling.
#[derive(Clone, Debug)]
pub struct Flow {
    /// The number of its volcano.
    pub mount: usize,
    /// Years from today when its eruption began: below 0 for one that is
    /// past.
    pub when: f64,
    /// Years from today when lava first came to where this arm starts, and
    /// the years it took or takes to run its length.
    pub starts: f64,
    pub advance: f64,
    /// Parts of silica in a hundred of its melt.
    pub silica: f64,
    /// Metres that it stands thick.
    pub thick: f64,
    /// Its path, as directions from the planet's middle.
    pub path: Vec<DVec3>,
    /// Metres from its middle line to its edge, at each point of the path.
    pub half: Vec<f64>,
    /// Metres along its path from end to end.
    pub long: f64,
    /// Lava that came to rest in a hollow or on level ground and stood
    /// there as a pool, not an arm that ran.
    pub pooled: bool,
    /// For its edge, which is lobed.
    salt: u64,
    middle: DVec3,
    /// How far any of it lies from `middle`, as an angle.
    reach: f64,
}

/// How long, how wide across and how thick a flow of so many cubic metres
/// of a melt lies, on ground of five degrees. Runny melt: thin, narrow and
/// long. Stiff melt: thick, stubby and short. On a world that pulls half
/// as hard the same lava lies twice as thick ([`Pull::lava_lies`]).
pub fn size(volume: f64, silica: f64, pull: Pull) -> (f64, f64, f64) {
    let stiff = ((silica - 50.0) / 20.0).clamp(0.0, 1.0);
    let between = |runny: f64, sticky: f64| {
        libm::exp(libm::log(runny) * (1.0 - stiff) + libm::log(sticky) * stiff)
    };
    let thick = between(4.0, 120.0) * pull.lava_lies();
    // Length against width, and the longest that such a melt gets before
    // its front has cooled.
    let long_for_wide = between(8.0, 1.6);
    let longest = between(40_000.0, 2_200.0);
    let area = volume / thick;
    let mut wide = libm::sqrt(area / long_for_wide);
    let mut long = long_for_wide * wide;
    if long > longest {
        long = longest;
        wide = area / long;
    }
    (long, wide.min(0.6 * long), thick)
}

fn mix(mut h: u64) -> u64 {
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}

fn unit(h: u64) -> f64 {
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// A smooth wandering number from 0 to 1 along a line.
fn wander(x: f64, salt: u64) -> f64 {
    let i = libm::floor(x);
    let f = x - i;
    let at = |k: f64| {
        unit(mix(
            salt ^ (k as i64 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ))
    };
    let u = f * f * (3.0 - 2.0 * f);
    at(i) * (1.0 - u) + at(i + 1.0) * u
}

fn cell_of(direction: DVec3) -> (usize, usize) {
    let row =
        (libm::acos(direction.y.clamp(-1.0, 1.0)) / std::f64::consts::PI * CELLS.0 as f64) as usize;
    let turn = libm::atan2(direction.z, direction.x) / std::f64::consts::TAU + 0.5;
    (
        row.min(CELLS.0 - 1),
        ((turn * CELLS.1 as f64) as usize).min(CELLS.1 - 1),
    )
}

/// An eruption of lava that is still to come, or is going on.
#[derive(Clone, Debug)]
pub struct Coming {
    /// The number of its volcano.
    pub mount: usize,
    /// Where the lava comes out, as a direction from the planet's middle.
    pub vent: DVec3,
    /// Years from today when it begins.
    pub when: f64,
    /// Seconds that it lasts.
    pub lasts: f64,
    /// Cubic metres a second, while it lasts.
    pub rate: f64,
    /// Parts of silica in a hundred of its melt.
    pub silica: f64,
}

/// Every flow of a world that still shows.
#[derive(Clone, Debug, Default)]
pub struct Flows {
    pub flows: Vec<Flow>,
    /// The eruptions to come, which are run as a liquid when their time is
    /// there ([`crate::running`]).
    pub coming: Vec<Coming>,
    cells: Vec<Vec<u32>>,
    radius: f64,
}

impl Flows {
    /// The flows of the volcanoes' last eruptions before today, over the
    /// ground as it is without them. `ground` gives its height in metres
    /// above the sea, with its slope, for points so many metres apart.
    pub fn build(
        volcanoes: &Volcanoes,
        radius: f64,
        pull: Pull,
        ground: impl Fn(DVec3, f64) -> Field + Sync,
    ) -> Self {
        let mut to_lay = Vec::new();
        let mut coming_up = Vec::new();
        for (which, m) in volcanoes.mounts.iter().enumerate() {
            let Some(shape) = volcanoes.shape(which) else {
                continue;
            };
            if m.born >= 0.0 {
                continue;
            }
            let silica = m.silica();
            let next = m.before(0.0);
            // The last ones before today, and the next ones to come.
            let past = (1..=LAST.min(next)).map(|back| next - back);
            let coming = next..next + COMING;
            for number in past.chain(coming) {
                let Some(e) = m.eruption(number) else {
                    continue;
                };
                // What came up as lava, in cubic metres; one sheet holds
                // no more than two cubic kilometres.
                let volume = (e.surfaced * (1.0 - m.ashy()) * 1.0e9).min(2.0e9);
                if volume < 2.0e5 || e.when < -OLDEST || e.when > AHEAD {
                    continue;
                }
                let salt = mix(m.chance(e.number).to_bits());
                // Cubic metres a second, while it lasted.
                let rate = volume / (e.lasts() * 31_557_600.0);
                if e.when >= 0.0 {
                    // Just outside the rim of its crater, on a side that
                    // is its own.
                    let round = std::f64::consts::TAU * m.chance(e.number ^ 0x0011_fe00);
                    let side = m.at.cross(DVec3::Y).normalize_or(DVec3::X);
                    let out = side * round.cos() + m.at.cross(side) * round.sin();
                    let vent = (m.at + out * (1.3 * shape.hole.0 / radius)).normalize();
                    coming_up.push(Coming {
                        mount: which,
                        vent,
                        when: e.when,
                        lasts: e.lasts() * 31_557_600.0,
                        rate,
                        silica,
                    });
                    continue;
                }
                // A volcano of runny melt opens along a crack through its
                // top, the same crack each time; one of sticky melt, at
                // its top or anywhere on its upper sides.
                let crack = match m.source {
                    Source::Arc => None,
                    Source::HotSpot | Source::Rift => {
                        Some(std::f64::consts::TAU * m.chance(0x00c2_ac00))
                    }
                };
                let m_at = m.at;
                let (reach, hole, when) = (shape.reach, shape.hole.0, e.when);
                to_lay.push(move |ground: &_| {
                    lay(
                        which, m_at, reach, hole, silica, volume, rate, crack, when, salt, radius,
                        pull, ground,
                    )
                });
            }
        }
        // Each finds its own way down: so many hands lay them, and they are put
        // together in their order.
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut laid: Vec<(usize, Vec<Flow>)> = std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..hands)
                .map(|_| {
                    scope.spawn(|| {
                        let mut own = Vec::new();
                        loop {
                            let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(one) = to_lay.get(k) else { break };
                            own.push((k, one(&ground)));
                        }
                        own
                    })
                })
                .collect();
            (jobs.into_iter())
                .flat_map(|job| job.join().expect("lava is laid"))
                .collect()
        });
        laid.sort_by_key(|l| l.0);
        let flows = laid.into_iter().flat_map(|l| l.1).collect();
        let mut all = Self::of(flows, radius);
        all.coming = coming_up;
        all
    }

    /// From the flows themselves.
    pub fn of(flows: Vec<Flow>, radius: f64) -> Self {
        let mut cells = vec![Vec::new(); CELLS.0 * CELLS.1];
        for (i, flow) in flows.iter().enumerate() {
            let mut seen: Vec<usize> = Vec::new();
            for p in &flow.path {
                let (row, column) = cell_of(*p);
                for r in row.saturating_sub(1)..=(row + 1).min(CELLS.0 - 1) {
                    for step in 0..3 {
                        let c = (column + CELLS.1 + step - 1) % CELLS.1;
                        let cell = r * CELLS.1 + c;
                        if !seen.contains(&cell) {
                            seen.push(cell);
                            cells[cell].push(i as u32);
                        }
                    }
                }
            }
        }
        Self {
            flows,
            coming: Vec::new(),
            cells,
            radius,
        }
    }

    fn near(&self, direction: DVec3) -> impl Iterator<Item = &Flow> {
        let (row, column) = cell_of(direction);
        let list: &[u32] = self.cells.get(row * CELLS.1 + column).map_or(&[], |c| c);
        list.iter()
            .map(|i| &self.flows[*i as usize])
            .filter(move |f| f.middle.dot(direction) > libm::cos(f.reach))
    }

    /// Metres that flows add to the ground in a direction, with the slope
    /// of it.
    ///
    /// `spacing` is the distance in metres between the points being asked
    /// for. Humps finer than that are left out.
    /// `now` is the time, in years from today: a flow lies only as far as
    /// it has run by then.
    pub fn relief(&self, direction: DVec3, spacing: f64, now: f64) -> Field {
        // The arms of one eruption are one sheet: where they overlap, the
        // thicker counts. Sheets of different eruptions lie on each other.
        let mut out = Field::constant(0.0);
        let mut one = Field::constant(0.0);
        let mut of = (usize::MAX, 0.0);
        for flow in self.near(direction) {
            if (flow.mount, flow.when) != of {
                out = out + one;
                one = Field::constant(0.0);
                of = (flow.mount, flow.when);
            }
            if let Some(lies) = flow.at(direction, self.radius, spacing, now)
                && lies.value > one.value
            {
                one = lies;
            }
        }
        out + one
    }

    /// The flow that lies uppermost at a place at a time, if any, with how
    /// much of the ground there is its rock, from 0 at its edge to 1, and
    /// how hot it is there, from 0 for cold to 1 for molten.
    pub fn rock(&self, direction: DVec3, now: f64) -> Option<(&Flow, f64, f64)> {
        self.near(direction)
            .filter_map(|flow| {
                let lies = flow.at(direction, self.radius, f64::MAX, now)?;
                let share = (lies.value / (0.4 * flow.thick)).clamp(0.0, 1.0);
                Some((flow, share, flow.heat(direction, self.radius, now)))
            })
            .max_by(|a, b| a.0.when.total_cmp(&b.0.when).then(a.1.total_cmp(&b.1)))
    }

    /// Places in the midst of lava, within so great an angle of a direction,
    /// under which a tunnel may have run empty: thin lava that came far, and
    /// has long been cold.
    pub fn tubes(&self, near: DVec3, within: f64, now: f64) -> Vec<DVec3> {
        self.flows
            .iter()
            .filter(|f| f.middle.distance(near) < within + f.reach)
            .filter(|f| !f.pooled && f.long > 1500.0 && f.silica < 52.5 && now - f.starts > 30.0)
            .flat_map(|f| {
                // Neither at the vent nor where it came to rest.
                let n = f.path.len();
                f.path[n / 6..(n * 4 / 5).max(n / 6)].iter().copied()
            })
            .filter(|d| d.distance(near) < within)
            .collect()
    }

    /// The flows that are running or still hot at a time: where each lies
    /// and how far it reaches, as an angle, and whether it is still
    /// running. The ground there is changing.
    pub fn changing(&self, now: f64) -> impl Iterator<Item = (DVec3, f64, bool)> {
        self.flows
            .iter()
            .filter(move |f| now > f.starts && now < f.starts + f.advance + f.cools())
            .map(move |f| (f.middle, f.reach, now < f.starts + f.advance))
    }
}

impl Flow {
    /// The nearest point of its middle line to a direction: metres across
    /// to it, how far along it lies from 0 to 1, the point, and which way
    /// the flow runs there.
    fn nearest(&self, direction: DVec3, radius: f64) -> (f64, f64, DVec3, DVec3) {
        let mut best = (f64::MAX, 0.0, self.path[0], DVec3::X);
        let last = (self.path.len() - 1) as f64;
        for (i, pair) in self.path.windows(2).enumerate() {
            let along = pair[1] - pair[0];
            let t = ((direction - pair[0]).dot(along) / along.length_squared()).clamp(0.0, 1.0);
            let q = pair[0] + along * t;
            let across = (direction - q).length() * radius;
            if across < best.0 {
                best = (across, (i as f64 + t) / last, q, along.normalize());
            }
        }
        best
    }

    /// Metres from its middle line to its edge at a place along it, on one
    /// side (`side` is 1 or 2): wider where the ground is gentle, in lobes,
    /// and ragged, each side in its own way.
    fn half_at(&self, along: f64, side: u64) -> f64 {
        let x = along * (self.half.len() - 1) as f64;
        let i = (x as usize).min(self.half.len() - 2);
        let half = self.half[i] + (self.half[i + 1] - self.half[i]) * (x - i as f64);
        let salt = self.salt ^ side.wrapping_mul(0x5bd1_e995);
        half * (0.55 + 0.9 * wander(along * 6.0, salt))
            * (0.82 + 0.36 * wander(along * 33.0, salt ^ 9))
    }

    /// Metres that it stands at a place, with the slope of that; nothing
    /// outside it.
    /// Years over which it still shows its heat after lava has come to a
    /// place: the thicker, the longer.
    pub fn cools(&self) -> f64 {
        (24.0 * self.thick.max(1.0)) * 6.0 / 8766.0
    }

    /// How far along its path it has run by a time, from 0 to 1.
    pub fn run(&self, now: f64) -> f64 {
        ((now - self.starts) / self.advance.max(1.0e-9)).clamp(0.0, 1.0)
    }

    /// How hot it is at a place at a time, from 0 for cold to 1 for molten.
    /// New lava is bare fire for minutes; then it has a dark skin, torn
    /// for hours, and shows fire in its cracks for days to months, by its
    /// thickness.
    pub fn heat(&self, direction: DVec3, radius: f64, now: f64) -> f64 {
        let (_, along, _, _) = self.nearest(direction, radius);
        let came = self.starts
            + if self.pooled {
                0.0
            } else {
                along * self.advance
            };
        let hours = (now - came) * 8766.0;
        if hours < 0.0 {
            return 0.0;
        }
        // Bare fire for a quarter of an hour; then a skin, torn for some
        // hours where the lava under it still moves; then cracks only.
        let skin = libm::exp(-hours / 0.25);
        let torn = 0.75 * libm::exp(-hours / 6.0);
        let cracks = 0.45 * libm::exp(-hours / (24.0 * self.thick.max(1.0)));
        let skin = skin.max(torn);
        skin.max(cracks)
    }

    pub fn at(&self, direction: DVec3, radius: f64, spacing: f64, now: f64) -> Option<Field> {
        if now <= self.starts {
            return None;
        }
        let run = self.run(now);
        let (across, along, q, runs) = self.nearest(direction, radius);
        let off = direction - q;
        let left = runs.cross(q);
        let side = if off.dot(left) > 0.0 { 1 } else { 2 };
        // It has not come here yet.
        if !self.pooled && along > run {
            return None;
        }
        // A pool widens as it fills.
        let mut half = self.half_at(along, side) * if self.pooled { libm::sqrt(run) } else { 1.0 };
        // Its front is no half circle: it ends in toes, none of which
        // reaches further than the flow is wide.
        if along >= 0.999 && !self.pooled {
            let round = libm::atan2(off.dot(left), off.dot(runs));
            let ahead = off.try_normalize().map_or(0.0, |n| n.dot(runs).max(0.0));
            let toes = self.half[self.half.len() - 1]
                * (0.5 + 0.4 * wander(round * 1.8 + 40.0, self.salt ^ 77));
            half = half * (1.0 - ahead) + toes * ahead;
        }
        if across >= half {
            return None;
        }
        // The way across, as a height with its slope, so that what is made
        // of it is lit as it stands.
        let across = Field {
            value: across,
            slope: off.try_normalize().map_or(DVec3::ZERO, |n| n * radius),
        };
        // A wall at edge and front: it falls over twice its thickness.
        let wall = (2.0 * self.thick).max(6.0).min(0.8 * half);
        let inside = across.smoothstep(half - wall, half) * -1.0 + 1.0;
        // Runny melt runs lowest down its middle, between banks it built.
        let stiff = ((self.silica - 50.0) / 20.0).clamp(0.0, 1.0);
        let runny = 1.0 - ((self.silica - 50.0) / 8.0).clamp(0.0, 1.0);
        // A pool has no banks and no channel: its top is its level.
        let banks = if self.pooled { 0.0 } else { runny };
        let u = across * (1.0 / half);
        let u = u * u;
        let mut top = u * u * (0.22 * banks) + (1.0 - 0.22 * banks);
        // No flow's back is smooth. Runny lava swells in plates and leaves
        // pits between them; the middling kind is a field of blocks; stiff
        // lava wrinkles in ridges across its way.
        let humps = |metres: f64, much: f64, salt: u64| {
            // Humps that the points asked for cannot hold would show as
            // spikes: they come in as the points draw closer.
            let shows = (metres / (3.0 * spacing) - 0.5).clamp(0.0, 1.0);
            if shows <= 0.0 {
                return Field::constant(1.0);
            }
            let much = much * shows;
            let mut n = crate::noise::gradient(
                direction * (radius / metres) + DVec3::splat(unit(mix(self.salt ^ salt)) * 64.0),
                self.salt ^ salt,
            );
            n.slope *= radius / metres;
            n * much + 1.0
        };
        let blocky = 1.0 - ((self.silica - 58.0).abs() / 9.0).clamp(0.0, 1.0);
        top = top * humps((0.5 * half).clamp(40.0, 600.0), 0.16 * runny + 0.08, 3);
        top = top
            * humps(
                (3.5 * self.thick).clamp(10.0, 120.0),
                0.07 + 0.13 * blocky,
                4,
            );
        if stiff > 0.6 {
            let turns = self.long / (5.0 * self.thick) * std::f64::consts::TAU;
            let x = along * turns;
            let shows = (5.0 * self.thick / (3.0 * spacing) - 0.5).clamp(0.0, 1.0);
            let ridge = Field {
                value: libm::sin(x),
                slope: runs * (radius / self.long * turns * libm::cos(x)),
            };
            top = top * (ridge * (0.10 * shows * (stiff - 0.6) / 0.4) + 1.0);
        }
        // It thins to nothing where it left the vent.
        let from_vent = if self.pooled {
            1.0
        } else {
            (along / 0.08).min(1.0)
        };
        // Where it is still running, its front is a wall across its way.
        let front = if self.pooled || run >= 1.0 {
            Field::constant(1.0)
        } else {
            let along = Field {
                value: along * self.long,
                slope: runs * radius,
            };
            along.smoothstep(run * self.long - wall, run * self.long) * -1.0 + 1.0
        };
        Some(inside * front * top * (self.thick * from_vent))
    }

    /// Cubic metres that lie in it, reckoned from its shape.
    pub fn volume(&self, radius: f64) -> f64 {
        self.path
            .windows(2)
            .zip(self.half.windows(2))
            .map(|(p, h)| (p[1] - p[0]).length() * radius * (h[0] + h[1]) * self.thick)
            .sum()
    }
}

/// The lava of one eruption: a bundle of arms from one place near the vent,
/// each down the steepest way over the ground shaken a little. Where the
/// ground holds them, in a valley, they run as one; on an open slope they
/// part and leave old ground between them. Runny lava parts into many arms,
/// stiff lava hardly at all: a thick flow rides over what a thin one must
/// go round.
///
/// Runny lava lies in two ways that look unlike, and which it is follows
/// from how fast it is fed (as measured on Hawaii: above some 5 to 10
/// cubic metres a second the first, below it the second):
///
/// - **ribbons**: rivers between their own banks, long and narrow, that
///   spread into a fan where the ground flattens;
/// - **sheets**: broad lobed fields, creeping and swelling from within,
///   thicker and far shorter for the same lava.
///
/// And where any of it comes to a hollow or to level ground, it stands as
/// a **pool**.
#[allow(clippy::too_many_arguments)]
fn lay(
    mount: usize,
    vent: DVec3,
    reach: f64,
    hole: f64,
    silica: f64,
    volume: f64,
    rate: f64,
    crack: Option<f64>,
    when: f64,
    salt: u64,
    radius: f64,
    pull: Pull,
    ground: &impl Fn(DVec3, f64) -> Field,
) -> Vec<Flow> {
    let (long, wide, thick) = size(volume, silica, pull);
    if long < 150.0 {
        return Vec::new();
    }
    let stiff = ((silica - 50.0) / 20.0).clamp(0.0, 1.0);
    let sheet = silica < 55.0 && rate < 8.0;
    // A sheet swells to nearly twice the thickness, and is three times as
    // long as wide.
    let (long, wide, thick) = if sheet {
        let wide = libm::sqrt(long * wide / 1.8 / 3.0);
        (3.0 * wide, wide, 1.8 * thick)
    } else {
        (long, wide, thick)
    };
    let arms = if sheet {
        3
    } else {
        (5.0 - 4.0 * stiff).round() as u64
    };
    // One runny river in four roofs itself over and runs in a pipe, which
    // keeps its heat: far longer for the same lava.
    let piped = !sheet && silica < 52.5 && unit(mix(salt ^ 3)) < 0.25;
    let (long, wide) = if piped {
        (2.3 * long, wide)
    } else {
        (long, wide)
    };
    // Where it breaks out: along the volcano's crack, to either side of
    // its top and far down its flank; or somewhere on the upper mountain.
    let east = vent.cross(DVec3::Y).try_normalize().unwrap_or(DVec3::X);
    let north = east.cross(vent).normalize();
    let (bearing, out) = match crack {
        Some(crack) => (
            crack
                + if unit(mix(salt ^ 1)) < 0.5 {
                    0.0
                } else {
                    std::f64::consts::PI
                },
            ((0.04 + 0.6 * unit(mix(salt ^ 2))) * reach).max(1.15 * hole),
        ),
        None => (
            std::f64::consts::TAU * unit(mix(salt ^ 1)),
            ((0.10 + 0.35 * unit(mix(salt ^ 2))) * reach).max(1.15 * hole),
        ),
    };
    let heading = east * libm::sin(bearing) + north * libm::cos(bearing);
    let start = (vent + heading * (out / radius)).normalize();
    // From a crack it sets out to one side of it, not along it.
    let heading = if crack.is_some() {
        let aside = heading.cross(start).normalize();
        if unit(mix(salt ^ 4)) < 0.5 {
            aside
        } else {
            -aside
        }
    } else {
        heading
    };
    // The first arm is the main one; the others are shorter and narrower.
    // The lobes of a sheet are more alike.
    let sizes: Vec<(f64, f64)> = (0..arms)
        .map(|k| {
            let (u, v) = (unit(mix(salt ^ (10 + k))), unit(mix(salt ^ (20 + k))));
            if k == 0 {
                (long, if sheet { 0.8 * wide } else { 0.62 * wide })
            } else if sheet {
                (long * (0.6 + 0.4 * u), wide * (0.6 + 0.3 * v))
            } else {
                (long * (0.4 + 0.55 * u), wide * (0.40 + 0.30 * v))
            }
        })
        .collect();
    // Together they cover what the amount of lava covers.
    let covered: f64 = sizes.iter().map(|s| s.0 * s.1).sum();
    let fit = (long * wide / covered).clamp(0.5, 1.6);
    // A river spreads into a fan towards its end; a sheet and stiff lava
    // do not.
    let fans = if sheet { 0.0 } else { 1.4 * (1.0 - stiff) };
    sizes
        .iter()
        .enumerate()
        .flat_map(|(k, (long, wide))| {
            let k = k as u64;
            // Shaken by about its own thickness, over hummocks some widths
            // across.
            let shake = thick.max(3.0)
                * if k == 0 {
                    1.5
                } else {
                    1.6 + 1.4 * unit(mix(salt ^ (30 + k)))
                };
            let across = (if k == 0 { 1.2 } else { 2.5 } * wide).max(150.0);
            let felt = |p: DVec3, spacing: f64| {
                let mut n = crate::noise::gradient(
                    p * (radius / across) + DVec3::splat(7.0 * k as f64),
                    salt ^ (40 + k),
                );
                n.slope *= radius / across;
                ground(p, spacing) + n * shake
            };
            strand(
                mount,
                start,
                heading,
                silica,
                *long,
                // No arm is a thread: lava that thin has frozen.
                (wide * fit).max(25.0 * thick),
                thick,
                fans,
                when,
                mix(salt ^ (50 + k)),
                radius,
                &felt,
                ground,
            )
        })
        .collect()
}

/// One arm of a flow, traced down the ground from where it starts, and the
/// pool it ends in, if it ends in one. `felt` is the ground as the lava
/// finds its way over it; `ground` is the ground as it is, by which it is
/// seen where the sea begins.
#[allow(clippy::too_many_arguments)]
fn strand(
    mount: usize,
    start: DVec3,
    heading: DVec3,
    silica: f64,
    long: f64,
    wide: f64,
    thick: f64,
    fans: f64,
    when: f64,
    salt: u64,
    radius: f64,
    felt: &impl Fn(DVec3, f64) -> Field,
    ground: &impl Fn(DVec3, f64) -> Field,
) -> Vec<Flow> {
    let step = long / STEPS as f64;
    let mut heading = heading;
    let mut p = start;
    let mut path = vec![p];
    let mut steep = Vec::new();
    // Whether it was held, by a rise or by level ground.
    let mut held = false;
    let mut level = 0;
    for _ in 0..STEPS {
        // It ends at the sea. What it builds there is another matter.
        if ground(p, step).value < 0.0 {
            break;
        }
        let here = felt(p, step);
        let down = -(here.slope - p * here.slope.dot(p));
        let tilt = down.length() / radius;
        if let Some(down) = down.try_normalize().filter(|_| tilt > 1.0e-4) {
            heading = (down * 0.65 + (heading - p * heading.dot(p)).normalize_or_zero() * 0.35)
                .normalize_or(down);
        }
        // On ground of less than half a degree it has nowhere to go: after
        // a few steps of that it stands.
        level = if tilt < 0.008 { level + 1 } else { 0 };
        if level >= 3 {
            held = true;
            break;
        }
        // Before ground that stands higher than itself it turns aside to
        // the lower hand, or stops.
        let ahead = |h: DVec3| felt((p + h * (step / radius)).normalize(), step).value;
        if ahead(heading) > here.value + 1.5 * thick {
            let aside = heading.cross(p).normalize();
            let turned = [
                (heading * 0.64 + aside * 0.77).normalize(),
                (heading * 0.64 - aside * 0.77).normalize(),
            ];
            let lower = if ahead(turned[0]) < ahead(turned[1]) {
                turned[0]
            } else {
                turned[1]
            };
            if ahead(lower) > here.value + 1.5 * thick {
                held = true;
                break;
            }
            heading = lower;
        }
        steep.push(tilt);
        p = (p + heading * (step / radius)).normalize();
        path.push(p);
    }
    let run = path.len() - 1;
    let mut out = Vec::new();
    // How fast its front goes, in metres a second: runny lava at a walk's
    // pace or less, stiff lava some tens of metres a day.
    let stiff = ((silica - 50.0) / 20.0).clamp(0.0, 1.0);
    let pace = libm::exp(libm::log(0.15) * (1.0 - stiff) + libm::log(0.0005) * stiff);
    // Years until the arm came to where it was held.
    let arm_took = run as f64 * step / pace / 31_557_600.0;
    let finish = |path: Vec<DVec3>, half: Vec<f64>, thick: f64, pooled: bool, salt: u64| {
        let middle = path.iter().sum::<DVec3>().normalize();
        let widest = half.iter().fold(0.0, |a: f64, b| a.max(*b));
        let reach = path
            .iter()
            .map(|q| libm::acos(q.dot(middle).clamp(-1.0, 1.0)))
            .fold(0.0, f64::max)
            + 2.2 * widest / radius;
        let long: f64 = path
            .windows(2)
            .map(|w| (w[1] - w[0]).length() * radius)
            .sum();
        let took = long / pace / 31_557_600.0;
        Flow {
            mount,
            when,
            starts: when + if pooled { arm_took } else { 0.0 },
            advance: if pooled {
                0.2 * arm_took.max(1.0e-6)
            } else {
                took
            },
            silica,
            thick,
            path,
            half,
            long,
            pooled,
            salt,
            middle,
            reach,
        }
    };
    // What did not run on stands where it was held: a pool, as wide as
    // the lava left over makes it, and thicker than what ran.
    if held {
        let left = (STEPS - run) as f64 / STEPS as f64 * long * wide;
        let round = libm::sqrt(left / (std::f64::consts::PI * 1.6)).max(0.6 * wide);
        let pool: Vec<DVec3> = (0..4)
            .map(|k| (p + heading * (f64::from(k) * 0.1 * round / radius)).normalize())
            .collect();
        out.push(finish(
            pool,
            vec![round; 4],
            1.6 * thick,
            true,
            mix(salt ^ 0x9001),
        ));
    }
    if run >= 3 {
        steep.push(*steep.last().unwrap_or(&0.0875));
        // Five degrees is a tilt of 0.0875. Gentler ground: wider and
        // thicker. And a river fans out towards its end.
        let usual = steep.iter().sum::<f64>() / steep.len() as f64;
        let thick = thick * libm::sqrt(0.0875 / usual.max(0.01)).clamp(0.6, 2.2);
        let half: Vec<f64> = steep
            .iter()
            .enumerate()
            .map(|(i, tilt)| {
                let along = i as f64 / STEPS as f64;
                0.5 * wide
                    * libm::pow(0.0875 / tilt.max(0.01), 0.6).clamp(0.6, 3.0)
                    * (1.0 + fans * along * along * along)
            })
            .collect();
        out.push(finish(path, half, thick, false, salt));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const RADIUS: f64 = 6_371_000.0;

    /// A plain tilted five degrees, 2,000 m high at the vent.
    fn tilted() -> impl Fn(DVec3, f64) -> Field {
        move |p: DVec3, _| Field {
            value: 2000.0 - p.z * RADIUS * 0.0875,
            slope: DVec3::new(0.0, 0.0, -RADIUS * 0.0875),
        }
    }

    fn one(silica: f64, volume: f64) -> Flow {
        let (long, wide, thick) = size(volume, silica, Pull::EARTH);
        let ground = tilted();
        let start = (DVec3::X + DVec3::Y * (1000.0 / RADIUS)).normalize();
        strand(
            0,
            start,
            DVec3::Y,
            silica,
            long,
            wide,
            thick,
            0.0,
            -100.0,
            7,
            RADIUS,
            &ground,
            &ground,
        )
        .pop()
        .unwrap()
    }

    #[test]
    fn a_flow_runs_downhill() {
        let flow = one(50.0, 3.0e7);
        let ground = tilted();
        let first = ground(flow.path[1], 1.0).value;
        let last = ground(*flow.path.last().unwrap(), 1.0).value;
        assert!(last < first - 100.0, "{first} {last}");
        // And soon straight down the slope, whichever way it set out.
        let end = flow.path[flow.path.len() - 1] - flow.path[flow.path.len() - 2];
        assert!(end.normalize().z > 0.95, "{end}");
    }

    #[test]
    fn runny_lava_lies_long_and_thin_and_stiff_lava_short_and_thick() {
        let (runny, stiff) = (
            size(3.0e7, 50.0, Pull::EARTH),
            size(3.0e7, 70.0, Pull::EARTH),
        );
        assert!(
            runny.0 > 4.0 * stiff.0 && runny.2 < stiff.2 / 10.0,
            "{runny:?} {stiff:?}"
        );
        // As such flows are found to be.
        assert!((1.0..12.0).contains(&runny.2) && (3_000.0..40_001.0).contains(&runny.0));
        assert!((60.0..200.0).contains(&stiff.2) && stiff.0 <= 3_000.0);
        // No melt makes a flow longer than its kind can get.
        assert!(
            size(2.0e9, 50.0, Pull::EARTH).0 <= 40_000.0
                && size(2.0e9, 60.0, Pull::EARTH).0 < 12_000.0
        );
        // On a world that pulls a third as hard, the same lava lies three
        // times as thick.
        let light = size(3.0e7, 50.0, Pull(crate::gravity::EARTH / 3.0));
        assert!((light.2 / runny.2 - 3.0).abs() < 0.01);
    }

    #[test]
    fn a_flow_holds_about_what_came_out() {
        for (silica, volume) in [(50.0, 3.0e7), (60.0, 3.0e7), (70.0, 2.0e8)] {
            let held = one(silica, volume).volume(RADIUS);
            assert!(
                held > 0.3 * volume && held < 3.0 * volume,
                "{silica}: {held} of {volume}"
            );
        }
    }

    /// The owner: "the landscape should support shelving, and other land
    /// formations that do not merely rise toward a point".
    #[test]
    fn its_top_is_level_across_and_its_edge_is_a_wall() {
        let flow = one(62.0, 6.0e7);
        let k = flow.path.len() / 2;
        let (mid, next) = (flow.path[k], flow.path[k + 1]);
        // To the side that `half_at` calls the first: the left of its way.
        let across = (next - mid).normalize().cross(mid).normalize();
        let half = flow.half_at(k as f64 / (flow.path.len() - 1) as f64, 1);
        let at = |metres: f64| {
            flow.at(
                (mid + across * (metres / RADIUS)).normalize(),
                RADIUS,
                1.0,
                0.0,
            )
            .map_or(0.0, |f| f.value)
        };
        // Over the middle half of its width it stands at one height, but
        // for its humps and blocks, which are a fifth of it at most.
        let (a, b) = (at(0.0), at(0.45 * half));
        assert!(
            a > 0.7 * flow.thick && (a - b).abs() < 0.3 * flow.thick,
            "{a} {b} {}",
            flow.thick
        );
        // At its edge it falls its whole thickness within a little more
        // than twice that: steeper than loose stones lie.
        let wall = (2.0 * flow.thick).max(6.0).min(0.8 * half);
        assert!(at(half - wall) > 0.7 * flow.thick && at(half + 1.0) == 0.0);
        assert!(flow.thick / wall > 0.45);
        // And its slope is told, for the light.
        let f = flow
            .at(
                (mid + across * ((half - 0.5 * wall) / RADIUS)).normalize(),
                RADIUS,
                1.0,
                0.0,
            )
            .unwrap();
        let fall = f.slope.dot(across) / RADIUS;
        assert!(fall < -0.3, "{fall}");
    }

    /// The owner: "see how it branches along terrain. does it work like
    /// rivers do?" It does not: it parts where a river would gather.
    #[test]
    fn runny_lava_parts_into_arms_on_open_ground_and_stiff_lava_does_not() {
        let ground = tilted();
        let lay_of = |silica: f64| {
            lay(
                0,
                DVec3::X,
                8000.0,
                300.0,
                silica,
                6.0e7,
                50.0,
                None,
                -100.0,
                11,
                RADIUS,
                Pull::EARTH,
                &ground,
            )
        };
        let (runny, stiff) = (lay_of(50.0), lay_of(70.0));
        assert!(
            runny.len() >= 4 && stiff.len() == 1,
            "{} {}",
            runny.len(),
            stiff.len()
        );
        // They leave one place and end apart, by more than their own width.
        let ends: Vec<DVec3> = runny.iter().map(|f| *f.path.last().unwrap()).collect();
        let apart = ends
            .iter()
            .map(|e| (*e - ends[0]).length() * RADIUS)
            .fold(0.0, f64::max);
        assert_eq!(runny[1].path[0], runny[0].path[0]);
        assert!(apart > 2.0 * runny[0].half[0], "{apart}");
        // Where arms overlap they are one sheet, not one on the other.
        let flows = Flows::of(runny.clone(), RADIUS);
        let thickest = runny.iter().map(|f| f.thick).fold(0.0, f64::max);
        assert!(flows.relief(runny[0].path[3], 1.0, 0.0).value < 1.5 * thickest);
    }

    /// The owner, of ribbons alone: "why only in these threads? are there
    /// no other ways lava flows? is this accurate?" It was not.
    #[test]
    fn fed_slowly_runny_lava_lies_as_a_sheet_and_fed_fast_as_ribbons() {
        let ground = tilted();
        let lay_at = |rate: f64| {
            lay(
                0,
                DVec3::X,
                8000.0,
                300.0,
                50.0,
                6.0e7,
                rate,
                None,
                -100.0,
                11,
                RADIUS,
                Pull::EARTH,
                &ground,
            )
        };
        let (sheet, ribbons) = (lay_at(2.0), lay_at(50.0));
        let longest = |f: &[Flow]| f.iter().map(|f| f.long).fold(0.0, f64::max);
        let widest = |f: &[Flow]| f.iter().map(|f| f.half[0]).fold(0.0, f64::max);
        assert!(longest(&sheet) < 0.5 * longest(&ribbons));
        assert!(widest(&sheet) > 1.5 * widest(&ribbons));
        assert!(sheet[0].thick > 1.5 * ribbons[0].thick);
        // A ribbon is wider at its end than at its start: it fans out.
        let main = ribbons
            .iter()
            .max_by(|a, b| a.long.total_cmp(&b.long))
            .unwrap();
        assert!(main.half[main.half.len() - 1] > 1.8 * main.half[0]);
    }

    /// Lava that runs out onto level ground stands there as a pool.
    #[test]
    fn on_level_ground_lava_stands_as_a_pool() {
        // Tilted five degrees for two kilometres, then level.
        let ground = |p: DVec3, _: f64| {
            let down = p.z * RADIUS;
            if down < 2000.0 {
                Field {
                    value: 500.0 - down * 0.0875,
                    slope: DVec3::new(0.0, 0.0, -RADIUS * 0.0875),
                }
            } else {
                Field::constant(325.0)
            }
        };
        let (long, wide, thick) = size(6.0e7, 50.0, Pull::EARTH);
        let made = strand(
            0,
            DVec3::X,
            DVec3::Z,
            50.0,
            long,
            wide,
            thick,
            0.0,
            -100.0,
            7,
            RADIUS,
            &ground,
            &ground,
        );
        let pool = made.iter().find(|f| f.pooled).expect("a pool");
        // It lies on the level ground, is wider than the arm that fed it,
        // and stands thicker than lava that ran.
        assert!(pool.path[0].z * RADIUS > 1900.0);
        assert!(pool.half[0] > 0.6 * wide && pool.thick > 1.5 * thick);
        let middle = pool.at(pool.path[1], RADIUS, 1.0, 0.0).unwrap().value;
        assert!(middle > 0.7 * pool.thick, "{middle}");
    }

    /// The owner: "bring it on for the lava".
    #[test]
    fn a_flow_runs_out_over_time_and_is_hottest_at_its_front() {
        let mut flow = one(50.0, 3.0e7);
        flow.starts = 10.0;
        let (start, took) = (flow.starts, flow.advance);
        // Runny lava: some kilometres in a day or two.
        assert!(
            took * 365.25 > 0.2 && took * 365.25 < 5.0,
            "{}",
            took * 365.25
        );
        let last = flow.path.len() - 1;
        let (near, mid, far) = (flow.path[3], flow.path[last / 2], flow.path[last - 1]);
        let lies = |p: DVec3, now: f64| flow.at(p, RADIUS, 1.0, now).map_or(0.0, |f| f.value);
        // Before it starts there is nothing.
        assert_eq!(lies(near, start - 0.001), 0.0);
        // At a third of its time it lies near the vent and not yet halfway.
        assert!(lies(near, start + 0.33 * took) > 0.5 * flow.thick);
        assert_eq!(lies(mid, start + 0.33 * took), 0.0);
        // At two thirds it has passed the middle and not reached the end.
        assert!(lies(mid, start + 0.67 * took) > 0.5 * flow.thick);
        assert_eq!(lies(far, start + 0.67 * took), 0.0);
        assert!(lies(far, start + 1.01 * took) > 0.0);
        // Where it has just come it is molten; where it came long before, cooler.
        let now = start + 0.67 * took;
        let hot = flow.heat(flow.path[(0.66 * last as f64) as usize], RADIUS, now);
        let cooler = flow.heat(near, RADIUS, now);
        assert!(hot > 0.5 && cooler < hot, "{hot} {cooler}");
        // Years after, it is cold.
        assert!(flow.heat(near, RADIUS, start + 5.0) < 0.01);
    }
}
