//! The inside of the ancient builders' monoliths.
//!
//! The room there is inside a building's mass is divided into cells, all
//! alike, floor upon floor. Each cell is told what it is: floor of a room,
//! part of a stair, the well over a stair, or a void one looks down
//! through. Walls, ways through, rails, piers and ceilings follow from
//! what lies side by side, so any plan closes and none has a gap.
//!
//! Stairs are modules of whole cells: a straight flight one to three cells
//! wide and as long as its rise needs, or a winding one of two by two
//! round a pier. Each says which cells it needs on either floor.
//!
//! The mass between the rooms and the outside stays solid: the builders
//! built thick.

pub mod rooms;
pub mod things;

use crate::built::{Building, Chance, Face, Kind, Made, Shape, Stands, Stuff, crystal, shard};
use crate::tongue::Stroke;
use glam::DVec3;
use rooms::ROLES;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::f64::consts::TAU;
use things::{Pen, Thing};

/// Metres across a cell.
pub const CELL: f64 = 4.0;
/// Metres from a cell's edge to the face of a wall on it.
const WALL: f64 = 0.35;
/// A way through: half its width, how high its sides stand straight, half
/// the width of its head, and its height.
const WAY: (f64, f64, f64, f64) = (1.2, 2.5, 0.62, 3.3);
/// Metres a raised part of a room lies over the rest.
const RAISED: f64 = 0.72;
/// The height of the chain along the foot of walls and pillars, and where
/// the line of writing on a wall begins: the same in every room.
const FOOT: f64 = 0.5;
const LINE: f64 = 2.9;
/// How often a room on the ground floor that can have a stair down has one.
pub const BELOW: f64 = 0.15;
/// Metres high of a step at the most: a little more than a man's.
const STEP: f64 = 0.24;

/// A cell's place on its floor: to the right and to the front.
pub type Place = (i32, i32);

/// The four ways: front, right, back, left.
const WAYS: [Place; 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

fn on(at: Place, way: usize, by: i32) -> Place {
    let (x, z) = WAYS[way % 4];
    (at.0 + x * by, at.1 + z * by)
}

fn toward(way: usize) -> DVec3 {
    let (x, z) = WAYS[way % 4];
    DVec3::new(f64::from(x), 0.0, f64::from(z))
}

/// What a cell is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    /// Floor of a room; the great one of a floor is 0.
    Floor(usize),
    /// Taken by this stair on its way up.
    Run(usize),
    /// Open over this stair.
    Well(usize),
    /// Open to the floor below.
    Void,
}

/// What lies on one side of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Open,
    Wall,
    /// A wall with a way through it.
    Way,
    /// A low wall before a drop.
    Rail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kinds {
    /// A flight so many cells long and wide.
    Straight { long: i32, wide: i32 },
    /// Four quarter flights round a pier; it turns to the right or left.
    Winding { right: bool },
}

/// A stair from one floor to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flight {
    pub kind: Kinds,
    /// The floor it starts from.
    pub level: usize,
    /// The cell before its first step; of a wide one, the leftmost.
    pub from: Place,
    /// The way one goes in at its foot.
    pub way: usize,
}

impl Flight {
    fn beside(&self) -> usize {
        match self.kind {
            Kinds::Winding { right: false } => self.way + 3,
            _ => self.way + 1,
        }
    }

    /// The cells before its foot, on its own floor.
    pub fn feet(&self) -> Vec<Place> {
        match self.kind {
            Kinds::Straight { wide, .. } => {
                (0..wide).map(|k| on(self.from, self.beside(), k)).collect()
            }
            Kinds::Winding { .. } => vec![self.from],
        }
    }

    /// The cells it takes: on its own floor, and open over it on the next.
    pub fn takes(&self) -> Vec<Place> {
        match self.kind {
            Kinds::Straight { long, wide } => (1..=long)
                .flat_map(|s| {
                    (0..wide).map(move |k| on(on(self.from, self.way, s), self.beside(), k))
                })
                .collect(),
            Kinds::Winding { .. } => {
                let a = on(self.from, self.way, 1);
                let b = on(a, self.beside(), 1);
                vec![a, b, on(b, self.way, 1), on(a, self.way, 1)]
            }
        }
    }

    /// The cells at its head, on the next floor.
    pub fn heads(&self) -> Vec<Place> {
        match self.kind {
            Kinds::Straight { long, wide } => (0..wide)
                .map(|k| on(on(self.from, self.way, long + 1), self.beside(), k))
                .collect(),
            Kinds::Winding { .. } => vec![self.from],
        }
    }
}

/// How a floor is divided into rooms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// One great chamber.
    One,
    /// Two, one a little larger if they cannot be alike.
    Two,
    /// One of middle size and two small ones.
    OneAndTwo,
    /// Four small ones, wall to wall.
    Four,
    /// Four small ones at the corners of two passages that cross.
    Crossing,
    /// A long hall with chambers along both its sides.
    Nave,
    /// A chamber in the middle with a passage all round it.
    Heart,
    /// A passage along one side and a row of three small ones off it.
    Row,
    /// A room bent round a corner, and a square one in its elbow.
    Ell,
    /// One that runs round almost the whole floor and turns inward at its
    /// end, like the letter G, and one in its hollow.
    Gee,
    /// One across the end and one stem down the middle, with a room on
    /// either side.
    Tee,
    /// One that goes down the floor in two turns, with a room in each bend.
    Zed,
    /// Three arms round a court.
    Court,
    /// A spine with three arms, and a room between each two.
    Comb,
    /// A cross with short arms and a room in every corner but one, which
    /// belongs to it.
    Hook,
    /// Passages that part, turn and meet again, and chambers off them. It
    /// is only laid under the ground, and drawn by lot, not by rule.
    Labyrinth,
}

impl Plan {
    pub const ALL: [Plan; 15] = [
        Plan::One,
        Plan::Two,
        Plan::OneAndTwo,
        Plan::Four,
        Plan::Crossing,
        Plan::Nave,
        Plan::Heart,
        Plan::Row,
        Plan::Ell,
        Plan::Gee,
        Plan::Tee,
        Plan::Zed,
        Plan::Court,
        Plan::Comb,
        Plan::Hook,
    ];

    /// How many rooms it has, where nothing is in its way.
    fn meant(self) -> usize {
        match self {
            Plan::One | Plan::Labyrinth => 1,
            Plan::Two | Plan::Heart | Plan::Ell | Plan::Gee | Plan::Court => 2,
            Plan::OneAndTwo | Plan::Nave | Plan::Tee | Plan::Zed | Plan::Comb => 3,
            Plan::Four | Plan::Row | Plan::Hook => 4,
            Plan::Crossing => 5,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Plan::One => "one large",
            Plan::Two => "two",
            Plan::OneAndTwo => "one medium, two small",
            Plan::Four => "four small",
            Plan::Crossing => "four round a crossing",
            Plan::Nave => "a hall with side chambers",
            Plan::Heart => "a heart in a passage",
            Plan::Row => "a passage and three small",
            Plan::Ell => "an L and its elbow",
            Plan::Gee => "a G and its hollow",
            Plan::Tee => "a T and two rooms",
            Plan::Zed => "a Z and two rooms",
            Plan::Court => "three arms round a court",
            Plan::Comb => "a comb and two rooms",
            Plan::Hook => "a hook and three small",
            Plan::Labyrinth => "a labyrinth",
        }
    }

    /// Which room a cell belongs to: its place from the middle of a floor
    /// that reaches so far each way.
    fn room(self, x: f64, z: f64, reach_x: f64, reach_z: f64) -> usize {
        let left = usize::from(x < 0.25);
        // Shares of the way from the middle to the edge.
        let (u, v) = (x / (reach_x + 0.5), z / (reach_z + 0.5));
        match self {
            Plan::Ell => usize::from(u > -0.25 && v > -0.25),
            Plan::Gee => {
                let rim = u.abs().max(v.abs()) > 0.78;
                let gap = u > 0.78 && v > -0.6 && v < -0.1;
                let tongue = v.abs() < 0.1 && u > -0.1;
                usize::from(!(rim && !gap || tongue))
            }
            Plan::Tee => {
                if v < -0.38 || u.abs() < 0.25 {
                    0
                } else {
                    1 + left
                }
            }
            Plan::Zed => {
                if u.abs() < 0.2 || (v < -0.38 && u < 0.0) || (v > 0.38 && u > 0.0) {
                    0
                } else {
                    1 + left
                }
            }
            Plan::Court => usize::from(u.abs() < 0.5 && v > -0.38),
            Plan::Comb => {
                if u < -0.38 || v.abs() < 0.1 || v.abs() > 0.78 {
                    0
                } else {
                    1 + usize::from(v < 0.0)
                }
            }
            Plan::Hook => {
                if u.abs() < 0.2 || v.abs() < 0.2 || (u < 0.0 && v < 0.0) {
                    0
                } else {
                    1 + left + 2 * usize::from(v < 0.0)
                }
            }
            Plan::Labyrinth => 0,
            Plan::One => 0,
            Plan::Two => usize::from(z < 0.25),
            Plan::OneAndTwo => {
                if z > -0.25 {
                    0
                } else {
                    1 + left
                }
            }
            Plan::Four => left + 2 * usize::from(z < 0.25),
            Plan::Crossing => {
                if x.abs() < 0.6 || z.abs() < 0.6 {
                    0
                } else {
                    1 + left + 2 * usize::from(z < 0.0)
                }
            }
            Plan::Nave => {
                if x.abs() < 1.1 {
                    0
                } else {
                    1 + left
                }
            }
            Plan::Heart => usize::from(x.abs().max(z.abs()) > 1.1),
            Plan::Row => {
                if x < 0.6 - reach_x {
                    0
                } else {
                    let third = (z + reach_z + 0.5) / (2.0 * reach_z + 1.0) * 3.0;
                    1 + (third as usize).min(2)
                }
            }
        }
    }
}

/// A plan as it is laid on a floor: turned by so many quarters, and
/// mirrored or not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Laid {
    pub plan: Plan,
    pub turned: usize,
    pub mirrored: bool,
}

impl Laid {
    /// The room of every cell of a floor. Rooms are numbered from 0, the
    /// largest first; none has fewer than two cells unless the floor has.
    fn rooms(self, floor: &BTreeSet<Place>) -> BTreeMap<Place, usize> {
        let ends = |f: fn(&Place) -> i32| {
            let low = floor.iter().map(f).min().unwrap_or(0);
            let high = floor.iter().map(f).max().unwrap_or(0);
            (0.5 * f64::from(low + high), 0.5 * f64::from(high - low))
        };
        let ((mx, rx), (mz, rz)) = (ends(|p| p.0), ends(|p| p.1));
        let (rx, rz) = if self.turned.is_multiple_of(2) {
            (rx, rz)
        } else {
            (rz, rx)
        };
        let named = |p: Place| {
            let (mut x, z) = (f64::from(p.0) - mx, f64::from(p.1) - mz);
            if self.mirrored {
                x = -x;
            }
            let (x, z) = match self.turned % 4 {
                0 => (x, z),
                1 => (z, -x),
                2 => (-x, -z),
                _ => (-z, x),
            };
            self.plan.room(x, z, rx, rz)
        };
        // What a stair cuts in two is two rooms; what is left too small
        // goes to the one beside it.
        let mut parts: Vec<BTreeSet<Place>> = Vec::new();
        let mut seen: BTreeSet<Place> = BTreeSet::new();
        for &p in floor {
            if !seen.contains(&p) {
                let part = reached(&[p], &|q| floor.contains(&q) && named(q) == named(p));
                seen.extend(part.iter().copied());
                parts.push(part);
            }
        }
        while parts.len() > 1 {
            let Some(small) = parts.iter().position(|p| p.len() < 2) else {
                break;
            };
            let part = parts.swap_remove(small);
            let beside = |q: &BTreeSet<Place>| {
                part.iter()
                    .any(|&p| (0..4).any(|w| q.contains(&on(p, w, 1))))
            };
            match parts.iter().position(beside) {
                Some(k) => parts[k].extend(part),
                None => {
                    parts.push(part);
                    break;
                }
            }
        }
        parts.sort_by_key(|p| std::cmp::Reverse(p.len()));
        parts
            .into_iter()
            .enumerate()
            .flat_map(|(k, part)| part.into_iter().map(move |p| (p, k)))
            .collect()
    }
}

/// The ways a pillar is made. All have one order: the chain round a foot, a
/// shaft, a panel of writing at the height of the eyes, two slabs where the
/// line of writing runs round the walls, and slabs reaching out under the
/// ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pillar {
    /// Four-sided: where walls meet.
    Square,
    Eight,
    Fluted,
    /// Slit from top to foot, with light in it.
    Lit,
    /// Its stone gone from the middle, the crystal in it laid bare.
    Bared,
}

/// A thing standing in a room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fit {
    /// From floor to ceiling.
    Pillar(Pillar),
    /// A crystal that gives light, held in a black claw.
    Lamp,
    /// A strip of light on a wall.
    Sconce,
    /// A hooded figure so many metres high, a crystal where its face is.
    Figure(f64),
    /// A block of slabs to lay things on.
    Altar,
    /// A leaning stone written all over.
    Stela,
    /// An eight-sided kerb with crystals growing in it.
    Basin,
    /// A stepped block hung from the ceiling, crystals pointing down.
    Hung,
    /// A raised floor with steps before it, taking its whole cell.
    Dais,
    /// Pieces that have come off the wall, lying at its foot.
    Rubble,
    /// What a room is for.
    Of(Thing),
}

impl Fit {
    /// Whether nobody can walk where it stands.
    fn fills(self) -> bool {
        match self {
            Fit::Basin | Fit::Altar | Fit::Dais => true,
            Fit::Of(thing) => !matches!(
                thing,
                Thing::Rack
                    | Thing::Bed
                    | Thing::Tomb
                    | Thing::Pod
                    | Thing::Seat
                    | Thing::Crates
                    | Thing::Bars
                    | Thing::Mirror
                    | Thing::Eyes
            ),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub fit: Fit,
    pub level: usize,
    /// Metres to the right and the front of the building's middle.
    pub at: [f64; 2],
    /// Metres over the floor.
    pub up: f64,
    pub way: usize,
}

impl Placed {
    /// The cell it stands in.
    fn cell(&self) -> Place {
        (
            (self.at[0] / CELL).round() as i32,
            (self.at[1] / CELL).round() as i32,
        )
    }

    /// Whether nobody can walk through its cell: what stands by a wall can
    /// be passed, the same thing in the middle cannot.
    fn fills(&self) -> bool {
        let p = self.cell();
        let (x, z) = (
            self.at[0] - f64::from(p.0) * CELL,
            self.at[1] - f64::from(p.1) * CELL,
        );
        self.fit.fills() || matches!(self.fit, Fit::Of(_)) && x.hypot(z) < 0.3
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    /// The floor's height over the ground.
    pub floor: f64,
    /// Metres from floor to ceiling.
    pub clear: f64,
    /// How it is divided into rooms.
    pub laid: Laid,
    pub cells: BTreeMap<Place, Use>,
    /// What each room is for, by its number: which of [`ROLES`].
    pub roles: Vec<usize>,
    /// The cells that lie higher than the rest of their room, and the way
    /// steps go down from them, if any do.
    pub raised: BTreeMap<Place, Option<usize>>,
}

/// What is asked of an inside; all that is not is left to chance.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wishes {
    /// How each floor is divided, from the ground up.
    pub laid: Vec<Option<Laid>>,
    /// What rooms are for: the floor, from the ground up, and the room, the
    /// largest first, from 0; and which of [`ROLES`].
    pub roles: BTreeMap<(usize, usize), usize>,
    /// Whether there is a labyrinth below.
    pub below: Option<bool>,
}

/// Where light comes from.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub at: DVec3,
    pub colour: [f32; 3],
    /// Metres at which little of it is left.
    pub reach: f64,
}

/// The passage from the way in outside to the first room.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Door {
    /// The place of the outer way in, front and centre.
    z: f64,
    /// Where the outer recess ends, at the foot, and how far that moves
    /// inward for each metre up.
    back: f64,
    leans: f64,
    wide: f64,
    high: f64,
}

