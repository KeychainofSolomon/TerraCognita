//! A gate: a round mouth in one place that opens on another place.
//!
//! This file holds only the rule for how sight bends at a gate. It
//! does not draw anything. Given where the watcher stands and the
//! angle at which they look, it says whether the line of sight goes
//! through to the far place or swings round and stays in the near
//! one, and at what angle it finally meets that place's sky.
//!
//! The rule is the one worked through in `docs/research/portals.md`,
//! where the sources are named. A gate has three numbers, all in
//! metres:
//!
//! - `mouth`: the radius of the round opening.
//! - `throat`: how long the tunnel is between its two mouths. Short
//!   makes a window, long makes a tunnel walled with copies.
//! - `bends`: how far out from the rim the space is still bent. Wide
//!   smears the near sky in a broad ring, narrow gives a crisp edge.
//!
//! Everything is by formula. The same gate seen from the same place
//! gives the same answer every time.

use glam::{DMat3, DVec3};
use std::f64::consts::PI;

pub mod built;
pub mod stand;

/// How tall a person is taken to be, metres.
pub const PERSON: f64 = 1.8;

/// No gate's mouth is wider than this many persons are tall (the
/// owner's rule).
pub const GREATEST: f64 = 2.0;

/// Ties `bends` to the rule's own inner number.
const BENDS_TO_INNER: f64 = 1.42953;

/// How many lines of sight a table holds on each side of the rim.
pub const LINES: usize = 400;

/// How finely the table closes on the rim. The last line stands this
/// many halvings-by-e from the rim; nearer than that is one smear.
const CLOSES: f64 = 16.0;
/// How near the sums come for a table: a hundredth of a dot of a picture.
const DRAWN: f64 = 1e-6;

/// A gate's shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gate {
    /// Radius of the opening, metres.
    pub mouth: f64,
    /// Length of the tunnel between the two mouths, metres.
    pub throat: f64,
    /// How far out from the rim space is still bent, metres.
    pub bends: f64,
}

/// Which place a line of sight ends in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The watcher's own place.
    Near,
    /// The place the gate opens on.
    Far,
}

/// Where one line of sight ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sight {
    /// Which place it ends in.
    pub side: Side,
    /// How far round the mouth it swung on the way, radians. Each
    /// further half turn is one more copy of that place's sky.
    pub swing: f64,
    /// The angle at which it meets that place's sky, radians, counted
    /// from the straight line through the mouth's middle, toward the
    /// side the watcher looked. For the near place with no gate this
    /// is simply the angle looked at.
    pub lands: f64,
}

impl Gate {
    /// A gate, with nonsense numbers made safe, and its mouth held to
    /// the greatest width allowed.
    pub fn new(mouth: f64, throat: f64, bends: f64) -> Self {
        let mouth = mouth.clamp(1e-6, PERSON * GREATEST * 0.5);
        Self {
            mouth,
            throat: throat.max(0.0),
            bends: bends.max(mouth * 1e-4),
        }
    }

    /// How wide the tunnel is, as a radius, at a length `along` it
    /// counted from its middle. In the throat it is the mouth's
    /// radius; far outside it grows as fast as the length, which is
    /// ordinary space.
    pub fn wide(&self, along: f64) -> f64 {
        let out = along.abs() - self.throat * 0.5;
        if out <= 0.0 {
            return self.mouth;
        }
        let inner = self.bends / BENDS_TO_INNER;
        let x = 2.0 * out / (PI * inner);
        self.mouth + inner * (x * x.atan() - 0.5 * (1.0 + x * x).ln())
    }

    /// The angle from the mouth's middle at which its edge is seen by
    /// a watcher standing `away` metres from the mouth.
    pub fn rim(&self, away: f64) -> f64 {
        (self.mouth / self.wide(self.throat * 0.5 + away.max(0.0)))
            .clamp(0.0, 1.0)
            .asin()
    }

    /// Where one line of sight ends, for a watcher `away` metres from
    /// the mouth looking at `aim` radians from the mouth's middle
    /// (nothing is straight at it, half a turn is straight away).
    pub fn sight(&self, away: f64, aim: f64) -> Sight {
        self.sight_along(self.throat * 0.5 + away.max(0.0), aim)
    }

