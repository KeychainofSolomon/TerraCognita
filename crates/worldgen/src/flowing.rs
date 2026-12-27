//! A liquid as a body: something that stands on the ground with a depth,
//! runs to where the ground is lower, and comes to rest.
//!
//! [`crate::liquid`] says what each liquid is; this is the body its table
//! was made to be given. One body serves every liquid. What differs is the
//! row: how thick it is, how heavy, whether it has a strength, and whether
//! it sets to stone as it cools.
//!
//! The body is a square grid of cells laid over a piece of ground. Each cell
//! knows the height of its ground, how deep the liquid stands on it, how hot
//! that liquid is, and how much of it has set. Liquid moves between
//! neighbours by the height of its surface. How fast is not decided here:
//! the world's [`Pull`] says it, by the rules of [`crate::gravity`].
//!
//! Lava is the first liquid to use it, and the reason heat is in it. Lava
//! cools from its surface while it moves; cooling thickens it, then gives it
//! a strength, then sets it; and how fast its skin forms against how fast it
//! moves decides what its surface becomes ([`Form`]). See
//! `docs/research/lava-as-a-liquid.md`.
//!
//! Left out: the liquid's own momentum (it has no waves and does not
//! overshoot); heat passing into the ground; pipes under a roof.

use crate::gravity::Pull;
use crate::liquid::Liquid;

/// Pa·s: how thick water is. The measure of [`Liquid::thickness`].
pub const WATER: f64 = 0.001;

/// W / (m² K⁴): how strongly a hot surface glows its heat away.
const GLOWS: f64 = 5.670_374e-8;

/// Kelvin: the air a hot liquid cools into.
const AIR: f64 = 290.0;

/// Seconds: how long bare lava takes to skin over. Not looked up: see the
/// research page, "owed".
const SKINS: f64 = 60.0;

/// m²/s: how fast set skin thickens on still lava. Measured on Hawaii:
/// metres = 0.0779 × √hours (`docs/research/volcanism.md`, section 8).
const ROOFS: f64 = 0.0779 * 0.0779 / 3600.0;

/// Pa for each metre of roof: the push a roof of set skin withstands
/// before lava bursts out from under it. From two things measured on
/// Hawaii, which agree. The edge of a small lobe gives way about every four
/// minutes, when its skin is 2 cm thick, to lava a fifth of a metre deep;
/// and a sheet stands a metre thick after one to two hours, when its skin
/// is 8 to 11 cm (`docs/research/lava-as-a-liquid.md`, section 7).
const BURSTS: f64 = 2.5e5;

/// The roof of a cell is torn up again where the liquid under it tears its
/// surface this many times over while a skin would form: a river.
const TORN_UP: f64 = 30.0;

/// W/m²: what the wind takes from a surface so hot, in kelvin, and the rain
/// that falls on it, in millimetres an hour. The faster the air goes over it
/// the more (Jürges, 1924); rain is gone as steam before it lies.
pub fn taken(hot: f64, wind: f64, rain: f64) -> f64 {
    /// Joules to warm a kilogram of water and make steam of it.
    const STEAMS: f64 = 2.6e6;
    let air = if wind > 0.0 { 5.7 + 3.8 * wind } else { 0.0 };
    air * (hot - AIR).max(0.0) + rain / 3600.0 * STEAMS
}

/// Metres: how thick the skin of still lava is after a time, in seconds.
pub fn skin(seconds: f64) -> f64 {
    (ROOFS * seconds).sqrt()
}

/// Pa: the push a roof of this thickness withstands.
pub fn withstands(roof: f64) -> f64 {
    BURSTS * roof
}

/// How a liquid that sets behaves as it cools.
#[derive(Clone, Copy, Debug)]
pub struct Sets {
    /// Kelvin: as hot as it leaves its vent.
    pub pours: f64,
    /// Kelvin: where it is stone.
    pub sets: f64,
    /// How many kelvin of cooling make it e times as thick.
    pub thickens: f64,
    /// Pa: its strength when it is about to set.
    pub strength: f64,
    /// The share of that strength it has as it pours.
    pub pours_strong: f64,
    /// J / (kg K): the heat it holds.
    pub holds: f64,
    /// The share of a perfect glow its surface gives off.
    pub glow: f64,
}

/// What a body is made of: a row of the liquids, with what the row does not
/// hold yet.
#[derive(Clone, Copy, Debug)]
pub struct Matter {
    pub row: Liquid,
    /// kg/m³.
    pub density: f64,
    /// Whether it cools to stone, and how.
    pub sets: Option<Sets>,
}