/// The inside of a building.
#[derive(Clone, Debug, PartialEq)]
pub struct Within {
    /// Its floors, the lowest first.
    pub levels: Vec<Level>,
    /// Which of them one comes into from outside: 1 if there is one below.
    pub ground: usize,
    pub flights: Vec<Flight>,
    pub fits: Vec<Placed>,
    /// The cell one comes into from outside.
    pub entry: Place,
    ways: BTreeSet<(usize, Place, usize)>,
    door: Door,
}

/// The cells that can be walked to from some, among those allowed.
fn reached(from: &[Place], open: &dyn Fn(Place) -> bool) -> BTreeSet<Place> {
    let mut seen: BTreeSet<Place> = from.iter().copied().filter(|&c| open(c)).collect();
    let mut next: VecDeque<Place> = seen.iter().copied().collect();
    while let Some(c) = next.pop_front() {
        for way in 0..4 {
            let n = on(c, way, 1);
            if open(n) && seen.insert(n) {
                next.push_back(n);
            }
        }
    }
    seen
}

/// Draws what a room of so many cells is for.
fn drawn(size: usize, used: &mut Vec<usize>, c: &mut Chance) -> usize {
    let fits = |k: &usize| {
        let (least, most) = ROLES[*k].cells;
        (least..=most).contains(&size.max(2))
    };
    let all: Vec<usize> = (1..ROLES.len()).filter(fits).collect();
    let mut left: Vec<usize> = all.iter().copied().filter(|k| !used.contains(k)).collect();
    if left.is_empty() {
        left = all;
        used.clear();
    }
    let sum: f64 = left.iter().map(|&k| ROLES[k].share).sum();
    let mut at = c.between(0.0, sum);
    let role = left
        .iter()
        .copied()
        .find(|&k| {
            at -= ROLES[k].share;
            at <= 0.0
        })
        .unwrap_or(left[0]);
    used.push(role);
    role
}

/// Every stair down that there is room for in a room of the ground floor,
/// for a floor so far below it, and how much of the room each leaves.
fn stairs_down(
    ground: &Level,
    flights: &[Flight],
    entry: Place,
    rise: f64,
    room: usize,
) -> Vec<(usize, Flight)> {
    let mut kept: BTreeSet<Place> = BTreeSet::from([entry]);
    if let Some(f) = flights.first() {
        kept.extend(f.feet());
    }
    let floors: BTreeSet<Place> = ground
        .cells
        .iter()
        .filter(|(_, u)| matches!(u, Use::Floor(_)))
        .map(|(&p, _)| p)
        .collect();
    let own = |p: &Place| ground.cells.get(p) == Some(&Use::Floor(room));
    let long = (rise / (0.8 * CELL)).ceil() as i32;
    let mut kinds = vec![Kinds::Straight { long, wide: 1 }];
    if rise <= 8.2 {
        kinds.push(Kinds::Winding { right: true });
        kinds.push(Kinds::Winding { right: false });
    }
    let mut all = Vec::new();
    for &kind in &kinds {
        for from in (-13..=13).flat_map(|x| (-13..=13).map(move |z| (x, z))) {
            for way in 0..4 {
                let f = Flight {
                    kind,
                    level: 0,
                    from,
                    way,
                };
                let (takes, heads) = (f.takes(), f.heads());
                let free =
                    takes.iter().all(|p| own(p) && !kept.contains(p)) && heads.iter().all(own);
                if !free {
                    continue;
                }
                let left: BTreeSet<Place> = floors
                    .iter()
                    .copied()
                    .filter(|p| !takes.contains(p))
                    .collect();
                let whole = reached(&heads, &|p| left.contains(&p)).len() == left.len();
                let rest = left.iter().filter(|p| own(p)).count();
                if whole && rest >= 2 {
                    all.push((rest, f));
                }
            }
        }
    }
    all
}

