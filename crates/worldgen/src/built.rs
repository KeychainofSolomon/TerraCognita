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
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, FRAC_PI_8, PI, TAU};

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
    /// The ancient builders' skin: dark stone grown in great plates by what
    /// lives in it, without mortar or joint.
    Skin,
    /// The ancient builders' frame: black diamond of many small crystals.
    Diamond,
    /// Their stone with their writing cut in it, line over line.
    Script,
    /// Their stone with the chain cut in it, that runs along the foot of
    /// all they built.
    Chain,
    /// Their stone with a labyrinth in relief: their ceilings.
    Maze,
    /// Water lying still.
    Water,
    /// Water that shows a far place.
    Sight,
    /// Crystal that gives light.
    Glow,
}

impl Stuff {
    pub const ALL: [Stuff; 19] = [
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
        Stuff::Skin,
        Stuff::Diamond,
        Stuff::Script,
        Stuff::Chain,
        Stuff::Maze,
        Stuff::Water,
        Stuff::Sight,
        Stuff::Glow,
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
            Stuff::Skin => "skin",
            Stuff::Diamond => "diamond",
            Stuff::Script => "script",
            Stuff::Chain => "chain",
            Stuff::Maze => "maze",
            Stuff::Water => "water",
            Stuff::Sight => "sight",
            Stuff::Glow => "glow",
        }
    }

    /// Whether a wall can be made of it.
    pub fn walls(self) -> bool {
        !matches!(
            self,
            Stuff::Thatch
                | Stuff::Tile
                | Stuff::Slate
                | Stuff::Turf
                | Stuff::Copper
                | Stuff::Script
                | Stuff::Chain
                | Stuff::Maze
                | Stuff::Water
                | Stuff::Sight
                | Stuff::Glow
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
            Stuff::Stone | Stuff::Plaster | Stuff::Turf | Stuff::Skin | Stuff::Diamond => Some(0.0),
            Stuff::Copper => Some(10.0),
            Stuff::Timber => Some(30.0),
            Stuff::Thatch => Some(45.0),
            Stuff::Tile => Some(22.0),
            Stuff::Slate => Some(25.0),
            Stuff::Lattice
            | Stuff::Brick
            | Stuff::Framed
            | Stuff::Script
            | Stuff::Chain
            | Stuff::Maze
            | Stuff::Water
            | Stuff::Sight
            | Stuff::Glow => None,
        }
    }

    /// How far a roof of it reaches out beyond the wall, as a share of the
    /// way from the middle to the wall and in metres at the least; and how
    /// thick its edge is.
    fn eaves(self) -> (f64, f64, f64) {
        match self {
            Stuff::Thatch => (0.28, 0.55, 0.30),
            Stuff::Turf => (0.0, 0.25, 0.35),
            Stuff::Stone | Stuff::Plaster | Stuff::Skin | Stuff::Diamond => (0.0, 0.15, 0.12),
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
    /// A square whose corners are folded back twice in small square steps.
    Stepped {
        wide: f64,
    },
    /// Two squares laid across each other: eight points; `wide` from point
    /// to point.
    Star {
        wide: f64,
    },
    /// Bows side by side round a middle, as the leaves of a clover: three
    /// to twelve; `wide` across it at the bows.
    Lobed {
        wide: f64,
        lobes: usize,
    },
    /// A box with round corners.
    Soft {
        wide: f64,
        deep: f64,
    },
    /// A square at its foot and eight equal sides at its top: each corner
    /// is cut by a face that widens as it climbs, as a squinch does within.
    Broached {
        wide: f64,
    },
}

/// How far a stepped square's corner is folded back at each of its two
/// steps, as a share of its whole width; and the pieces to a quarter of it.
const FOLD: (f64, usize) = (0.085, 5);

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
    /// Swelling tiers, each smaller than the one under it, up to a bud.
    Budded,
    /// Eaves that sweep out, a neck, a swelling dome and a needle.
    Swept,
    /// A steep skirt, an upright drum and a small roof on it.
    Capped,
}

impl Crown {
    pub const ALL: [Crown; 11] = [
        Crown::Cone,
        Crown::Bell,
        Crown::Dome,
        Crown::LowDome,
        Crown::Ogive,
        Crown::Onion,
        Crown::Mansard,
        Crown::Tiered,
        Crown::Budded,
        Crown::Swept,
        Crown::Capped,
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
            Crown::Budded => "budded",
            Crown::Swept => "swept",
            Crown::Capped => "capped",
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
            Crown::Budded => {
                // Four swellings, the last drawn out to a point.
                let mut at = vec![(1.0, 0.0)];
                let (mut wide, mut high) = (1.0, 0.0);
                for _ in 0..3 {
                    let tall = 0.62 * wide;
                    for (w, h) in [(1.04, 0.3), (0.99, 0.62), (0.84, 0.88), (0.76, 1.0)] {
                        at.push((wide * w, (high + tall * h) * r));
                    }
                    high += tall;
                    wide *= 0.8;
                    at.push((wide, high * r));
                }
                for (w, h) in [
                    (1.06, 0.35),
                    (0.9, 0.85),
                    (0.5, 1.4),
                    (0.18, 1.75),
                    (0.0, 2.3),
                ] {
                    at.push((wide * w, (high + wide * h) * r));
                }
                return at;
            }
            Crown::Swept => {
                return [
                    (1.0, 0.0),
                    (0.84, 0.15),
                    (0.72, 0.31),
                    (0.64, 0.52),
                    (0.62, 0.74),
                    (0.70, 0.92),
                    (0.71, 1.08),
                    (0.64, 1.30),
                    (0.48, 1.54),
                    (0.28, 1.76),
                    (0.14, 2.02),
                    (0.08, 2.40),
                    (0.0, 3.10),
                ]
                .map(|(w, h)| (w, h * r))
                .to_vec();
            }
            Crown::Capped => {
                return vec![
                    (1.0, 0.0),
                    (0.50, 0.60 * r),
                    (0.44, 0.60 * r),
                    (0.44, 1.05 * r),
                    (0.60, 1.05 * r),
                    (0.0, 1.80 * r),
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
                    _ => (1.0 - s, r * s),
                }
            })
            .collect()
    }
}

/// What a body is: walls round an inside, or a piece of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made {
    Walls,
    /// A sheaf of tall crystals grown from one root.
    Crystals,
    /// A great ring standing on edge, to walk through.
    Ring,
    /// Pairs of curved ribs that lean towards each other and do not meet.
    Ribs,
    /// A causeway on an arch between two piers.
    Span,
    /// A great flight of steps between stepped cheeks, from its full height
    /// at the back down to the ground in front.
    Stair,
}

impl Made {
    pub const ALL: [Made; 6] = [
        Made::Walls,
        Made::Crystals,
        Made::Ring,
        Made::Ribs,
        Made::Span,
        Made::Stair,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Made::Walls => "walls",
            Made::Crystals => "crystals",
            Made::Ring => "ring",
            Made::Ribs => "ribs",
            Made::Span => "span",
            Made::Stair => "stair",
        }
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
    /// Three slabs one on another, each reaching further out; and every
    /// thin ring up the wall is two such slabs.
    Slabs,
}

impl Gallery {
    pub const ALL: [Gallery; 4] = [
        Gallery::None,
        Gallery::Ring,
        Gallery::Brackets,
        Gallery::Slabs,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Gallery::None => "none",
            Gallery::Ring => "ring",
            Gallery::Brackets => "brackets",
            Gallery::Slabs => "slabs",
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
    /// A door whose head swells out and then draws up to a tip.
    Ogee,
    /// A door whose head is three bows, the middle one highest.
    Foiled,
}

impl Kind {
    pub const ALL: [Kind; 8] = [
        Kind::Door,
        Kind::Window,
        Kind::Arch,
        Kind::Pointed,
        Kind::Tall,
        Kind::Niche,
        Kind::Ogee,
        Kind::Foiled,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::Door => "door",
            Kind::Window => "window",
            Kind::Arch => "arch",
            Kind::Pointed => "pointed",
            Kind::Tall => "tall",
            Kind::Niche => "niche",
            Kind::Ogee => "ogee",
            Kind::Foiled => "foiled",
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
    /// A narrow sloping roof of its own running round it under its top,
    /// over whatever stands higher: of what it is made.
    pub skirt: Option<Stuff>,
    /// Of a body of the ancient builders: how much of its skin is gone,
    /// from 0, undamaged, to 1, when the black frame stands bare.
    pub bared: f64,
    /// Buttresses round its foot, leaning on it and thinning upward.
    pub fins: usize,
    /// Whether it is walls, or one of the ancient builders' own pieces,
    /// which fill the outline's width and depth and the body's height.
    pub made: Made,
    /// Whether its ways in at the front lead through to an inside
    /// ([`crate::within`]) in place of ending in the dark.
    pub through: bool,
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
            skirt: None,
            bared: 0.0,
            fins: 0,
            made: Made::Walls,
            through: false,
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
            Solid::Lobed { lobes, .. } => lobes.clamp(3, 12),
            Solid::Stepped { .. } => 4 * FOLD.1,
            Solid::Star { .. } => 16,
            Solid::Soft { .. } | Solid::Broached { .. } => 8,
            _ => 4,
        }
    }

    /// Whether a side is one to lay openings on: not the folds, the round
    /// corners or the cut corners between its great sides.
    pub fn bears(&self, side: usize) -> bool {
        match self.solid {
            Solid::Stepped { .. } => side.is_multiple_of(FOLD.1),
            Solid::Soft { .. } | Solid::Broached { .. } => side.is_multiple_of(2),
            _ => true,
        }
    }

    /// Into how many pieces each side of its outline is divided: one where
    /// all its sides are straight.
    fn per(&self) -> usize {
        match self.solid {
            Solid::Box { .. }
            | Solid::Sided { .. }
            | Solid::Stepped { .. }
            | Solid::Star { .. }
            | Solid::Broached { .. } => 1,
            _ => ROUND,
        }
    }

    fn bent(&self) -> bool {
        self.per() > 1
    }

    /// A corner of its outline at its foot, counted round from the left end
    /// of its front; any whole number, round and round.
    fn corner(&self, k: isize) -> DVec3 {
        self.corner_up(k, 0.0)
    }