    /// The same for a watcher anywhere: `along` is their place on the
    /// length of the tunnel, counted from its middle. More than half
    /// the throat is outside in the near place, less than minus half
    /// the throat is outside in the far place, between is inside the
    /// tunnel. `aim` is counted from the way onward, toward the far
    /// place. This one number carries a traveller all the way through
    /// with no break.
    pub fn sight_along(&self, along: f64, aim: f64) -> Sight {
        self.sight_within(along, aim, 1e-10)
    }

    /// The same, with the sums stopped where they are as near as that.
    fn sight_within(&self, along: f64, aim: f64, near: f64) -> Sight {
        let aim = aim.clamp(0.0, PI);
        let (onward, swing) = if aim <= PI * 0.5 {
            self.heading_on(along, aim, near)
        } else {
            // Looking back is looking onward in the gate seen from
            // its other end.
            let (back, swing) = self.heading_on(-along, PI - aim, near);
            (!back, swing)
        };
        if onward {
            // Seen through, the far sky is turned about: what lies
            // to one side there shows on the other side here.
            Sight {
                side: Side::Far,
                swing,
                lands: -swing,
            }
        } else {
            Sight {
                side: Side::Near,
                swing,
                lands: PI - swing,
            }
        }
    }

    /// For a line of sight that starts out toward the far place (aim
    /// no more than a quarter turn): whether it gets there, and its
    /// swing.
    fn heading_on(&self, along: f64, aim: f64, near: f64) -> (bool, f64) {
        let half = self.throat * 0.5;
        // The one number of a line of sight: it is the same all along.
        let mut b = self.wide(along) * aim.sin();
        if along > half && b >= self.mouth {
            // Comes close, turns, and goes back out.
            let turn = self.turns_at(b);
            return (
                false,
                2.0 * self.beyond(turn, b, near) - self.beyond(along, b, near),
            );
        }
        if along > -half {
            // It will pass through the throat, or is in it. A line
            // dead across the throat would circle for ever.
            b = b.min(self.mouth * (1.0 - 1e-12));
        }
        (true, self.onward_from(-along, b, near))
    }

    /// The swing gathered from the length `start` out to for ever on
    /// the far side of it, wherever `start` is.
    fn onward_from(&self, start: f64, b: f64, near: f64) -> f64 {
        let half = self.throat * 0.5;
        if start >= half {
            return self.beyond(start, b, near);
        }
        // The throat's own share needs no summing.
        let each = b / (self.mouth * (self.mouth * self.mouth - b * b).sqrt());
        let from_middle = half * each + self.beyond(half, b, near);
        if start >= 0.0 {
            (half - start) * each + self.beyond(half, b, near)
        } else {
            2.0 * from_middle - self.onward_from(-start, b, near)
        }
    }

    /// The angle from the way onward at which sight stops reaching
    /// the far place, for a watcher at `along`.
    pub fn rim_along(&self, along: f64) -> f64 {
        let half = self.throat * 0.5;
        let edge = (self.mouth / self.wide(along)).clamp(0.0, 1.0).asin();
        if along > half {
            edge
        } else if along < -half {
            PI - edge
        } else {
            PI * 0.5
        }
    }

    /// The length along the tunnel at which a line of sight with the
    /// number `b` (more than the mouth) comes closest and turns.
    fn turns_at(&self, b: f64) -> f64 {
        let half = self.throat * 0.5;
        let (mut low, mut high) = (half, half + b + self.bends * 4.0);
        while self.wide(high) < b {
            high = half + (high - half) * 2.0;
        }
        for _ in 0..80 {
            let middle = 0.5 * (low + high);
            if self.wide(middle) < b {
                low = middle;
            } else {
                high = middle;
            }
        }
        high
    }

    /// The swing gathered from the length `start` (at or outside the
    /// throat's end) out to for ever, for the number `b`.
    fn beyond(&self, start: f64, b: f64, near: f64) -> f64 {
        if b <= 0.0 {
            return 0.0;
        }
        let reach = self.mouth;
        // The length is walked by a number u from nothing to one,
        // slow at the start (where a turning line needs care) and
        // racing at the end (where nothing more is gathered).
        let step = |u: f64| -> f64 {
            if u >= 1.0 {
                return 0.0;
            }
            let u = u.max(1e-9);
            let left = 1.0 - u;
            let along = start + reach * u * u / (left * left);
            let pace = reach * 2.0 * u / (left * left * left);
            let r = self.wide(along);
            // Right at a turning the true number is lost in the
            // rounding of the sums; a floor keeps it sound there.
            let under = (r * r - b * b).max(1e-14 * b * b);
            b / (r * under.sqrt()) * pace
        };
        halves(&step, 0.0, 1.0, step(0.0), step(0.5), step(1.0), near, 40)
    }
}