/// The labyrinth under a building, if there is one, and the stair up from
/// it into a room of the ground floor. It is not bound by the walls over
/// it: it goes out under the land.
fn dug(
    levels: &mut [Level],
    flights: &[Flight],
    entry: Place,
    asked: Option<bool>,
    used: &mut Vec<usize>,
    c: &mut Chance,
) -> Option<(Level, Flight)> {
    if asked == Some(false) {
        return None;
    }
    let ground = &levels[0];
    let floor = ground.floor.min(0.0) - 5.2;
    let rise = ground.floor - floor;
    let mut rooms: Vec<usize> = (0..ground.roles.len())
        .filter(|&k| asked == Some(true) || ROLES[ground.roles[k]].deep)
        .collect();
    if asked == Some(true) {
        // Those that were made for it first.
        rooms.sort_by_key(|&k| !ROLES[ground.roles[k]].deep);
    }
    let mut flight = None;
    for room in rooms {
        let all = stairs_down(ground, flights, entry, rise, room);
        if !all.is_empty() && (asked == Some(true) || c.yes(BELOW)) {
            flight = Some(c.one_of(&all).1);
            break;
        }
    }
    let flight = flight?;

    // Nodes stand two cells apart, so that rock is left between passages.
    // From the foot of the stair the passages feel their way to them all.
    let foot = flight.from;
    let (takes, reach) = (flight.takes(), 9);
    let taken = |p: Place| takes.contains(&p);
    let inside = |p: Place| p.0.abs() <= reach && p.1.abs() <= reach;
    let mut open: BTreeSet<Place> = BTreeSet::from([foot]);
    let mut nodes: BTreeSet<Place> = BTreeSet::from([foot]);
    let mut trail = vec![foot];
    while let Some(&at) = trail.last() {
        let ways: Vec<usize> = (0..4)
            .filter(|&w| {
                let (a, b) = (on(at, w, 1), on(at, w, 2));
                inside(b) && !taken(a) && !taken(b) && !nodes.contains(&b)
            })
            .collect();
        if ways.is_empty() {
            trail.pop();
            continue;
        }
        let w = c.one_of(&ways);
        open.extend([on(at, w, 1), on(at, w, 2)]);
        nodes.insert(on(at, w, 2));
        trail.push(on(at, w, 2));
        // Now and then it begins again elsewhere, so that ways part.
        if c.yes(0.12) {
            let k = (c.next() * trail.len() as f64) as usize % trail.len();
            let p = trail.remove(k);
            trail.push(p);
        }
    }
    // Half the dead ends are led on into another passage, so that one can
    // go round in it; the rest stay dead ends.
    for &p in &nodes {
        let shut: Vec<usize> = (0..4).filter(|&w| !open.contains(&on(p, w, 1))).collect();
        let on_to: Vec<usize> = shut
            .iter()
            .copied()
            .filter(|&w| nodes.contains(&on(p, w, 2)) && !taken(on(p, w, 1)))
            .collect();
        if shut.len() == 3 && !on_to.is_empty() && c.yes(0.5) {
            open.insert(on(p, c.one_of(&on_to), 1));
        }
    }
    let mut cells: BTreeMap<Place, Use> = open
        .iter()
        .map(|&p| (p, Use::Floor(rooms::PASSAGES)))
        .collect();
    let mut roles = vec![rooms::PASSAGES];
    // Chambers of odd forms are cut where passages cross.
    let forms: [&[Place]; 7] = [
        // A square, one with a corner gone, an L, a T, a Z, a U, a cross.
        &[
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (0, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ],
        &[
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (0, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
        ],
        &[(-1, -1), (-1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (0, 0)],
        &[
            (-2, -1),
            (-1, -1),
            (0, -1),
            (1, -1),
            (2, -1),
            (0, 0),
            (0, 1),
            (0, 2),
        ],
        &[(-2, -1), (-1, -1), (0, -1), (0, 0), (0, 1), (1, 1), (2, 1)],
        &[(-1, -1), (-1, 0), (-1, 1), (0, 1), (1, 1), (1, 0), (1, -1)],
        &[
            (0, -2),
            (0, -1),
            (0, 0),
            (0, 1),
            (0, 2),
            (-1, 0),
            (-2, 0),
            (1, 0),
            (2, 0),
        ],
    ];
    let spots: Vec<Place> = nodes.iter().copied().collect();
    let many = 5 + (c.next() * 4.0) as usize;
    for _ in 0..400 {
        if roles.len() > many {
            break;
        }
        let (at, form, turn, flip) = (
            c.one_of(&spots),
            c.one_of(&forms),
            (c.next() * 4.0) as usize % 4,
            c.yes(0.5),
        );
        let room: Vec<Place> = form
            .iter()
            .map(|&(x, z)| {
                let x = if flip { -x } else { x };
                let (x, z) = [(x, z), (z, -x), (-x, -z), (-z, x)][turn];
                (at.0 + x, at.1 + z)
            })
            .collect();
        let clear = room.iter().all(|&p| {
            let free =
                |p: Place| p != foot && !matches!(cells.get(&p), Some(Use::Floor(k)) if *k != 0);
            inside(p) && !taken(p) && free(p) && (0..4).all(|w| free(on(p, w, 1)))
        });
        if !clear {
            continue;
        }
        cells.extend(room.iter().map(|&p| (p, Use::Floor(roles.len()))));
        roles.push(drawn(room.len(), used, c));
    }
    cells.extend(takes.iter().map(|&p| (p, Use::Run(0))));
    let level = Level {
        floor,
        clear: 4.2,
        laid: Laid {
            plan: Plan::Labyrinth,
            turned: 0,
            mirrored: false,
        },
        cells,
        roles,
        raised: BTreeMap::new(),
    };
    Some((level, flight))
}

impl Within {
    /// Plans the inside of a monolith of the ancient builders. None if it
    /// has no way in at its front, or no room for rooms behind it. The same
    /// building and seed, the same inside.
    pub fn of(building: &Building, seed: u64) -> Option<Within> {
        Self::wished(building, seed, &Wishes::default())
    }

    /// The same, with some of it asked for.
    pub fn wished(building: &Building, seed: u64, wishes: &Wishes) -> Option<Within> {
        let chosen = &wishes.laid;
        let mut c = Chance(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x1235);
        let bodies = &building.bodies;
        let solid = |i: usize| {
            let b = &bodies[i];
            b.wall == Stuff::Skin && b.made == Made::Walls && !b.columns && b.place == [0.0, 0.0]
        };
        let first = (0..bodies.len()).find(|&i| {
            solid(i)
                && bodies[i].openings.iter().any(|o| {
                    o.side == 0
                        && o.sill < 0.1
                        && o.kind == Kind::Arch
                        && o.wide >= 2.0 * WAY.0
                        && o.high >= WAY.3 + 0.1
                })
        })?;
        // The masses that stand one on another over the way in.
        let mut chain = vec![first];
        while let Some(next) = (0..bodies.len())
            .find(|&i| solid(i) && bodies[i].stands == Stands::On(chain[chain.len() - 1]))
        {
            if chain.contains(&next) {
                break;
            }
            chain.push(next);
        }
        // The floors there is height for, and on each the cells that lie
        // wholly in the mass.
        let mut room: Vec<(f64, f64, BTreeSet<Place>)> = Vec::new();
        for &i in &chain {
            let b = &bodies[i];
            if b.high < 4.4 {
                continue;
            }
            let many = (b.high / 5.6).round().max(1.0);
            let high = b.high / many;
            let shell = b.thick() + 1.1;
            for k in 0..many as usize {
                let low = high * k as f64;
                let held =
                    |x: f64, z: f64| [low, low + high].iter().all(|&h| b.holds(x, z, h, shell));
                let half = 0.5 * CELL;
                let cells: BTreeSet<Place> = (-12..=12)
                    .flat_map(|x| (-12..=12).map(move |z| (x, z)))
                    .filter(|&(x, z)| {
                        let (x, z) = (f64::from(x) * CELL, f64::from(z) * CELL);
                        [(-half, -half), (half, -half), (half, half), (-half, half)]
                            .iter()
                            .all(|&(a, b)| held(x + a, z + b))
                    })
                    .collect();
                room.push((building.foot(i) + low, high, cells));
            }
        }
        let entry = room
            .first()?
            .2
            .iter()
            .copied()
            .filter(|c| c.0 == 0)
            .max_by_key(|c| c.1)?;
        if room[0].2.len() < 4 {
            return None;
        }

        // A stair from each floor to the next, as long as one can be found
        // that is reached from where one arrives.
        let mut flights: Vec<Flight> = Vec::new();
        let mut arrive = vec![entry];
        for l in 0..room.len() - 1 {
            let rise = room[l + 1].0 - room[l].0;
            let wells: BTreeSet<Place> = flights
                .last()
                .map(|f: &Flight| f.takes().into_iter().collect())
                .unwrap_or_default();
            let long = (rise / (0.8 * CELL)).ceil() as i32;
            let mut best: Option<(f64, Flight)> = None;
            let mut kinds: Vec<Kinds> =
                (1..=3).map(|wide| Kinds::Straight { long, wide }).collect();
            if rise <= 8.2 {
                kinds.push(Kinds::Winding { right: true });
                kinds.push(Kinds::Winding { right: false });
            }
            for &from in &room[l].2 {
                for way in 0..4 {
                    for &kind in &kinds {
                        let f = Flight {
                            kind,
                            level: l,
                            from,
                            way,
                        };
                        let (feet, takes, heads) = (f.feet(), f.takes(), f.heads());
                        // A winding stair may go on up in the well of the
                        // one below it.
                        let on_up = matches!(kind, Kinds::Winding { .. })
                            && flights
                                .last()
                                .is_some_and(|g| (g.kind, g.from, g.way) == (kind, from, way));
                        let below = |p: Place| room[l].2.contains(&p) && !wells.contains(&p);
                        let fits = takes.iter().all(|&p| {
                            (on_up || below(p))
                                && room[l + 1].2.contains(&p)
                                && !arrive.contains(&p)
                        }) && feet.iter().all(|&p| below(p))
                            && heads.iter().all(|p| room[l + 1].2.contains(p));
                        if !fits {
                            continue;
                        }
                        let walked = reached(&arrive, &|p| below(p) && !takes.contains(&p));
                        let over = reached(&heads, &|p| {
                            room[l + 1].2.contains(&p) && !takes.contains(&p)
                        });
                        if !feet.iter().all(|p| walked.contains(p)) || over.len() < 2 {
                            continue;
                        }
                        // Along the outside, off the middle line, and
                        // leaving much floor on either side of it.
                        let aside = takes.iter().map(|p| f64::from(p.0.abs())).sum::<f64>()
                            / takes.len() as f64;
                        let great = matches!(kind, Kinds::Straight { wide: 3, .. })
                            && way == 2
                            && from.0 == 1
                            && room[l].2.len() >= 30;
                        let worth = 2.0 * aside
                            + 0.25 * (walked.len() + over.len()) as f64
                            + if great { 14.0 } else { 0.0 }
                            + match kind {
                                Kinds::Straight { wide, .. } => 2.5 - 1.5 * f64::from(wide - 1),
                                Kinds::Winding { .. } => 1.5,
                            }
                            + c.between(0.0, 3.0);
                        if best.is_none_or(|(w, _)| worth > w) {
                            best = Some((worth, f));
                        }
                    }
                }
            }
            let Some((_, f)) = best else { break };
            arrive = f.heads();
            flights.push(f);
        }

        let mut levels: Vec<Level> = Vec::new();
        for l in 0..=flights.len() {
            let (floor, high, all) = &room[l];
            let mut cells = BTreeMap::new();
            if l > 0 {
                let below = flights[l - 1].takes();
                cells.extend(below.into_iter().map(|p| (p, Use::Well(l - 1))));
            }
            if let Some(f) = flights.get(l) {
                cells.extend(f.takes().into_iter().map(|p| (p, Use::Run(l))));
            }
            let from = if l == 0 {
                vec![entry]
            } else {
                flights[l - 1].heads()
            };
            let walked = reached(&from, &|p| all.contains(&p) && !cells.contains_key(&p));
            let mut by_chance = || Laid {
                plan: c.one_of(&Plan::ALL),
                turned: (c.next() * 4.0) as usize % 4,
                mirrored: c.yes(0.5),
            };
            let laid = chosen.get(l).copied().flatten().unwrap_or_else(|| {
                // One that comes out as it is meant on this floor.
                for _ in 0..12 {
                    let laid = by_chance();
                    let rooms = laid.rooms(&walked);
                    let count = rooms.values().max().map_or(0, |k| k + 1);
                    let meant = laid.plan.meant();
                    if count == meant || (count + 1 == meant && meant > 3) {
                        return laid;
                    }
                }
                Laid {
                    plan: Plan::One,
                    turned: 0,
                    mirrored: false,
                }
            });
            let rooms = laid.rooms(&walked);
            cells.extend(rooms.into_iter().map(|(p, n)| (p, Use::Floor(n))));
            levels.push(Level {
                floor: *floor,
                clear: (high - 0.9).min(7.5),
                laid,
                cells,
                roles: Vec::new(),
                raised: BTreeMap::new(),
            });
        }
        // What each room is for: none twice in a building before many have
        // been used.
        let mut lot = Chance(seed.wrapping_mul(0x517c_c1b7_2722_0a95) ^ 0x7007);
        let mut used: Vec<usize> = Vec::new();
        for (l, level) in levels.iter_mut().enumerate() {
            let mut sizes = BTreeMap::<usize, usize>::new();
            for u in level.cells.values() {
                if let Use::Floor(k) = u {
                    *sizes.entry(*k).or_default() += 1;
                }
            }
            for (k, size) in sizes {
                let role = wishes
                    .roles
                    .get(&(l, k))
                    .copied()
                    .unwrap_or_else(|| drawn(size, &mut used, &mut lot));
                level.roles.push(role.min(ROLES.len() - 1));
            }
        }
        let below = dug(
            &mut levels,
            &flights,
            entry,
            wishes.below,
            &mut used,
            &mut lot,
        );
        let ground = usize::from(below.is_some());
        if let Some((level, flight)) = below {
            for u in levels.iter_mut().flat_map(|l| l.cells.values_mut()) {
                match u {
                    Use::Run(k) | Use::Well(k) => *k += 1,
                    _ => {}
                }
            }
            for p in flight.takes() {
                levels[0].cells.insert(p, Use::Well(0));
            }
            for f in &mut flights {
                f.level += 1;
            }
            levels.insert(0, level);
            flights.insert(0, flight);
        }

        // The outer way in.
        let b = &bodies[first];
        let o = b.openings.iter().find(|o| o.side == 0 && o.sill < 0.1)?;
        let (foot, up) = (b.wall(0.5, 0.0, 0.0).0, b.wall(0.5, o.high, 0.0).0);
        let door = Door {
            z: foot.z,
            back: foot.z - b.thick() - 0.9,
            leans: (foot.z - up.z) / o.high,
            wide: o.wide,
            high: o.high,
        };
        let mut within = Within {
            levels,
            ground,
            flights,
            fits: Vec::new(),
            entry,
            ways: BTreeSet::from([(ground, entry, 0)]),
            door,
        };
        for l in ground + 1..within.levels.len() {
            within.opened(l, &mut c);
        }
        for l in 0..within.levels.len() {
            within.joined(l);
        }
        for l in 0..within.levels.len() {
            within.lifted(l, &mut c);
            within.furnished(l, &mut c);
        }
        Some(within)
    }

    /// The building with its way in led through to its inside.
    pub fn shell(building: &Building) -> Building {
        let mut b = building.clone();
        for body in &mut b.bodies {
            body.through =
                body.wall == Stuff::Skin && body.made == Made::Walls && body.place == [0.0, 0.0];
        }
        b
    }

    fn is(&self, l: usize, p: Place) -> Option<Use> {
        self.levels.get(l)?.cells.get(&p).copied()
    }

    fn floor(&self, l: usize, p: Place) -> bool {
        matches!(self.is(l, p), Some(Use::Floor(_)))
    }

    /// The cells of a floor that must stay free to walk: where one comes
    /// in or up, and where one goes on.
    fn kept(&self, l: usize) -> BTreeSet<Place> {
        let mut kept = BTreeSet::new();
        if l == self.ground {
            kept.insert(self.entry);
        }
        if l > 0 {
            kept.extend(self.flights[l - 1].heads());
        }
        if let Some(f) = self.flights.get(l) {
            kept.extend(f.feet());
        }
        kept
    }

    /// Whether all that must be walked to on a floor still is without some
    /// of its cells, and everything else that is left too. `built` tells
    /// whether the walls stand yet and the ways through them are made.
    fn stays(&self, l: usize, without: &BTreeSet<Place>, built: bool) -> bool {
        let kept = self.kept(l);
        if kept.iter().any(|p| without.contains(p)) {
            return false;
        }
        let open = |p: Place| self.floor(l, p) && !without.contains(&p);
        let Some(&start) = kept.iter().next() else {
            return true;
        };
        let all = self.levels[l].cells.keys().filter(|&&p| open(p)).count();
        let mut seen = BTreeSet::from([start]);
        let mut next = vec![start];
        while let Some(p) = next.pop() {
            for way in 0..4 {
                let q = on(p, way, 1);
                let passes = !built || matches!(self.side(l, p, way), Side::Open | Side::Way);
                if passes && open(q) && seen.insert(q) {
                    next.push(q);
                }
            }
        }
        seen.len() == all
    }

    /// Opens the middle of a floor to the hall under it: all of it, with a
    /// gallery round, or four shafts with a bridge crossing between them.
    fn opened(&mut self, l: usize, c: &mut Chance) {
        if self.levels[l].cells.len() < 16 || c.yes(0.25) {
            return;
        }
        let whole: BTreeSet<Place> = (-1..=1)
            .flat_map(|x| (-1..=1).map(move |z| (x, z)))
            .collect();
        let shafts: BTreeSet<Place> = [(-1, -1), (1, -1), (1, 1), (-1, 1)].into();
        let kept = self.kept(l);
        let plans = if c.yes(0.5) {
            [whole.clone(), shafts]
        } else {
            [shafts.clone(), shafts]
        };
        // Over one room of the floor below, not over a wall between two.
        let under = |p: Place| match self.is(l - 1, p) {
            Some(Use::Floor(k)) => Some(k),
            _ => None,
        };
        let most = whole
            .iter()
            .filter_map(|&p| under(p))
            .min_by_key(|&k| whole.iter().filter(|&&p| under(p) != Some(k)).count());
        let Some(most) = most else { return };
        for plan in plans {
            let plan: BTreeSet<Place> = plan
                .into_iter()
                .filter(|&p| self.floor(l, p) && under(p) == Some(most) && !kept.contains(&p))
                .collect();
            if plan.len() >= 2 && self.stays(l, &plan, false) {
                for p in plan {
                    self.levels[l].cells.insert(p, Use::Void);
                }
                return;
            }
        }
    }

    /// A way through between every two rooms that lie side by side.
    fn joined(&mut self, l: usize) {
        let mut pairs: BTreeMap<(usize, usize), Vec<(Place, usize)>> = BTreeMap::new();
        for (&p, &u) in &self.levels[l].cells {
            let Use::Floor(a) = u else { continue };
            for way in 0..4 {
                if let Some(Use::Floor(b)) = self.is(l, on(p, way, 1))
                    && a < b
                {
                    pairs.entry((a, b)).or_default().push((p, way));
                }
            }
        }
        for places in pairs.into_values() {
            // One in the middle of where they touch; two if that is long.
            let n = places.len();
            let picks = if n >= 5 { vec![1, n - 2] } else { vec![n / 2] };
            for k in picks {
                let (p, way) = places[k];
                self.ways.insert((l, p, way));
                self.ways.insert((l, on(p, way, 1), (way + 2) % 4));
            }
        }
        // A hall cut in two by a void may need one more.
        loop {
            let start = self.kept(l).into_iter().next();
            let Some(start) = start else { return };
            let mut seen = BTreeSet::from([start]);
            let mut next = vec![start];
            let mut cuts = Vec::new();
            while let Some(p) = next.pop() {
                for way in 0..4 {
                    let q = on(p, way, 1);
                    if !self.floor(l, q) || seen.contains(&q) {
                        continue;
                    }
                    if self.side(l, p, way) == Side::Wall {
                        cuts.push((p, way));
                    } else {
                        seen.insert(q);
                        next.push(q);
                    }
                }
            }
            let cut = cuts
                .into_iter()
                .find(|&(p, way)| !seen.contains(&on(p, way, 1)));
            let Some((p, way)) = cut else { return };
            self.ways.insert((l, p, way));
            self.ways.insert((l, on(p, way, 1), (way + 2) % 4));
        }
    }

    /// What lies on a side of a cell.
    pub fn side(&self, l: usize, p: Place, way: usize) -> Side {
        if self.ways.contains(&(l, p, way)) {
            return Side::Way;
        }
        let Some(own) = self.is(l, p) else {
            return Side::Wall;
        };
        let q = on(p, way, 1);
        let Some(other) = self.is(l, q) else {
            return Side::Wall;
        };
        // Between a floor and a stair: open at its foot and its head, on
        // the side one goes.
        let meets = |f: usize, floor: Place, stair: Place, at_foot: bool| {
            let flight = &self.flights[f];
            let ends = if at_foot {
                flight.feet()
            } else {
                flight.heads()
            };
            let goes = match flight.kind {
                Kinds::Straight { .. } if !at_foot => on(floor, flight.way, -1) == stair,
                _ => on(floor, flight.way, 1) == stair,
            };
            ends.contains(&floor) && goes
        };
        match (own, other) {
            (Use::Floor(a), Use::Floor(b)) if a == b => Side::Open,
            (Use::Floor(_), Use::Void) => Side::Rail,
            (Use::Void, Use::Floor(_) | Use::Void) => Side::Open,
            (Use::Run(a), Use::Run(b)) | (Use::Well(a), Use::Well(b)) if a == b => Side::Open,
            (Use::Floor(_), Use::Run(f)) if meets(f, p, q, true) => Side::Open,
            (Use::Run(f), Use::Floor(_)) if meets(f, q, p, true) => Side::Open,
            (Use::Floor(_), Use::Well(f)) if meets(f, p, q, false) => Side::Open,
            (Use::Well(f), Use::Floor(_)) if meets(f, q, p, false) => Side::Open,
            _ => Side::Wall,
        }
    }

    /// Metres from a cell's floor to what closes it above: its ceiling, or
    /// the next floor where that is open.
    fn top(&self, l: usize, p: Place) -> f64 {
        let through = self.flights.get(l).is_some_and(|f| f.takes().contains(&p));
        if through || self.is(l + 1, p) == Some(Use::Void) {
            self.levels[l + 1].floor - self.levels[l].floor
        } else {
            self.levels[l].clear
        }
    }

    /// The cells of each room of a floor.
    fn rooms(&self, l: usize) -> BTreeMap<usize, Vec<Place>> {
        let mut rooms: BTreeMap<usize, Vec<Place>> = BTreeMap::new();
        for (&p, &u) in &self.levels[l].cells {
            if let Use::Floor(k) = u {
                rooms.entry(k).or_default().push(p);
            }
        }
        rooms
    }

    /// What the room a cell belongs to is for. None for a stair.
    pub fn role(&self, l: usize, p: Place) -> Option<usize> {
        match self.is(l, p) {
            Some(Use::Floor(k)) => self.levels[l].roles.get(k).copied(),
            _ => None,
        }
    }

    /// Which saying is cut in the stone of a cell.
    fn says(&self, l: usize, p: Place) -> u16 {
        self.role(l, p).map_or(0, |k| k as u16 + 1)
    }

    /// Lays one end of some rooms higher than the rest, with steps up to
    /// it. Nobody need go up to get anywhere.
    fn lifted(&mut self, l: usize, c: &mut Chance) {
        for (name, cells) in self.rooms(l) {
            let passage = self.levels[l].roles.get(name) == Some(&rooms::PASSAGES);
            if cells.len() < 6 || passage || self.levels[l].clear < 4.15 || !c.yes(0.4) {
                continue;
            }
            let kept = self.kept(l);
            let own = |p: Place| self.is(l, p) == Some(Use::Floor(name));
            let mut plans: Vec<BTreeMap<Place, Option<usize>>> = Vec::new();
            for way in 0..4 {
                let (step, across) = (on((0, 0), way, 1), on((0, 0), (way + 1) % 4, 1));
                let along = |p: Place| p.0 * step.0 + p.1 * step.1;
                let aside = |p: Place| p.0 * across.0 + p.1 * across.1;
                let last = cells.iter().map(|&p| along(p)).min().unwrap_or(0);
                for deep in 1..=2 {
                    let up: BTreeSet<Place> = cells
                        .iter()
                        .copied()
                        .filter(|&p| along(p) < last + deep)
                        .collect();
                    let one = reached(&[*up.iter().next().unwrap()], &|p| up.contains(&p));
                    let good = up.len() >= 2
                        && 2 * up.len() <= cells.len()
                        && one.len() == up.len()
                        && up.iter().all(|p| {
                            !kept.contains(p)
                                && (0..4)
                                    .all(|w| matches!(self.side(l, *p, w), Side::Wall | Side::Open))
                        })
                        && self.stays(
                            l,
                            &up.iter()
                                .chain(self.levels[l].raised.keys())
                                .copied()
                                .collect(),
                            true,
                        );
                    if !good {
                        continue;
                    }
                    let plan: BTreeMap<Place, Option<usize>> = up
                        .iter()
                        .map(|&p| {
                            let before = on(p, way, 1);
                            (p, (own(before) && !up.contains(&before)).then_some(way))
                        })
                        .collect();
                    // One edge, or it is no stage but a heap.
                    let wide = up.iter().map(|&p| aside(p)).collect::<BTreeSet<_>>().len();
                    if plan.values().filter(|w| w.is_some()).count() == wide {
                        plans.push(plan);
                    }
                }
            }
            if !plans.is_empty() {
                let k = (c.next() * plans.len() as f64) as usize % plans.len();
                self.levels[l].raised.extend(plans.swap_remove(k));
            }
        }
    }

    /// Puts into the rooms of a floor what they are for.
    fn furnished(&mut self, l: usize, c: &mut Chance) {
        let kept = self.kept(l);
        let rooms = self.rooms(l);
        let floors: Vec<Place> = rooms.values().flatten().copied().collect();
        let raised = self.levels[l].raised.clone();
        let lift = |p: Place| if raised.contains_key(&p) { RAISED } else { 0.0 };
        let mut taken: BTreeSet<Place> = BTreeSet::new();
        // Cells with something along a wall: no lamp there as well.
        let mut busy: BTreeSet<Place> = BTreeSet::new();
        let middle = |p: Place| [f64::from(p.0) * CELL, f64::from(p.1) * CELL];
        let mut put: Vec<Placed> = Vec::new();
        let mut place = |fit: Fit, at: [f64; 2], up: f64, way: usize| {
            let p = ((at[0] / CELL).round() as i32, (at[1] / CELL).round() as i32);
            let hangs = matches!(fit, Fit::Hung | Fit::Pillar(_));
            put.push(Placed {
                fit,
                level: l,
                at,
                up: up + if hangs { 0.0 } else { lift(p) },
                way,
            });
        };
        // Takes a cell whole, if one can still walk everywhere else.
        let take = |p: Place, taken: &mut BTreeSet<Place>| {
            let door = (0..4).any(|w| self.side(l, p, w) == Side::Way);
            if door || taken.contains(&p) || !self.floor(l, p) || kept.contains(&p) {
                return false;
            }
            let good = match raised.get(&p) {
                Some(steps) => steps.is_none() || raised.len() >= 3,
                None => {
                    let mut then: BTreeSet<Place> = raised.keys().copied().collect();
                    then.extend(taken.iter().copied());
                    then.insert(p);
                    self.stays(l, &then, true)
                }
            };
            if good {
                taken.insert(p);
            }
            good
        };
        for (&name, hall) in &rooms {
            let which = self.levels[l].roles.get(name).copied().unwrap_or(0);
            let role = &ROLES[which];
            if which == rooms::PASSAGES {
                continue;
            }
            let small = hall.len() < 6;
            let count = hall.len() as f64;
            let mean =
                |f: fn(&Place) -> i32| hall.iter().map(|p| f64::from(f(p))).sum::<f64>() / count;
            let (mx, mz) = (mean(|p| p.0), mean(|p| p.1));
            let off = |p: &Place| (f64::from(p.0) - mx).powi(2) + (f64::from(p.1) - mz).powi(2);
            let mut inner = hall.clone();
            inner.sort_by(|a, b| off(a).total_cmp(&off(b)));
            // An end: a wall behind, floor of the same room before it, and
            // the longest view of it; what is raised was raised for it.
            let own = |p: Place| self.is(l, p) == Some(Use::Floor(name));
            let view = |p: Place, way: usize| (1..).take_while(|&k| own(on(p, way, k))).count();
            let mut ends: Vec<(Place, usize)> = hall
                .iter()
                .flat_map(|&p| (0..4).map(move |way| (p, way)))
                .filter(|&(p, way)| {
                    view(p, way) > 0 && self.side(l, p, (way + 2) % 4) == Side::Wall
                })
                .collect();
            ends.sort_by_key(|&(p, way)| {
                let across = view(p, (way + 1) % 4).abs_diff(view(p, (way + 3) % 4));
                let stage = raised.contains_key(&p) && raised.get(&p) != Some(&None);
                (!stage, std::cmp::Reverse(view(p, way)), across)
            });
            let along = |p: Place, way: usize, by: f64| {
                let (at, out) = (middle(p), toward(way) * by);
                [at[0] + out.x, at[1] + out.z]
            };
            if let Some(thing) = role.end
                && let Some((p, way)) = ends.iter().copied().find(|&(p, _)| take(p, &mut taken))
            {
                let top = self.top(l, p);
                let dais = role.dais && !raised.contains_key(&p);
                let up = if dais { 0.9 } else { 0.0 };
                if dais {
                    place(Fit::Dais, middle(p), 0.0, way);
                }
                let at = along(p, way, -0.7);
                match thing {
                    Thing::Statue => {
                        let high = (top - lift(p) - up - 0.6).clamp(2.2, 6.5);
                        place(Fit::Figure(high), at, up, way);
                        let side = toward(way + 1) * 1.45;
                        for s in [-1.0, 1.0] {
                            let at = [at[0] + s * side.x, at[1] + s * side.z];
                            place(Fit::Lamp, at, up, way);
                        }
                    }
                    Thing::Shrine => {
                        place(Fit::Altar, at, up, way);
                        if top > 5.0 {
                            place(Fit::Hung, at, top, way);
                        }
                    }
                    Thing::Stela => {
                        for s in [-1.1, 0.0, 1.1] {
                            let side = toward(way + 1) * s;
                            place(Fit::Stela, [at[0] + side.x, at[1] + side.z], up, way);
                        }
                    }
                    _ => place(Fit::Of(thing), along(p, way, -0.8), up, way),
                }
            }
            if let Some(thing) = role.middle
                && let Some(&p) = inner.iter().find(|&&p| take(p, &mut taken))
            {
                // It turns to where one can see it from.
                let way = (0..4).max_by_key(|&w| view(p, w)).unwrap_or(0);
                match thing {
                    Thing::Root => {
                        place(Fit::Basin, middle(p), 0.0, 0);
                        if self.top(l, p) > 4.0 && !small && lift(p) == 0.0 {
                            place(Fit::Hung, middle(p), self.top(l, p), 0);
                        }
                    }
                    Thing::Altar => place(Fit::Altar, middle(p), 0.0, way),
                    _ => place(Fit::Of(thing), middle(p), 0.0, way),
                }
            }
            if let Some(thing) = role.rows {
                // All one way: along the longer side of the room.
                let wide = |f: fn(&Place) -> i32| {
                    let all = hall.iter().map(f);
                    all.clone().max().unwrap_or(0) - all.min().unwrap_or(0)
                };
                let way = usize::from(wide(|p| p.1) > wide(|p| p.0));
                let mut left = if small { 2 } else { hall.len() / 2 };
                for &p in hall {
                    if left > 0 && take(p, &mut taken) {
                        place(Fit::Of(thing), middle(p), 0.0, way);
                        left -= 1;
                    }
                }
            }
            if let Some((thing, share)) = role.walls {
                for &p in hall {
                    if taken.contains(&p) || kept.contains(&p) || raised.get(&p) > Some(&None) {
                        continue;
                    }
                    let walls: Vec<usize> = (0..4)
                        .filter(|&w| self.side(l, p, w) == Side::Wall)
                        .collect();
                    if walls.is_empty() || !c.yes(share) {
                        continue;
                    }
                    let way = c.one_of(&walls);
                    let at = along(p, way, 1.05);
                    match thing {
                        Thing::Figure => place(Fit::Figure(2.7), at, 0.0, way + 2),
                        Thing::Stela => place(Fit::Stela, along(p, way, 1.0), 0.0, way + 2),
                        Thing::Vat | Thing::Orrery => {
                            place(Fit::Of(thing), along(p, way, 0.9), 0.0, way + 2);
                        }
                        _ => place(Fit::Of(thing), at, 0.0, way + 2),
                    }
                    if thing != Thing::Figure {
                        busy.insert(p);
                    }
                }
            }
            // Pillars where four cells of a large room meet, all of one
            // kind in one room.
            if hall.len() >= 8 {
                let kind = c.one_of(&[
                    Pillar::Eight,
                    Pillar::Eight,
                    Pillar::Fluted,
                    Pillar::Fluted,
                    Pillar::Lit,
                    Pillar::Bared,
                ]);
                for &(x, z) in hall {
                    let four = [(x, z), (x + 1, z), (x, z + 1), (x + 1, z + 1)];
                    let clear = four.iter().all(|&p| own(p) && !raised.contains_key(&p));
                    let level = four
                        .iter()
                        .all(|&p| (self.top(l, p) - self.top(l, (x, z))).abs() < 0.1);
                    if clear && level {
                        let at = [(f64::from(x) + 0.5) * CELL, (f64::from(z) + 0.5) * CELL];
                        place(Fit::Pillar(kind), at, self.top(l, (x, z)), 0);
                    }
                }
            }
        }
        // What has come off the walls lies under them.
        for &p in &floors {
            let wall = (0..4).find(|&w| self.side(l, p, w) == Side::Wall);
            if let Some(way) = wall
                && !taken.contains(&p)
                && !matches!(raised.get(&p), Some(Some(_)))
                && c.yes(0.4)
            {
                let out = toward(way) * 1.2 + toward(way + 1) * c.between(-0.9, 0.9);
                let at = middle(p);
                place(Fit::Rubble, [at[0] + out.x, at[1] + out.z], 0.0, way);
            }
        }
        // Light: a lamp in the hall's corners, a strip on every other wall.
        for &p in &floors {
            let walls: Vec<usize> = (0..4)
                .filter(|&w| self.side(l, p, w) == Side::Wall)
                .collect();
            let at = middle(p);
            // Few lights in the passages below, and none where a wall is
            // hidden.
            let passage = self.role(l, p) == Some(rooms::PASSAGES);
            if passage && !c.yes(0.22) || busy.contains(&p) && walls.len() < 2 {
                continue;
            }
            let corner = walls
                .iter()
                .copied()
                .find(|w| walls.contains(&((w + 1) % 4)));
            if let Some(way) = corner
                && !taken.contains(&p)
                && !kept.contains(&p)
                && !busy.contains(&p)
                && !passage
                && !matches!(raised.get(&p), Some(Some(_)))
            {
                let out = (toward(way) + toward(way + 1)) * 1.05;
                place(Fit::Lamp, [at[0] + out.x, at[1] + out.z], 0.0, way);
            } else if let Some(&way) = walls.first()
                && !busy.contains(&p)
                && !taken.contains(&p)
                && (passage || walls.len() > 1 || (p.0 + p.1).rem_euclid(2) == 0)
            {
                place(Fit::Sconce, [at[0], at[1]], 1.75, way);
            }
        }
        if let Some(f) = self.flights.get(l) {
            for p in f.takes() {
                let wall = (0..4).find(|&w| {
                    let along =
                        matches!(f.kind, Kinds::Straight { .. }) && (w + f.way).is_multiple_of(2);
                    !along && self.side(l, p, w) == Side::Wall
                });
                if let Some(way) = wall {
                    let near = f
                        .feet()
                        .iter()
                        .map(|q| (q.0 - p.0).abs() + (q.1 - p.1).abs())
                        .min();
                    let up = match f.kind {
                        Kinds::Straight { long, .. } => {
                            let rise = self.levels[l + 1].floor - self.levels[l].floor;
                            rise * f64::from(near.unwrap_or(1)) / f64::from(long)
                        }
                        Kinds::Winding { .. } => 2.5,
                    };
                    place(Fit::Sconce, middle(p), up + 1.6, way);
                }
            }
        }
        self.fits.extend(put);
    }
}

/// Draws into a shape in the frame of a wall or a stair: metres along it,
/// up, and into the room.
struct Frame {
    foot: DVec3,
    along: DVec3,
    into: DVec3,
}

impl Frame {
    fn at(&self, along: f64, up: f64, into: f64) -> DVec3 {
        self.foot + self.along * along + DVec3::Y * up + self.into * into
    }

    /// A block between two places.
    fn block(&self, a: [f64; 3], b: [f64; 3], stuff: Stuff, shape: &mut Shape) {
        let ring = [(a[0], a[2]), (b[0], a[2]), (b[0], b[2]), (a[0], b[2])]
            .map(|(s, i)| self.at(s, 0.0, i) - DVec3::Y * self.foot.y);
        shape.block(&ring, self.foot.y + a[1], self.foot.y + b[1], stuff);
    }

    /// A face of a wall over so much of its length, from heights at either
    /// end to heights at either end.
    fn face(
        &self,
        s: [f64; 2],
        low: [f64; 2],
        high: [f64; 2],
        into: f64,
        stuff: Stuff,
        shape: &mut Shape,
    ) {
        if high[0] - low[0] < 1.0e-6 && high[1] - low[1] < 1.0e-6 {
            return;
        }
        shape.four(
            [
                self.at(s[0], low[0], into),
                self.at(s[1], low[1], into),
                self.at(s[1], high[1], into),
                self.at(s[0], high[0], into),
            ],
            self.into,
            stuff,
            0.0,
        );
    }
}

/// The outline of a way through, from its foot on the left up and over to
/// its foot on the right.
const OUTLINE: [(f64, f64); 6] = [
    (-WAY.0, 0.0),
    (-WAY.0, WAY.1),
    (-WAY.2, WAY.3),
    (WAY.2, WAY.3),
    (WAY.0, WAY.1),
    (WAY.0, 0.0),
];

/// A wall with a way through it, from `half` left of its middle to as much
/// right, up to `top`; the way's sides go `deep` into the wall.
fn way_face(f: &Frame, half: f64, top: f64, deep: f64, shape: &mut Shape) {
    let stuff = Stuff::Skin;
    for side in [-1.0, 1.0] {
        f.face(
            [side * WAY.0, side * half],
            [0.0; 2],
            [WAY.1; 2],
            0.0,
            stuff,
            shape,
        );
        f.face(
            [side * WAY.0, side * half],
            [WAY.1; 2],
            [WAY.3; 2],
            0.0,
            stuff,
            shape,
        );
        // The corner cut from its head.
        shape.three(
            [
                f.at(side * WAY.0, WAY.1, 0.0),
                f.at(side * WAY.0, WAY.3, 0.0),
                f.at(side * WAY.2, WAY.3, 0.0),
            ],
            f.into,
            stuff,
            0.0,
        );
    }
    f.face([-half, half], [WAY.3; 2], [top; 2], 0.0, stuff, shape);
    for pair in OUTLINE.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        let inward = f.at(0.0, 1.2, 0.0) - f.at(0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.0);
        shape.four(
            [
                f.at(x0, y0, 0.0),
                f.at(x1, y1, 0.0),
                f.at(x1, y1, -deep),
                f.at(x0, y0, -deep),
            ],
            inward,
            stuff,
            0.0,
        );
    }
}

/// The frame round a way through: it stands proud of the wall, with a line
/// of light up either side.
fn way_frame(f: &Frame, shape: &mut Shape) {
    let (broad, proud) = (0.34, 0.2);
    let outer = |k: usize| {
        let (x, y) = OUTLINE[k];
        let over = [0.0, 0.14, 0.3, 0.3, 0.14, 0.0][k];
        (
            x + broad * x.signum() * if k == 2 || k == 3 { 0.45 } else { 1.0 },
            y + over,
        )
    };
    for k in 0..5 {
        let (a, b, c, d) = (OUTLINE[k], OUTLINE[k + 1], outer(k + 1), outer(k));
        shape.four(
            [
                f.at(a.0, a.1, proud),
                f.at(b.0, b.1, proud),
                f.at(c.0, c.1, proud),
                f.at(d.0, d.1, proud),
            ],
            f.into,
            Stuff::Diamond,
            0.0,
        );
        let middle = f.at(0.0, 1.5, 0.0);
        for (p, q, s) in [(a, b, 1.0), (d, c, -1.0)] {
            let face = [
                f.at(p.0, p.1, 0.0),
                f.at(q.0, q.1, 0.0),
                f.at(q.0, q.1, proud),
                f.at(p.0, p.1, proud),
            ];
            let away = middle - 0.5 * (face[0] + face[1]);
            shape.four(face, away * s, Stuff::Diamond, 0.0);
        }
    }
    for side in [-1.0, 1.0] {
        let x = side * (WAY.0 + 0.5 * broad);
        f.block(
            [x - 0.035, 0.5, 0.0],
            [x + 0.035, WAY.1 - 0.1, proud + 0.03],
            Stuff::Glow,
            shape,
        );
        // A wedge at its foot, leaning out.
        shape.four(
            [
                f.at(x - 0.3, 0.0, 0.55),
                f.at(x + 0.3, 0.0, 0.55),
                f.at(x + 0.25, 0.9, proud),
                f.at(x - 0.25, 0.9, proud),
            ],
            f.into + DVec3::Y * 0.3,
            Stuff::Skin,
            0.0,
        );
        for (s, t) in [(-0.3, -0.25), (0.3, 0.25)] {
            shape.three(
                [
                    f.at(x + s, 0.0, 0.55),
                    f.at(x + t, 0.9, proud),
                    f.at(x + s, 0.0, 0.0),
                ],
                f.along * s,
                Stuff::Skin,
                0.0,
            );
        }
    }
}

/// A flight of steps: from the middle of its foot over `run`, level, up by
/// `rise`, `half` to either side; its steps stand on solid stone.
fn steps(foot: DVec3, run: DVec3, half: DVec3, rise: f64, shape: &mut Shape) {
    let many = (rise / STEP).ceil().max(1.0) as usize;
    let (tread, up) = (run / many as f64, rise / many as f64);
    for k in 0..many {
        let at = foot + tread * k as f64 + DVec3::Y * up * k as f64;
        let over = DVec3::Y * up;
        shape.four(
            [at - half, at + half, at + half + over, at - half + over],
            -run,
            Stuff::Skin,
            0.0,
        );
        let next = at + tread + over;
        shape.four(
            [at - half + over, at + half + over, next + half, next - half],
            DVec3::Y,
            Stuff::Skin,
            0.0,
        );
        // Its sides, down to the foot, where they are not against a wall.
        for side in [-1.0, 1.0] {
            let h = half * side;
            let low = |p: DVec3| DVec3::new(p.x, foot.y, p.z);
            shape.four(
                [low(at + h), low(next + h), next + h, at + h + over],
                h,
                Stuff::Skin,
                0.0,
            );
        }
    }
}

/// A flight of a winding stair: steps carried by a slanting slab, so that
/// one can pass under it.
fn winding(foot: DVec3, run: DVec3, half: DVec3, rise: f64, shape: &mut Shape) {
    let many = (rise / STEP).ceil().max(1.0) as usize;
    let (tread, up) = (run / many as f64, DVec3::Y * rise / many as f64);
    let under = DVec3::Y * 0.4;
    for k in 0..many {
        let at = foot + (tread + up) * k as f64;
        let next = at + tread + up;
        shape.four(
            [at - half, at + half, at + half + up, at - half + up],
            -run,
            Stuff::Skin,
            0.0,
        );
        shape.four(
            [at - half + up, at + half + up, next + half, next - half],
            DVec3::Y,
            Stuff::Skin,
            0.0,
        );
        for h in [half, -half] {
            shape.four(
                [at + h - under, next + h - under, next + h, at + h + up],
                h,
                Stuff::Skin,
                0.0,
            );
        }
        shape.four(
            [
                at - half - under,
                at + half - under,
                next + half - under,
                next - half - under,
            ],
            -DVec3::Y,
            Stuff::Skin,
            0.0,
        );
    }
}

fn eight(middle: DVec3, r: f64) -> [DVec3; 8] {
    std::array::from_fn(|k| {
        let a = -TAU * (k as f64 + 0.5) / 8.0;
        DVec3::new(middle.x + a.sin() * r, 0.0, middle.z + a.cos() * r)
    })
}

fn square(middle: DVec3, half: f64) -> [DVec3; 4] {
    [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
        .map(|(x, z)| DVec3::new(middle.x + x * half, 0.0, middle.z + z * half))
}

/// Two slabs with the line of writing between them, round a pillar or along
/// a wall: how far each part reaches out, from its lowest edge up.
const GIRDLE: [(f64, f64, f64, Stuff); 3] = [
    (0.0, 0.14, 0.14, Stuff::Skin),
    (0.14, 0.60, 0.04, Stuff::Script),
    (0.60, 0.74, 0.14, Stuff::Skin),
];

/// How high the line of writing lies in a room so high.
fn line(top: f64) -> f64 {
    LINE.min(top - 1.2)
}

/// A pillar from a floor to a ceiling, by the one order they all have.
fn pillar(kind: Pillar, at: DVec3, high: f64, half: f64, shape: &mut Shape) {
    let y = at.y;
    let ring = |r: f64| -> Vec<DVec3> {
        match kind {
            Pillar::Square => square(at, r).to_vec(),
            _ => eight(at, r * 1.0824).to_vec(),
        }
    };
    let girdle = y + line(high);
    let mut slab = |r: f64, low: f64, high: f64, stuff: Stuff| {
        shape.block(&ring(r), low, high, stuff);
    };
    slab(half + 0.13, y, y + FOOT, Stuff::Chain);
    slab(half + 0.18, y + FOOT, y + FOOT + 0.1, Stuff::Skin);
    for (low, up, out, stuff) in GIRDLE {
        slab(half + 0.6 * out, girdle + low, girdle + up, stuff);
    }
    for (k, out) in [0.08, 0.18, 0.3].into_iter().enumerate() {
        let low = y + high - 0.9 + 0.3 * k as f64;
        slab(half + out, low, low + 0.24, Stuff::Skin);
    }
    let foot = y + FOOT;
    let panel = (y + 1.15, girdle - 0.3);
    match kind {
        Pillar::Square | Pillar::Eight | Pillar::Fluted => {
            if kind == Pillar::Fluted {
                // Its shaft is a star of sixteen edges.
                let star: Vec<DVec3> = (0..32)
                    .map(|k| {
                        let a = -TAU * f64::from(k) / 32.0;
                        let r = half * if k % 2 == 0 { 1.06 } else { 0.86 };
                        DVec3::new(at.x + a.sin() * r, 0.0, at.z + a.cos() * r)
                    })
                    .collect();
                shape.block(&star, foot, y + high, Stuff::Skin);
            } else {
                shape.block(&ring(half), foot, y + high, Stuff::Skin);
            }
            shape.block(&ring(half + 0.03), panel.0, panel.1, Stuff::Script);
        }
        Pillar::Lit => {
            // Four quarters, and light between them.
            let r = 0.6 * half;
            for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let q = at + DVec3::new(x * r, 0.0, z * r);
                shape.block(&square(q, 0.42 * half), foot, y + high, Stuff::Skin);
                shape.block(
                    &square(q, 0.42 * half + 0.015),
                    panel.0,
                    panel.1,
                    Stuff::Script,
                );
            }
            shape.block(&square(at, 0.1 * half), foot, y + high, Stuff::Glow);
            shape.block(&square(at, 0.18 * half), foot, panel.0, Stuff::Diamond);
        }
        Pillar::Bared => {
            let low = y + 0.42 * high;
            let top = girdle - 0.05;
            shape.block(&ring(half), foot, low, Stuff::Skin);
            shape.block(&ring(half), top, y + high, Stuff::Skin);
            // What it is really made of.
            for k in 0..7 {
                let a = TAU * f64::from(k) / 7.0;
                let out = DVec3::new(a.sin(), 0.0, a.cos()) * half * 0.62;
                let (a, b) = (DVec3::Y * (low - 0.3), DVec3::Y * (top + 0.2));
                let foot = DVec3::new(at.x, 0.0, at.z) + out;
                shard(foot + a, foot * 1.0 - out * 0.25 + b, 0.2, shape);
            }
            // The broken edge of its stone.
            for k in 0..8 {
                let a = -TAU * f64::from(k) / 8.0;
                let out = DVec3::new(a.sin(), 0.0, a.cos()) * half * 0.8;
                let tall = [0.34, 0.12, 0.5, 0.2, 0.08, 0.42, 0.26, 0.15][k as usize];
                let foot = DVec3::new(at.x, low - 0.1, at.z) + out;
                shape.beam(
                    foot,
                    foot + DVec3::Y * (0.1 + tall),
                    0.36 * half,
                    Stuff::Skin,
                );
            }
        }
    }
}

/// A hooded figure in a long cloak, its hands together before it. Where
/// its face would be is black crystal.
fn figure(at: DVec3, way: DVec3, high: f64, shape: &mut Shape) {
    let side = DVec3::Y.cross(way);
    // Height, half width, half depth, and how far it leans forward, as
    // shares of the whole height.
    let rings = [
        (0.0, 0.170, 0.150, 0.00),
        (0.10, 0.150, 0.130, 0.00),
        (0.45, 0.135, 0.105, 0.00),
        (0.68, 0.165, 0.110, 0.01),
        (0.78, 0.150, 0.100, 0.02),
        (0.83, 0.085, 0.085, 0.035),
        (0.91, 0.080, 0.090, 0.045),
        (0.97, 0.050, 0.060, 0.03),
        (1.0, 0.010, 0.012, 0.00),
    ];
    let many = 14;
    let on = |i: usize, k: usize| {
        let (h, w, d, lean) = rings[i];
        let a = TAU * (k % many) as f64 / many as f64;
        // Folds in the cloak: every other edge lies further in.
        let fold = if k.is_multiple_of(2) || i > 4 {
            1.0
        } else {
            0.86
        };
        at + DVec3::Y * h * high
            + side * a.sin() * w * high * fold
            + way * (a.cos() * d * fold + lean) * high
    };
    for i in 0..rings.len() - 1 {
        for k in 0..many {
            let c = [on(i, k), on(i, k + 1), on(i + 1, k + 1), on(i + 1, k)];
            let axis = at + DVec3::Y * 0.5 * (rings[i].0 + rings[i + 1].0) * high;
            shape.four(c, 0.25 * c.iter().sum::<DVec3>() - axis, Stuff::Skin, 0.0);
        }
    }
    let p = |x: f64, y: f64, z: f64| at + side * x * high + DVec3::Y * y * high + way * z * high;
    // The hollow of the hood: a black facet set in its front.
    let face = [
        (0.0, 0.945),
        (0.045, 0.90),
        (0.035, 0.85),
        (0.0, 0.825),
        (-0.035, 0.85),
        (-0.045, 0.90),
    ];
    for k in 0..6 {
        let (a, b) = (face[k], face[(k + 1) % 6]);
        shape.three(
            [p(a.0, a.1, 0.137), p(b.0, b.1, 0.137), p(0.0, 0.885, 0.152)],
            way,
            Stuff::Diamond,
            0.0,
        );
    }
    // Sleeves meeting, and what they hold.
    for s in [-1.0, 1.0] {
        shape.beam(
            p(s * 0.14, 0.70, 0.06),
            p(s * 0.02, 0.60, 0.15),
            0.075 * high,
            Stuff::Skin,
        );
    }
    crystal(
        p(0.0, 0.575, 0.165),
        DVec3::Y,
        0.11 * high,
        0.018 * high,
        Stuff::Glow,
        shape,
    );
}

/// The colours of the light on a floor: of its lamps, and of what is great
/// in it.
fn hues(l: usize) -> ([f32; 3], [f32; 3]) {
    match l % 4 {
        0 => ([1.0, 0.62, 0.30], [0.62, 0.42, 1.0]),
        1 => ([0.30, 0.86, 0.80], [1.0, 0.45, 0.30]),
        2 => ([0.60, 0.45, 1.0], [0.35, 0.9, 0.85]),
        _ => ([1.0, 0.36, 0.30], [1.0, 0.7, 0.35]),
    }
}

impl Within {
    /// Metres from one floor to the next.
    fn rise(&self, l: usize) -> f64 {
        self.levels[l + 1].floor - self.levels[l].floor
    }

    /// The colours of the light on a floor; below the ground it is green.
    fn hues(&self, l: usize) -> ([f32; 3], [f32; 3]) {
        if l < self.ground {
            ([0.42, 0.95, 0.55], [0.95, 0.5, 0.85])
        } else {
            hues(l - self.ground)
        }
    }

    /// Over a way through, in light: the name of the room it leads to.
    fn named(&self, l: usize, p: Place, way: usize, shape: &mut Shape) {
        let Some(role) = self.role(l, on(p, way, 1)) else {
            return;
        };
        if self.top(l, p) < 4.05 {
            return;
        }
        let name = rooms::sign(role);
        let out = toward(way);
        let f = Frame {
            foot: self.middle(l, p) + out * (0.5 * CELL - WALL),
            along: DVec3::Y.cross(-out),
            into: -out,
        };
        let size = 0.34;
        let half = 0.5 * name.long * size;
        let low = WAY.3 + 0.32;
        let plate = (low, low + 0.52);
        f.block(
            [-half - 0.14, plate.0, 0.0],
            [half + 0.14, plate.1, 0.12],
            Stuff::Diamond,
            shape,
        );
        for (x, sign) in &name.signs {
            for stroke in sign.strokes() {
                let on = |q: [f64; 2]| {
                    f.at(
                        (x + q[0]) * size - half,
                        plate.0 + 0.075 + q[1] * size,
                        0.128,
                    )
                };
                let mut line = |a: [f64; 2], b: [f64; 2], wide: [f64; 2]| {
                    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                    let long = dx.hypot(dy).max(1.0e-6);
                    let (nx, ny) = (-dy / long, dx / long);
                    let c = [
                        on([a[0] + nx * wide[0], a[1] + ny * wide[0]]),
                        on([b[0] + nx * wide[1], b[1] + ny * wide[1]]),
                        on([b[0] - nx * wide[1], b[1] - ny * wide[1]]),
                        on([a[0] - nx * wide[0], a[1] - ny * wide[0]]),
                    ];
                    shape.four(c, f.into, Stuff::Glow, 0.0);
                };
                let thin = 1.15 * crate::tongue::THIN;
                match stroke {
                    Stroke::Line(a, b) => line(a, b, [thin; 2]),
                    Stroke::Wedge(a, b, broad) => line(a, b, [broad, 0.01]),
                    Stroke::Loop(m, r) => {
                        for k in 0..10 {
                            let at = |k: i32| {
                                let a = TAU * f64::from(k) / 10.0;
                                [m[0] + r * a.sin(), m[1] + r * a.cos()]
                            };
                            line(at(k), at(k + 1), [thin; 2]);
                        }
                    }
                }
            }
        }
    }

    fn middle(&self, l: usize, p: Place) -> DVec3 {
        DVec3::new(
            f64::from(p.0) * CELL,
            self.levels[l].floor,
            f64::from(p.1) * CELL,
        )
    }

    /// Its faces and where its light comes from. The faces look into the
    /// rooms.
    pub fn shape(&self) -> (Shape, Vec<Light>) {
        let mut shape = Shape::default();
        let mut lights = Vec::new();
        for l in 0..self.levels.len() {
            for (&p, &u) in &self.levels[l].cells {
                shape.mark.says = self.says(l, p);
                self.cell(l, p, u, &mut shape);
            }
            self.corners(l, &mut shape);
        }
        for f in &self.flights {
            self.stair(f, &mut shape);
        }
        for f in &self.fits {
            let p = (
                (f.at[0] / CELL).round() as i32,
                (f.at[1] / CELL).round() as i32,
            );
            shape.mark.says = self.says(f.level, p);
            self.fitted(f, &mut shape, &mut lights);
        }
        shape.mark.says = 0;
        self.passage(&mut shape);
        for &(l, p, way) in &self.ways {
            self.named(l, p, way, &mut shape);
        }
        // The lines of light beside each way through.
        for &(l, p, way) in &self.ways {
            let at = self.middle(l, p) + toward(way) * (0.5 * CELL - 0.8) + DVec3::Y * 1.8;
            let (_, great) = self.hues(l);
            lights.push(Light {
                at,
                colour: great.map(|c| 0.5 * c),
                reach: 4.0,
            });
        }
        (shape, lights)
    }

    /// The faces of a building with this inside: its shell, led through,
    /// without what of it would stand in the rooms, and the inside.
    pub fn joined_to(&self, building: &Building) -> (Shape, Shape, Vec<Light>) {
        let mut shell = Within::shell(building).shape();
        let half = 0.5 * CELL - 0.02;
        let mut boxes: Vec<(DVec3, DVec3)> = Vec::new();
        for l in 0..self.levels.len() {
            for &p in self.levels[l].cells.keys() {
                let m = self.middle(l, p);
                let shaft = self.flights.get(l).is_some_and(|f| f.takes().contains(&p));
                let up = if l + 1 < self.levels.len() && (l >= self.ground || shaft) {
                    self.rise(l)
                } else {
                    self.levels[l].clear
                };
                boxes.push((
                    m - DVec3::new(half, 0.02, half),
                    m + DVec3::new(half, up.max(self.top(l, p)), half),
                ));
            }
        }
        let low = boxes.iter().fold(DVec3::MAX, |a, b| a.min(b.0));
        let high = boxes.iter().fold(DVec3::MIN, |a, b| a.max(b.1));
        let mut kept = Vec::with_capacity(shell.faces.len());
        let mut left = std::mem::take(&mut shell.faces);
        while let Some(f) = left.pop() {
            let c = f.corners;
            let (a, b) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
            let apart = |a: DVec3, b: DVec3, low: DVec3, high: DVec3| {
                a.cmpgt(high).any() || b.cmplt(low).any()
            };
            if apart(a, b, low, high) || boxes.iter().all(|x| apart(a, b, x.0, x.1)) {
                kept.push(f);
                continue;
            }
            let long = |k: usize| (c[(k + 1) % 3] - c[k]).length();
            let k = (0..3).fold(0, |a, b| if long(b) > long(a) { b } else { a });
            if long(k) < 0.8 {
                continue;
            }
            let (p, q, r) = (c[k], c[(k + 1) % 3], c[(k + 2) % 3]);
            let m = 0.5 * (p + q);
            left.push(Face {
                corners: [p, m, r],
                ..f
            });
            left.push(Face {
                corners: [m, q, r],
                ..f
            });
        }
        shell.faces = kept;
        let (inside, lights) = self.shape();
        (shell, inside, lights)
    }

    /// The floor, ceiling and sides of one cell.
    fn cell(&self, l: usize, p: Place, u: Use, shape: &mut Shape) {
        let level = &self.levels[l];
        let m = self.middle(l, p);
        let half = 0.5 * CELL;
        let top = self.top(l, p);
        let plate = |y: f64, out: DVec3, stuff: Stuff, shape: &mut Shape| {
            let c = [(-half, half), (half, half), (half, -half), (-half, -half)]
                .map(|(x, z)| m + DVec3::new(x, y, z));
            shape.four(c, out, stuff, 0.0);
        };
        let well = l > 0 && self.flights[l - 1].takes().contains(&p);
        if matches!(u, Use::Floor(_) | Use::Run(_)) && !well {
            plate(0.0, DVec3::Y, Stuff::Skin, shape);
        }
        if top <= level.clear + 0.01 {
            // Passages below have plain ceilings; rooms the labyrinth.
            let plain = self.role(l, p).is_none_or(|k| k == rooms::PASSAGES);
            let stuff = if plain { Stuff::Skin } else { Stuff::Maze };
            plate(top, -DVec3::Y, stuff, shape);
        }
        if let Some(&steps_down) = level.raised.get(&p) {
            // A raised cell: a block, and before its edge the steps.
            let way = steps_down.unwrap_or(0);
            let f = Frame {
                foot: m,
                along: DVec3::Y.cross(toward(way)),
                into: toward(way),
            };
            let edge = if steps_down.is_some() {
                half - 0.85
            } else {
                half
            };
            f.block(
                [-half, 0.0, -half],
                [half, RAISED, edge],
                Stuff::Skin,
                shape,
            );
            if steps_down.is_some() {
                steps(
                    m + toward(way) * half,
                    -toward(way) * 0.85,
                    f.along * half,
                    RAISED,
                    shape,
                );
            }
        }
        for way in 0..4 {
            let out = toward(way);
            let f = Frame {
                foot: m + out * half,
                along: DVec3::Y.cross(out),
                into: -out,
            };
            // Where a flight ends its steps run up to the very edge.
            let ends = matches!(u, Use::Run(k) if self.flights[k].way == way
                && matches!(self.flights[k].kind, Kinds::Straight { .. }));
            let wall = Frame {
                foot: f.foot - out * if ends { 0.0 } else { WALL },
                along: f.along,
                into: f.into,
            };
            let next = on(p, way, 1);
            match self.side(l, p, way) {
                Side::Wall => {
                    wall.face([-half, half], [0.0; 2], [top; 2], 0.0, Stuff::Skin, shape);
                    if matches!(u, Use::Floor(_)) {
                        // A line of black crystal let into the floor.
                        if !level.raised.contains_key(&p) {
                            wall.block(
                                [-half, 0.0, 0.42],
                                [half, 0.012, 0.49],
                                Stuff::Diamond,
                                shape,
                            );
                        }
                        dressed(&wall, half, top, None, shape);
                    }
                }
                Side::Way => {
                    way_face(&wall, half, top, WALL, shape);
                    way_frame(&wall, shape);
                    dressed(&wall, half, top, Some(WAY.0 + 0.5), shape);
                    // The floor of the way itself.
                }
                Side::Rail | Side::Open => {
                    // Where the next cell is closed lower than this one.
                    let other = self.top(l, next);
                    if other < top - 0.01 {
                        f.face([-half, half], [other; 2], [top; 2], 0.0, Stuff::Skin, shape);
                    }
                    if self.side(l, p, way) == Side::Rail {
                        f.block([-half, 0.0, 0.0], [half, 0.82, 0.3], Stuff::Skin, shape);
                        f.block([-half, 0.86, -0.06], [half, 1.0, 0.36], Stuff::Skin, shape);
                        f.block(
                            [-half + 0.5, 0.35, 0.3],
                            [half - 0.5, 0.6, 0.32],
                            Stuff::Script,
                            shape,
                        );
                    } else if way < 2
                        && matches!(u, Use::Floor(_))
                        && self.floor(l, next)
                        && top <= level.clear + 0.01
                        && other <= level.clear + 0.01
                    {
                        // A rib under the ceiling between two cells.
                        f.block(
                            [-half, top - 0.32, -0.28],
                            [half, top, 0.28],
                            Stuff::Skin,
                            shape,
                        );
                    }
                }
            }
        }
    }

    /// Piers where walls meet, end or turn, which also hide their joints.
    fn corners(&self, l: usize, shape: &mut Shape) {
        let mut at: BTreeSet<Place> = BTreeSet::new();
        for &(x, z) in self.levels[l].cells.keys() {
            at.extend([(x, z), (x - 1, z), (x, z - 1), (x - 1, z - 1)]);
        }
        for (x, z) in at {
            let four = [(x, z), (x + 1, z), (x + 1, z + 1), (x, z + 1)];
            let shut = |a: Place, way: usize| {
                let b = on(a, way, 1);
                let held = |p: Place| self.is(l, p).is_some();
                if held(a) {
                    matches!(self.side(l, a, way), Side::Wall | Side::Way)
                } else {
                    held(b)
                }
            };
            // Between the first and second, second and third, and so on.
            let walls = [
                shut(four[0], 1),
                shut(four[1], 0),
                shut(four[2], 3),
                shut(four[3], 2),
            ];
            let count = walls.iter().filter(|&&w| w).count();
            if count == 0 || (count == 2 && walls[0] == walls[2]) {
                continue;
            }
            let high = four
                .iter()
                .filter(|&&p| self.is(l, p).is_some())
                .map(|&p| self.top(l, p))
                .fold(0.0, f64::max);
            let middle = DVec3::new(
                (f64::from(x) + 0.5) * CELL,
                self.levels[l].floor,
                (f64::from(z) + 0.5) * CELL,
            );
            shape.mark.says = four
                .iter()
                .map(|&p| self.says(l, p))
                .find(|&s| s > 0)
                .unwrap_or(0);
            pillar(Pillar::Square, middle, high, 0.46, shape);
        }
    }

    fn stair(&self, f: &Flight, shape: &mut Shape) {
        let rise = self.rise(f.level);
        let way = toward(f.way);
        let beside = toward(f.beside());
        match f.kind {
            Kinds::Straight { long, wide } => {
                let foot = self.middle(f.level, f.from)
                    + way * 0.5 * CELL
                    + beside * 0.5 * CELL * f64::from(wide - 1);
                let run = way * CELL * f64::from(long);
                let half = beside * (0.5 * CELL * f64::from(wide) - WALL);
                steps(foot, run, half, rise, shape);
                if wide > 1 {
                    // Low cheeks up either side of a great flight.
                    for side in [-1.0, 1.0] {
                        for k in 0..long {
                            let a = f64::from(k) / f64::from(long);
                            let b = f64::from(k + 1) / f64::from(long);
                            let at = |t: f64, y: f64| {
                                foot + run * t + half * side * 0.94 + DVec3::Y * (rise * t + y)
                            };
                            shape.beam(at(a, 0.45), at(b, 0.45), 0.42, Stuff::Skin);
                        }
                    }
                }
            }
            Kinds::Winding { .. } => {
                // In its own frame: the corner by its foot, metres along the
                // way it turns to and along the way one goes in.
                let corner = self.middle(f.level, f.from) + way * 0.5 * CELL - beside * 0.5 * CELL;
                let at = |u: f64, v: f64, y: f64| corner + beside * u + way * v + DVec3::Y * y;
                let (near, far) = (3.0, 2.0 * CELL - 3.0);
                let (edge, end) = (WALL, 2.0 * CELL - WALL);
                let lane = 0.5 * (edge + near);
                let half = 0.5 * (near - edge);
                let long = far - near;
                let quarter = 0.25 * rise;
                let other = end - (lane - edge);
                winding(
                    at(near, lane, 0.0),
                    beside * long,
                    way * half,
                    quarter,
                    shape,
                );
                winding(
                    at(other, near, quarter),
                    way * long,
                    beside * half,
                    quarter,
                    shape,
                );
                winding(
                    at(far, other, 2.0 * quarter),
                    -beside * long,
                    way * half,
                    quarter,
                    shape,
                );
                winding(
                    at(lane, far, 3.0 * quarter),
                    -way * long,
                    beside * half,
                    quarter,
                    shape,
                );
                // Landings, and the pier it winds round.
                let mut slab = |u: [f64; 2], v: [f64; 2], low: f64, high: f64| {
                    let ring = [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])]
                        .map(|(u, v)| at(u, v, 0.0));
                    shape.block(&ring, corner.y + low, corner.y + high, Stuff::Skin);
                };
                let thick = 0.4;
                slab([far, end], [edge, near], quarter - thick, quarter);
                slab([far, end], [far, end], 2.0 * quarter - thick, 2.0 * quarter);
                slab(
                    [edge, near],
                    [far, end],
                    3.0 * quarter - thick,
                    3.0 * quarter,
                );
                slab([0.0, near], [0.0, near], rise - thick, rise);
                let goes_on = self
                    .flights
                    .get(f.level + 1)
                    .is_some_and(|g| (g.kind, g.from, g.way) == (f.kind, f.from, f.way));
                if goes_on {
                    slab([near, far], [near, far], 0.0, rise);
                } else {
                    slab([near, far], [near, far], 0.0, rise + 1.0);
                    let (a, b) = (near - 0.12, far + 0.12);
                    slab([a, b], [a, b], rise + 1.0, rise + 1.2);
                    // A low wall where the last landing looks down on the
                    // first flight.
                    slab([near - 0.25, near], [0.0, near], rise, rise + 0.95);
                }
            }
        }
    }

    /// From the recess outside to the first room.
    fn passage(&self, shape: &mut Shape) {
        let d = &self.door;
        let y = self.levels[self.ground].floor;
        let inner = f64::from(self.entry.1) * CELL + 0.5 * CELL;
        let back = |up: f64| d.back - d.leans * up;
        let f = |z: f64| Frame {
            foot: DVec3::new(0.0, y, z),
            along: DVec3::X,
            into: DVec3::Z,
        };
        // What closes the recess round the way through: it leans as the
        // wall outside does.
        let at = |x: f64, up: f64| DVec3::new(x, y + up, back(up));
        let (half, top) = (0.5 * d.wide + 0.1, d.high + 0.1);
        let mut plate = |c: [(f64, f64); 4]| {
            shape.four(c.map(|(x, up)| at(x, up)), DVec3::Z, Stuff::Skin, 0.0);
        };
        for s in [-1.0, 1.0] {
            plate([
                (s * WAY.0, 0.0),
                (s * half, 0.0),
                (s * half, WAY.1),
                (s * WAY.0, WAY.1),
            ]);
            plate([
                (s * WAY.0, WAY.1),
                (s * half, WAY.1),
                (s * half, WAY.3),
                (s * WAY.2, WAY.3),
            ]);
        }
        plate([(-half, WAY.3), (half, WAY.3), (half, top), (-half, top)]);
        // The passage itself.
        let middle = DVec3::new(0.0, y + 1.5, 0.5 * (inner + d.back));
        for pair in OUTLINE.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let c = [
                at(a.0, a.1),
                at(b.0, b.1),
                f(inner).at(b.0, b.1, 0.0),
                f(inner).at(a.0, a.1, 0.0),
            ];
            let out = middle - 0.25 * c.iter().sum::<DVec3>();
            shape.four(c, DVec3::new(out.x, out.y, 0.0), Stuff::Skin, 0.0);
        }
        shape.four(
            [
                DVec3::new(-half, y, d.z),
                DVec3::new(half, y, d.z),
                DVec3::new(half, y, inner),
                DVec3::new(-half, y, inner),
            ],
            DVec3::Y,
            Stuff::Skin,
            0.0,
        );
    }

    fn fitted(&self, f: &Placed, shape: &mut Shape, lights: &mut Vec<Light>) {
        let y = self.levels[f.level].floor + f.up;
        let at = DVec3::new(f.at[0], y, f.at[1]);
        let way = toward(f.way);
        let side = DVec3::Y.cross(way);
        let (lamp, great) = self.hues(f.level);
        let mut c = Chance(
            at.x.to_bits() ^ at.y.to_bits().rotate_left(19) ^ at.z.to_bits().rotate_left(37),
        );
        match f.fit {
            Fit::Of(thing) => {
                let mut pen = Pen {
                    at,
                    way,
                    side,
                    top: self.levels[f.level].clear - f.up,
                    great,
                    c,
                    shape,
                    lights,
                };
                pen.make(thing);
            }
            Fit::Pillar(kind) => {
                pillar(
                    kind,
                    DVec3::new(at.x, self.levels[f.level].floor, at.z),
                    f.up,
                    0.5,
                    shape,
                );
            }
            Fit::Lamp => {
                shape.block(&eight(at, 0.34), y, y + 0.22, Stuff::Skin);
                shape.block(&eight(at, 0.24), y + 0.22, y + 0.5, Stuff::Skin);
                for k in 0..4 {
                    let a = TAU * k as f64 / 4.0 + 0.4;
                    let out = DVec3::new(a.sin(), 0.0, a.cos());
                    let low = at + DVec3::Y * 0.4;
                    let bend = low + out * 0.32 + DVec3::Y * 0.42;
                    shard(low, bend, 0.11, shape);
                    shard(bend, low + out * 0.2 + DVec3::Y * 0.95, 0.09, shape);
                }
                crystal(at + DVec3::Y * 0.5, DVec3::Y, 0.9, 0.13, Stuff::Glow, shape);
                lights.push(Light {
                    at: at + DVec3::Y * 1.35,
                    colour: lamp,
                    reach: 9.0,
                });
            }
            Fit::Sconce => {
                let on = at + way * (0.5 * CELL - WALL);
                let g = Frame {
                    foot: on,
                    along: side,
                    into: -way,
                };
                g.block([-0.22, 0.0, 0.0], [0.22, 0.12, 0.2], Stuff::Diamond, shape);
                g.block([-0.22, 0.9, 0.0], [0.22, 1.02, 0.2], Stuff::Diamond, shape);
                g.block([-0.09, 0.12, 0.02], [0.09, 0.9, 0.13], Stuff::Glow, shape);
                lights.push(Light {
                    at: on - way * 0.6 + DVec3::Y * 0.5,
                    colour: lamp.map(|c| 0.85 * c),
                    reach: 9.0,
                });
            }
            Fit::Figure(high) => {
                shape.block(&square(at, 0.21 * high), y, y + 0.09 * high, Stuff::Skin);
                figure(at + DVec3::Y * 0.09 * high, way, 0.91 * high, shape);
            }
            Fit::Altar => {
                let g = Frame {
                    foot: at,
                    along: side,
                    into: way,
                };
                g.block([-1.2, 0.0, -0.65], [1.2, 0.2, 0.65], Stuff::Skin, shape);
                g.block([-1.0, 0.2, -0.5], [1.0, 0.62, 0.5], Stuff::Script, shape);
                g.block([-1.15, 0.62, -0.62], [1.15, 0.86, 0.62], Stuff::Skin, shape);
                crystal(
                    at + DVec3::Y * 0.86,
                    DVec3::Y,
                    0.55,
                    0.12,
                    Stuff::Glow,
                    shape,
                );
                lights.push(Light {
                    at: at + DVec3::Y * 1.7,
                    colour: great,
                    reach: 7.0,
                });
            }
            Fit::Stela => {
                let g = Frame {
                    foot: at,
                    along: side,
                    into: way,
                };
                g.block([-0.65, 0.0, -0.35], [0.65, 0.25, 0.35], Stuff::Skin, shape);
                // It leans back, and thins upward.
                let p =
                    |s: f64, up: f64, z: f64| g.at(s * (0.52 - 0.05 * up), 0.25 + up, z - 0.1 * up);
                let high = 2.3 + c.between(-0.3, 0.3);
                let skew = c.between(-0.25, 0.25);
                let tops = [high - skew, high + skew];
                let quad = |c: [DVec3; 4], out: DVec3, stuff: Stuff, shape: &mut Shape| {
                    shape.four(c, out, stuff, 0.0)
                };
                quad(
                    [
                        p(-1.0, 0.0, 0.15),
                        p(1.0, 0.0, 0.15),
                        p(1.0, tops[1], 0.15),
                        p(-1.0, tops[0], 0.15),
                    ],
                    way,
                    Stuff::Script,
                    shape,
                );
                quad(
                    [
                        p(-1.0, 0.0, -0.15),
                        p(1.0, 0.0, -0.15),
                        p(1.0, tops[1], -0.15),
                        p(-1.0, tops[0], -0.15),
                    ],
                    -way,
                    Stuff::Script,
                    shape,
                );
                for (s, top) in [(-1.0, tops[0]), (1.0, tops[1])] {
                    quad(
                        [
                            p(s, 0.0, -0.15),
                            p(s, 0.0, 0.15),
                            p(s, top, 0.15),
                            p(s, top, -0.15),
                        ],
                        side * s,
                        Stuff::Skin,
                        shape,
                    );
                }
                quad(
                    [
                        p(-1.0, tops[0], -0.15),
                        p(-1.0, tops[0], 0.15),
                        p(1.0, tops[1], 0.15),
                        p(1.0, tops[1], -0.15),
                    ],
                    DVec3::Y,
                    Stuff::Skin,
                    shape,
                );
            }
            Fit::Basin => {
                let (outer, inner) = (eight(at, 1.75), eight(at, 1.4));
                for k in 0..8 {
                    let j = (k + 1) % 8;
                    let up = |p: DVec3, h: f64| DVec3::new(p.x, y + h, p.z);
                    let out = 0.5 * (outer[k] + outer[j]) - DVec3::new(at.x, 0.0, at.z);
                    shape.four(
                        [
                            up(outer[k], 0.0),
                            up(outer[j], 0.0),
                            up(outer[j], 0.5),
                            up(outer[k], 0.5),
                        ],
                        out,
                        Stuff::Script,
                        0.0,
                    );
                    shape.four(
                        [
                            up(outer[k], 0.5),
                            up(outer[j], 0.5),
                            up(inner[j], 0.5),
                            up(inner[k], 0.5),
                        ],
                        DVec3::Y,
                        Stuff::Skin,
                        0.0,
                    );
                    shape.four(
                        [
                            up(inner[k], 0.1),
                            up(inner[j], 0.1),
                            up(inner[j], 0.5),
                            up(inner[k], 0.5),
                        ],
                        -out,
                        Stuff::Skin,
                        0.0,
                    );
                    shape.three(
                        [up(inner[k], 0.1), up(inner[j], 0.1), up(at, 0.1)],
                        DVec3::Y,
                        Stuff::Glow,
                        0.0,
                    );
                }
                for k in 0..7 {
                    let a = TAU * k as f64 / 6.0 + c.between(-0.2, 0.2);
                    let far = if k == 6 { 0.0 } else { c.between(0.4, 0.95) };
                    let way = DVec3::new(a.sin(), 0.0, a.cos());
                    let up = (DVec3::Y + way * 0.3 * far).normalize();
                    let long = if k == 6 { 2.1 } else { c.between(0.6, 1.4) };
                    crystal(
                        at + way * far,
                        up,
                        long,
                        0.12 * long + 0.04,
                        Stuff::Diamond,
                        shape,
                    );
                }
                lights.push(Light {
                    at: at + DVec3::Y * 0.9,
                    colour: great.map(|c| 1.3 * c),
                    reach: 10.0,
                });
            }
            Fit::Hung => {
                // Told from the ceiling down.
                for (half, low, high) in [
                    (1.35, 0.35, 0.0),
                    (1.0, 0.75, 0.4),
                    (1.15, 1.2, 0.8),
                    (0.7, 1.55, 1.25),
                ] {
                    let stuff = if half == 1.15 {
                        Stuff::Script
                    } else {
                        Stuff::Skin
                    };
                    shape.block(&eight(at, half), y - low, y - high, stuff);
                }
                for k in 0..5 {
                    let a = TAU * k as f64 / 4.0 + 0.3;
                    let far = if k == 4 { 0.0 } else { 0.38 };
                    let out = DVec3::new(a.sin(), 0.0, a.cos()) * far;
                    let long = if k == 4 { 1.3 } else { 0.75 };
                    let stuff = if k == 4 { Stuff::Glow } else { Stuff::Diamond };
                    crystal(
                        at + out - DVec3::Y * 1.5,
                        -DVec3::Y,
                        long,
                        0.15,
                        stuff,
                        shape,
                    );
                }
                lights.push(Light {
                    at: at - DVec3::Y * 3.0,
                    colour: great,
                    reach: 10.0,
                });
            }
            Fit::Rubble => {
                for _ in 0..4 + (c.next() * 8.0) as usize {
                    let size = 0.05 + 0.24 * c.next().powi(3);
                    let on =
                        at + side * c.between(-0.8, 0.8) + way * (0.35 - 0.7 * c.next().powi(2));
                    let turn = c.between(0.0, TAU);
                    let many = 5;
                    let ring: Vec<DVec3> = (0..many)
                        .map(|k| {
                            let a = turn - TAU * (k as f64 + c.between(-0.25, 0.25)) / many as f64;
                            let r = size * c.between(0.7, 1.2);
                            DVec3::new(on.x + a.sin() * r, 0.0, on.z + a.cos() * r)
                        })
                        .collect();
                    // Broken faces run up to a crooked edge.
                    let peak = on
                        + DVec3::Y * size * c.between(0.5, 1.1)
                        + (side * c.between(-0.4, 0.4) + way * c.between(-0.4, 0.4)) * size;
                    for k in 0..many {
                        let (a, b) = (ring[k], ring[(k + 1) % many]);
                        let foot = |p: DVec3| DVec3::new(p.x, y, p.z);
                        let brow = |p: DVec3| {
                            let q = foot(p).lerp(peak, 0.45);
                            DVec3::new(q.x, y + 0.7 * (peak.y - y), q.z)
                        };
                        let out = 0.5 * (a + b) - DVec3::new(on.x, 0.0, on.z);
                        shape.four([foot(a), foot(b), brow(b), brow(a)], out, Stuff::Skin, 0.0);
                        shape.three([brow(a), brow(b), peak], DVec3::Y, Stuff::Skin, 0.0);
                    }
                }
            }
            Fit::Dais => {
                let g = Frame {
                    foot: at,
                    along: side,
                    into: way,
                };
                let half = 0.5 * CELL;
                g.block([-half, 0.0, -half], [half, 0.9, 0.7], Stuff::Skin, shape);
                g.block([-half, 0.3, 0.7], [half, 0.6, 0.72], Stuff::Script, shape);
                steps(
                    at + way * half,
                    -way * (half - 0.7),
                    side * half,
                    0.9,
                    shape,
                );
            }
        }
    }

    /// A way to walk: from before the door through every floor and up every
    /// stair, as places on the floors, a short step apart.
    pub fn walk(&self) -> Vec<DVec3> {
        let mut turns = vec![DVec3::new(0.0, self.levels[self.ground].floor, self.door.z)];
        let blocked: BTreeSet<(usize, Place)> = self
            .fits
            .iter()
            .filter(|f| f.fills())
            .map(|f| {
                (
                    f.level,
                    (
                        (f.at[0] / CELL).round() as i32,
                        (f.at[1] / CELL).round() as i32,
                    ),
                )
            })
            .chain(
                self.levels
                    .iter()
                    .enumerate()
                    .flat_map(|(l, level)| level.raised.keys().map(move |&p| (l, p))),
            )
            .collect();
        for l in self.ground..self.levels.len() {
            let start = if l == self.ground {
                self.entry
            } else {
                self.flights[l - 1].heads()[0]
            };
            // To the foot of the next stair, or on the last floor to
            // wherever is furthest.
            let mut came: BTreeMap<Place, Place> = BTreeMap::from([(start, start)]);
            let mut next = VecDeque::from([start]);
            let mut last = start;
            while let Some(p) = next.pop_front() {
                last = p;
                for way in 0..4 {
                    let q = on(p, way, 1);
                    let opens = matches!(self.side(l, p, way), Side::Open | Side::Way);
                    if opens
                        && self.floor(l, q)
                        && !came.contains_key(&q)
                        && !blocked.contains(&(l, q))
                    {
                        came.insert(q, p);
                        next.push_back(q);
                    }
                }
            }
            let goal = self.flights.get(l).map_or(last, |f| f.feet()[0]);
            let mut way = vec![goal];
            let mut p = goal;
            while p != start {
                let Some(&q) = came.get(&p) else { return turns };
                p = q;
                way.push(p);
            }
            turns.extend(way.into_iter().rev().map(|p| self.middle(l, p)));
            let Some(f) = self.flights.get(l) else { break };
            let rise = self.rise(l);
            let (ahead, beside) = (toward(f.way), toward(f.beside()));
            let foot = self.middle(l, f.from) + ahead * 0.5 * CELL;
            match f.kind {
                Kinds::Straight { long, .. } => {
                    turns.push(foot);
                    turns.push(foot + ahead * CELL * f64::from(long) + DVec3::Y * rise);
                }
                Kinds::Winding { .. } => {
                    let corner = foot - beside * 0.5 * CELL;
                    let at = |u: f64, v: f64, q: f64| {
                        corner + beside * u + ahead * v + DVec3::Y * 0.25 * rise * q
                    };
                    let (lane, other) = (1.675, 2.0 * CELL - 1.675);
                    let (near, far) = (3.0, 2.0 * CELL - 3.0);
                    turns.extend([
                        at(0.5 * CELL, 0.6, 0.0),
                        at(lane, lane, 0.0),
                        at(near, lane, 0.0),
                        at(far, lane, 1.0),
                        at(other, lane, 1.0),
                        at(other, near, 1.0),
                        at(other, far, 2.0),
                        at(other, other, 2.0),
                        at(far, other, 2.0),
                        at(near, other, 3.0),
                        at(lane, other, 3.0),
                        at(lane, far, 3.0),
                        at(lane, near, 4.0),
                        at(lane, lane, 4.0),
                        at(0.5 * CELL, 0.0, 4.0),
                    ]);
                }
            }
        }
        let mut walk = Vec::new();
        for pair in turns.windows(2) {
            let long = (pair[1] - pair[0]).length();
            let many = (long / 0.1).ceil().max(1.0) as usize;
            walk.extend((0..many).map(|k| pair[0].lerp(pair[1], k as f64 / many as f64)));
        }
        walk.extend(turns.last());
        walk
    }

    /// Good places to stand and look: a name, the eye, and what it looks at.
    pub fn stands(&self) -> Vec<(String, DVec3, DVec3)> {
        let mut out = Vec::new();
        for l in 0..self.levels.len() {
            let mut rooms: BTreeMap<usize, Vec<Place>> = BTreeMap::new();
            for (&p, &u) in &self.levels[l].cells {
                if let Use::Floor(k) = u {
                    rooms.entry(k).or_default().push(p);
                }
            }
            let stood = |p: Place| {
                !self.fits.iter().any(|f| {
                    f.level == l
                        && f.fills()
                        && (f.at[0] / CELL).round() as i32 == p.0
                        && (f.at[1] / CELL).round() as i32 == p.1
                })
            };
            for (k, hall) in rooms {
                // Before what is great in the room, as far off as one can
                // see it from; without that, down its longest line.
                let great = self.fits.iter().find_map(|f| {
                    let p = (
                        (f.at[0] / CELL).round() as i32,
                        (f.at[1] / CELL).round() as i32,
                    );
                    let is = f.level == l && hall.contains(&p) && f.fills();
                    is.then_some((p, (f.fit == Fit::Dais).then_some(f.way)))
                });
                let sight = |b: Place, way: usize| {
                    let mut a = b;
                    while matches!(self.side(l, a, way), Side::Open | Side::Rail)
                        && matches!(self.is(l, on(a, way, 1)), Some(Use::Floor(_) | Use::Void))
                    {
                        a = on(a, way, 1);
                    }
                    while a != b && !(self.floor(l, a) && stood(a)) {
                        a = on(a, way, -1);
                    }
                    a
                };
                let far = |a: Place, b: Place| {
                    // As far off as can be, but not with a figure or a
                    // pillar before one's face.
                    let eye = self.middle(l, a);
                    let near = self.fits.iter().any(|f| {
                        f.level == l
                            && !matches!(f.fit, Fit::Rubble | Fit::Sconce)
                            && (f.at[0] - eye.x).hypot(f.at[1] - eye.z) < 1.9
                    });
                    let steps = (a.0 - b.0).abs() + (a.1 - b.1).abs();
                    let steps = steps.min(4);
                    if near && steps > 1 { 1 } else { 2 * steps }
                };
                let from: Vec<(Place, usize)> = match great {
                    Some((p, Some(way))) => vec![(p, way)],
                    Some((p, None)) => (0..4).map(|way| (p, way)).collect(),
                    None => hall
                        .iter()
                        .flat_map(|&p| (0..4).map(move |w| (p, w)))
                        .collect(),
                };
                let best = from
                    .into_iter()
                    .map(|(b, way)| (sight(b, way), b))
                    .max_by_key(|&(a, b)| far(a, b));
                if let Some((a, b)) = best {
                    let (a, b) = (self.middle(l, a), self.middle(l, b));
                    let up = DVec3::Y * 1.75;
                    let back = (a - b).normalize_or_zero() * 1.2;
                    let aside = DVec3::Y.cross(back) * 0.35;
                    let role = ROLES[self.levels[l].roles.get(k).copied().unwrap_or(0)].name;
                    let name = match l.checked_sub(self.ground) {
                        Some(l) => format!("floor {} room {}: {role}", l + 1, k + 1),
                        None => format!("below, room {}: {role}", k + 1),
                    };
                    out.push((name, a + up + back + aside, b + up * 1.1));
                }
            }
            if let Some(f) = self.flights.get(l) {
                let foot = self.middle(l, f.feet()[0]) + DVec3::Y * 1.75;
                let look = foot + toward(f.way) * 6.0 + DVec3::Y * 1.6;
                let name = match l.checked_sub(self.ground) {
                    Some(l) => format!("stair {}", l + 1),
                    None => "stair from below".to_string(),
                };
                out.push((name, foot - toward(f.way) * 1.2, look));
            }
        }
        out
    }
}