impl Matter {
    /// A row of the table as it stands: it does not set.
    pub fn of(row: Liquid, density: f64) -> Self {
        Self {
            row,
            density,
            sets: None,
        }
    }

    /// Lava, by the silica in it, in parts of a hundred. Runny lava leaves
    /// its vent near 1150 degrees and a hundred thousand times as thick as
    /// water; each ten parts of silica more make it some thousand times
    /// thicker and a hundred degrees cooler, and give it a strength even
    /// as it pours. Stone at some 200 degrees
    /// below the vent's heat. Left out: gas and crystals as things of their
    /// own; they are within the thickening.
    pub fn lava(silica: f64) -> Self {
        let more = ((silica - 50.0) / 10.0).clamp(-0.5, 2.5);
        let pours = 1423.0 - 100.0 * more;
        Self {
            row: Liquid {
                name: "lava",
                body: [0.020, 0.018, 0.017],
                mirror: 0.05,
                thickness: (1.0e5 * 1000.0f64.powf(more)) as f32,
                bubbles: 0.05,
                glow: [1.0, 0.33, 0.04],
            },
            density: 2600.0 - 80.0 * more,
            sets: Some(Sets {
                pours,
                sets: pours - 200.0,
                thickens: 25.0,
                strength: 2.0e3 * 10.0f64.powf(more),
                pours_strong: 0.2 * more.clamp(0.0, 1.0),
                holds: 1150.0,
                glow: 0.9,
            }),
        }
    }

    /// Pa·s, at this heat.
    pub fn stiffness(&self, heat: f64) -> f64 {
        let poured = f64::from(self.row.thickness) * WATER;
        match self.sets {
            Some(s) => poured * ((s.pours - heat).max(0.0) / s.thickens).exp(),
            None => poured,
        }
    }

    /// Pa: the push it withstands without moving, at this heat. It grows with the square of how far it has cooled towards
    /// setting.
    pub fn strength(&self, heat: f64) -> f64 {
        match self.sets {
            Some(s) => {
                let cooled = ((s.pours - heat) / (s.pours - s.sets)).clamp(0.0, 1.0);
                s.strength * (s.pours_strong + (1.0 - s.pours_strong) * cooled * cooled)
            }
            None => 0.0,
        }
    }
}

/// What the surface of a moving, cooling liquid becomes: the ladder of
/// forms, from skin that never closes to skin that closes at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// No liquid here.
    Bare,
    /// It runs far faster than it skins: an open river between its banks.
    River,
    /// The skin forms and is pushed into folds: ropes.
    Ropes,
    /// The skin holds in plates, torn apart at seams.
    Plates,
    /// It skins faster than it runs: it can only burst out of its skin.
    Toes,
    /// Stiff enough to have a strength and still being torn: rubble.
    Clinker,
}

/// A liquid standing and running on a square piece of ground.
pub struct Body {
    /// Cells along a side.
    pub side: usize,
    /// Metres from one cell to the next.
    pub spacing: f64,
    pub matter: Matter,
    /// Metres: the ground under each cell, without what has set on it.
    pub ground: Vec<f64>,
    /// Metres of liquid on each cell.
    pub depth: Vec<f64>,
    /// Kelvin: the heat of the liquid on each cell.
    pub heat: Vec<f64>,
    /// Metres of liquid that have set to stone on each cell.
    pub set: Vec<f64>,
    /// Metres of set skin lying on the liquid of each cell.
    pub roof: Vec<f64>,
    /// How much of its warmth what has set on each cell still has, from 1
    /// when it set to 0.
    pub warm: Vec<f64>,
    /// Metres a second: how fast the liquid last left each cell.
    pub speed: Vec<f64>,
    /// Whether set skin grows on it. On, but for comparing.
    pub roofed: bool,
    /// Metres: where the sea stands, if there is one. A liquid that sets
    /// does so at once where its top is under water.
    pub sea: Option<f64>,
    /// Metres a second of the wind over it, and millimetres of rain an hour.
    pub wind: f64,
    pub rain: f64,
    moved: Vec<f64>,
    carried: Vec<f64>,
    /// The cells that the last step worked on: first and last column, first
    /// and last row.
    worked: Option<[usize; 4]>,
    /// Works on every cell each step, for comparing against.
    whole: bool,
}