    /// The same at a share of its height, for an outline that changes on
    /// its way up.
    fn corner_up(&self, k: isize, up: f64) -> DVec3 {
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
            Solid::Stepped { wide } => {
                let (w, d) = (0.5 * wide, FOLD.0 * wide);
                let a = w - 2.0 * d;
                let (x, z) = [(-a, w), (a, w), (a, w - d), (a + d, w - d), (a + d, a)]
                    [side as usize % FOLD.1];
                quarters(side as usize / FOLD.1, x, z)
            }
            Solid::Star { wide } => {
                let r = 0.5 * wide;
                let valley = r * FRAC_PI_4.cos() / FRAC_PI_8.cos();
                on(
                    side as f64 * FRAC_PI_8 - FRAC_PI_4,
                    if side % 2 == 0 { r } else { valley },
                )
            }
            Solid::Lobed { wide, .. } => {
                // Each bow is part of a round about a middle of its own;
                // two neighbours meet on the line halfway between them.
                let half = PI / sides as f64;
                let bow = 1.15 * half.sin();
                let far = 0.5 * wide / (1.0 + bow);
                let meet = half.cos() + (bow * bow - half.sin().powi(2)).sqrt();
                let open = (meet * half.sin()).atan2(meet * half.cos() - 1.0);
                let way = side as f64 * 2.0 * half;
                on(way, far) + on(way + open * (2.0 * t - 1.0), far * bow)
            }
            Solid::Soft { wide, deep } => {
                let r = 0.28 * wide.min(deep);
                let quarter = side as usize / 2;
                let (w, d) = if quarter.is_multiple_of(2) {
                    (0.5 * wide, 0.5 * deep)
                } else {
                    (0.5 * deep, 0.5 * wide)
                };
                if side % 2 == 0 {
                    quarters(quarter, (w - r) * (2.0 * t - 1.0), d)
                } else {
                    let (sin, cos) = (FRAC_PI_2 * t).sin_cos();
                    quarters(quarter, w - r + r * sin, d - r + r * cos)
                }
            }
            Solid::Broached { wide } => {
                let w = 0.5 * wide;
                let half = w * (0.92 + (FRAC_PI_8.tan() - 0.92) * up.clamp(0.0, 1.0));
                quarters(
                    side as usize / 2,
                    if side % 2 == 0 { -half } else { half },
                    w,
                )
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
            | Solid::Soft { wide, deep }
            | Solid::Stadium { wide, deep } => wide.min(deep),
            Solid::Round { wide } | Solid::Stepped { wide } | Solid::Broached { wide } => wide,
            Solid::Star { wide } => wide * FRAC_PI_4.cos() / FRAC_PI_8.cos(),
            // Between the meetings of its bows.
            Solid::Lobed { .. } => 2.0 * self.corner(0).length(),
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

    /// How high its gallery is; stacked slabs are as thick as they reach.
    fn edge(&self) -> f64 {
        let slabs = if self.gallery == Gallery::Slabs {
            0.7 * self.steps_out()
        } else {
            0.0
        };
        RING.1.max(0.06 * self.high).max(slabs).min(0.4 * self.high)
    }

    /// A skirt of this stuff on this body: how high over the foot it leaves
    /// the wall, how far it reaches out, and how far it comes down.
    fn skirts(&self, stuff: Stuff) -> (f64, f64, f64) {
        let under = if self.steps_out() > 0.0 {
            self.edge()
        } else {
            0.0
        };
        let reach = (0.13 * self.narrow()).clamp(0.5, 1.2);
        let pitch = (stuff.sheds_from().unwrap_or(30.0) + 6.0).max(32.0);
        let down = reach * pitch.to_radians().tan();
        (self.high - under - 0.05, reach, down)
    }

    /// Whether a skirt of this stuff would leave its ways in clear.
    fn clears(&self, stuff: Stuff) -> bool {
        let (root, _, down) = self.skirts(stuff);
        root - down > 0.0
            && self
                .openings
                .iter()
                .all(|o| o.sill > 0.3 || o.sill + o.high < root - down)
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
    pub(crate) fn wall(&self, u: f64, h: f64, out: f64) -> (DVec3, DVec3) {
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
        let up = t;
        let t = x - k as f64;
        let at = |i: isize| self.corner_up(k as isize + i, up);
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

    /// Whether a place in its own frame, at a height over its foot, lies so
    /// far inside its wall.
    pub(crate) fn holds(&self, x: f64, z: f64, h: f64, within: f64) -> bool {
        let n = self.sides() * self.per();
        let at = |k: usize| self.wall(k as f64 / self.per() as f64, h, -within).0;
        let mut inside = false;
        for k in 0..n {
            let (a, b) = (at(k), at(if k + 1 == n { 0 } else { k + 1 }));
            if (a.z > z) != (b.z > z) && x < a.x + (z - a.z) / (b.z - a.z) * (b.x - a.x) {
                inside = !inside;
            }
        }
        inside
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

    /// The level way an opening faces: square to the line between its two
    /// sides.
    fn faces(&self, o: &Opening) -> DVec3 {
        let (from, to) = self.span(o);
        let along = self.wall(to, 0.0, 0.0).0 - self.wall(from, 0.0, 0.0).0;
        DVec3::new(-along.z, 0.0, along.x).normalize_or_zero()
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
            Kind::Ogee => {
                let x = (2.0 * off / w).abs().min(1.0);
                let up = if x > 0.5 {
                    0.5 * (1.0 - (2.0 * x - 1.0).powi(2)).max(0.0).sqrt()
                } else {
                    1.0 - 0.5 * (1.0 - (1.0 - 2.0 * x).powi(2)).max(0.0).sqrt()
                };
                straight + (o.sill + o.high - straight) * up
            }
            Kind::Foiled => {
                let x = (2.0 * off / w).abs().min(1.0);
                let up = if x > 0.42 {
                    0.55 * (1.0 - ((x - 0.6) / 0.4).powi(2)).max(0.0).sqrt()
                } else {
                    0.55 + 0.45 * (1.0 - (x / 0.42).powi(2)).max(0.0).sqrt()
                };
                straight + (o.sill + o.high - straight) * up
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
            Kind::Ogee => top - 0.95 * o.wide,
            Kind::Foiled => top - 0.8 * o.wide,
            _ => top,
        }
        .max(o.sill)
    }
}

/// A place told for the front quarter of an outline, to the right and to
/// the front, carried round to another quarter.
fn quarters(quarter: usize, x: f64, z: f64) -> DVec3 {
    match quarter % 4 {
        0 => DVec3::new(x, 0.0, z),
        1 => DVec3::new(z, 0.0, -x),
        2 => DVec3::new(-x, 0.0, -z),
        _ => DVec3::new(-z, 0.0, x),
    }
}

/// What a pattern on a face must know of the whole it lies on: a line of
/// writing where its stone begins and ends, a chain where the ground is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mark {
    /// The height it stands on, and metres from there to its top; nought
    /// where it tells nothing.
    pub foot: f32,
    pub high: f32,
    /// Its middle, along it, and how wide it is. Of a pool, `mid` and
    /// `foot` are the middle, right and front, and `wide` the radius.
    pub mid: f32,
    pub wide: f32,
    /// Which saying is cut in it, or what a pool shows.
    pub says: u16,
}

/// One flat piece of a building's surface.
#[derive(Clone, Copy, Debug)]
pub struct Face {
    pub mark: Mark,
    pub corners: [DVec3; 3],
    /// Outward.
    pub normal: DVec3,
    pub stuff: Stuff,
    /// From 0 to 1: how far inside an opening it lies, where no light comes.
    pub dark: f32,
    /// From 0 to 1: how far plants have taken the body it belongs to.
    pub grown: f32,
    /// From 0 to 1: how much of the ancient builders' skin is gone from the
    /// body it belongs to; [`lost`] says where.
    pub bared: f32,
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
    /// The mark the next faces get.
    pub mark: Mark,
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

    pub(crate) fn three(&mut self, corners: [DVec3; 3], out: DVec3, stuff: Stuff, dark: f32) {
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
            mark: self.mark,
            corners,
            normal,
            stuff,
            dark,
            grown: 0.0,
            bared: 0.0,
        });
    }

    pub(crate) fn four(&mut self, c: [DVec3; 4], out: DVec3, stuff: Stuff, dark: f32) {
        let before = self.mark;
        if matches!(stuff, Stuff::Script | Stuff::Chain) {
            // As wide and as high as this one stone is.
            let n = (c[1] - c[0]).cross(c[2] - c[0]);
            let n = if n.dot(out) < 0.0 { -n } else { n };
            let n = n.normalize_or_zero();
            let across = if n.y.abs() < 0.95 {
                DVec3::Y.cross(n).normalize()
            } else {
                DVec3::X
            };
            let ends = |f: &dyn Fn(DVec3) -> f64| {
                let of = c.map(f);
                let low = of.into_iter().fold(f64::MAX, f64::min);
                (low, of.into_iter().fold(f64::MIN, f64::max) - low)
            };
            let (left, wide) = ends(&|p| p.dot(across));
            let (foot, high) = ends(&|p| p.y);
            self.mark = Mark {
                foot: foot as f32,
                high: high as f32,
                mid: (left + 0.5 * wide) as f32,
                wide: wide as f32,
                says: before.says,
            };
        }
        self.three([c[0], c[1], c[2]], out, stuff, dark);
        self.three([c[0], c[2], c[3]], out, stuff, dark);
        self.mark = before;
    }

    /// A block between two heights over a level outline.
    pub(crate) fn block(&mut self, outline: &[DVec3], low: f64, high: f64, stuff: Stuff) {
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
    pub(crate) fn beam(&mut self, from: DVec3, to: DVec3, thick: f64, stuff: Stuff) {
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
            if b.columns && !matches!(b.wall, Stuff::Stone | Stuff::Timber | Stuff::Diamond) {
                faults.push(format!("{name}: no columns are made of {}.", b.wall.name()));
            }
            let (pitch, domed) = match b.top {
                Top::Flat { .. } => (0.0, false),
                Top::Ridge { pitch } | Top::Hip { pitch } | Top::Shed { pitch } => (pitch, false),
                Top::Raised { crown, pitch } if crown.pitched() => (pitch, false),
                // Their lowest slope is steep.
                Top::Raised {
                    crown: Crown::Mansard | Crown::Tiered | Crown::Capped,
                    ..
                } => (48.0, false),
                // Its eaves lie flattest, and what is laid on it must bend.
                Top::Raised {
                    crown: Crown::Swept,
                    ..
                } => (43.0, true),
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
            if let Some(stuff) = b.skirt {
                if stuff.sheds_from().is_none() {
                    faults.push(format!("{name}: no skirt is made of {}.", stuff.name()));
                }
                if !b.clears(stuff) {
                    faults.push(format!("{name}: its skirt hangs before a way in."));
                }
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
        let mut decks: Vec<Vec<[DVec3; 2]>> = Vec::with_capacity(self.bodies.len());
        for (i, body) in self.bodies.iter().enumerate() {
            let mut own = Shape::default();
            // The black frame under the ancient builders' skin.
            let mut bones = Bones::default();
            // From its own frame to the building's.
            let (s, c) = body.turn.to_radians().sin_cos();
            let foot = self.foot(i);
            let turned = |v: DVec3| DVec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c);
            let at_place = DVec3::new(body.place[0], foot, body.place[1]);
            let placed = |p: DVec3| turned(p) + at_place;
            let skinned = body.wall == Stuff::Skin;
            // A spike does not outlast the skin it stands on.
            let spikeless;
            let body = if skinned && body.bared > 0.3 && body.finial > 0.0 {
                spikeless = Body {
                    finial: 0.0,
                    ..body.clone()
                };
                &spikeless
            } else {
                body
            };
            if body.made != Made::Walls {
                piece_of(body, &mut own, &mut bones);
            } else {
                if body.columns {
                    columns(body, &mut own);
                } else {
                    walls(body, &mut own);
                }
                rings(body, &mut own);
                top(body, &mut own);
                fins(body, &mut own, &mut bones);
                if skinned && body.bared > 0.0 {
                    frame(body, &mut bones);
                }
            }
            decks.push(bones.deck.iter().map(|d| d.map(placed)).collect());
            if skinned
                && let Stands::On(under) = body.stands
                && let Some(deck) = decks.get(under)
            {
                // Bare, it is rooted in the frame that carries it.
                for &foot in &bones.feet {
                    let at = placed(foot);
                    let near = |&[a, b]: &[DVec3; 2]| {
                        let t = (at - a).dot(b - a) / (b - a).length_squared().max(1.0e-9);
                        a.lerp(b, t.clamp(0.0, 1.0))
                    };
                    let to = deck
                        .iter()
                        .map(near)
                        .min_by(|p, q| (*p - at).length().total_cmp(&(*q - at).length()));
                    let Some(to) = to else { continue };
                    if (to - at).length() > 0.1 && lost(at, body.bared) > 0.0 {
                        let mut root = Shape::default();
                        shard(at, to, 0.55, &mut root);
                        shape.faces.append(&mut root.faces);
                    }
                }
            }
            if skinned {
                // Whole, a building of theirs is stone all over.
                for face in &mut own.faces {
                    if face.stuff == Stuff::Diamond {
                        face.stuff = Stuff::Skin;
                    }
                }
                if body.bared > 0.0 {
                    own.faces.append(&mut bones.struts.faces);
                    // Crystals grow out only where no skin holds them in.
                    for (at, size) in bones.knots {
                        if lost(placed(at), body.bared) > 0.02 {
                            knot(at, size, &mut own);
                        }
                    }
                }
            }
            if let Stands::Stilts(high) = body.stands {
                stilts(body, high, &mut own);
            }
            if body.broken > 0.0 {
                broken(body, i, &mut own);
            }
            // Every mass of theirs has the chain at its foot and writing
            // under its edge.
            let whole = Mark {
                foot: foot as f32,
                high: if skinned && body.made == Made::Walls {
                    body.high as f32
                } else {
                    0.0
                },
                ..Mark::default()
            };
            let faces = own.faces.iter().map(|f| Face {
                mark: if f.stuff == Stuff::Skin {
                    whole
                } else {
                    f.mark
                },
                corners: f.corners.map(placed),
                normal: turned(f.normal),
                grown: body.growth.clamp(0.0, 1.0) as f32,
                ..*f
            });
            if skinned && body.bared > 0.0 {
                for face in faces {
                    peeled(face, body.bared, &mut shape.faces);
                }
            } else {
                shape.faces.extend(faces);
            }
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

    /// The same building with so much of the ancient builders' skin gone,
    /// from 0 to 1; what is not theirs is left as it is.
    pub fn laid_bare(mut self, by: f64) -> Building {
        for b in &mut self.bodies {
            if b.wall == Stuff::Skin {
                b.bared = by.clamp(0.0, 1.0);
            }
        }
        self
    }

    /// The four tiers of the ancient builders' monoliths, from the ground
    /// up, with the four segments there are for each.
    pub const TIERS: [(&'static str, [&'static str; 4]); 4] = [
        ("base", ["terraced", "four towers", "arcaded", "rooted"]),
        ("middle", ["slab", "winged", "pillared", "cloven"]),
        (
            "upper middle",
            ["drum", "ziggurat", "four arches", "crystal collar"],
        ),
        ("top", ["dome", "needle", "ring", "claws"]),
    ];

    /// A monolith of the ancient builders: for each tier from the ground up
    /// which of its four segments it has, or none; `wide` is metres across
    /// the first of them. Any segment slots in on any other.
    pub fn monolith(tiers: [Option<usize>; 4], wide: f64) -> Building {
        let mut bodies = Vec::new();
        let (mut seat, mut wide) = (None, wide.clamp(8.0, 80.0));
        for (tier, pick) in tiers.into_iter().enumerate() {
            if let Some(pick) = pick {
                let (on, next) = monolith_tier(tier, pick % 4, wide, seat, &mut bodies);
                (seat, wide) = (Some(on), next);
            }
        }
        if bodies.is_empty() {
            return Building::monolith([Some(0), None, None, None], wide);
        }
        Building { bodies }
    }

    /// The ancient builders' own pieces, each undamaged; [`Building::laid_bare`]
    /// takes their skin away.
    pub fn builders_pieces() -> Vec<(&'static str, Building)> {
        let skin = |solid: Solid, high: f64| Body {
            wall: Stuff::Skin,
            roof: Stuff::Skin,
            frame: Stuff::Diamond,
            ..Body::new(solid, high)
        };
        let door =
            |b: &mut Body, wide: f64, high: f64| open(b, Kind::Arch, 0, 0.5, wide, high, 0.0);
        let mut bastion = Body {
            lean: 0.16,
            gallery: Gallery::Slabs,
            courses: 1,
            fins: 12,
            plinth: 0.9,
            ..skin(
                Solid::Box {
                    wide: 14.0,
                    deep: 12.0,
                },
                13.0,
            )
        };
        door(&mut bastion, 2.6, 4.6);
        for side in [1, 2, 3] {
            open(&mut bastion, Kind::Tall, side, 0.5, 1.2, 4.0, 2.0);
        }
        let mut upper = Body {
            stands: Stands::On(0),
            lean: 0.1,
            gallery: Gallery::Slabs,
            top: Top::Raised {
                crown: Crown::LowDome,
                pitch: 50.0,
            },
            finial: 2.4,
            ..skin(
                Solid::Sided {
                    wide: 8.0,
                    sides: 8,
                },
                6.0,
            )
        };
        for side in 0..8 {
            open(&mut upper, Kind::Tall, side, 0.5, 0.9, 3.2, 1.0);
        }
        let mut colossus = Body {
            lean: 0.28,
            form: Form::FlaredFoot,
            gallery: Gallery::Slabs,
            courses: 2,
            fins: 8,
            ..skin(Solid::Round { wide: 9.0 }, 26.0)
        };
        door(&mut colossus, 1.8, 3.6);
        let crowned = Body {
            stands: Stands::On(0),
            made: Made::Crystals,
            ..skin(Solid::Round { wide: 5.2 }, 9.0)
        };
        let of = |made: Made, wide: f64, deep: f64, high: f64| Building {
            bodies: vec![Body {
                made,
                ..skin(Solid::Box { wide, deep }, high)
            }],
        };
        vec![
            (
                "bastion",
                Building {
                    bodies: vec![bastion, upper],
                },
            ),
            (
                "crystal tower",
                Building {
                    bodies: vec![colossus, crowned],
                },
            ),
            ("crystal sheaf", of(Made::Crystals, 9.0, 9.0, 14.0)),
            ("great ring", of(Made::Ring, 14.0, 2.4, 13.5)),
            ("leaning ribs", of(Made::Ribs, 13.0, 8.0, 9.0)),
            ("causeway", of(Made::Span, 18.0, 5.0, 11.0)),
        ]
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
            if b.wall == Stuff::Skin {
                b.bared = (b.bared + by * c.between(0.4, 0.8)).min(1.0);
            }
            if !carries {
                b.broken = (by * c.between(0.6, 1.2)).clamp(0.05, 1.0);
                b.finial = 0.0;
            }
        }
        Building { bodies }
    }
}

/// One tier of a monolith, `w` metres wide, put on the body that carries it
/// or on the ground. Gives back the body the next tier stands on, and how
/// wide that may be.
fn monolith_tier(
    tier: usize,
    pick: usize,
    w: f64,
    seat: Option<usize>,
    bodies: &mut Vec<Body>,
) -> (usize, f64) {
    let ground = seat.map_or(Stands::Ground, Stands::On);
    let first = bodies.len();
    let skin = |solid: Solid, high: f64| Body {
        wall: Stuff::Skin,
        roof: Stuff::Skin,
        frame: Stuff::Diamond,
        gallery: Gallery::Slabs,
        stands: ground,
        ..Body::new(solid, high)
    };
    let boxed = |wide: f64, deep: f64| Solid::Box { wide, deep };
    let eight = |wide: f64| Solid::Sided { wide, sides: 8 };
    let made = |made: Made, wide: f64, deep: f64, high: f64| Body {
        made,
        gallery: Gallery::None,
        ..skin(boxed(wide, deep), high)
    };
    // The way in: high enough to make one feel small.
    let portal = |b: &mut Body, wide: f64, high: f64| {
        open(b, Kind::Arch, 0, 0.5, wide.max(1.8), high.max(3.2), 0.0);
    };
    // Slits, so many to a side.
    let slits = |b: &mut Body, many: usize, wide: f64, low: f64, high: f64| {
        for side in 0..b.sides() {
            for k in 0..many {
                let along = (k as f64 + 1.0) / (many as f64 + 1.0);
                open(b, Kind::Tall, side, along, wide.max(0.8), high, low);
            }
        }
    };
    let dome = |crown: Crown| Top::Raised { crown, pitch: 72.0 };
    match (tier, pick) {
        // ---- bases
        (0, 0) => {
            // A terrace with a great stair, and on it a folded mass.
            let step = 0.11 * w;
            bodies.push(Body {
                lean: 0.05,
                ..skin(boxed(w, 0.92 * w), step)
            });
            let mut mass = Body {
                stands: Stands::On(first),
                lean: 0.14,
                fins: 8,
                courses: 1,
                ..skin(Solid::Stepped { wide: 0.72 * w }, 0.3 * w)
            };
            portal(&mut mass, 0.1 * w, 0.17 * w);
            bodies.push(mass);
            bodies.push(Body {
                place: [0.0, 0.46 * w + 0.17 * w],
                ..made(Made::Stair, 0.34 * w, 0.4 * w, step)
            });
            (first + 1, 0.58 * w)
        }
        (0, 1) => {
            // A leaning mass held between four towers.
            let mut mass = Body {
                lean: 0.15,
                courses: 1,
                plinth: 0.03 * w,
                ..skin(boxed(0.8 * w, 0.8 * w), 0.36 * w)
            };
            portal(&mut mass, 0.12 * w, 0.22 * w);
            bodies.push(mass);
            for (x, z) in [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let mut tower = Body {
                    place: [x * 0.4 * w, z * 0.4 * w],
                    lean: 0.24,
                    courses: 2,
                    top: dome(Crown::LowDome),
                    finial: 0.04 * w,
                    ..skin(eight(0.27 * w), 0.46 * w)
                };
                slits(&mut tower, 1, 0.02 * w, 0.27 * w, 0.09 * w);
                bodies.push(tower);
            }
            (first, 0.5 * w)
        }
        (0, 2) => {
            // A core with a causeway on arches along each of its sides.
            let mut core = Body {
                lean: 0.04,
                courses: 1,
                ..skin(boxed(0.64 * w, 0.64 * w), 0.38 * w)
            };
            portal(&mut core, 0.1 * w, 0.19 * w);
            bodies.push(core);
            for (x, z, turn) in [
                (0.0, 1.0, 0.0),
                (1.0, 0.0, 90.0),
                (0.0, -1.0, 180.0),
                (-1.0, 0.0, 270.0),
            ] {
                bodies.push(Body {
                    place: [x * 0.4 * w, z * 0.4 * w],
                    turn,
                    ..made(Made::Span, 0.66 * w, 0.18 * w, 0.34 * w)
                });
            }
            (first, 0.62 * w)
        }
        (0, _) => {
            // Bows like the roots of a great tree, spread in the ground.
            let mut root = Body {
                form: Form::FlaredFoot,
                lean: 0.2,
                courses: 2,
                ..skin(
                    Solid::Lobed {
                        wide: 0.84 * w,
                        lobes: 8,
                    },
                    0.42 * w,
                )
            };
            portal(&mut root, 0.09 * w, 0.17 * w);
            bodies.push(root);
            (first, 0.56 * w)
        }
        // ---- middles
        (1, 0) => {
            // One leaning slab of a block, slit from foot to edge.
            let mut slab = Body {
                lean: 0.1,
                courses: 1,
                fins: 8,
                ..skin(boxed(0.92 * w, 0.8 * w), 0.56 * w)
            };
            slits(&mut slab, 3, 0.045 * w, 0.08 * w, 0.3 * w);
            bodies.push(slab);
            (first, 0.74 * w)
        }
        (1, 1) => {
            // A core with a lower wing on each side.
            let mut core = Body {
                lean: 0.1,
                courses: 1,
                ..skin(boxed(0.62 * w, 0.62 * w), 0.62 * w)
            };
            slits(&mut core, 2, 0.04 * w, 0.42 * w, 0.12 * w);
            bodies.push(core);
            for (x, z, turn) in [
                (0.0, 1.0, 0.0),
                (1.0, 0.0, 90.0),
                (0.0, -1.0, 180.0),
                (-1.0, 0.0, 270.0),
            ] {
                let mut wing = Body {
                    place: [x * 0.34 * w, z * 0.34 * w],
                    turn,
                    lean: 0.16,
                    ..skin(boxed(0.34 * w, 0.3 * w), 0.4 * w)
                };
                open(&mut wing, Kind::Arch, 0, 0.5, 0.1 * w, 0.24 * w, 0.0);
                bodies.push(wing);
            }
            (first, 0.54 * w)
        }
        (1, 2) => {
            // Twelve square piers round a dark core, under one great lid.
            let high = 0.44 * w;
            let mut core = Body {
                gallery: Gallery::None,
                ..skin(boxed(0.36 * w, 0.36 * w), high)
            };
            open(&mut core, Kind::Arch, 0, 0.5, 0.1 * w, 0.28 * w, 0.0);
            slits(&mut core, 1, 0.05 * w, 0.06 * w, 0.24 * w);
            core.openings
                .retain(|o| o.side != 0 || o.kind == Kind::Arch);
            bodies.push(core);
            for k in 0..4 {
                for (x, z) in [(-0.41, 0.41), (-0.137, 0.41), (0.137, 0.41)] {
                    let (x, z) = [(x, z), (z, -x), (-x, -z), (-z, x)][k];
                    bodies.push(Body {
                        place: [x * w, z * w],
                        lean: 0.12,
                        ..skin(boxed(0.12 * w, 0.12 * w), high)
                    });
                }
            }
            bodies.push(Body {
                stands: Stands::On(first),
                ..skin(boxed(0.98 * w, 0.98 * w), 0.12 * w)
            });
            (bodies.len() - 1, 0.78 * w)
        }
        (1, _) => {
            // Split from top to foot, crystal standing in the cleft, and
            // held together by the lid.
            let high = 0.56 * w;
            for x in [-1.0, 1.0] {
                let mut half = Body {
                    place: [x * 0.31 * w, 0.0],
                    lean: 0.07,
                    courses: 2,
                    ..skin(boxed(0.36 * w, 0.84 * w), high)
                };
                slits(&mut half, 1, 0.05 * w, 0.14 * w, 0.24 * w);
                bodies.push(half);
            }
            for z in [0.3, 0.0, -0.3] {
                bodies.push(Body {
                    place: [0.0, z * w],
                    ..made(Made::Crystals, 0.26 * w, 0.26 * w, 0.97 * high)
                });
            }
            bodies.push(Body {
                stands: Stands::On(first),
                ..skin(boxed(0.98 * w, 0.84 * w), 0.1 * w)
            });
            (bodies.len() - 1, 0.72 * w)
        }
        // ---- upper middles
        (2, 0) => {
            let mut drum = Body {
                lean: 0.12,
                fins: 8,
                courses: 1,
                ..skin(eight(0.96 * w), 0.56 * w)
            };
            slits(&mut drum, 1, 0.07 * w, 0.1 * w, 0.28 * w);
            bodies.push(drum);
            (first, 0.68 * w)
        }
        (2, 1) => {
            for (k, by) in [0.96, 0.76, 0.57].into_iter().enumerate() {
                bodies.push(Body {
                    stands: if k == 0 {
                        ground
                    } else {
                        Stands::On(first + k - 1)
                    },
                    lean: 0.1,
                    ..skin(Solid::Stepped { wide: by * w }, 0.19 * w)
                });
            }
            (first + 2, 0.46 * w)
        }
        (2, 2) => {
            // Two causeways crossed: open to all four winds.
            for (turn, high) in [(0.0, 0.64 * w), (90.0, 0.63 * w)] {
                bodies.push(Body {
                    turn,
                    ..made(Made::Span, 0.94 * w, 0.4 * w, high)
                });
            }
            bodies.push(Body {
                stands: Stands::On(first),
                ..skin(boxed(0.62 * w, 0.62 * w), 0.09 * w)
            });
            (first + 2, 0.56 * w)
        }
        (2, _) => {
            // A drum in a collar of crystals.
            let mut drum = Body {
                lean: 0.12,
                courses: 1,
                ..skin(Solid::Round { wide: 0.6 * w }, 0.6 * w)
            };
            slits(&mut drum, 1, 0.05 * w, 0.36 * w, 0.13 * w);
            bodies.push(drum);
            for k in 0..6 {
                let a = TAU * (k as f64 + 0.5) / 6.0;
                bodies.push(Body {
                    place: [0.36 * w * a.sin(), 0.36 * w * a.cos()],
                    turn: a.to_degrees(),
                    ..made(
                        Made::Crystals,
                        0.25 * w,
                        0.25 * w,
                        w * if k % 2 == 0 { 0.46 } else { 0.34 },
                    )
                });
            }
            (first, 0.5 * w)
        }
        // ---- tops
        (_, 0) => {
            let mut drum = Body {
                lean: 0.08,
                top: dome(Crown::Dome),
                finial: 0.3 * w,
                ..skin(eight(0.92 * w), 0.4 * w)
            };
            slits(&mut drum, 1, 0.09 * w, 0.07 * w, 0.2 * w);
            bodies.push(drum);
            (first, 0.4 * w)
        }
        (_, 1) => {
            let mut needle = Body {
                form: Form::FlaredFoot,
                lean: 0.4,
                courses: 3,
                top: dome(Crown::Cone),
                finial: 0.16 * w,
                ..skin(eight(0.74 * w), 1.5 * w)
            };
            slits(&mut needle, 1, 0.05 * w, 0.16 * w, 0.26 * w);
            bodies.push(needle);
            (first, 0.3 * w)
        }
        (_, 2) => {
            bodies.push(skin(boxed(0.96 * w, 0.5 * w), 0.16 * w));
            bodies.push(Body {
                stands: Stands::On(first),
                ..made(Made::Ring, 0.92 * w, 0.17 * w, 0.96 * w)
            });
            (first, 0.4 * w)
        }
        _ => {
            // Four curved claws closing over a crystal.
            bodies.push(skin(eight(1.0 * w), 0.14 * w));
            for turn in [45.0, 135.0] {
                bodies.push(Body {
                    stands: Stands::On(first),
                    turn,
                    ..made(Made::Ribs, 0.88 * w, 3.9_f64.min(0.2 * w), 0.8 * w)
                });
            }
            bodies.push(Body {
                stands: Stands::On(first),
                ..made(Made::Crystals, 0.42 * w, 0.42 * w, 0.9 * w)
            });
            (first, 0.3 * w)
        }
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
    if !body.columns && body.made == Made::Walls {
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

/// The black frame of a body: its struts, and the places where they meet
/// and crystals grow out, with how large.
#[derive(Default)]
struct Bones {
    struts: Shape,
    knots: Vec<(DVec3, f64)>,
    /// Struts along its top, for what stands on it to hold on to.
    deck: Vec<[DVec3; 2]>,
    /// The places it stands on.
    feet: Vec<DVec3>,
}

/// How far inside a body the ancient builders' frame lies under the skin.
const UNDER: f64 = 0.22;

/// Whether the ancient builders' skin is gone at a place of a building, and
/// by how much: above 0 it is gone, and just below lies the rim of the
/// wound. The same place, the same answer, so that the shape and its
/// picture agree.
pub fn lost(at: DVec3, bared: f64) -> f64 {
    if bared <= 0.0 {
        return -1.0;
    }
    if bared >= 0.98 {
        return 1.0;
    }
    let part = |p: DVec3, seed: u64| {
        let (i, f) = (p.floor(), p - p.floor());
        let f = f * f * (DVec3::splat(3.0) - 2.0 * f);
        let mut sum = 0.0;
        for k in 0..8u64 {
            let o = DVec3::new((k & 1) as f64, (k >> 1 & 1) as f64, (k >> 2) as f64);
            let c = i + o;
            let mut h = (c.x as i64 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
                ^ (c.y as i64 as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f)
                ^ (c.z as i64 as u64).wrapping_mul(0x1656_67b1_9e37_79f9)
                ^ seed;
            h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            h ^= h >> 31;
            let w = DVec3::ONE - o + (2.0 * o - DVec3::ONE) * f;
            sum += w.x * w.y * w.z * (h & 0xffff) as f64 / 65_535.0;
        }
        sum
    };
    let whole = 0.62 * part(at / 3.4, 1) + 0.27 * part(at / 1.25, 2) + 0.11 * part(at / 0.4, 3);
    whole - (0.80 - 0.60 * bared)
}

/// A face of a body whose skin is partly or wholly gone: skin is cut small
/// and left out where it is lost, and what stays shows its inner side.
fn peeled(face: Face, bared: f64, into: &mut Vec<Face>) {
    if face.stuff != Stuff::Skin {
        into.push(face);
        return;
    }
    if bared >= 0.98 {
        return;
    }
    let mut left = vec![face.corners];
    while let Some(c) = left.pop() {
        let long = |k: usize| (c[(k + 1) % 3] - c[k]).length();
        let k = (0..3).fold(0, |a, b| if long(b) > long(a) { b } else { a });
        if long(k) > 0.9 {
            let (a, b, d) = (c[k], c[(k + 1) % 3], c[(k + 2) % 3]);
            let m = 0.5 * (a + b);
            left.push([a, m, d]);
            left.push([m, b, d]);
            continue;
        }
        let middle = (c[0] + c[1] + c[2]) / 3.0;
        if lost(middle, bared) > 0.0 && c.iter().all(|&p| lost(p, bared) > 0.0) {
            continue;
        }
        let one = Face {
            corners: c,
            bared: bared as f32,
            ..face
        };
        into.push(one);
        if face.dark == 0.0 {
            into.push(Face {
                corners: [c[0], c[2], c[1]].map(|p| p - face.normal * 0.16),
                normal: -face.normal,
                dark: 0.5,
                ..one
            });
        }
    }
}

/// A strut of the frame: a crystal of five sides, thickest a third of the
/// way along and drawn in to its ends, a little askew.
pub(crate) fn shard(from: DVec3, to: DVec3, thick: f64, shape: &mut Shape) {
    let long = to - from;
    let along = long.normalize_or_zero();
    let side = if along.y.abs() > 0.9 {
        DVec3::X
    } else {
        DVec3::Y.cross(along).normalize_or_zero()
    };
    let other = along.cross(side);
    let turn = (from.x * 3.1 + from.y * 1.7 + from.z * 2.3).fract() * TAU;
    let ring = |t: f64, w: f64, k: usize| {
        let a = turn + TAU * k as f64 / 5.0;
        // Every other edge runs to its thickest a little further on.
        let t = if t > 0.1 && t < 0.9 {
            t + 0.12 * (k % 2) as f64
        } else {
            t
        };
        from + long * t + (side * a.sin() + other * a.cos()) * 0.5 * thick * w
    };
    let at = [(0.0, 0.55), (0.34, 1.25), (1.0, 0.45)];
    for pair in at.windows(2) {
        for k in 0..5 {
            let c = [
                ring(pair[0].0, pair[0].1, k),
                ring(pair[0].0, pair[0].1, k + 1),
                ring(pair[1].0, pair[1].1, k + 1),
                ring(pair[1].0, pair[1].1, k),
            ];
            let middle = from + long * 0.5 * (pair[0].0 + pair[1].0);
            shape.four(
                c,
                0.25 * c.iter().sum::<DVec3>() - middle,
                Stuff::Diamond,
                0.0,
            );
        }
    }
}

/// The crystals that grow out where struts of the frame meet: one up and
/// one or two outward, as large as chance has it.
fn knot(at: DVec3, size: f64, shape: &mut Shape) {
    let mut c =
        Chance(at.x.to_bits() ^ at.y.to_bits().rotate_left(21) ^ at.z.to_bits().rotate_left(42));
    let out = DVec3::new(at.x, 0.0, at.z).normalize_or_zero();
    let many = 1 + (c.next() * 2.4) as usize;
    for k in 0..many {
        let way = if k == 0 {
            DVec3::Y + out * c.between(0.0, 0.5)
        } else {
            out + DVec3::Y * c.between(-0.3, 0.9) + DVec3::Y.cross(out) * c.between(-0.9, 0.9)
        }
        .normalize_or_zero();
        let long = size
            * if k == 0 {
                c.between(2.0, 3.6)
            } else {
                c.between(1.6, 4.4)
            };
        crystal(
            at - way * 0.6 * size,
            way,
            long + 0.6 * size,
            size * c.between(0.5, 0.8),
            Stuff::Diamond,
            shape,
        );
    }
}

/// The frame of a body of walls: struts in slanting crosses all round, a
/// ring at every row and a crystal at every crossing, up over its top.
fn frame(body: &Body, bones: &mut Bones) {
    let per = body.per();
    // Places at equal distances round the wall.
    let total = body.sides() * per;
    let mut along = vec![0.0];
    for k in 0..total {
        let step = (body.corner(k as isize + 1) - body.corner(k as isize)).length();
        along.push(along[k] + step);
    }
    let round = along[total];
    let place = |x: f64| {
        let x = x.rem_euclid(1.0) * round;
        let k = along.partition_point(|&a| a <= x).clamp(1, total) - 1;
        (k as f64 + (x - along[k]) / (along[k + 1] - along[k]).max(1.0e-9)) / per as f64
    };
    let across = ((round / 2.7).round() as usize).clamp(6, 32);
    let rows = ((body.high / 2.5).round() as usize).clamp(2, 20);
    let mut heights: Vec<(f64, f64)> = (0..=rows)
        .map(|j| (1.0, body.high * j as f64 / rows as f64))
        .collect();
    let mut summit = body.high;
    if let Top::Raised { crown, pitch } = body.top {
        let r = 0.5 * body.narrow();
        let curve = crown.curve(pitch, r);
        let mut last = body.high;
        summit = body.high + curve.last().map_or(0.0, |c| c.1);
        for (w, h) in curve {
            if body.high + h - last > 1.0 && w > 0.12 {
                last = body.high + h;
                heights.push((w, last));
            }
        }
    }
    let node = |i: usize, j: usize| {
        let (w, h) = heights[j];
        let u = place((i as f64 + 0.5 * (j % 2) as f64) / across as f64);
        let p = body.wall(u, h.min(body.high), -UNDER).0;
        DVec3::new(p.x * w, h, p.z * w)
    };
    let free = |i: usize, j: usize| {
        let u = place((i as f64 + 0.5 * (j % 2) as f64) / across as f64);
        // It leaves a way in clear; what is too low to walk through it
        // crosses.
        body.opening_at(u)
            .is_none_or(|o| o.sill > 0.3 || o.high < 1.9 || heights[j].1 > o.sill + o.high)
    };
    // What is built larger has larger crystals.
    let bay = round / across as f64;
    let thick = 0.34 + 0.008 * body.high + 0.09 * (bay - 2.7).max(0.0);
    let on_another = matches!(body.stands, Stands::On(_));
    for k in 0..6 {
        let i = k * across / 6;
        if free(i, 0) {
            bones.feet.push(node(i, 0));
        }
    }
    for j in 0..heights.len() {
        for i in 0..across {
            if !free(i, j) {
                continue;
            }
            let at = node(i, j);
            if (j > 0 || on_another) && free(i + 1, j) {
                shard(at, node(i + 1, j), 0.7 * thick, &mut bones.struts);
            }
            if j + 1 < heights.len() {
                let beside = if j.is_multiple_of(2) {
                    i + across - 1
                } else {
                    i + 1
                };
                for k in [i, beside] {
                    if free(k, j + 1) {
                        shard(at, node(k, j + 1), thick, &mut bones.struts);
                    }
                }
            }
            if j > 0 {
                bones.knots.push((at, 0.62 * thick));
            }
        }
    }
    // Its floor above, or its point.
    let last = heights.len() - 1;
    for i in 0..across {
        bones.deck.push([node(i, last), node(i + 1, last)]);
    }
    let w = heights[last].0;
    let tip = DVec3::Y * (summit - 0.1);
    for i in (0..across).step_by(if w < 1.0 { 1 } else { 2 }) {
        shard(node(i, last), tip, 0.8 * thick, &mut bones.struts);
        bones.deck.push([node(i, last), tip]);
    }
}

/// Buttresses round a body's foot, clear of its openings.
fn fins(body: &Body, shape: &mut Shape, bones: &mut Bones) {
    if body.fins == 0 {
        return;
    }
    let sides = body.sides() as f64;
    let (reach, high) = (0.2 * body.narrow(), 0.86 * (body.high - body.steps_out()));
    let half = 0.055 * body.narrow();
    for k in 0..body.fins {
        let u = (sides * (k as f64 + 0.5) / body.fins as f64).min(sides - 0.01);
        let side = (u as usize).min(body.sides() - 1);
        let wide = half / body.across(side);
        let clear = body.openings.iter().all(|o| {
            let (from, to) = body.span(o);
            u + 1.6 * wide < from || u - 1.6 * wide > to
        });
        if !clear {
            continue;
        }
        let out = body.wall(u, 0.0, 0.0).1;
        let beside = DVec3::Y.cross(out);
        let steps = 7;
        // Steep above, spreading at the foot, blunt at its head.
        let at = |i: usize, side: f64, face: bool| {
            let t = i as f64 / steps as f64;
            let far = if face {
                reach * (0.16 + 0.84 * (1.0 - t).powf(1.5))
            } else {
                -0.3
            };
            body.wall(u, high * t, 0.0).0 + out * far + beside * side * half * (1.0 - 0.35 * t)
        };
        for i in 0..steps {
            for side in [-1.0, 1.0] {
                shape.four(
                    [
                        at(i, side, false),
                        at(i, side, true),
                        at(i + 1, side, true),
                        at(i + 1, side, false),
                    ],
                    beside * side,
                    body.wall,
                    0.0,
                );
            }
            shape.four(
                [
                    at(i, -1.0, true),
                    at(i, 1.0, true),
                    at(i + 1, 1.0, true),
                    at(i + 1, -1.0, true),
                ],
                out,
                body.wall,
                0.0,
            );
            let edge = |i: usize| at(i, 0.0, true) - out * 0.6 * UNDER;
            let g = (body.narrow() / 14.0).max(1.0);
            shard(edge(i), edge(i + 1), 0.42 * g, &mut bones.struts);
            shard(edge(i), at(i + 1, 0.0, false), 0.26 * g, &mut bones.struts);
        }
        shape.four(
            [
                at(steps, -1.0, false),
                at(steps, 1.0, false),
                at(steps, 1.0, true),
                at(steps, -1.0, true),
            ],
            DVec3::Y,
            body.wall,
            0.0,
        );
    }
}

/// A member drawn along a line that lies in one upright plane: square with
/// cut corners, `half` as thick either way in the plane and across it at
/// each point; with the frame inside it.
fn member(
    line: &[(DVec3, f64, f64)],
    across: DVec3,
    stuff: Stuff,
    shape: &mut Shape,
    bones: &mut Bones,
) {
    let n = line.len();
    let way =
        |i: usize| (line[(i + 1).min(n - 1)].0 - line[i.saturating_sub(1)].0).normalize_or_zero();
    let on = |i: usize, x: f64, y: f64| {
        let (p, a, b) = line[i];
        p + way(i).cross(across) * a * x + across * b * y
    };
    let g = (line[0].1 / 0.9).clamp(1.0, 2.5);
    if line[0].0.y < 0.5 {
        bones.feet.push(line[0].0);
    }
    let cut = 0.62;
    let round = [
        (1.0, cut),
        (cut, 1.0),
        (-cut, 1.0),
        (-1.0, cut),
        (-1.0, -cut),
        (-cut, -1.0),
        (cut, -1.0),
        (1.0, -cut),
    ];
    for i in 0..n - 1 {
        for k in 0..8 {
            let (a, b) = (round[k], round[(k + 1) % 8]);
            let c = [
                on(i, a.0, a.1),
                on(i, b.0, b.1),
                on(i + 1, b.0, b.1),
                on(i + 1, a.0, a.1),
            ];
            let away = 0.25 * c.iter().sum::<DVec3>() - 0.5 * (line[i].0 + line[i + 1].0);
            shape.four(c, away, stuff, 0.0);
        }
        let inner = [(0.7, 0.7), (-0.7, 0.7), (-0.7, -0.7), (0.7, -0.7)];
        for k in 0..4 {
            let (a, b) = (inner[k], inner[(k + 1) % 4]);
            let (from, to) = (on(i, a.0, a.1), on(i + 1, a.0, a.1));
            shard(from, to, 0.36 * g, &mut bones.struts);
            shard(from, on(i, b.0, b.1), 0.24 * g, &mut bones.struts);
            let (p, q) = if i.is_multiple_of(2) {
                (from, on(i + 1, b.0, b.1))
            } else {
                (on(i, b.0, b.1), to)
            };
            shard(p, q, 0.24 * g, &mut bones.struts);
            bones.knots.push((from, 0.34));
        }
    }
    for (i, facing) in [(0, -way(0)), (n - 1, way(n - 1))] {
        for k in 0..8 {
            let (a, b) = (round[k], round[(k + 1) % 8]);
            shape.three(
                [on(i, a.0, a.1), on(i, b.0, b.1), line[i].0],
                facing,
                stuff,
                0.0,
            );
        }
    }
}

/// A crystal of six sides standing on a place, with a point cut askew.
pub(crate) fn crystal(foot: DVec3, up: DVec3, long: f64, r: f64, stuff: Stuff, shape: &mut Shape) {
    let side = if up.y.abs() > 0.99 {
        DVec3::X
    } else {
        DVec3::Y.cross(up).normalize()
    };
    let other = up.cross(side);
    let point = (2.4 * r).min(0.4 * long);
    let ring = |k: usize, h: f64, w: f64| {
        let a = TAU * (k % 6) as f64 / 6.0;
        foot + up * h + (side * a.sin() + other * a.cos()) * r * w
    };
    let tip = foot + up * long + side * 0.25 * r;
    for k in 0..6 {
        // Every second side reaches higher than its neighbours.
        let neck = |k: usize| long - point * if k.is_multiple_of(2) { 1.0 } else { 0.8 };
        let c = [
            ring(k, 0.0, 1.0),
            ring(k + 1, 0.0, 1.0),
            ring(k + 1, neck(k + 1), 0.86),
            ring(k, neck(k), 0.86),
        ];
        let away = 0.5 * (c[0] + c[1]) - foot;
        shape.four(c, away, stuff, 0.0);
        shape.three([c[3], c[2], tip], away + up * r, stuff, 0.0);
    }
}

/// The ancient builders' own pieces.
fn piece_of(body: &Body, shape: &mut Shape, bones: &mut Bones) {
    let (wide, deep) = match body.solid {
        Solid::Box { wide, deep }
        | Solid::Soft { wide, deep }
        | Solid::Oval { wide, deep }
        | Solid::Stadium { wide, deep } => (wide, deep),
        _ => (body.narrow(), body.narrow()),
    };
    let (high, stuff) = (body.high, body.wall);
    let foot = |x: f64, z: f64, w: f64, d: f64| {
        [(-1.0, 1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)]
            .map(|(a, b)| DVec3::new(x + 0.5 * a * w, 0.0, z + 0.5 * b * d))
    };
    // A block of slabs stacked, each reaching further out than the last.
    let slabs = |x: f64, z: f64, w: f64, d: f64, low: f64, tall: f64, shape: &mut Shape| {
        for (from, to, more) in [(0.0, 0.3, 0.0), (0.34, 0.64, 0.1), (0.68, 1.0, 0.2)] {
            let more = more * d;
            shape.block(
                &foot(x, z, w + more, d + more),
                low + from * tall,
                low + to * tall,
                stuff,
            );
        }
    };
    let passes = |x: f64, w: f64, h: f64, shape: &mut Shape| {
        for out in [DVec3::Z, -DVec3::Z] {
            shape.holes.push(Hole {
                foot: DVec3::new(x, 0.0, 0.0) + out * 0.5 * deep,
                out,
                wide: w,
                high: h,
                kind: Kind::Arch,
            });
        }
    };
    match body.made {
        Made::Walls => {}
        Made::Crystals => {
            let mut c = Chance(high.to_bits() ^ wide.to_bits().rotate_left(23));
            let r = 0.5 * wide.min(deep);
            let count = 9;
            for k in 0..count {
                let first = k == 0;
                let turn = TAU * k as f64 / (count - 1) as f64 + c.between(-0.25, 0.25);
                let far = if first {
                    0.0
                } else {
                    c.between(0.36, 0.66) * r
                };
                let lean = if first { 0.0 } else { c.between(0.05, 0.3) };
                let way = DVec3::new(turn.sin(), 0.0, turn.cos());
                let up = (DVec3::Y + way * lean).normalize();
                let long = if first {
                    high
                } else {
                    high * c.between(0.3, 0.78)
                };
                let thick = r * if first { 0.34 } else { c.between(0.15, 0.27) };
                let at = way * far - DVec3::Y * 0.1;
                // They share one root.
                let root = at + up * 0.25;
                bones.feet.push(at);
                if !first {
                    shard(
                        root,
                        DVec3::Y * 0.2,
                        (0.9 * thick).max(0.3),
                        &mut bones.struts,
                    );
                }
                crystal(at, up, long, thick, stuff, shape);
                crystal(
                    at,
                    up,
                    long - 0.1,
                    (thick - 0.11).max(0.6 * thick),
                    Stuff::Diamond,
                    &mut bones.struts,
                );
            }
            shape.block(
                &(0..8)
                    .map(|k| {
                        let a = -TAU * k as f64 / 8.0;
                        DVec3::new(a.sin() * r, 0.0, a.cos() * r)
                    })
                    .collect::<Vec<_>>(),
                0.0,
                (0.05 * high).min(0.7),
                stuff,
            );
        }
        Made::Stair => {
            // A pace a little higher than a man's: the builders were tall.
            let steps = ((high / 0.24).round() as usize).clamp(2, 160);
            let cheek = (0.09 * wide).max(0.6);
            let half = 0.5 * wide - cheek;
            let back = -0.5 * deep;
            let (rise, tread) = (high / steps as f64, deep / steps as f64);
            for k in 0..steps {
                let (y0, y1) = (k as f64 * rise, (k + 1) as f64 * rise);
                let front = 0.5 * deep - k as f64 * tread;
                let p = |x: f64, y: f64, z: f64| DVec3::new(x * half, y, z);
                shape.four(
                    [
                        p(-1.0, y0, front),
                        p(1.0, y0, front),
                        p(1.0, y1, front),
                        p(-1.0, y1, front),
                    ],
                    DVec3::Z,
                    stuff,
                    0.0,
                );
                let next = front - tread;
                shape.four(
                    [
                        p(-1.0, y1, front),
                        p(1.0, y1, front),
                        p(1.0, y1, next),
                        p(-1.0, y1, next),
                    ],
                    DVec3::Y,
                    stuff,
                    0.0,
                );
            }
            let blocks = 4;
            for side in [-1.0, 1.0] {
                let x = side * (half + 0.5 * cheek);
                for k in 0..blocks {
                    let long = deep * (k + 1) as f64 / blocks as f64;
                    let top = high * (blocks - k) as f64 / blocks as f64 + 0.05 * high;
                    let low = if k + 1 == blocks {
                        0.0
                    } else {
                        top - 1.25 * high / blocks as f64
                    };
                    shape.block(
                        &foot(x, back + 0.5 * long, cheek, long),
                        low.max(0.0),
                        top,
                        stuff,
                    );
                }
                let line = |t: f64| {
                    DVec3::new(
                        side * 0.9 * half,
                        0.94 * high * t,
                        0.48 * deep - 0.96 * deep * t,
                    )
                };
                for k in 0..6 {
                    let (a, b) = (line(k as f64 / 6.0), line((k + 1) as f64 / 6.0));
                    shard(a, b, 0.6, &mut bones.struts);
                    shard(DVec3::new(b.x, -0.1, b.z), b, 0.5, &mut bones.struts);
                    shard(DVec3::new(b.x, -0.1, b.z), a, 0.34, &mut bones.struts);
                    shard(b, DVec3::new(-b.x, b.y, b.z), 0.4, &mut bones.struts);
                    bones.knots.push((b, 0.3));
                }
            }
        }
        Made::Ring => {
            let half = 0.075 * wide.min(high);
            let r = 0.5 * wide.min(high) - half;
            let middle = high - half - r;
            let line: Vec<_> = (0..=28)
                .map(|k| {
                    let a = (k as f64 / 14.0 - 1.0) * 2.45;
                    let p = DVec3::new(a.sin() * r, middle + a.cos() * r, 0.0);
                    (p, half, 0.5 * deep)
                })
                .collect();
            let end = line[28].0;
            member(&line, DVec3::Z, stuff, shape, bones);
            let tall = (end.y + 0.6 * half).max(0.5);
            for x in [-end.x, end.x] {
                // Under the slabs its feet are crystals, spread in the ground.
                for (a, b) in [
                    (-1.3, -0.45),
                    (1.3, -0.45),
                    (1.3, 0.45),
                    (-1.3, 0.45),
                    (0.0, 0.0),
                ] {
                    let foot = DVec3::new(x * 1.12 + a * half, -0.1, b * deep);
                    shard(
                        foot,
                        DVec3::new(x + 0.4 * a * half, end.y + half, 0.8 * b * deep),
                        0.6,
                        &mut bones.struts,
                    );
                    bones.knots.push((foot, 0.3));
                    bones.feet.push(foot);
                }
                slabs(x * 1.12, 0.0, 3.6 * half, 1.5 * deep, 0.0, tall, shape);
            }
            passes(0.0, 1.6 * end.x.abs(), middle + 0.7 * r, shape);
        }
        Made::Ribs => {
            let pairs = ((deep / 4.0).round() as usize).max(1);
            let mut c = Chance(high.to_bits() ^ 0x71b5);
            for pair in 0..pairs {
                let z = deep * ((pair as f64 + 0.5) / pairs as f64 - 0.5);
                for side in [-1.0, 1.0] {
                    let ends = c.between(0.8, 1.0);
                    let half = 0.05 * wide.max(high);
                    let line: Vec<_> = (0..=10)
                        .map(|k| {
                            let t = k as f64 / 10.0 * ends;
                            let a = t * 1.25;
                            let x = 0.5 * wide - half - (1.0 - a.cos()) * 0.56 * wide;
                            let y = a.sin() / 1.25_f64.sin() * high - 0.2;
                            (
                                DVec3::new(side * x, y, z),
                                half * (1.25 - 0.5 * t),
                                half * (0.95 - 0.3 * t),
                            )
                        })
                        .collect();
                    member(&line, DVec3::Z, stuff, shape, bones);
                }
            }
            passes(0.0, 0.7 * wide, 0.6 * high, shape);
        }
        Made::Span => {
            let pier = 0.17 * wide;
            let deck = 0.16 * high;
            let under = high - deck;
            let (x, spring) = (0.5 * (wide - pier), 0.45 * under);
            for x in [-x, x] {
                // A pier in two heights, with slabs between.
                shape.block(
                    &foot(x, 0.0, pier, 0.86 * deep),
                    0.0,
                    spring - 0.08 * high,
                    stuff,
                );
                slabs(
                    x,
                    0.0,
                    pier * 1.05,
                    0.94 * deep,
                    spring - 0.08 * high,
                    0.08 * high,
                    shape,
                );
            }
            // The arch, and what fills over it up to the causeway.
            let (span, rise) = (0.5 * wide - pier, 0.94 * under - spring);
            let steps = 16;
            let at = |k: usize| {
                let a = PI * k as f64 / steps as f64;
                (-a.cos() * span, spring + a.sin() * rise)
            };
            for k in 0..steps {
                let ((x0, y0), (x1, y1)) = (at(k), at(k + 1));
                for z in [-0.43 * deep, 0.43 * deep] {
                    let p = |x: f64, y: f64| DVec3::new(x, y, z);
                    shape.four(
                        [p(x0, y0), p(x1, y1), p(x1, under), p(x0, under)],
                        DVec3::Z * z,
                        stuff,
                        0.0,
                    );
                }
                let q = |x: f64, y: f64, z: f64| DVec3::new(x, y, z * 0.43 * deep);
                shape.four(
                    [
                        q(x0, y0, -1.0),
                        q(x1, y1, -1.0),
                        q(x1, y1, 1.0),
                        q(x0, y0, 1.0),
                    ],
                    -DVec3::Y,
                    stuff,
                    0.3,
                );
            }
            for x in [-1.0, 1.0] {
                let (a, b) = (x * span, x * 0.5 * wide);
                shape.block(
                    &foot(0.5 * (a + b), 0.0, pier, 0.86 * deep),
                    spring,
                    under,
                    stuff,
                );
            }
            slabs(0.0, 0.0, wide, deep, under, 0.7 * deck, shape);
            for z in [-0.54 * deep, 0.54 * deep] {
                shape.block(
                    &foot(0.0, z, wide, 0.12 * deep),
                    under + 0.7 * deck,
                    high,
                    stuff,
                );
            }
            // Its frame: every crystal runs from one meeting place to the
            // next, so that the causeway is carried to the ground.
            let (inner, outer) = (x - 0.4 * pier, x + 0.4 * pier);
            let road = under + 0.35 * deck;
            let bays = 8;
            let g = (wide / 18.0).max(1.0);
            let mut carried = vec![(-outer, 0.0)];
            for k in 0..=bays {
                let t = 2.0 * k as f64 / bays as f64 - 1.0;
                carried.push((t * inner, spring + rise * (1.0 - t * t).max(0.0).sqrt()));
            }
            carried.push((outer, 0.0));
            let last = carried.len() - 1;
            let meet = |x: f64, y: f64, side: f64| DVec3::new(x, y, side * 0.33 * deep);
            for side in [-1.0, 1.0] {
                for x in [-outer, -inner, inner, outer] {
                    // The posts, in two heights.
                    let (low, mid) = (meet(x, -0.1, side), meet(x, spring, side));
                    shard(low, mid, 0.62 * g, &mut bones.struts);
                    shard(mid, meet(x, road, side), 0.56 * g, &mut bones.struts);
                    bones.knots.push((low, 0.3));
                    bones.feet.push(low);
                    bones.knots.push((mid, 0.26));
                }
                for (from, to) in [(-outer, -inner), (outer, inner)] {
                    for (a, b) in [(-0.1, spring), (spring, road)] {
                        shard(
                            meet(from, a, side),
                            meet(to, b, side),
                            0.36 * g,
                            &mut bones.struts,
                        );
                    }
                    let (p, q) = (meet(from, spring, side), meet(to, spring, side));
                    shard(p, q, 0.4 * g, &mut bones.struts);
                }
                for k in 0..=last {
                    let (x, y) = carried[k];
                    let top = meet(x, road, side);
                    bones.knots.push((top, 0.24));
                    if k < last {
                        bones.deck.push([top, meet(carried[k + 1].0, road, side)]);
                        shard(
                            top,
                            meet(carried[k + 1].0, road, side),
                            0.6 * g,
                            &mut bones.struts,
                        );
                    }
                    if k == 0 || k == last {
                        continue;
                    }
                    let arch = meet(x, y, side);
                    if k > 1 && k + 1 < last {
                        shard(arch, top, 0.34 * g, &mut bones.struts);
                        bones.knots.push((arch, 0.26));
                    }
                    if k + 1 < last {
                        let (x1, y1) = carried[k + 1];
                        shard(arch, meet(x1, y1, side), 0.58 * g, &mut bones.struts);
                        // The slant between them leans away from the crown.
                        let (low, high) = if 2 * k < last {
                            (arch, meet(x1, road, side))
                        } else {
                            (meet(x1, y1, side), top)
                        };
                        shard(low, high, 0.3 * g, &mut bones.struts);
                    }
                }
            }
            // Across from one side to the other.
            for (k, &(x, y)) in carried.iter().enumerate() {
                shard(
                    meet(x, road, -1.0),
                    meet(x, road, 1.0),
                    0.42 * g,
                    &mut bones.struts,
                );
                if k > 0 && k < last {
                    shard(
                        meet(x, y, -1.0),
                        meet(x, y, 1.0),
                        0.3 * g,
                        &mut bones.struts,
                    );
                }
                if k < last {
                    let turn = if k % 2 == 0 { 1.0 } else { -1.0 };
                    let to = meet(carried[k + 1].0, road, turn);
                    shard(meet(x, road, -turn), to, 0.3 * g, &mut bones.struts);
                }
            }
            passes(0.0, 1.8 * span, spring + 0.6 * rise, shape);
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
        // All of it goes in the way the opening faces, or on a bent wall
        // its back would fall apart.
        let way = body.faces(o);
        let inward = |u: f64, h: f64| body.wall(u, h, 0.0).0 - way * deep;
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
        if body.through && o.side == 0 && o.sill < 0.1 {
            continue;
        }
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
        let out = body.faces(o);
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
        if body.gallery == Gallery::Slabs {
            let (tall, step) = ((0.035 * body.high).max(0.2), 0.45 * body.steps_out());
            band(middle - tall, middle - 0.12 * tall, 0.55 * step, shape);
            band(middle + 0.12 * tall, middle + tall, step, shape);
        } else {
            band(middle - 0.11, middle + 0.11, 0.08, shape);
        }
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
            body.edge()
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
    if let Some(stuff) = body.skirt {
        let (root, reach, down) = body.skirts(stuff);
        let edge = 0.12;
        for pair in at.windows(2) {
            let u = [pair[0], pair[1]];
            let out = body.wall(0.5 * (u[0] + u[1]), root, 0.0).1;
            let near = |u: f64| body.wall(u, root, 0.0).0;
            let far = |u: f64, y: f64| {
                let p = body.wall(u, root, reach).0;
                DVec3::new(p.x, root - down - y, p.z)
            };
            shape.four(
                [near(u[0]), near(u[1]), far(u[1], 0.0), far(u[0], 0.0)],
                DVec3::Y + out,
                stuff,
                0.0,
            );
            shape.four(
                [
                    far(u[0], 0.0),
                    far(u[1], 0.0),
                    far(u[1], edge),
                    far(u[0], edge),
                ],
                out,
                stuff,
                0.0,
            );
            let back = DVec3::Y * 2.0 * edge;
            shape.four(
                [
                    near(u[0]) - back,
                    near(u[1]) - back,
                    far(u[1], edge),
                    far(u[0], edge),
                ],
                -DVec3::Y,
                Stuff::Timber,
                0.45,
            );
        }
    }
    let step = body.steps_out();
    if step <= 0.0 {
        return;
    }
    let tall = body.edge();
    let low = body.high - tall;
    if body.gallery == Gallery::Slabs {
        for (from, to, out) in [(0.0, 0.27, 0.4), (0.34, 0.61, 0.7), (0.68, 1.0, 1.0)] {
            band(low + from * tall, low + to * tall, out * step, shape);
        }
    } else {
        band(low, body.high, step, shape);
    }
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
            ("through", _) => b.through = v == "yes",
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
            ("bared", Some(x)) => b.bared = x.clamp(0.0, 1.0),
            ("fins", Some(x)) => b.fins = (x as usize).min(16),
            ("made", _) => match named(&Made::ALL, Made::name, v) {
                Some(m) => b.made = m,
                None => bad(format!("no piece is called {v}")),
            },
            ("skirt", _) if v == "no" => b.skirt = None,
            ("skirt", _) => match named(&Stuff::ALL, Stuff::name, v) {
                Some(s) => b.skirt = Some(s),
                None => bad(format!("no stuff is called {v}")),
            },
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
        "stepped" => Solid::Stepped { wide },
        "star" => Solid::Star { wide },
        "lobed" => Solid::Lobed { wide, lobes: sides },
        "soft" => Solid::Soft { wide, deep },
        "broached" => Solid::Broached { wide },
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
                Solid::Stepped { wide } => format!("solid=stepped wide={wide}"),
                Solid::Star { wide } => format!("solid=star wide={wide}"),
                Solid::Lobed { wide, lobes } => format!("solid=lobed sides={lobes} wide={wide}"),
                Solid::Soft { wide, deep } => format!("solid=soft wide={wide} deep={deep}"),
                Solid::Broached { wide } => format!("solid=broached wide={wide}"),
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
                "body {solid} high={} at={},{} turn={} {stands} lean={} form={} courses={} gallery={} columns={} wall={} {top} roof={} frame={} ribs={} finial={} deck={} rail={} growth={} plinth={} pilasters={} braces={} beams={} broken={} skirt={} bared={} fins={} made={} through={}\n",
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
                b.skirt.map_or("no", Stuff::name),
                b.bared,
                b.fins,
                b.made.name(),
                yes(b.through),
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
    Builder,
    Fusion,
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
    /// The ancient builders: a black frame under a pale grown skin.
    Ancient,
    /// What comes of the other ways meeting: one building speaks several
    /// of them at once, and holds together.
    Crossroads,
}

impl Family {
    pub const ALL: [Family; 7] = [
        Family::Northern,
        Family::Earthen,
        Family::Pillared,
        Family::Tiered,
        Family::Wild,
        Family::Ancient,
        Family::Crossroads,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Family::Northern => "northern",
            Family::Earthen => "earthen",
            Family::Pillared => "pillared",
            Family::Tiered => "tiered",
            Family::Wild => "wild",
            Family::Ancient => "ancient",
            Family::Crossroads => "crossroads",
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
    pub const ALL: [Style; 15] = [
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
        Style::Builder,
        Style::Fusion,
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
            Style::Builder => Family::Ancient,
            Style::Fusion => Family::Crossroads,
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
            Style::Builder => "builder",
            Style::Fusion => "fusion",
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
            Style::Builder => Set {
                what: "The ancient builders: colossal masses of dark stone leaning in, on buttresses, their edges stacked slabs; under the stone, a frame of black crystal.",
                solids: &["box", "stepped", "sided", "round", "lobed"],
                forms: &[Form::Straight, Form::FlaredFoot],
                tops: &["flat", "dome", "low-dome", "cone"],
                openings: &[Arch, Tall],
                walls: &[Skin],
                roofs: &[Skin],
                marks: "monoliths of up to four tiers (`Building::monolith`); undamaged, partly bared or bare to the frame; slabs repeated up the wall; a sheaf of crystals for a crown; their own pieces: ring, ribs, crystals, causeway",
            },
            Style::Fusion => Set {
                what: "Shapes bred from the other ways, tier by tier: folded, starred, bowed or softened plans, storeys that turn from square to eight-sided, roofs that swell, sweep or carry a second roof.",
                solids: &["stepped", "star", "lobed", "soft", "broached", "sided"],
                forms: &[Form::Straight, Form::FlaredFoot],
                tops: &["flat", "budded", "swept", "capped"],
                openings: &[Ogee, Foiled],
                walls: &[Stone, Brick, Plaster, Framed],
                roofs: &[Stone, Plaster, Tile, Slate, Copper, Thatch],
                marks: "a skirt of roof between storeys; one shape of arch all the way up; heavy below and light above",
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
        Solid::Stepped { wide } => Solid::Stepped { wide: wide * by },
        Solid::Star { wide } => Solid::Star { wide: wide * by },
        Solid::Lobed { wide, lobes } => Solid::Lobed {
            wide: wide * by,
            lobes,
        },
        Solid::Soft { wide, deep } => Solid::Soft {
            wide: wide * by,
            deep: deep * by,
        },
        // What stands on it stands on its eight-sided top.
        Solid::Broached { wide } => Solid::Sided {
            wide: wide * by / FRAC_PI_8.cos(),
            sides: 8,
        },
    }
}

/// Puts an opening on a body, made to fit its wall; one that would not
/// fit at all is left out.
fn open(body: &mut Body, kind: Kind, side: usize, along: f64, wide: f64, high: f64, sill: f64) {
    if side >= body.sides() || !body.bears(side) {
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
            Style::Builder => (0, 2),
            Style::Fusion => (1, 3),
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
            Style::Builder => {
                let wide = c.between(9.0, 15.0);
                let deep = wide * c.between(0.8, 1.0);
                let solid = c.one_of(&[
                    Solid::Box { wide, deep },
                    Solid::Stepped { wide },
                    Solid::Sided { wide, sides: 8 },
                    Solid::Round { wide },
                ]);
                let round = matches!(solid, Solid::Round { .. });
                let high = wide
                    * if round {
                        c.between(1.3, 2.4)
                    } else {
                        c.between(0.7, 1.2)
                    };
                // Most stand whole; some have lost skin; a few have lost all.
                let bared = match (c.next() * 10.0) as usize {
                    0..5 => 0.0,
                    5..9 => c.between(0.2, 0.8),
                    _ => 1.0,
                };
                let mut b = Body {
                    wall: Stuff::Skin,
                    roof: Stuff::Skin,
                    frame: Stuff::Diamond,
                    lean: if round {
                        c.between(0.18, 0.3)
                    } else {
                        c.between(0.1, 0.18)
                    },
                    form: if round {
                        Form::FlaredFoot
                    } else {
                        Form::Straight
                    },
                    gallery: Gallery::Slabs,
                    courses: 1 + (high / 12.0) as usize,
                    fins: c.one_of(&[0, 8, 12]),
                    plinth: c.between(0.5, 1.1),
                    bared,
                    ..Body::new(solid, high)
                };
                // Doors for a people a little more than man-high, who built
                // to be looked up at.
                open(
                    &mut b,
                    Kind::Arch,
                    0,
                    0.5,
                    c.between(1.8, 2.6),
                    c.between(3.6, 4.8),
                    0.0,
                );
                for side in 1..b.sides() {
                    open(&mut b, Kind::Tall, side, 0.5, 1.0, 0.3 * high, 0.14 * high);
                }
                b
            }
            Style::Fusion => {
                let wide = c.between(6.5, 10.0);
                let wall = c.one_of(&[Stuff::Stone, Stuff::Brick, Stuff::Plaster]);
                // The one shape of arch the whole building keeps.
                let arch = c.one_of(&[Kind::Ogee, Kind::Foiled]);
                let lobes = 5 + (c.next() * 4.0) as usize;
                let deep = wide * c.between(0.75, 1.0);
                let solid = c.one_of(&[
                    Solid::Stepped { wide },
                    Solid::Star { wide: 1.2 * wide },
                    Solid::Lobed {
                        wide: 1.1 * wide,
                        lobes,
                    },
                    Solid::Soft { wide, deep },
                ]);
                let high = c.between(3.8, 5.2);
                let soft = matches!(solid, Solid::Lobed { .. } | Solid::Soft { .. });
                let mut b = Body {
                    wall,
                    // It spreads at the foot, or leans in all the way.
                    form: if soft && c.yes(0.6) {
                        Form::FlaredFoot
                    } else {
                        Form::Straight
                    },
                    lean: if soft { 0.0 } else { c.between(0.03, 0.08) },
                    beams: wall == Stuff::Plaster && c.yes(0.6),
                    plinth: c.between(0.4, 0.9),
                    frame: Stuff::Stone,
                    ..Body::new(solid, high)
                };
                open(&mut b, arch, 0, 0.5, 1.4, 2.7, 0.0);
                for side in 1..b.sides() {
                    if !matches!(solid, Solid::Star { .. }) || side % 4 == 0 {
                        open(&mut b, arch, side, 0.5, 0.8, 1.3, 1.1);
                    }
                }
                b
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
            Style::Builder => {
                let skin = Body {
                    wall: Stuff::Skin,
                    roof: Stuff::Skin,
                    frame: Stuff::Diamond,
                    bared: under.bared,
                    ..Body::new(round(1.0), 1.0)
                };
                if last && c.yes(0.4) {
                    // A crown of crystals.
                    return Body {
                        solid: round(c.between(0.5, 0.7)),
                        high: c.between(0.9, 1.5) * narrow.max(3.0),
                        made: Made::Crystals,
                        ..skin
                    };
                }
                let high = (under.high * c.between(0.45, 0.7)).max(3.4);
                let solid = if c.yes(0.5) {
                    scaled(under.solid, c.between(0.6, 0.75))
                } else {
                    Solid::Sided {
                        wide: (narrow * c.between(0.6, 0.75)).max(2.0),
                        sides: 8,
                    }
                };
                let mut b = Body {
                    solid,
                    high,
                    lean: c.between(0.08, 0.16),
                    gallery: Gallery::Slabs,
                    ..skin
                };
                for side in 0..b.sides() {
                    open(&mut b, Kind::Tall, side, 0.5, 0.9, 0.5 * high, 0.16 * high);
                }
                b
            }
            Style::Fusion => {
                // What the ground storey chose is kept all the way up.
                let arch = under
                    .openings
                    .iter()
                    .map(|o| o.kind)
                    .find(|k| matches!(k, Kind::Ogee | Kind::Foiled))
                    .unwrap_or(Kind::Ogee);
                // A skirt of roof covers the ledge between the two.
                let cloth = c.one_of(&[Stuff::Tile, Stuff::Tile, Stuff::Slate, Stuff::Thatch]);
                if under.clears(cloth) && c.yes(0.7) {
                    under.skirt = Some(cloth);
                }
                let light = under.wall == Stuff::Framed;
                let broached = matches!(under.solid, Solid::Broached { .. });
                if last && (broached || c.yes(0.45)) {
                    // A lantern: bows side by side, or the eight sides the
                    // storey under it has turned to.
                    let high = c.between(2.8, 3.8);
                    let solid = if broached && c.yes(0.5) {
                        scaled(under.solid, c.between(0.8, 0.95))
                    } else {
                        Solid::Lobed {
                            wide: (narrow * c.between(0.66, 0.84)).max(2.4),
                            lobes: 8,
                        }
                    };
                    let mut b = Body {
                        wall: if light { Stuff::Framed } else { Stuff::Stone },
                        frame: Stuff::Stone,
                        ..Body::new(solid, high)
                    };
                    for side in 0..b.sides() {
                        let wide = 0.5 * b.across(side);
                        open(&mut b, arch, side, 0.5, wide, 0.62 * high, 0.15 * high);
                    }
                    return b;
                }
                if !broached && c.yes(0.4) {
                    // Square below, eight-sided above.
                    let high = c.between(3.4, 4.8);
                    let mut b = Body {
                        wall: if light || c.yes(0.3) {
                            Stuff::Framed
                        } else {
                            under.wall
                        },
                        frame: Stuff::Stone,
                        ..Body::new(
                            Solid::Broached {
                                wide: narrow * c.between(0.78, 0.9),
                            },
                            high,
                        )
                    };
                    for side in 0..b.sides() {
                        open(&mut b, arch, side, 0.5, 1.0, 1.7, 0.5);
                    }
                    return b;
                }
                // The same outline again: light and jutting, or heavy and
                // drawn in.
                let frame = light || c.yes(0.5);
                let by = if frame && under.skirt.is_none() {
                    1.0 + 0.4 / narrow
                } else {
                    c.between(0.8, 0.92)
                };
                let mut b = Body {
                    wall: if frame { Stuff::Framed } else { under.wall },
                    lean: if frame { 0.0 } else { under.lean },
                    braces: frame,
                    ..Body::new(scaled(under.solid, by), c.between(2.8, 3.8))
                };
                for side in 0..b.sides() {
                    if !matches!(b.solid, Solid::Star { .. }) || side % 2 == 0 {
                        open(&mut b, arch, side, 0.5, 0.8, 1.4, 0.8);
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
            Style::Builder => {
                body.roof = Stuff::Skin;
                body.frame = Stuff::Diamond;
                match (c.next() * 3.0) as usize {
                    0 => {
                        body.top = Top::Flat {
                            wall: c.between(0.6, 1.2),
                            teeth: false,
                        }
                    }
                    1 => {
                        body.top = raised(Crown::LowDome, 0.0);
                        body.finial = c.between(1.0, 3.0);
                    }
                    _ => {
                        body.top = raised(Crown::Cone, c.between(62.0, 74.0));
                        body.finial = c.between(1.0, 3.0);
                    }
                }
            }
            Style::Fusion => {
                let (crown, roof) = match (c.next() * 3.0) as usize {
                    0 => (
                        Crown::Budded,
                        c.one_of(&[Stuff::Stone, Stuff::Plaster, Stuff::Copper]),
                    ),
                    1 => (
                        Crown::Swept,
                        c.one_of(&[Stuff::Tile, Stuff::Slate, Stuff::Copper]),
                    ),
                    _ => (
                        Crown::Capped,
                        c.one_of(&[Stuff::Tile, Stuff::Slate, Stuff::Thatch]),
                    ),
                };
                body.top = raised(crown, 50.0);
                body.roof = roof;
                body.finial = c.between(0.6, 1.8);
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
            Solid::Stepped { .. } => "stepped",
            Solid::Star { .. } => "star",
            Solid::Lobed { .. } => "lobed",
            Solid::Soft { .. } => "soft",
            Solid::Broached { .. } => "broached",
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
pub(crate) struct Chance(pub(crate) u64);

impl Chance {
    pub(crate) fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    pub(crate) fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.next()
    }

    pub(crate) fn one_of<T: Copy>(&mut self, of: &[T]) -> T {
        of[((self.next() * of.len() as f64) as usize).min(of.len() - 1)]
    }

    pub(crate) fn yes(&mut self, share: f64) -> bool {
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
            under.roof = match under.wall {
                Stuff::Plaster => Stuff::Plaster,
                Stuff::Skin | Stuff::Diamond => Stuff::Skin,
                _ => Stuff::Stone,
            };
            under.finial = 0.0;
            let mut storey = style.storey(&mut c, under, k + 1 == storeys.len());
            storey.stands = Stands::On(k);
            storey.place = under.place;
            bodies.push(storey);
        }
        let last = bodies.len() - 1;
        roof.roofed(&mut c, &mut bodies[last]);
        // One building is roofed in one stuff: its skirts are of what its
        // roof is laid with, or, under a dome, all of the first one's.
        let first = bodies.iter().find_map(|b| b.skirt);
        let own = bodies[last].roof;
        let cloth = if matches!(own, Stuff::Tile | Stuff::Slate | Stuff::Thatch) {
            Some(own)
        } else {
            first
        };
        for b in &mut bodies {
            if b.skirt.is_some() {
                b.skirt = cloth.filter(|&stuff| b.clears(stuff));
            }
        }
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
            Style::Builder => {
                // Their buildings are monoliths: a base, and on it as many
                // of the three tiers above as chance has it.
                let wide = c.between(28.0, 56.0);
                let mut pick = || (c.next() * 4.0) as usize % 4;
                let picks = [pick(), pick(), pick(), pick()];
                let tiers = match (c.next() * 10.0) as usize {
                    0..5 => picks.map(Some),
                    5..7 => [Some(picks[0]), Some(picks[1]), None, Some(picks[3])],
                    7 => [Some(picks[0]), None, Some(picks[2]), Some(picks[3])],
                    8 => [Some(picks[0]), None, None, Some(picks[3])],
                    _ => [Some(picks[0]), Some(picks[1]), None, None],
                };
                // Most stand whole; some have lost skin; a few have lost all.
                let bared = match (c.next() * 10.0) as usize {
                    0..5 => 0.0,
                    5..9 => c.between(0.2, 0.8),
                    _ => 1.0,
                };
                return Building::monolith(tiers, wide).laid_bare(bared);
            }
            Style::Prang | Style::Stupa | Style::Front | Style::Fusion => {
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

    /// How many parts of a shape hang in the air: places on its faces are
    /// joined where they lie within `near` metres of each other, and each
    /// part so joined must come down to the ground.
    fn floating(shape: &Shape, near: f64) -> Vec<DVec3> {
        use std::collections::HashMap;
        let mut at: Vec<DVec3> = Vec::new();
        let mut of: Vec<usize> = Vec::new();
        for (i, f) in shape.faces.iter().enumerate() {
            // Places all over the face, not on its edges alone: a strut may
            // pierce the middle of one.
            let [a, b, c] = f.corners;
            let long = (b - a).length().max((c - a).length()).max((c - b).length());
            let steps = (long / (0.8 * near)).ceil().max(1.0) as usize;
            for j in 0..=steps {
                for k in 0..=steps - j {
                    let (s, t) = (j as f64 / steps as f64, k as f64 / steps as f64);
                    at.push(a + (b - a) * s + (c - a) * t);
                    of.push(i);
                }
            }
        }
        fn root(up: &mut [usize], mut i: usize) -> usize {
            while up[i] != i {
                up[i] = up[up[i]];
                i = up[i];
            }
            i
        }
        let mut up: Vec<usize> = (0..shape.faces.len()).collect();
        let cell = |p: DVec3| (p / near).floor().to_array().map(|x| x as i64);
        let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, &p) in at.iter().enumerate() {
            let c = cell(p);
            for k in 0..27 {
                let beside = [c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1];
                for &j in cells.get(&beside).into_iter().flatten() {
                    if (at[j] - p).length() < near {
                        let (a, b) = (root(&mut up, of[i]), root(&mut up, of[j]));
                        up[a] = b;
                    }
                }
            }
            cells.entry(c).or_default().push(i);
        }
        let mut lowest: HashMap<usize, DVec3> = HashMap::new();
        for (i, &p) in at.iter().enumerate() {
            let r = root(&mut up, of[i]);
            let low = lowest.entry(r).or_insert(p);
            if p.y < low.y {
                *low = p;
            }
        }
        lowest.into_values().filter(|p| p.y > 0.3).collect()
    }

    #[test]
    fn every_monolith_of_any_four_segments_keeps_the_rules_and_rises_tier_by_tier() {
        for k in 0..256 {
            let picks = [k % 4, k / 4 % 4, k / 16 % 4, k / 64];
            let mut last = 0.0;
            for tiers in 1..=4 {
                let some = [0, 1, 2, 3].map(|t| (t < tiers).then_some(picks[t]));
                let b = Building::monolith(some, 32.0);
                assert!(b.faults().is_empty(), "{picks:?}: {:?}", b.faults());
                assert_eq!(Building::read(&b.told()).as_ref(), Ok(&b), "{picks:?}");
                let top = (0..b.bodies.len())
                    .map(|i| b.foot(i) + b.bodies[i].high)
                    .fold(0.0, f64::max);
                assert!(top > last, "{picks:?} {tiers}");
                last = top;
            }
        }
        // Bare, none of it hangs: every segment, on others and under others.
        for k in 0..4 {
            for turn in 0..2 {
                let picks = [k, (k + turn) % 4, (k + 2 * turn) % 4, (k + 3 * turn) % 4];
                let b = Building::monolith(picks.map(Some), 32.0).laid_bare(1.0);
                let hangs = floating(&b.shape(), 0.3);
                assert!(
                    hangs.is_empty(),
                    "{picks:?}: {} at {:?}",
                    hangs.len(),
                    hangs
                );
            }
        }
    }

    #[test]
    fn nothing_of_a_bare_frame_hangs_in_the_air() {
        for (name, piece) in Building::builders_pieces() {
            let hangs = floating(&piece.laid_bare(1.0).shape(), 0.3);
            assert!(
                hangs.is_empty(),
                "{name}: {} at {:?}",
                hangs.len(),
                hangs[0]
            );
        }
        for seed in 0..12 {
            let b = Building::sprung_in(Style::Builder, seed).laid_bare(1.0);
            let hangs = floating(&b.shape(), 0.3);
            assert!(
                hangs.is_empty(),
                "{seed}: {} at {:?}\n{}",
                hangs.len(),
                hangs[0],
                b.told()
            );
        }
    }

    #[test]
    fn the_builders_pieces_lose_their_skin_and_show_the_frame() {
        let faces = |b: &Building, stuff: Stuff| -> f64 {
            b.shape()
                .faces
                .iter()
                .filter(|f| f.stuff == stuff && f.dark == 0.0)
                .map(|f| {
                    let c = f.corners;
                    0.5 * (c[1] - c[0]).cross(c[2] - c[0]).length()
                })
                .sum()
        };
        for (name, whole) in Building::builders_pieces() {
            assert!(whole.faults().is_empty(), "{name}: {:?}", whole.faults());
            assert_eq!(Building::read(&whole.told()).as_ref(), Ok(&whole), "{name}");
            // Whole, stone all over; bare, nothing but the frame.
            assert_eq!(faces(&whole, Stuff::Diamond), 0.0, "{name}");
            let bare = whole.clone().laid_bare(1.0);
            assert_eq!(faces(&bare, Stuff::Skin), 0.0, "{name}");
            assert!(faces(&bare, Stuff::Diamond) > 10.0, "{name}");
            // In between, less and less of it is left.
            let mut last = faces(&whole, Stuff::Skin);
            for by in [0.25, 0.5, 0.75] {
                let part = whole.clone().laid_bare(by);
                assert_eq!(Building::read(&part.told()).as_ref(), Ok(&part), "{name}");
                let left = faces(&part, Stuff::Skin);
                assert!(left < last && left > 0.0, "{name} {by}: {left} of {last}");
                last = left;
            }
            for by in [0.0, 0.5, 1.0] {
                for f in &whole.clone().laid_bare(by).shape().faces {
                    assert!(f.corners.iter().all(|p| p.is_finite()), "{name} {by}");
                }
            }
        }
    }

    #[test]
    fn a_broached_storey_is_square_below_and_eight_sided_above_and_every_outline_runs_round() {
        let b = Body::new(Solid::Broached { wide: 6.0 }, 4.0);
        let length = |up: f64, k: isize| (b.corner_up(k + 1, up) - b.corner_up(k, up)).length();
        for k in 0..8 {
            assert!((length(1.0, k) - length(1.0, 0)).abs() < 1.0e-9);
        }
        assert!(length(0.0, 0) > 8.0 * length(0.0, 1));
        // It never widens as it climbs, so nothing of it hangs.
        for k in 0..8 {
            assert!(b.corner_up(k, 1.0).length() < b.corner_up(k, 0.0).length());
        }
        for solid in [
            Solid::Stepped { wide: 7.0 },
            Solid::Star { wide: 8.0 },
            Solid::Lobed {
                wide: 9.0,
                lobes: 3,
            },
            Solid::Lobed {
                wide: 9.0,
                lobes: 12,
            },
            Solid::Soft {
                wide: 7.0,
                deep: 4.0,
            },
            Solid::Broached { wide: 6.0 },
        ] {
            let b = Body::new(solid, 4.0);
            let n = (b.sides() * b.per()) as isize;
            let mut round = 0.0;
            for k in 0..n {
                let (p, q) = (b.corner(k), b.corner(k + 1));
                // Always on round the middle the same way, and just once.
                let turn = (p.z * q.x - p.x * q.z).atan2(p.dot(q));
                assert!(turn > 0.0, "{solid:?} {k}");
                round += turn;
            }
            assert!((round - TAU).abs() < 1.0e-9, "{solid:?} {round}");
        }
    }

    #[test]
    fn a_sight_line_through_a_door_meets_no_wall_and_one_beside_it_does() {
        for kind in [
            Kind::Door,
            Kind::Arch,
            Kind::Pointed,
            Kind::Tall,
            Kind::Ogee,
            Kind::Foiled,
        ] {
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
                Solid::Stepped { wide: 7.0 },
                Solid::Star { wide: 14.0 },
                Solid::Lobed {
                    wide: 9.0,
                    lobes: 5,
                },
                Solid::Soft {
                    wide: 7.0,
                    deep: 6.0,
                },
                Solid::Broached { wide: 7.0 },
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
                    // A star's side lies off its middle, so a spreading foot
                    // moves it along as well.
                    let clear = if matches!(solid, Solid::Star { .. }) {
                        0.9
                    } else {
                        0.4
                    };
                    let beside = eye + along * (0.5 * hole.wide + clear);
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
