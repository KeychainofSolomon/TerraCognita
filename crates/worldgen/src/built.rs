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
    /// A frame of timber with plaster between.
    Framed,
    /// Earth with grass on it, as a roof.
    Turf,
    /// Scales of copper gone green.
    Copper,
}

impl Stuff {
    pub const ALL: [Stuff; 11] = [
        Stuff::Stone,
        Stuff::Brick,
        Stuff::Plaster,
        Stuff::Timber,
        Stuff::Lattice,
        Stuff::Thatch,
        Stuff::Tile,
        Stuff::Slate,
        Stuff::Framed,
        Stuff::Turf,
        Stuff::Copper,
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
            Stuff::Framed => "framed",
            Stuff::Turf => "turf",
            Stuff::Copper => "copper",
        }
    }

    /// Whether a wall can be made of it.
    pub fn walls(self) -> bool {
        !matches!(
            self,
            Stuff::Thatch | Stuff::Tile | Stuff::Slate | Stuff::Turf | Stuff::Copper
        )
    }

    /// Degrees: the least steepness at which a roof of it sheds water; none
    /// if no roof is made of it. Stand-ins from general knowledge, to be
    /// researched: thatch is laid at 45 degrees and more, slate from about
    /// 25, tile from about 22, shingles of timber from about 30. Stone
    /// slabs and a plastered mud roof lie flat, the second only where
    /// little rain falls.
    pub fn sheds_from(self) -> Option<f64> {
        match self {
            // Turf lies on a flat or a gentle roof; sheets of copper shed
            // water from very little.
            Stuff::Stone | Stuff::Plaster | Stuff::Turf => Some(0.0),
            Stuff::Copper => Some(10.0),
            Stuff::Timber => Some(30.0),
            Stuff::Thatch => Some(45.0),
            Stuff::Tile => Some(22.0),
            Stuff::Slate => Some(25.0),
            Stuff::Lattice | Stuff::Brick | Stuff::Framed => None,
        }
    }

    /// How far a roof of it reaches out beyond the wall, as a share of the
    /// way from the middle to the wall and in metres at the least; and how
    /// thick its edge is.
    fn eaves(self) -> (f64, f64, f64) {
        match self {
            Stuff::Thatch => (0.28, 0.55, 0.30),
            Stuff::Turf => (0.0, 0.25, 0.35),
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
    /// An egg's outline: round, but longer one way.
    Oval {
        wide: f64,
        deep: f64,
    },
    /// A box whose two shorter ends are half rounds.
    Stadium {
        wide: f64,
        deep: f64,
    },
    /// Half a round: a bow to the front and a straight back.
    Half {
        wide: f64,
    },
    /// A wing bent along part of a round: `wide` across the whole round it
    /// is part of, `thick` from its outer face to its inner, bent through
    /// `sweep` degrees. Its front is its outer face.
    Arc {
        wide: f64,
        thick: f64,
        sweep: f64,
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
    /// Steep below and nearly flat above.
    Mansard,
    /// Three roofs one over another, each with eaves of its own.
    Tiered,
}

impl Crown {
    pub const ALL: [Crown; 8] = [
        Crown::Cone,
        Crown::Bell,
        Crown::Dome,
        Crown::LowDome,
        Crown::Ogive,
        Crown::Onion,
        Crown::Mansard,
        Crown::Tiered,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Crown::Cone => "cone",
            Crown::Bell => "bell",
            Crown::Dome => "dome",
            Crown::LowDome => "low-dome",
            Crown::Ogive => "ogive",
            Crown::Onion => "onion",
            Crown::Mansard => "mansard",
            Crown::Tiered => "tiered",
        }
    }

    /// Whether its steepness is chosen; the domes have their own.
    pub fn pitched(self) -> bool {
        matches!(self, Crown::Cone | Crown::Bell)
    }

    /// Its profile over a foot so many metres from middle to edge: each
    /// step as the share of that width left, and the metres climbed.
    fn curve(self, pitch: f64, r: f64) -> Vec<(f64, f64)> {
        // Some are a few straight stretches.
        match self {
            Crown::Mansard => return vec![(1.0, 0.0), (0.72, 0.77 * r), (0.0, 1.1 * r)],
            Crown::Tiered => {
                return vec![
                    (1.0, 0.0),
                    (0.64, 0.40 * r),
                    (0.80, 0.40 * r),
                    (0.80, 0.46 * r),
                    (0.44, 0.90 * r),
                    (0.60, 0.90 * r),
                    (0.60, 0.96 * r),
                    (0.0, 1.75 * r),
                ];
            }
            _ => {}
        }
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
                    Crown::Mansard | Crown::Tiered => (1.0 - s, r * s),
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
    /// A ridge shorter than the box, with a slope at either end in place of
    /// a gable. On any other body it is a cone.
    Hip { pitch: f64 },
    /// One slope from the front up to the back.
    Shed { pitch: f64 },
    /// Half a barrel along the longer side of a box.
    Vault,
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
    /// A shallow round-headed hollow in the wall, leading nowhere.
    Niche,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Door,
        Kind::Window,
        Kind::Arch,
        Kind::Pointed,
        Kind::Tall,
        Kind::Niche,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Door => "door",
            Kind::Window => "window",
            Kind::Arch => "arch",
            Kind::Pointed => "pointed",
            Kind::Tall => "tall",
            Kind::Niche => "niche",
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
    /// From 0 to 1: how far plants have taken it. Ivy climbs its walls from
    /// the ground, moss lies on what faces up.
    pub growth: f64,
    /// From 0 to 1: how much of it has come down. Its top is broken off
    /// slanting, its wall shows its thickness there, and its stones lie
    /// round its foot.
    pub broken: f64,
    /// Struts of timber: under the eaves of a sloping top, and from the
    /// posts of stilts out to the floor they carry.
    pub braces: bool,
    /// The ends of the beams that carry its top, standing out of the wall
    /// in a row under it.
    pub beams: bool,
    /// Metres high of a foot that steps out; none at 0.
    pub plinth: f64,
    /// Strips standing out from the wall up each side, so many to a side.
    pub pilasters: usize,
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
            growth: 0.0,
            broken: 0.0,
            braces: false,
            beams: false,
            plinth: 0.0,
            pilasters: 0,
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

    /// Into how many pieces each side of its outline is divided: one where
    /// all its sides are straight.
    fn per(&self) -> usize {
        match self.solid {
            Solid::Box { .. } | Solid::Sided { .. } => 1,
            _ => ROUND,
        }
    }

    fn bent(&self) -> bool {
        self.per() > 1
    }

    /// A corner of its outline at its foot, counted round from the left end
    /// of its front; any whole number, round and round.
    fn corner(&self, k: isize) -> DVec3 {
        let (sides, per) = (self.sides() as isize, self.per() as isize);
        let k = k.rem_euclid(sides * per);
        let (side, t) = (k / per, (k % per) as f64 / per as f64);
        let on = |turn: f64, r: f64| DVec3::new(turn.sin() * r, 0.0, turn.cos() * r);
        // Round its whole round, a quarter to each side.
        let about = (k as f64 / per as f64 - 0.5) / 4.0 * TAU;
        match self.solid {
            Solid::Box { wide, deep } => {
                let (w, d) = (0.5 * wide, 0.5 * deep);
                [
                    DVec3::new(-w, 0.0, d),
                    DVec3::new(w, 0.0, d),
                    DVec3::new(w, 0.0, -d),
                    DVec3::new(-w, 0.0, -d),
                ][side as usize]
            }
            Solid::Round { wide } => on(about, 0.5 * wide),
            Solid::Sided { wide, .. } => on((k as f64 - 0.5) / sides as f64 * TAU, 0.5 * wide),
            Solid::Oval { wide, deep } => {
                DVec3::new(about.sin() * 0.5 * wide, 0.0, about.cos() * 0.5 * deep)
            }
            Solid::Stadium { wide, deep } => {
                // Straight along its longer way, a half round at either end.
                let r = 0.5 * wide.min(deep);
                let a = 0.5 * (wide - deep).abs();
                if wide >= deep {
                    match side {
                        0 => DVec3::new(-a + 2.0 * a * t, 0.0, r),
                        1 => DVec3::X * a + on(PI * t, r),
                        2 => DVec3::new(a - 2.0 * a * t, 0.0, -r),
                        _ => -DVec3::X * a + on(PI + PI * t, r),
                    }
                } else {
                    match side {
                        0 => DVec3::Z * a + on(-FRAC_PI_2 + PI * t, r),
                        1 => DVec3::new(r, 0.0, a - 2.0 * a * t),
                        2 => -DVec3::Z * a + on(FRAC_PI_2 + PI * t, r),
                        _ => DVec3::new(-r, 0.0, -a + 2.0 * a * t),
                    }
                }
            }
            Solid::Half { wide } => {
                let r = 0.5 * wide;
                // About the middle of its own ground, not of the round it
                // is half of.
                let back = DVec3::Z * (4.0 * r / (3.0 * PI));
                let third = FRAC_PI_3;
                match side {
                    0 => on(-0.5 * third + third * t, r) - back,
                    1 => on(0.5 * third + third * t, r) - back,
                    2 => DVec3::new(r - 2.0 * r * t, 0.0, 0.0) - back,
                    _ => on(-FRAC_PI_2 + third * t, r) - back,
                }
            }
            Solid::Arc { wide, thick, sweep } => {
                let outer = 0.5 * wide;
                let inner = (outer - thick).max(0.05 * outer);
                let half = 0.5 * sweep.clamp(10.0, 330.0).to_radians();
                // About the middle of the wing itself.
                let back = DVec3::Z * 0.5 * (outer + inner);
                match side {
                    0 => on(-half + 2.0 * half * t, outer) - back,
                    1 => on(half, outer).lerp(on(half, inner), t) - back,
                    2 => on(half - 2.0 * half * t, inner) - back,
                    _ => on(-half, inner).lerp(on(-half, outer), t) - back,
                }
            }
        }
    }

    /// Metres across each of its sides at its foot.
    fn across(&self, side: usize) -> f64 {
        let per = self.per();
        (0..per)
            .map(|j| {
                let k = (side * per + j) as isize;
                (self.corner(k + 1) - self.corner(k)).length()
            })
            .sum()
    }

    /// The shortest way through its middle.
    fn narrow(&self) -> f64 {
        match self.solid {
            Solid::Box { wide, deep }
            | Solid::Oval { wide, deep }
            | Solid::Stadium { wide, deep } => wide.min(deep),
            Solid::Round { wide } => wide,
            Solid::Sided { wide, .. } => wide * (PI / self.sides() as f64).cos(),
            Solid::Half { wide } => 0.5 * wide,
            Solid::Arc { wide, thick, .. } => thick.min(0.475 * wide),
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
    /// the number of its sides, a whole number at each end of a side; `h`
    /// is the height over its foot; `out` moves it so many metres outward.
    /// With it, the way that leads level outward there.
    fn wall(&self, u: f64, h: f64, out: f64) -> (DVec3, DVec3) {
        let t = (h / self.high).clamp(0.0, 1.0);
        // A bent wing has no middle to draw in towards.
        let narrows = if matches!(self.solid, Solid::Arc { .. }) {
            1.0
        } else {
            self.form.width(t) * (1.0 - self.lean * t)
        };
        let total = self.sides() * self.per();
        let x = (u * self.per() as f64).clamp(0.0, total as f64);
        let k = (x.floor() as usize).min(total - 1);
        let t = x - k as f64;
        let at = |i: isize| self.corner(k as isize + i);
        let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
        // Outward from a stretch of the outline, which runs with the wall
        // on its right.
        let facing = |p: DVec3, q: DVec3| {
            let e = q - p;
            DVec3::new(-e.z, 0.0, e.x).normalize_or_zero()
        };
        let (before, here, after) = (facing(a, b), facing(b, c), facing(c, d));
        // At a corner the step outward goes out on both its sides.
        let mitre = |m: DVec3, n: DVec3| (m + n) / (1.0 + m.dot(n)).max(0.3);
        let step = mitre(before, here).lerp(mitre(here, after), t);
        (b.lerp(c, t) * narrows + step * out + DVec3::Y * h, here)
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
            Kind::Arch | Kind::Niche => straight + (0.25 * w * w - off * off).max(0.0).sqrt(),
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
            Kind::Arch | Kind::Niche => top - 0.5 * o.wide,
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
    /// From 0 to 1: how far plants have taken the body it belongs to.
    pub grown: f32,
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
    /// A door's is at the foot; a window's is its sill, to be climbed to.
    pub kind: Kind,
}

/// What a line of sight, or a walker, meets first.
#[derive(Clone, Copy, Debug)]
pub struct Met {
    /// Metres along the line.
    pub far: f64,
    pub at: DVec3,
    /// Outward from what was met.
    pub normal: DVec3,
    pub stuff: Stuff,
    /// Whether it is the dark back of an opening: as far as an outside
    /// without an inside lets one go.
    pub inside: bool,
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

    /// What a line from a place, going one way, meets first within so many
    /// metres. The faces themselves are what is solid: an opening is a
    /// real gap in them, so what passes it is not stopped until the back
    /// of its recess.
    pub fn meets(&self, from: DVec3, way: DVec3, within: f64) -> Option<Met> {
        let way = way.normalize_or_zero();
        let mut first: Option<Met> = None;
        for f in &self.faces {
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
            let far = e2.dot(q) / det;
            if u >= 0.0
                && v >= 0.0
                && u + v <= 1.0
                && far > 1.0e-6
                && far <= within
                && first.is_none_or(|m| far < m.far)
            {
                first = Some(Met {
                    far,
                    at: from + way * far,
                    normal: f.normal,
                    stuff: f.stuff,
                    inside: f.dark > 0.9,
                });
            }
        }
        first
    }

    /// Whether something as thick as a walker can go from one place to
    /// another in a straight line without meeting a face.
    pub fn lets_pass(&self, from: DVec3, to: DVec3, thick: f64) -> bool {
        let way = to - from;
        let far = way.length();
        let side = DVec3::Y.cross(way).normalize_or_zero() * 0.5 * thick;
        [DVec3::ZERO, side, -side]
            .iter()
            .all(|off| self.meets(from + *off, way, far).is_none())
    }

    /// The height of what is stood on at a place, looking down from a
    /// height: a floor, a top, a step.
    pub fn floor(&self, x: f64, z: f64, from: f64) -> Option<f64> {
        self.meets(DVec3::new(x, from, z), -DVec3::Y, from + 1.0e3)
            .map(|m| m.at.y)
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
            grown: 0.0,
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
            if let Stands::On(under) = b.stands
                && self.bodies.get(under).is_some_and(|u| u.broken > 0.0)
            {
                faults.push(format!(
                    "{name}: it stands on a body whose top is broken off."
                ));
            }
            if b.columns && !matches!(b.wall, Stuff::Stone | Stuff::Timber) {
                faults.push(format!("{name}: no columns are made of {}.", b.wall.name()));
            }
            let (pitch, domed) = match b.top {
                Top::Flat { .. } => (0.0, false),
                Top::Ridge { pitch } | Top::Hip { pitch } | Top::Shed { pitch } => (pitch, false),
                Top::Raised { crown, pitch } if crown.pitched() => (pitch, false),
                // Their lowest slope is steep.
                Top::Raised {
                    crown: Crown::Mansard | Crown::Tiered,
                    ..
                } => (48.0, false),
                Top::Vault => (90.0, true),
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
            if body.broken > 0.0 {
                broken(body, i, &mut own);
            }
            // From its own frame to the building's.
            let (s, c) = body.turn.to_radians().sin_cos();
            let foot = self.foot(i);
            let turned = |v: DVec3| DVec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
            let placed = |p: DVec3| turned(p) + DVec3::new(body.place[0], foot, body.place[1]);
            shape.faces.extend(own.faces.iter().map(|f| Face {
                corners: f.corners.map(placed),
                normal: turned(f.normal),
                grown: body.growth.clamp(0.0, 1.0) as f32,
                ..*f
            }));
            shape.holes.extend(own.holes.iter().map(|h| Hole {
                foot: placed(h.foot),
                out: turned(h.out),
                ..*h
            }));
            if body.broken > 0.0 && body.wall != Stuff::Lattice {
                // What stands on another drops its stones round the one
                // that carries it.
                let mut under = i;
                while let Stands::On(k) = self.bodies[under].stands {
                    if k >= under {
                        break;
                    }
                    under = k;
                }
                let half = 0.5 * self.bodies[under].narrow().max(body.narrow());
                fallen(
                    body,
                    i,
                    half,
                    DVec3::new(body.place[0], 0.0, body.place[1]),
                    &mut shape,
                );
            }
        }
        shape
    }

    /// The same building come down by so much, from 0 to 1: what stands
    /// highest goes first and altogether, what carried it is left broken
    /// off, and plants take what is left. The same seed, the same ruin.
    pub fn ruined(&self, by: f64, seed: u64) -> Building {
        let by = by.clamp(0.0, 1.0);
        if by == 0.0 {
            return self.clone();
        }
        let mut c = Chance(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ 0x0dd);
        let mut bodies = self.bodies.clone();
        // Bodies that stand on others go, from the last, as the ruin grows.
        loop {
            let carried = bodies
                .iter()
                .filter(|b| matches!(b.stands, Stands::On(_)))
                .count();
            let last = bodies.len() - 1;
            let on_top = !bodies.iter().any(|b| b.stands == Stands::On(last));
            let goes = carried > 0
                && on_top
                && matches!(bodies[last].stands, Stands::On(_))
                && c.yes(by * 1.3);
            if !goes {
                break;
            }
            bodies.pop();
        }
        let n = bodies.len();
        for i in 0..n {
            let carries = bodies.iter().any(|b| b.stands == Stands::On(i));
            let b = &mut bodies[i];
            b.growth = (b.growth + by * c.between(0.2, 0.7)).min(0.85);
            if !carries {
                b.broken = (by * c.between(0.6, 1.2)).clamp(0.05, 1.0);
                b.finial = 0.0;
            }
        }
        Building { bodies }
    }
}

/// The part of a triangle on the near side of a plane (`n . p <= d`), as
/// triangles, and the edge the plane cut it along.
fn below(t: [DVec3; 3], n: DVec3, d: f64) -> (Vec<[DVec3; 3]>, Option<[DVec3; 2]>) {
    let over = t.map(|p| n.dot(p) - d);
    let inside: Vec<usize> = (0..3).filter(|&k| over[k] <= 0.0).collect();
    let cut = |a: usize, b: usize| t[a] + (t[b] - t[a]) * (over[a] / (over[a] - over[b]));
    match inside.len() {
        3 => (vec![t], None),
        0 => (Vec::new(), None),
        1 => {
            let a = inside[0];
            let (b, c) = ((a + 1) % 3, (a + 2) % 3);
            let (p, q) = (cut(a, b), cut(a, c));
            (vec![[t[a], p, q]], Some([p, q]))
        }
        _ => {
            // The one corner beyond the plane is cut off.
            let a = (0..3).find(|k| !inside.contains(k)).unwrap_or(0);
            let (b, c) = ((a + 1) % 3, (a + 2) % 3);
            let (p, q) = (cut(b, a), cut(c, a));
            (vec![[t[b], t[c], q], [t[b], q, p]], Some([p, q]))
        }
    }
}

/// The planes a broken body's top is broken off along, in its own frame:
/// what is under all of them still stands.
fn breaks(body: &Body, which: usize, top: f64) -> Vec<(DVec3, f64)> {
    let by = body.broken.clamp(0.0, 1.0);
    let mut c = Chance(
        (which as u64 + 1).wrapping_mul(0x517c_c1b7_2722_0a95)
            ^ body.high.to_bits()
            ^ body.narrow().to_bits().rotate_left(17),
    );
    let half = 0.5 * body.narrow();
    // The middle of the break comes down with the ruin; a wall is never
    // broken off lower than a pace above its foot.
    let middle = (top * (1.0 - by)).max(0.9).min(0.85 * top);
    let turn = c.between(0.0, TAU);
    let level = (DVec3::Y, middle + 0.5 * (top - middle));
    (0..3)
        .map(|k| {
            let way = turn + TAU * (k as f64 / 3.0) + c.between(-0.5, 0.5);
            // How steeply it slants: a break runs down across the body.
            let slant = c.between(0.25, 1.1) * (0.3 + by) * (top / (2.0 * half)).min(2.0);
            let n = DVec3::new(-slant * way.cos(), 1.0, -slant * way.sin());
            let through = DVec3::new(
                half * c.between(-0.5, 0.5),
                middle + half * slant * c.between(0.0, 0.6),
                half * c.between(-0.5, 0.5),
            );
            (n, n.dot(through))
        })
        .chain([level])
        .collect()
}

/// Breaks a body's top off: what is above the break is gone, the wall
/// shows its thickness where it was broken, and inside is a floor of what
/// fell in.
fn broken(body: &Body, which: usize, shape: &mut Shape) {
    let top = shape
        .faces
        .iter()
        .flat_map(|f| f.corners)
        .fold(body.high, |m, p| m.max(p.y));
    let planes = breaks(body, which, top);
    let thick = body.thick();
    let mut faces = Vec::with_capacity(shape.faces.len());
    let mut caps = Shape::default();
    for face in &shape.faces {
        let mut parts = vec![face.corners];
        for &(n, d) in &planes {
            let mut next = Vec::new();
            for part in parts {
                let (kept, edge) = below(part, n, d);
                next.extend(kept);
                // Where an upright piece of the wall was cut, its
                // thickness shows, level, running inward.
                if let Some([p, q]) = edge
                    && face.normal.y.abs() < 0.5
                    && face.stuff == body.wall
                    && face.dark == 0.0
                {
                    let inward =
                        -DVec3::new(face.normal.x, 0.0, face.normal.z).normalize_or_zero() * thick;
                    caps.four([p, q, q + inward, p + inward], DVec3::Y, body.wall, 0.0);
                }
            }
            parts = next;
        }
        faces.extend(parts.into_iter().map(|corners| Face { corners, ..*face }));
    }
    // The caps too end where another break runs lower.
    for cap in &caps.faces {
        let mut parts = vec![cap.corners];
        for &(n, d) in &planes {
            parts = parts
                .into_iter()
                .flat_map(|p| below(p, n, d + 1.0e-6).0)
                .collect();
        }
        faces.extend(parts.into_iter().map(|corners| Face { corners, ..*cap }));
    }
    // The inside of the wall, and what fell in lying on the floor.
    if !body.columns {
        let ring = outline(body, -body.steps_out() - thick);
        let middle = ring.iter().sum::<DVec3>() / ring.len() as f64;
        let lowest = faces
            .iter()
            .filter(|f| f.stuff == body.wall && f.normal.y.abs() < 0.5)
            .flat_map(|f| f.corners)
            .fold(0.0_f64, |m, p| m.max(p.y));
        let floor = (0.35 * lowest).min(1.2);
        let mut inner = Shape::default();
        let at = |p: DVec3, y: f64| DVec3::new(p.x, y, p.z);
        for (k, &a) in ring.iter().enumerate() {
            let b = ring[(k + 1) % ring.len()];
            let inward = middle - 0.5 * (a + b);
            inner.four(
                [at(a, floor), at(b, floor), at(b, top), at(a, top)],
                DVec3::new(inward.x, 0.0, inward.z),
                body.wall,
                0.35,
            );
            inner.three(
                [at(a, floor), at(b, floor), at(middle, floor)],
                DVec3::Y,
                body.wall,
                0.2,
            );
        }
        for face in &inner.faces {
            let mut parts = vec![face.corners];
            for &(n, d) in &planes {
                parts = parts.into_iter().flat_map(|p| below(p, n, d).0).collect();
            }
            faces.extend(parts.into_iter().map(|corners| Face { corners, ..*face }));
        }
    }
    shape.faces = faces;
    // An opening whose threshold is gone lets no one through.
    shape.holes.retain(|h| {
        planes
            .iter()
            .all(|&(n, d)| n.dot(h.foot + DVec3::Y * 0.5 * h.high) <= d)
    });
}

/// The stones of a broken body, lying on the ground round its foot.
fn fallen(body: &Body, which: usize, half: f64, at: DVec3, shape: &mut Shape) {
    let mut c =
        Chance((which as u64 + 7).wrapping_mul(0x2f0b_3a9d_1c44_e5ab) ^ body.high.to_bits());
    let many = (4.0 + 22.0 * body.broken * (body.high / 6.0).min(2.0)) as usize;
    for _ in 0..many {
        let way = c.between(0.0, TAU);
        let far =
            half * c.between(1.15, 1.5) + c.between(0.0, 1.0).powi(2) * (2.0 + 0.5 * body.high);
        let size = c.between(0.25, 0.75) * if c.yes(0.12) { 1.8 } else { 1.0 };
        let (long, flat) = (size * c.between(1.0, 1.9), size * c.between(0.5, 0.9));
        let turn = c.between(0.0, TAU);
        let (s, k) = turn.sin_cos();
        let middle = at + DVec3::new(far * way.cos(), 0.0, far * way.sin());
        let corner = |x: f64, z: f64| middle + DVec3::new(x * k + z * s, 0.0, -x * s + z * k);
        let ring = [
            corner(-0.5 * long, -0.5 * size),
            corner(0.5 * long, -0.5 * size),
            corner(0.5 * long, 0.5 * size),
            corner(-0.5 * long, 0.5 * size),
        ];
        let before = shape.faces.len();
        shape.block(&ring, -0.1, flat, body.wall);
        for face in &mut shape.faces[before..] {
            face.grown = (0.5 * body.growth) as f32;
        }
    }
}

/// The places round a body's wall at which it is divided: its corners, the
/// edges of its openings, and for what is round, steps between.
fn divided(body: &Body) -> Vec<f64> {
    let mut at = Vec::new();
    let sides = body.sides();
    for side in 0..sides {
        let steps = body.per();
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
    // How far in an opening goes, and how dark it is in there: a niche is
    // a shallow hollow in the light.
    let hollow = |o: &Opening| {
        if o.kind == Kind::Niche {
            (0.35_f64.min(0.8 * body.thick()), 0.22)
        } else {
            (body.thick() + RECESS, 1.0)
        }
    };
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
        let (deep, dim) = hollow(o);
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
            0.6 * dim,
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
            0.5 * dim,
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
            dim,
        );
    }
    for o in &body.openings {
        let (deep, dim) = hollow(o);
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
                0.8 * dim,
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
        }
        // A window lets one through as a door does, from its sill.
        if o.kind != Kind::Niche {
            shape.holes.push(Hole {
                foot: body.wall(0.5 * (from + to), o.sill, 0.0).0,
                out,
                wide: o.wide,
                high: o.high,
                kind: o.kind,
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
        kind: Kind::Door,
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
    if body.beams {
        // Beam ends some 0.8 m apart, a hand under the top.
        for side in 0..body.sides() {
            let count = ((body.across(side) / 0.8).round() as usize).max(1);
            for k in 0..count {
                let u = side as f64 + (k as f64 + 0.5) / count as f64;
                let h = body.high - 0.45;
                shape.beam(
                    body.wall(u, h, -0.05).0,
                    body.wall(u, h, 0.42).0,
                    0.16,
                    Stuff::Timber,
                );
            }
        }
    }
    let sloping = !matches!(body.top, Top::Flat { .. } | Top::Vault);
    if body.braces && sloping {
        // A strut from the wall out to the eaves, a pace and a half apart.
        let (share, least, _) = body.roof.eaves();
        let reach = (share * 0.5 * body.narrow()).max(least) + body.steps_out();
        for side in 0..body.sides() {
            let count = ((body.across(side) / 1.5).round() as usize).max(1);
            for k in 0..=count {
                let u = (side as f64 + k as f64 / count as f64).min(body.sides() as f64 - 1.0e-6);
                shape.beam(
                    body.wall(u, body.high - 1.1 * reach - 0.2, 0.0).0,
                    body.wall(u, body.high - 0.12, 0.9 * reach).0,
                    0.11,
                    Stuff::Timber,
                );
            }
        }
    }
    let plinth = body.plinth.clamp(0.0, 0.5 * body.high);
    if plinth > 0.0 {
        band(0.0, plinth, 0.16, shape);
    }
    // Strips up the wall from the foot to under the top, where no opening
    // is in their way.
    let under = body.high
        - if body.steps_out() > 0.0 {
            RING.1.max(0.06 * body.high).min(0.4 * body.high)
        } else {
            0.0
        };
    for side in 0..body.sides() {
        let count = body.pilasters.min(12);
        let half = (0.28 / body.across(side)).min(0.2);
        for k in 0..count {
            let middle = side as f64 + (k as f64 + 0.5) / count as f64;
            let u = [middle - half, middle + half];
            let blocked = body.openings.iter().any(|o| {
                let (from, to) = body.span(o);
                !body.columns && u[0] < to && u[1] > from
            });
            if blocked {
                continue;
            }
            let proud = 0.18;
            piece(body, u, [plinth; 2], [under; 2], proud, shape);
            let along = (body.wall(u[1], 0.0, 0.0).0 - body.wall(u[0], 0.0, 0.0).0).normalize();
            for (at, facing) in [(u[0], -1.0), (u[1], 1.0)] {
                let p = |h: f64, o: f64| body.wall(at, h, o).0;
                shape.four(
                    [
                        p(plinth, 0.0),
                        p(plinth, proud),
                        p(under, proud),
                        p(under, 0.0),
                    ],
                    along * facing,
                    body.wall,
                    0.0,
                );
            }
        }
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

/// What closes an outline at the body's height. A bent wing's is laid in
/// strips from its outer face to its inner, raised so many metres along
/// its middle line; any other is level.
fn cover(body: &Body, rim: &[DVec3], rise: f64, shape: &mut Shape) {
    let n = rim.len();
    if !matches!(body.solid, Solid::Arc { .. }) {
        let middle = DVec3::Y * body.high;
        for (i, &a) in rim.iter().enumerate() {
            shape.three([a, rim[(i + 1) % n], middle], DVec3::Y, body.roof, 0.0);
        }
        return;
    }
    let per = body.per();
    let outer = |i: usize| rim[i];
    let inner = |i: usize| rim[(3 * per - i) % n];
    let ridge = |i: usize| 0.5 * (outer(i) + inner(i)) + DVec3::Y * rise;
    for i in 0..per {
        let out = outer(i) + outer(i + 1) - inner(i) - inner(i + 1);
        let out = DVec3::new(out.x, 0.0, out.z).normalize_or_zero();
        shape.four(
            [outer(i), outer(i + 1), ridge(i + 1), ridge(i)],
            DVec3::Y + out * 0.01,
            body.roof,
            0.0,
        );
        shape.four(
            [ridge(i), ridge(i + 1), inner(i + 1), inner(i)],
            DVec3::Y - out * 0.01,
            body.roof,
            0.0,
        );
    }
    if rise > 0.0 {
        // A gable at either end.
        for (i, beside) in [(0, 1), (per, per - 1)] {
            let away = ridge(i) - ridge(beside);
            shape.three([outer(i), inner(i), ridge(i)], away, body.wall, 0.0);
        }
    }
}

/// The outline of a body's top, so many metres further out than its wall.
fn outline(body: &Body, out: f64) -> Vec<DVec3> {
    let per = body.per();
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
            cover(body, &rim, 0.0, shape);
            if wall <= 0.0 {
                return;
            }
            // The low wall round it, in pieces about a metre long; with
            // teeth, every other piece stands half as high.
            let n = rim.len();
            let within = outline(body, -0.3);
            for i in 0..n {
                let (a, b) = (rim[i], rim[(i + 1) % n]);
                let (ia, ib) = (within[i], within[(i + 1) % n]);
                let pieces = if body.bent() {
                    1
                } else {
                    (((b - a).length() / 1.0).round() as usize).max(1) | 1
                };
                for k in 0..pieces {
                    let (p, q) = (
                        a.lerp(b, k as f64 / pieces as f64),
                        a.lerp(b, (k + 1) as f64 / pieces as f64),
                    );
                    let low = teeth && (if body.bent() { i } else { k }) % 2 == 1;
                    let tall = if low { 0.5 * wall } else { wall };
                    let inner = |k: usize| ia.lerp(ib, k as f64 / pieces as f64);
                    shape.block(
                        &[p, q, inner(k + 1), inner(k)],
                        body.high,
                        body.high + tall,
                        body.wall,
                    );
                }
            }
        }
        Top::Ridge { pitch }
        | Top::Hip { pitch }
        | Top::Shed { pitch }
        | Top::Raised { pitch, .. }
            if matches!(body.solid, Solid::Arc { .. }) =>
        {
            // A bent wing has a ridge along its bend, whatever is asked.
            let rise = 0.5 * body.narrow() * pitch.clamp(5.0, 70.0).to_radians().tan();
            cover(body, &rim, rise, shape);
        }
        Top::Vault => {
            // Half a barrel along the longer side; a bent wing's follows
            // its bend, and what is neither is covered level.
            let Solid::Box { wide, deep } = body.solid else {
                let rise = if matches!(body.solid, Solid::Arc { .. }) {
                    0.5 * body.narrow()
                } else {
                    0.0
                };
                cover(body, &rim, rise, shape);
                return;
            };
            let along_x = wide >= deep;
            let (axis, across) = if along_x {
                (DVec3::X, DVec3::Z)
            } else {
                (DVec3::Z, DVec3::X)
            };
            let long = rim.iter().map(|p| p.dot(axis)).fold(0.0, f64::max);
            let r = rim.iter().map(|p| p.dot(across)).fold(0.0, f64::max);
            let steps = 12;
            let at = |end: f64, k: usize| {
                let a = PI * k as f64 / steps as f64;
                middle + axis * end * long - across * a.cos() * r + DVec3::Y * a.sin() * r
            };
            for k in 0..steps {
                let away = at(0.0, k) + at(0.0, k + 1) - 2.0 * middle;
                shape.four(
                    [at(-1.0, k), at(1.0, k), at(1.0, k + 1), at(-1.0, k + 1)],
                    away,
                    body.roof,
                    0.0,
                );
                for end in [-1.0, 1.0] {
                    shape.three(
                        [at(end, k), at(end, k + 1), middle + axis * end * long],
                        axis * end,
                        body.wall,
                        0.0,
                    );
                }
            }
        }
        Top::Shed { pitch } if matches!(body.solid, Solid::Box { .. }) => {
            // Low at the front, high at the back; the walls go up to it.
            let (out, drop) = eaves(shape, 0.0);
            let _ = drop;
            let rise = 2.0 * rim[0].z.abs() * pitch.to_radians().tan();
            let up = DVec3::Y * rise;
            let slope = up + DVec3::Y * reach * pitch.to_radians().tan();
            shape.four(
                [out[0], out[1], out[2] + slope, out[3] + slope],
                DVec3::Y,
                body.roof,
                0.0,
            );
            shape.four(
                [rim[2], rim[3], rim[3] + up, rim[2] + up],
                -DVec3::Z,
                body.wall,
                0.0,
            );
            shape.three([rim[1], rim[2], rim[2] + up], DVec3::X, body.wall, 0.0);
            shape.three([rim[0], rim[3], rim[3] + up], -DVec3::X, body.wall, 0.0);
        }
        Top::Ridge { pitch } | Top::Hip { pitch } if matches!(body.solid, Solid::Box { .. }) => {
            let hip = matches!(body.top, Top::Hip { .. });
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
                if k % 2 == first && hip {
                    // A slope at the end, up to where the ridge begins.
                    let sign = level(0.5 * (a + b)).dot(axis).signum();
                    shape.three(
                        [a, b, ridge(sign, -narrow)],
                        axis * sign + DVec3::Y,
                        body.roof,
                        0.0,
                    );
                } else if k % 2 == first {
                    // A gable: the wall goes on up to the ridge.
                    let sign = level(0.5 * (wa + wb)).dot(axis).signum();
                    shape.three([wa, wb, ridge(sign, 0.0)], axis * sign, body.wall, 0.0);
                } else {
                    let reach = if hip { -narrow } else { reach };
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
        Top::Ridge { .. } | Top::Hip { .. } | Top::Shed { .. } | Top::Raised { .. } => {
            let (crown, pitch) = match body.top {
                Top::Raised { crown, pitch } => (crown, pitch),
                Top::Ridge { pitch } | Top::Hip { pitch } | Top::Shed { pitch } => {
                    (Crown::Cone, pitch)
                }
                Top::Flat { .. } | Top::Vault => return,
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
                let every = if body.bent() { ROUND / 2 } else { 1 };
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
    let posts = if body.bent() { 8 } else { sides };
    for k in 0..posts {
        let u = if body.bent() {
            (k as f64 + 0.5) * 4.0 / 8.0
        } else {
            k as f64
        };
        let p = body.wall(u, 0.0, -0.25).0;
        let post = [(-0.1, -0.1), (0.1, -0.1), (0.1, 0.1), (-0.1, 0.1)]
            .map(|(x, z)| p + DVec3::new(x, 0.0, z));
        shape.block(&post, -high, 0.0, Stuff::Timber);
        if body.braces {
            let reach = (body.deck.max(0.3)).min(0.8 * high);
            shape.beam(
                p - DVec3::Y * (reach + 0.2),
                body.wall(u, 0.0, reach - 0.1).0 - DVec3::Y * 0.2,
                0.1,
                Stuff::Timber,
            );
        }
    }
    let per = body.per();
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
    let mut sweep = 120.0;
    let (mut top, mut pitch, mut low, mut teeth) = ("flat", 45.0, 0.0, false);
    for &(key, v) in pairs {
        match (key, number(v)) {
            ("solid", _) => solid = v,
            ("top", _) => top = v,
            ("wide", Some(x)) => wide = x.clamp(0.3, 200.0),
            ("deep" | "thick", Some(x)) => deep = x.clamp(0.3, 200.0),
            ("sweep", Some(x)) => sweep = x.clamp(10.0, 330.0),
            ("sides", Some(x)) => sides = (x as usize).clamp(3, 12),
            ("high", Some(x)) => b.high = x.clamp(0.2, 400.0),
            ("turn", Some(x)) => b.turn = x,
            ("lean", Some(x)) => b.lean = x.clamp(0.0, 0.9),
            ("pitch", Some(x)) => pitch = x.clamp(0.0, 85.0),
            ("low-wall", Some(x)) => low = x.clamp(0.0, 20.0),
            ("finial", Some(x)) => b.finial = x.clamp(0.0, 50.0),
            ("deck", Some(x)) => b.deck = x.clamp(0.0, 20.0),
            ("growth", Some(x)) => b.growth = x.clamp(0.0, 1.0),
            ("broken", Some(x)) => b.broken = x.clamp(0.0, 1.0),
            ("plinth", Some(x)) => b.plinth = x.clamp(0.0, 50.0),
            ("pilasters", Some(x)) => b.pilasters = (x as usize).min(12),
            ("courses", Some(x)) => b.courses = (x as usize).min(12),
            ("teeth", _) => teeth = truth(v),
            ("braces", _) => b.braces = truth(v),
            ("beams", _) => b.beams = truth(v),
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
        "oval" => Solid::Oval { wide, deep },
        "stadium" => Solid::Stadium { wide, deep },
        "half" => Solid::Half { wide },
        "arc" => Solid::Arc {
            wide,
            thick: deep,
            sweep,
        },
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
        ("hip", _) => Top::Hip { pitch },
        ("shed", _) => Top::Shed { pitch },
        ("vault", _) => Top::Vault,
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
                Solid::Oval { wide, deep } => format!("solid=oval wide={wide} deep={deep}"),
                Solid::Stadium { wide, deep } => format!("solid=stadium wide={wide} deep={deep}"),
                Solid::Half { wide } => format!("solid=half wide={wide}"),
                Solid::Arc { wide, thick, sweep } => {
                    format!("solid=arc wide={wide} thick={thick} sweep={sweep}")
                }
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
                Top::Hip { pitch } => format!("top=hip pitch={pitch}"),
                Top::Shed { pitch } => format!("top=shed pitch={pitch}"),
                Top::Vault => "top=vault".to_string(),
                Top::Raised { crown, pitch } => format!("top={} pitch={pitch}", crown.name()),
            };
            text += &format!(
                "body {solid} high={} at={},{} turn={} {stands} lean={} form={} courses={} gallery={} columns={} wall={} {top} roof={} frame={} ribs={} finial={} deck={} rail={} growth={} plinth={} pilasters={} braces={} beams={} broken={}\n",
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
                b.growth,
                b.plinth,
                b.pilasters,
                yes(b.braces),
                yes(b.beams),
                b.broken,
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

/// A way of building: a set of parts that go well together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Keep,
    Earthen,
    Framed,
    Hall,
    Grown,
    Stilt,
    Temple,
    Marsh,
    Spire,
    Belfry,
    Prang,
    Stupa,
    Front,
}

/// Ways of building that go well together side by side: what one people,
/// or one country, would build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// Stone, timber frame, thatch and steep points: keeps and their
    /// walls, town houses, marsh villages, great churches, bell towers.
    Northern,
    /// Earth and plaster, flat tops and domes.
    Earthen,
    /// Columns under beams and gables.
    Pillared,
    /// Storeys of stone or brick one on another, each smaller, up to a
    /// bud or a bell.
    Tiered,
    /// Rounded, grown or carried on posts.
    Wild,
}

impl Family {
    pub const ALL: [Family; 5] = [
        Family::Northern,
        Family::Earthen,
        Family::Pillared,
        Family::Tiered,
        Family::Wild,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Family::Northern => "northern",
            Family::Earthen => "earthen",
            Family::Pillared => "pillared",
            Family::Tiered => "tiered",
            Family::Wild => "wild",
        }
    }

    pub fn styles(self) -> Vec<Style> {
        Style::ALL
            .into_iter()
            .filter(|s| s.family() == self)
            .collect()
    }

    /// A building put together by chance in one of this family's ways.
    pub fn sprung(self, seed: u64) -> Building {
        let styles = self.styles();
        let n = styles.len() as u64;
        Building::sprung_in(styles[(seed % n) as usize], seed / n)
    }
}

/// The parts of one way of building, by name where they are words of a
/// building's text. Parts of several sets may be mixed by hand; a building
/// put together by chance in a style takes from its own set alone.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub what: &'static str,
    pub solids: &'static [&'static str],
    pub forms: &'static [Form],
    pub tops: &'static [&'static str],
    pub openings: &'static [Kind],
    pub walls: &'static [Stuff],
    pub roofs: &'static [Stuff],
    /// What else belongs to it, in words.
    pub marks: &'static str,
}

impl Style {
    pub const ALL: [Style; 13] = [
        Style::Keep,
        Style::Earthen,
        Style::Framed,
        Style::Hall,
        Style::Grown,
        Style::Stilt,
        Style::Temple,
        Style::Marsh,
        Style::Spire,
        Style::Belfry,
        Style::Prang,
        Style::Stupa,
        Style::Front,
    ];

    pub fn family(self) -> Family {
        match self {
            Style::Keep | Style::Framed | Style::Marsh | Style::Spire | Style::Belfry => {
                Family::Northern
            }
            Style::Earthen => Family::Earthen,
            Style::Hall | Style::Front => Family::Pillared,
            Style::Temple | Style::Prang | Style::Stupa => Family::Tiered,
            Style::Grown | Style::Stilt => Family::Wild,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Style::Keep => "keep",
            Style::Earthen => "earthen",
            Style::Framed => "framed",
            Style::Hall => "hall",
            Style::Grown => "grown",
            Style::Stilt => "stilt",
            Style::Temple => "temple",
            Style::Marsh => "marsh",
            Style::Spire => "spire",
            Style::Belfry => "belfry",
            Style::Prang => "prang",
            Style::Stupa => "stupa",
            Style::Front => "front",
        }
    }

    pub fn set(self) -> Set {
        use Kind::*;
        use Stuff::*;
        match self {
            Style::Keep => Set {
                what: "Towers and keeps of stone: tall, upright, toothed, with steep points.",
                solids: &["round", "sided", "box"],
                forms: &[Form::Straight, Form::FlaredFoot],
                tops: &["flat", "bell", "cone", "ogive", "tiered"],
                openings: &[Arch, Pointed, Window],
                walls: &[Stone],
                roofs: &[Stone, Slate, Tile, Copper],
                marks: "rings up the wall, a gallery on brackets, teeth, a foot, a spike; a narrower drum on top; a toothed wall with a gate, running to a lesser tower",
            },
            Style::Earthen => Set {
                what: "Blocks of earth: low, leaning in, flat-topped or domed, close together.",
                solids: &["box", "stadium", "oval", "round"],
                forms: &[Form::Straight],
                tops: &["flat", "vault", "low-dome", "dome", "ogive"],
                openings: &[Door, Tall, Arch, Window, Niche],
                walls: &[Plaster],
                roofs: &[Plaster],
                marks: "walls leaning in, a low wall round the top, beam ends in a row, a drum with a dome, a taller block beside",
            },
            Style::Framed => Set {
                what: "Houses of a town: stone below, a frame of timber above that juts out, steep roofs.",
                solids: &["box"],
                forms: &[Form::Straight],
                tops: &["flat", "ridge", "hip"],
                openings: &[Door, Window],
                walls: &[Stone, Brick, Framed],
                roofs: &[Stone, Tile, Slate, Thatch, Timber],
                marks: "an upper storey wider than the lower, struts under the eaves, a chimney",
            },
            Style::Hall => Set {
                what: "Halls of columns: wide, on a foot, round or bent, under a dome or a low roof.",
                solids: &["round", "box", "half", "arc"],
                forms: &[Form::Straight],
                tops: &["flat", "ridge", "hip", "dome", "low-dome", "ogive"],
                openings: &[Niche],
                walls: &[Stone],
                roofs: &[Stone, Tile, Copper],
                marks: "columns carrying a beam, a foot under all, a drum with niches under the dome",
            },
            Style::Grown => Set {
                what: "Houses that look grown: spread at the foot, rounded at the shoulder, no straight line.",
                solids: &["round", "oval"],
                forms: &[Form::Grown, Form::Shouldered, Form::Bellied],
                tops: &["flat", "dome", "ogive", "onion", "low-dome"],
                openings: &[Tall],
                walls: &[Plaster],
                roofs: &[Plaster],
                marks: "tall openings whose sides curve in, a spike, a smaller one beside, plants on it",
            },
            Style::Stilt => Set {
                what: "Huts carried high: many-sided, of lattice and timber under thatch.",
                solids: &["sided", "round"],
                forms: &[Form::Straight],
                tops: &["flat", "cone"],
                openings: &[Door],
                walls: &[Lattice, Timber, Framed],
                roofs: &[Thatch, Timber],
                marks: "posts, a floor wider than the hut with a rail, struts, ribs on the roof, a second hut near by",
            },
            Style::Temple => Set {
                what: "Storeys of stone one on another, each narrower, each with a heavy edge.",
                solids: &["box", "sided"],
                forms: &[Form::Straight],
                tops: &["flat", "tiered", "mansard", "cone"],
                openings: &[Pointed, Arch, Niche],
                walls: &[Stone],
                roofs: &[Stone],
                marks: "an edge on brackets at every storey, strips and niches on every face, a foot, a spike, much grown over",
            },
            Style::Marsh => Set {
                what: "Village houses of a wet country: stone below, frame above, deep thatch.",
                solids: &["box", "round"],
                forms: &[Form::Straight],
                tops: &["flat", "ridge", "hip", "tiered", "bell"],
                openings: &[Door, Arch, Window],
                walls: &[Stone, Plaster, Framed],
                roofs: &[Stone, Thatch],
                marks: "an upper storey that juts on struts, a round tower beside under thatch in tiers",
            },
            Style::Spire => Set {
                what: "Great churches: long and high under a steep roof, with needles.",
                solids: &["box", "sided"],
                forms: &[Form::Straight],
                tops: &["ridge", "cone"],
                openings: &[Pointed],
                walls: &[Stone],
                roofs: &[Stone, Slate, Copper],
                marks: "strips standing out between tall pointed windows, a tower with a needle, small needles at the corners",
            },
            Style::Belfry => Set {
                what: "Bell towers: square storeys, each ending in a heavy edge, a lantern on top.",
                solids: &["box", "sided"],
                forms: &[Form::Straight],
                tops: &["flat", "dome", "ogive"],
                openings: &[Arch],
                walls: &[Stone],
                roofs: &[Stone, Copper],
                marks: "an edge on brackets at every storey, arches in threes, an eight-sided lantern under a dome",
            },
            Style::Prang => Set {
                what: "Sanctuary towers: square, on a high foot, in storeys that grow smaller up to a bud.",
                solids: &["box"],
                forms: &[Form::Straight],
                tops: &["flat", "ogive", "low-dome"],
                openings: &[Door, Niche],
                walls: &[Stone],
                roofs: &[Stone],
                marks: "a door on one side and blind doors on the others, an edge on brackets at every storey, strips at the corners, a spike",
            },
            Style::Stupa => Set {
                what: "Solid towers of brick and plaster: a wide terrace, a square body with a niche on each side, eight-sided rings, a bell and a long spike.",
                solids: &["box", "sided"],
                forms: &[Form::Straight],
                tops: &["flat", "bell", "dome"],
                openings: &[Niche],
                walls: &[Brick, Plaster],
                roofs: &[Stone, Plaster],
                marks: "nothing to go into; strips beside the niches; rings up the wall",
            },
            Style::Front => Set {
                what: "Great fronts of columns: a deep porch on a foot, and over it a round of columns under a low point.",
                solids: &["box", "round"],
                forms: &[Form::Straight],
                tops: &["flat", "ridge", "cone", "low-dome"],
                openings: &[],
                walls: &[Stone],
                roofs: &[Stone],
                marks: "columns carrying a beam, a low gable, an urn on the point",
            },
        }
    }
}

/// The same outline, so many times as large.
fn scaled(solid: Solid, by: f64) -> Solid {
    match solid {
        Solid::Box { wide, deep } => Solid::Box {
            wide: wide * by,
            deep: deep * by,
        },
        Solid::Round { wide } => Solid::Round { wide: wide * by },
        Solid::Sided { wide, sides } => Solid::Sided {
            wide: wide * by,
            sides,
        },
        Solid::Oval { wide, deep } => Solid::Oval {
            wide: wide * by,
            deep: deep * by,
        },
        Solid::Stadium { wide, deep } => Solid::Stadium {
            wide: wide * by,
            deep: deep * by,
        },
        Solid::Half { wide } => Solid::Half { wide: wide * by },
        Solid::Arc { wide, thick, sweep } => Solid::Arc {
            wide: wide * by,
            thick: thick * by,
            sweep,
        },
    }
}

/// Puts an opening on a body, made to fit its wall; one that would not
/// fit at all is left out.
fn open(body: &mut Body, kind: Kind, side: usize, along: f64, wide: f64, high: f64, sill: f64) {
    if side >= body.sides() {
        return;
    }
    let wide = wide.min(0.8 * body.across(side));
    let high = high.min(body.high - sill - 0.25);
    if wide >= 0.3 && high >= 0.4 {
        body.openings.push(Opening {
            kind,
            side,
            along,
            wide,
            high,
            sill,
        });
    }
}

/// A building is put together of segments: a ground storey, then as many
/// storeys as it has, each a segment of its own that slots in on the one
/// under it, and last a roof. A building with no further storey simply
/// has one of the roofs on its ground storey. Every way of building has
/// its own ground storeys, storeys and roofs; they may be mixed.
impl Style {
    /// The fewest and the most storeys above the ground one that this way
    /// builds of itself.
    pub fn storeys(self) -> (usize, usize) {
        match self {
            Style::Keep
            | Style::Earthen
            | Style::Hall
            | Style::Grown
            | Style::Stilt
            | Style::Front => (0, 1),
            Style::Framed | Style::Spire => (0, 2),
            Style::Marsh => (1, 1),
            Style::Temple => (1, 3),
            Style::Belfry => (1, 4),
            Style::Prang => (3, 5),
            Style::Stupa => (2, 4),
        }
    }

    /// A ground storey of this way, flat on top until something is put on it.
    fn ground(self, c: &mut Chance) -> Body {
        match self {
            Style::Keep => {
                let wide = c.between(4.0, 9.0);
                let deep = wide * c.between(0.8, 1.0);
                let solid = c.one_of(&[
                    Solid::Round { wide },
                    Solid::Round { wide },
                    Solid::Sided { wide, sides: 6 },
                    Solid::Sided { wide, sides: 8 },
                    Solid::Box { wide, deep },
                ]);
                let high = wide * c.between(1.2, 2.4);
                let mut b = Body {
                    form: c.one_of(&[Form::Straight, Form::FlaredFoot]),
                    courses: (c.next() * 4.0) as usize,
                    plinth: if c.yes(0.4) { c.between(0.4, 1.0) } else { 0.0 },
                    frame: Stuff::Stone,
                    ..Body::new(solid, high)
                };
                open(
                    &mut b,
                    c.one_of(&[Kind::Arch, Kind::Pointed]),
                    0,
                    0.5,
                    c.between(1.1, 1.6),
                    c.between(2.3, 3.0),
                    0.0,
                );
                let sides = b.sides();
                for k in 0..((high - 4.0) / 3.2).max(0.0) as usize {
                    let side = (c.next() * sides as f64) as usize % sides;
                    open(
                        &mut b,
                        Kind::Window,
                        side,
                        c.between(0.3, 0.7),
                        0.7,
                        1.2,
                        4.2 + 3.2 * k as f64,
                    );
                }
                b
            }
            Style::Earthen => {
                let (wide, deep) = (c.between(5.0, 9.0), c.between(4.5, 8.0));
                let solid = c.one_of(&[
                    Solid::Box { wide, deep },
                    Solid::Box { wide, deep },
                    Solid::Stadium {
                        wide: wide.max(deep + 1.5),
                        deep,
                    },
                    Solid::Oval { wide, deep },
                    Solid::Round { wide },
                ]);
                let mut b = Body {
                    wall: Stuff::Plaster,
                    roof: Stuff::Plaster,
                    lean: c.between(0.04, 0.1),
                    beams: c.yes(0.7),
                    ..Body::new(solid, c.between(3.0, 4.6))
                };
                open(
                    &mut b,
                    c.one_of(&[Kind::Door, Kind::Tall, Kind::Arch]),
                    0,
                    c.between(0.35, 0.65),
                    1.0,
                    2.1,
                    0.0,
                );
                open(
                    &mut b,
                    c.one_of(&[Kind::Window, Kind::Niche]),
                    2,
                    c.between(0.3, 0.7),
                    0.6,
                    0.9,
                    1.4,
                );
                b
            }
            Style::Framed | Style::Marsh => {
                let (wide, deep) = (c.between(4.8, 9.0), c.between(4.0, 6.0));
                let wall = if self == Style::Marsh {
                    c.one_of(&[Stuff::Stone, Stuff::Stone, Stuff::Plaster])
                } else {
                    c.one_of(&[Stuff::Stone, Stuff::Stone, Stuff::Brick, Stuff::Framed])
                };
                let mut b = Body {
                    wall,
                    ..Body::new(Solid::Box { wide, deep }, c.between(2.6, 3.2))
                };
                let door = if self == Style::Marsh {
                    c.one_of(&[Kind::Arch, Kind::Door])
                } else {
                    Kind::Door
                };
                open(&mut b, door, 0, c.between(0.3, 0.7), 1.05, 2.05, 0.0);
                for side in [1, 2, 3] {
                    open(
                        &mut b,
                        Kind::Window,
                        side,
                        c.between(0.3, 0.7),
                        0.8,
                        1.0,
                        1.0,
                    );
                }
                b
            }
            Style::Hall => {
                let wide = c.between(7.0, 13.0);
                let solid = c.one_of(&[
                    Solid::Round { wide },
                    Solid::Box {
                        wide: wide * 1.3,
                        deep: wide * 0.7,
                    },
                    Solid::Half { wide: wide * 1.2 },
                ]);
                Body {
                    columns: true,
                    plinth: c.between(0.4, 0.9),
                    frame: Stuff::Stone,
                    ..Body::new(solid, c.between(4.0, 6.0))
                }
            }
            Style::Grown => {
                let wide = c.between(4.5, 7.5);
                let solid = if c.yes(0.6) {
                    Solid::Round { wide }
                } else {
                    Solid::Oval {
                        wide: wide * 1.25,
                        deep: wide,
                    }
                };
                let mut b = Body {
                    wall: Stuff::Plaster,
                    roof: Stuff::Plaster,
                    form: c.one_of(&[Form::Grown, Form::Shouldered, Form::Bellied]),
                    growth: c.between(0.0, 0.5),
                    ..Body::new(solid, c.between(4.0, 6.5))
                };
                open(&mut b, Kind::Tall, 0, 0.5, 1.2, 2.6, 0.0);
                b
            }
            Style::Stilt => {
                let wide = c.between(3.8, 6.0);
                let solid = c.one_of(&[
                    Solid::Sided { wide, sides: 6 },
                    Solid::Sided { wide, sides: 8 },
                    Solid::Round { wide },
                ]);
                let mut b = Body {
                    wall: c.one_of(&[Stuff::Lattice, Stuff::Lattice, Stuff::Timber, Stuff::Framed]),
                    stands: Stands::Stilts(c.between(1.8, 4.0)),
                    deck: c.between(0.9, 1.5),
                    rail: true,
                    braces: true,
                    ..Body::new(solid, c.between(2.3, 2.8))
                };
                open(&mut b, Kind::Door, 0, 0.5, 0.9, 1.9, 0.0);
                b
            }
            Style::Temple | Style::Prang => {
                let prang = self == Style::Prang;
                let wide = if prang {
                    c.between(6.0, 10.0)
                } else {
                    c.between(7.0, 12.0)
                };
                let solid = if !prang && c.yes(0.4) {
                    Solid::Sided { wide, sides: 8 }
                } else {
                    Solid::Box { wide, deep: wide }
                };
                let boxed = matches!(solid, Solid::Box { .. });
                let high = if prang {
                    c.between(4.2, 6.0)
                } else {
                    c.between(3.4, 5.0)
                };
                let mut b = Body {
                    gallery: Gallery::Brackets,
                    pilasters: if boxed { 2 } else { 0 },
                    plinth: if prang {
                        c.between(0.9, 1.6)
                    } else {
                        c.between(0.5, 1.0)
                    },
                    courses: if prang { 2 } else { 0 },
                    growth: if prang { 0.0 } else { c.between(0.0, 0.5) },
                    frame: Stuff::Stone,
                    ..Body::new(solid, high)
                };
                let door = if prang {
                    Kind::Door
                } else {
                    c.one_of(&[Kind::Pointed, Kind::Arch])
                };
                open(&mut b, door, 0, 0.5, 1.3, 2.6, 0.0);
                for side in 1..b.sides() {
                    open(
                        &mut b,
                        Kind::Niche,
                        side,
                        0.5,
                        if prang { 1.3 } else { 0.8 },
                        0.55 * high,
                        if prang { 0.0 } else { 0.22 * high },
                    );
                }
                b
            }
            Style::Spire | Style::Belfry => {
                let spire = self == Style::Spire;
                let wide = c.between(5.0, 8.0);
                let solid = if spire && c.yes(0.4) {
                    Solid::Sided { wide, sides: 8 }
                } else {
                    Solid::Box { wide, deep: wide }
                };
                let high = if spire {
                    c.between(8.0, 13.0)
                } else {
                    c.between(5.0, 8.0)
                };
                let mut b = Body {
                    pilasters: if spire && matches!(solid, Solid::Box { .. }) {
                        2
                    } else {
                        0
                    },
                    courses: if spire { 2 } else { 0 },
                    gallery: if spire {
                        Gallery::None
                    } else {
                        Gallery::Brackets
                    },
                    plinth: c.between(0.4, 0.9),
                    frame: Stuff::Stone,
                    ..Body::new(solid, high)
                };
                open(
                    &mut b,
                    if spire { Kind::Pointed } else { Kind::Arch },
                    0,
                    0.5,
                    1.4,
                    2.8,
                    0.0,
                );
                if spire {
                    for side in 1..b.sides() {
                        open(
                            &mut b,
                            Kind::Pointed,
                            side,
                            0.5,
                            1.0,
                            0.45 * high,
                            0.3 * high,
                        );
                    }
                }
                b
            }
            Style::Stupa => {
                // The terrace all the rest stands on.
                let wide = c.between(8.0, 13.0);
                Body {
                    wall: Stuff::Brick,
                    plinth: c.between(0.4, 0.7),
                    courses: 1,
                    ..Body::new(Solid::Box { wide, deep: wide }, c.between(1.2, 2.2))
                }
            }
            Style::Front => {
                let wide = c.between(10.0, 16.0);
                Body {
                    columns: true,
                    plinth: c.between(0.6, 1.1),
                    frame: Stuff::Stone,
                    ..Body::new(
                        Solid::Box {
                            wide,
                            deep: wide * c.between(0.32, 0.45),
                        },
                        c.between(6.0, 8.5),
                    )
                }
            }
        }
    }

    /// A storey of this way, fitted on the body under it, which it may
    /// change where the two meet. `last` says that a roof comes next.
    fn storey(self, c: &mut Chance, under: &mut Body, last: bool) -> Body {
        let narrow = under.narrow();
        let round = |by: f64| Solid::Round {
            wide: (narrow * by).max(1.6),
        };
        match self {
            Style::Keep => {
                // A narrower drum behind teeth.
                under.top = Top::Flat {
                    wall: c.between(0.9, 1.3),
                    teeth: true,
                };
                if under.gallery == Gallery::None && c.yes(0.6) {
                    under.gallery = Gallery::Brackets;
                }
                let mut b = Body {
                    frame: Stuff::Stone,
                    ..Body::new(round(c.between(0.55, 0.75)), c.between(2.4, 4.0))
                };
                open(&mut b, Kind::Arch, 0, 0.5, 0.7, 1.4, 0.6);
                b
            }
            Style::Earthen => {
                under.top = Top::Flat {
                    wall: c.between(0.3, 0.7),
                    teeth: false,
                };
                let solid = if c.yes(0.6) {
                    round(c.between(0.45, 0.6))
                } else {
                    scaled(under.solid, c.between(0.5, 0.7))
                };
                let mut b = Body {
                    wall: Stuff::Plaster,
                    roof: Stuff::Plaster,
                    ..Body::new(solid, c.between(1.0, 2.4))
                };
                open(&mut b, Kind::Niche, 0, 0.5, 0.5, 0.7, 0.5);
                b
            }
            Style::Framed | Style::Marsh => {
                // A frame of timber that juts over what carries it.
                let jut = c.between(0.3, 0.6);
                let mut b = Body {
                    wall: Stuff::Framed,
                    braces: true,
                    ..Body::new(scaled(under.solid, 1.0 + jut / narrow), c.between(2.5, 3.1))
                };
                for side in [0, 2] {
                    open(
                        &mut b,
                        Kind::Window,
                        side,
                        c.between(0.3, 0.7),
                        0.8,
                        1.0,
                        0.8,
                    );
                }
                b
            }
            Style::Hall | Style::Front => {
                // A round on the middle: a drum with niches, or columns.
                let front = self == Style::Front;
                let mut b = Body {
                    columns: front,
                    frame: Stuff::Stone,
                    ..Body::new(
                        round(if front {
                            c.between(0.7, 0.85)
                        } else {
                            c.between(0.6, 0.75)
                        }),
                        if front {
                            c.between(4.0, 5.2)
                        } else {
                            c.between(1.6, 2.6)
                        },
                    )
                };
                if !front {
                    for side in 0..b.sides() {
                        open(&mut b, Kind::Niche, side, 0.5, 0.7, 1.0, 0.4);
                    }
                }
                b
            }
            Style::Grown => {
                let mut b = Body {
                    wall: Stuff::Plaster,
                    roof: Stuff::Plaster,
                    form: c.one_of(&[Form::Bellied, Form::Shouldered]),
                    ..Body::new(round(c.between(0.5, 0.65)), c.between(2.0, 3.2))
                };
                open(&mut b, Kind::Tall, 0, 0.5, 0.7, 1.4, 0.3);
                b
            }
            Style::Stilt => {
                let mut b = Body {
                    wall: c.one_of(&[Stuff::Lattice, Stuff::Timber]),
                    ..Body::new(
                        scaled(under.solid, c.between(0.65, 0.8)),
                        c.between(2.1, 2.5),
                    )
                };
                open(&mut b, Kind::Door, 0, 0.5, 0.8, 1.8, 0.0);
                b
            }
            Style::Temple | Style::Prang => {
                // The same again, smaller, with its own heavy edge.
                let prang = self == Style::Prang;
                let by = if prang {
                    c.between(0.82, 0.9)
                } else {
                    c.between(0.62, 0.78)
                };
                let high = if prang {
                    (under.high * c.between(0.7, 0.82)).max(1.5)
                } else {
                    c.between(2.4, 3.6)
                };
                let solid = scaled(under.solid, by);
                let mut b = Body {
                    gallery: Gallery::Brackets,
                    pilasters: if matches!(solid, Solid::Box { .. }) {
                        2
                    } else {
                        0
                    },
                    growth: under.growth,
                    frame: Stuff::Stone,
                    ..Body::new(solid, high)
                };
                for side in 0..b.sides() {
                    open(
                        &mut b,
                        Kind::Niche,
                        side,
                        0.5,
                        if prang { 1.0 } else { 0.8 },
                        0.55 * high,
                        0.2 * high,
                    );
                }
                b
            }
            Style::Spire => {
                under.gallery = Gallery::Ring;
                let high = c.between(5.0, 8.0);
                let mut b = Body {
                    courses: 1,
                    frame: Stuff::Stone,
                    ..Body::new(scaled(under.solid, c.between(0.8, 0.9)), high)
                };
                for side in 0..b.sides() {
                    open(
                        &mut b,
                        Kind::Pointed,
                        side,
                        0.5,
                        1.0,
                        0.55 * high,
                        0.2 * high,
                    );
                }
                b
            }
            Style::Belfry => {
                if last && c.yes(0.7) {
                    // The lantern: eight sides, an arch in each.
                    let high = c.between(2.8, 4.0);
                    let mut b = Body {
                        gallery: Gallery::Ring,
                        frame: Stuff::Stone,
                        ..Body::new(
                            Solid::Sided {
                                wide: (narrow * c.between(0.62, 0.78)).max(1.8),
                                sides: 8,
                            },
                            high,
                        )
                    };
                    for side in 0..8 {
                        let wide = 0.5 * b.across(side);
                        open(
                            &mut b,
                            Kind::Arch,
                            side,
                            0.5,
                            wide,
                            0.62 * high,
                            0.15 * high,
                        );
                    }
                    return b;
                }
                let high = c.between(3.6, 5.0);
                let mut b = Body {
                    gallery: Gallery::Brackets,
                    frame: Stuff::Stone,
                    ..Body::new(scaled(under.solid, c.between(0.9, 0.97)), high)
                };
                let big = c.yes(0.5);
                for side in 0..b.sides() {
                    let across = b.across(side);
                    let (wide, tall) = if big {
                        (0.17 * across, 0.6 * high)
                    } else {
                        (0.11 * across, 0.35 * high)
                    };
                    for along in [0.25, 0.5, 0.75] {
                        open(&mut b, Kind::Arch, side, along, wide, tall, 0.22 * high);
                    }
                }
                b
            }
            Style::Stupa => {
                if matches!(under.stands, Stands::Ground) {
                    // The square body, a niche between strips on each side.
                    let high = c.between(3.6, 5.2);
                    let mut b = Body {
                        wall: Stuff::Plaster,
                        gallery: Gallery::Brackets,
                        pilasters: 3,
                        plinth: c.between(0.5, 0.9),
                        frame: Stuff::Stone,
                        ..Body::new(scaled(under.solid, c.between(0.62, 0.74)), high)
                    };
                    for side in 0..b.sides() {
                        open(&mut b, Kind::Niche, side, 0.5, 1.4, 0.6 * high, 0.15 * high);
                    }
                    b
                } else {
                    // Rings of eight sides, each smaller.
                    Body {
                        wall: Stuff::Brick,
                        courses: 1,
                        gallery: Gallery::Ring,
                        ..Body::new(
                            Solid::Sided {
                                wide: (narrow * c.between(0.74, 0.84)).max(1.8),
                                sides: 8,
                            },
                            c.between(0.9, 1.5),
                        )
                    }
                }
            }
        }
    }

    /// One of this way's roofs, put on a body.
    fn roofed(self, c: &mut Chance, body: &mut Body) {
        let boxed = matches!(body.solid, Solid::Box { .. });
        let raised = |crown: Crown, pitch: f64| Top::Raised { crown, pitch };
        match self {
            Style::Keep => {
                if c.yes(0.25) {
                    body.top = Top::Flat {
                        wall: c.between(0.9, 1.3),
                        teeth: true,
                    };
                    return;
                }
                let crown = c.one_of(&[
                    Crown::Bell,
                    Crown::Cone,
                    Crown::Cone,
                    Crown::Ogive,
                    Crown::Tiered,
                ]);
                body.top = raised(crown, c.between(58.0, 74.0));
                body.roof = if crown == Crown::Ogive {
                    Stuff::Stone
                } else {
                    c.one_of(&[Stuff::Slate, Stuff::Tile, Stuff::Copper])
                };
                body.frame = body.roof;
                body.finial = c.between(0.0, 2.0);
            }
            Style::Earthen => {
                body.roof = Stuff::Plaster;
                body.top = match (c.next() * 4.0) as usize {
                    0 => Top::Flat {
                        wall: c.between(0.3, 0.8),
                        teeth: false,
                    },
                    1 if boxed => Top::Vault,
                    1 => raised(Crown::LowDome, 0.0),
                    2 => raised(Crown::Dome, 0.0),
                    _ => raised(Crown::Ogive, 0.0),
                };
                body.ribs = c.yes(0.3) && !matches!(body.top, Top::Flat { .. } | Top::Vault);
            }
            Style::Framed | Style::Marsh => {
                let marsh = self == Style::Marsh;
                body.roof = if marsh {
                    Stuff::Thatch
                } else {
                    c.one_of(&[
                        Stuff::Tile,
                        Stuff::Tile,
                        Stuff::Slate,
                        Stuff::Thatch,
                        Stuff::Timber,
                    ])
                };
                let least = body.roof.sheds_from().unwrap_or(30.0).max(38.0);
                body.top = if boxed {
                    let pitch = c.between(least + 2.0, 60.0);
                    if c.yes(if marsh { 0.8 } else { 0.7 }) {
                        Top::Ridge { pitch }
                    } else {
                        Top::Hip { pitch }
                    }
                } else if marsh {
                    raised(
                        c.one_of(&[Crown::Tiered, Crown::Bell]),
                        c.between(60.0, 72.0),
                    )
                } else {
                    raised(Crown::Cone, c.between(least + 8.0, 66.0))
                };
                body.braces = true;
            }
            Style::Hall | Style::Front => {
                let front = self == Style::Front;
                body.roof = if front {
                    Stuff::Stone
                } else {
                    c.one_of(&[Stuff::Stone, Stuff::Tile, Stuff::Copper])
                };
                let least = body.roof.sheds_from().unwrap_or(0.0);
                body.top = if boxed {
                    let pitch = c.between(least.max(16.0) + 1.0, least.max(16.0) + 9.0);
                    if front || c.yes(0.6) {
                        Top::Ridge { pitch }
                    } else {
                        Top::Hip { pitch }
                    }
                } else if front {
                    body.finial = c.between(0.9, 1.6);
                    raised(
                        c.one_of(&[Crown::Cone, Crown::Cone, Crown::LowDome]),
                        c.between(26.0, 38.0),
                    )
                } else {
                    raised(c.one_of(&[Crown::Dome, Crown::LowDome, Crown::Ogive]), 50.0)
                };
                if matches!(body.top, Top::Raised { crown, .. } if !crown.pitched())
                    && body.roof == Stuff::Tile
                {
                    body.roof = Stuff::Stone;
                }
            }
            Style::Grown => {
                body.roof = Stuff::Plaster;
                body.top = raised(
                    c.one_of(&[Crown::Dome, Crown::Ogive, Crown::Onion, Crown::LowDome]),
                    0.0,
                );
                body.finial = c.between(0.0, 1.4);
            }
            Style::Stilt => {
                body.roof = c.one_of(&[Stuff::Thatch, Stuff::Thatch, Stuff::Timber]);
                let least = body.roof.sheds_from().unwrap_or(45.0);
                body.top = raised(Crown::Cone, c.between(least + 1.0, least + 12.0));
                body.ribs = c.yes(0.6);
                body.finial = c.between(0.0, 0.8);
            }
            Style::Temple => {
                body.top = raised(
                    c.one_of(&[Crown::Tiered, Crown::Tiered, Crown::Mansard, Crown::Cone]),
                    50.0,
                );
                body.finial = c.between(0.0, 1.8);
            }
            Style::Spire => {
                body.roof = c.one_of(&[Stuff::Slate, Stuff::Slate, Stuff::Copper]);
                body.frame = body.roof;
                body.top = raised(Crown::Cone, c.between(76.0, 82.0));
                body.finial = c.between(1.0, 2.5);
            }
            Style::Belfry => {
                body.roof = c.one_of(&[Stuff::Stone, Stuff::Stone, Stuff::Copper]);
                body.top = raised(c.one_of(&[Crown::Dome, Crown::Dome, Crown::Ogive]), 50.0);
                body.finial = c.between(0.8, 2.0);
            }
            Style::Prang => {
                // The bud that ends it.
                body.top = raised(c.one_of(&[Crown::Ogive, Crown::Ogive, Crown::LowDome]), 0.0);
                body.finial = c.between(1.0, 2.4);
            }
            Style::Stupa => {
                // The bell, and the long spike on it.
                body.roof = c.one_of(&[Stuff::Plaster, Stuff::Stone]);
                body.top = raised(
                    c.one_of(&[Crown::Bell, Crown::Bell, Crown::Dome]),
                    c.between(58.0, 68.0),
                );
                body.finial = c.between(3.0, 6.0);
            }
        }
    }
}

impl Solid {
    /// The word a building's text has for it.
    pub fn name(self) -> &'static str {
        match self {
            Solid::Box { .. } => "box",
            Solid::Round { .. } => "round",
            Solid::Sided { .. } => "sided",
            Solid::Oval { .. } => "oval",
            Solid::Stadium { .. } => "stadium",
            Solid::Half { .. } => "half",
            Solid::Arc { .. } => "arc",
        }
    }
}

impl Top {
    /// The word a building's text has for it.
    pub fn name(self) -> &'static str {
        match self {
            Top::Flat { .. } => "flat",
            Top::Ridge { .. } => "ridge",
            Top::Hip { .. } => "hip",
            Top::Shed { .. } => "shed",
            Top::Vault => "vault",
            Top::Raised { crown, .. } => crown.name(),
        }
    }
}

/// Numbers by chance from a seed: the same seed, the same numbers.
struct Chance(u64);

impl Chance {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }

    fn one_of<T: Copy>(&mut self, of: &[T]) -> T {
        of[((self.next() * of.len() as f64) as usize).min(of.len() - 1)]
    }

    fn yes(&mut self, share: f64) -> bool {
        self.next() < share
    }
}

impl Building {
    /// A building put together by chance from a seed, in one of the ways of
    /// building ([`Style`]), which the seed chooses too. The same seed
    /// gives the same building. Every one keeps the rules: none has a
    /// fault.
    pub fn sprung(seed: u64) -> Building {
        let style = Style::ALL[(seed % Style::ALL.len() as u64) as usize];
        Self::sprung_in(style, seed / Style::ALL.len() as u64)
    }

    /// A building put together of segments: the ground storey of one way
    /// of building, on it a storey for each way named, in order, and on
    /// the last the roof of a way. With no storeys named, the roof sits on
    /// the ground storey. The ways may all be one, or mixed.
    pub fn stacked(ground: Style, storeys: &[Style], roof: Style, seed: u64) -> Building {
        let mut c = Chance(
            seed.wrapping_mul(0x2545_f491_4f6c_dd1d)
                ^ 0x5e9
                ^ ((ground as u64) << 40)
                ^ ((roof as u64) << 48),
        );
        let mut bodies = vec![ground.ground(&mut c)];
        for (k, style) in storeys.iter().enumerate() {
            let under = &mut bodies[k];
            // What carries a storey is flat on top, and of what bears.
            under.top = Top::Flat {
                wall: 0.0,
                teeth: false,
            };
            under.roof = if under.wall == Stuff::Plaster {
                Stuff::Plaster
            } else {
                Stuff::Stone
            };
            under.finial = 0.0;
            let mut storey = style.storey(&mut c, under, k + 1 == storeys.len());
            storey.stands = Stands::On(k);
            storey.place = under.place;
            bodies.push(storey);
        }
        let last = bodies.len() - 1;
        roof.roofed(&mut c, &mut bodies[last]);
        Building { bodies }
    }

    /// A building put together by chance in one way of building, out of
    /// that way's own set of parts ([`Style::set`]).
    pub fn sprung_in(style: Style, seed: u64) -> Building {
        let mut c =
            Chance(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) ^ 0x5eed ^ ((style as u64) << 40));
        let window = |c: &mut Chance, sides: usize, sill: f64, kind: Kind| Opening {
            kind,
            side: (c.next() * sides as f64) as usize % sides,
            along: c.between(0.3, 0.7),
            wide: c.between(0.5, 0.8),
            high: c.between(0.9, 1.4),
            sill,
        };
        let mut bodies = Vec::new();
        match style {
            Style::Keep => {
                // A tower of stone, perhaps with a narrower one on it.
                let wide = c.between(4.0, 9.0);
                let high = wide * c.between(1.4, 3.2);
                let squarish = wide * c.between(0.8, 1.0);
                let solid = c.one_of(&[
                    Solid::Round { wide },
                    Solid::Round { wide },
                    Solid::Sided { wide, sides: 6 },
                    Solid::Sided { wide, sides: 8 },
                    Solid::Box {
                        wide,
                        deep: squarish,
                    },
                ]);
                let upper = c.yes(0.5);
                let crown = c.one_of(&[Crown::Bell, Crown::Cone, Crown::Ogive, Crown::Tiered]);
                let point = Top::Raised {
                    crown,
                    pitch: c.between(58.0, 74.0),
                };
                let teeth = Top::Flat {
                    wall: c.between(0.9, 1.3),
                    teeth: true,
                };
                let roof = if crown == Crown::Ogive {
                    Stuff::Stone
                } else {
                    c.one_of(&[Stuff::Slate, Stuff::Tile, Stuff::Copper])
                };
                let mut tower = Body {
                    form: c.one_of(&[Form::Straight, Form::FlaredFoot, Form::FlaredFoot]),
                    courses: (c.next() * 4.0) as usize,
                    gallery: c.one_of(&[
                        Gallery::None,
                        Gallery::Ring,
                        Gallery::Brackets,
                        Gallery::Brackets,
                    ]),
                    plinth: if c.yes(0.4) { c.between(0.4, 1.0) } else { 0.0 },
                    growth: if c.yes(0.4) { c.between(0.2, 0.8) } else { 0.0 },
                    top: if upper { teeth } else { point },
                    roof: if upper { Stuff::Stone } else { roof },
                    frame: Stuff::Stone,
                    finial: if upper { 0.0 } else { c.between(0.0, 2.0) },
                    ..Body::new(solid, high)
                };
                let sides = tower.sides();
                tower.openings.push(Opening {
                    kind: c.one_of(&[Kind::Arch, Kind::Pointed]),
                    side: 0,
                    along: 0.5,
                    wide: c.between(1.1, 1.6).min(0.85 * tower.across(0)),
                    high: c.between(2.3, 3.0),
                    sill: 0.0,
                });
                let storeys = ((high - 4.0) / 3.2) as usize;
                for k in 0..storeys {
                    tower
                        .openings
                        .push(window(&mut c, sides, 4.2 + 3.2 * k as f64, Kind::Window));
                }
                bodies.push(tower);
                if upper {
                    bodies.push(Body {
                        stands: Stands::On(0),
                        top: point,
                        roof,
                        frame: roof,
                        finial: c.between(0.5, 2.2),
                        openings: vec![Opening {
                            kind: Kind::Arch,
                            side: 0,
                            along: 0.5,
                            wide: 0.7,
                            high: 1.4,
                            sill: 0.6,
                        }],
                        ..Body::new(
                            Solid::Round {
                                wide: wide * c.between(0.55, 0.75),
                            },
                            c.between(2.4, 4.0),
                        )
                    });
                }
                if c.yes(0.4) {
                    // A wall with teeth on an edge of brackets, running
                    // from the tower to a lesser one; a gate in it.
                    let long = c.between(9.0, 16.0);
                    let wall_high = (0.5 * high).clamp(4.5, 8.0);
                    let lesser = wide * c.between(0.6, 0.85);
                    let gate = c.yes(0.6);
                    let mut wall = Body {
                        place: [0.5 * (wide + long) - 0.6, 0.0],
                        gallery: Gallery::Brackets,
                        frame: Stuff::Stone,
                        top: Top::Flat {
                            wall: 1.0,
                            teeth: true,
                        },
                        ..Body::new(
                            Solid::Box {
                                wide: long,
                                deep: c.between(1.6, 2.4),
                            },
                            wall_high,
                        )
                    };
                    if gate {
                        for side in [0, 2] {
                            wall.openings.push(Opening {
                                kind: Kind::Pointed,
                                side,
                                along: 0.5,
                                wide: 2.2,
                                high: (0.62 * wall_high).min(3.6),
                                sill: 0.0,
                            });
                        }
                    }
                    bodies.push(wall);
                    bodies.push(Body {
                        place: [wide * 0.5 + long + lesser * 0.5 - 1.2, 0.0],
                        gallery: Gallery::Brackets,
                        courses: 2,
                        frame: Stuff::Stone,
                        roof,
                        top: Top::Raised {
                            crown: Crown::Cone,
                            pitch: c.between(58.0, 70.0),
                        },
                        finial: c.between(0.0, 1.5),
                        ..Body::new(
                            Solid::Round { wide: lesser },
                            wall_high * c.between(1.3, 1.7),
                        )
                    });
                }
            }
            Style::Earthen => {
                // Blocks of earth, leaning in, flat or domed.
                let (wide, deep) = (c.between(5.0, 9.0), c.between(4.5, 7.5));
                let high = c.between(3.2, 4.6);
                let solid = c.one_of(&[
                    Solid::Box { wide, deep },
                    Solid::Box { wide, deep },
                    Solid::Stadium {
                        wide: wide.max(deep) + 3.0,
                        deep,
                    },
                    Solid::Oval {
                        wide: wide + 1.0,
                        deep,
                    },
                ]);
                let flat = Top::Flat {
                    wall: c.between(0.3, 0.7),
                    teeth: false,
                };
                let vault = matches!(solid, Solid::Box { .. }) && c.yes(0.25);
                let mut block = Body {
                    wall: Stuff::Plaster,
                    roof: Stuff::Plaster,
                    lean: c.between(0.05, 0.16),
                    beams: c.yes(0.6),
                    top: if vault { Top::Vault } else { flat },
                    ..Body::new(solid, high)
                };
                block.openings.push(Opening {
                    kind: c.one_of(&[Kind::Door, Kind::Tall, Kind::Arch]),
                    side: 0,
                    along: c.between(0.3, 0.7),
                    wide: 1.0,
                    high: 2.1,
                    sill: 0.0,
                });
                let hollow = c.one_of(&[Kind::Window, Kind::Niche]);
                block.openings.push(window(&mut c, 4, 1.4, hollow));
                bodies.push(block);
                if !vault && c.yes(0.6) {
                    bodies.push(Body {
                        wall: Stuff::Plaster,
                        roof: Stuff::Plaster,
                        stands: Stands::On(0),
                        ribs: c.yes(0.5),
                        top: Top::Raised {
                            crown: c.one_of(&[Crown::LowDome, Crown::Dome, Crown::Ogive]),
                            pitch: 0.0,
                        },
                        ..Body::new(
                            Solid::Round {
                                wide: 0.55 * wide.min(deep),
                            },
                            c.between(0.5, 1.4),
                        )
                    });
                }
                if c.yes(0.6) {
                    let side = c.between(2.6, 3.8);
                    let mut tower = Body {
                        wall: Stuff::Plaster,
                        roof: Stuff::Plaster,
                        place: [0.5 * wide + 0.5 * side - 0.3, c.between(-1.5, 1.5)],
                        lean: c.between(0.1, 0.2),
                        beams: c.yes(0.5),
                        top: flat,
                        ..Body::new(
                            Solid::Box {
                                wide: side,
                                deep: side,
                            },
                            high + c.between(1.7, 3.5),
                        )
                    };
                    tower.openings.push(Opening {
                        kind: Kind::Window,
                        side: 1,
                        along: 0.5,
                        wide: 0.5,
                        high: 0.8,
                        sill: high + 0.2,
                    });
                    bodies.push(tower);
                }
            }
            Style::Framed => {
                // A framed house: stone below, a frame of timber above that
                // juts out, and a steep roof.
                let (wide, deep) = (c.between(5.5, 9.0), c.between(4.2, 6.0));
                let roof = c.one_of(&[
                    Stuff::Tile,
                    Stuff::Tile,
                    Stuff::Slate,
                    Stuff::Thatch,
                    Stuff::Timber,
                ]);
                let least = roof.sheds_from().unwrap_or(30.0);
                let pitch = c.between(least.max(38.0), 58.0);
                let top = if c.yes(0.7) {
                    Top::Ridge { pitch }
                } else {
                    Top::Hip { pitch }
                };
                let two = c.yes(0.65);
                let mut ground = Body {
                    wall: c.one_of(&[Stuff::Stone, Stuff::Stone, Stuff::Brick, Stuff::Framed]),
                    top: if two {
                        Top::Flat {
                            wall: 0.0,
                            teeth: false,
                        }
                    } else {
                        top
                    },
                    roof: if two { Stuff::Stone } else { roof },
                    braces: !two,
                    growth: if c.yes(0.3) { c.between(0.2, 0.6) } else { 0.0 },
                    ..Body::new(Solid::Box { wide, deep }, c.between(2.6, 3.1))
                };
                ground.openings.push(Opening {
                    kind: Kind::Door,
                    side: 0,
                    along: c.between(0.25, 0.75),
                    wide: 1.0,
                    high: 2.05,
                    sill: 0.0,
                });
                for side in [1, 2, 3] {
                    ground.openings.push(Opening {
                        kind: Kind::Window,
                        side,
                        along: c.between(0.3, 0.7),
                        wide: 0.8,
                        high: 1.0,
                        sill: 1.0,
                    });
                }
                let low = ground.high;
                bodies.push(ground);
                if two {
                    let jut = c.between(0.3, 0.6);
                    let mut upper = Body {
                        wall: Stuff::Framed,
                        stands: Stands::On(0),
                        top,
                        roof,
                        braces: true,
                        ..Body::new(
                            Solid::Box {
                                wide: wide + 2.0 * jut,
                                deep: deep + 2.0 * jut,
                            },
                            c.between(2.4, 2.8),
                        )
                    };
                    for side in 0..4 {
                        upper.openings.push(Opening {
                            kind: Kind::Window,
                            side,
                            along: c.between(0.3, 0.7),
                            wide: 0.8,
                            high: 1.0,
                            sill: 0.9,
                        });
                    }
                    bodies.push(upper);
                }
                // A chimney through the roof.
                bodies.push(Body {
                    wall: c.one_of(&[Stuff::Stone, Stuff::Brick]),
                    place: [c.between(-0.3, 0.3) * wide, c.between(-0.2, 0.2) * deep],
                    top: Top::Flat {
                        wall: 0.25,
                        teeth: false,
                    },
                    ..Body::new(
                        Solid::Box {
                            wide: 0.9,
                            deep: 0.9,
                        },
                        low + if two { 2.6 } else { 0.0 }
                            + 0.5 * deep * pitch.to_radians().tan()
                            + 0.6,
                    )
                });
            }
            Style::Hall => {
                // A hall of columns on a foot, with a dome or a low roof.
                let wide = c.between(8.0, 14.0);
                let (share, sweep) = (c.between(0.5, 0.8), c.between(90.0, 170.0));
                let solid = c.one_of(&[
                    Solid::Round { wide },
                    Solid::Box {
                        wide,
                        deep: wide * share,
                    },
                    Solid::Half { wide },
                    Solid::Arc {
                        wide: 1.8 * wide,
                        thick: 0.3 * wide,
                        sweep,
                    },
                ]);
                let grown = if c.yes(0.5) { c.between(0.3, 0.9) } else { 0.0 };
                let grow = |solid: Solid, by: f64| match solid {
                    Solid::Round { wide } => Solid::Round { wide: wide + by },
                    Solid::Box { wide, deep } => Solid::Box {
                        wide: wide + by,
                        deep: deep + by,
                    },
                    Solid::Half { wide } => Solid::Half { wide: wide + by },
                    Solid::Arc { wide, thick, sweep } => Solid::Arc {
                        wide: wide + by,
                        thick: thick + by,
                        sweep,
                    },
                    other => other,
                };
                bodies.push(Body {
                    growth: grown,
                    ..Body::new(grow(solid, 1.2), c.between(0.5, 1.1))
                });
                let high = c.between(4.5, 7.0);
                let round = matches!(solid, Solid::Round { .. });
                bodies.push(Body {
                    stands: Stands::On(0),
                    columns: true,
                    growth: grown,
                    top: if round {
                        Top::Flat {
                            wall: 0.0,
                            teeth: false,
                        }
                    } else {
                        c.one_of(&[
                            Top::Flat {
                                wall: 0.4,
                                teeth: false,
                            },
                            Top::Ridge { pitch: 24.0 },
                            Top::Hip { pitch: 26.0 },
                        ])
                    },
                    roof: if round {
                        Stuff::Stone
                    } else {
                        c.one_of(&[Stuff::Tile, Stuff::Copper])
                    },
                    ..Body::new(solid, high)
                });
                // What lies flat is of stone.
                if let Some(hall) = bodies.last_mut()
                    && matches!(hall.top, Top::Flat { .. })
                {
                    hall.roof = Stuff::Stone;
                }
                if let Some(Top::Flat { .. }) = bodies.last().map(|b| b.top)
                    && round
                {
                    bodies.push(Body {
                        stands: Stands::On(1),
                        courses: 1,
                        growth: grown,
                        frame: Stuff::Stone,
                        finial: c.between(0.0, 1.5),
                        top: Top::Raised {
                            crown: c.one_of(&[Crown::Dome, Crown::LowDome, Crown::Ogive]),
                            pitch: 0.0,
                        },
                        openings: (0..4)
                            .map(|side| Opening {
                                kind: Kind::Niche,
                                side,
                                along: 0.5,
                                wide: 0.9,
                                high: 1.6,
                                sill: 0.5,
                            })
                            .collect(),
                        ..Body::new(Solid::Round { wide: 0.75 * wide }, c.between(2.4, 3.4))
                    });
                }
            }
            Style::Stilt => {
                // Huts carried high on posts, of lattice and timber under
                // thatch, with a floor and a rail round them.
                let hut = |c: &mut Chance, wide: f64, place: [f64; 2]| {
                    let wall =
                        c.one_of(&[Stuff::Lattice, Stuff::Lattice, Stuff::Timber, Stuff::Framed]);
                    let roof = c.one_of(&[Stuff::Thatch, Stuff::Thatch, Stuff::Timber]);
                    let least = roof.sheds_from().unwrap_or(45.0);
                    let solid = c.one_of(&[
                        Solid::Sided { wide, sides: 6 },
                        Solid::Sided { wide, sides: 8 },
                        Solid::Round { wide },
                    ]);
                    Body {
                        wall,
                        roof,
                        place,
                        stands: Stands::Stilts(c.between(1.8, 4.0)),
                        deck: c.between(0.9, 1.5),
                        rail: true,
                        braces: true,
                        ribs: c.yes(0.6),
                        finial: c.between(0.0, 0.8),
                        top: Top::Raised {
                            crown: Crown::Cone,
                            pitch: c.between(least + 1.0, least + 12.0),
                        },
                        openings: vec![Opening {
                            kind: Kind::Door,
                            side: 0,
                            along: 0.5,
                            wide: 0.9,
                            high: 1.9,
                            sill: 0.0,
                        }],
                        ..Body::new(solid, c.between(2.2, 2.8))
                    }
                };
                let wide = c.between(3.8, 6.0);
                bodies.push(hut(&mut c, wide, [0.0, 0.0]));
                if c.yes(0.5) {
                    let small = (wide * c.between(0.6, 0.8)).max(3.2);
                    let far = 0.5 * (wide + small) + c.between(3.2, 4.5);
                    let turn = c.between(0.0, TAU);
                    bodies.push(hut(&mut c, small, [far * turn.cos(), far * turn.sin()]));
                }
            }
            Style::Temple => {
                // Storeys of stone one on another, each narrower, each
                // with a heavy edge stepping out; strips and niches on
                // their faces; taken by plants.
                let wide = c.between(7.0, 12.0);
                let eight = c.yes(0.4);
                let storeys = 2 + (c.next() * 3.0) as usize;
                let growth = c.between(0.25, 0.9);
                let mut across = wide;
                for k in 0..storeys {
                    let last = k + 1 == storeys;
                    let high = if k == 0 {
                        c.between(3.4, 5.0)
                    } else {
                        c.between(2.4, 3.6)
                    };
                    let solid = if eight {
                        Solid::Sided {
                            wide: across,
                            sides: 8,
                        }
                    } else {
                        Solid::Box {
                            wide: across,
                            deep: across,
                        }
                    };
                    let sides = if eight { 8 } else { 4 };
                    let mut storey = Body {
                        stands: if k == 0 {
                            Stands::Ground
                        } else {
                            Stands::On(k - 1)
                        },
                        gallery: Gallery::Brackets,
                        pilasters: if eight { 0 } else { 2 },
                        plinth: if k == 0 { c.between(0.5, 1.0) } else { 0.0 },
                        growth,
                        frame: Stuff::Stone,
                        finial: if last { c.between(0.0, 1.8) } else { 0.0 },
                        top: if last {
                            Top::Raised {
                                crown: c.one_of(&[
                                    Crown::Tiered,
                                    Crown::Tiered,
                                    Crown::Mansard,
                                    Crown::Cone,
                                ]),
                                pitch: 50.0,
                            }
                        } else {
                            Top::Flat {
                                wall: 0.0,
                                teeth: false,
                            }
                        },
                        ..Body::new(solid, high)
                    };
                    for side in 0..sides {
                        let door = k == 0 && side == 0;
                        storey.openings.push(Opening {
                            kind: if door {
                                c.one_of(&[Kind::Pointed, Kind::Arch])
                            } else {
                                Kind::Niche
                            },
                            side,
                            along: 0.5,
                            wide: if door { 1.3 } else { 0.8 },
                            high: if door { 2.6 } else { 0.55 * high },
                            sill: if door { 0.0 } else { 0.22 * high },
                        });
                    }
                    bodies.push(storey);
                    across *= c.between(0.62, 0.78);
                }
            }
            Style::Marsh => {
                // A village house of a wet country: stone or plaster
                // below, a frame above that juts, deep thatch; and often
                // a round tower under thatch in tiers.
                let (wide, deep) = (c.between(4.5, 7.5), c.between(4.0, 5.5));
                let pitch = c.between(47.0, 60.0);
                let top = if c.yes(0.2) {
                    Top::Hip { pitch }
                } else {
                    Top::Ridge { pitch }
                };
                let mut ground = Body {
                    wall: c.one_of(&[Stuff::Stone, Stuff::Stone, Stuff::Plaster]),
                    top: Top::Flat {
                        wall: 0.0,
                        teeth: false,
                    },
                    roof: Stuff::Stone,
                    growth: c.between(0.0, 0.5),
                    ..Body::new(Solid::Box { wide, deep }, c.between(2.6, 3.2))
                };
                ground.openings.push(Opening {
                    kind: c.one_of(&[Kind::Arch, Kind::Door]),
                    side: 0,
                    along: 0.5,
                    wide: 1.1,
                    high: 2.1,
                    sill: 0.0,
                });
                let low = ground.high;
                bodies.push(ground);
                let jut = c.between(0.3, 0.6);
                let mut upper = Body {
                    wall: Stuff::Framed,
                    stands: Stands::On(0),
                    top,
                    roof: Stuff::Thatch,
                    braces: true,
                    ..Body::new(
                        Solid::Box {
                            wide: wide + jut,
                            deep: deep + jut,
                        },
                        c.between(2.8, 3.3),
                    )
                };
                for side in [0, 2] {
                    upper.openings.push(Opening {
                        kind: Kind::Window,
                        side,
                        along: 0.5,
                        wide: 0.8,
                        high: 1.0,
                        sill: 0.8,
                    });
                }
                bodies.push(upper);
                if c.yes(0.55) {
                    let round = c.between(3.0, 4.4);
                    let mut tower = Body {
                        place: [0.5 * (wide + round) - 0.4, c.between(-0.3, 0.3) * deep],
                        courses: 1,
                        roof: Stuff::Thatch,
                        frame: Stuff::Timber,
                        top: Top::Raised {
                            crown: c.one_of(&[Crown::Tiered, Crown::Tiered, Crown::Bell]),
                            pitch: c.between(60.0, 72.0),
                        },
                        finial: c.between(0.3, 1.2),
                        ..Body::new(Solid::Round { wide: round }, low + c.between(3.5, 6.5))
                    };
                    tower
                        .openings
                        .push(window(&mut c, 4, low + 1.2, Kind::Window));
                    bodies.push(tower);
                }
            }
            Style::Spire => {
                // A great church: a long high body under a steep roof,
                // strips standing out between tall pointed windows, a
                // tower with a needle on it, small needles at the corners.
                let (wide, long) = (c.between(7.0, 10.0), c.between(14.0, 22.0));
                let high = c.between(9.0, 14.0);
                let roof = c.one_of(&[Stuff::Slate, Stuff::Slate, Stuff::Copper]);
                let needle = |c: &mut Chance| Top::Raised {
                    crown: Crown::Cone,
                    pitch: c.between(76.0, 82.0),
                };
                let mut nave = Body {
                    pilasters: 3,
                    plinth: c.between(0.5, 1.0),
                    courses: 1,
                    frame: Stuff::Stone,
                    roof,
                    top: Top::Ridge {
                        pitch: c.between(56.0, 63.0),
                    },
                    ..Body::new(
                        Solid::Box {
                            wide: long,
                            deep: wide,
                        },
                        high,
                    )
                };
                nave.openings.push(Opening {
                    kind: Kind::Pointed,
                    side: 1,
                    along: 0.5,
                    wide: 1.8,
                    high: 3.4,
                    sill: 0.0,
                });
                for side in [0, 2] {
                    for along in [0.2, 0.5, 0.8] {
                        nave.openings.push(Opening {
                            kind: Kind::Pointed,
                            side,
                            along,
                            wide: 1.5,
                            high: 0.58 * high,
                            sill: 0.2 * high,
                        });
                    }
                }
                bodies.push(nave);
                let square = wide * c.between(0.55, 0.75);
                let tower_high = (high + 0.85 * wide) * c.between(1.15, 1.6);
                let solid = if c.yes(0.5) {
                    Solid::Box {
                        wide: square,
                        deep: square,
                    }
                } else {
                    Solid::Sided {
                        wide: square,
                        sides: 8,
                    }
                };
                let mut tower = Body {
                    place: [-(0.5 * long + 0.5 * square - 1.0), 0.0],
                    pilasters: if matches!(solid, Solid::Box { .. }) {
                        2
                    } else {
                        0
                    },
                    courses: 3,
                    gallery: Gallery::Ring,
                    frame: Stuff::Stone,
                    roof,
                    top: needle(&mut c),
                    finial: c.between(1.0, 2.5),
                    ..Body::new(solid, tower_high)
                };
                let sides = tower.sides();
                for side in 0..sides {
                    tower.openings.push(Opening {
                        kind: Kind::Pointed,
                        side,
                        along: 0.5,
                        wide: (0.3 * tower.across(side)).min(1.0),
                        high: 3.0,
                        sill: tower_high - 4.2,
                    });
                }
                bodies.push(tower);
                // Piers against the long walls, each ending in a needle.
                let slim = c.between(1.3, 1.8);
                let piers = 2 + (c.next() * 2.0) as usize;
                for k in 0..piers {
                    let x =
                        long * ((k as f64 + 0.5) / piers as f64 - 0.5) + 0.2 * long / piers as f64;
                    for y in [-0.5 * wide - 0.45 * slim, 0.5 * wide + 0.45 * slim] {
                        bodies.push(Body {
                            place: [x, y],
                            frame: Stuff::Stone,
                            roof,
                            courses: 1,
                            top: Top::Raised {
                                crown: Crown::Cone,
                                pitch: 80.0,
                            },
                            finial: 0.6,
                            ..Body::new(
                                Solid::Box {
                                    wide: slim,
                                    deep: slim,
                                },
                                high * c.between(1.1, 1.3),
                            )
                        });
                    }
                }
            }
            Style::Belfry => {
                // A square tower in storeys, each ending in an edge on
                // brackets, arches in threes, and on top an eight-sided
                // lantern under a dome.
                let mut across = c.between(5.0, 8.0);
                let storeys = 2 + (c.next() * 3.0) as usize;
                for k in 0..storeys {
                    let high = if k == 0 {
                        c.between(5.0, 8.0)
                    } else {
                        c.between(3.6, 5.0)
                    };
                    let mut storey = Body {
                        stands: if k == 0 {
                            Stands::Ground
                        } else {
                            Stands::On(k - 1)
                        },
                        gallery: Gallery::Brackets,
                        plinth: if k == 0 { c.between(0.4, 0.9) } else { 0.0 },
                        growth: c.between(0.0, 0.25),
                        frame: Stuff::Stone,
                        top: Top::Flat {
                            wall: 0.0,
                            teeth: false,
                        },
                        ..Body::new(
                            Solid::Box {
                                wide: across,
                                deep: across,
                            },
                            high,
                        )
                    };
                    for side in 0..4 {
                        if k == 0 {
                            if side == 0 {
                                storey.openings.push(Opening {
                                    kind: Kind::Arch,
                                    side,
                                    along: 0.5,
                                    wide: 1.3,
                                    high: 2.5,
                                    sill: 0.0,
                                });
                            }
                            continue;
                        }
                        let (arch_wide, arch_high) = if k + 1 == storeys {
                            (0.17 * across, 0.6 * high)
                        } else {
                            (0.11 * across, 0.35 * high)
                        };
                        for along in [0.25, 0.5, 0.75] {
                            storey.openings.push(Opening {
                                kind: Kind::Arch,
                                side,
                                along,
                                wide: arch_wide,
                                high: arch_high,
                                sill: 0.22 * high,
                            });
                        }
                    }
                    bodies.push(storey);
                    across *= c.between(0.9, 0.97);
                }
                let lantern = across * c.between(0.62, 0.78);
                let lantern_high = c.between(2.8, 4.0);
                let mut top = Body {
                    stands: Stands::On(storeys - 1),
                    gallery: Gallery::Ring,
                    frame: Stuff::Stone,
                    roof: c.one_of(&[Stuff::Stone, Stuff::Stone, Stuff::Copper]),
                    top: Top::Raised {
                        crown: c.one_of(&[Crown::Dome, Crown::Dome, Crown::Ogive]),
                        pitch: 50.0,
                    },
                    finial: c.between(0.8, 2.0),
                    ..Body::new(
                        Solid::Sided {
                            wide: lantern,
                            sides: 8,
                        },
                        lantern_high,
                    )
                };
                for side in 0..8 {
                    let wide = 0.5 * top.across(side);
                    top.openings.push(Opening {
                        kind: Kind::Arch,
                        side,
                        along: 0.5,
                        wide,
                        high: 0.62 * lantern_high,
                        sill: 0.15 * lantern_high,
                    });
                }
                bodies.push(top);
            }
            Style::Prang | Style::Stupa | Style::Front => {
                let (least, most) = style.storeys();
                let n = least + (c.next() * (most - least + 1) as f64) as usize;
                return Building::stacked(style, &vec![style; n.min(most)], style, seed);
            }
            Style::Grown => {
                // A house that looks grown: spread at the foot, rounded at
                // the shoulder.
                let wide = c.between(5.0, 8.5);
                let high = wide * c.between(0.9, 1.5);
                let solid = c.one_of(&[
                    Solid::Round { wide },
                    Solid::Round { wide },
                    Solid::Oval {
                        wide: wide * 1.3,
                        deep: wide,
                    },
                ]);
                let mut house = Body {
                    wall: Stuff::Plaster,
                    roof: Stuff::Plaster,
                    frame: Stuff::Plaster,
                    form: c.one_of(&[Form::Grown, Form::Grown, Form::Shouldered, Form::Bellied]),
                    top: Top::Raised {
                        crown: c.one_of(&[Crown::Dome, Crown::Ogive, Crown::Onion, Crown::LowDome]),
                        pitch: 0.0,
                    },
                    growth: if c.yes(0.6) { c.between(0.3, 0.9) } else { 0.0 },
                    finial: if c.yes(0.4) { c.between(0.8, 2.5) } else { 0.0 },
                    ..Body::new(solid, high)
                };
                house.openings.push(Opening {
                    kind: Kind::Tall,
                    side: 0,
                    along: 0.5,
                    wide: c.between(1.2, 1.6),
                    high: c.between(2.6, 3.4),
                    sill: 0.0,
                });
                for side in [1, 3] {
                    house.openings.push(Opening {
                        kind: Kind::Tall,
                        side,
                        along: 0.5,
                        wide: 0.9,
                        high: 1.9,
                        sill: 0.34 * high,
                    });
                }
                bodies.push(house);
                if c.yes(0.5) {
                    let small = wide * c.between(0.45, 0.6);
                    bodies.push(Body {
                        wall: Stuff::Plaster,
                        roof: Stuff::Plaster,
                        frame: Stuff::Plaster,
                        form: Form::Grown,
                        place: [0.5 * wide + 0.3 * small, c.between(-1.0, 1.0)],
                        top: Top::Raised {
                            crown: Crown::Dome,
                            pitch: 0.0,
                        },
                        openings: vec![Opening {
                            kind: Kind::Tall,
                            side: 0,
                            along: 0.5,
                            wide: 0.9,
                            high: 2.0,
                            sill: 0.0,
                        }],
                        ..Body::new(Solid::Round { wide: small }, small * c.between(1.0, 1.4))
                    });
                }
            }
        }
        Building { bodies }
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

    /// Metres along a line of sight to the first face it meets, and how
    /// dark that face is.
    fn met(shape: &Shape, from: DVec3, way: DVec3) -> Option<(f64, f32)> {
        shape
            .meets(from, way, 1.0e6)
            .map(|m| (m.far, if m.inside { 1.0 } else { 0.0 }))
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
    fn buildings_sprung_from_seeds_keep_the_rules_and_differ() {
        let mut seen = Vec::new();
        for seed in 0..300 {
            let b = Building::sprung(seed);
            assert!(
                b.faults().is_empty(),
                "seed {seed}: {:?}\n{}",
                b.faults(),
                b.told()
            );
            let shape = b.shape();
            // A stupa is solid: there is nothing to go into.
            let solid = b
                .bodies
                .iter()
                .any(|b| b.wall == Stuff::Brick && b.openings.is_empty());
            assert!(
                solid || !shape.holes.is_empty(),
                "seed {seed} has no way in"
            );
            assert!(
                shape
                    .faces
                    .iter()
                    .all(|f| f.corners.iter().all(|c| c.is_finite())),
                "seed {seed}"
            );
            // The same seed, the same building; and it can be written out.
            assert_eq!(Building::sprung(seed), b);
            assert_eq!(Building::read(&b.told()).as_ref(), Ok(&b), "seed {seed}");
            if !seen.contains(&b) {
                seen.push(b);
            }
        }
        assert!(seen.len() > 290, "only {} of 300 differ", seen.len());
    }

    #[test]
    fn a_building_sprung_in_a_style_takes_its_parts_from_that_styles_set() {
        for style in Style::ALL {
            let set = style.set();
            let mut seen = Vec::new();
            for seed in 0..120 {
                let b = Building::sprung_in(style, seed);
                assert!(
                    b.faults().is_empty(),
                    "{style:?} {seed}: {:?}\n{}",
                    b.faults(),
                    b.told()
                );
                assert!(
                    style == Style::Stupa || !b.shape().holes.is_empty(),
                    "{style:?} {seed} has no way in"
                );
                for body in &b.bodies {
                    let what = format!("{style:?} {seed}:\n{}", b.told());
                    assert!(set.solids.contains(&body.solid.name()), "{what}");
                    assert!(set.forms.contains(&body.form), "{what}");
                    assert!(set.tops.contains(&body.top.name()), "{what}");
                    assert!(set.walls.contains(&body.wall), "{what}");
                    assert!(set.roofs.contains(&body.roof), "{what}");
                    for o in &body.openings {
                        assert!(set.openings.contains(&o.kind), "{what}");
                    }
                }
                if !seen.contains(&b) {
                    seen.push(b);
                }
            }
            assert!(
                seen.len() > 110,
                "{style:?}: only {} of 120 differ",
                seen.len()
            );
        }
    }

    #[test]
    fn a_ruin_is_lower_than_what_it_was_keeps_the_rules_and_leaves_its_stones() {
        for style in Style::ALL {
            for seed in 0..40 {
                let whole = Building::sprung_in(style, seed);
                let high = whole.shape().bounds().1.y;
                for by in [0.3, 0.6, 1.0] {
                    let ruin = whole.ruined(by, seed);
                    let what = format!("{style:?} {seed} by {by}:\n{}", ruin.told());
                    assert!(ruin.faults().is_empty(), "{:?}\n{what}", ruin.faults());
                    assert_eq!(ruin, ruin.clone().ruined(0.0, 1), "{what}");
                    assert_eq!(ruin, whole.ruined(by, seed), "{what}");
                    assert_eq!(Building::read(&ruin.told()).as_ref(), Ok(&ruin), "{what}");
                    let shape = ruin.shape();
                    assert!(shape.bounds().1.y < high, "{what}");
                    assert!(shape.faces.len() > 12, "{what}");
                    for f in &shape.faces {
                        assert!(f.corners.iter().all(|p| p.is_finite()), "{what}");
                    }
                    // Stones lie low on the ground.
                    if ruin
                        .bodies
                        .iter()
                        .any(|b| b.broken > 0.0 && b.wall != Stuff::Lattice)
                    {
                        let low = shape
                            .faces
                            .iter()
                            .filter(|f| f.corners.iter().all(|p| p.y < 1.7 && p.y > -0.2))
                            .count();
                        let out = low >= 16;
                        assert!(out, "{what}");
                    }
                }
            }
        }
    }

    #[test]
    fn segments_of_any_ways_slot_together_and_of_one_way_keep_to_its_set() {
        // Any ground storey, any storeys on it, any roof: no rule broken.
        for ground in Style::ALL {
            for middle in Style::ALL {
                for roof in Style::ALL {
                    for seed in 0..4 {
                        for storeys in [
                            &[][..],
                            &[middle][..],
                            &[middle, roof][..],
                            &[roof, middle, middle][..],
                        ] {
                            let b = Building::stacked(ground, storeys, roof, seed);
                            assert_eq!(b.bodies.len(), storeys.len() + 1);
                            assert!(
                                b.faults().is_empty(),
                                "{ground:?} {storeys:?} {roof:?} {seed}: {:?}\n{}",
                                b.faults(),
                                b.told()
                            );
                            assert!(b.shape().faces.len() > 12);
                            // Each storey stands higher than the one under it.
                            for k in 1..b.bodies.len() {
                                assert!(b.foot(k) > b.foot(k - 1));
                            }
                        }
                    }
                }
            }
        }
        // Of one way alone, every part is of that way's set.
        for style in Style::ALL {
            let set = style.set();
            let (least, most) = style.storeys();
            for n in least..=most {
                for seed in 0..40 {
                    let b = Building::stacked(style, &vec![style; n], style, seed);
                    let what = format!("{style:?} {n} {seed}:\n{}", b.told());
                    assert_eq!(b, Building::stacked(style, &vec![style; n], style, seed));
                    // What a storey stands on is a floor, not a roof.
                    let last = b.bodies.last().unwrap();
                    assert!(set.roofs.contains(&last.roof), "{what}");
                    for body in &b.bodies {
                        assert!(set.solids.contains(&body.solid.name()), "{what}");
                        assert!(set.forms.contains(&body.form), "{what}");
                        let carries = !std::ptr::eq(body, last);
                        assert!(carries || set.tops.contains(&body.top.name()), "{what}");
                        assert!(set.walls.contains(&body.wall), "{what}");

                        for o in &body.openings {
                            assert!(set.openings.contains(&o.kind), "{what}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_window_lets_one_through_and_a_wall_does_not_and_a_top_is_stood_on() {
        let b = one(Body {
            openings: vec![Opening {
                kind: Kind::Window,
                side: 0,
                along: 0.5,
                wide: 0.9,
                high: 1.2,
                sill: 1.0,
            }],
            ..Body::new(
                Solid::Box {
                    wide: 6.0,
                    deep: 5.0,
                },
                3.0,
            )
        });
        let shape = b.shape();
        let hole = shape.holes[0];
        assert_eq!(hole.kind, Kind::Window);
        assert!((hole.foot.y - 1.0).abs() < 1.0e-9);
        // From outside, at the height of the window, into its hollow: free.
        let outside = hole.foot + hole.out * 3.0 + DVec3::Y * 0.6;
        let within = hole.foot - hole.out * 0.2 + DVec3::Y * 0.6;
        assert!(shape.lets_pass(outside, within, 0.5));
        // The same a pace lower meets the wall under the sill.
        let lower = DVec3::Y * 1.0;
        assert!(!shape.lets_pass(outside - lower, within - lower, 0.5));
        // Its back stops one, and is told as the inside.
        let met = shape.meets(outside, -hole.out, 20.0).unwrap();
        assert!(met.inside && met.far > 3.0);
        // On its top one stands 3 m up; beside it, on nothing of it.
        assert_eq!(shape.floor(0.0, 0.0, 50.0).map(|y| y.round()), Some(3.0));
        assert_eq!(shape.floor(30.0, 0.0, 50.0), None);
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