impl Body {
    /// An empty body over ground whose height at cell (x, y) is given.
    pub fn new(
        side: usize,
        spacing: f64,
        matter: Matter,
        ground: impl Fn(usize, usize) -> f64,
    ) -> Self {
        let cells = side * side;
        let mut heights = Vec::with_capacity(cells);
        for y in 0..side {
            for x in 0..side {
                heights.push(ground(x, y));
            }
        }
        Self {
            side,
            spacing,
            matter,
            ground: heights,
            depth: vec![0.0; cells],
            heat: vec![AIR; cells],
            set: vec![0.0; cells],
            roof: vec![0.0; cells],
            warm: vec![0.0; cells],
            speed: vec![0.0; cells],
            roofed: true,
            sea: None,
            wind: 0.0,
            rain: 0.0,
            moved: vec![0.0; cells],
            carried: vec![0.0; cells],
            worked: None,
            whole: false,
        }
    }

    /// The cells on which anything can happen in a step: those that hold
    /// liquid or stone still warm, and their neighbours. First and last
    /// column, first and last row; none if the body is empty and cold.
    /// Every other cell is left exactly as it is by a step, so working on
    /// these alone gives the same numbers to the last digit.
    fn busy(&self) -> Option<[usize; 4]> {
        let side = self.side;
        if self.whole {
            return Some([0, side - 1, 0, side - 1]);
        }
        let mut found: Option<[usize; 4]> = None;
        for y in 0..side {
            let row = y * side..(y + 1) * side;
            let live =
                |x: &usize| self.depth[row.start + x] > 0.0 || self.warm[row.start + x] > 0.0;
            let Some(first) = (0..side).find(live) else {
                continue;
            };
            let last = (0..side).rev().find(live).unwrap_or(first);
            found = Some(match found {
                None => [first, last, y, y],
                Some([a, b, top, _]) => [a.min(first), b.max(last), top, y],
            });
        }
        found.map(|[a, b, top, bottom]| {
            [
                a.saturating_sub(1),
                (b + 1).min(side - 1),
                top.saturating_sub(1),
                (bottom + 1).min(side - 1),
            ]
        })
    }

    pub fn cell(&self, x: usize, y: usize) -> usize {
        y * self.side + x
    }

    /// Metres: the top of what stands on a cell, liquid or stone.
    pub fn surface(&self, cell: usize) -> f64 {
        self.ground[cell] + self.lies(cell)
    }

    /// Metres of what lies on a cell's ground: stone, liquid and its roof.
    pub fn lies(&self, cell: usize) -> f64 {
        self.set[cell] + self.depth[cell] + self.roof[cell]
    }

    /// Pours liquid onto a cell, in m³, as hot as it leaves its vent.
    pub fn pour(&mut self, cell: usize, volume: f64) {
        let added = volume / (self.spacing * self.spacing);
        let hot = self.matter.sets.map_or(AIR, |s| s.pours);
        // What wells up breaks the skin over it.
        let roof = std::mem::take(&mut self.roof[cell]);
        let cold = self.matter.sets.map_or(AIR, |s| s.sets);
        let had = self.depth[cell];
        self.heat[cell] =
            (self.heat[cell] * had + cold * roof + hot * added) / (had + roof + added);
        self.depth[cell] = had + roof + added;
    }

    /// m³ of liquid, and of what has set.
    pub fn volumes(&self) -> (f64, f64) {
        let area = self.spacing * self.spacing;
        (
            self.depth.iter().sum::<f64>() * area,
            (self.set.iter().sum::<f64>() + self.roof.iter().sum::<f64>()) * area,
        )
    }

    /// Lets `seconds` pass under the pull of the world it lies on.
    pub fn step(&mut self, seconds: f64, pull: Pull) {
        let side = self.side;
        // What the last step left in its cells is wiped, there alone.
        if let Some([a, b, top, bottom]) = self.worked.take() {
            for y in top..=bottom {
                let row = y * side + a..=y * side + b;
                self.moved[row.clone()].fill(0.0);
                self.carried[row.clone()].fill(0.0);
                self.speed[row].fill(0.0);
            }
        }
        let Some([a, b, top, bottom]) = self.busy() else {
            return;
        };
        self.worked = Some([a, b, top, bottom]);
        for y in top..=bottom {
            for x in a..=b {
                let here = y * side + x;
                if x + 1 < side {
                    self.pass(here, here + 1, seconds, pull);
                }
                if y + 1 < side {
                    self.pass(here, here + side, seconds, pull);
                }
            }
        }
        for y in top..=bottom {
            for cell in y * side + a..=y * side + b {
                let had = self.depth[cell] * self.heat[cell];
                let depth = (self.depth[cell] + self.moved[cell]).max(0.0);
                if depth > 1.0e-9 {
                    self.heat[cell] = (had + self.carried[cell]) / depth;
                }
                self.depth[cell] = depth;
            }
        }
        if let Some(sets) = self.matter.sets {
            for y in top..=bottom {
                self.cool(y * side + a..=y * side + b, seconds, sets);
            }
        }
    }

