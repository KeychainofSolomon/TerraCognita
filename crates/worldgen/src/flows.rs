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
use crate::volcano::Volcanoes;
use glam::DVec3;

/// How many of a volcano's last eruptions before today have left a flow
/// that still shows.
const LAST: u64 = 12;
/// Years: older flows are under soil and under later ones.
const OLDEST: f64 = 20_000.0;
/// Steps of a flow's path.
const STEPS: usize = 24;
/// Rows and columns of the grid that flows are looked up by.
const CELLS: (usize, usize) = (180, 360);

/// One arm of a flow of lava, cold or cooling.
#[derive(Clone, Debug)]
pub struct Flow {
    /// The number of its volcano.
    pub mount: usize,
    /// Years from today, below 0, when it came out.
    pub when: f64,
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
    /// For its edge, which is lobed.
    salt: u64,
    middle: DVec3,
    /// How far any of it lies from `middle`, as an angle.
    reach: f64,
}

/// How long, how wide across and how thick a flow of so many cubic metres
/// of a melt lies, on ground of five degrees. Runny melt: thin, narrow and
/// long. Stiff melt: thick, stubby and short. `gravity` is the world's, in
/// metres a second each second: what holds a flow up against its own
/// weight is its stiffness, so on a world that pulls half as hard the same
/// lava lies twice as thick.
pub fn size(volume: f64, silica: f64, gravity: f64) -> (f64, f64, f64) {
    let stiff = ((silica - 50.0) / 20.0).clamp(0.0, 1.0);
    let between = |runny: f64, sticky: f64| {
        libm::exp(libm::log(runny) * (1.0 - stiff) + libm::log(sticky) * stiff)
    };
    let thick = between(4.0, 120.0) * (9.81 / gravity.max(0.5)).clamp(0.3, 6.0);
    // Length against width, and the longest that such a melt gets before
    // its front has cooled.
    let long_for_wide = between(14.0, 1.6);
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

/// Every flow of a world that still shows.
#[derive(Clone, Debug, Default)]
pub struct Flows {
    pub flows: Vec<Flow>,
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
        gravity: f64,
        ground: impl Fn(DVec3, f64) -> Field,
    ) -> Self {
        let mut flows = Vec::new();
        for (which, m) in volcanoes.mounts.iter().enumerate() {
            let Some(shape) = volcanoes.shape(which) else {
                continue;
            };
            if m.born >= 0.0 {
                continue;
            }
            let silica = m.silica();
            let next = m.before(0.0);
            for back in 1..=LAST.min(next) {
                let Some(e) = m.eruption(next - back) else {
                    continue;
                };
                // What came up as lava, in cubic metres; one sheet holds
                // no more than two cubic kilometres.
                let volume = (e.surfaced * (1.0 - m.ashy()) * 1.0e9).min(2.0e9);
                if volume < 2.0e5 || e.when >= 0.0 || e.when < -OLDEST {
                    continue;
                }
                let salt = mix(m.chance(e.number).to_bits());
                flows.extend(lay(
                    which,
                    m.at,
                    shape.reach,
                    shape.hole.0,
                    silica,
                    volume,
                    e.when,
                    salt,
                    radius,
                    gravity,
                    &ground,
                ));
            }
        }
        Self::of(flows, radius)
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
    pub fn relief(&self, direction: DVec3, spacing: f64) -> Field {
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
            if let Some(lies) = flow.at(direction, self.radius, spacing)
                && lies.value > one.value
            {
                one = lies;
            }
        }
        out + one
    }

    /// The flow that lies uppermost at a place, if any, with how much of
    /// the ground there is its rock, from 0 at its edge to 1.
    pub fn rock(&self, direction: DVec3) -> Option<(&Flow, f64)> {
        self.near(direction)
            .filter_map(|flow| {
                let lies = flow.at(direction, self.radius, f64::MAX)?;
                Some((flow, (lies.value / (0.4 * flow.thick)).clamp(0.0, 1.0)))
            })
            .max_by(|a, b| a.0.when.total_cmp(&b.0.when).then(a.1.total_cmp(&b.1)))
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
    pub fn at(&self, direction: DVec3, radius: f64, spacing: f64) -> Option<Field> {
        let (across, along, q, runs) = self.nearest(direction, radius);
        let off = direction - q;
        let left = runs.cross(q);
        let side = if off.dot(left) > 0.0 { 1 } else { 2 };
        let mut half = self.half_at(along, side);
        // Its front is no half circle: it ends in toes, none of which
        // reaches further than the flow is wide.
        if along >= 0.999 {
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
        let u = across * (1.0 / half);
        let u = u * u;
        let mut top = u * u * (0.22 * runny) + (1.0 - 0.22 * runny);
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
        let from_vent = (along / 0.08).min(1.0);
        Some(inside * top * (self.thick * from_vent))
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
#[allow(clippy::too_many_arguments)]
fn lay(
    mount: usize,
    vent: DVec3,
    reach: f64,
    hole: f64,
    silica: f64,
    volume: f64,
    when: f64,
    salt: u64,
    radius: f64,
    gravity: f64,
    ground: &impl Fn(DVec3, f64) -> Field,
) -> Vec<Flow> {
    let (long, wide, thick) = size(volume, silica, gravity);
    if long < 150.0 {
        return Vec::new();
    }
    let stiff = ((silica - 50.0) / 20.0).clamp(0.0, 1.0);
    let arms = (5.0 - 4.0 * stiff).round() as u64;
    // One runny flow in four roofs itself over and runs in a pipe, which
    // keeps its heat: far longer for the same lava, and as much narrower.
    let piped = silica < 52.5 && unit(mix(salt ^ 3)) < 0.25;
    let (long, wide) = if piped {
        (2.3 * long, wide / 1.5)
    } else {
        (long, wide)
    };
    // It breaks out somewhere on the upper mountain, outside the crater.
    let bearing = std::f64::consts::TAU * unit(mix(salt ^ 1));
    let out = ((0.10 + 0.35 * unit(mix(salt ^ 2))) * reach).max(1.15 * hole);
    let east = vent.cross(DVec3::Y).try_normalize().unwrap_or(DVec3::X);
    let north = east.cross(vent).normalize();
    let heading = east * libm::sin(bearing) + north * libm::cos(bearing);
    let start = (vent + heading * (out / radius)).normalize();
    // The first arm is the main one; the others are shorter and narrower.
    let sizes: Vec<(f64, f64)> = (0..arms)
        .map(|k| {
            if k == 0 {
                (long, 0.62 * wide)
            } else {
                (
                    long * (0.4 + 0.55 * unit(mix(salt ^ (10 + k)))),
                    wide * (0.40 + 0.30 * unit(mix(salt ^ (20 + k)))),
                )
            }
        })
        .collect();
    // Together they cover what the amount of lava covers.
    let covered: f64 = sizes.iter().map(|s| s.0 * s.1).sum();
    let fit = (long * wide / covered).clamp(0.5, 1.6);
    sizes
        .iter()
        .enumerate()
        .filter_map(|(k, (long, wide))| {
            let k = k as u64;
            // Shaken by about its own thickness, over hummocks some widths
            // across; the main arm least.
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
                when,
                mix(salt ^ (50 + k)),
                radius,
                &felt,
                ground,
            )
        })
        .collect()
}

/// One arm of a flow, traced down the ground from where it starts.
/// `felt` is the ground as the lava finds its way over it; `ground` is the
/// ground as it is, by which it is seen where the sea begins.
#[allow(clippy::too_many_arguments)]
fn strand(
    mount: usize,
    start: DVec3,
    heading: DVec3,
    silica: f64,
    long: f64,
    wide: f64,
    thick: f64,
    when: f64,
    salt: u64,
    radius: f64,
    felt: &impl Fn(DVec3, f64) -> Field,
    ground: &impl Fn(DVec3, f64) -> Field,
) -> Option<Flow> {
    let step = long / STEPS as f64;
    let mut heading = heading;
    let mut p = start;
    let mut path = vec![p];
    let mut steep = Vec::new();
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
                break;
            }
            heading = lower;
        }
        steep.push(tilt);
        p = (p + heading * (step / radius)).normalize();
        path.push(p);
    }
    if path.len() < 4 {
        return None;
    }
    steep.push(*steep.last()?);
    // Five degrees is a tilt of 0.0875. Gentler ground: wider and thicker.
    let usual = steep.iter().sum::<f64>() / steep.len() as f64;
    let thick = thick * libm::sqrt(0.0875 / usual.max(0.01)).clamp(0.6, 2.2);
    let half: Vec<f64> = steep
        .iter()
        .map(|tilt| 0.5 * wide * libm::pow(0.0875 / tilt.max(0.01), 0.25).clamp(0.7, 1.6))
        .collect();
    let middle = path.iter().sum::<DVec3>().normalize();
    let widest = half.iter().fold(0.0, |a: f64, b| a.max(*b));
    let reach = path
        .iter()
        .map(|q| libm::acos(q.dot(middle).clamp(-1.0, 1.0)))
        .fold(0.0, f64::max)
        + 2.2 * widest / radius;
    let long = path
        .windows(2)
        .map(|w| (w[1] - w[0]).length() * radius)
        .sum();
    Some(Flow {
        mount,
        when,
        silica,
        thick,
        path,
        half,
        long,
        salt,
        middle,
        reach,
    })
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
        let (long, wide, thick) = size(volume, silica, 9.81);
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
            -100.0,
            7,
            RADIUS,
            &ground,
            &ground,
        )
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
        let (runny, stiff) = (size(3.0e7, 50.0, 9.81), size(3.0e7, 70.0, 9.81));
        assert!(
            runny.0 > 4.0 * stiff.0 && runny.2 < stiff.2 / 10.0,
            "{runny:?} {stiff:?}"
        );
        // As such flows are found to be.
        assert!((1.0..12.0).contains(&runny.2) && (3_000.0..40_001.0).contains(&runny.0));
        assert!((60.0..200.0).contains(&stiff.2) && stiff.0 <= 3_000.0);
        // No melt makes a flow longer than its kind can get.
        assert!(size(2.0e9, 50.0, 9.81).0 <= 40_000.0 && size(2.0e9, 60.0, 9.81).0 < 12_000.0);
        // On a world that pulls a third as hard, the same lava lies three
        // times as thick.
        let light = size(3.0e7, 50.0, 9.81 / 3.0);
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
            flow.at((mid + across * (metres / RADIUS)).normalize(), RADIUS, 1.0)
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
                -100.0,
                11,
                RADIUS,
                9.81,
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
        assert!(flows.relief(runny[0].path[3], 1.0).value < 1.5 * thickest);
    }
}