/// Tables for every distance from the mouth at once. To work one out takes tens
/// of milliseconds, and whoever walks up to a gate needs another at each step:
/// so they are made beforehand, on threads of their own, and while the picture
/// is drawn two neighbours are only mixed.
pub struct Shelf {
    gate: Gate,
    made: Vec<std::sync::OnceLock<Table>>,
}

impl Shelf {
    /// Metres from the mouth out to which there are tables.
    pub const REACH: f64 = 2600.0;
    /// They lie closer together the nearer one is.
    const STEP: f64 = 0.10;
    const NEAR: f64 = 0.4;

    pub fn new(gate: Gate) -> Self {
        let count = (Self::REACH / Self::NEAR + 1.0).ln() / Self::STEP;
        Self {
            gate,
            made: (0..count.ceil() as usize + 1)
                .map(|_| Default::default())
                .collect(),
        }
    }

    pub fn gate(&self) -> Gate {
        self.gate
    }

    fn along(&self, i: usize) -> f64 {
        let away = Self::NEAR * ((i as f64 * Self::STEP).exp() - 1.0);
        self.gate.throat * 0.5 + away
    }

    /// Makes those that are missing, the nearest to `along` first. Several may
    /// do so at once: `share` of `of` takes each its own.
    pub fn fill(&self, along: f64, share: usize, of: usize) {
        let mut order: Vec<usize> = (0..self.made.len()).collect();
        order.sort_by(|a, b| {
            let off = |i: &usize| (self.along(*i) / along.max(0.1)).ln().abs();
            off(a).total_cmp(&off(b))
        });
        for i in order.into_iter().skip(share).step_by(of.max(1)) {
            self.made[i].get_or_init(|| Table::along(self.gate, self.along(i)));
        }
    }

    /// The table for a watcher at `along`, if its neighbours are made.
    pub fn read(&self, along: f64) -> Option<Table> {
        let away = (along - self.gate.throat * 0.5).max(0.0);
        let place = (away / Self::NEAR + 1.0).ln() / Self::STEP;
        let i = (place as usize).min(self.made.len() - 2);
        let part = (place - i as f64).clamp(0.0, 1.0);
        let (a, b) = (self.made[i].get()?, self.made[i + 1].get()?);
        let mix = |a: &[f64], b: &[f64]| -> Vec<f64> {
            a.iter().zip(b).map(|(a, b)| a + (b - a) * part).collect()
        };
        Some(Table {
            gate: self.gate,
            away,
            rim: self.gate.rim_along(along),
            through: mix(&a.through, &b.through),
            stays: mix(&a.stays, &b.stays),
        })
    }
}

/// How the far place is set against the near one: which way is
/// which over there. A gate's look from outside is the same from
/// every side, but where a traveller comes out, and which way up,
/// is not settled by the gate's three numbers. It is settled here.
///
/// A thing carried through a gate is never mirrored. That leaves
/// two honest kinds of join, and neither is perfect:
///
/// - `turned`: from every side one goes straight on and comes out
///   still heading the same way, but rolled half a turn about that
///   heading. Right for gates in open space, where no way is up.
/// - `level`: a gate with one line through it. Along that line one
///   goes straight on, upright. Across it one comes out on the side
///   one went in, heading back, upright, in the other place. Right
///   for a gate standing on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Join(pub DMat3);

impl Join {
    /// Straight on from every side, rolled half a turn.
    pub fn turned() -> Self {
        Self(DMat3::from_diagonal(DVec3::splat(-1.0)))
    }

    /// Straight on and upright along the line `through`; everything
    /// across that line is kept as it is.
    pub fn level(through: DVec3) -> Self {
        let a = through.normalize_or_zero();
        Self(DMat3::from_cols(
            DVec3::X - 2.0 * a.x * a,
            DVec3::Y - 2.0 * a.y * a,
            DVec3::Z - 2.0 * a.z * a,
        ))
    }

    /// Where on the far sky a line of sight ends that left the far
    /// mouth outward at `out` (a direction from the mouth's middle,
    /// in the near place's bearings).
    pub fn sky(&self, out: DVec3) -> DVec3 {
        self.0 * out
    }