    /// Liquid passing between two neighbours, from the higher surface to the
    /// lower.
    fn pass(&mut self, a: usize, b: usize, seconds: f64, pull: Pull) {
        let (from, to) = if self.surface(a) >= self.surface(b) {
            (a, b)
        } else {
            (b, a)
        };
        let deep = self.depth[from];
        if deep <= 1.0e-6 {
            return;
        }
        let drop = self.surface(from) - self.surface(to);
        let sine = drop / drop.hypot(self.spacing);
        let heat = self.heat[from];
        // A liquid with a strength does not move until it stands deeper
        // than that strength holds on this slope; above that, only its
        // upper part shears.
        let held = pull.holds(self.matter.strength(heat), self.matter.density, sine);
        if deep <= held {
            return;
        }
        // From under a roof onto bare ground it must burst the roof first.
        let roof = self.roof[from];
        if roof > 0.0
            && self.depth[to] <= 1.0e-6
            && pull.presses(self.matter.density, drop) < withstands(roof)
        {
            return;
        }
        let share = held / deep;
        let free = 1.0 - 1.5 * share + 0.5 * share.powi(3);
        // Under a roof it drags on the roof as on the floor.
        let dragged = if roof > 0.01 { 0.25 } else { 1.0 };
        let speed = dragged
            * free
            * pull.runs(deep, sine, self.matter.density, self.matter.stiffness(heat));
        // No more may pass than levels the two, shared among the four
        // neighbours a cell has; and never all that a cell holds in one
        // step, lest it empty and fill by turns.
        let passed = (speed * deep * seconds / self.spacing)
            .min(0.2 * deep)
            .min(0.2 * drop);
        if passed <= 0.0 {
            return;
        }
        self.speed[from] = self.speed[from].max(speed);
        self.moved[from] -= passed;
        self.moved[to] += passed;
        self.carried[from] -= passed * heat;
        self.carried[to] += passed * heat;
    }

    /// How much of a cell's surface is bare of skin: the time its skin
    /// takes against the time the liquid takes to move its own depth.
    fn tearing(&self, cell: usize) -> f64 {
        self.speed[cell] * SKINS / self.depth[cell].max(0.05)
    }

    /// Heat lost by glowing from the share of the surface that is torn
    /// bare; a roof of skin growing on the share that is not; and what has
    /// cooled to its setting point, or has no liquid left under its roof,
    /// becoming stone. Left out: the heat the roof draws from the liquid
    /// under it.
    fn cool(&mut self, cells: std::ops::RangeInclusive<usize>, seconds: f64, sets: Sets) {
        for cell in cells {
            // Stone loses its warmth over days, the slower the thicker.
            if self.warm[cell] > 0.0 {
                let days = 1.0 + 3.0 * self.set[cell];
                self.warm[cell] *= (-seconds / (86_400.0 * days)).exp();
            }
            let deep = self.depth[cell];
            if deep <= 1.0e-6 {
                continue;
            }
            let torn = self.tearing(cell);
            let bare = if self.roofed {
                torn / (1.0 + torn)
            } else {
                1.0
            };
            let mut hot = self.heat[cell];
            let mut deep = deep;
            // A river tears up the roof over it and carries it along: the
            // skin goes back into the liquid and cools it.
            if torn > TORN_UP && self.roof[cell] > 0.0 {
                let roof = self.roof[cell];
                hot = (hot * deep + sets.sets * roof) / (deep + roof);
                deep += roof;
                self.roof[cell] = 0.0;
            }
            let lost = bare
                * (sets.glow * GLOWS * (hot.powi(4) - AIR.powi(4))
                    + taken(hot, self.wind, self.rain));
            let cooled = hot - seconds * lost / (self.matter.density * sets.holds * deep.max(0.05));
            let grown =
                ((1.0 - bare) * ROOFS / (2.0 * self.roof[cell].max(0.005)) * seconds).min(deep);
            self.roof[cell] += grown;
            self.depth[cell] = deep - grown;
            // Under water it is quenched: water takes its heat at once.
            let drowned = self.sea.is_some_and(|sea| self.surface(cell) < sea);
            if drowned || cooled <= sets.sets || self.depth[cell] <= 1.0e-6 {
                self.set[cell] += self.depth[cell] + self.roof[cell];
                self.depth[cell] = 0.0;
                self.roof[cell] = 0.0;
                self.heat[cell] = AIR;
                self.warm[cell] = 1.0;
            } else {
                self.heat[cell] = cooled;
            }
        }
    }

