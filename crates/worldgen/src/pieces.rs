//! Lava near whoever watches, as pieces.
//!
//! The cells of [`crate::flowing`] say how much lava is where at any
//! distance. Close by, a cell is far too coarse: there the lava is carried
//! by pieces, each a small amount of lava with a place, a heat and a skin.
//! They are one layer: a piece does not know what is over or under it, only
//! how thick the lava stands where it is, which is summed from its
//! neighbours. That is the way of those who reckon shallow lava with
//! pieces (see `CHANGELOG.md`, "Lava near the watcher as pieces").
//!
//! What moves a piece is the slope of the lava's surface: the ground's
//! height and the lava's thickness together. How fast, the world's
//! [`Pull`] says for lava of its heat. Thick lava drags on what is beside
//! it; that is got by evening each piece's speed with its neighbours'.
//! Cooling and the skin follow the rules the cells use.
//!
//! Left out: pieces of different sizes; lava over lava (one tongue rolling
//! on another); the handing over to and from the cells; anything drawn.

use crate::flowing::{Matter, skin};
use crate::gravity::Pull;

/// W / (m² K⁴), and the air's heat in kelvin: as the cells have them.
const GLOWS: f64 = 5.670_374e-8;
const AIR: f64 = 290.0;
/// Seconds bare lava takes to skin over: the cells' stand-in.
const SKINS: f64 = 60.0;
/// How much of its neighbours' speed a piece takes on in a step.
const DRAGS: f32 = 0.5;

/// The ground under the pieces: its height in metres and its slope, east
/// and north, at a place given in metres.
pub trait Ground: Sync {
    fn at(&self, x: f32, y: f32) -> (f32, [f32; 2]);
}

impl<F: Fn(f32, f32) -> (f32, [f32; 2]) + Sync> Ground for F {
    fn at(&self, x: f32, y: f32) -> (f32, [f32; 2]) {
        self(x, y)
    }
}

/// One layer of pieces of lava.
pub struct Pieces {
    pub matter: Matter,
    /// Metres: how far a piece reaches for its neighbours.
    pub reach: f32,
    /// Cubic metres of lava in each piece.
    pub volume: f32,
    /// Metres east and north.
    pub place: Vec<[f32; 2]>,
    /// Metres a second.
    pub speed: Vec<[f32; 2]>,
    /// Kelvin.
    pub heat: Vec<f32>,
    /// Seconds that each piece's surface has gone untorn.
    pub still: Vec<f32>,
    /// Metres: how thick lava stands at each piece.
    pub thick: Vec<f32>,
    /// Whether a piece has set to stone and no longer moves.
    pub set: Vec<bool>,
    surface: Vec<f32>,
    order: Vec<u32>,
    starts: Vec<u32>,
    low: [f32; 2],
    wide: usize,
    high: usize,
}

impl Pieces {
    /// No pieces yet, of lava that fills a square of `spacing` metres a
    /// metre deep with `spacing²` cubic metres in a piece.
    pub fn new(matter: Matter, spacing: f32) -> Self {
        Self {
            matter,
            reach: 2.0 * spacing,
            volume: spacing * spacing * spacing,
            place: Vec::new(),
            speed: Vec::new(),
            heat: Vec::new(),
            still: Vec::new(),
            thick: Vec::new(),
            set: Vec::new(),
            surface: Vec::new(),
            order: Vec::new(),
            starts: Vec::new(),
            low: [0.0; 2],
            wide: 1,
            high: 1,
        }
    }

    pub fn len(&self) -> usize {
        self.place.len()
    }

    pub fn is_empty(&self) -> bool {
        self.place.is_empty()
    }

    /// Puts in a piece of lava as hot as it leaves its vent.
    pub fn pour(&mut self, x: f32, y: f32) {
        self.place.push([x, y]);
        self.speed.push([0.0; 2]);
        self.heat
            .push(self.matter.sets.map_or(AIR, |s| s.pours) as f32);
        self.still.push(0.0);
        self.thick.push(0.0);
        self.set.push(false);
        self.surface.push(0.0);
    }