    /// What becomes of a direction carried through by a traveller
    /// who went in heading `heading`: their own heading, their up,
    /// their right hand. Given in the near place's bearings, returned
    /// in the far place's.
    pub fn carry(&self, heading: DVec3, carried: DVec3) -> DVec3 {
        let h = heading.normalize_or_zero();
        self.0 * (carried - 2.0 * carried.dot(h) * h)
    }
}

/// Sums a rule between two ends, cutting each stretch in half until
/// the halves agree. The usual careful way.
#[allow(clippy::too_many_arguments)]
fn halves(
    rule: &dyn Fn(f64) -> f64,
    from: f64,
    to: f64,
    at_from: f64,
    at_middle: f64,
    at_to: f64,
    near_enough: f64,
    deeper: u32,
) -> f64 {
    let middle = 0.5 * (from + to);
    let (left, right) = (0.5 * (from + middle), 0.5 * (middle + to));
    let (at_left, at_right) = (rule(left), rule(right));
    let whole = (to - from) / 6.0 * (at_from + 4.0 * at_middle + at_to);
    let first = (middle - from) / 6.0 * (at_from + 4.0 * at_left + at_middle);
    let second = (to - middle) / 6.0 * (at_middle + 4.0 * at_right + at_to);
    let both = first + second;
    if deeper == 0 || (both - whole).abs() <= 15.0 * near_enough {
        return both + (both - whole) / 15.0;
    }
    halves(
        rule,
        from,
        middle,
        at_from,
        at_left,
        at_middle,
        (near_enough * 0.5).max(1e-13),
        deeper - 1,
    ) + halves(
        rule,
        middle,
        to,
        at_middle,
        at_right,
        at_to,
        (near_enough * 0.5).max(1e-13),
        deeper - 1,
    )
}

/// Every line of sight worked out once for a watcher at one distance
/// from a gate. Drawing then only looks its angle up. It needs
/// making anew only when the watcher's distance from the mouth
/// changes.
#[derive(Clone, Debug)]
pub struct Table {
    /// The gate it was made for.
    pub gate: Gate,
    /// How far outside the near mouth the watcher stood, metres.
    /// Less than nothing is inside the tunnel or beyond it.
    pub away: f64,
    /// The angle of the mouth's edge, radians.
    pub rim: f64,
    /// Swing of the lines that go through, from straight at the
    /// middle (first) to a hair inside the rim (last).
    through: Vec<f64>,
    /// Swing of the lines that stay, from straight away from the
    /// mouth (first) to a hair outside the rim (last).
    stays: Vec<f64>,
}

impl Table {
    /// Works the table out for a watcher `away` metres outside the
    /// mouth. A few thousandths of a second.
    pub fn of(gate: Gate, away: f64) -> Self {
        Self::along(gate, gate.throat * 0.5 + away.max(0.0))
    }

    /// Works the table out for a watcher anywhere along the tunnel
    /// (see `Gate::sight_along`).
    pub fn along(gate: Gate, along: f64) -> Self {
        let rim = gate.rim_along(along);
        let through = (0..LINES)
            .map(|i| gate.sight_within(along, Self::inside(rim, i), DRAWN).swing)
            .collect();
        let stays = (0..LINES)
            .map(|i| gate.sight_within(along, Self::outside(rim, i), DRAWN).swing)
            .collect();
        Self {
            gate,
            away: along - gate.throat * 0.5,
            rim,
            through,
            stays,
        }
    }

    /// How the lines crowd towards the rim, for who reads `data`.
    pub const CLOSES: f64 = CLOSES;

    /// The angle of the table's line `i` inside the rim. The lines
    /// crowd toward the rim, where the copies pile up.
    fn inside(rim: f64, i: usize) -> f64 {
        let s = CLOSES * i as f64 / (LINES - 1) as f64;
        rim * (1.0 - (-s).exp())
    }

    /// The angle of the table's line `i` outside the rim.
    fn outside(rim: f64, i: usize) -> f64 {
        let s = CLOSES * i as f64 / (LINES - 1) as f64;
        rim + (PI - rim) * (-s).exp()
    }

    /// Where a line of sight at `aim` radians from the mouth's middle
    /// ends, read from the table.
    pub fn look(&self, aim: f64) -> Sight {
        let aim = aim.clamp(0.0, PI);
        if aim < self.rim {
            let s = -(1.0 - aim / self.rim).max(1e-300).ln();
            let swing = Self::read(&self.through, s);
            Sight {
                side: Side::Far,
                swing,
                lands: -swing,
            }
        } else {
            let s = -((aim - self.rim) / (PI - self.rim)).max(1e-300).ln();
            let swing = Self::read(&self.stays, s);
            Sight {
                side: Side::Near,
                swing,
                lands: PI - swing,
            }
        }
    }