    /// The state of what lies on a cell, as one number from its
    /// temperatures, for whatever draws it. From 1 to 0.80: open liquid, by
    /// how far it is above setting. From 0.80 to 0.45: liquid under a skin,
    /// as the skin thickens. From 0.45 to 0: set stone, as it loses its
    /// warmth. 0 where nothing lies, and for a liquid that does not set.
    pub fn state(&self, cell: usize) -> f64 {
        let Some(sets) = self.matter.sets else {
            return 0.0;
        };
        if self.depth[cell] > 1.0e-6 {
            if self.roof[cell] > 0.002 {
                return 0.45 + 0.35 * (-self.roof[cell] / 0.03).exp();
            }
            let above = (self.heat[cell] - sets.sets) / (sets.pours - sets.sets);
            return 0.80 + 0.20 * above.clamp(0.0, 1.0);
        }
        if self.set[cell] > 0.0 {
            return 0.45 * self.warm[cell];
        }
        0.0
    }

    /// What the surface of a cell is. The steps between the forms are those
    /// found for wax under cold water; for lava in air they are owed.
    pub fn form(&self, cell: usize) -> Form {
        if self.depth[cell] <= 1.0e-6 {
            return Form::Bare;
        }
        let strong = self.matter.strength(self.heat[cell])
            > 0.25 * self.matter.sets.map_or(f64::MAX, |s| s.strength);
        if strong && self.speed[cell] > 0.01 {
            return Form::Clinker;
        }
        match self.tearing(cell) {
            t if t > 30.0 => Form::River,
            t if t > 13.0 => Form::Ropes,
            t if t > 3.0 => Form::Plates,
            _ => Form::Toes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::liquid::{LIQUIDS, SEA};

    fn water() -> Matter {
        Matter::of(LIQUIDS[SEA], 1000.0)
    }

    /// A slope of one in ten falling towards greater y.
    fn slope(_: usize, y: usize) -> f64 {
        200.0 - 2.0 * y as f64
    }

    /// Lava poured at the top of a slope for some hours, then left a day.
    /// Gives the body and how far down the slope stone lies, in cells.
    fn poured(silica: f64, rate: f64, hours: f64, pull: Pull) -> (Body, usize) {
        let mut body = Body::new(96, 20.0, Matter::lava(silica), slope);
        let vent = body.cell(48, 4);
        let steps = (hours * 3600.0 / 5.0) as usize;
        for _ in 0..steps {
            body.pour(vent, rate * 5.0);
            body.step(5.0, pull);
        }
        for _ in 0..(24 * 3600 / 30) {
            body.step(30.0, pull);
        }
        let far = (0..96)
            .rev()
            .find(|&y| (0..96).any(|x| body.lies(body.cell(x, y)) > 0.05))
            .unwrap_or(0);
        (body, far)
    }

    #[test]
    #[ignore]
    fn told() {
        for (silica, rate, pull) in [
            (50.0, 5.0, 1.0),
            (50.0, 20.0, 1.0),
            (50.0, 40.0, 1.0),
            (60.0, 20.0, 1.0),
            (68.0, 20.0, 1.0),
            (60.0, 20.0, 0.379),
        ] {
            let (b, far) = poured(silica, rate, 2.0, Pull(crate::gravity::EARTH * pull));
            let covered = (0..b.set.len()).filter(|&c| b.lies(c) > 0.05).count();
            let thick = (0..b.set.len()).map(|c| b.lies(c)).fold(0.0, f64::max);
            let (l, st) = b.volumes();
            println!(
                "silica {silica} rate {rate} pull {pull}: row {far}, cells {covered}, mean {:.2} m, most {thick:.2} m, liquid {l:.0} stone {st:.0}",
                (l + st) / 400.0 / covered.max(1) as f64
            );
        }
    }

    /// Lava fed onto nearly level ground: how thick it lies at a spot when
    /// it arrives there, and one and two hours after.
    fn swollen(pull: Pull) -> [f64; 3] {
        swollen_in(pull, 10.0)
    }

    fn swollen_in(pull: Pull, spacing: f64) -> [f64; 3] {
        let side = (640.0 / spacing) as usize;
        let at = |metres: f64| (metres / spacing) as usize;
        let mut body = Body::new(side, spacing, Matter::lava(50.0), |_, y| {
            50.0 - 0.01 * spacing * y as f64
        });
        let vent = body.cell(side / 2, at(80.0));
        let spot = body.cell(side / 2, at(140.0));
        let mut came = None;
        let mut lay = [0.0; 3];
        for step in 0..(5 * 3600 / 2) {
            body.pour(vent, 5.0 * 2.0);
            body.step(2.0, pull);
            if came.is_none() && body.lies(spot) > 0.02 {
                came = Some(step);
            }
            if let Some(came) = came {
                for (n, after) in [15, 1800, 3600].into_iter().enumerate() {
                    if step == came + after {
                        lay[n] = body.lies(spot);
                    }
                }
            }
        }
        lay
    }

    /// Two cubic metres a second for two days down a slope of one in
    /// twenty, with a roof or without. Gives how far down it lies, in cells.
    fn fed_slowly(roofed: bool) -> (Body, usize) {
        let mut body = Body::new(96, 20.0, Matter::lava(50.0), |_, y| 100.0 - y as f64);
        body.roofed = roofed;
        let vent = body.cell(48, 4);
        for _ in 0..(48 * 3600 / 10) {
            body.pour(vent, 2.0 * 10.0);
            body.step(10.0, Pull::EARTH);
        }
        let far = (0..96)
            .rev()
            .find(|&y| (0..96).any(|x| body.lies(body.cell(x, y)) > 0.05))
            .unwrap_or(0);
        (body, far)
    }

    #[test]
    fn a_roof_holds_what_roofs_on_hawaii_were_seen_to_hold() {
        let earth = Pull::EARTH;
        // Four minutes old, it holds back a fifth of a metre of lava, and
        // gives way to a third.
        let young = withstands(skin(4.0 * 60.0));
        assert!(earth.presses(2600.0, 0.2) < 1.05 * young, "{young}");
        assert!(earth.presses(2600.0, 0.33) > young);
        // An hour and a half old, it holds back about a metre.
        let older = withstands(skin(1.5 * 3600.0));
        assert!(earth.presses(2600.0, 0.8) < older);
        assert!(earth.presses(2600.0, 1.2) > older);
    }

    #[test]
    fn fed_slowly_for_days_lava_under_a_roof_outruns_lava_that_grows_none() {
        let (_, roofed) = fed_slowly(true);
        let (_, bare) = fed_slowly(false);
        assert!(roofed > bare + 3, "{roofed} against {bare}");
    }

    #[test]
    fn the_state_of_lava_falls_from_open_through_skinned_to_cold() {
        let mut body = Body::new(8, 10.0, Matter::lava(50.0), |_, _| 0.0);
        let spot = body.cell(4, 4);
        assert_eq!(body.state(spot), 0.0);
        body.pour(spot, 200.0);
        // Just poured: open and as hot as it gets.
        assert!(body.state(spot) > 0.99);
        let mut last = body.state(spot);
        let mut seen = [false; 3];
        for _ in 0..(40 * 8640) {
            body.step(10.0, Pull::EARTH);
            let now = body.state(spot);
            // It only ever cools.
            assert!(now <= last + 1.0e-9, "{last} then {now}");
            last = now;
            seen[0] |= now > 0.8;
            seen[1] |= now > 0.45 && now <= 0.8;
            seen[2] |= now > 0.0 && now <= 0.45;
        }
        assert_eq!(seen, [true; 3]);
        // Forty days on it is stone and nearly cold.
        assert!(last < 0.1, "{last}");
    }

    #[test]
    fn lava_that_reaches_the_sea_builds_a_shelf_to_the_waters_surface() {
        // Ground falling one in ten into a sea that stands at 0: the shore
        // is at row 20.
        let mut body = Body::new(64, 20.0, Matter::lava(50.0), |_, y| 40.0 - 2.0 * y as f64);
        body.sea = Some(0.0);
        let vent = body.cell(32, 6);
        for _ in 0..(6 * 720) {
            body.pour(vent, 40.0 * 5.0);
            body.step(5.0, Pull::EARTH);
        }
        let under = |b: &Body, c: usize| b.ground[c] < 0.0;
        let cells = 64 * 64;
        // No liquid stands with its top under water.
        assert!(
            (0..cells).all(|c| body.depth[c] <= 1.0e-6 || body.surface(c) >= 0.0),
            "liquid under water"
        );
        // Stone lies on what was sea floor, and some of it has built up
        // to the water's surface.
        let built: Vec<usize> = (0..cells)
            .filter(|&c| under(&body, c) && body.set[c] > 0.05)
            .collect();
        assert!(built.len() > 5, "{} cells", built.len());
        assert!(
            built.iter().any(|&c| body.ground[c] + body.set[c] >= -0.5),
            "no shelf at the surface"
        );
    }

    #[test]
    fn a_sheet_on_gentle_ground_swells_under_its_roof() {
        // Seen on Hawaii: it arrives 20 to 30 cm thick and stands a metre
        // thick an hour or two later.
        let here = swollen(Pull::EARTH);
        assert!(here[0] < 0.7, "{here:?}");
        assert!(here[1] > 1.0 && here[1] < 3.0, "{here:?}");
        assert!(here[2] > here[1], "{here:?}");
        // Under a lighter pull the same roof holds back a deeper sheet.
        let there = swollen(Pull(3.72));
        assert!(there[2] > 1.1 * here[2], "{here:?} against {there:?}");
    }

    #[test]
    #[ignore]
    fn told_swelling() {
        println!(
            "swells on Earth {:?}, on Mars {:?}",
            swollen(Pull::EARTH),
            swollen(Pull(3.72))
        );
        println!("in cells of 5 m {:?}", swollen_in(Pull::EARTH, 5.0));
        for roofed in [true, false] {
            let (b, far) = fed_slowly(roofed);
            let (l, st) = b.volumes();
            println!("slow feed, roofed {roofed}: row {far}, liquid {l:.0}, stone {st:.0}");
        }
    }

    /// Working only where something can happen must not change a digit.
    #[test]
    fn a_step_on_the_busy_cells_alone_gives_the_same_as_on_all() {
        let pull = Pull(crate::gravity::EARTH);
        let run = |whole: bool| {
            let mut body = Body::new(256, 40.0, Matter::lava(50.0), slope);
            body.whole = whole;
            body.sea = Some(slope(0, 200));
            let vent = body.cell(128, 30);
            let began = std::time::Instant::now();
            for i in 0..3000 {
                if i < 2000 {
                    body.pour(vent, 300.0);
                }
                body.step(10.0, pull);
            }
            (body, began.elapsed().as_secs_f64() * 1000.0 / 3000.0)
        };
        let ((some, quick), (all, slow)) = (run(false), run(true));
        println!("a step: {quick:.3} ms on the busy cells, {slow:.3} ms on all");
        assert!(some.depth.iter().any(|d| *d > 0.0));
        for (a, b) in [
            (&some.depth, &all.depth),
            (&some.heat, &all.heat),
            (&some.set, &all.set),
            (&some.roof, &all.roof),
            (&some.warm, &all.warm),
            (&some.speed, &all.speed),
        ] {
            assert!(a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits()));
        }
    }

    #[test]
    fn what_is_poured_is_all_there_afterwards() {
        let (body, _) = poured(50.0, 20.0, 2.0, Pull::EARTH);
        let (liquid, stone) = body.volumes();
        let poured = 20.0 * 2.0 * 3600.0;
        assert!(
            ((liquid + stone) / poured - 1.0).abs() < 1.0e-6,
            "{liquid} {stone}"
        );
    }

    #[test]
    fn water_in_a_hollow_comes_to_rest_level() {
        let bowl = |x: usize, y: usize| {
            let (dx, dy) = (x as f64 - 16.0, y as f64 - 16.0);
            0.05 * (dx * dx + dy * dy)
        };
        let mut body = Body::new(32, 10.0, water(), bowl);
        let rim = body.cell(6, 16);
        body.pour(rim, 4000.0);
        for _ in 0..20_000 {
            body.step(1.0, Pull::EARTH);
        }
        let wet: Vec<usize> = (0..32 * 32).filter(|&c| body.depth[c] > 0.01).collect();
        assert!(wet.len() > 9, "{}", wet.len());
        let top = wet
            .iter()
            .map(|&c| body.surface(c))
            .fold(f64::MIN, f64::max);
        let low = wet
            .iter()
            .map(|&c| body.surface(c))
            .fold(f64::MAX, f64::min);
        assert!(top - low < 0.02, "{low} to {top}");
        // And it lies in the middle, not where it was poured.
        assert!(body.depth[rim] < 0.01);
        assert!(body.depth[body.cell(16, 16)] > 1.0);
    }

    #[test]
    fn lava_runs_downhill_and_stops_because_it_cooled() {
        let (mut body, far) = poured(50.0, 20.0, 2.0, Pull::EARTH);
        assert!(far > 10, "it ran to row {far}");
        assert!(far < 95, "it ran off the ground");
        // Its front is stone, and two days on it has come no further.
        assert!((0..96).any(|x| body.set[body.cell(x, far)] > 0.05));
        for _ in 0..(48 * 120) {
            body.step(30.0, Pull::EARTH);
        }
        let later = (0..96)
            .rev()
            .find(|&y| (0..96).any(|x| body.lies(body.cell(x, y)) > 0.05))
            .unwrap();
        assert!(later <= far + 1, "{far} then {later}");
        // Nothing went uphill of the vent.
        assert!((0..96).all(|x| body.lies(body.cell(x, 0)) < 0.05));
    }

    #[test]
    fn fed_faster_it_runs_further() {
        let (_, slow) = poured(50.0, 5.0, 2.0, Pull::EARTH);
        let (_, fast) = poured(50.0, 20.0, 2.0, Pull::EARTH);
        assert!(fast > slow + 3, "{slow} against {fast}");
    }

    #[test]
    fn stiff_lava_piles_up_where_runny_lava_runs() {
        let (runny, far) = poured(50.0, 20.0, 2.0, Pull::EARTH);
        let (stiff, near) = poured(68.0, 20.0, 2.0, Pull::EARTH);
        assert!(near < far, "{near} against {far}");
        let thick = |b: &Body| (0..b.set.len()).map(|c| b.lies(c)).fold(0.0, f64::max);
        assert!(
            thick(&stiff) > 3.0 * thick(&runny),
            "{} against {}",
            thick(&stiff),
            thick(&runny)
        );
    }

    #[test]
    fn it_goes_round_what_stands_in_its_way() {
        // A wall across the slope with one gap at its left end.
        let walled = |x: usize, y: usize| slope(x, y) + if y == 14 && x > 10 { 30.0 } else { 0.0 };
        let mut body = Body::new(48, 20.0, Matter::lava(50.0), walled);
        let vent = body.cell(30, 4);
        for _ in 0..(3 * 720) {
            body.pour(vent, 40.0 * 5.0);
            body.step(5.0, Pull::EARTH);
        }
        let below = |from: usize, to: usize| -> f64 {
            (18..40)
                .flat_map(|y| (from..to).map(move |x| (x, y)))
                .map(|(x, y)| body.lies(body.cell(x, y)))
                .sum()
        };
        assert!(below(0, 11) > 1.0, "nothing came through the gap");
        assert!(below(0, 11) > below(30, 48), "it came through the wall");
    }

    #[test]
    fn under_a_lighter_pull_the_same_lava_lies_thicker() {
        let (here, _) = poured(60.0, 20.0, 2.0, Pull::EARTH);
        let (there, _) = poured(60.0, 20.0, 2.0, Pull(3.72));
        let mean = |b: &Body| {
            let lies: Vec<f64> = (0..b.set.len())
                .map(|c| b.lies(c))
                .filter(|&d| d > 0.05)
                .collect();
            lies.iter().sum::<f64>() / lies.len().max(1) as f64
        };
        assert!(
            mean(&there) > 1.2 * mean(&here),
            "{} against {}",
            mean(&there),
            mean(&here)
        );
    }

    #[test]
    fn near_its_vent_lava_is_a_river_and_at_its_edge_it_creeps_in_toes() {
        let mut body = Body::new(48, 20.0, Matter::lava(50.0), slope);
        let vent = body.cell(24, 4);
        for _ in 0..720 {
            body.pour(vent, 40.0 * 5.0);
            body.step(5.0, Pull::EARTH);
        }
        assert_eq!(body.form(body.cell(24, 6)), Form::River);
        let forms: Vec<Form> = (0..48 * 48).map(|c| body.form(c)).collect();
        assert!(forms.contains(&Form::Toes) || forms.contains(&Form::Clinker));
        assert!(forms.iter().filter(|&&f| f == Form::Bare).count() > 1000);
    }
}
