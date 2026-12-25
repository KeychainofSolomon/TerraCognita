//! Buildings from parts.
//!
//! A building is a handful of bodies, each a box, a cylinder or a body of
//! so many sides, of its own width and height. Parts are fitted to a body:
//! a profile for its wall, rings round it, a top with a profile of its own,
//! and openings laid on its wall that cut it. What a part is made of is
//! chosen apart from its shape, so that a stone wall may carry thatch, tile
//! or a flat stone roof. See `docs/research/buildings-from-parts.md`.
//!
//! From a building come its faces, for whoever draws it, and its holes: the
//! places where an opening lets a walker pass. A building can be written
//! out as a few lines of text and read back, so that one can be handed
//! from window to window ([`Building::told`], [`Building::read`]).
//!
//! Lengths are metres. A body's own frame: x to its right, y up, z towards
//! whoever stands before its front.

use glam::DVec3;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI, TAU};

/// What a part is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    Stone,
    Brick,
    Plaster,
    Timber,
    Lattice,
    Thatch,
    Tile,
    Slate,
}

impl Stuff {
    pub const ALL: [Stuff; 8] = [
        Stuff::Stone,
        Stuff::Brick,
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
            Stuff::Brick => "brick",
            Stuff::Plaster => "plaster",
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
            Stuff::Lattice | Stuff::Brick => None,
        }
    }

    /// How far a roof of it reaches out beyond the wall, as a share of the
    /// way from the middle to the wall and in metres at the least; and how
    /// thick its edge is.
    fn eaves(self) -> (f64, f64, f64) {
        match self {
            Stuff::Thatch => (0.28, 0.55, 0.30),
            Stuff::Stone | Stuff::Plaster => (0.0, 0.15, 0.12),
            _ => (0.10, 0.35, 0.06),
        }
    }
}

/// The form of a body, seen from above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Solid {
    Box {
        wide: f64,
        deep: f64,
    },
    Round {
        wide: f64,
    },
    /// With so many equal sides, three to twelve; `wide` from corner to
    /// corner.
    Sided {
        wide: f64,
        sides: usize,
    },
}

/// How a wall's width changes from its foot to its top: its profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Straight,
    /// Spreading at the foot, as a tower's base or a tree's.
    FlaredFoot,
    /// Drawn in at the top to a rounded shoulder.
    Shouldered,
    /// Both: spread below and rounded above, as if grown.
    Grown,
    /// Swelling at half its height.
    Bellied,
}

impl Form {
    pub const ALL: [Form; 5] = [
        Form::Straight,
        Form::FlaredFoot,
        Form::Shouldered,
        Form::Grown,
        Form::Bellied,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Form::Straight => "straight",
            Form::FlaredFoot => "flared-foot",
            Form::Shouldered => "shouldered",
            Form::Grown => "grown",
            Form::Bellied => "bellied",
        }
    }

    /// The width at a share of the height, against the width it is told as.
    fn width(self, t: f64) -> f64 {
        let foot = if t < 0.3 {
            0.24 * (1.0 - t / 0.3).powi(2)
        } else {
            0.0
        };
        let shoulder = if t > 0.68 {
            (1.0 - 0.78 * ((t - 0.68) / 0.32).powi(2)).max(0.0).sqrt()
        } else {
            1.0
        };
        match self {
            Form::Straight => 1.0,
            Form::FlaredFoot => 1.0 + foot,
            Form::Shouldered => shoulder,
            Form::Grown => (1.0 + foot) * shoulder,
            Form::Bellied => 1.0 + 0.13 * (PI * t).sin(),
        }
    }
}

/// The profile of a top that rises to a point: how its width falls as it
/// climbs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crown {
    /// Straight to its point.
    Cone,
    /// Flat at the eaves and steeper above: a spire that flares.
    Bell,
    /// Half a ball.
    Dome,
    /// A shallow cap.
    LowDome,
    /// A dome drawn up to a point.
    Ogive,
    /// Swelling above its foot, then drawn in to a point.
    Onion,
}

impl Crown {
    pub const ALL: [Crown; 6] = [
        Crown::Cone,
        Crown::Bell,
        Crown::Dome,
        Crown::LowDome,
        Crown::Ogive,
        Crown::Onion,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Crown::Cone => "cone",
            Crown::Bell => "bell",
            Crown::Dome => "dome",
            Crown::LowDome => "low-dome",
            Crown::Ogive => "ogive",
            Crown::Onion => "onion",
        }
    }

    /// Whether its steepness is chosen; the domes have their own.
    pub fn pitched(self) -> bool {
        matches!(self, Crown::Cone | Crown::Bell)
    }

    /// Its profile over a foot so many metres from middle to edge: each
    /// step as the share of that width left, and the metres climbed.
    fn curve(self, pitch: f64, r: f64) -> Vec<(f64, f64)> {
        let steps = 12;
        let rise = r * pitch.to_radians().tan();
        (0..=steps)
            .map(|k| {
                let s = k as f64 / steps as f64;
                let quarter = s * FRAC_PI_2;
                match self {
                    Crown::Cone => (1.0 - s, rise * s),
                    Crown::Bell => (1.0 - s, 1.15 * rise * s.powf(1.6)),
                    Crown::Dome => (quarter.cos(), r * quarter.sin()),
                    Crown::LowDome => (quarter.cos(), 0.42 * r * quarter.sin()),
                    // An arc struck from the far side of the foot.
                    Crown::Ogive => {
                        let a = s * FRAC_PI_3;
                        (2.0 * a.cos() - 1.0, 2.0 * r * a.sin())
                    }
                    Crown::Onion => (
                        (1.0 - s).powf(0.9) * (1.0 + 0.9 * (PI * s).sin() * (1.0 - s)),
                        1.9 * r * s,
                    ),
                }
            })
            .collect()
    }
}

/// What closes a body above.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Top {
    /// Level, with a low wall round it so many metres high; with teeth, the
    /// low wall is cut into them.
    Flat { wall: f64, teeth: bool },
    /// To a ridge along the longer side of a box, with a gable at either
    /// end. On any other body it is a cone. Degrees.
    Ridge { pitch: f64 },
    /// Rising to one point by a profile, over whatever outline the body
    /// has: a cone on a round body, a pyramid on a box. The steepness, in
    /// degrees, is for the profiles that take one.
    Raised { crown: Crown, pitch: f64 },
}

/// What steps out under a body's top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gallery {
    None,
    Ring,
    /// A ring carried on brackets.
    Brackets,
}

impl Gallery {
    pub const ALL: [Gallery; 3] = [Gallery::None, Gallery::Ring, Gallery::Brackets];