    /// Reads between two lines of the table. Past the last line,
    /// against the rim, it is the last line's answer: one smear.
    fn read(lines: &[f64], s: f64) -> f64 {
        let place = (s / CLOSES * (LINES - 1) as f64).clamp(0.0, (LINES - 1) as f64);
        let below = (place.floor() as usize).min(LINES - 2);
        let part = place - below as f64;
        lines[below] + (lines[below + 1] - lines[below]) * part
    }

    /// For a watcher looking along `view`, with the way onward
    /// through the gate lying along `mouth` (both from the watcher,
    /// any length): which place is seen, and in what direction its
    /// sky is met. The far place's direction is given in its own
    /// bearings, by way of the `join`.
    pub fn toward(&self, mouth: DVec3, view: DVec3, join: Join) -> (Side, DVec3) {
        let mouth = mouth.normalize_or_zero();
        let view = view.normalize_or_zero();
        let aim = mouth.dot(view).clamp(-1.0, 1.0).acos();
        let sight = self.look(aim);
        let across = (view - mouth * mouth.dot(view)).normalize_or_zero();
        // Where round the mouth the line of sight ends up, as a
        // direction outward from the mouth's middle.
        let (sin, cos) = sight.swing.sin_cos();
        let out = (across * sin - mouth * cos).normalize_or_zero();
        match sight.side {
            Side::Near => (Side::Near, out),
            Side::Far => (Side::Far, join.sky(out).normalize_or_zero()),
        }
    }

    /// How much of a sky one dot of the picture takes in at this
    /// aim, in radians, when a dot is `dot` radians across. Near the
    /// rim one dot takes in whole turns of sky: there a drawing
    /// should lay down one even colour and not pick a single point.
    pub fn takes_in(&self, aim: f64, dot: f64) -> f64 {
        let (low, high) = (self.look(aim - dot * 0.5), self.look(aim + dot * 0.5));
        if low.side != high.side {
            return f64::INFINITY;
        }
        (high.swing - low.swing).abs()
    }

    /// The table as plain numbers for drawing code: for each line,
    /// its swing. First the lines through, then the lines that stay.
    pub fn data(&self) -> Vec<f32> {
        self.through
            .iter()
            .chain(self.stays.iter())
            .map(|&swing| swing as f32)
            .collect()
    }

