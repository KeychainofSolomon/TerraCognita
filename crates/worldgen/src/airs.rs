//! How air moves among what is solid.
//!
//! The weather tells which wind blows over a country (`weather.rs`). What
//! becomes of it between rocks, behind a wall or in a hole in the ground is
//! worked out here, in a box of air around a place. The box knows of no
//! rocks, walls or holes by name. It asks one thing, of every spot: how far
//! is it from here to something solid? Whoever answers for something new has
//! it stand in the wind.
//!
//! Two steps, as in the models that reckon the wind among buildings
//! (Röckle, 1990; "mass-consistent" models):
//!
//! 1. The weather's wind is laid on the box, less near the ground, and less
//!    in the lee of what stands upwind of a spot.
//! 2. Air is neither made nor lost: what goes into a cell must come out. So
//!    a pressure is looked for that pushes the wind about until that is
//!    true everywhere. It turns the wind round corners, squeezes it through
//!    gaps, where it runs the faster, lets it blow through what is open at
//!    both ends and leaves it still in what is not.
//!
//! What it leaves out: eddies in time (the weather's gusts stand for them),
//! warm air that rises and cold air that sinks, and the breath of great
//! caves when the weather's pressure changes.

use glam::DVec3;

/// Cells of the box: along two level ways and up. And metres to a cell.
pub const SIZE: [usize; 3] = [40, 40, 24];
pub const CELL: f64 = 2.0;
/// Metres in the lee of something over which the wind finds its way back.
const LEE: f64 = 26.0;
/// How rough ground is to the wind close by, in metres.
const ROUGH: f64 = 0.05;

/// A box of moving air.
#[derive(Clone, Debug)]
pub struct Airs {
    /// From the planet's centre to its lowest corner, and its ways.
    pub corner: DVec3,
    pub ways: [DVec3; 3],
    /// The wind in the middle of each cell, along the ways, against the
    /// weather's wind ten metres up as one.
    pub flow: Vec<[f32; 3]>,
    /// The weather's wind that it was worked out for: which way it blows.
    pub blows: DVec3,
}

fn index([x, y, z]: [usize; 3]) -> usize {
    (z * SIZE[1] + y) * SIZE[0] + x
}