    pub fn name(self) -> &'static str {
        match self {
            Gallery::None => "none",
            Gallery::Ring => "ring",
            Gallery::Brackets => "brackets",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Door,
    Window,
    /// A door with a round head.
    Arch,
    /// A door with a pointed head.
    Pointed,
    /// A door whose sides curve in to meet at its top.
    Tall,
}

impl Kind {
    pub const ALL: [Kind; 5] = [
        Kind::Door,
        Kind::Window,
        Kind::Arch,
        Kind::Pointed,
        Kind::Tall,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Door => "door",
            Kind::Window => "window",
            Kind::Arch => "arch",
            Kind::Pointed => "pointed",
            Kind::Tall => "tall",
        }
    }

    fn curved(self) -> bool {
        !matches!(self, Kind::Door | Kind::Window)
    }
}

/// An opening laid on a body's wall. It cuts the wall where it lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    pub kind: Kind,
    /// Which side of the body: 0 its front, then on round to the right. A
    /// box has four; a round body four quarters of its round.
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
    /// Its wall's profile.
    pub form: Form,
    /// Thin rings round it, spaced evenly up its height.
    pub courses: usize,
    pub gallery: Gallery,
    /// Columns in place of a wall, carrying a beam.
    pub columns: bool,
    pub wall: Stuff,
    pub top: Top,
    pub roof: Stuff,
    /// What the frames of its openings, its ribs and its point are made of.
    pub frame: Stuff,
    /// Ribs lying on a raised top, from its edge to its point.
    pub ribs: bool,
    /// Metres of a spike on a raised top.
    pub finial: f64,
    /// On stilts: metres the floor reaches beyond the wall, and whether a
    /// rail runs round it.
    pub deck: f64,
    pub rail: bool,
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
            form: Form::Straight,
            courses: 0,
            gallery: Gallery::None,
            columns: false,
            wall: Stuff::Stone,
            top: Top::Flat {
                wall: 0.0,
                teeth: false,
            },
            roof: Stuff::Stone,
            frame: Stuff::Timber,
            ribs: false,
            finial: 0.0,
            deck: 0.9,
            rail: false,
            openings: Vec::new(),
        }
    }

    /// How many sides it has for openings to lie on.
    pub fn sides(&self) -> usize {
        match self.solid {
            Solid::Sided { sides, .. } => sides.clamp(3, 12),
            _ => 4,
        }
    }

    fn round(&self) -> bool {
        matches!(self.solid, Solid::Round { .. })
    }

    /// Metres across each of its sides at its foot.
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
            Solid::Sided { wide, .. } => wide * (PI / self.sides() as f64).sin(),
        }
    }

    /// The shortest way through its middle.
    fn narrow(&self) -> f64 {
        match self.solid {
            Solid::Box { wide, deep } => wide.min(deep),
            Solid::Round { wide } => wide,
            Solid::Sided { wide, .. } => wide * (PI / self.sides() as f64).cos(),
        }
    }

    /// Metres the top of its wall steps out for a gallery.
    fn steps_out(&self) -> f64 {
        match self.gallery {
            Gallery::None => 0.0,
            _ => RING.0.max(0.07 * self.narrow()),
        }
    }

    /// A stand-in until walls are sized by their height and the world's
    /// pull: a twelfth of the height, and no less than 0.3 m.
    pub fn thick(&self) -> f64 {
        (self.high / 12.0).max(0.3).min(0.3 * self.narrow())
    }

    /// A place on its wall, in its own frame: `u` runs round it from 0 to
    /// the number of its sides, a whole number at each corner; `h` is the
    /// height over its foot; `out` moves it so many metres outward. With
    /// it, the way that leads level outward there.
    fn wall(&self, u: f64, h: f64, out: f64) -> (DVec3, DVec3) {
        let t = (h / self.high).clamp(0.0, 1.0);
        let narrows = self.form.width(t) * (1.0 - self.lean * t);
        let sides = self.sides();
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
            Solid::Sided { wide, .. } => {
                let corner = |k: usize| {
                    let turn = (k as f64 - 0.5) / sides as f64 * TAU;
                    DVec3::new(turn.sin(), 0.0, turn.cos())
                };
                let side = (u.floor() as usize).min(sides - 1);
                let t = u - side as f64;
                let facing = side as f64 / sides as f64 * TAU;
                let n = DVec3::new(facing.sin(), 0.0, facing.cos());
                // At a corner, out along the corner's own way, so that the
                // sides stay joined.
                let reach = out / (PI / sides as f64).cos();
                let at = |k: usize| corner(k) * (0.5 * wide * narrows + reach);
                (at(side).lerp(at(side + 1), t) + DVec3::Y * h, n)
            }
        }
    }

    /// The opening that lies over a place round its wall.
    fn opening_at(&self, u: f64) -> Option<&Opening> {
        if self.columns {
            return None;
        }
        self.openings.iter().find(|o| {
            let (from, to) = self.span(o);
            u > from && u < to
        })
    }

    /// From where to where round its wall an opening reaches.
    fn span(&self, o: &Opening) -> (f64, f64) {
        let side = o.side.min(self.sides() - 1);
        let half = (0.5 * o.wide / self.across(side)).min(0.45);
        let middle = side as f64 + o.along.clamp(half + 0.04, 0.96 - half);
        (middle - half, middle + half)
    }

    /// Metres from an opening's middle to a place round the wall.
    fn off(&self, o: &Opening, u: f64) -> f64 {
        let (from, to) = self.span(o);
        // Told by the opening's own width, so that its head is whole even
        // where the wall is too narrow for it.
        (u - 0.5 * (from + to)) / (to - from) * o.wide
    }

    /// How high over the foot an opening's upper edge is, so far from its
    /// middle.
    fn head(o: &Opening, off: f64) -> f64 {
        let straight = Self::straight(o);
        let w = o.wide;
        match o.kind {
            Kind::Arch => straight + (0.25 * w * w - off * off).max(0.0).sqrt(),
            // Two arcs, each struck from the foot of the other.
            Kind::Pointed => {
                let far = off.abs() + 0.5 * w;
                straight + (w * w - far * far).max(0.0).sqrt()
            }
            Kind::Tall => {
                straight + (o.sill + o.high - straight) * (1.0 - (2.0 * off / w).powi(2)).max(0.0)
            }
            _ => straight,
        }
    }

    /// How high over the foot an opening's sides stand straight.
    fn straight(o: &Opening) -> f64 {
        let top = o.sill + o.high;
        match o.kind {
            Kind::Arch => top - 0.5 * o.wide,
            Kind::Pointed => top - 0.75_f64.sqrt() * o.wide,
            Kind::Tall => o.sill + 0.4 * o.high,
            _ => top,
        }
        .max(o.sill)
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

    /// A beam of a square section from one place to another.
    fn beam(&mut self, from: DVec3, to: DVec3, thick: f64, stuff: Stuff) {
        let along = (to - from).normalize_or_zero();
        let side = if along.y.abs() > 0.9 {
            DVec3::X
        } else {
            DVec3::Y.cross(along).normalize()
        };
        let other = along.cross(side);
        let (a, b) = (side * 0.5 * thick, other * 0.5 * thick);
        for (p, q) in [(a, b), (b, -a), (-a, -b), (-b, a)] {
            self.four(
                [from + p - q, to + p - q, to + p + q, from + p + q],
                p,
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

/// Parts round a quarter of a round body, and across a curved head.
const ROUND: usize = 8;
/// Metres that a ring under a top steps out at the least, and how high it
/// is.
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
            if b.columns && !matches!(b.wall, Stuff::Stone | Stuff::Timber) {
                faults.push(format!("{name}: no columns are made of {}.", b.wall.name()));
            }
            let (pitch, domed) = match b.top {
                Top::Flat { .. } => (0.0, false),
                Top::Ridge { pitch } => (pitch, false),
                Top::Raised { crown, pitch } if crown.pitched() => (pitch, false),
                // A dome is as steep as can be at its foot, and what is
                // laid on it must bend to it.
                Top::Raised { .. } => (90.0, true),
            };
            match b.roof.sheds_from() {
                None => faults.push(format!("{name}: no roof is made of {}.", b.roof.name())),
                Some(least) if pitch < least => faults.push(format!(
                    "{name}: a roof of {} sheds water from {least:.0} degrees; this one has {pitch:.0}.",
                    b.roof.name()
                )),
                Some(_) => {}
            }
            if domed && matches!(b.roof, Stuff::Thatch | Stuff::Timber) {
                faults.push(format!("{name}: a dome is not built of {}.", b.roof.name()));
            }
            for o in &b.openings {
                if o.side >= b.sides() {
                    faults.push(format!("{name}: an opening lies on a side it has not."));
                } else if o.wide > 0.9 * b.across(o.side) {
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
            if body.columns {
                columns(body, &mut own);
            } else {
                walls(body, &mut own);
            }
            rings(body, &mut own);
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
}

/// The places round a body's wall at which it is divided: its corners, the
/// edges of its openings, and for what is round, steps between.
fn divided(body: &Body) -> Vec<f64> {
    let mut at = Vec::new();
    let sides = body.sides();
    for side in 0..sides {
        let steps = if body.round() { ROUND } else { 1 };
        at.extend((0..steps).map(|k| side as f64 + k as f64 / steps as f64));
    }
    at.push(sides as f64);
    if !body.columns {
        for o in &body.openings {
            let (from, to) = body.span(o);
            let steps = if o.kind.curved() { ROUND } else { 1 };
            at.extend((0..=steps).map(|k| from + (to - from) * k as f64 / steps as f64));
        }
    }
    at.sort_by(f64::total_cmp);
    at.dedup_by(|a, b| (*a - *b).abs() < 1.0e-6);
    at
}

/// A piece of wall between two places round the body, from heights at
/// either to heights at either, in bands where the wall's profile bends.
fn piece(body: &Body, u: [f64; 2], from: [f64; 2], to: [f64; 2], out: f64, shape: &mut Shape) {
    if to[0] - from[0] < 1.0e-6 && to[1] - from[1] < 1.0e-6 {
        return;
    }
    let bands = if body.form == Form::Straight { 1 } else { 14 };
    let facing = body.wall(0.5 * (u[0] + u[1]), 0.0, 0.0).1;
    for k in 0..bands {
        let at = |i: usize, k: usize| from[i] + (to[i] - from[i]) * k as f64 / bands as f64;
        shape.four(
            [
                body.wall(u[0], at(0, k), out).0,
                body.wall(u[1], at(1, k), out).0,
                body.wall(u[1], at(1, k + 1), out).0,
                body.wall(u[0], at(0, k + 1), out).0,
            ],
            facing,
            body.wall,
            0.0,
        );
    }
}

fn walls(body: &Body, shape: &mut Shape) {
    let at = divided(body);
    let deep = body.thick() + RECESS;
    for pair in at.windows(2) {
        let u = [pair[0], pair[1]];
        let middle = 0.5 * (u[0] + u[1]);
        let out = body.wall(middle, 0.0, 0.0).1;
        let Some(o) = body.opening_at(middle) else {
            piece(body, u, [0.0; 2], [body.high; 2], 0.0, shape);
            continue;
        };
        let head = [
            Body::head(o, body.off(o, u[0])),
            Body::head(o, body.off(o, u[1])),
        ];
        piece(body, u, [0.0; 2], [o.sill; 2], 0.0, shape);
        piece(body, u, head, [body.high; 2], 0.0, shape);
        // What is seen inside the opening: the wall's thickness above and
        // below, and a dark back a pace behind it.
        let inward = |u: f64, h: f64| body.wall(u, h, 0.0).0 - out * deep;
        let near = |u: f64, h: f64| body.wall(u, h, 0.0).0;
        shape.four(
            [
                near(u[0], head[0]),
                near(u[1], head[1]),
                inward(u[1], head[1]),
                inward(u[0], head[0]),
            ],
            -DVec3::Y,
            body.wall,
            0.6,
        );
        shape.four(
            [
                near(u[0], o.sill),
                near(u[1], o.sill),
                inward(u[1], o.sill),
                inward(u[0], o.sill),
            ],
            DVec3::Y,
            body.wall,
            0.5,
        );
        shape.four(
            [
                inward(u[0], o.sill),
                inward(u[1], o.sill),
                inward(u[1], head[1]),
                inward(u[0], head[0]),
            ],
            out,
            body.wall,
            1.0,
        );
    }
    for o in &body.openings {
        let (from, to) = body.span(o);
        let side = o.side.min(body.sides() - 1);
        let out = body.wall(0.5 * (from + to), 0.0, 0.0).1;
        let straight = Body::straight(o);
        // Its two sides, through the wall.
        let along = (body.wall(to, 0.0, 0.0).0 - body.wall(from, 0.0, 0.0).0).normalize();
        for (u, facing) in [(from, 1.0), (to, -1.0)] {
            let near = |h: f64| body.wall(u, h, 0.0).0;
            let far = |h: f64| body.wall(u, h, 0.0).0 - out * deep;
            shape.four(
                [near(o.sill), far(o.sill), far(straight), near(straight)],
                along * facing,
                body.wall,
                0.8,
            );
        }
        // Its frame, standing a little proud of the wall.
        let (beside, over, proud) = (0.12 / body.across(side), 0.14, 0.05);
        let strip = |u: [f64; 2], low: [f64; 2], high: [f64; 2], shape: &mut Shape| {
            shape.four(
                [
                    body.wall(u[0], low[0], proud).0,
                    body.wall(u[1], low[1], proud).0,
                    body.wall(u[1], high[1], proud).0,
                    body.wall(u[0], high[0], proud).0,
                ],
                out,
                body.frame,
                0.0,
            );
        };
        strip([from - beside, from], [o.sill; 2], [straight; 2], shape);
        strip([to, to + beside], [o.sill; 2], [straight; 2], shape);
        if o.kind.curved() {
            // Stones following its head.
            for k in 0..ROUND {
                let u = [k, k + 1].map(|k| from + (to - from) * k as f64 / ROUND as f64);
                let head = u.map(|u| Body::head(o, body.off(o, u)));
                strip(u, head, head.map(|h| h + over), shape);
            }
        } else {
            strip(
                [from - beside, to + beside],
                [straight; 2],
                [straight + over; 2],
                shape,
            );
        }
        if o.kind == Kind::Window {
            strip(
                [from - beside, to + beside],
                [o.sill - 0.08; 2],
                [o.sill; 2],
                shape,
            );
        } else {
            shape.holes.push(Hole {
                foot: body.wall(0.5 * (from + to), o.sill, 0.0).0,
                out,
                wide: o.wide,
                high: o.high,
            });
        }
    }
}

/// A row of columns in place of a wall, and the beam they carry.
fn columns(body: &Body, shape: &mut Shape) {
    let beam = 0.86 * body.high;
    for pair in divided(body).windows(2) {
        let u = [pair[0], pair[1]];
        piece(body, u, [beam; 2], [body.high; 2], 0.0, shape);
        let out = body.wall(0.5 * (u[0] + u[1]), 0.0, 0.0).1;
        let under = |u: f64, back: f64| {
            let (p, n) = body.wall(u, beam, 0.0);
            p - n * back
        };
        let up = DVec3::Y * (body.high - beam);
        shape.four(
            [
                under(u[0], 0.0),
                under(u[1], 0.0),
                under(u[1], 0.6),
                under(u[0], 0.6),
            ],
            -DVec3::Y,
            body.wall,
            0.4,
        );
        shape.four(
            [
                under(u[0], 0.6),
                under(u[1], 0.6),
                under(u[1], 0.6) + up,
                under(u[0], 0.6) + up,
            ],
            -out,
            body.wall,
            0.5,
        );
    }
    // A column is a ninth of its height thick, as a stand-in; they stand
    // some three and a half of their own widths apart.
    let thick = (beam / 9.0).max(0.3);
    let profile = [
        (0.0, 1.35),
        (0.05, 1.35),
        (0.07, 1.0),
        (0.91, 0.86),
        (0.93, 1.25),
        (1.0, 1.35),
    ];
    for side in 0..body.sides() {
        let count = ((body.across(side) / (3.5 * thick)).round() as usize).max(1);
        for k in 0..count {
            let u = side as f64 + (k as f64 + 0.5) / count as f64;
            let (at, out) = body.wall(u, 0.0, 0.0);
            let middle = at - out * 0.3;
            let ring = |step: usize, j: usize| {
                let (t, wide): (f64, f64) = profile[step];
                let a = TAU * j as f64 / 10.0;
                middle
                    + DVec3::new(a.sin(), 0.0, a.cos()) * 0.5 * thick * wide
                    + DVec3::Y * beam * t
            };
            for step in 0..profile.len() - 1 {
                for j in 0..10 {
                    let c = [
                        ring(step, j),
                        ring(step, j + 1),
                        ring(step + 1, j + 1),
                        ring(step + 1, j),
                    ];
                    let away = 0.25 * c.iter().sum::<DVec3>() - middle;
                    shape.four(c, DVec3::new(away.x, 0.0, away.z), body.wall, 0.0);
                }
            }
        }
    }
    // Between the columns of its front one walks in.
    let (foot, out) = body.wall(0.5, 0.0, 0.0);
    shape.holes.push(Hole {
        foot,
        out,
        wide: 2.5 * thick,
        high: beam,
    });
}

/// The rings round a body: thin courses up its height, and the gallery
/// under its top.
fn rings(body: &Body, shape: &mut Shape) {
    let at = divided(body);
    let band = |low: f64, high: f64, step: f64, shape: &mut Shape| {
        for pair in at.windows(2) {
            let u = [pair[0], pair[1]];
            // Not across an opening.
            if body
                .opening_at(0.5 * (u[0] + u[1]))
                .is_some_and(|o| o.sill < high && Body::head(o, 0.0) > low)
            {
                continue;
            }
            piece(body, u, [low; 2], [high; 2], step, shape);
            let p = |u: f64, h: f64, o: f64| body.wall(u, h, o).0;
            for (h, facing, dark) in [(low, -DVec3::Y, 0.25), (high, DVec3::Y, 0.0)] {
                shape.four(
                    [
                        p(u[0], h, 0.0),
                        p(u[1], h, 0.0),
                        p(u[1], h, step),
                        p(u[0], h, step),
                    ],
                    facing,
                    body.wall,
                    dark,
                );
            }
        }
    };
    let courses = body.courses.min(12);
    for k in 1..=courses {
        let middle = body.high * k as f64 / (courses + 1) as f64;
        band(middle - 0.11, middle + 0.11, 0.08, shape);
    }
    let step = body.steps_out();
    if step <= 0.0 {
        return;
    }
    let tall = RING.1.max(0.06 * body.high).min(0.4 * body.high);
    let low = body.high - tall;
    band(low, body.high, step, shape);
    if body.gallery != Gallery::Brackets {
        return;
    }
    // Brackets under it, some 0.7 m apart.
    for side in 0..body.sides() {
        let count = ((body.across(side) / 0.7).round() as usize).max(1);
        for k in 0..count {
            let u = side as f64 + (k as f64 + 0.5) / count as f64;
            let half = 0.11 / body.across(side);
            let p = |u: f64, o: f64| body.wall(u, low, o).0;
            let foot = [p(u - half, 0.0), p(u + half, 0.0)];
            let tip = [p(u - half, step), p(u + half, step)];
            let down = DVec3::Y * 0.55 * tall.min(1.2);
            let out = body.wall(u, low, 0.0).1;
            let along = DVec3::Y.cross(out);
            shape.four(
                [foot[0] - down, foot[1] - down, tip[1], tip[0]],
                out - DVec3::Y,
                body.wall,
                0.2,
            );
            shape.three([foot[0] - down, foot[0], tip[0]], -along, body.wall, 0.1);
            shape.three([foot[1] - down, foot[1], tip[1]], along, body.wall, 0.1);
        }
    }
}

/// The outline of a body's top, so many metres further out than its wall.
fn outline(body: &Body, out: f64) -> Vec<DVec3> {
    let per = if body.round() { ROUND } else { 1 };
    (0..body.sides() * per)
        .map(|k| {
            body.wall(k as f64 / per as f64, body.high, body.steps_out() + out)
                .0
        })
        .collect()
}

fn top(body: &Body, shape: &mut Shape) {
    let rim = outline(body, 0.0);
    let middle = DVec3::Y * body.high;
    let level = |p: DVec3| DVec3::new(p.x, 0.0, p.z);
    let narrow = rim
        .iter()
        .map(|p| level(*p).length())
        .fold(f64::MAX, f64::min);
    let (share, least, edge) = body.roof.eaves();
    let reach = (share * narrow).max(least);
    // A roof that slopes: its eaves, the thickness of its edge, and what is
    // seen of it from below.
    let eaves = |shape: &mut Shape, pitch: f64| -> (Vec<DVec3>, f64) {
        let drop = reach * pitch.to_radians().tan().min(2.5);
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
        (out, drop)
    };
    match body.top {
        Top::Flat { wall, teeth } => {
            for (i, &a) in rim.iter().enumerate() {
                shape.three(
                    [a, rim[(i + 1) % rim.len()], middle],
                    DVec3::Y,
                    body.roof,
                    0.0,
                );
            }
            if wall <= 0.0 {
                return;
            }
            // The low wall round it, in pieces about a metre long; with
            // teeth, every other piece stands half as high.
            let n = rim.len();
            for i in 0..n {
                let (a, b) = (rim[i], rim[(i + 1) % n]);
                let pieces = if body.round() {
                    1
                } else {
                    (((b - a).length() / 1.0).round() as usize).max(1) | 1
                };
                for k in 0..pieces {
                    let (p, q) = (
                        a.lerp(b, k as f64 / pieces as f64),
                        a.lerp(b, (k + 1) as f64 / pieces as f64),
                    );
                    let low = teeth && (if body.round() { i } else { k }) % 2 == 1;
                    let tall = if low { 0.5 * wall } else { wall };
                    let inward = |p: DVec3| p - level(p).normalize_or_zero() * 0.3;
                    shape.block(
                        &[p, q, inward(q), inward(p)],
                        body.high,
                        body.high + tall,
                        body.wall,
                    );
                }
            }
        }
        Top::Ridge { pitch } if matches!(body.solid, Solid::Box { .. }) => {
            let Solid::Box { wide, deep } = body.solid else {
                return;
            };
            let (out, _) = eaves(shape, pitch);
            let rise = narrow * pitch.to_radians().tan();
            // The ridge runs along the longer side; the gables close the
            // shorter ones.
            let along_x = wide >= deep;
            let first = if along_x { 1 } else { 0 };
            let axis = if along_x { DVec3::X } else { DVec3::Z };
            let half = rim.iter().map(|p| p.dot(axis)).fold(0.0, f64::max);
            let ridge =
                |sign: f64, more: f64| middle + axis * sign * (half + more) + DVec3::Y * rise;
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
        Top::Ridge { .. } | Top::Raised { .. } => {
            let (crown, pitch) = match body.top {
                Top::Raised { crown, pitch } => (crown, pitch),
                Top::Ridge { pitch } => (Crown::Cone, pitch),
                Top::Flat { .. } => return,
            };
            // What rises by its steepness has eaves; a dome sits on the
            // wall's own edge.
            let (foot, drop) = if crown.pitched() {
                eaves(shape, pitch)
            } else {
                (rim.clone(), 0.0)
            };
            let far = foot
                .iter()
                .map(|p| level(*p).length())
                .fold(f64::MAX, f64::min);
            let curve = crown.curve(pitch, far);
            let n = foot.len();
            let at = |step: usize, i: usize| {
                let (wide, climbed) = curve[step];
                level(foot[i % n]) * wide + DVec3::Y * (body.high - drop + climbed)
            };
            for step in 0..curve.len() - 1 {
                for i in 0..n {
                    let c = [
                        at(step, i),
                        at(step, i + 1),
                        at(step + 1, i + 1),
                        at(step + 1, i),
                    ];
                    let away = level(c[0] + c[1]) + DVec3::Y * (0.6 * far);
                    shape.four(c, away, body.roof, 0.0);
                }
            }
            let last = curve.len() - 1;
            let peak = DVec3::Y * (body.high - drop + curve[last].1);
            if body.ribs {
                // On a round top every fourth place, else at each corner.
                let every = if body.round() { ROUND / 2 } else { 1 };
                for i in (0..n).step_by(every) {
                    for step in 0..last {
                        let lift = |p: DVec3| p + (level(p).normalize_or_zero() + DVec3::Y) * 0.06;
                        shape.beam(lift(at(step, i)), lift(at(step + 1, i)), 0.13, body.frame);
                    }
                }
            }
            if body.finial > 0.0 {
                let wide = 0.07 + 0.035 * body.finial;
                for k in 0..4 {
                    let corner = |k: usize| {
                        let a = FRAC_PI_2 * k as f64;
                        peak - DVec3::Y * 0.15 + DVec3::new(a.sin(), 0.0, a.cos()) * wide
                    };
                    let (a, b) = (corner(k), corner(k + 1));
                    shape.three(
                        [a, b, peak + DVec3::Y * body.finial],
                        level(a + b),
                        body.frame,
                        0.0,
                    );
                }
            }
        }
    }
}

/// Posts under a body, the floor they carry, and a rail round it.
fn stilts(body: &Body, high: f64, shape: &mut Shape) {
    let sides = body.sides();
    let posts = if body.round() { 6 } else { sides };
    for k in 0..posts {
        let u = if body.round() {
            (k as f64 + 0.5) * 4.0 / 6.0
        } else {
            k as f64
        };
        let p = body.wall(u, 0.0, -0.25).0;
        let post = [(-0.1, -0.1), (0.1, -0.1), (0.1, 0.1), (-0.1, 0.1)]
            .map(|(x, z)| p + DVec3::new(x, 0.0, z));
        shape.block(&post, -high, 0.0, Stuff::Timber);
    }
    let per = if body.round() { ROUND } else { 1 };
    let edge = |k: usize, back: f64| {
        body.wall(
            (k % (sides * per)) as f64 / per as f64,
            0.0,
            body.deck.max(0.0) - back,
        )
        .0
    };
    let floor: Vec<DVec3> = (0..sides * per).map(|k| edge(k, 0.0)).collect();
    shape.block(&floor, -0.18, 0.0, Stuff::Timber);
    if !body.rail || body.deck < 0.4 {
        return;
    }
    // Posts a pace apart with two rails between them; none before a door.
    for k in 0..sides * per {
        let (a, b) = (edge(k, 0.1), edge(k + 1, 0.1));
        let u = (k as f64 + 0.5) / per as f64;
        let open = body.openings.iter().any(|o| {
            let (from, to) = body.span(o);
            o.kind != Kind::Window && u > from - 0.5 / per as f64 && u < to + 0.5 / per as f64
        });
        let count = (((b - a).length() / 1.2).round() as usize).max(1);
        for j in 0..count {
            let (p, q) = (
                a.lerp(b, j as f64 / count as f64),
                a.lerp(b, (j + 1) as f64 / count as f64),
            );
            shape.beam(p, p + DVec3::Y * 1.0, 0.08, Stuff::Timber);
            if !open {
                for h in [0.5, 0.97] {
                    shape.beam(p + DVec3::Y * h, q + DVec3::Y * h, 0.05, Stuff::Timber);
                }
            }
        }
    }
}

// What a building is written out as: a line for each body and for each of
// its openings, of words like `wide=4.2`.

fn named<T: Copy>(all: &[T], name: impl Fn(T) -> &'static str, word: &str) -> Option<T> {
    all.iter().copied().find(|t| name(*t) == word)
}

fn body_read(pairs: &[(&str, &str)], bad: &mut dyn FnMut(String)) -> Body {
    let number = |v: &str| v.parse::<f64>().ok().filter(|x| x.is_finite());
    let truth = |v: &str| matches!(v, "yes" | "true" | "1");
    let mut b = Body::new(
        Solid::Box {
            wide: 4.0,
            deep: 4.0,
        },
        3.0,
    );
    let (mut solid, mut wide, mut deep, mut sides) = ("box", 4.0, 4.0, 6usize);
    let (mut top, mut pitch, mut low, mut teeth) = ("flat", 45.0, 0.0, false);
    for &(key, v) in pairs {
        match (key, number(v)) {
            ("solid", _) => solid = v,
            ("top", _) => top = v,
            ("wide", Some(x)) => wide = x.clamp(0.3, 200.0),
            ("deep", Some(x)) => deep = x.clamp(0.3, 200.0),
            ("sides", Some(x)) => sides = (x as usize).clamp(3, 12),
            ("high", Some(x)) => b.high = x.clamp(0.2, 400.0),
            ("turn", Some(x)) => b.turn = x,
            ("lean", Some(x)) => b.lean = x.clamp(0.0, 0.9),
            ("pitch", Some(x)) => pitch = x.clamp(0.0, 85.0),
            ("low-wall", Some(x)) => low = x.clamp(0.0, 20.0),
            ("finial", Some(x)) => b.finial = x.clamp(0.0, 50.0),
            ("deck", Some(x)) => b.deck = x.clamp(0.0, 20.0),
            ("courses", Some(x)) => b.courses = (x as usize).min(12),
            ("teeth", _) => teeth = truth(v),
            ("columns", _) => b.columns = truth(v),
            ("ribs", _) => b.ribs = truth(v),
            ("rail", _) => b.rail = truth(v),
            ("at", _) => match v.split_once(',').map(|(x, z)| (number(x), number(z))) {
                Some((Some(x), Some(z))) => b.place = [x, z],
                _ => bad("`at` wants two numbers, as in at=2,-3".into()),
            },
            ("stands", _) => {
                b.stands = match (v, v.split_once(':')) {
                    ("ground", _) => Stands::Ground,
                    (_, Some(("on", i))) => match i.parse::<usize>() {
                        Ok(i) if i >= 1 => Stands::On(i - 1),
                        _ => {
                            bad("`stands=on:` wants a body's number".into());
                            Stands::Ground
                        }
                    },
                    (_, Some(("stilts", h))) => {
                        Stands::Stilts(number(h).unwrap_or(2.0).clamp(0.2, 60.0))
                    }
                    _ => {
                        bad("`stands` is ground, on:N or stilts:M".into());
                        Stands::Ground
                    }
                }
            }
            ("form", _) => match named(&Form::ALL, Form::name, v) {
                Some(f) => b.form = f,
                None => bad(format!("no wall profile is called {v}")),
            },
            ("gallery", _) => match named(&Gallery::ALL, Gallery::name, v) {
                Some(g) => b.gallery = g,
                None => bad(format!("no gallery is called {v}")),
            },
            ("wall" | "roof" | "frame", _) => match named(&Stuff::ALL, Stuff::name, v) {
                Some(s) if key == "wall" => b.wall = s,
                Some(s) if key == "roof" => b.roof = s,
                Some(s) => b.frame = s,
                None => bad(format!("no stuff is called {v}")),
            },
            _ => bad(format!("cannot read {key}={v}")),
        }
    }
    b.solid = match solid {
        "round" => Solid::Round { wide },
        "sided" => Solid::Sided { wide, sides },
        "box" => Solid::Box { wide, deep },
        other => {
            bad(format!("no solid is called {other}"));
            Solid::Box { wide, deep }
        }
    };
    b.top = match (top, named(&Crown::ALL, Crown::name, top)) {
        ("flat", _) => Top::Flat { wall: low, teeth },
        ("ridge", _) => Top::Ridge { pitch },
        (_, Some(crown)) => Top::Raised { crown, pitch },
        (other, None) => {
            bad(format!("no top is called {other}"));
            Top::Flat { wall: low, teeth }
        }
    };
    b
}

fn opening_read(pairs: &[(&str, &str)], bad: &mut dyn FnMut(String)) -> Opening {
    let number = |v: &str| v.parse::<f64>().ok().filter(|x| x.is_finite());
    let mut o = Opening {
        kind: Kind::Door,
        side: 0,
        along: 0.5,
        wide: 1.0,
        high: 2.0,
        sill: 0.0,
    };
    for &(key, v) in pairs {
        match (key, number(v)) {
            ("kind", _) => match named(&Kind::ALL, Kind::name, v) {
                Some(k) => o.kind = k,
                None => bad(format!("no opening is called {v}")),
            },
            ("side", Some(x)) if x >= 1.0 => o.side = x as usize - 1,
            ("along", Some(x)) => o.along = x.clamp(0.0, 1.0),
            ("wide", Some(x)) => o.wide = x.clamp(0.2, 60.0),
            ("high", Some(x)) => o.high = x.clamp(0.2, 200.0),
            ("sill", Some(x)) => o.sill = x.clamp(0.0, 400.0),
            _ => bad(format!("cannot read {key}={v}")),
        }
    }
    o
}

impl Building {
    /// The building as a few lines of text, for [`Building::read`].
    pub fn told(&self) -> String {
        let mut text = String::new();
        let yes = |b: bool| if b { "yes" } else { "no" };
        for b in &self.bodies {
            let solid = match b.solid {
                Solid::Box { wide, deep } => format!("solid=box wide={wide} deep={deep}"),
                Solid::Round { wide } => format!("solid=round wide={wide}"),
                Solid::Sided { wide, sides } => format!("solid=sided sides={sides} wide={wide}"),
            };
            let stands = match b.stands {
                Stands::Ground => "stands=ground".to_string(),
                Stands::On(under) => format!("stands=on:{}", under + 1),
                Stands::Stilts(high) => format!("stands=stilts:{high}"),
            };
            let top = match b.top {
                Top::Flat { wall, teeth } => {
                    format!("top=flat low-wall={wall} teeth={}", yes(teeth))
                }
                Top::Ridge { pitch } => format!("top=ridge pitch={pitch}"),
                Top::Raised { crown, pitch } => format!("top={} pitch={pitch}", crown.name()),
            };
            text += &format!(
                "body {solid} high={} at={},{} turn={} {stands} lean={} form={} courses={} gallery={} columns={} wall={} {top} roof={} frame={} ribs={} finial={} deck={} rail={}\n",
                b.high,
                b.place[0],
                b.place[1],
                b.turn,
                b.lean,
                b.form.name(),
                b.courses,
                b.gallery.name(),
                yes(b.columns),
                b.wall.name(),
                b.roof.name(),
                b.frame.name(),
                yes(b.ribs),
                b.finial,
                b.deck,
                yes(b.rail),
            );
            for o in &b.openings {
                text += &format!(
                    "  open kind={} side={} along={} wide={} high={} sill={}\n",
                    o.kind.name(),
                    o.side + 1,
                    o.along,
                    o.wide,
                    o.high,
                    o.sill
                );
            }
        }
        text
    }

    /// A building from its text. Words left out keep their usual value; a
    /// line starting with `#` is passed over. What cannot be read is told,
    /// with its line.
    pub fn read(text: &str) -> Result<Building, Vec<String>> {
        let mut bodies: Vec<Body> = Vec::new();
        let mut wrong = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let mut words = line.split_whitespace();
            let Some(first) = words.next() else {
                continue;
            };
            let mut bad = |what: String| wrong.push(format!("Line {}: {what}", n + 1));
            let pairs: Vec<(&str, &str)> = words.filter_map(|w| w.split_once('=')).collect();
            match first {
                _ if first.starts_with('#') => {}
                "body" => bodies.push(body_read(&pairs, &mut bad)),
                "open" => match bodies.last_mut() {
                    Some(b) => b.openings.push(opening_read(&pairs, &mut bad)),
                    None => bad("an opening before any body".into()),
                },
                other => bad(format!("a line begins with body or open, not {other}")),
            }
        }
        if bodies.is_empty() {
            wrong.push("No body in it.".to_string());
        }
        if wrong.is_empty() {
            Ok(Building { bodies })
        } else {
            Err(wrong)
        }
    }

    /// Buildings to start from.
    pub fn ready() -> Vec<(&'static str, Building)> {
        READY
            .iter()
            .map(|(name, text)| {
                (
                    *name,
                    Building::read(text).unwrap_or_else(|wrong| panic!("{name}: {wrong:?}")),
                )
            })
            .collect()
    }
}

/// The ready buildings, each as its text. Kinds of building, not any one
/// building.
const READY: [(&str, &str); 8] = [
    (
        "Spired tower with a gallery",
        "body solid=round wide=4.4 high=15 form=flared-foot courses=3 gallery=brackets wall=stone top=flat low-wall=1 teeth=yes roof=stone
  open kind=arch wide=1.3 high=2.5
  open kind=window side=1 wide=0.6 high=1.3 sill=5
  open kind=window side=4 wide=0.6 high=1.3 sill=8.5
  open kind=window side=2 wide=0.6 high=1.3 sill=11
body solid=round wide=3.4 high=2.6 stands=on:1 wall=stone top=bell pitch=70 roof=slate frame=slate finial=1.8
  open kind=arch side=1 wide=0.7 high=1.5 sill=0.6
  open kind=arch side=3 wide=0.7 high=1.5 sill=0.6",
    ),
    (
        "Six-sided hut on stilts",
        "body solid=sided sides=6 wide=4.6 high=2.3 stands=stilts:3 wall=lattice top=cone pitch=46 roof=thatch frame=timber ribs=yes finial=0.5 deck=1.3 rail=yes
  open kind=door wide=0.9 high=1.9",
    ),
    (
        "Citadel of three drums",
        "body solid=round wide=13 high=7 lean=0.06 courses=1 gallery=ring wall=stone top=flat low-wall=1.2 teeth=yes roof=stone
  open kind=pointed wide=2.6 high=5.2
  open kind=window side=2 along=0.3 wide=0.7 high=1.4 sill=3.5
  open kind=window side=4 along=0.7 wide=0.7 high=1.4 sill=3.5
body solid=round wide=9 high=6 stands=on:1 gallery=brackets wall=stone top=flat low-wall=1.1 teeth=yes roof=stone
  open kind=arch side=1 wide=1 high=2.2 sill=1.5
  open kind=arch side=2 wide=1 high=2.2 sill=1.5
  open kind=arch side=4 wide=1 high=2.2 sill=1.5
body solid=round wide=5.4 high=5 stands=on:2 gallery=ring wall=stone top=ogive roof=stone frame=stone finial=2.5
  open kind=arch side=1 wide=0.8 high=1.8 sill=1.4
  open kind=arch side=3 wide=0.8 high=1.8 sill=1.4",
    ),
    (
        "Earthen block with a low dome",
        "body solid=box wide=7 deep=6.4 high=3.8 lean=0.1 wall=plaster top=flat low-wall=0.5 roof=plaster
  open kind=door along=0.3 wide=1 high=2.1
  open kind=window side=2 wide=0.6 high=0.9 sill=1.8
body solid=round wide=4.2 high=1 stands=on:1 wall=plaster top=low-dome roof=plaster frame=timber ribs=yes
body solid=box wide=3.4 deep=3.4 high=5.6 at=5.1,-1.2 lean=0.16 wall=plaster top=flat low-wall=0.4 roof=plaster
  open kind=window side=1 wide=0.5 high=0.8 sill=3.6",
    ),
    (
        "Grown house on a flared foot",
        "body solid=round wide=6.4 high=7.5 form=grown wall=plaster top=dome roof=plaster frame=plaster
  open kind=tall wide=1.5 high=3.2
  open kind=tall side=2 wide=1 high=2.2 sill=2.6
  open kind=tall side=4 wide=1 high=2.2 sill=2.6
body solid=round wide=1.3 high=2.2 at=0,-0.4 stands=on:1 lean=0.2 gallery=ring wall=plaster top=flat low-wall=0.3 roof=plaster",
    ),
    (
        "Round hall of columns",
        "body solid=round wide=11 high=0.7 wall=stone top=flat roof=stone
body solid=round wide=10 high=5.6 stands=on:1 columns=yes wall=stone top=flat roof=stone
body solid=round wide=7.6 high=2.8 stands=on:2 courses=1 wall=stone top=dome roof=stone frame=stone finial=1.2
  open kind=arch side=1 wide=0.9 high=1.6 sill=0.6
  open kind=arch side=2 wide=0.9 high=1.6 sill=0.6
  open kind=arch side=3 wide=0.9 high=1.6 sill=0.6
  open kind=arch side=4 wide=0.9 high=1.6 sill=0.6",
    ),
    (
        "Stone house with a tiled ridge",
        "body solid=box wide=7.5 deep=4.8 high=3 wall=stone top=ridge pitch=42 roof=tile
  open kind=door along=0.3 wide=1 high=2.05
  open kind=window along=0.72 wide=0.8 high=1 sill=1
  open kind=window side=2 wide=0.7 high=1 sill=1
  open kind=window side=3 along=0.3 wide=0.7 high=1 sill=1
  open kind=window side=3 along=0.7 wide=0.7 high=1 sill=1
body solid=box wide=0.9 deep=0.9 high=5.6 at=2.4,-1.2 wall=stone top=flat low-wall=0.25 roof=stone",
    ),
    (
        "Keep with a corner turret",
        "body solid=box wide=8 deep=7 high=8 form=flared-foot wall=stone top=flat low-wall=1.1 teeth=yes roof=stone
  open kind=pointed wide=1.7 high=3
  open kind=window along=0.25 wide=0.6 high=1.2 sill=5
  open kind=window along=0.75 wide=0.6 high=1.2 sill=5
body solid=round wide=3.2 high=12 at=4,3.5 courses=2 gallery=brackets wall=stone top=bell pitch=68 roof=slate frame=slate finial=1.4
  open kind=window side=2 wide=0.5 high=1.1 sill=9.4",
    ),
];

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

    fn one(body: Body) -> Building {
        Building { bodies: vec![body] }
    }

    #[test]
    fn every_ready_building_has_faces_a_way_in_and_no_faults() {
        for (name, b) in Building::ready() {
            let shape = b.shape();
            assert!(shape.faces.len() > 20, "{name}");
            assert!(!shape.holes.is_empty(), "{name} has no way in");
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
    fn a_building_written_out_and_read_back_is_the_same() {
        for (name, b) in Building::ready() {
            assert_eq!(Building::read(&b.told()).as_ref(), Ok(&b), "{name}");
        }
        // What cannot be read is told with its line, and nothing is built.
        let wrong =
            Building::read("body solid=round wide=4\n  open kind=hatch\nroof tile").unwrap_err();
        assert_eq!(wrong.len(), 2, "{wrong:?}");
        assert!(wrong[0].starts_with("Line 2") && wrong[1].starts_with("Line 3"));
        assert!(Building::read("# nothing here").is_err());
    }

    #[test]
    fn a_sight_line_through_a_door_meets_no_wall_and_one_beside_it_does() {
        for kind in [Kind::Door, Kind::Arch, Kind::Pointed, Kind::Tall] {
            for solid in [
                Solid::Box {
                    wide: 6.0,
                    deep: 5.0,
                },
                Solid::Round { wide: 6.0 },
                Solid::Sided {
                    wide: 7.0,
                    sides: 6,
                },
            ] {
                for form in Form::ALL {
                    let b = one(Body {
                        form,
                        openings: vec![Opening {
                            kind,
                            side: 0,
                            along: 0.5,
                            wide: 1.2,
                            high: 2.4,
                            sill: 0.0,
                        }],
                        ..Body::new(solid, 6.0)
                    });
                    let shape = b.shape();
                    let hole = shape.holes[0];
                    let eye = hole.foot + hole.out * 5.0 + DVec3::Y * 0.8;
                    let what = format!("{kind:?} {solid:?} {form:?}");
                    // Through the opening: nothing until the dark back of it.
                    let (far, dark) = met(&shape, eye, -hole.out).expect(&what);
                    assert!(far > 5.2 && dark > 0.9, "{what}: {far} {dark}");
                    // Beside it: the wall, or the frame on it.
                    let along = DVec3::Y.cross(hole.out);
                    let beside = eye + along * (0.5 * hole.wide + 0.4);
                    let (near, dark) = met(&shape, beside, -hole.out).expect(&what);
                    // A round wall falls away to the side, so it is met a little later.
                    assert!(near < 6.2 && dark < 0.1, "{what}: {near} {dark}");
                }
            }
        }
    }

    #[test]
    fn a_roof_laid_too_flat_for_its_stuff_is_told_as_a_fault() {
        let cone = |pitch| Top::Raised {
            crown: Crown::Cone,
            pitch,
        };
        let mut b = one(Body {
            top: cone(20.0),
            roof: Stuff::Thatch,
            ..Body::new(Solid::Round { wide: 4.0 }, 3.0)
        });
        assert_eq!(b.faults().len(), 1, "{:?}", b.faults());
        b.bodies[0].top = cone(50.0);
        assert!(b.faults().is_empty());
        // The same in tile is steep enough at 25 degrees; walls of thatch
        // are none; and a dome is not thatched.
        b.bodies[0].top = cone(25.0);
        b.bodies[0].roof = Stuff::Tile;
        assert!(b.faults().is_empty());
        b.bodies[0].wall = Stuff::Thatch;
        assert_eq!(b.faults().len(), 1);
        b.bodies[0].wall = Stuff::Stone;
        b.bodies[0].roof = Stuff::Thatch;
        b.bodies[0].top = Top::Raised {
            crown: Crown::Dome,
            pitch: 0.0,
        };
        assert_eq!(b.faults().len(), 1);
    }

    #[test]
    fn a_wider_and_higher_body_is_wider_and_higher_and_what_stands_on_it_stands_higher() {
        let of = |solid: Solid, high: f64| {
            let (low, top) = one(Body::new(solid, high)).shape().bounds();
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
        // Six sides: as wide as told from corner to corner.
        let six = of(
            Solid::Sided {
                wide: 8.0,
                sides: 6,
            },
            3.0,
        );
        assert!((six.x.max(six.z) - 8.0).abs() < 1.0e-9, "{six}");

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

    #[test]
    fn profiles_do_what_their_names_say() {
        let wide_at = |form: Form, h: f64| {
            let b = Body {
                form,
                ..Body::new(Solid::Round { wide: 4.0 }, 10.0)
            };
            2.0 * b.wall(0.5, h, 0.0).0.z
        };
        assert!(wide_at(Form::FlaredFoot, 0.0) > 4.5);
        assert!((wide_at(Form::FlaredFoot, 6.0) - 4.0).abs() < 1.0e-9);
        assert!(wide_at(Form::Shouldered, 10.0) < 2.5);
        assert!((wide_at(Form::Shouldered, 3.0) - 4.0).abs() < 1.0e-9);
        assert!(wide_at(Form::Bellied, 5.0) > 4.4);
        // Every crown starts at its foot's width and ends in a point,
        // climbing all the way; an onion is wider above its foot than at
        // it, and a low dome lower than a dome.
        for crown in Crown::ALL {
            let curve = crown.curve(60.0, 2.0);
            assert!(
                (curve[0].0 - 1.0).abs() < 1.0e-9 && curve[0].1.abs() < 1.0e-9,
                "{crown:?}"
            );
            let last = curve[curve.len() - 1];
            assert!(last.0.abs() < 1.0e-9 && last.1 > 0.5, "{crown:?}: {last:?}");
            assert!(curve.windows(2).all(|p| p[1].1 >= p[0].1), "{crown:?}");
        }
        let widest = |c: Crown| c.curve(60.0, 2.0).iter().map(|p| p.0).fold(0.0, f64::max);
        let rise = |c: Crown| c.curve(60.0, 2.0).last().map_or(0.0, |p| p.1);
        assert!(widest(Crown::Onion) > 1.1 && widest(Crown::Dome) <= 1.0);
        assert!(rise(Crown::LowDome) < rise(Crown::Dome));
        assert!(rise(Crown::Dome) < rise(Crown::Ogive));
    }
}
