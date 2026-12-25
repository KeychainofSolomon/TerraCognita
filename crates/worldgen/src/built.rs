//! Buildings from parts.
//!
//! A building is a handful of bodies, each a box or a cylinder of its own
//! width and height. Parts are fitted to a body: a top, and openings laid
//! on its wall that cut it. What a part is made of is chosen apart from its
//! shape, so that a stone wall may carry thatch, tile or a flat stone roof.
//! See `docs/research/buildings-from-parts.md`.
//!
//! From a building come its faces, for whoever draws it, and its holes: the
//! places where an opening lets a walker pass.
//!
//! Lengths are metres. A body's own frame: x to its right, y up, z towards
//! whoever stands before its front.

use glam::DVec3;
use std::f64::consts::{FRAC_PI_2, TAU};

/// What a part is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Stone,
    Plaster,
    Timber,
    Lattice,
    Thatch,
    Tile,
    Slate,
}

impl Stuff {
    pub const ALL: [Stuff; 7] = [
        Stuff::Stone,
        Stuff::Plaster,
        Stuff::Timber,
        Stuff::Lattice,
        Stuff::Thatch,
        Stuff::Tile,
        Stuff::Slate,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Stuff::Stone => "stone",
            Stuff::Plaster => "plaster over mud brick",
            Stuff::Timber => "timber",
            Stuff::Lattice => "lattice",
            Stuff::Thatch => "thatch",
            Stuff::Tile => "tile",
            Stuff::Slate => "slate",
        }
    }

    /// Whether a wall can be made of it.
    pub fn walls(self) -> bool {
        !matches!(self, Stuff::Thatch | Stuff::Tile | Stuff::Slate)
    }

    /// Degrees: the least steepness at which a roof of it sheds water; none
    /// if no roof is made of it. Stand-ins from general knowledge, to be
    /// researched: thatch is laid at 45 degrees and more, slate from about
    /// 25, tile from about 22, shingles of timber from about 30. Stone
    /// slabs and a plastered mud roof lie flat, the second only where
    /// little rain falls.
    pub fn sheds_from(self) -> Option<f64> {
        match self {
            Stuff::Stone | Stuff::Plaster => Some(0.0),
            Stuff::Timber => Some(30.0),
            Stuff::Thatch => Some(45.0),
            Stuff::Tile => Some(22.0),
            Stuff::Slate => Some(25.0),
            Stuff::Lattice => None,
        }
    }

    /// Metres that a roof of it reaches out beyond the wall, and how thick
    /// its edge is.
    fn eaves(self) -> (f64, f64) {
        match self {
            Stuff::Thatch => (0.55, 0.30),
            Stuff::Stone | Stuff::Plaster => (0.15, 0.12),
            _ => (0.35, 0.06),
        }
    }
}

/// The form of a body, seen from above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solid {
    Box { wide: f64, deep: f64 },
    Round { wide: f64 },
}

/// What closes a body above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Top {
    /// Level, with a low wall round it so many metres high; with teeth, the
    /// low wall is cut into them.
    Flat {
        wall: f64,
        teeth: bool,
    },
    /// To one point: a cone on a round body, a pyramid on a box. Degrees.
    Point {
        pitch: f64,
    },
    /// To a ridge along the longer side, with a gable at either end. On a
    /// round body it is a point.
    Ridge {
        pitch: f64,
    },
    Dome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Door,
    Window,
    /// A door with a round head.
    Arch,
}

/// An opening laid on a body's wall. It cuts the wall where it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    pub kind: Kind,
    /// Which side of the body: 0 its front, 1 its right, 2 its back, 3 its
    /// left. On a round body, the quarter of its round facing that way.
    pub side: usize,
    /// Where across that side its middle lies, from 0 to 1.
    pub along: f64,
    pub wide: f64,
    pub high: f64,
    /// Metres from the body's foot to its lower edge.
    pub sill: f64,
}

/// What a body stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stands {
    Ground,
    /// On another body of the same building, by its place in the list.
    On(usize),
    /// On posts so many metres high.
    Stilts(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    pub solid: Solid,
    pub high: f64,
    /// Where its middle stands, to the right and towards the front.
    pub place: [f64; 2],
    /// Degrees it is turned about, seen from above.
    pub turn: f64,
    pub stands: Stands,
    /// How much narrower it is at its top than at its foot, as a share.
    pub lean: f64,
    /// A ring stepping out under its top.
    pub ring: bool,
    pub wall: Stuff,
    pub top: Top,
    pub roof: Stuff,
    /// What the frames of its openings are made of.
    pub frame: Stuff,
    pub openings: Vec<Opening>,
}