impl Airs {
    /// The air round a place, given from the planet's centre. `blows`: the
    /// way that the weather's wind blows. `ground`: metres that a spot
    /// stands over the ground of the country there. `free`: metres from a
    /// spot to what is solid, below nought within it; it is told as well how
    /// far the spot stands over the ground.
    pub fn around(
        place: DVec3,
        blows: DVec3,
        ground: impl Fn(DVec3) -> f64,
        free: impl Fn(DVec3, f64) -> f64,
    ) -> Self {
        let up = place.normalize();
        let a = up.any_orthonormal_vector();
        let ways = [a, up.cross(a), up];
        let corner = place
            - ways[0] * (0.5 * SIZE[0] as f64 * CELL)
            - ways[1] * (0.5 * SIZE[1] as f64 * CELL)
            - ways[2] * (0.4 * SIZE[2] as f64 * CELL);
        let at = |c: [f64; 3]| corner + (ways[0] * c[0] + ways[1] * c[1] + ways[2] * c[2]) * CELL;
        let count = SIZE[0] * SIZE[1] * SIZE[2];
        let cells =
            || (0..count).map(|i| [i % SIZE[0], i / SIZE[0] % SIZE[1], i / (SIZE[0] * SIZE[1])]);
        // How much of each cell is open.
        let mut open = Vec::with_capacity(count);
        let mut over = Vec::with_capacity(count);
        // (The ground is asked once for all that stands over one another.)
        let foot: Vec<f64> = (0..SIZE[0] * SIZE[1])
            .map(|k| {
                ground(at([
                    (k % SIZE[0]) as f64 + 0.5,
                    (k / SIZE[0]) as f64 + 0.5,
                    0.5,
                ]))
            })
            .collect();
        for c in cells() {
            let pos = at(c.map(|v| v as f64 + 0.5));
            let high = foot[c[1] * SIZE[0] + c[0]] + c[2] as f64 * CELL;
            open.push((free(pos, high) / CELL + 0.5).clamp(0.0, 1.0));
            over.push(high);
        }
        // Under a roof nothing moves but what is pushed.
        let mut roofed = vec![false; count];
        for i in (0..count - SIZE[0] * SIZE[1]).rev() {
            let above = i + SIZE[0] * SIZE[1];
            roofed[i] = roofed[above] || open[above] < 0.5;
        }
        let blows = (blows - up * blows.dot(up)).normalize_or_zero();
        let level = [blows.dot(ways[0]), blows.dot(ways[1])];
        // ---- The weather's wind, with lees.
        let first: Vec<f64> = cells()
            .map(|c| {
                let i = index(c);
                if open[i] <= 0.0 || over[i] <= 0.0 || roofed[i] {
                    return 0.0;
                }
                let slowed = libm::log((over[i] + ROUGH) / ROUGH) / libm::log(10.0 / ROUGH);
                // Upwind, cell by cell, to the first thing in the way.
                let mut comes = 1.0f64;
                for step in 1..=(LEE / CELL) as usize {
                    let p = [
                        c[0] as f64 + 0.5 - level[0] * step as f64,
                        c[1] as f64 + 0.5 - level[1] * step as f64,
                    ];
                    if p[0] < 0.0 || p[1] < 0.0 {
                        break;
                    }
                    let q = [p[0] as usize, p[1] as usize, c[2]];
                    if q[0] >= SIZE[0] || q[1] >= SIZE[1] {
                        break;
                    }
                    let back = step as f64 * CELL / LEE;
                    let bars = 1.0 - open[index(q)];
                    comes = comes.min(1.0 - bars * (1.0 - back * back));
                }
                slowed.clamp(0.0, 1.4) * comes
            })
            .collect();
        // ---- What passes each side of a cell towards the next one up.
        // Sides on the box's own edge open into the country's air, but only
        // over its ground: under it the box does not know what follows, and
        // takes it for closed.
        let side = |d: usize| -> (Vec<f64>, Vec<f64>) {
            let mut wide = vec![0.0; count];
            let mut goes = vec![0.0; count];
            let along = if d < 2 { level[d] } else { 0.0 };
            for c in cells() {
                let i = index(c);
                if c[d] + 1 < SIZE[d] {
                    let mut n = c;
                    n[d] += 1;
                    let j = index(n);
                    wide[i] = open[i].min(open[j]);
                    goes[i] = wide[i] * 0.5 * (first[i] + first[j]) * along;
                }
            }
            (wide, goes)
        };
        let mut sides = [side(0), side(1), side(2)];
        let edge = |i: usize| if over[i] > 0.0 { open[i] } else { 0.0 };
        // ---- The pressure: over and over, each cell takes the one that
        // evens out what goes in and out of it, a little too far each time.
        let steps = [1, SIZE[0], SIZE[0] * SIZE[1]];
        let mut push = vec![0.0f64; count];
        let mut around: Vec<(usize, f64, f64)> = Vec::with_capacity(count);
        for c in cells() {
            let i = index(c);
            if open[i] <= 0.0 {
                continue;
            }
            // Air that is left over in the cell, and how freely it leaves.
            let (mut left, mut leaves) = (0.0, 0.0);
            for d in 0..3 {
                let along = if d < 2 { level[d] } else { 0.0 };
                let (wide, goes) = &sides[d];
                if c[d] + 1 < SIZE[d] {
                    left -= goes[i];
                    leaves += wide[i];
                } else {
                    left -= edge(i) * first[i] * along;
                    leaves += edge(i);
                }
                if c[d] > 0 {
                    left += goes[i - steps[d]];
                    leaves += wide[i - steps[d]];
                } else if d < 2 {
                    left += edge(i) * first[i] * along;
                    leaves += edge(i);
                }
            }
            if leaves > 1.0e-6 {
                around.push((i, left, leaves));
            }
        }
        for _ in 0..500 {
            let mut most = 0.0f64;
            for (i, left, leaves) in &around {
                let i = *i;
                let mut sum = *left;
                for d in 0..3 {
                    let wide = &sides[d].0;
                    if wide[i] > 0.0 {
                        sum += wide[i] * push[i + steps[d]];
                    }
                    if i >= steps[d] && wide[i - steps[d]] > 0.0 {
                        sum += wide[i - steps[d]] * push[i - steps[d]];
                    }
                }
                let change = 1.8 * (sum / leaves - push[i]);
                push[i] += change;
                most = most.max(change.abs());
            }
            if most < 5.0e-5 {
                break;
            }
        }
        for (d, (wide, goes)) in sides.iter_mut().enumerate() {
            for c in cells() {
                let i = index(c);
                if c[d] + 1 < SIZE[d] {
                    goes[i] += wide[i] * (push[i] - push[i + steps[d]]);
                }
            }
        }
        let flow = cells()
            .map(|c| {
                let i = index(c);
                if open[i] <= 0.02 {
                    return [0.0; 3];
                }
                std::array::from_fn(|d| {
                    let along = if d < 2 { level[d] } else { 0.0 };
                    let wide = |j: usize| sides[d].0[j];
                    // What passes a side, over how wide it is, is a speed.
                    let speed = |j: usize| sides[d].1[j] / wide(j).max(0.15);
                    let last = c[d] + 1 == SIZE[d];
                    let next = if last { first[i] * along } else { speed(i) };
                    let before = if c[d] == 0 {
                        first[i] * along
                    } else {
                        speed(i - steps[d])
                    };
                    (0.5 * (next + before)).clamp(-3.0, 3.0) as f32
                })
            })
            .collect();
        Self {
            corner,
            ways,
            flow,
            blows,
        }
    }