    /// Cubic metres of lava in all pieces.
    pub fn volume(&self) -> f64 {
        f64::from(self.volume) * self.len() as f64
    }

    /// The state of a piece, as [`crate::flowing::Body::state`] gives it
    /// for a cell: 1 to 0.80 open, to 0.45 under a skin, below that stone.
    pub fn state(&self, piece: usize) -> f32 {
        let Some(sets) = self.matter.sets else {
            return 0.0;
        };
        if self.set[piece] {
            return 0.4;
        }
        let roof = skin(f64::from(self.still[piece]));
        if roof > 0.002 {
            return (0.45 + 0.35 * (-roof / 0.03).exp()) as f32;
        }
        let above = (f64::from(self.heat[piece]) - sets.sets) / (sets.pours - sets.sets);
        (0.80 + 0.20 * above.clamp(0.0, 1.0)) as f32
    }

    /// Sorts the pieces into squares as wide as they reach, so that each
    /// finds its neighbours in the nine squares round it.
    fn sort(&mut self) {
        let n = self.len();
        let (mut low, mut top) = ([f32::MAX; 2], [f32::MIN; 2]);
        for p in &self.place {
            for k in 0..2 {
                low[k] = low[k].min(p[k]);
                top[k] = top[k].max(p[k]);
            }
        }
        self.low = low;
        self.wide = ((top[0] - low[0]) / self.reach) as usize + 1;
        self.high = ((top[1] - low[1]) / self.reach) as usize + 1;
        let squares = self.wide * self.high;
        self.starts.clear();
        self.starts.resize(squares + 1, 0);
        let square = |p: &[f32; 2]| {
            let i = ((p[0] - low[0]) / self.reach) as usize;
            let j = ((p[1] - low[1]) / self.reach) as usize;
            j * self.wide + i
        };
        for p in &self.place {
            self.starts[square(p) + 1] += 1;
        }
        for s in 0..squares {
            self.starts[s + 1] += self.starts[s];
        }
        let mut next = self.starts.clone();
        self.order.clear();
        self.order.resize(n, 0);
        for (i, p) in self.place.iter().enumerate() {
            let s = square(p);
            self.order[next[s] as usize] = i as u32;
            next[s] += 1;
        }
    }

    /// Calls `with` for every piece within reach of a place, with its
    /// number and the square of its distance.
    fn near(&self, at: [f32; 2], mut with: impl FnMut(usize, f32, [f32; 2])) {
        let i = ((at[0] - self.low[0]) / self.reach) as isize;
        let j = ((at[1] - self.low[1]) / self.reach) as isize;
        let far = self.reach * self.reach;
        for dj in -1..=1 {
            for di in -1..=1 {
                let (a, b) = (i + di, j + dj);
                if a < 0 || b < 0 || a >= self.wide as isize || b >= self.high as isize {
                    continue;
                }
                let s = b as usize * self.wide + a as usize;
                for &other in &self.order[self.starts[s] as usize..self.starts[s + 1] as usize] {
                    let q = self.place[other as usize];
                    let d = [q[0] - at[0], q[1] - at[1]];
                    let r2 = d[0] * d[0] + d[1] * d[1];
                    if r2 < far {
                        with(other as usize, r2, d);
                    }
                }
            }
        }
    }