/// What breaks up a wall: a kerb at its foot, two reaching slabs at some
/// height with a line of writing between, and slabs under the ceiling. A
/// way through leaves so much of its middle free.
fn dressed(f: &Frame, half: f64, top: f64, free: Option<f64>, shape: &mut Shape) {
    let runs = match free {
        Some(x) => vec![[-half, -x], [x, half]],
        None => vec![[-half, half]],
    };
    let mut band = |low: f64, high: f64, out: f64, stuff: Stuff, whole: bool| {
        for run in if whole {
            vec![[-half, half]]
        } else {
            runs.clone()
        } {
            f.block([run[0], low, 0.0], [run[1], high, out], stuff, shape);
        }
    };
    band(0.0, FOOT, 0.13, Stuff::Chain, false);
    band(FOOT, FOOT + 0.1, 0.18, Stuff::Skin, false);
    let line = line(top);
    for (low, high, out, stuff) in GIRDLE {
        band(line + low, line + high, out, stuff, false);
    }
    band(top - 0.42, top - 0.24, 0.12, Stuff::Skin, true);
    band(top - 0.20, top, 0.24, Stuff::Skin, true);
    if top > 6.5 {
        band(line + 2.4, line + 2.55, 0.16, Stuff::Skin, true);
        band(line + 2.55, line + 3.1, 0.05, Stuff::Script, true);
        band(line + 3.1, line + 3.25, 0.16, Stuff::Skin, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monoliths() -> impl Iterator<Item = ([usize; 4], f64, Building)> {
        (0..64).map(|k| {
            let picks = [k % 4, k / 16 % 4, (k / 4 + k) % 4, k % 3];
            let wide = 28.0 + 8.0 * (k / 4 % 4) as f64;
            (picks, wide, Building::monolith(picks.map(Some), wide))
        })
    }

    #[test]
    fn every_floor_and_every_room_of_a_monolith_can_be_walked_to() {
        let (mut some, mut floors) = (0, 0);
        for (picks, wide, b) in monoliths() {
            let Some(w) = Within::of(&b, 7) else { continue };
            assert_eq!(Some(&w), Within::of(&b, 7).as_ref());
            some += 1;
            floors += w.levels.len();
            for l in 0..w.levels.len() {
                let start = w.kept(l).into_iter().next().unwrap();
                let mut seen = BTreeSet::from([start]);
                let mut next = vec![start];
                while let Some(p) = next.pop() {
                    for way in 0..4 {
                        let q = on(p, way, 1);
                        let opens = matches!(w.side(l, p, way), Side::Open | Side::Way);
                        if opens && w.floor(l, q) && seen.insert(q) {
                            next.push(q);
                        }
                        // Two cells agree on what lies between them.
                        if let (Some(a), Some(b)) = (w.is(l, p), w.is(l, q)) {
                            let back = w.side(l, q, (way + 2) % 4);
                            let here = w.side(l, p, way);
                            let rail = matches!((a, b), (Use::Floor(_), Use::Void));
                            assert!(rail || here == back, "{picks:?} {l} {p:?} {way}");
                        }
                    }
                }
                let all = w.levels[l].cells.keys().filter(|&&p| w.floor(l, p)).count();
                assert_eq!(seen.len(), all, "{picks:?} {wide} floor {l}");
            }
        }
        println!("{some} of 64 have an inside, {floors} floors");
        assert!(some >= 60, "only {some} have an inside");
        assert!(floors >= 2 * some, "{floors} floors in {some}");
    }

    #[test]
    fn a_plan_turned_or_mirrored_has_the_same_rooms_laid_another_way() {
        let floor: BTreeSet<Place> = (-2..=2)
            .flat_map(|x| (-2..=2).map(move |z| (x, z)))
            .collect();
        for plan in Plan::ALL {
            let mut sizes = BTreeSet::new();
            let mut ways = Vec::new();
            for turned in 0..4 {
                for mirrored in [false, true] {
                    let rooms = Laid {
                        plan,
                        turned,
                        mirrored,
                    }
                    .rooms(&floor);
                    assert_eq!(rooms.len(), 25);
                    let count = rooms.values().max().unwrap() + 1;
                    let size: Vec<usize> = (0..count)
                        .map(|k| rooms.values().filter(|&&r| r == k).count())
                        .collect();
                    assert!(size.iter().all(|&n| n >= 2), "{plan:?} {size:?}");
                    sizes.insert(size);
                    // The walls it draws, whatever its rooms are called.
                    let walls: BTreeSet<(Place, usize)> = floor
                        .iter()
                        .flat_map(|&p| (0..2).map(move |w| (p, w)))
                        .filter(|&(p, w)| rooms.get(&on(p, w, 1)).is_some_and(|r| *r != rooms[&p]))
                        .collect();
                    if !ways.contains(&walls) {
                        ways.push(walls);
                    }
                }
            }
            assert_eq!(sizes.len(), 1, "{plan:?} {sizes:?}");
            let least = match plan {
                Plan::One | Plan::Heart | Plan::Crossing => 1,
                Plan::Nave | Plan::Zed => 2,
                _ => 4,
            };
            assert!(
                ways.len() >= least,
                "{plan:?} lies only {} ways",
                ways.len()
            );
        }
    }

    #[test]
    fn one_room_in_seven_that_can_have_a_way_down_has_one_and_no_two_labyrinths_are_alike() {
        let (mut can, mut has) = (0, 0);
        let mut plans = Vec::new();
        let (mut met, mut raised, mut shapes) = (BTreeSet::new(), 0, BTreeSet::new());
        for (_, _, b) in monoliths().step_by(7) {
            for seed in 0..60 {
                let Some(w) = Within::of(&b, seed) else {
                    break;
                };
                for level in &w.levels {
                    met.extend(level.roles.iter().copied());
                    raised += usize::from(!level.raised.is_empty());
                    shapes.insert(level.laid.plan.name());
                }
                // The rooms that were asked, up to the first with a stair.
                let wishes = Wishes {
                    below: Some(false),
                    ..Wishes::default()
                };
                let bare = Within::wished(&b, seed, &wishes).unwrap();
                let level = &bare.levels[0];
                let rise = level.floor - level.floor.min(0.0) + 5.2;
                let into = (w.ground == 1).then(|| w.role(1, w.flights[0].heads()[0]).unwrap());
                for (k, &role) in level.roles.iter().enumerate() {
                    let ways = stairs_down(level, &bare.flights, bare.entry, rise, k);
                    can += usize::from(ROLES[role].deep && !ways.is_empty());
                    if into == Some(role) {
                        break;
                    }
                }
                if w.ground == 1 {
                    has += 1;
                    let below = &w.levels[0];
                    assert!(below.cells.len() > 80, "{} cells", below.cells.len());
                    assert!(below.roles.len() >= 4, "{} rooms", below.roles.len());
                    let open: Vec<Place> = below.cells.keys().copied().collect();
                    assert!(!plans.contains(&open));
                    plans.push(open);
                    // One can go all the way down and up again.
                    let f = &w.flights[0];
                    assert!(f.heads().iter().all(|p| w.floor(1, *p)));
                    assert!(w.kept(1).contains(&f.heads()[0]));
                }
            }
        }
        let share = f64::from(has) / can as f64;
        println!(
            "below: {has} of {can} rooms, {} kinds of room, {raised} floors with a stage, {} plans",
            met.len(),
            shapes.len()
        );
        assert!((0.11..0.19).contains(&share), "{share}");
        assert!(met.len() >= 45, "only {} kinds of room", met.len());
        assert!(raised > 0);
        assert!(shapes.len() >= 15, "{shapes:?}");
    }

    #[test]
    fn a_walker_goes_from_the_door_up_every_stair_on_solid_floor_with_room_overhead() {
        let mut kinds = [0, 0, 0];
        for (picks, wide, b) in monoliths() {
            let Some(w) = Within::of(&b, 3) else { continue };
            for f in &w.flights {
                kinds[match f.kind {
                    Kinds::Straight { wide: 1, .. } => 0,
                    Kinds::Straight { .. } => 1,
                    Kinds::Winding { .. } => 2,
                }] += 1;
            }
            // Every fourth is walked; the walk is slow to check.
            if (picks[0] + picks[1]) % 2 == 1 {
                continue;
            }
            let (shell, mut shape, _) = w.joined_to(&b);
            shape.faces.extend(shell.faces);
            let walk = w.walk();
            let top = w.levels.last().unwrap().floor;
            assert!((walk.last().unwrap().y - top).abs() < 1.0e-6, "{picks:?}");
            let mut last = walk[0].y;
            for (k, &p) in walk.iter().enumerate().step_by(3) {
                let what = format!("{picks:?} {wide} step {k} at {p:?}\n{:?}", w.flights);
                let floor = shape.floor(p.x, p.z, last + 0.9).expect(&what);
                assert!((floor - last).abs() < 0.75, "{what}: {last} to {floor}");
                assert!((floor - p.y).abs() < 0.4, "{what}: stands at {floor}");
                let eye = DVec3::new(p.x, floor + 0.3, p.z);
                let over = shape
                    .meets(eye, DVec3::Y, 100.0)
                    .map_or(100.0, |m| m.far + 0.3);
                assert!(over > 2.1, "{what}: {over} overhead");
                last = floor;
            }
        }
        assert!(kinds.iter().all(|&k| k > 0), "{kinds:?}");
    }
}