    /// How thick, in radians, each of the first `count` copies of
    /// the far place shows inside the mouth, from the middle outward.
    pub fn copies(&self, count: usize) -> Vec<f64> {
        let mut edges = vec![0.0];
        for copy in 1..=count {
            let wanted = copy as f64 * PI;
            let (mut low, mut high) = (0.0, self.rim);
            for _ in 0..200 {
                let middle = 0.5 * (low + high);
                if self.gate.sight(self.away, middle).swing < wanted {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            edges.push(low);
        }
        edges.windows(2).map(|pair| pair[1] - pair[0]).collect()
    }

    /// A page in plain words.
    pub fn page(&self) -> String {
        let degrees = |radians: f64| radians.to_degrees();
        let mut page = String::new();
        page.push_str(&format!(
            "A gate of mouth {:.1} m, throat {:.1} m, bending out to {:.1} m,\nseen from {:.1} m away.\n\n",
            self.gate.mouth, self.gate.throat, self.gate.bends, self.away
        ));
        page.push_str(&format!(
            "The mouth fills {:.2} degrees to each side of its middle.\n",
            degrees(self.rim)
        ));
        page.push_str("Copies of the far place inside it, from the middle outward:\n");
        for (number, thick) in self.copies(4).iter().enumerate() {
            page.push_str(&format!(
                "  copy {}: {:.5} degrees thick\n",
                number + 1,
                degrees(*thick)
            ));
        }
        page.push_str("\nLooking at an angle from the mouth's middle, the sky is met at:\n");
        for part in [0.0, 0.25, 0.5, 0.75, 0.9, 1.1, 1.5, 2.0, 4.0] {
            let aim = (self.rim * part).min(PI);
            let sight = self.look(aim);
            page.push_str(&format!(
                "  {:7.2} degrees: the {} place, at {:8.2} degrees\n",
                degrees(aim),
                match sight.side {
                    Side::Near => "near",
                    Side::Far => "far",
                },
                degrees(sight.lands)
            ));
        }
        page
    }
}

/// A plain picture through a gate, to look at without the engine.
/// `paint` gives the colour of a place's sky in a direction; this
/// only finds, for each dot, which place and which direction, and
/// fades to `even` where one dot takes in too much sky to pick a
/// point. `width` by `height` dots, three numbers a dot, top row
/// first; `spread` is how wide the picture looks, in radians; the
/// watcher looks along the way onward, or `back` the way they came.
#[allow(clippy::too_many_arguments)]
pub fn picture_of(
    table: &Table,
    width: usize,
    height: usize,
    spread: f64,
    back: bool,
    join: Join,
    paint: &dyn Fn(Side, DVec3) -> [f64; 3],
    even: &dyn Fn(Side) -> [f64; 3],
) -> Vec<u8> {
    let onward = DVec3::NEG_Z;
    let reach = (spread * 0.5).tan();
    let dot = spread / width as f64;
    let mut dots = Vec::with_capacity(width * height * 3);
    for row in 0..height {
        for column in 0..width {
            let x = (2.0 * (column as f64 + 0.5) / width as f64 - 1.0) * reach;
            let y = (1.0 - 2.0 * (row as f64 + 0.5) / height as f64) * reach * height as f64
                / width as f64;
            let view = if back {
                DVec3::new(-x, y, 1.0)
            } else {
                DVec3::new(x, y, -1.0)
            };
            let (side, sky) = table.toward(onward, view, join);
            let aim = onward.dot(view.normalize()).clamp(-1.0, 1.0).acos();
            // Where one dot takes in more than a quarter turn of sky,
            // the single point fades into that sky's even colour.
            let fade = ((table.takes_in(aim, dot) - 0.4) / 1.2).clamp(0.0, 1.0);
            let (point, flat) = (paint(side, sky), even(side));
            for part in 0..3 {
                let colour = point[part] + (flat[part] - point[part]) * fade;
                dots.push((colour.clamp(0.0, 1.0) * 255.0) as u8);
            }
        }
    }
    dots
}

/// The same with two made-up skies that show the bending plainly:
/// the near place cold and ruled with lines, the far place warm with
/// a great round body in it.
pub fn picture(table: &Table, width: usize, height: usize, spread: f64, back: bool) -> Vec<u8> {
    picture_of(
        table,
        width,
        height,
        spread,
        back,
        Join::turned(),
        &|side, sky| match side {
            Side::Near => ruled(sky, [0.05, 0.09, 0.16], [0.30, 0.42, 0.55]),
            Side::Far => {
                let body = sky.dot(DVec3::new(0.35, 0.2, -1.0).normalize());
                if body > 0.93 {
                    let band = ((sky.y * 40.0).sin() * 0.5 + 0.5) * 0.25;
                    [0.80 + band * 0.4, 0.62 + band * 0.3, 0.38]
                } else {
                    ruled(sky, [0.20, 0.07, 0.05], [0.70, 0.42, 0.25])
                }
            }
        },
        &|side| match side {
            Side::Near => [0.08, 0.13, 0.21],
            Side::Far => [0.27, 0.12, 0.08],
        },
    )
}

/// A sky of one colour ruled with lines every fifteen degrees, so
/// that bending shows.
fn ruled(sky: DVec3, ground: [f64; 3], line: [f64; 3]) -> [f64; 3] {
    let around = sky.x.atan2(-sky.z).to_degrees();
    let up = sky.y.clamp(-1.0, 1.0).asin().to_degrees();
    let near_line = |degrees: f64| {
        let off = (degrees / 15.0 - (degrees / 15.0).round()).abs() * 15.0;
        (1.0 - off / 0.6).clamp(0.0, 1.0)
    };
    let on = near_line(around).max(near_line(up));
    [
        ground[0] + (line[0] - ground[0]) * on,
        ground[1] + (line[1] - ground[1]) * on,
        ground[2] + (line[2] - ground[2]) * on,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn film() -> Gate {
        Gate::new(1.0, 0.01, 0.05)
    }

    #[test]
    fn far_from_the_mouth_space_is_ordinary() {
        let gate = Gate::new(1.0, 0.5, 0.1);
        // Width grows as fast as length.
        let grown = gate.wide(101.0) - gate.wide(100.0);
        assert!((grown - 1.0).abs() < 0.005, "{grown}");
        // In the throat it is the mouth.
        assert_eq!(gate.wide(0.0), 1.0);
        assert_eq!(gate.wide(-0.2), 1.0);
        // The same on both sides.
        assert_eq!(gate.wide(3.0), gate.wide(-3.0));
    }

    #[test]
    fn a_look_well_clear_of_the_mouth_is_not_bent() {
        let gate = film();
        for degrees in [40.0_f64, 90.0, 135.0, 179.0] {
            let aim = degrees.to_radians();
            let sight = gate.sight(6.0, aim);
            assert_eq!(sight.side, Side::Near);
            assert!(
                (sight.lands - aim).abs() < 0.02,
                "{degrees}: {}",
                sight.lands.to_degrees()
            );
        }
    }

    #[test]
    fn a_look_at_the_middle_goes_straight_through() {
        let sight = film().sight(6.0, 0.0);
        assert_eq!(sight.side, Side::Far);
        assert!(sight.lands.abs() < 1e-9);
    }

    #[test]
    fn inside_the_rim_is_the_far_place_and_outside_the_near() {
        let gate = film();
        let rim = gate.rim(6.0);
        assert_eq!(gate.sight(6.0, rim * 0.99).side, Side::Far);
        assert_eq!(gate.sight(6.0, rim * 1.01).side, Side::Near);
        // And the swing grows without end toward the rim.
        assert!(gate.sight(6.0, rim * (1.0 - 1e-9)).swing > gate.sight(6.0, rim * 0.9).swing);
    }

    #[test]
    fn the_copies_are_as_thick_as_the_source_gives() {
        // The table in docs/research/portals.md: seen from six radii,
        // bending 0.05, four throat lengths, the first four copies.
        let given = [
            (0.01, [8.2, 0.26, 0.0003, 0.00002]),
            (1.0, [6.5, 1.5, 0.24, 0.06]),
            (4.0, [3.9, 2.3, 1.1, 0.48]),
            (8.0, [2.5, 2.0, 1.4, 0.85]),
        ];
        for (throat, thick) in given {
            let table = Table::of(Gate::new(1.0, throat, 0.05), 6.0);
            let found = table.copies(4);
            for (number, wanted) in thick.iter().enumerate() {
                let have = found[number].to_degrees();
                // The source gives two figures; allow the rounding.
                let slack = (wanted * 0.2_f64).max(0.00002);
                assert!(
                    (have - wanted).abs() <= slack,
                    "throat {throat}, copy {}: {have} against {wanted}",
                    number + 1
                );
            }
        }
    }

    #[test]
    fn the_table_reads_as_the_rule_does() {
        let gate = Gate::new(1.5, 0.75, 0.15);
        let table = Table::of(gate, 5.0);
        for part in [0.0, 0.1, 0.5, 0.8, 0.95, 1.05, 1.5, 3.0, 6.0] {
            let aim = (table.rim * part).min(PI);
            let read = table.look(aim);
            let ruled = gate.sight(5.0, aim);
            assert_eq!(read.side, ruled.side, "{part}");
            assert!(
                (read.swing - ruled.swing).abs() < 0.01,
                "{part}: {} against {}",
                read.swing,
                ruled.swing
            );
        }
    }

    #[test]
    fn a_gate_twice_the_size_from_twice_as_far_looks_the_same() {
        let small = Table::of(Gate::new(0.8, 0.4, 0.08), 2.4);
        let great = Table::of(Gate::new(1.6, 0.8, 0.16), 4.8);
        assert!((small.rim - great.rim).abs() < 1e-9);
        for aim in [0.05, 0.2, 0.5, 1.5] {
            assert!((small.look(aim).swing - great.look(aim).swing).abs() < 1e-6);
        }
    }

    #[test]
    fn directions_come_out_whole_and_straight_goes_on_straight() {
        let table = Table::of(film(), 6.0);
        let mouth = DVec3::new(0.0, 0.0, -5.0);
        let (side, sky) = table.toward(mouth, mouth, Join::turned());
        assert_eq!(side, Side::Far);
        assert!((sky - DVec3::NEG_Z).length() < 1e-9);
        // Looking away from the mouth, the near sky is where one looks.
        let view = DVec3::new(1.0, 0.3, 0.2).normalize();
        let (side, sky) = table.toward(mouth, view, Join::turned());
        assert_eq!(side, Side::Near);
        assert!((sky - view).length() < 0.01, "{sky:?}");
        // The same asked twice is the same.
        assert_eq!(
            table.toward(mouth, view, Join::turned()),
            table.toward(mouth, view, Join::turned())
        );
    }

    #[test]
    fn a_picture_shows_the_far_place_in_the_middle_only() {
        let table = Table::of(film(), 6.0);
        let dots = picture(&table, 64, 64, 1.0, false);
        assert_eq!(dots.len(), 64 * 64 * 3);
        let dot = |column: usize, row: usize| {
            let at = (row * 64 + column) * 3;
            (dots[at], dots[at + 2])
        };
        // Warm in the middle (more red than blue), cold at the corner.
        let (red, blue) = dot(31, 30);
        assert!(red > blue);
        let (red, blue) = dot(1, 1);
        assert!(blue > red);
    }

    #[test]
    fn one_number_carries_a_traveller_through_without_a_break() {
        let gate = Gate::new(1.0, 0.5, 0.1);
        // Walking from well outside, through, to well beyond: what
        // is seen at a fixed aim never jumps.
        for aim in [0.1_f64, 0.6, 1.2, 2.0, 2.9] {
            let mut last: Option<Sight> = None;
            let mut along = 4.0;
            while along > -4.0 {
                let sight = gate.sight_along(along, aim);
                // Where the rim itself sweeps past this aim the swing
                // truly runs away; that is the rim, not a break.
                let clear = (gate.rim_along(along) - aim).abs() > 0.15;
                if !clear {
                    last = None;
                } else if let Some(before) = last
                    && before.side == sight.side
                {
                    assert!(
                        (before.swing - sight.swing).abs() < 0.35,
                        "aim {aim} at {along}: {} then {}",
                        before.swing,
                        sight.swing
                    );
                }
                if clear {
                    last = Some(sight);
                }
                along -= 0.01;
            }
        }
        // In the tunnel, onward is the far place and back is the near.
        assert_eq!(gate.sight_along(0.0, 0.3).side, Side::Far);
        assert_eq!(gate.sight_along(0.0, 2.8).side, Side::Near);
        // Beyond, looking on, the far sky is where one looks.
        let beyond = gate.sight_along(-6.0, 0.4);
        assert_eq!(beyond.side, Side::Far);
        assert!((beyond.swing - 0.4).abs() < 0.02, "{}", beyond.swing);
    }

    #[test]
    fn the_gate_is_the_same_from_its_other_end() {
        let gate = Gate::new(1.0, 2.0, 0.3);
        for (along, aim) in [(5.0, 0.1), (5.0, 1.0), (0.4, 0.7), (-3.0, 2.5)] {
            let here = gate.sight_along(along, aim);
            let there = gate.sight_along(-along, PI - aim);
            assert_ne!(here.side, there.side);
            assert!((here.swing - there.swing).abs() < 1e-9);
        }
    }

    #[test]
    fn nothing_carried_through_is_mirrored_by_either_join() {
        let (heading, up) = (DVec3::NEG_Z, DVec3::Y);
        let right = heading.cross(up);
        for join in [Join::turned(), Join::level(DVec3::Z), Join::level(DVec3::X)] {
            let (h, u, r) = (
                join.carry(heading, heading),
                join.carry(heading, up),
                join.carry(heading, right),
            );
            // Still a true set of three, and the same hand.
            assert!((h.length() - 1.0).abs() < 1e-12);
            assert!((h.cross(u) - r).length() < 1e-12, "{join:?}");
        }
        // Turned: straight on, rolled half a turn.
        let turned = Join::turned();
        assert!((turned.carry(heading, heading) - heading).length() < 1e-12);
        assert!((turned.carry(heading, up) + up).length() < 1e-12);
        // Level, along its line: straight on and upright.
        let level = Join::level(DVec3::Z);
        assert!((level.carry(heading, heading) - heading).length() < 1e-12);
        assert!((level.carry(heading, up) - up).length() < 1e-12);
        // Level, across its line: upright, but heading back.
        let side_on = DVec3::X;
        assert!((level.carry(side_on, side_on) + side_on).length() < 1e-12);
        assert!((level.carry(side_on, up) - up).length() < 1e-12);
    }

    #[test]
    fn at_the_rim_one_dot_takes_in_whole_turns_of_sky() {
        let table = Table::of(Gate::new(1.0, 4.0, 0.05), 6.0);
        let dot = 0.005;
        assert!(table.takes_in(table.rim * 0.3, dot) < 0.4);
        assert!(table.takes_in(table.rim * 0.9999, dot) > 1.0);
        assert!(table.takes_in(table.rim * 3.0, dot) < 0.4);
    }
}