impl Body {
    pub fn new(solid: Solid, high: f64) -> Self {
        Self {
            solid,
            high,
            place: [0.0, 0.0],
            turn: 0.0,
            stands: Stands::Ground,
            lean: 0.0,
            ring: false,
            wall: Stuff::Stone,
            top: Top::Flat {
                wall: 0.0,
                teeth: false,
            },
            roof: Stuff::Stone,
            frame: Stuff::Timber,
            openings: Vec::new(),
        }
    }

    /// Metres across each of its four sides at its foot.
    fn across(&self, side: usize) -> f64 {
        match self.solid {
            Solid::Box { wide, deep } => {
                if side.is_multiple_of(2) {
                    wide
                } else {
                    deep
                }
            }
            Solid::Round { wide } => FRAC_PI_2 * wide / 2.0,
        }
    }

    /// The shorter of its two widths.
    fn narrow(&self) -> f64 {
        match self.solid {
            Solid::Box { wide, deep } => wide.min(deep),
            Solid::Round { wide } => wide,
        }
    }

    /// A stand-in until walls are sized by their height and the world's
    /// pull: a twelfth of the height, and no less than 0.3 m.
    pub fn thick(&self) -> f64 {
        (self.high / 12.0).max(0.3).min(0.3 * self.narrow())
    }

    /// A place on its wall, in its own frame: `u` runs round it from 0 to
    /// 4, a whole number at each corner of a box; `h` is the height over
    /// its foot; `out` moves it so many metres outward. With it, the way
    /// that leads level outward there.
    fn wall(&self, u: f64, h: f64, out: f64) -> (DVec3, DVec3) {
        let narrows = 1.0 - self.lean * (h / self.high).clamp(0.0, 1.0);
        match self.solid {
            Solid::Box { wide, deep } => {
                let (w, d) = (0.5 * wide * narrows, 0.5 * deep * narrows);
                let corners = [
                    DVec3::new(-w, 0.0, d),
                    DVec3::new(w, 0.0, d),
                    DVec3::new(w, 0.0, -d),
                    DVec3::new(-w, 0.0, -d),
                ];
                let normals = [DVec3::Z, DVec3::X, -DVec3::Z, -DVec3::X];
                let side = (u.floor() as usize).min(3);
                let t = u - side as f64;
                let p = corners[side].lerp(corners[(side + 1) % 4], t);
                // At a corner the step outward goes out on both sides.
                let n = normals[side];
                let also = if t <= 0.0 {
                    normals[(side + 3) % 4]
                } else if t >= 1.0 {
                    normals[(side + 1) % 4]
                } else {
                    DVec3::ZERO
                };
                (p + (n + also) * out + DVec3::Y * h, n)
            }
            Solid::Round { wide } => {
                let turn = (u - 0.5) / 4.0 * TAU;
                let n = DVec3::new(turn.sin(), 0.0, turn.cos());
                (n * (0.5 * wide * narrows + out) + DVec3::Y * h, n)
            }
        }
    }

    /// The opening that lies over a place round its wall, with how far
    /// that place is from the opening's middle, in metres.
    fn opening_at(&self, u: f64) -> Option<(&Opening, f64)> {
        self.openings.iter().find_map(|o| {
            let (from, to) = self.span(o);
            (u > from && u < to).then(|| (o, (u - 0.5 * (from + to)) * self.across(o.side)))
        })
    }

    /// From where to where round its wall an opening reaches.
    fn span(&self, o: &Opening) -> (f64, f64) {
        let side = o.side.min(3);
        let half = (0.5 * o.wide / self.across(side)).min(0.45);
        let middle = side as f64 + o.along.clamp(half + 0.04, 0.96 - half);
        (middle - half, middle + half)
    }

    /// How high over the foot an opening's upper edge is, so far from its
    /// middle.
    fn head(o: &Opening, off: f64) -> f64 {
        match o.kind {
            Kind::Arch => {
                let r = 0.5 * o.wide;
                o.sill + o.high - r + (r * r - off * off).max(0.0).sqrt()
            }
            _ => o.sill + o.high,
        }
    }
}

/// One flat piece of a building's surface.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub corners: [DVec3; 3],
    /// Outward.
    pub normal: DVec3,
    pub stuff: Stuff,
    /// From 0 to 1: how far inside an opening it lies, where no light comes.
    pub dark: f32,
}

/// Where an opening lets a walker pass.
#[derive(Clone, Copy, Debug)]
pub struct Hole {
    /// The middle of its threshold.
    pub foot: DVec3,
    /// Level, out of the building.
    pub out: DVec3,
    pub wide: f64,
    pub high: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub faces: Vec<Face>,
    pub holes: Vec<Hole>,
}