    /// The wind at a place against the weather's as one; nothing outside the
    /// box.
    pub fn at(&self, pos: DVec3) -> Option<DVec3> {
        let c = self.ways.map(|w| (pos - self.corner).dot(w) / CELL);
        let inside = (0..3).all(|d| (0.0..SIZE[d] as f64).contains(&c[d]));
        inside.then(|| {
            let f = self.flow[index(c.map(|v| v as usize))].map(f64::from);
            self.ways[0] * f[0] + self.ways[1] * f[1] + self.ways[2] * f[2]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 6_371_000.0;

    /// A box over level ground at the pole, with something in it. Places are
    /// told from its middle: along the wind, across it, and up.
    fn made(thing: impl Fn(DVec3) -> f64) -> impl Fn(f64, f64, f64) -> f64 {
        let foot = DVec3::Y * R;
        let blows = DVec3::X;
        let tell = move |pos: DVec3| {
            let off = pos - foot;
            DVec3::new(off.x, off.z, off.y)
        };
        let airs = Airs::around(
            foot + DVec3::Y * 2.0,
            blows,
            |pos| tell(pos).z,
            |pos, _| thing(tell(pos)),
        );
        move |x, across, up| {
            let pos = foot + DVec3::new(x, up, across);
            airs.at(pos).expect("in the box").length()
        }
    }

    /// Metres to a block of so many metres along, across and up, on ground.
    fn block(p: DVec3, long: f64, wide: f64, high: f64) -> f64 {
        let off = DVec3::new(p.x.abs() - long / 2.0, p.y.abs() - wide / 2.0, p.z - high);
        off.max_element()
    }

    #[test]
    fn over_open_ground_the_wind_is_the_weathers() {
        let wind = made(|p| p.z);
        assert!(
            (wind(0.0, 0.0, 11.0) - 1.0).abs() < 0.1,
            "{}",
            wind(0.0, 0.0, 11.0)
        );
        assert!(wind(0.0, 0.0, 1.0) < 0.75);
    }

    #[test]
    fn behind_a_wall_it_is_still_and_round_its_end_it_runs() {
        let wind = made(|p| p.z.min(block(p, 4.0, 30.0, 10.0)));
        let (lee, open) = (wind(7.0, 0.0, 3.0), wind(7.0, 34.0, 3.0));
        println!(
            "in the lee {lee:.2}, beside it {open:.2}, over it {:.2}",
            wind(0.0, 0.0, 13.0)
        );
        assert!(lee < 0.5 * open);
    }

    /// The same hill with a tunnel through it, and with the tunnel closed at
    /// its far end. Nobody says that it is a tunnel.
    #[test]
    fn it_blows_through_what_is_open_and_not_into_what_is_closed() {
        let hill = |end: f64| {
            move |p: DVec3| {
                let hole = (3.0 - (p.y.abs()).max((p.z - 3.0).abs())).min(end - p.x);
                p.z.min(block(p, 36.0, 60.0, 16.0)).max(hole.min(p.z))
            }
        };
        let (through, shut) = (made(hill(99.0)), made(hill(8.0)));
        let (a, b) = (through(0.0, 0.0, 3.0), shut(0.0, 0.0, 3.0));
        println!("open at both ends {a:.2}, at one {b:.2}");
        assert!(a > 0.25 && b < 0.08, "{a} {b}");
        // It dies away inwards.
        assert!(shut(-15.0, 0.0, 3.0) > b);
    }

    #[test]
    fn it_runs_faster_through_a_gap() {
        let gap = made(|p| {
            let wall = (p.x.abs() - 3.0).max(p.z - 14.0).max(3.0 - p.y.abs());
            p.z.min(wall)
        });
        let free = made(|p| p.z);
        let (a, b) = (gap(0.0, 0.0, 5.0), free(0.0, 0.0, 5.0));
        println!("in a gap {a:.2}, without the wall {b:.2}");
        assert!(a > 1.15 * b);
    }
}