    /// Lets `seconds` pass, on so many threads.
    pub fn step(&mut self, seconds: f32, pull: Pull, ground: &dyn Ground, threads: usize) {
        let n = self.len();
        if n == 0 {
            return;
        }
        self.sort();
        let reach = self.reach;
        // The weight of a neighbour by its distance: all at no distance,
        // none at the reach, and summing to one over the plane.
        let scale = 4.0 / (std::f32::consts::PI * reach.powi(8));
        let weigh = |r2: f32| scale * (reach * reach - r2).powi(3);
        let threads = threads.max(1).min(n);
        let share = n.div_ceil(threads);

        // How thick the lava stands at each piece, and its surface.
        let mut thick = std::mem::take(&mut self.thick);
        let mut surface = std::mem::take(&mut self.surface);
        std::thread::scope(|scope| {
            let this = &*self;
            for (part, (thick, surface)) in thick
                .chunks_mut(share)
                .zip(surface.chunks_mut(share))
                .enumerate()
            {
                scope.spawn(move || {
                    for (k, (t, s)) in thick.iter_mut().zip(surface.iter_mut()).enumerate() {
                        let at = this.place[part * share + k];
                        let mut sum = 0.0;
                        this.near(at, |_, r2, _| sum += weigh(r2));
                        *t = sum * this.volume;
                        *s = ground.at(at[0], at[1]).0 + *t;
                    }
                });
            }
        });
        self.thick = thick;
        self.surface = surface;

        // The slope of the surface at each piece, the speed that gives,
        // and that speed evened with the neighbours'.
        let density = self.matter.density;
        let mut speed = vec![[0.0f32; 2]; n];
        std::thread::scope(|scope| {
            let this = &*self;
            for (part, speed) in speed.chunks_mut(share).enumerate() {
                scope.spawn(move || {
                    for (k, out) in speed.iter_mut().enumerate() {
                        let i = part * share + k;
                        if this.set[i] {
                            continue;
                        }
                        let at = this.place[i];
                        let deep = this.thick[i].max(1.0e-3);
                        // The slope of the lava's own thickness, from how
                        // its neighbours' thickness differs with place.
                        let (mut gx, mut gy, mut mean, mut weight) = (0.0, 0.0, [0.0f32; 2], 0.0);
                        this.near(at, |j, r2, d| {
                            let w = weigh(r2);
                            let pulls = -6.0 * scale * (reach * reach - r2).powi(2);
                            let share = this.volume * (this.thick[j] - deep)
                                / this.thick[j].max(1.0e-3)
                                * pulls;
                            gx -= share * d[0];
                            gy -= share * d[1];
                            mean[0] += w * this.speed[j][0];
                            mean[1] += w * this.speed[j][1];
                            weight += w;
                        });
                        let (_, tilt) = ground.at(at[0], at[1]);
                        let slope = [tilt[0] + gx, tilt[1] + gy];
                        let steep = (slope[0] * slope[0] + slope[1] * slope[1]).sqrt();
                        let sine = f64::from(steep / (1.0 + steep * steep).sqrt());
                        let heat = f64::from(this.heat[i]);
                        let held = pull.holds(this.matter.strength(heat), density, sine);
                        let mut runs = 0.0;
                        if f64::from(deep) > held && steep > 1.0e-6 {
                            // Under a skin it drags on the skin as on the floor.
                            let roofed = if skin(f64::from(this.still[i])) > 0.01 {
                                0.25
                            } else {
                                1.0
                            };
                            runs = (roofed
                                * pull.runs(
                                    f64::from(deep),
                                    sine,
                                    density,
                                    this.matter.stiffness(heat),
                                )) as f32;
                        }
                        let own = [
                            -slope[0] / steep.max(1.0e-6) * runs,
                            -slope[1] / steep.max(1.0e-6) * runs,
                        ];
                        let w = weight.max(1.0e-12);
                        out[0] = own[0] + DRAGS * (mean[0] / w - own[0]);
                        out[1] = own[1] + DRAGS * (mean[1] / w - own[1]);
                    }
                });
            }
        });

        // Moving, cooling and setting.
        let sets = self.matter.sets;
        for (i, wanted) in speed.iter().enumerate() {
            if self.set[i] {
                continue;
            }
            // No further in a step than half its reach.
            let fast = (wanted[0] * wanted[0] + wanted[1] * wanted[1]).sqrt();
            let most = 0.5 * reach / seconds;
            let slowed = if fast > most { most / fast } else { 1.0 };
            self.speed[i] = [wanted[0] * slowed, wanted[1] * slowed];
            self.place[i][0] += self.speed[i][0] * seconds;
            self.place[i][1] += self.speed[i][1] * seconds;
            let Some(sets) = sets else {
                continue;
            };
            let deep = f64::from(self.thick[i].max(0.05));
            let torn = f64::from(fast * slowed) * SKINS / deep;
            let bare = torn / (1.0 + torn);
            // Its surface goes untorn for as long as it moves slowly.
            self.still[i] = (self.still[i] + seconds * (1.0 - bare) as f32) * (1.0 - bare) as f32;
            let hot = f64::from(self.heat[i]);
            let lost = bare * sets.glow * GLOWS * (hot.powi(4) - AIR.powi(4));
            let cooled = hot - f64::from(seconds) * lost / (density * sets.holds * deep);
            self.heat[i] = cooled as f32;
            // Stone when cooled through, or when its skin is as thick as
            // the lava stands.
            if cooled <= sets.sets || skin(f64::from(self.still[i])) >= deep {
                self.set[i] = true;
                self.speed[i] = [0.0; 2];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A slope of one in ten falling to the north, with a shallow trough
    /// down its middle.
    fn slope(x: f32, y: f32) -> (f32, [f32; 2]) {
        (100.0 - 0.1 * y + 0.002 * x * x, [0.004 * x, -0.1])
    }

    /// A square pad of lava some metres across, a metre deep.
    fn pad(side: usize, spacing: f32) -> Pieces {
        let mut pieces = Pieces::new(Matter::lava(50.0), spacing);
        for j in 0..side {
            for i in 0..side {
                // A metre deep: as many layers of pieces as that takes,
                // laid on each other with a little shift.
                for layer in 0..(1.0 / spacing) as usize {
                    let shift = 0.37 * spacing * layer as f32;
                    pieces.pour(
                        (i as f32 - side as f32 / 2.0) * spacing + shift,
                        j as f32 * spacing + 0.5 * shift,
                    );
                }
            }
        }
        pieces
    }

    #[test]
    fn a_pad_of_lava_stands_about_as_thick_as_it_was_poured() {
        let mut pieces = pad(24, 0.5);
        pieces.step(0.01, Pull::EARTH, &slope, 2);
        let middle = pieces.len() / 2 + 12;
        assert!(
            (pieces.thick[middle] - 1.0).abs() < 0.2,
            "{}",
            pieces.thick[middle]
        );
    }

    #[test]
    fn pieces_run_downhill_keep_their_lava_and_slow_as_they_cool() {
        let mut pieces = pad(24, 0.5);
        let poured = pieces.volume();
        let north =
            |p: &Pieces| p.place.iter().map(|q| f64::from(q[1])).sum::<f64>() / p.len() as f64;
        let began = north(&pieces);
        let mut early = 0.0;
        for step in 0..3000 {
            pieces.step(0.2, Pull::EARTH, &slope, 2);
            if step == 299 {
                early = north(&pieces) - began;
            }
        }
        let late = north(&pieces);
        // A minute in it has run downhill.
        assert!(early > 5.0, "{early}");
        // In the last minute of ten it runs far slower than in the first.
        let mut last = pieces.place.clone();
        for _ in 0..300 {
            pieces.step(0.2, Pull::EARTH, &slope, 2);
        }
        std::mem::swap(&mut last, &mut pieces.place);
        let then: f64 = last.iter().map(|q| f64::from(q[1])).sum::<f64>() / last.len() as f64;
        assert!(then - late < 0.5 * early, "{early} then {}", then - late);
        assert_eq!(pieces.volume(), poured);
        // Some of it has a skin by now, and its state says so.
        assert!((0..pieces.len()).any(|i| pieces.state(i) < 0.8));
    }

    #[test]
    fn one_thread_and_several_give_the_same() {
        let (mut one, mut two) = (pad(16, 0.5), pad(16, 0.5));
        for _ in 0..50 {
            one.step(0.2, Pull::EARTH, &slope, 1);
            two.step(0.2, Pull::EARTH, &slope, 3);
        }
        assert_eq!(one.place, two.place);
    }
}