impl Shape {
    /// The lowest and the highest corner of all.
    pub fn bounds(&self) -> (DVec3, DVec3) {
        let all = self.faces.iter().flat_map(|f| f.corners);
        all.fold(
            (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)),
            |(low, high), p| (low.min(p), high.max(p)),
        )
    }

    fn three(&mut self, corners: [DVec3; 3], out: DVec3, stuff: Stuff, dark: f32) {
        let n = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
        if n.length_squared() < 1.0e-12 {
            return;
        }
        let n = n.normalize();
        let (corners, normal) = if n.dot(out) < 0.0 {
            ([corners[0], corners[2], corners[1]], -n)
        } else {
            (corners, n)
        };
        self.faces.push(Face {
            corners,
            normal,
            stuff,
            dark,
        });
    }

    fn four(&mut self, c: [DVec3; 4], out: DVec3, stuff: Stuff, dark: f32) {
        self.three([c[0], c[1], c[2]], out, stuff, dark);
        self.three([c[0], c[2], c[3]], out, stuff, dark);
    }

    /// A block between two heights over a level outline.
    fn block(&mut self, outline: &[DVec3], low: f64, high: f64, stuff: Stuff) {
        let middle = outline.iter().sum::<DVec3>() / outline.len() as f64;
        let at = |p: DVec3, y: f64| DVec3::new(p.x, y, p.z);
        for (i, &a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            let out = 0.5 * (a + b) - middle;
            self.four(
                [at(a, low), at(b, low), at(b, high), at(a, high)],
                DVec3::new(out.x, 0.0, out.z),
                stuff,
                0.0,
            );
            self.three(
                [at(a, high), at(b, high), at(middle, high)],
                DVec3::Y,
                stuff,
                0.0,
            );
            self.three(
                [at(a, low), at(b, low), at(middle, low)],
                -DVec3::Y,
                stuff,
                0.0,
            );
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Building {
    pub bodies: Vec<Body>,
}

/// Parts round a quarter of a round body, and across an arch's head.
const ROUND: usize = 8;
/// Metres that a ring under a top steps out, and how high it is.
const RING: (f64, f64) = (0.28, 0.7);
/// Metres that an opening's recess goes in behind the wall, for an outside
/// without an inside.
const RECESS: f64 = 0.9;

impl Building {
    /// Metres over the ground at which a body's foot stands.
    pub fn foot(&self, which: usize) -> f64 {
        let mut at = 0.0;
        let mut body = which;
        // No more steps than there are bodies, whatever stands on whatever.
        for _ in 0..self.bodies.len() {
            match self.bodies[body].stands {
                Stands::Ground => break,
                Stands::Stilts(high) => {
                    at += high;
                    break;
                }
                Stands::On(under) if under < self.bodies.len() && under != body => {
                    at += self.bodies[under].high;
                    body = under;
                }
                Stands::On(_) => break,
            }
        }
        at
    }

    /// What of it could not stand or would not keep the rain out.
    pub fn faults(&self) -> Vec<String> {
        let mut faults = Vec::new();
        for (i, b) in self.bodies.iter().enumerate() {
            let name = format!("Body {}", i + 1);
            if !b.wall.walls() {
                faults.push(format!("{name}: no wall is made of {}.", b.wall.name()));
            }
            let pitch = match b.top {
                Top::Flat { .. } => 0.0,
                Top::Point { pitch } | Top::Ridge { pitch } => pitch,
                // A dome is as steep as can be at its foot.
                Top::Dome => 90.0,
            };
            match b.roof.sheds_from() {
                None => faults.push(format!("{name}: no roof is made of {}.", b.roof.name())),
                Some(least) if pitch < least => faults.push(format!(
                    "{name}: a roof of {} sheds water from {least:.0} degrees; this one has {pitch:.0}.",
                    b.roof.name()
                )),
                Some(_) => {}
            }
            if matches!(b.top, Top::Dome) && matches!(b.roof, Stuff::Thatch | Stuff::Timber) {
                faults.push(format!("{name}: a dome is not built of {}.", b.roof.name()));
            }
            for o in &b.openings {
                if o.wide > 0.9 * b.across(o.side.min(3)) {
                    faults.push(format!("{name}: an opening is wider than its wall."));
                }
                if o.sill + o.high > b.high - 0.2 {
                    faults.push(format!("{name}: an opening reaches above its wall."));
                }
            }
            if let Stands::On(under) = b.stands
                && (under >= self.bodies.len() || under == i)
            {
                faults.push(format!("{name}: stands on a body that is not there."));
            }
        }
        faults
    }

    /// Its faces and its holes.
    pub fn shape(&self) -> Shape {
        let mut shape = Shape::default();
        for (i, body) in self.bodies.iter().enumerate() {
            let mut own = Shape::default();
            walls(body, &mut own);
            top(body, &mut own);
            if let Stands::Stilts(high) = body.stands {
                stilts(body, high, &mut own);
            }
            // From its own frame to the building's.
            let (s, c) = body.turn.to_radians().sin_cos();
            let foot = self.foot(i);
            let turned = |v: DVec3| DVec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
            let placed = |p: DVec3| turned(p) + DVec3::new(body.place[0], foot, body.place[1]);
            shape.faces.extend(own.faces.iter().map(|f| Face {
                corners: f.corners.map(placed),
                normal: turned(f.normal),
                ..*f
            }));
            shape.holes.extend(own.holes.iter().map(|h| Hole {
                foot: placed(h.foot),
                out: turned(h.out),
                ..*h
            }));
        }
        shape
    }

    /// Buildings to start from.
    pub fn ready() -> Vec<(&'static str, Building)> {
        let door = |side, wide, high| Opening {
            kind: Kind::Door,
            side,
            along: 0.5,
            wide,
            high,
            sill: 0.0,
        };
        let window = |side, along, sill| Opening {
            kind: Kind::Window,
            side,
            along,
            wide: 0.7,
            high: 1.0,
            sill,
        };
        let tower = Body {
            ring: true,
            top: Top::Point { pitch: 62.0 },
            roof: Stuff::Slate,
            openings: vec![
                Opening {
                    kind: Kind::Arch,
                    ..door(0, 1.2, 2.3)
                },
                window(0, 0.5, 6.0),
                window(1, 0.5, 9.0),
                window(3, 0.5, 4.0),
            ],
            ..Body::new(Solid::Round { wide: 5.0 }, 14.0)
        };
        let hut = Body {
            wall: Stuff::Lattice,
            top: Top::Point { pitch: 48.0 },
            roof: Stuff::Thatch,
            stands: Stands::Stilts(2.4),
            openings: vec![door(0, 0.9, 1.9)],
            ..Body::new(Solid::Round { wide: 4.2 }, 2.4)
        };
        let house = Body {
            top: Top::Ridge { pitch: 40.0 },
            roof: Stuff::Tile,
            openings: vec![
                Opening {
                    along: 0.3,
                    ..door(0, 1.0, 2.0)
                },
                window(0, 0.72, 1.0),
                window(1, 0.5, 1.0),
                window(2, 0.3, 1.0),
                window(2, 0.7, 1.0),
            ],
            ..Body::new(
                Solid::Box {
                    wide: 7.0,
                    deep: 4.6,
                },
                2.9,
            )
        };
        let block = Body {
            wall: Stuff::Plaster,
            lean: 0.08,
            top: Top::Flat {
                wall: 0.5,
                teeth: false,
            },
            roof: Stuff::Plaster,
            openings: vec![door(0, 1.0, 2.0), window(1, 0.5, 1.6)],
            ..Body::new(
                Solid::Box {
                    wide: 6.0,
                    deep: 6.0,
                },
                3.6,
            )
        };
        let dome = Body {
            wall: Stuff::Plaster,
            top: Top::Dome,
            roof: Stuff::Plaster,
            stands: Stands::On(0),
            ..Body::new(Solid::Round { wide: 3.6 }, 0.6)
        };
        let keep = Body {
            top: Top::Flat {
                wall: 1.1,
                teeth: true,
            },
            openings: vec![
                Opening {
                    kind: Kind::Arch,
                    ..door(0, 1.6, 2.8)
                },
                window(0, 0.25, 5.0),
                window(0, 0.75, 5.0),
            ],
            ..Body::new(
                Solid::Box {
                    wide: 8.0,
                    deep: 7.0,
                },
                8.0,
            )
        };
        let turret = Body {
            place: [4.0, 3.5],
            ring: true,
            top: Top::Point { pitch: 65.0 },
            roof: Stuff::Slate,
            openings: vec![window(1, 0.5, 9.5)],
            ..Body::new(Solid::Round { wide: 3.0 }, 12.0)
        };
        let barn = Body {
            wall: Stuff::Timber,
            top: Top::Ridge { pitch: 50.0 },
            roof: Stuff::Thatch,
            openings: vec![door(0, 1.8, 2.2), window(1, 0.5, 1.2)],
            ..Body::new(
                Solid::Box {
                    wide: 6.0,
                    deep: 8.0,
                },
                2.6,
            )
        };
        vec![
            (
                "Round tower, slate point",
                Building {
                    bodies: vec![tower],
                },
            ),
            (
                "Lattice hut on stilts, thatch",
                Building { bodies: vec![hut] },
            ),
            (
                "Stone house, tiled ridge",
                Building {
                    bodies: vec![house],
                },
            ),
            (
                "Plastered block with a dome",
                Building {
                    bodies: vec![block, dome],
                },
            ),
            (
                "Keep with a corner turret",
                Building {
                    bodies: vec![keep, turret],
                },
            ),
            ("Timber barn, thatch", Building { bodies: vec![barn] }),
        ]
    }
}

/// The places round a body's wall at which it is divided: its corners, the
/// edges of its openings, and for what is round, steps between.
fn divided(body: &Body) -> Vec<f64> {
    let mut at = Vec::new();
    let round = matches!(body.solid, Solid::Round { .. });
    for side in 0..4 {
        let steps = if round { ROUND } else { 1 };
        at.extend((0..steps).map(|k| side as f64 + k as f64 / steps as f64));
    }
    at.push(4.0);
    for o in &body.openings {
        let (from, to) = body.span(o);
        let steps = if o.kind == Kind::Arch { ROUND } else { 1 };
        at.extend((0..=steps).map(|k| from + (to - from) * k as f64 / steps as f64));
    }
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| (*a - *b).abs() < 1.0e-6);
    at
}

fn walls(body: &Body, shape: &mut Shape) {
    let at = divided(body);
    let thick = body.thick();
    let deep = thick + RECESS;
    for pair in at.windows(2) {
        let (u0, u1) = (pair[0], pair[1]);
        let middle = 0.5 * (u0 + u1);
        let out = body.wall(middle, 0.0, 0.0).1;
        let piece = |from: [f64; 2], to: [f64; 2], shape: &mut Shape| {
            if to[0] - from[0] < 1.0e-6 && to[1] - from[1] < 1.0e-6 {
                return;
            }
            shape.four(
                [
                    body.wall(u0, from[0], 0.0).0,
                    body.wall(u1, from[1], 0.0).0,
                    body.wall(u1, to[1], 0.0).0,
                    body.wall(u0, to[0], 0.0).0,
                ],
                out,
                body.wall,
                0.0,
            );
        };
        let Some((o, _)) = body.opening_at(middle) else {
            piece([0.0; 2], [body.high; 2], shape);
            continue;
        };
        let (from, to) = body.span(o);
        let off = |u: f64| (u - 0.5 * (from + to)) * body.across(o.side.min(3));
        let head = [Body::head(o, off(u0)), Body::head(o, off(u1))];
        piece([0.0; 2], [o.sill; 2], shape);
        piece(head, [body.high; 2], shape);
        // What is seen inside the opening: the wall's thickness above and
        // below, and a dark back a pace behind it.
        let inward = |u: f64, h: f64| body.wall(u, h, 0.0).0 - body.wall(u, h, 0.0).1 * deep;
        shape.four(
            [
                body.wall(u0, head[0], 0.0).0,
                body.wall(u1, head[1], 0.0).0,
                inward(u1, head[1]),
                inward(u0, head[0]),
            ],
            -DVec3::Y,
            body.wall,
            0.6,
        );
        shape.four(
            [
                body.wall(u0, o.sill, 0.0).0,
                body.wall(u1, o.sill, 0.0).0,
                inward(u1, o.sill),
                inward(u0, o.sill),
            ],
            DVec3::Y,
            body.wall,
            0.5,
        );
        shape.four(
            [
                inward(u0, o.sill),
                inward(u1, o.sill),
                inward(u1, head[1]),
                inward(u0, head[0]),
            ],
            out,
            body.wall,
            1.0,
        );
    }
    for o in &body.openings {
        let (from, to) = body.span(o);
        let out = body.wall(0.5 * (from + to), 0.0, 0.0).1;
        // Its two sides, through the wall.
        for (u, facing) in [(from, 1.0), (to, -1.0)] {
            let along = (body.wall(to, 0.0, 0.0).0 - body.wall(from, 0.0, 0.0).0).normalize();
            let top = Body::head(o, 0.5 * o.wide * -facing);
            let near = |h: f64| body.wall(u, h, 0.0).0;
            let far = |h: f64| body.wall(u, h, 0.0).0 - out * deep;
            shape.four(
                [near(o.sill), far(o.sill), far(top), near(top)],
                along * facing,
                body.wall,
                0.6,
            );
        }
        // Its frame, standing a little proud of the wall.
        let frame = (0.12 / body.across(o.side.min(3)), 0.14, 0.05);
        let strip = |u: [f64; 2], h: [f64; 2], shape: &mut Shape| {
            shape.four(
                [
                    body.wall(u[0], h[0], frame.2).0,
                    body.wall(u[1], h[0], frame.2).0,
                    body.wall(u[1], h[1], frame.2).0,
                    body.wall(u[0], h[1], frame.2).0,
                ],
                out,
                body.frame,
                0.0,
            );
        };
        let straight = match o.kind {
            Kind::Arch => o.sill + o.high - 0.5 * o.wide,
            _ => o.sill + o.high,
        };
        strip([from - frame.0, from], [o.sill, straight], shape);
        strip([to, to + frame.0], [o.sill, straight], shape);
        match o.kind {
            Kind::Arch => {
                // Stones round its head.
                let middle = 0.5 * (from + to);
                let per = body.across(o.side.min(3));
                let ring = |k: usize, r: f64| {
                    let turn = std::f64::consts::PI * k as f64 / ROUND as f64;
                    (middle - turn.cos() * r / per, straight + turn.sin() * r)
                };
                for k in 0..ROUND {
                    let (r0, r1) = (0.5 * o.wide, 0.5 * o.wide + frame.1);
                    let c = [ring(k, r0), ring(k + 1, r0), ring(k + 1, r1), ring(k, r1)];
                    shape.four(
                        c.map(|(u, h)| body.wall(u, h, frame.2).0),
                        out,
                        body.frame,
                        0.0,
                    );
                }
            }
            _ => {
                strip(
                    [from - frame.0, to + frame.0],
                    [straight, straight + frame.1],
                    shape,
                );
                if o.kind == Kind::Window {
                    strip(
                        [from - frame.0, to + frame.0],
                        [o.sill - 0.08, o.sill],
                        shape,
                    );
                }
            }
        }
        if o.kind != Kind::Window {
            shape.holes.push(Hole {
                foot: body.wall(0.5 * (from + to), o.sill, 0.0).0,
                out,
                wide: o.wide,
                high: o.high,
            });
        }
    }
    if body.ring {
        let (step, tall) = RING;
        let low = body.high - tall;
        for pair in at.windows(2) {
            let (u0, u1) = (pair[0], pair[1]);
            let out = body.wall(0.5 * (u0 + u1), 0.0, 0.0).1;
            let p = |u: f64, h: f64, o: f64| body.wall(u, h, o).0;
            shape.four(
                [
                    p(u0, low, step),
                    p(u1, low, step),
                    p(u1, body.high, step),
                    p(u0, body.high, step),
                ],
                out,
                body.wall,
                0.0,
            );
            shape.four(
                [
                    p(u0, low, 0.0),
                    p(u1, low, 0.0),
                    p(u1, low, step),
                    p(u0, low, step),
                ],
                -DVec3::Y,
                body.wall,
                0.25,
            );
        }
    }
}

/// The outline of a body's top, so many metres further out than its wall.
fn outline(body: &Body, out: f64) -> Vec<DVec3> {
    let step = if body.ring { RING.0 } else { 0.0 };
    let per = match body.solid {
        Solid::Box { .. } => 1,
        Solid::Round { .. } => ROUND,
    };
    (0..4 * per)
        .map(|k| body.wall(k as f64 / per as f64, body.high, step + out).0)
        .collect()
}

fn top(body: &Body, shape: &mut Shape) {
    let (reach, edge) = body.roof.eaves();
    let rim = outline(body, 0.0);
    let middle = DVec3::Y * body.high;
    let level = |p: DVec3| DVec3::new(p.x, 0.0, p.z);
    let narrow = rim
        .iter()
        .map(|p| level(*p).length())
        .fold(f64::MAX, f64::min);
    let closed = |shape: &mut Shape, rim: &[DVec3], stuff: Stuff| {
        for (i, &a) in rim.iter().enumerate() {
            shape.three([a, rim[(i + 1) % rim.len()], middle], DVec3::Y, stuff, 0.0);
        }
    };
    // A roof that slopes: its eaves, the thickness of its edge, and what is
    // seen of it from below.
    let eaves = |shape: &mut Shape, pitch: f64| -> Vec<DVec3> {
        let drop = reach * pitch.to_radians().tan().min(3.0);
        let out: Vec<DVec3> = outline(body, reach)
            .into_iter()
            .map(|p| p - DVec3::Y * drop)
            .collect();
        for (i, &a) in out.iter().enumerate() {
            let b = out[(i + 1) % out.len()];
            let away = level(0.5 * (a + b));
            let down = DVec3::Y * edge;
            shape.four([a - down, b - down, b, a], away, body.roof, 0.0);
            shape.four(
                [rim[i], rim[(i + 1) % rim.len()], b - down, a - down],
                -DVec3::Y,
                body.roof,
                0.45,
            );
        }
        out
    };
    let round = matches!(body.solid, Solid::Round { .. });
    match body.top {
        Top::Flat { wall, teeth } => {
            closed(shape, &rim, body.roof);
            if wall <= 0.0 {
                return;
            }
            // The low wall round it, in pieces about a metre long; with
            // teeth, every other piece stands half as high.
            let inner = 0.3;
            let n = rim.len();
            for i in 0..n {
                let (a, b) = (rim[i], rim[(i + 1) % n]);
                let pieces = if round {
                    1
                } else {
                    (((b - a).length() / 1.0).round() as usize).max(1) | 1
                };
                for k in 0..pieces {
                    let (p, q) = (
                        a.lerp(b, k as f64 / pieces as f64),
                        a.lerp(b, (k + 1) as f64 / pieces as f64),
                    );
                    let low = teeth && (if round { i } else { k }) % 2 == 1;
                    let tall = if low { 0.5 * wall } else { wall };
                    let inward = |p: DVec3| p - level(p).normalize_or_zero() * inner;
                    shape.block(
                        &[p, q, inward(q), inward(p)],
                        body.high,
                        body.high + tall,
                        body.wall,
                    );
                }
            }
        }
        Top::Dome => {
            // On a box the dome stands on a level top, within it.
            let r = if round {
                narrow
            } else {
                closed(shape, &rim, body.roof);
                0.9 * narrow
            };
            let (rings, round_it) = (6, 4 * ROUND);
            let at = |ring: usize, k: usize| {
                let up = FRAC_PI_2 * ring as f64 / rings as f64;
                let about = TAU * k as f64 / round_it as f64;
                middle + DVec3::new(about.sin() * up.cos(), up.sin(), about.cos() * up.cos()) * r
            };
            for ring in 0..rings {
                for k in 0..round_it {
                    let c = [
                        at(ring, k),
                        at(ring, k + 1),
                        at(ring + 1, k + 1),
                        at(ring + 1, k),
                    ];
                    let away = 0.25 * c.iter().sum::<DVec3>() - middle;
                    shape.four(c, away, body.roof, 0.0);
                }
            }
        }
        Top::Ridge { pitch } if !round => {
            let Solid::Box { wide, deep } = body.solid else {
                return;
            };
            let out = eaves(shape, pitch);
            let rise = narrow * pitch.to_radians().tan();
            // The ridge runs along the longer side; the gables close the
            // shorter ones.
            let along_x = wide >= deep;
            let (first, half) = if along_x {
                (1, 0.5 * wide)
            } else {
                (0, 0.5 * deep)
            };
            let axis = if along_x { DVec3::X } else { DVec3::Z };
            let lean = 1.0 - body.lean;
            let ridge = |sign: f64, more: f64| {
                middle + axis * sign * (half * lean + more) + DVec3::Y * rise
            };
            for k in 0..4 {
                let (a, b) = (out[k], out[(k + 1) % 4]);
                let (wa, wb) = (rim[k], rim[(k + 1) % 4]);
                if k % 2 == first {
                    // A gable: the wall goes on up to the ridge.
                    let sign = level(0.5 * (wa + wb)).dot(axis).signum();
                    shape.three([wa, wb, ridge(sign, 0.0)], axis * sign, body.wall, 0.0);
                } else {
                    let sa = level(a).dot(axis).signum();
                    let sb = level(b).dot(axis).signum();
                    let away = level(0.5 * (a + b)) + DVec3::Y * narrow;
                    shape.four(
                        [a, b, ridge(sb, reach), ridge(sa, reach)],
                        away,
                        body.roof,
                        0.0,
                    );
                }
            }
        }
        Top::Point { pitch } | Top::Ridge { pitch } => {
            let out = eaves(shape, pitch);
            let far = out
                .iter()
                .map(|p| level(*p).length())
                .fold(f64::MAX, f64::min);
            let drop = reach * pitch.to_radians().tan().min(3.0);
            let peak = middle + DVec3::Y * (far * pitch.to_radians().tan() - drop);
            for (i, &a) in out.iter().enumerate() {
                let b = out[(i + 1) % out.len()];
                let away = level(0.5 * (a + b)) + DVec3::Y * far;
                shape.three([a, b, peak], away, body.roof, 0.0);
            }
        }
    }
}

/// Posts under a body, and the floor they carry.
fn stilts(body: &Body, high: f64, shape: &mut Shape) {
    let posts = match body.solid {
        Solid::Box { .. } => 4,
        Solid::Round { .. } => 6,
    };
    for k in 0..posts {
        let u = (k as f64 + 0.5) * 4.0 / posts as f64;
        let u = if posts == 4 { k as f64 } else { u };
        let p = body.wall(u, 0.0, -0.25).0;
        let post = [(-0.1, -0.1), (0.1, -0.1), (0.1, 0.1), (-0.1, 0.1)]
            .map(|(x, z)| p + DVec3::new(x, 0.0, z));
        shape.block(&post, -high, 0.0, Stuff::Timber);
    }
    let floor: Vec<DVec3> = {
        let per = if posts == 4 { 1 } else { ROUND };
        (0..4 * per)
            .map(|k| body.wall(k as f64 / per as f64, 0.0, 0.9).0)
            .collect()
    };
    shape.block(&floor, -0.18, 0.0, Stuff::Timber);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Metres along a line of sight to the first face it meets.
    fn met(shape: &Shape, from: DVec3, way: DVec3) -> Option<(f64, f32)> {
        let mut first: Option<(f64, f32)> = None;
        for f in &shape.faces {
            let (a, b, c) = (f.corners[0], f.corners[1], f.corners[2]);
            let (e1, e2) = (b - a, c - a);
            let p = way.cross(e2);
            let det = e1.dot(p);
            if det.abs() < 1.0e-12 {
                continue;
            }
            let s = from - a;
            let u = s.dot(p) / det;
            let q = s.cross(e1);
            let v = way.dot(q) / det;
            let t = e2.dot(q) / det;
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 1.0e-6 && first.is_none_or(|m| t < m.0) {
                first = Some((t, f.dark));
            }
        }
        first
    }

    #[test]
    fn every_ready_building_has_faces_and_no_faults() {
        for (name, b) in Building::ready() {
            let shape = b.shape();
            assert!(shape.faces.len() > 20, "{name}");
            assert!(b.faults().is_empty(), "{name}: {:?}", b.faults());
            for f in &shape.faces {
                assert!(f.corners.iter().all(|c| c.is_finite()), "{name}");
                assert!((f.normal.length() - 1.0).abs() < 1.0e-6, "{name}");
            }
            let (low, high) = shape.bounds();
            assert!(low.y > -1.0e-6 && high.y > 2.0, "{name}: {low} {high}");
        }
    }

    #[test]
    fn a_sight_line_through_a_door_meets_no_wall_and_one_beside_it_does() {
        for (name, b) in Building::ready() {
            let shape = b.shape();
            assert!(!shape.holes.is_empty(), "{name} has no way in");
            for hole in &shape.holes {
                let eye = hole.foot + hole.out * 5.0 + DVec3::Y * 0.5 * hole.high.min(1.6);
                // Through the opening: nothing until the dark back of it.
                let (far, dark) = met(&shape, eye, -hole.out).expect(name);
                assert!(far > 5.2 && dark > 0.9, "{name}: {far} {dark}");
                // Beside it: the wall, or the frame on it.
                let along = DVec3::Y.cross(hole.out);
                let beside = eye + along * (0.5 * hole.wide + 0.3);
                let (near, dark) = met(&shape, beside, -hole.out).expect(name);
                assert!(near < 5.2 && dark < 0.1, "{name}: {near} {dark}");
            }
        }
    }

    #[test]
    fn a_roof_laid_too_flat_for_its_stuff_is_told_as_a_fault() {
        let mut b = Building {
            bodies: vec![Body {
                top: Top::Point { pitch: 20.0 },
                roof: Stuff::Thatch,
                ..Body::new(Solid::Round { wide: 4.0 }, 3.0)
            }],
        };
        assert_eq!(b.faults().len(), 1, "{:?}", b.faults());
        b.bodies[0].top = Top::Point { pitch: 50.0 };
        assert!(b.faults().is_empty());
        // The same point in tile is steep enough at 25 degrees; walls of
        // thatch are none.
        b.bodies[0].top = Top::Point { pitch: 25.0 };
        b.bodies[0].roof = Stuff::Tile;
        assert!(b.faults().is_empty());
        b.bodies[0].wall = Stuff::Thatch;
        assert_eq!(b.faults().len(), 1);
    }

    #[test]
    fn a_wider_and_higher_body_is_wider_and_higher_and_what_stands_on_it_stands_higher() {
        let of = |solid: Solid, high: f64| {
            let b = Building {
                bodies: vec![Body::new(solid, high)],
            };
            let (low, top) = b.shape().bounds();
            top - low
        };
        let small = of(Solid::Round { wide: 3.0 }, 4.0);
        let large = of(Solid::Round { wide: 6.0 }, 9.0);
        assert!((small.x - 3.0).abs() < 0.05 && (large.x - 6.0).abs() < 0.05);
        assert!((small.y - 4.0).abs() < 1.0e-9 && (large.y - 9.0).abs() < 1.0e-9);
        let slab = of(
            Solid::Box {
                wide: 10.0,
                deep: 2.0,
            },
            3.0,
        );
        assert!((slab.x - 10.0).abs() < 1.0e-9 && (slab.z - 2.0).abs() < 1.0e-9);

        let mut two = Building {
            bodies: vec![
                Body::new(
                    Solid::Box {
                        wide: 5.0,
                        deep: 5.0,
                    },
                    6.0,
                ),
                Body {
                    stands: Stands::On(0),
                    ..Body::new(Solid::Round { wide: 2.0 }, 3.0)
                },
            ],
        };
        assert_eq!(two.foot(1), 6.0);
        assert!((two.shape().bounds().1.y - 9.0).abs() < 1.0e-9);
        // Standing on itself, it stands on nothing and is told so.
        two.bodies[1].stands = Stands::On(1);
        assert_eq!(two.foot(1), 0.0);
        assert_eq!(two.faults().len(), 1);
    }
}
