//! The ways of the designed beasts: what each does, when, and where it goes.
//!
//! What it does is an errand: one act, or a flight, along a way that is
//! fixed when the errand begins. Where it is and how it stands at any moment
//! of an errand is a formula, so nothing is stepped and nothing drifts. A
//! new errand is chosen only when the last one is done, or when what it
//! senses changes.
//!
//! What it senses goes by `sea/senses.rs`, as with all that lives: a door
//! meets an object and attention, with that comes a feeling, and from the
//! feeling an urge. The three differ in their doors and in what is pleasant
//! to them; the rest is what they do about it.
//!
//! Which way it goes, and what it does about anyone, follows from its nature
//! (`nature.rs`): whether it hunts or is hunted, keeps to its own, takes
//! fright, and likes the shade. It sees by the way its eyes are turned, and
//! smells down the wind. All ways are weighed by that, all along them.
//!
//! - **The burrow leopard** hunts by itself. It has a hole and keeps near
//!   it, in the shade, and sleeps by day. It comes at others from where they
//!   do not look and against the wind, stops dead when it is seen, and leaps
//!   when it is near; what comes fast sends it home, where it shuts the hole
//!   with its rump.
//! - **The croc leaper** lives by what it comes across, and goes to see what
//!   others have dug up. It basks at noon in the open. It stands up to look
//!   at whoever comes, goes off in great leaps, or, if that comes too late,
//!   kicks and bites.
//! - **The cragwing** is hunted, and lives with its own on the crags, where
//!   there are ledges to hold on to (`cling.rs`). On the ground it spreads
//!   its wings at what comes near, and when one flies up they all do.

use super::acts::{Act, Drive, Kind};
use super::brawn::{Going, Leap};
use super::bump::{Felt, Party, meet, slows};
use super::cling::{Cling, Holds, Stride, grip};
use super::frame::{BONES, Frame};
use super::heft::{Body, Tuning, Works};
use super::motion::{Bone, Rod};
use super::nature::{Eyes, Lives, Sight};
use super::yard::{Crag, Relief, Stone, Yard, daylight};
use super::{lot, smooth};
use crate::gravity::Pull;
use crate::sea::senses::{Contact, DOORS, Door, Object, Senses, Water, What};
use glam::{Mat3, Quat, Vec2, Vec3};
use std::f32::consts::{PI, TAU};
use std::sync::Arc;

/// Someone who comes among them.
#[derive(Clone, Copy, Debug)]
pub struct Stranger {
    pub at: Vec2,
    /// Metres in a second.
    pub going: Vec2,
    /// Which way they look, round towards positive z.
    pub looks: f32,
}

/// Who it is that is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Stranger,
    Beast(Kind),
}

/// Anyone, as others meet them.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    pub who: Who,
    /// Which one: 0 is the stranger, and the beasts go on from there.
    pub id: usize,
    pub at: Vec3,
    /// Metres in a second.
    pub going: Vec2,
    /// Which way its nose points, round towards positive z, and its eyes.
    pub looks: f32,
    pub eyes: Eyes,
    /// How heavy it is, in kilograms.
    pub mass: f32,
    /// What it is doing, if it is a beast.
    pub act: Option<Act>,
    /// Whether it is in the air or on a crag.
    pub up: bool,
    /// Where it is about to come down, if it is in the air.
    pub to: Option<Vec3>,
}

impl Figure {
    pub fn ground(&self) -> Vec2 {
        Vec2::new(self.at.x, self.at.z)
    }

    /// What it sees of a place.
    pub fn sees(&self, yard: &Yard, at: Vec3) -> Sight {
        if self.act == Some(Act::Sleep) {
            return Sight::Nothing;
        }
        let eye = self.at + Vec3::Y * 0.6;
        let d = at - self.at;
        if yard.between(eye, at + Vec3::Y * 0.4) {
            return Sight::Nothing;
        }
        self.eyes.sees(d.z.atan2(d.x) - self.looks)
    }
}

/// What is about one of them.
pub struct Around<'a> {
    pub yard: &'a Yard,
    /// All others.
    pub figures: &'a [Figure],
    /// The rounds of ground they take, and how heavy whoever takes it is.
    pub others: &'a [(Vec2, f32, f32)],
    /// Of the day, from 0 to 24.
    pub hour: f32,
    /// The moment, in seconds.
    pub now: f32,
    /// Where something has been dug up or knocked loose, and left.
    pub left: &'a [Vec2],
}

impl Around<'_> {
    /// The air over the ground at a place.
    fn air(&self, at: Vec2) -> Vec2 {
        let air = self.yard.air(Vec3::new(at.x, 1.5, at.y), self.now);
        Vec2::new(air.x, air.z)
    }
}

/// Where it stands, and how it is turned: its head is towards x and its back
/// towards y.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub at: Vec3,
    pub turn: Quat,
}

impl Place {
    /// On the ground, looking so far round towards positive z.
    pub fn on_ground(at: Vec2, look: f32) -> Self {
        Self {
            at: Vec3::new(at.x, 0.0, at.y),
            turn: Quat::from_rotation_y(-look),
        }
    }

    pub fn ground(&self) -> Vec2 {
        Vec2::new(self.at.x, self.at.z)
    }

    pub fn ahead(&self) -> Vec3 {
        self.turn * Vec3::X
    }

    pub fn up(&self) -> Vec3 {
        self.turn * Vec3::Y
    }

    /// Whether it is on the side of a crag.
    pub fn on_wall(&self) -> bool {
        self.up().y < 0.5
    }

    pub fn facing(ahead: Vec3, up: Vec3) -> Quat {
        let z = ahead.cross(up).normalize_or(Vec3::Z);
        let x = up.cross(z).normalize_or(Vec3::X);
        Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))
    }

    /// How far it would have to turn to look there, towards positive z.
    fn round_to(&self, to: Vec3) -> f32 {
        let d = self.turn.inverse() * (to - self.at);
        d.z.atan2(d.x)
    }
}

/// The way of an errand.
#[derive(Clone, Copy, Debug)]
enum Way {
    /// In the plane it stands on: a turn by so much while it goes round on
    /// so wide a circle, and then straight. `spot` is a turn on the spot.
    Plane {
        turn: f32,
        wide: f32,
        spot: bool,
        straight: f32,
    },
    /// Through the air: from where it is to a place, leaving and coming with
    /// these speeds.
    Air { to: Place, off: Vec3, on: Vec3 },
    /// Down, as a stone does.
    Fall { to: Place },
    /// Over the ground as it was struck: so fast, slowed so much every
    /// second, and no further than there is room.
    /// `was` is how it was turned and how far off it was when it was struck,
    /// half off a wall perhaps.
    Thrown {
        going: Vec2,
        slows: f32,
        most: f32,
        was: (Quat, Vec2),
    },
    /// Straight there: over a wall whichever way it looks, onto it from the
    /// ground, and back.
    Climbs { to: Place },
}

const STAY: Way = Way::Plane {
    turn: 0.0,
    wide: 1.0,
    spot: false,
    straight: 0.0,
};

#[derive(Clone, Copy, Debug)]
struct Errand {
    act: Act,
    /// How it went in this world when it set out.
    going: Going,
    /// When it began, how far the act had come by then, and when it ends.
    began: f32,
    clock: f32,
    ends: f32,
    from: Place,
    way: Way,
}

/// What it makes of who is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mood {
    Calm,
    /// It has noticed.
    Heeds,
    /// It is too near, or coming too fast.
    Pressed,
}

/// Whom it heeds, as it last met them.
#[derive(Clone, Copy, Debug)]
pub struct Focus {
    pub figure: Figure,
    pub what: What,
    /// How much of them it sees; and whether they come at it fast.
    pub sight: Sight,
    pub hurries: bool,
}

/// One beast, and what it is about.
#[derive(Clone, Debug)]
pub struct Mind {
    pub kind: Kind,
    /// How its body goes in the world it is in.
    pub going: Going,
    seed: u64,
    /// How many errands it has had.
    many: usize,
    pub home: Vec2,
    errand: Errand,
    /// What it did before, which fades as the new errand begins.
    before: Option<Errand>,
    pub contact: Option<(Contact, f32)>,
    pub focus: Option<Focus>,
    /// Its feet and thumbs on a crag.
    pub cling: Cling,
    pub eyes: Eyes,
    pub mood: Mood,
    /// Where what it fled from was, and until when it minds that.
    feared: Option<(Vec2, f32)>,
    /// It has had enough of strangers until then.
    sated: f32,
    /// It lies where it was thrown down, until then.
    pub down: f32,
    /// When it was last struck.
    struck: f32,
    /// How drowsy it is. Whoever is frightened is awake.
    pub drowsy: f32,
    /// Which way its head is turned to what it heeds, and when that was told.
    look: (f32, f32),
}

/// Nobody heeds what is further off than this, in metres.
const FAR: f32 = 60.0;
/// Seconds in which one act goes over into the next.
const FADES: f32 = 0.32;
/// Seconds to leave a perch, and to come to one.
const RISES: f32 = 0.72;
const LANDS: f32 = 0.90;
/// How far beyond its leap its forepaws and its mouth still reach, in metres.
const REACHES: f32 = 1.15;

impl Kind {
    /// The room it takes on the ground: head, trunk and tail as rounds, how
    /// far ahead of its middle each lies, and from its middle to its edge.
    pub fn rounds(self) -> [(f32, f32); 3] {
        match self {
            Kind::BurrowLeopard => [(0.72, 0.42), (-0.30, 0.48), (-1.25, 0.34)],
            Kind::CrocLeaper => [(0.78, 0.45), (-0.10, 0.50), (-1.30, 0.42)],
            Kind::Cragwing => [(0.70, 0.38), (-0.05, 0.40), (-0.62, 0.32)],
            Kind::CliffSquatter => [(0.35, 0.45), (-0.15, 0.48), (-0.70, 0.30)],
            Kind::Rollback => [(0.45, 0.38), (0.0, 0.40), (-0.42, 0.34)],
            Kind::Condor => [(0.55, 0.36), (0.05, 0.36), (-0.50, 0.32)],
            Kind::BogHorse => [(1.05, 0.52), (0.05, 0.60), (-1.05, 0.58)],
            Kind::Silverleap => [(0.75, 0.56), (0.05, 0.62), (-0.95, 0.46)],
            Kind::LizardMan | Kind::LizardWoman => [(0.45, 0.42), (-0.10, 0.42), (-0.95, 0.40)],
            Kind::Man | Kind::Woman => [(0.05, 0.36), (0.0, 0.34), (-0.05, 0.34)],
        }
    }

    /// The rounds of one that stands there.
    pub fn takes(self, place: &Place) -> [(Vec2, f32); 3] {
        let ahead = place.ahead();
        let ahead = Vec2::new(ahead.x, ahead.z);
        self.rounds()
            .map(|(x, half)| (place.ground() + ahead * x, half))
    }

    /// Its doors, and what is pleasant to it: food, hunters, its own, and
    /// all others.
    pub fn senses(self) -> Senses {
        match self {
            // By night and by the nose; what is neither hunter nor kin may
            // be food.
            Kind::BurrowLeopard => Senses {
                keen: [0.80, 0.70, 0.90, 0.4, 0.8, 0.50],
                feels: [0.7, -0.7, 0.0, 0.55],
            },
            // By ears that turn, and eyes on top of its head.
            Kind::CrocLeaper => Senses {
                keen: [0.75, 0.95, 0.50, 0.6, 0.6, 0.30],
                feels: [0.6, -0.8, 0.10, 0.0],
            },
            // By the eye.
            Kind::Cragwing => Senses {
                keen: [0.98, 0.60, 0.10, 0.3, 0.5, 0.20],
                feels: [0.6, -0.9, 0.10, 0.0],
            },
            // What sits still on a wall waits for what moves.
            Kind::CliffSquatter => Senses {
                keen: [0.75, 0.40, 0.60, 0.5, 0.9, 0.30],
                feels: [0.6, -0.4, 0.0, 0.0],
            },
            // Many small eyes, and a snout in the earth.
            Kind::Rollback => Senses {
                keen: [0.60, 0.70, 0.90, 0.6, 0.9, 0.20],
                feels: [0.6, -0.8, 0.0, 0.0],
            },
            Kind::Condor => Senses {
                keen: [0.98, 0.50, 0.70, 0.3, 0.4, 0.40],
                feels: [0.7, -0.5, 0.05, 0.0],
            },
            Kind::BogHorse => Senses {
                keen: [0.85, 0.60, 0.80, 0.5, 0.7, 0.40],
                feels: [0.5, -0.9, 0.10, 0.0],
            },
            Kind::Silverleap => Senses {
                keen: [0.85, 0.80, 0.60, 0.6, 0.8, 0.60],
                feels: [0.5, -0.3, 0.10, 0.0],
            },
            // The tongue tastes the air.
            Kind::LizardMan | Kind::LizardWoman => Senses {
                keen: [0.80, 0.50, 0.90, 0.9, 0.7, 0.70],
                feels: [0.5, -0.4, 0.15, 0.1],
            },
            Kind::Man | Kind::Woman => Senses {
                keen: [0.90, 0.60, 0.20, 0.5, 0.7, 0.80],
                feels: [0.5, -0.8, 0.15, 0.1],
            },
        }
    }

    /// How narrow it can turn, in metres.
    fn turns(self, going: &Going, act: Act) -> f32 {
        let least = match self {
            Kind::BurrowLeopard => 1.1,
            Kind::CrocLeaper => 1.3,
            Kind::Cragwing | Kind::CliffSquatter | Kind::Rollback | Kind::Condor => 0.7,
            Kind::BogHorse => 2.8,
            Kind::Silverleap => 1.2,
            _ => 0.6,
        };
        let speed = match act {
            Act::Run | Act::Bowl => going.flee.speed(),
            Act::Walk => going.stroll.speed(),
            _ => 0.0,
        };
        // What stands high does not use all the grip it has.
        let high = self.is_person() || self == Kind::BogHorse;
        (going.bends(speed) * if high { 1.4 } else { 1.0 }).max(least)
    }
}

impl Errand {
    fn length(way: &Way) -> f32 {
        match way {
            Way::Plane {
                turn,
                wide,
                straight,
                ..
            } => turn.abs() * wide + straight,
            _ => 0.0,
        }
    }

    /// How far along its way it is.
    fn gone(&self, kind: Kind, now: f32) -> f32 {
        let t = self.clock + now - self.began;
        let gone =
            kind.gone(&self.going, self.act, t) - kind.gone(&self.going, self.act, self.clock);
        if self.act == Act::Pounce {
            // It leaps as far as it needs to.
            gone * Self::length(&self.way)
                / kind.gone(&self.going, self.act, kind.time(&self.going, self.act).0)
        } else {
            gone
        }
    }

    fn place(&self, kind: Kind, now: f32) -> Place {
        match self.way {
            Way::Plane {
                turn,
                wide,
                spot,
                straight,
            } => {
                let most = Self::length(&self.way);
                let gone = self.gone(kind, now);
                let gone = if most > 0.0 {
                    gone.clamp(0.0, most)
                } else {
                    0.0
                };
                let round = turn.abs() * wide;
                let a = if round > 0.0 {
                    turn * (gone / round).min(1.0)
                } else {
                    0.0
                };
                let (s, c) = a.abs().sin_cos();
                let on = if spot {
                    Vec2::ZERO
                } else {
                    Vec2::new(s, (1.0 - c) * a.signum()) * wide
                };
                let on = on + Vec2::from_angle(a) * (gone - round).clamp(0.0, straight);
                Place {
                    at: self.from.at + self.from.turn * Vec3::new(on.x, 0.0, on.y),
                    turn: self.from.turn * Quat::from_rotation_y(-a),
                }
            }
            Way::Air { to, off, on } => self.flown(to, off, on, now),
            Way::Climbs { to } => {
                let t = now - self.began;
                let onto = self.from.on_wall() != to.on_wall();
                // Onto it and off it goes with the change of its pose.
                let share = if onto {
                    smooth(0.0, FADES, t)
                } else {
                    // By as many pushes as it takes.
                    let far = self.from.at.distance(to.at);
                    let many = Stride::pushes(&self.going, far);
                    Stride::risen(many, t / (self.ends - self.began))
                };
                Place {
                    at: self.from.at.lerp(to.at, share),
                    turn: self.from.turn.slerp(to.turn, share),
                }
            }
            Way::Thrown {
                going,
                slows,
                most,
                was,
            } => {
                let upright = smooth(0.0, FADES, now - self.began);
                // Struck off its feet above the ground, it comes down too.
                let falls = (now - self.began).max(0.0);
                let high = self.from.at.y - 0.5 * self.going.pull * falls * falls;
                let speed = going.length();
                let t = (now - self.began).clamp(0.0, speed / slows);
                let far = (speed * t - 0.5 * slows * t * t).min(most);
                let on = going.normalize_or_zero() * far + was.1 * (1.0 - upright);
                Place {
                    at: self.from.at.with_y(high.max(0.0)) + Vec3::new(on.x, 0.0, on.y),
                    turn: was.0.slerp(self.from.turn, upright),
                }
            }
            Way::Fall { to } => {
                let t = now - self.began;
                let down = (0.5 * self.going.pull * t * t).max(0.0);
                let share = (down / (self.from.at.y - to.at.y).max(0.1)).min(1.0);
                let at = self.from.at.lerp(to.at, share);
                Place {
                    // Out from the wall first, for there is stone below.
                    at: at.lerp(to.at.with_y(at.y), 0.6 * (share * (2.0 - share))),
                    turn: self.from.turn.slerp(to.turn, share),
                }
            }
        }
    }

    /// At which push it is, if it climbs by hand.
    fn stride(&self, now: f32) -> Option<Stride> {
        let Way::Climbs { to } = self.way else {
            return None;
        };
        if !self.from.on_wall() || !to.on_wall() {
            return None;
        }
        let many = Stride::pushes(&self.going, self.from.at.distance(to.at));
        let share = ((now - self.began) / (self.ends - self.began)).clamp(0.0, 0.9999);
        let at = share * many as f32;
        let after = (at.floor() + 1.0) / many as f32;
        Some(Stride {
            many: at as usize,
            into: at.fract(),
            to: Place {
                at: self.from.at.lerp(to.at, after),
                turn: to.turn,
            },
        })
    }

    /// On its curve through the air: along it, leaning into it, and at both
    /// ends as it stands there.
    fn flown(&self, to: Place, off: Vec3, on: Vec3, now: f32) -> Place {
        let long = self.ends - self.began;
        let at = |now: f32| {
            let t = ((now - self.began - 0.45) / (long - 0.45 - 0.30)).clamp(0.0, 1.0);
            let (t2, t3) = (t * t, t * t * t);
            self.from.at * (2.0 * t3 - 3.0 * t2 + 1.0)
                + to.at * (3.0 * t2 - 2.0 * t3)
                + off * long * (t3 - 2.0 * t2 + t)
                + on * long * (t3 - t2)
        };
        let step = 0.22;
        let (was, is, next) = (at(now - step), at(now), at(now + step));
        let going = (next - was) / (2.0 * step);
        let bends = (next - is * 2.0 + was) / (step * step);
        // It climbs and falls less steeply than its way does.
        let ahead = Vec3::new(going.x, going.y * 0.6, going.z);
        let ahead = ahead.normalize_or(self.from.ahead());
        let up = Vec3::Y * 9.0 + Vec3::new(bends.x, 0.0, bends.z).clamp_length_max(9.0);
        let air = Place::facing(ahead, up);
        let t = now - self.began;
        // Off a wall it first falls out from it, and then flies.
        let out = if self.from.on_wall() {
            Place::facing(self.from.up(), Vec3::Y)
        } else {
            self.from.turn
        };
        let out = self.from.turn.slerp(out, smooth(0.25, 0.80, t));
        let off = smooth(0.60, 1.30, t);
        let on = smooth(long - 1.0, long - 0.35, t);
        Place {
            at: is,
            turn: out.slerp(air, off).slerp(to.turn, on),
        }
    }

    /// How sharply it turns, for every metre it goes, a little before and
    /// after now.
    fn drive(&self, now: f32, kind: Kind) -> Drive {
        let Way::Plane {
            turn, wide, spot, ..
        } = self.way
        else {
            return Drive::AHEAD;
        };
        let (round, gone) = (turn.abs() * wide, self.gone(kind, now));
        let much = turn.signum() * smooth(0.18, -0.06, gone - round) / wide;
        if spot {
            Drive {
                ahead: 0.0,
                turn: turn.signum() / wide,
            }
        } else {
            Drive {
                ahead: 1.0,
                turn: if turn == 0.0 { 0.0 } else { much },
            }
        }
    }

    /// Its bones at a moment, and how far its eyes are shut.
    fn moved(
        &self,
        kind: Kind,
        frame: &Frame,
        now: f32,
        look: f32,
        cling: &Cling,
    ) -> ([Bone; BONES], f32) {
        let drive = self.drive(now, kind);
        let t = self.clock + now - self.began;
        let mut pose = match self.way {
            Way::Plane { .. } | Way::Fall { .. } | Way::Thrown { .. } | Way::Climbs { .. } => {
                kind.pose(frame, &self.going, self.act, t, drive)
            }
            Way::Air { .. } => {
                let long = self.ends - self.began;
                let t = now - self.began;
                let on = t - (long - LANDS);
                if t < RISES {
                    kind.pose(frame, &self.going, Act::Rise, t, drive)
                } else if on > 0.0 {
                    kind.pose(frame, &self.going, Act::Land, on.min(LANDS - 1e-3), drive)
                } else {
                    // It beats its wings until it is up, and glides in.
                    let glides = smooth(0.42, 0.55, t / long) * smooth(3.0, 3.8, long);
                    let beats = kind.pose(frame, &self.going, Act::Fly, t - RISES, drive);
                    let glide = kind.pose(frame, &self.going, Act::Glide, 0.0, drive);
                    beats.to(&glide, glides.max(smooth(-0.25, 0.0, on)))
                }
            }
        };
        // Its head goes after what it heeds, where the act leaves it free.
        let free = match self.act {
            // Belly to the stone it cannot turn its bill far.
            _ if self.from.on_wall() => 0.45,
            Act::Stand | Act::Walk | Act::Stalk | Act::Show | Act::Sit => 1.0,
            Act::Run => 0.4,
            _ => 0.0,
        };
        let look = look.clamp(-1.3, 1.3) * free;
        for k in [4, 5] {
            // And not elsewhere meanwhile.
            pose.turn[k] = pose.turn[k] * (1.0 - 0.8 * look.abs().min(1.0)) + 0.5 * look;
        }
        let clings = match self.way {
            Way::Plane { .. } => self.from.on_wall(),
            Way::Climbs { to } => to.on_wall(),
            _ => false,
        };
        if clings && self.going.holds != Holds::Pads {
            // Whatever it holds on to it holds on to as if it were there.
            let on = match self.way {
                Way::Climbs { to } if !self.from.on_wall() => to,
                _ => self.place(kind, now),
            };
            pose = cling.pose(frame, &self.going, &pose, &on, now);
        }
        (frame.stand(&pose), pose.shut)
    }
}

impl Mind {
    pub fn new(kind: Kind, eyes: Eyes, going: Going, seed: u64, from: Place, now: f32) -> Self {
        let errand = Errand {
            act: Act::Stand,
            going,
            began: now,
            clock: 0.0,
            ends: now + 1.0 + lot(0, seed),
            from,
            way: STAY,
        };
        Self {
            kind,
            going,
            seed,
            many: 1,
            home: from.ground(),
            errand,
            before: None,
            contact: None,
            focus: None,
            cling: Cling::default(),
            eyes,
            mood: Mood::Calm,
            feared: None,
            sated: now,
            down: now,
            struck: now,
            drowsy: 0.0,
            look: (0.0, now),
        }
    }

    pub fn act(&self) -> Act {
        self.errand.act
    }

    fn mass(&self) -> f32 {
        self.going.weight / self.going.pull
    }

    /// How it does something as drowsy as it is: whoever can hardly keep its
    /// eyes open does not run or dig for nothing. What it must do, it does.
    fn eased(&self, act: Act) -> Act {
        match act {
            _ if self.drowsy < 0.35 => act,
            Act::Run | Act::Bowl => Act::Walk,
            Act::Dig | Act::Hammer | Act::Scratch | Act::Feed => Act::Doze,
            _ => act,
        }
    }

    /// And how it goes then: with fewer steps.
    fn at_ease(&self) -> Going {
        let mut going = self.going;
        going.stroll.round *= 1.0 + 0.45 * self.drowsy;
        going
    }

    /// Sleep, if it is time for that; or it nods off where it stands.
    fn rests(&mut self, now: f32, place: &Place, around: &Around) -> Option<Errand> {
        let own = self.own(23);
        if self.mood != Mood::Calm || own > self.drowsy + 0.15 {
            return None;
        }
        if self.drowsy < 0.55 {
            let nods = self.drowsy > 0.25 && own < 0.8 * self.drowsy;
            return nods.then(|| self.whole(Act::Doze, now, place, 1));
        }
        // What likes the shade looks for some, while there is a sun.
        let at = place.ground();
        let hot = daylight(around.hour) > 0.3 && self.kind.nature().shade > 0.3;
        if hot
            && !place.on_wall()
            && !around.yard.shaded(at, around.hour)
            && self.errand.act != Act::Sleep
            && let Some(to) = self.shade(at, around)
            && let Some(go) = self.toward(Act::Walk, now, place, around, to)
        {
            return Some(go);
        }
        Some(self.whole(Act::Sleep, now, place, 4))
    }

    /// How far into its act it is, in seconds.
    pub fn clock(&self, now: f32) -> f32 {
        self.errand.clock + now - self.errand.began
    }

    pub fn flies(&self) -> bool {
        matches!(self.errand.way, Way::Air { .. })
    }

    /// What wings or holds bear of it, in newtons.
    pub fn borne(&self, yard: &Yard, place: &Place, now: f32) -> f32 {
        let weight = self.going.weight;
        if self.flies() {
            // It beats as hard as its way asks of it.
            return if self.going.sails() {
                3.0 * weight
            } else {
                0.0
            };
        }
        if place.on_wall() {
            return 1.6 * weight * grip(&self.going, yard, place, now);
        }
        0.0
    }

    /// Where it is about to come down.
    pub fn comes_to(&self) -> Option<Place> {
        match self.errand.way {
            Way::Air { to, .. } | Way::Fall { to } => Some(to),
            // Whoever leaps has the ground it leaps to.
            Way::Plane { .. } if self.errand.act == Act::Pounce => {
                Some(self.errand.place(self.kind, self.errand.ends))
            }
            Way::Plane { .. } | Way::Thrown { .. } | Way::Climbs { .. } => None,
        }
    }

    pub fn place(&self, now: f32) -> Place {
        self.errand.place(self.kind, now)
    }

    /// Its bones in the world, and how far its eyes are shut.
    pub fn bones(&self, frame: &Frame, now: f32) -> ([Bone; BONES], f32) {
        let place = self.place(now);
        let look = self.look.0;
        let (mut bones, mut shut) = self.errand.moved(self.kind, frame, now, look, &self.cling);
        if let Some(before) = &self.before {
            let t = smooth(0.0, FADES, now - self.errand.began);
            if t < 1.0 {
                // The last act goes on while it fades.
                let (was, was_shut) = before.moved(self.kind, frame, now, look, &self.cling);
                for (b, was) in bones.iter_mut().zip(was) {
                    b.at = was.at.lerp(b.at, t);
                    b.turn = was.turn.slerp(b.turn, t);
                }
                shut = was_shut + (shut - was_shut) * t;
            }
        }
        for b in &mut bones {
            b.at = place.at + place.turn * b.at;
            b.turn = place.turn * b.turn;
        }
        // It blinks, now and then.
        let beat = (now / 3.1 + lot(7, self.seed)).fract() * 3.1;
        (bones, shut.max(smooth(0.09, 0.0, (beat - 0.1).abs())))
    }

    /// Which way its nose points: its body, its neck and where it looks.
    pub fn looks(&self, frame: &Frame, now: f32) -> f32 {
        let ahead = self.place(now).ahead();
        let t = self.clock(now);
        let pose = self
            .kind
            .pose(frame, &self.errand.going, self.errand.act, t, Drive::AHEAD);
        let neck: f32 = pose.turn.iter().sum();
        let own = neck * (1.0 - 0.8 * self.look.0.abs().min(1.0)) + self.look.0;
        ahead.z.atan2(ahead.x) + own
    }

    fn own(&mut self, salt: u64) -> f32 {
        lot(self.many, self.seed ^ (salt << 8))
    }

    /// Notices what is about it, and takes up a new errand if it is time.
    /// To be asked as often as one likes: between errands it changes nothing
    /// but where its head is turned.
    pub fn live(&mut self, now: f32, around: &Around) {
        let place = self.place(now);
        if self.going.holds != Holds::Pads {
            let on = match self.errand.way {
                Way::Climbs { to } if !self.errand.from.on_wall() => to,
                _ => place,
            };
            let stride = self.errand.stride(now);
            self.cling.live(&self.going, around.yard, &on, now, stride);
        }
        let mut mood = self.sense(now, &place, around);
        self.drowsy = (self.kind.nature().hours).drowsy(around.hour, lot(5, self.seed));
        let threat = |f: Focus| f.what == What::Hunter;
        if mood == Mood::Pressed || (mood == Mood::Heeds && self.focus.is_some_and(threat)) {
            // Whoever is threatened is awake at once.
            self.drowsy = 0.0;
        } else if self.drowsy > 0.55 {
            // And all else is not worth getting up for.
            mood = Mood::Calm;
        }
        // A gust may be more than it can hold on in.
        let slips = place.on_wall()
            && !self.flies()
            && now > self.errand.began + 0.5
            && grip(&self.going, around.yard, &place, now) < 1.0;
        // Nor do its wings carry it for having once set out.
        let sinks = self.flies() && !self.going.sails();
        if sinks {
            let falls = self.falls(now, &place, around);
            self.take_up(falls, now);
            return;
        }
        let done = now >= self.errand.ends || slips;
        // What is begun in the air, or with all its strength, is ended.
        let bound = !matches!(self.errand.way, Way::Plane { .. })
            || matches!(
                self.errand.act,
                Act::Pounce | Act::Kick | Act::Snap | Act::Block
            );
        let woken = mood > self.mood;
        if mood < self.mood && !done {
            // It takes a while to believe that it is over.
        } else {
            self.mood = mood;
        }
        let blocked = !bound && self.runs_into(now, around);
        let ripe = self.may_leap(now, &place) || self.leapt_at(now, &place);
        if done || (!bound && (woken || blocked || ripe)) {
            self.mood = mood;
            let next = self.choose(now, &place, around, blocked);
            self.take_up(next, now);
        }
        if self.mood == Mood::Pressed
            && let Some(f) = self.focus
        {
            self.feared = Some((f.figure.ground(), now + 9.0));
        }
        self.watch(now, &place);
    }

    /// The head follows what it heeds, not all at once.
    fn watch(&mut self, now: f32, place: &Place) {
        let to = match (self.mood, self.focus) {
            (Mood::Calm, _) | (_, None) => 0.0,
            (_, Some(f)) => {
                let round = place.round_to(f.figure.at.with_y(1.0));
                // What is behind it, it looks at over one shoulder.
                if round.abs() > 2.6 { 0.0 } else { round }
            }
        };
        let (look, then) = self.look;
        let share = 1.0 - (-(now - then).max(0.0) * 7.0).exp();
        self.look = (look + (to - look) * share, now);
    }

    /// What someone is to it: by how each of them lives, and by what they
    /// are at.
    fn takes_for(&self, f: &Figure, hurries: bool) -> What {
        let nature = self.kind.nature();
        match f.who {
            Who::Stranger if hurries => What::Hunter,
            Who::Stranger => What::Other,
            Who::Beast(kind) if kind == self.kind => What::Kin,
            Who::Beast(kind) => match (nature.lives, kind.nature().lives) {
                // Not what is much larger than itself.
                (Lives::Predator, Lives::Prey) if f.mass < 0.9 * self.mass() => What::Food,
                (Lives::Predator, Lives::Prey) => What::Other,
                (Lives::Prey, Lives::Predator) if f.mass < 0.4 * self.mass() => What::Other,
                (Lives::Prey, Lives::Predator) => What::Hunter,
                // What lives by its wits minds a hunter that is at it.
                (Lives::Opportunist, Lives::Predator) => {
                    if matches!(f.act, Some(Act::Stalk | Act::Run | Act::Pounce)) {
                        What::Hunter
                    } else {
                        What::Other
                    }
                }
                _ => What::Other,
            },
        }
    }

    /// One moment of sensing, and what mood it leaves it in.
    fn sense(&mut self, now: f32, place: &Place, around: &Around) -> Mood {
        let mut senses = self.kind.senses();
        let asleep = self.errand.act == Act::Sleep;
        if asleep {
            // Shut eyes see nothing, and it hears half.
            senses.keen[Door::Eye as usize] = 0.0;
            senses.keen[Door::Ear as usize] *= 0.5;
            senses.keen[Door::Nose as usize] *= 0.4;
        }
        if matches!(
            self.errand.act,
            Act::Hammer | Act::Feed | Act::Dig | Act::Scratch
        ) {
            // Whoever is busy with something looks at that.
            senses.keen[Door::Eye as usize] *= 0.6;
        }
        let air_here = around.air(place.ground());
        let night = 1.0 - daylight(around.hour);
        let air = Water {
            light: 1.0 - 0.9 * night,
            clear: 34.0,
            // Wind is loud.
            noise: 0.03 + 0.012 * air_here.length().min(12.0),
            body: 2.0,
        };
        let from = place.ground();
        let looks = {
            let ahead = place.ahead();
            ahead.z.atan2(ahead.x) + self.look.0
        };
        let own = Figure {
            who: Who::Beast(self.kind),
            id: 0,
            at: place.at,
            going: Vec2::ZERO,
            looks,
            eyes: self.eyes,
            mass: self.mass(),
            act: None,
            up: place.on_wall(),
            to: None,
        };
        let mut objects = Vec::new();
        let mut met_with = Vec::new();
        for f in around.figures {
            let to = from - f.ground();
            let far = place.at.distance(f.at);
            let speed = f.going.length();
            let hurries = speed > 2.0 && f.going.dot(to) > 0.3 * speed * far;
            let what = self.takes_for(f, hurries);
            // Its own and those that mean nothing to it are not strangers.
            let minds = f.who == Who::Stranger || matches!(what, What::Food | What::Hunter);
            if !minds || (what == What::Food && f.up) {
                continue;
            }
            // An eye alone sees that something moves, but little that does
            // not.
            let sight = own.sees(around.yard, f.at);
            let seen = match sight {
                Sight::Both => 1.0,
                Sight::One => 0.15 + 0.75 * (speed / 1.2).min(1.0),
                Sight::Nothing => 0.0,
            };
            // It creeps, so as not to be heard or seen.
            let creeps = f.act == Some(Act::Stalk)
                || f.act == Some(Act::Stand) && speed < 0.1 && what == What::Hunter;
            let quiet = if creeps { 0.25 } else { 1.0 };
            let lamp = if f.who == Who::Stranger { 0.9 } else { 0.0 };
            objects.push(Object {
                what,
                far,
                shows: 0.9 * seen * (0.25 + 0.75 * quiet),
                glows: lamp * seen,
                sounds: (0.04 + 0.16 * speed.min(5.0) / 5.0) * quiet,
                smells: 0.5,
                // What stands at its side it feels, seen or not.
                stirs: if far < 1.5 {
                    0.7
                } else {
                    0.2 * speed.min(5.0) / 5.0
                },
                upstream: air_here.dot(to) > 0.0,
            });
            met_with.push(Focus {
                figure: *f,
                what,
                sight,
                hurries: hurries || matches!(f.act, Some(Act::Run | Act::Pounce)),
            });
        }
        let kept = self.contact.map(|(c, then)| (c, now - then));
        let met = senses.contact(&objects, &air, kept);
        match met {
            Some(c) if c.door != DOORS[5] => {
                self.contact = Some((c, now));
                self.focus = met_with.get(c.object).copied();
            }
            // Only its mind still has them, and has them where they were.
            Some(_) => {}
            None => {
                self.contact = None;
                self.focus = None;
            }
        }
        // When one of a flock flies up, the others do not ask why.
        let nature = self.kind.nature();
        let startled = nature.social > 0.5
            && nature.skittish > 0.7
            && !place.on_wall()
            && !asleep
            && around.figures.iter().any(|f| {
                f.who == Who::Beast(self.kind)
                    && f.act == Some(Act::Fly)
                    && f.at.y < 2.0
                    && f.at.distance(place.at) < 6.0
            });
        if startled {
            return Mood::Pressed;
        }
        let (Some(c), Some(f)) = (met, self.focus) else {
            return Mood::Calm;
        };
        if !c.known {
            return Mood::Calm;
        }
        let far = f.figure.at.distance(place.at);
        let (near, rushed) = nature.near();
        if f.what == What::Food {
            return if asleep || far > 13.0 {
                Mood::Calm
            } else {
                Mood::Heeds
            };
        }
        if far < near || (f.hurries && far < rushed) {
            Mood::Pressed
        } else if far < 11.0 && !asleep {
            Mood::Heeds
        } else {
            Mood::Calm
        }
    }

    /// How it likes it there: what its nature makes of the light, of its
    /// own, of the others and of the open.
    fn likes(&self, p: Vec2, around: &Around) -> f32 {
        let n = self.kind.nature();
        let mut good = 0.0;
        if n.shade != 0.0 {
            let day = daylight(around.hour);
            let shaded = around.yard.shaded(p, around.hour);
            good += 1.4 * n.shade * day * if shaded { 1.0 } else { -0.5 };
        }
        for f in around.figures {
            let far = f.ground().distance(p);
            if f.who == Who::Beast(self.kind) {
                // Near its own, but not on top of them; or well away.
                good -= if n.social > 0.0 {
                    n.social * ((far - 2.8).abs() / 6.0).min(1.5)
                } else {
                    -n.social * (3.0 / (0.6 + far)).min(2.0)
                };
                continue;
            }
            // Others in proportion to how they frighten it, and the more so
            // where they would see it.
            let what = self.takes_for(f, false);
            let fear = n.skittish
                * match what {
                    What::Hunter => 4.0,
                    What::Food => 0.0,
                    _ if f.who == Who::Stranger => 2.2,
                    _ => 0.6,
                };
            good -= fear * 2.0 / (1.0 + far);
        }
        // What takes fright keeps to walls; the hunter does so to hide.
        let wall = around
            .yard
            .crags
            .iter()
            .map(|c| (c.at.distance(p) - c.edge()).max(0.0))
            .fold(f32::MAX, f32::min);
        let stones = around.yard.land.iter().flat_map(|l| l.stones.near(p, 4.0));
        let wall = stones
            .map(|s| (s.at.distance(p) - s.half).max(0.0))
            .fold(wall, f32::min);
        // In open country: no water, nothing too steep, and not for ever
        // further from what it takes for its home.
        if let Some(land) = &around.yard.land {
            good -= 6.0 * land.bad(p) + 0.06 * (p.distance(self.home) - 25.0).max(0.0);
        }
        let hides = match n.lives {
            Lives::Predator => 0.35,
            _ => 0.5 * n.skittish,
        };
        good + hides * (-wall / 2.5).exp()
    }

    /// What it stays about: the middle of a yard, or in open country its
    /// home.
    fn middle(&self, around: &Around) -> Vec2 {
        match around.yard.land {
            Some(_) => self.home,
            None => Vec2::ZERO,
        }
    }

    /// The same all along a way.
    fn likes_way(&self, errand: &Errand, around: &Around) -> f32 {
        let long = errand.ends - errand.began;
        let at = |k: usize| {
            let now = errand.began + long * k as f32 / 5.0;
            errand.place(self.kind, now).ground()
        };
        (1..=5).map(|k| self.likes(at(k), around)).sum::<f32>() / 5.0
    }

    /// Whether something is in the air to come down on it. Then whatever it
    /// was about is over.
    fn leapt_at(&self, now: f32, place: &Place) -> bool {
        now > self.errand.began + 0.4
            && self.errand.act != Act::Run
            && self.mood == Mood::Pressed
            && self.focus.is_some_and(|f| {
                f.figure.act == Some(Act::Pounce) && f.figure.at.distance(place.at) < 4.6
            })
    }

    /// From how far off it leaps: as far as the pull lets it, and no further
    /// than it can judge.
    fn leaps(&self) -> f32 {
        (self.going.leap.far + REACHES).min(4.2)
    }

    /// Whether what it stalks has come near enough: then it waits no longer.
    fn may_leap(&self, now: f32, place: &Place) -> bool {
        self.kind == Kind::BurrowLeopard
            && self.mood == Mood::Heeds
            && matches!(self.errand.act, Act::Stalk | Act::Stand)
            && now >= self.sated
            && self
                .focus
                .is_some_and(|f| f.figure.at.with_y(0.0).distance(place.at) < self.leaps())
    }

    /// Whoever runs for its life does not go round what is a trifle to it.
    fn minds_not(&self, mass: f32) -> bool {
        self.mood == Mood::Pressed && mass < 0.3 * self.mass()
    }

    /// How it meets another: with what it has at hand.
    fn party(&self, frame: &Frame, now: f32) -> Party {
        let ready = match self.act() {
            _ if now < self.down => 0.0,
            Act::Sleep | Act::Pounce => 0.0,
            Act::Doze => 0.4,
            _ => 1.0,
        };
        let (was, is) = (self.place(now - 0.05), self.place(now));
        let going = (is.ground() - was.ground()) / 0.05;
        Party::of(&frame.brawn, going.clamp_length_max(12.0), ready)
    }

    /// Struck, it goes where that sends it, on its feet or not. What does
    /// not much change how it goes does not keep it from going on.
    fn takes_it(&mut self, felt: &Felt, going: Vec2, from: Vec2, now: f32, yard: &Yard) {
        let hard = felt.by.length();
        self.struck = now;
        if !felt.falls && hard < 0.10 + 0.30 * going.length() {
            return;
        }
        self.slides(going + felt.by, felt.falls, now, yard);
        if hard > 0.6 {
            self.mood = Mood::Pressed;
            self.feared = Some((from, now + 9.0));
        }
    }

    /// Two that lie against each other are not in one place: whoever is
    /// lighter is moved over, if it is not in the middle of a leap and has
    /// room. Whether it was.
    fn moved_over(&mut self, way: Vec2, deep: f32, now: f32, yard: &Yard) -> bool {
        let free = matches!(self.errand.way, Way::Plane { .. }) && self.act() != Act::Pounce;
        if !free || self.room(way, deep, now, yard) < 0.5 * deep {
            return false;
        }
        self.struck = now;
        let slows = slows(self.going.pull, false);
        self.slides(way * (2.0 * slows * deep).sqrt(), false, now, yard);
        true
    }

    /// How much of so far it can go that way before stone or the edge of the
    /// land is there.
    fn room(&self, way: Vec2, far: f32, now: f32, yard: &Yard) -> f32 {
        let takes = self.kind.takes(&self.place(now));
        let room = |far: &f32| {
            takes.iter().all(|(at, half)| {
                let to = *at + way * *far;
                let free = |c: &Crag| {
                    let is = to.distance(c.at);
                    is > c.edge() + half || is >= at.distance(c.at)
                };
                let past = |s: &Stone| {
                    let is = to.distance(s.at);
                    is > s.half + half || is >= at.distance(s.at)
                };
                let mut stones = yard.land.iter().flat_map(|l| l.stones.near(to, *half));
                yard.crags.iter().all(free)
                    && stones.all(past)
                    && to.length() < yard.reach.max(at.length() + 0.01)
            })
        };
        let steps = (1..=20).map(|k| far * k as f32 / 20.0);
        steps.take_while(room).last().unwrap_or(0.0)
    }

    /// So fast over the ground, until that stops it, or stone does, or the
    /// edge of the land.
    fn slides(&mut self, on: Vec2, falls: bool, now: f32, yard: &Yard) {
        let place = self.place(now);
        // On the ground it is, or will be in a moment.
        let (ahead, was) = (place.ahead(), place);
        let mut place = Place {
            at: place.at,
            ..Place::on_ground(place.ground(), ahead.z.atan2(ahead.x))
        };
        // Who was just getting off a wall comes to stand clear of it.
        if was.up().y < 0.98 {
            for _ in 0..4 {
                for c in &yard.crags {
                    for (at, half) in self.kind.takes(&place) {
                        let off = at - c.at;
                        let deep = (c.edge() + half - off.length()).max(0.0);
                        let out = off.normalize_or(Vec2::X) * deep;
                        place.at += Vec3::new(out.x, 0.0, out.y);
                    }
                }
            }
        }
        let was = (was.turn, was.ground() - place.ground());
        let slows = slows(self.going.pull, falls);
        let way = on.normalize_or_zero();
        let far = on.length_squared() / (2.0 * slows);
        let most = self.room(way, far, now, yard);
        // The harder it fell the longer it lies.
        let lies = if falls {
            0.8 + 0.5 * on.length().min(4.0)
        } else {
            0.15
        };
        // Whoever sleeps through it sleeps on.
        let act = if self.act() == Act::Sleep && !falls && on.length() < 1.5 {
            Act::Sleep
        } else {
            Act::Stand
        };
        let lasts = (on.length() / slows + lies).max(FADES);
        let mut next = self.stays(act, now, &place, lasts);
        next.way = Way::Thrown {
            going: on,
            slows,
            most,
            was,
        };
        if falls {
            self.down = next.ends - 0.2;
        }
        self.take_up(next, now);
    }

    /// Whether someone stands where it will be in a moment.
    fn runs_into(&self, now: f32, around: &Around) -> bool {
        if Errand::length(&self.errand.way) <= 0.0 || self.errand.from.on_wall() {
            return false;
        }
        let is = self.kind.takes(&self.place(now));
        let soon = self.kind.takes(&self.place(now + 0.5));
        is.iter().zip(&soon).any(|(is, (soon, half))| {
            around.others.iter().any(|(at, room, mass)| {
                let far = soon.distance(*at);
                !self.minds_not(*mass) && far < room + half && far < is.0.distance(*at) - 0.02
            })
        })
    }

    fn take_up(&mut self, mut next: Errand, now: f32) {
        // What goes on goes on in step.
        if next.act == self.errand.act
            && self.kind.time(&self.going, next.act).1 == 0.0
            && !self.flies()
        {
            next.clock = self.errand.clock + now - self.errand.began;
        }
        // Whoever comes down from high up faster than legs can take lies there.
        if matches!(next.way, Way::Fall { .. }) && self.going.holds == Holds::Hands {
            let high = next.from.at.y;
            if high > 0.8 + 1.2 * self.going.leg {
                next.ends += 1.0 + 0.4 * high;
                self.down = next.ends - 0.4;
            }
        }
        self.before = Some(self.errand);
        self.errand = next;
        self.many += 1;
    }

    // ---- what there is to choose from

    /// Stays where it is and does so for so many seconds.
    fn stays(&self, act: Act, now: f32, place: &Place, seconds: f32) -> Errand {
        Errand {
            act,
            going: self.going,
            began: now,
            clock: 0.0,
            ends: now + seconds,
            from: *place,
            way: STAY,
        }
    }

    /// Does it as many times as it goes.
    fn whole(&self, act: Act, now: f32, place: &Place, times: usize) -> Errand {
        let act = self.eased(act);
        let (long, from) = self.kind.time(&self.going, act);
        self.stays(act, now, place, long + (long - from) * (times - 1) as f32)
    }

    fn goes(&self, act: Act, now: f32, place: &Place, way: Way) -> Errand {
        let act = self.eased(act);
        let going = self.at_ease();
        let length = Errand::length(&way);
        // When it is there, by how fast it goes; and what goes on already goes
        // on in its pace.
        let clock = if act == self.errand.act {
            self.clock(now)
        } else {
            0.0
        };
        let seconds = self.kind.lasts(&going, act, clock, length);
        Errand {
            act,
            going,
            began: now,
            clock: if self.kind.gathers(act) { clock } else { 0.0 },
            ends: now + seconds,
            from: *place,
            way,
        }
    }

    /// Turns on the spot until it looks there, or away from there.
    fn turns(
        &self,
        now: f32,
        place: &Place,
        around: &Around,
        to: Vec2,
        away: bool,
    ) -> Option<Errand> {
        let round = place.round_to(Vec3::new(to.x, 0.0, to.y));
        let round = if away {
            round - PI * round.signum()
        } else {
            round
        };
        self.turned(now, place, around, round)
    }

    fn turned(&self, now: f32, place: &Place, around: &Around, turn: f32) -> Option<Errand> {
        if turn.abs() < 0.30 {
            return None;
        }
        let act = if place.on_wall() {
            Act::Climb
        } else {
            Act::Walk
        };
        let wide = if self.kind == Kind::Cragwing {
            0.35
        } else {
            0.55
        };
        let way = |turn: f32| Way::Plane {
            turn,
            wide,
            spot: true,
            straight: 0.0,
        };
        let turned = self.goes(act, now, place, way(turn));
        if place.on_wall() || self.clear(&turned, around) {
            return Some(turned);
        }
        // Or the other way round.
        let other = self.goes(act, now, place, way(turn - TAU * turn.signum()));
        self.clear(&other, around).then_some(other)
    }

    /// The way to somewhere on the ground: round until it looks there, then
    /// straight. None if it cannot turn so narrowly.
    fn way_to(&self, act: Act, place: &Place, to: Vec2, short: f32) -> Option<Way> {
        let d = place.turn.inverse() * (Vec3::new(to.x, 0.0, to.y) - place.at);
        let s = if d.z < 0.0 { -1.0 } else { 1.0 };
        let (x, z) = (d.x, d.z * s);
        let wide = self.kind.turns(&self.going, act);
        // From the circle beside it, the line that touches it and goes there.
        let (ox, oz) = (x, z - wide);
        let far = ox.hypot(oz);
        if far <= wide * 1.02 {
            return None;
        }
        let straight = (far * far - wide * wide).sqrt();
        let turn = (oz.atan2(ox) + (wide / straight).atan()).rem_euclid(TAU);
        let turn = if turn > TAU - 0.05 { 0.0 } else { turn };
        Some(Way::Plane {
            turn: turn * s,
            wide,
            spot: false,
            straight: (straight - short).max(0.0),
        })
    }

    /// Whether nothing stands in that way.
    fn clear(&self, errand: &Errand, around: &Around) -> bool {
        let long = errand.ends - errand.began;
        let many = (Errand::length(&errand.way) / 0.30).ceil() as usize + 1;
        let from = errand.from.ground();
        let stood = self.kind.takes(&errand.from);
        (1..=many).all(|k| {
            let now = errand.began + long * k as f32 / many as f32;
            let place = errand.place(self.kind, now);
            let at = place.ground();
            let takes = self.kind.takes(&place);
            let free = |mid: Vec2, room: f32| {
                takes.iter().zip(&stood).all(|((at, half), stood)| {
                    let far = at.distance(mid);
                    // What it is too near to already it may leave.
                    far > room + half || far > stood.0.distance(mid) + 0.01
                })
            };
            let shut = |l: &Relief| {
                l.bad(at) > 0.95 && l.bad(from) <= 0.95
                    || (takes.iter())
                        .any(|(at, half)| !l.stones.near(*at, *half).all(|s| free(s.at, s.half)))
            };
            !around.yard.land.as_deref().is_some_and(shut)
                && (at.length() < around.yard.reach || at.length() < from.length())
                && around.yard.crags.iter().all(|c| free(c.at, c.edge()))
                && (around.others.iter())
                    .all(|(o, room, mass)| self.minds_not(*mass) || free(*o, *room))
                && around
                    .figures
                    .iter()
                    .filter(|f| f.who == Who::Stranger)
                    // Not over whoever is there, unless it means to.
                    .all(|f| errand.act == Act::Stalk || free(f.ground(), 0.3))
        })
    }

    /// Of many ways to go, the best that is clear: `worth` says how good it
    /// is to end up somewhere.
    fn best(
        &mut self,
        act: Act,
        now: f32,
        place: &Place,
        around: &Around,
        far: (f32, f32),
        worth: impl Fn(Vec2) -> f32,
    ) -> Option<Errand> {
        // Whoever goes far in one bound does not go for a step.
        let easy = (self.going.stroll.speed() / 0.8).clamp(0.3, 1.6);
        let far = if act == Act::Walk {
            (far.0 * easy, far.1 * easy)
        } else {
            far
        };
        let from = place.ground();
        let mut best: Option<(f32, Errand)> = None;
        for n in 0..28 {
            let own = |salt: u64| lot(self.many * 32 + n, self.seed ^ (salt << 8));
            let d = Vec2::from_angle(own(1) * TAU) * (far.0 + (far.1 - far.0) * own(2));
            let to = from + d;
            let Some(way) = self.way_to(act, place, to, 0.0) else {
                continue;
            };
            let errand = self.goes(act, now, place, way);
            let good = worth(to) + self.likes_way(&errand, around);
            if best.as_ref().is_none_or(|b| good > b.0) && self.clear(&errand, around) {
                best = Some((good, errand));
            }
        }
        best.map(|b| b.1)
    }

    /// Goes there, round what is in the way.
    fn toward(
        &mut self,
        act: Act,
        now: f32,
        place: &Place,
        around: &Around,
        to: Vec2,
    ) -> Option<Errand> {
        if let Some(way) = self.way_to(act, place, to, 0.0) {
            let errand = self.goes(act, now, place, way);
            // Straight there, unless it can take its time and that way is not
            // to its liking.
            let hurries = act == Act::Run || self.likes_way(&errand, around) > -0.9;
            if hurries && self.clear(&errand, around) {
                return Some(errand);
            }
        }
        self.best(act, now, place, around, (2.0, 6.0), |p| -p.distance(to))
    }

    fn choose(&mut self, now: f32, place: &Place, around: &Around, blocked: bool) -> Errand {
        if !self.going.stands() && !place.on_wall() {
            // Too heavy for its legs, it lies where it lies and tries.
            return self.stays(Act::Stand, now, place, 3.0);
        }
        if blocked && self.mood == Mood::Calm {
            // It lets the other go first, and goes elsewhere.
            let waits = 0.6 + 1.2 * self.own(3);
            if self.own(4) < 0.6 {
                return self.stays(Act::Stand, now, place, waits);
            }
        }
        // Having run it looks back, for it does not see behind it.
        if self.mood == Mood::Calm
            && self.errand.act == Act::Run
            && let Some((feared, _)) = self.feared.filter(|f| now < f.1)
            && place.round_to(Vec3::new(feared.x, 0.0, feared.y)).abs() > 0.30
        {
            if let Some(turn) = self.turns(now, place, around, feared, false) {
                return turn;
            }
            // No room to turn: it is still at its heels.
            let away = |p: Vec2| p.distance(feared);
            if let Some(off) = self.best(Act::Run, now, place, around, (5.0, 9.0), away) {
                return off;
            }
        }
        // It nods off, before it sleeps.
        if (0.25..0.55).contains(&self.drowsy)
            && !place.on_wall()
            && let Some(nods) = self.rests(now, place, around)
        {
            return nods;
        }
        match self.kind {
            Kind::BurrowLeopard => self.leopard(now, place, around),
            Kind::CrocLeaper => self.leaper(now, place, around),
            Kind::Cragwing => self.cragwing(now, place, around),
            _ if place.on_wall() && self.going.holds == Holds::Hands => {
                self.on_ledges(now, place, around)
            }
            _ if place.on_wall() => self.on_sheer(now, place, around),
            _ => self.walker(now, place, around),
        }
    }

    /// Those that go on the ground and have no ways of their own beyond
    /// their habits: they stand their ground or get away, sleep when it is
    /// time, feed, and go about.
    fn walker(&mut self, now: f32, place: &Place, around: &Around) -> Errand {
        let habits = self.kind.habits();
        let own = self.own(21);
        let at = place.ground();
        if let Some(f) = self.heeded() {
            let whom = f.figure.ground();
            let far = whom.distance(at);
            if self.mood == Mood::Pressed {
                let braves = own < habits.braves && self.errand.act != habits.with;
                if !braves || far > 4.0 {
                    let away = |p: Vec2| p.distance(whom);
                    let off = self.best(habits.flees, now, place, around, (6.0, 12.0), away);
                    if let Some(off) = off {
                        return off;
                    }
                }
                // A kick goes out behind; all else is for its face.
                let back = habits.with == Act::Kick;
                if habits.with != Act::Curl
                    && let Some(turn) = self.turns(now, place, around, whom, back)
                {
                    return turn;
                }
                let times = if habits.with == Act::Curl { 2 } else { 1 };
                return self.whole(habits.with, now, place, times);
            }
            if let Some(turn) = self.turns(now, place, around, whom, false) {
                return turn;
            }
            if far < 6.0 && own < 0.7 * habits.braves {
                // What has nothing to show does what it would do in need.
                let shows = self.kind.acts().contains(&Act::Show);
                let act = if shows { Act::Show } else { habits.with };
                return self.whole(act, now, place, 1);
            }
            return self.stays(Act::Stand, now, place, 1.6 + 1.6 * own);
        }
        if let Some(rest) = self.rests(now, place, around) {
            return rest;
        }
        let home = self.home;
        if own < habits.feeds {
            return self.whole(Act::Feed, now, place, 1 + usize::from(own < 0.2));
        }
        if self.kind.is_person() && own < 0.30 {
            return self.whole(Act::Sit, now, place, 2);
        }
        if self.going.holds == Holds::Hands
            && let Some(climb) = self.goes_climbing(now, place, around)
        {
            return climb;
        }
        let own = self.own(22);
        if own < 0.25 {
            return self.stays(Act::Stand, now, place, 3.0 + 6.0 * own);
        }
        // Now and then it goes for the sake of going.
        let act = match own {
            o if o > 0.93 => Act::Run,
            o if o > 0.88 => habits.flees,
            _ => Act::Walk,
        };
        let near = |p: Vec2| -0.12 * (p.distance(home) - 6.0).max(0.0);
        self.best(act, now, place, around, habits.ranges, near)
            .unwrap_or_else(|| self.stays(Act::Stand, now, place, 2.0))
    }

    /// How high its hips are when it has just got hold of a wall.
    fn mounts(&self) -> f32 {
        1.08 * self.going.leg
    }

    /// The nearest place on a wall near the ground where it could hold on,
    /// and go on up from there.
    fn climbable(&self, now: f32, from: Vec2, around: &Around) -> Option<Place> {
        let high = self.mounts();
        let mut best: Option<(f32, Place)> = None;
        for crag in &around.yard.crags {
            for side in 0..Crag::SIDES {
                for n in -2..=2 {
                    let place = Place {
                        at: crag.on(side, 0.2 * n as f32, high),
                        turn: Place::facing(Vec3::Y, Crag::side(side)),
                    };
                    let far = place.ground().distance(from);
                    let goes_on = |up: f32| {
                        let there = Place {
                            at: place.at + Vec3::Y * up,
                            ..place
                        };
                        grip(&self.going, around.yard, &there, now) >= 1.1
                    };
                    if best.is_none_or(|b| far < b.0)
                        && [0.0, 0.1, 0.2, 0.3, 0.4, 0.5].into_iter().all(goes_on)
                    {
                        best = Some((far, place));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Where it stands before it gets hold of that.
    fn before(&self, wall: &Place) -> Vec2 {
        let out = wall.up();
        wall.ground() + Vec2::new(out.x, out.z) * 0.80
    }

    /// Now and then a wall is there to be climbed: to its foot, round to it,
    /// and up.
    fn goes_climbing(&mut self, now: f32, place: &Place, around: &Around) -> Option<Errand> {
        let at = place.ground();
        let wall = self.climbable(now, at, around)?;
        let foot = self.before(&wall);
        let far = foot.distance(at);
        // Whoever is there already is so because it wants to go up.
        if far > 0.45 {
            return (far < 9.0 && self.own(27) < 0.35)
                .then(|| self.toward(Act::Walk, now, place, around, foot))?;
        }
        if self.own(28) < 0.2 {
            return None;
        }
        if let Some(turn) = self.turns(now, place, around, wall.ground(), false) {
            return Some(turn);
        }
        let mut up = self.stays(Act::Climb, now, place, 0.8);
        up.way = Way::Climbs { to: wall };
        Some(up)
    }

    /// By fingers and toes: up as far as there are ledges, a look round from
    /// there, and down again to the ground.
    fn on_ledges(&mut self, now: f32, place: &Place, around: &Around) -> Errand {
        let own = self.own(29);
        let holds = |p: &Place| grip(&self.going, around.yard, p, now);
        if holds(place) < 1.0 {
            return self.falls(now, place, around);
        }
        let rested = self.errand.act == Act::Stand;
        // Whatever hunts it is down there.
        let hunted = self.focus.is_some_and(|f| f.what == What::Hunter);
        if self.mood != Mood::Calm && (hunted || !rested) {
            return self.stays(Act::Stand, now, place, 1.5 + 2.0 * own);
        }
        let reached = |by: f32| {
            let there = |k: usize| Place {
                at: place.at + Vec3::Y * by.signum() * 0.1 * k as f32,
                ..*place
            };
            let most = (1..=(by.abs() / 0.1) as usize).map(there);
            most.take_while(|p| holds(p) >= 1.05 && p.at.y >= self.mounts() - 0.05)
                .last()
        };
        let goes = |to: Place| {
            let far = to.at.distance(place.at);
            let speed = self.kind.gone(&self.going, Act::Climb, 1.0);
            let mut go = self.stays(Act::Climb, now, place, far / speed);
            go.way = Way::Climbs { to };
            go
        };
        let downwards = self.drowsy > 0.25 || self.many.is_multiple_of(3) || own < 0.25;
        if !downwards
            && let Some(to) = reached(0.8 + 3.0 * own)
            && to.at.y > place.at.y + 0.25
        {
            return goes(to);
        }
        if !rested && own < 0.7 {
            return self.stays(Act::Stand, now, place, 2.0 + 4.0 * own);
        }
        if let Some(to) = reached(-6.0)
            && to.at.y < place.at.y - 0.05
        {
            return goes(to);
        }
        // Its feet are near enough to the ground.
        let foot = self.before(place);
        let free = |(o, r, _): &(Vec2, f32, f32)| o.distance(foot) > r + 0.3;
        if !around.others.iter().all(free) {
            return self.stays(Act::Stand, now, place, 1.5);
        }
        let ahead = -place.up();
        let mut off = self.stays(Act::Stand, now, place, 0.8);
        off.way = Way::Climbs {
            to: Place::on_ground(foot, ahead.z.atan2(ahead.x)),
        };
        off
    }

    /// On rock that has no ledges, on its pads: it sits there, and goes a
    /// little way now and then.
    fn on_sheer(&mut self, now: f32, place: &Place, around: &Around) -> Errand {
        if grip(&self.going, around.yard, place, now) < 1.0 {
            return self.falls(now, place, around);
        }
        let own = self.own(24);
        if let Some(f) = self.heeded() {
            if self.mood == Mood::Pressed && f.figure.at.distance(place.at) < 2.2 {
                return self.whole(Act::Snap, now, place, 1);
            }
            return self.stays(Act::Stand, now, place, 1.5 + own);
        }
        if self.drowsy > 0.55 && own < 0.9 {
            return self.whole(Act::Sleep, now, place, 4);
        }
        if own < 0.45 {
            // Straight ahead, as far as that side goes; or round first.
            let ahead = (1..=12)
                .map(|n| 0.15 * n as f32)
                .take_while(|far| {
                    let to = place.at + place.ahead() * (*far + 0.55);
                    super::cling::pads_hold(around.yard, place, to)
                })
                .last();
            if let Some(straight) = ahead.filter(|f| *f > 0.4) {
                let way = Way::Plane {
                    turn: 0.0,
                    wide: 1.0,
                    spot: false,
                    straight,
                };
                return self.goes(Act::Climb, now, place, way);
            }
            let round = if self.own(25) < 0.5 { 1.3 } else { -1.3 };
            if let Some(turn) = self.turned(now, place, around, round) {
                return turn;
            }
        }
        if own < 0.60 {
            return self.whole(Act::Doze, now, place, 1);
        }
        self.stays(Act::Stand, now, place, 3.0 + 4.0 * own)
    }

    /// Whom it heeds, unless it is calm.
    fn heeded(&self) -> Option<Focus> {
        self.focus.filter(|_| self.mood != Mood::Calm)
    }

    fn leopard(&mut self, now: f32, place: &Place, around: &Around) -> Errand {
        let at = place.ground();
        let home = self.home;
        let at_home = at.distance(home) < 1.6;
        let own = self.own(5);
        if let Some(f) = self.heeded() {
            let whom = f.figure.ground();
            let far = whom.distance(at);
            if self.mood == Mood::Pressed {
                if at_home {
                    // Its back to it, and then the back does the rest.
                    if let Some(turn) = self.turns(now, place, around, whom, true) {
                        return turn;
                    }
                    return self.whole(Act::Block, now, place, 2);
                }
                if let Some(run) = self.toward(Act::Run, now, place, around, home) {
                    return run;
                }
                return self.whole(Act::Block, now, place, 1);
            }
            if now >= self.sated {
                if far < self.leaps() {
                    if let Some(turn) = self.turns(now, place, around, whom, false) {
                        return turn;
                    }
                    self.sated = now + 14.0;
                    // Its mouth is a metre ahead of it, and it means to
                    // come down on whom it leaps at.
                    let short = 0.95;
                    let mut leap = self.whole(Act::Pounce, now, place, 1);
                    // As far as it needs to, but not into a crag.
                    let alone = Around {
                        figures: &[],
                        others: &[],
                        ..*around
                    };
                    let most = (far - short).clamp(0.0, self.going.leap.far);
                    for share in [1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.2, 0.0] {
                        leap.way = Way::Plane {
                            turn: 0.0,
                            wide: 1.0,
                            spot: false,
                            straight: most * share,
                        };
                        // It throws itself no harder than it needs to.
                        let far = (most * share).max(0.6);
                        leap.going.leap = Leap::over(far, self.going.pull);
                        leap.ends = now + self.kind.time(&leap.going, Act::Pounce).0;
                        if self.clear(&leap, &alone) {
                            break;
                        }
                    }
                    return leap;
                }
                if let Some(stalk) = self.stalks(now, place, around, &f.figure, own) {
                    return stalk;
                }
            }
        }
        // By day it sleeps, in the shade: at its hole, or wherever there is
        // some.
        let sleepy = self.drowsy > 0.55;
        if self.mood != Mood::Calm {
            if !at_home && let Some(back) = self.toward(Act::Walk, now, place, around, home) {
                return back;
            }
        } else if sleepy {
            if around.yard.shaded(at, around.hour) && own < 0.85 {
                return self.whole(Act::Sleep, now, place, 4);
            }
            if let Some(to) = self.shade(at, around)
                && let Some(go) = self.toward(Act::Walk, now, place, around, to)
            {
                return go;
            }
        }
        match own {
            o if o < 0.24 => self.whole(Act::Dig, now, place, 2),
            o if o < 0.42 => self.stays(Act::Stand, now, place, 2.0 + 4.0 * o),
            _ => self
                .best(Act::Walk, now, place, around, (3.0, 8.0), |p| {
                    // It keeps to its own.
                    -(p.distance(home) - 5.0).abs()
                })
                .unwrap_or_else(|| self.stays(Act::Stand, now, place, 2.0)),
        }
    }

    /// The nearest place in the shade where there is room to lie.
    fn shade(&self, from: Vec2, around: &Around) -> Option<Vec2> {
        let spots = around.yard.crags.iter().flat_map(|c| {
            (0..48).map(move |n| {
                let far = c.edge() + 0.9 + 0.6 * (n / 16) as f32;
                c.at + Vec2::from_angle(n as f32 / 16.0 * TAU) * far
            })
        });
        spots
            .filter(|p| p.length() < around.yard.reach - 1.0 && around.yard.shaded(*p, around.hour))
            .filter(|p| {
                around
                    .others
                    .iter()
                    .all(|(o, r, _)| o.distance(*p) > r + 1.2)
            })
            .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
    }

    /// Nearer to it, by where it does not look, and so that the wind does not
    /// tell it.
    fn stalks(
        &mut self,
        now: f32,
        place: &Place,
        around: &Around,
        whom: &Figure,
        own: f32,
    ) -> Option<Errand> {
        let is = |p: Vec2| Vec3::new(p.x, 0.0, p.y);
        let seen = whom.sees(around.yard, place.at);
        let still = self.errand.act == Act::Stand;
        // Seen, it is a stone, for as long as it can bear to be one.
        if seen != Sight::Nothing && !still && own < 0.75 {
            return Some(self.stays(Act::Stand, now, place, 0.8 + 2.0 * own));
        }
        let at = whom.ground();
        let far = at.distance(place.ground());
        let wind = around.air(at).normalize_or_zero();
        let near = 0.8 * self.leaps();
        let mut stalk = self.best(Act::Stalk, now, place, around, (1.6, 5.0), |p| {
            let hidden = match whom.sees(around.yard, is(p)) {
                Sight::Nothing => 2.6,
                Sight::One => 0.8,
                Sight::Both => 0.0,
            };
            let to = p - at;
            let scent = wind.dot(to.normalize_or_zero());
            // Near enough to leap from is near enough.
            hidden + 0.7 * scent - (to.length() - near).abs().min(far)
        })?;
        stalk.ends = stalk.ends.min(now + 2.4 + 2.0 * own);
        Some(stalk)
    }

    fn leaper(&mut self, now: f32, place: &Place, around: &Around) -> Errand {
        let at = place.ground();
        let own = self.own(6);
        if let Some(f) = self.heeded() {
            let whom = f.figure.ground();
            let far = whom.distance(at);
            let flees = self.mood == Mood::Pressed && far > 2.3;
            let had_enough = self.errand.act == Act::Stand && far < 6.0;
            if flees || had_enough || (far <= 2.3 && own < 0.35) {
                let away = |p: Vec2| p.distance(whom);
                if let Some(off) = self.best(Act::Run, now, place, around, (6.0, 12.0), away) {
                    return off;
                }
            }
            if let Some(turn) = self.turns(now, place, around, whom, false) {
                return turn;
            }
            if far <= 2.3 {
                let act = if own < 0.62 { Act::Kick } else { Act::Snap };
                return self.whole(act, now, place, 1);
            }
            return self.stays(Act::Stand, now, place, 1.6 + 1.6 * own);
        }
        // What others have dug up or knocked loose is worth a walk.
        let found = |p: &&Vec2| p.distance(at) < 14.0;
        let near = |p: &Vec2| p.distance_squared(at);
        let left = around.left.iter().filter(found);
        if let Some(left) = left.min_by(|a, b| near(a).total_cmp(&near(b)))
            && self.own(14) < 0.8
        {
            if left.distance(at) < 1.6 {
                return self.whole(Act::Feed, now, place, 1);
            }
            if let Some(go) = self.toward(Act::Walk, now, place, around, *left) {
                return go;
            }
        }
        let hour = around.hour;
        // Only where the sun comes to.
        if (10.0..16.0).contains(&hour) && own < 0.5 && !around.yard.shaded(at, hour) {
            return self.whole(Act::Bask, now, place, 4);
        }
        if self.drowsy > 0.55 && own < 0.8 {
            return self.whole(Act::Sleep, now, place, 4);
        }
        let middle = self.middle(around);
        let anywhere = |p: Vec2| -0.2 * p.distance(middle);
        let (act, far) = match own {
            o if o < 0.34 => return self.whole(Act::Feed, now, place, 2),
            o if o < 0.44 => return self.whole(Act::Scratch, now, place, 1),
            o if o < 0.56 => return self.stays(Act::Stand, now, place, 6.0),
            o if o < 0.70 => (Act::Run, (6.0, 11.0)),
            _ => (Act::Walk, (3.0, 7.0)),
        };
        self.best(act, now, place, around, far, anywhere)
            .unwrap_or_else(|| self.stays(Act::Stand, now, place, 3.0))
    }

    fn cragwing(&mut self, now: f32, place: &Place, around: &Around) -> Errand {
        let own = self.own(7);
        if place.on_wall() {
            return self.on_a_wall(now, place, around, own);
        }
        if self.mood == Mood::Pressed {
            // Up a crag, or anywhere else; and hopping if it cannot get up.
            let whom = self.focus.map_or(place.ground(), |f| f.figure.ground());
            let off = self
                .crossing(now, place, around)
                .or_else(|| self.descent(now, place, around))
                .or_else(|| {
                    let away = |p: Vec2| 1.5 * p.distance(whom);
                    self.best(Act::Walk, now, place, around, (1.0, 2.4), away)
                });
            if let Some(off) = off {
                return off;
            }
        }
        if let Some(f) = self.heeded() {
            let whom = f.figure.ground();
            if self.mood == Mood::Pressed
                && let Some(turn) = self.turns(now, place, around, whom, true)
            {
                // Its back to it, and off from there.
                return turn;
            }
            if whom.distance(place.ground()) < 7.5 {
                if let Some(turn) = self.turns(now, place, around, whom, false) {
                    return turn;
                }
                return self.whole(Act::Show, now, place, 1);
            }
        }
        if (self.drowsy > 0.5 || own < 0.13 * self.going.flight.min(4.0))
            && let Some(off) = self.crossing(now, place, around)
        {
            return off;
        }
        let middle = self.middle(around);
        match own {
            o if o < 0.44 => self.whole(Act::Hammer, now, place, 1),
            o if o < 0.62 => self.stays(Act::Stand, now, place, 2.8),
            _ => self
                .best(Act::Walk, now, place, around, (0.8, 2.4), |p| {
                    -0.2 * p.distance(middle)
                })
                // No room for that: then through the air.
                .or_else(|| self.descent(now, place, around))
                .unwrap_or_else(|| self.stays(Act::Stand, now, place, 1.4)),
        }
    }

    fn on_a_wall(&mut self, now: f32, place: &Place, around: &Around, own: f32) -> Errand {
        let going = self.going;
        let holds = |p: &Place| grip(&going, around.yard, p, now);
        if holds(place) < 1.0 {
            // It is slipping: anywhere else is better.
            let off = self
                .crossing(now, place, around)
                .or_else(|| self.descent(now, place, around));
            return off.unwrap_or_else(|| self.falls(now, place, around));
        }
        // It hangs head down, whatever else it does.
        let off = place.round_to(place.at - Vec3::Y);
        let down = Place {
            at: place.at,
            turn: place.turn * Quat::from_rotation_y(-off),
        };
        if holds(&down) >= 1.0
            && let Some(turn) = self.turned(now, place, around, off)
        {
            return turn;
        }
        let night = self.drowsy > 0.55;
        if night && self.mood == Mood::Calm {
            return self.whole(Act::Sleep, now, place, 4);
        }
        let high = place.at.y;
        let heeds = self.mood != Mood::Calm;
        if high > 2.0 && off.abs() < 0.4 && own < 0.42 && !heeds {
            // As far down as there is something to hold on to.
            let most = (0.5 + 2.2 * own).min(high - 1.3);
            let step = 0.1;
            let far = (1..=(most / step) as usize)
                .map(|n| n as f32 * step)
                .take_while(|far| {
                    holds(&Place {
                        at: place.at + place.ahead() * *far,
                        turn: place.turn,
                    }) >= 1.05
                })
                .last();
            if let Some(straight) = far.filter(|f| *f > 0.25) {
                let way = Way::Plane {
                    turn: 0.0,
                    wide: 1.0,
                    spot: false,
                    straight,
                };
                return self.goes(Act::Climb, now, place, way);
            }
        }
        if own < 0.66 && !heeds {
            return self.whole(Act::Hammer, now, place, 1);
        }
        if own < 0.80 || (heeds && high > 2.0) {
            return self.stays(Act::Stand, now, place, 2.8);
        }
        let off = if self.own(8) < 0.5 && !heeds {
            self.descent(now, place, around)
        } else {
            self.crossing(now, place, around)
        };
        off.unwrap_or_else(|| self.stays(Act::Stand, now, place, 1.4))
    }

    /// Down to the ground beside the crag, to where there is most room.
    fn falls(&self, now: f32, place: &Place, around: &Around) -> Errand {
        let from = place.ground();
        let free = |p: Vec2| {
            let near = around.others.iter().map(|(o, r, _)| o.distance(p) - r);
            let stone = around
                .yard
                .crags
                .iter()
                .map(|c| c.at.distance(p) - c.edge());
            near.fold(1.6, f32::min).min(stone.fold(1.6, f32::min)) - 0.12 * p.distance(from)
        };
        let spot = (0..48)
            .map(|n| from + Vec2::from_angle(n as f32 / 12.0 * TAU) * 0.7 * (n / 12) as f32)
            .max_by(|a, b| free(*a).total_cmp(&free(*b)))
            .expect("many");
        let ahead = place.ahead() + place.up() * 0.5;
        let high = place.at.y.max(0.05);
        Errand {
            act: Act::Stand,
            going: self.going,
            began: now,
            clock: 0.0,
            ends: now + (2.0 * high / self.going.pull).sqrt() + 1.2,
            from: *place,
            way: Way::Fall {
                to: Place::on_ground(spot, ahead.z.atan2(ahead.x)),
            },
        }
    }

    /// Through the air to a place, if nothing is in between.
    fn flight(
        &self,
        now: f32,
        place: &Place,
        to: Place,
        on: Vec3,
        around: &Around,
    ) -> Option<Errand> {
        // Off a wall it need not throw itself up: falling is as good.
        let falls = if place.on_wall() { 1.4 } else { 1.0 };
        if self.going.flight * falls < 1.0 {
            return None;
        }
        let yard = around.yard;
        let far = place.at.distance(to.at);
        let whole = (to.at - place.at).with_y(0.0).normalize_or_zero();
        let off = if place.on_wall() {
            place.up() * 3.4 + Vec3::Y * 0.6
        } else {
            place.ahead() * 2.8 + Vec3::Y * 3.0
        };
        // It does not leave or come with its back to where it goes.
        if off.dot(whole) < 0.0 || on.dot(whole) < 0.0 {
            return None;
        }
        // The wind carries it, or is against it.
        let with = around.air(place.ground()).dot(Vec2::new(whole.x, whole.z));
        let pace = (self.going.flies_at.clamp(4.6, 7.0) + 0.35 * with).clamp(2.6, 8.5);
        let errand = Errand {
            act: Act::Fly,
            going: self.going,
            began: now,
            clock: 0.0,
            ends: now + 1.9 + far / pace,
            from: *place,
            way: Way::Air { to, off, on },
        };
        let long = errand.ends - now;
        let free = (0..40).all(|k| {
            let at = errand.place(self.kind, now + long * k as f32 / 40.0).at;
            // At both ends it is where it is.
            let ends = at.distance(place.at).min(at.distance(to.at)) < 1.7;
            let ground = Vec2::new(at.x, at.z);
            let past = |c: &Crag| at.y > c.high + 0.8 || ground.distance(c.at) > c.edge() + 1.3;
            (ends || (yard.crags.iter().all(past) && at.y > 0.5)) && at.y > -0.01
        });
        // Nor does it turn over in the air.
        let turn = |k: usize| errand.place(self.kind, now + long * k as f32 / 80.0).turn;
        let free = free && (0..80).all(|k| turn(k).angle_between(turn(k + 1)) < 0.45);
        free.then_some(errand)
    }

    /// Across to a crag, to where there are holds enough: by its own, out of
    /// the wind, and the further from what frightens it the better.
    fn crossing(&mut self, now: f32, place: &Place, around: &Around) -> Option<Errand> {
        if around.yard.crags.is_empty() {
            return None;
        }
        let mut best: Option<(f32, Errand)> = None;
        for n in 0..70 {
            let own = |salt: u64| lot(self.many * 96 + n, self.seed ^ (salt << 8));
            let crag = &around.yard.crags[n % around.yard.crags.len()];
            let side = (own(15) * Crag::SIDES as f32) as usize % Crag::SIDES;
            let out = Crag::side(side);
            let along = (crag.wide() - 0.55).max(0.0) * (2.0 * own(16) - 1.0);
            let at = crag.on(side, along, crag.high * (0.42 + 0.40 * own(9)));
            // It comes in from below and lands head up.
            let to = Place {
                at,
                turn: Place::facing(Vec3::Y, out),
            };
            // One more than it needs, for the wind is not always the same.
            let holds = grip(&self.going, around.yard, &to, now);
            let crowded = around.figures.iter().any(|f| {
                (f.up && f.at.distance(at) < 1.9) || f.to.is_some_and(|to| to.distance(at) < 1.9)
            });
            if at.distance(place.at) < 3.0 || holds < 1.25 || crowded {
                continue;
            }
            let on = -out * 2.2 + Vec3::Y * 1.6;
            let good = own(10) + 0.3 * holds.min(2.0)
                - 0.05
                    * around
                        .air(Vec2::new(at.x, at.z))
                        .dot(Vec2::new(-out.x, -out.z))
                + self.likes(Vec2::new(at.x, at.z) + Vec2::new(out.x, out.z), around);
            if best.as_ref().is_none_or(|b| good > b.0)
                && let Some(errand) = self.flight(now, place, to, on, around)
            {
                best = Some((good, errand));
            }
        }
        best.map(|b| b.1)
    }

    /// Down to somewhere open.
    fn descent(&mut self, now: f32, place: &Place, around: &Around) -> Option<Errand> {
        let mut best: Option<(f32, Errand)> = None;
        for n in 0..16 {
            let own = |salt: u64| lot(self.many * 16 + n, self.seed ^ (salt << 8));
            let open = around.yard.land.is_some();
            let reach = if open { 26.0 } else { around.yard.reach };
            let off = Vec2::from_angle(own(11) * TAU) * (reach * 0.75 * own(12).sqrt());
            let spot = if open { self.home + off } else { off };
            let room = 1.9;
            let crowded = around
                .others
                .iter()
                .any(|(o, r, _)| o.distance(spot) < r + room)
                || (around.yard.crags.iter()).any(|c| c.at.distance(spot) < c.edge() + room)
                || (around.yard.land.iter()).any(|l| l.stones.near(spot, room).next().is_some());
            let d = spot - place.ground();
            let drowns = around.yard.land.as_ref().is_some_and(|l| l.bad(spot) > 0.6);
            if crowded || drowns || d.length() < 3.0 {
                continue;
            }
            let ahead = d.normalize();
            let to = Place::on_ground(spot, ahead.y.atan2(ahead.x));
            let on = Vec3::new(ahead.x, -0.45, ahead.y) * 2.4;
            // Down by its own, and against the wind, as all that fly do.
            let against = -around.air(spot).dot(ahead) * 0.06;
            let good = own(13) + against + self.likes(spot, around);
            if best.as_ref().is_none_or(|b| good > b.0)
                && let Some(errand) = self.flight(now, place, to, on, around)
            {
                best = Some((good, errand));
            }
        }
        best.map(|b| b.1)
    }
}

/// Some of them in one yard, for as long as one likes to watch: a leopard,
/// two leapers and three cragwings, one of each of the others, two crags and
/// a hole.
#[derive(Clone, Debug)]
pub struct Pen {
    pub yard: Yard,
    pub minds: Vec<Mind>,
    pub bodies: Vec<Body>,
    frames: Vec<Frame>,
    /// How each kind goes under the pull it was last told.
    going: Vec<Going>,
    pulled: Pull,
    /// What has been left lying about, and since when.
    left: Vec<(Vec2, f32)>,
    /// What whoever is among them had of the last blow.
    pub knocked: Felt,
    /// Who has gone limp.
    pub limp: Vec<bool>,
    pub tuning: Tuning,
}

/// How each kind goes under such a pull.
fn goings(frames: &[Frame], pull: Pull) -> Vec<Going> {
    let pull = pull.get() as f32;
    frames.iter().map(|f| f.brawn.going(pull)).collect()
}

impl Pen {
    pub fn new(seed: u64) -> Self {
        let yard = Yard {
            crags: vec![
                Crag::new(Vec2::new(5.2, -5.0), 1.75, 6.4, seed ^ 0x51),
                Crag::new(Vec2::new(-6.6, -2.6), 1.55, 5.2, seed ^ 0x52),
            ],
            reach: 17.0,
            pull: Pull::EARTH,
            wind: Vec2::new(2.4, 1.8),
            land: None,
        };
        let frames: Vec<Frame> = Kind::ALL
            .iter()
            .map(|k| k.made(true).frame.expect("it has bones"))
            .collect();
        let going = goings(&frames, yard.pull);
        let minds: Vec<Mind> = [
            (Kind::BurrowLeopard, (-3.0, 6.4), -0.6),
            (Kind::CrocLeaper, (1.6, 1.2), 0.4),
            (Kind::CrocLeaper, (-1.8, -6.4), 1.4),
            (Kind::Cragwing, (5.6, 4.6), 2.4),
            (Kind::Cragwing, (7.8, 3.2), 3.0),
            (Kind::Cragwing, (7.4, 6.0), -2.6),
            (Kind::Rollback, (0.4, 10.4), 2.0),
            (Kind::Condor, (11.0, 0.4), -2.8),
            (Kind::BogHorse, (-10.5, 5.6), 0.5),
            (Kind::Silverleap, (11.0, 9.6), -2.4),
            (Kind::LizardMan, (-3.0, -11.4), 1.2),
            (Kind::LizardWoman, (-6.4, -11.0), 0.8),
            (Kind::Man, (2.4, -11.8), 1.7),
            (Kind::Woman, (4.6, -12.6), 1.9),
            (Kind::CliffSquatter, (0.0, 0.0), 0.0),
        ]
        .into_iter()
        .enumerate()
        .map(|(k, (kind, (x, z), look))| {
            // The squatter has the second crag, on a side that is as if cut.
            let from = if kind == Kind::CliffSquatter {
                let crag = &yard.crags[1];
                let bare = |k: &usize| !crag.ledges.iter().any(|l| l.side == *k);
                let side = (0..Crag::SIDES).find(bare).unwrap_or(0);
                Place {
                    at: crag.on(side, 0.0, 0.55 * crag.high),
                    turn: Place::facing(Vec3::NEG_Y, Crag::side(side)),
                }
            } else {
                Place::on_ground(Vec2::new(x, z), look)
            };
            let eyes = Eyes::of(&frames[kind as usize]);
            Mind::new(
                kind,
                eyes,
                going[kind as usize],
                seed ^ (0x11 * (k as u64 + 1)),
                from,
                0.0,
            )
        })
        .collect();
        Self {
            pulled: yard.pull,
            going,
            yard,
            bodies: vec![Body::default(); minds.len()],
            limp: vec![false; minds.len()],
            tuning: Tuning::SET,
            minds,
            frames,
            left: Vec::new(),
            knocked: Felt::default(),
        }
    }

    /// Open country with nobody in it yet.
    pub fn open(pull: Pull, reach: f32) -> Self {
        let frames: Vec<Frame> = Kind::ALL
            .iter()
            .map(|k| k.made(true).frame.expect("it has bones"))
            .collect();
        Self {
            going: goings(&frames, pull),
            pulled: pull,
            yard: Yard {
                crags: Vec::new(),
                reach,
                pull,
                wind: Vec2::ZERO,
                land: Some(Arc::new(Relief::default())),
            },
            minds: Vec::new(),
            bodies: Vec::new(),
            frames,
            left: Vec::new(),
            knocked: Felt::default(),
            limp: Vec::new(),
            tuning: Tuning::SET,
        }
    }

    /// One more comes, who is the last of them then.
    pub fn comes(&mut self, kind: Kind, seed: u64, at: Vec2, looks: f32, now: f32) {
        let eyes = Eyes::of(&self.frames[kind as usize]);
        let going = self.going[kind as usize];
        let from = Place::on_ground(at, looks);
        self.minds
            .push(Mind::new(kind, eyes, going, seed, from, now));
        self.bodies.push(Body::default());
        self.limp.push(false);
    }

    /// One of them is gone, and the last takes its number.
    pub fn goes(&mut self, k: usize) {
        self.minds.swap_remove(k);
        self.bodies.swap_remove(k);
        self.limp.swap_remove(k);
    }

    pub fn frame(&self, kind: Kind) -> &Frame {
        &self.frames[kind as usize]
    }

    /// How each of them looks to the others.
    pub fn figure(&self, k: usize, now: f32) -> Figure {
        let m = &self.minds[k];
        let (was, is) = (m.place(now - 0.1), m.place(now));
        Figure {
            who: Who::Beast(m.kind),
            id: k + 1,
            at: is.at,
            going: (is.ground() - was.ground()) / 0.1,
            looks: m.looks(self.frame(m.kind), now),
            eyes: m.eyes,
            mass: m.mass(),
            act: Some(m.act()),
            up: m.flies() || is.on_wall(),
            to: m.comes_to().map(|p| p.at),
        }
    }

    /// All of them, at a moment.
    pub fn live(&mut self, now: f32, hour: f32, stranger: Option<Stranger>) {
        if self.yard.pull != self.pulled {
            // Another world: what each is about it does as it set out, and
            // what comes next as its body goes here.
            self.pulled = self.yard.pull;
            self.going = goings(&self.frames, self.pulled);
            for m in &mut self.minds {
                m.going = self.going[m.kind as usize];
            }
        }
        let all: Vec<Figure> = (0..self.minds.len()).map(|k| self.figure(k, now)).collect();
        let stranger = stranger.map(|s| Figure {
            who: Who::Stranger,
            id: 0,
            at: Vec3::new(s.at.x, 0.0, s.at.y),
            going: s.going,
            looks: s.looks,
            eyes: Eyes::PERSON,
            mass: 70.0,
            act: None,
            up: false,
            to: None,
        });
        for k in 0..self.minds.len() {
            if self.limp[k] {
                continue;
            }
            let figures: Vec<Figure> = all
                .iter()
                .filter(|f| f.id != k + 1 && f.at.distance_squared(all[k].at) < FAR * FAR)
                .copied()
                .chain(stranger)
                .collect();
            // Those before it have chosen by now, and it goes by that.
            // And one in the air has the ground it comes down on.
            let others: Vec<(Vec2, f32, f32)> = (self.minds.iter().enumerate())
                .filter(|(n, _)| *n != k)
                .map(|(_, m)| (m, m.comes_to().unwrap_or_else(|| m.place(now))))
                .filter(|(_, place)| !place.on_wall())
                .filter(|(_, place)| place.at.distance_squared(all[k].at) < FAR * FAR)
                .flat_map(|(m, place)| {
                    let takes = m.kind.takes(&place);
                    takes.map(|(at, room)| (at, room, m.mass()))
                })
                .collect();
            let left: Vec<Vec2> = self.left.iter().map(|l| l.0).collect();
            let around = Around {
                yard: &self.yard,
                figures: &figures,
                others: &others,
                hour,
                now,
                left: &left,
            };
            let mind = &mut self.minds[k];
            let was = (mind.act(), mind.place(now));
            mind.live(now, &around);
            let on = was.1.ground() + Vec2::new(was.1.ahead().x, was.1.ahead().z);
            match was.0 {
                Act::Dig | Act::Hammer if mind.act() != was.0 && !was.1.on_wall() => {
                    self.left.push((on, now));
                }
                // And what is found is eaten.
                Act::Feed if mind.act() != was.0 => {
                    self.left.retain(|l| l.0.distance(on) > 2.6);
                }
                _ => {}
            }
        }
        self.left.retain(|l| now - l.1 < 70.0);
        self.meets(now, stranger);
    }

    /// Whoever comes up against another, has it of them and they of it.
    fn meets(&mut self, now: f32, stranger: Option<Figure>) {
        let pull = self.yard.pull.get() as f32;
        // One on the ground, or not far above it.
        let there = |m: &Mind| {
            let place = m.place(now);
            (!place.on_wall() && place.at.y < 0.7).then(|| m.kind.takes(&place))
        };
        let rounds: Vec<_> = self.minds.iter().map(there).collect();
        // Which two of their rounds are deepest in each other, and where.
        let touch = |a: &[(Vec2, f32)], b: &[(Vec2, f32)]| {
            a.iter()
                .flat_map(|p| b.iter().map(move |q| (p, q)))
                .map(|(p, q)| (p.1 + q.1 - p.0.distance(q.0), p.0, q.0))
                .filter(|t| t.0 > 0.0)
                .max_by(|s, t| s.0.total_cmp(&t.0))
        };
        for a in 0..self.minds.len() {
            let Some(mine) = &rounds[a] else { continue };
            for (b, theirs) in rounds.iter().enumerate().take(a) {
                let Some(theirs) = theirs else { continue };
                let last = self.minds[a].struck.max(self.minds[b].struck);
                if now - last < 0.25 {
                    continue;
                }
                let Some((deep, p, q)) = touch(mine, theirs) else {
                    continue;
                };
                let party = |k: usize| {
                    let m = &self.minds[k];
                    m.party(&self.frames[m.kind as usize], now)
                };
                let (one, two) = (party(a), party(b));
                let to = (q - p).normalize_or(Vec2::X);
                if let Some([f, g]) = meet(&one, &two, to, pull) {
                    let on = (p + q) * 0.5;
                    self.strike(a, &f, one.going, on, now);
                    self.strike(b, &g, two.going, on, now);
                } else if deep > 0.18 {
                    // The lighter one, or if that cannot, the other.
                    let mut sides = [(a, -to), (b, to)];
                    if one.mass > two.mass {
                        sides.reverse();
                    }
                    for (k, way) in sides {
                        if self.minds[k].moved_over(way, deep - 0.05, now, &self.yard) {
                            break;
                        }
                    }
                }
            }
            // And whoever has come to see them is no less of a body.
            let Some(who) = stranger else { continue };
            if now - self.minds[a].struck < 0.25 {
                continue;
            }
            if let Some((_, p, q)) = touch(mine, &[(who.ground(), 0.28)]) {
                let m = &self.minds[a];
                let one = m.party(&self.frames[m.kind as usize], now);
                let two = Party::of(&self.frames[Kind::Man as usize].brawn, who.going, 1.0);
                let to = (q - p).normalize_or(Vec2::X);
                if let Some([f, g]) = meet(&one, &two, to, pull) {
                    self.strike(a, &f, one.going, (p + q) * 0.5, now);
                    self.knocked = g;
                }
            }
        }
    }

    /// One of them has a blow, at a place.
    fn strike(&mut self, k: usize, felt: &Felt, going: Vec2, on: Vec2, now: f32) {
        let m = &mut self.minds[k];
        m.takes_it(felt, going, on, now, &self.yard);
        let frame = &self.frames[m.kind as usize];
        let high = 0.8 * frame.brawn.legs[0];
        let with = felt.by * frame.brawn.mass;
        self.bodies[k].shove(
            frame,
            Vec3::new(on.x, high, on.y),
            Vec3::new(with.x, 0.0, with.y),
        );
    }

    /// How one of them is at a moment, weight and wind and all: its bones in
    /// the world, and how far its eyes are shut.
    pub fn stand(&mut self, k: usize, now: f32) -> ([Bone; BONES], f32) {
        let mind = &self.minds[k];
        let frame = &self.frames[mind.kind as usize];
        let (want, shut) = mind.bones(frame, now);
        let place = mind.place(now);
        let tone = match mind.act() {
            _ if self.limp[k] || now < mind.down => 0.0,
            // What sleeps is not quite limp.
            Act::Sleep if !place.on_wall() => 1.0 - 0.45 * smooth(1.5, 3.0, mind.clock(now)),
            _ => 1.0,
        };
        // Who is so near that they may touch.
        let near = |o: &Mind| o.place(now).at.distance_squared(place.at) < 9.0;
        let others: Vec<(Rod, f32)> = (self.minds.iter().enumerate())
            .filter(|(n, o)| *n != k && near(o))
            .flat_map(|(n, o)| self.bodies[n].rods(&self.frames[o.kind as usize], now))
            .collect();
        let works = Works {
            yard: &self.yard,
            tuning: self.tuning,
            tone,
            hangs: place.on_wall() && !mind.flies(),
            borne: mind.borne(&self.yard, &place, now),
            others: &others,
        };
        let bones = self.bodies[k].follow(frame, &want, now, &works);
        (bones, shut)
    }

    /// Pushes one of them, with so many newton seconds.
    pub fn shove(&mut self, k: usize, on: Vec3, with: Vec3, now: f32) {
        let m = &self.minds[k];
        let frame = &self.frames[m.kind as usize];
        if m.flies() || m.place(now).on_wall() {
            return self.bodies[k].shove(frame, on, with);
        }
        let party = m.party(frame, now);
        let felt = party.pushed(Vec2::new(with.x, with.z), self.yard.pull.get() as f32);
        self.strike(k, &felt, party.going, Vec2::new(on.x, on.z), now);
    }

    /// How far whoever stands there has to give way to the bodies that are
    /// there already.
    pub fn crowds(&self, at: Vec2, now: f32) -> Vec2 {
        let there = self.minds.iter().filter_map(|m| {
            let place = m.place(now);
            (!place.on_wall() && place.at.y < 0.7).then(|| m.kind.takes(&place))
        });
        there
            .flatten()
            .map(|(p, half)| {
                let off = at - p;
                off.normalize_or(Vec2::X) * (half + 0.20 - off.length()).max(0.0)
            })
            .max_by(|a, b| a.length().total_cmp(&b.length()))
            .unwrap_or(Vec2::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 30.0;

    /// Whoever comes: walking about, standing, running at them.
    fn comer(now: f32) -> Option<Stranger> {
        let at = |t: f32| {
            // Slowly round for a while, and quickly for a while.
            let turn = t * 0.05 + 2.2 * (t / 21.0).sin();
            Vec2::from_angle(turn) * (6.0 + 5.0 * (t / 13.0).sin())
        };
        let going = (at(now) - at(now - STEP)) / STEP;
        (now > 40.0).then(|| Stranger {
            at: at(now),
            going,
            looks: going.to_angle(),
        })
    }

    /// Ten minutes in the pen, day and night. None goes into a crag, off the
    /// yard or through another; none leaps from one place to another; and
    /// each does all it can do.
    #[test]
    fn a_day_in_the_pen() {
        let mut did: Vec<(Kind, Act, usize)> = Vec::new();
        let (mut deepest, mut leapt) = (f32::MIN, f32::MIN);
        let (mut blows, mut falls) = (0, 0);
        for seed in 0..6 {
            let mut pen = Pen::new(seed);
            let mut was: Vec<Place> = pen.minds.iter().map(|m| m.place(0.0)).collect();
            for n in 1..18_000 {
                let now = n as f32 * STEP;
                let hour = (now / 25.0 + 6.0 * seed as f32) % 24.0;
                pen.yard.wind = Vec2::from_angle(now / 90.0) * (4.0 + 4.0 * (now / 40.0).sin());
                pen.live(
                    now,
                    hour,
                    comer(now).filter(|_| !((now / 60.0) as usize).is_multiple_of(3)),
                );
                for m in &pen.minds {
                    blows += usize::from(m.struck == now);
                    falls += usize::from(m.struck == now && m.down > now);
                }
                for (m, was) in pen.minds.iter().zip(&mut was) {
                    let own = m.kind.acts().contains(&m.act());
                    assert!(own, "{:?} does {:?}", m.kind, m.act());
                    let place = m.place(now);
                    let far = place.at.distance(was.at);
                    assert!(
                        far < 0.40,
                        "{:?} {:?} leaps {far} at {now}",
                        m.kind,
                        m.act()
                    );
                    let spun = place.turn.angle_between(was.turn);
                    assert!(
                        spun < 0.55,
                        "{:?} {:?} spins {spun} at {now}",
                        m.kind,
                        m.act()
                    );
                    *was = place;
                    assert!(place.at.y > -0.02, "{:?} is under the ground", m.kind);
                    if m.kind == Kind::Cragwing
                        && place.on_wall()
                        && !m.flies()
                        && now - m.errand.began > 1.0
                    {
                        // Nothing hangs on nothing.
                        // One of them may be on its way to the next.
                        assert!(m.cling.holds() >= 2, "{} holds at {now}", m.cling.holds());
                    }
                    match did.iter_mut().find(|d| (d.0, d.1) == (m.kind, m.act())) {
                        Some(d) => d.2 += 1,
                        None => did.push((m.kind, m.act(), 1)),
                    }
                    // Nor does one that is getting on or off a wall count.
                    let climbs = matches!(m.errand.way, Way::Climbs { .. });
                    let leans = place.up().y < 0.98;
                    if m.flies() || climbs || leans {
                        continue;
                    }
                    let at = place.ground();
                    assert!(at.length() < pen.yard.reach + 0.6, "{:?} is gone", m.kind);
                    for c in &pen.yard.crags {
                        for (at, half) in m.kind.takes(&place) {
                            let deep = c.edge() + half - at.distance(c.at);
                            assert!(deep < 0.34, "{:?} is {deep} in a crag", m.kind);
                        }
                    }
                }
                for (k, a) in pen.minds.iter().enumerate() {
                    for b in &pen.minds[..k] {
                        let up = |m: &Mind| m.flies() || m.place(now).on_wall();
                        if up(a) || up(b) {
                            continue;
                        }
                        for (p, one) in a.kind.takes(&a.place(now)) {
                            for (q, two) in b.kind.takes(&b.place(now)) {
                                let deep = one + two - p.distance(q);
                                if [a, b].iter().any(|m| {
                                    let climbs = matches!(m.errand.way, Way::Climbs { .. });
                                    climbs || now - m.struck < 1.0 || now < m.down
                                }) {
                                    leapt = leapt.max(deep);
                                    continue;
                                }
                                deepest = deepest.max(deep);
                            }
                        }
                    }
                }
            }
        }
        println!("deepest {deepest}, where they meet {leapt}");
        println!("{blows} blows, {falls} falls");
        assert!(blows > 10 && falls > 3);
        // Rounds are wider than bodies are.
        assert!(leapt < 0.90, "{leapt}");
        assert!(deepest < 0.45, "one goes {deepest} into another");
        for d in &did {
            println!("{:?} {:?} {:.0} s", d.0, d.1, d.2 as f32 * STEP);
        }
        // What lives on a wall goes on the ground only if it falls, and all
        // else is by chance: a few it may not have come to.
        let mut never = Vec::new();
        for kind in Kind::ALL {
            for act in kind.acts() {
                let shown = did.iter().any(|d| (d.0, d.1) == (kind, *act));
                let flown = matches!(act, Act::Rise | Act::Glide | Act::Land);
                let fallen =
                    kind == Kind::CliffSquatter && matches!(act, Act::Walk | Act::Run | Act::Show);
                if !(shown || flown || fallen) {
                    never.push((kind, *act));
                }
            }
        }
        println!("never: {never:?}");
        assert!(never.len() < 5, "{never:?}");
    }

    /// One number is changed and nothing else, and all of them live by it:
    /// where wings and claws no longer do, the cragwings come down and stay
    /// down.
    #[test]
    fn they_all_live_by_the_pull() {
        let flown = |pull: f64| {
            let mut pen = Pen::new(3);
            let (mut flies, mut up, mut far) = (0, 0, 0.0f32);
            for n in 1..9_000 {
                let now = n as f32 * STEP;
                if now > 30.0 {
                    pen.yard.pull = Pull(pull);
                }
                let was: Vec<Vec3> = pen.minds.iter().map(|m| m.place(now - STEP).at).collect();
                pen.live(now, 12.0, comer(now));
                for (m, was) in pen.minds.iter().zip(was) {
                    far = far.max(m.place(now).at.distance(was));
                    if m.kind == Kind::Cragwing && now > 40.0 {
                        flies += usize::from(m.flies());
                        up += usize::from(m.place(now).at.y > 0.3);
                    }
                }
            }
            println!("{pull:5.2}: flies {flies}, up {up}, at most {far:.2} m at once");
            (flies, up)
        };
        let [moon, earth, twice, four] = [1.62, crate::gravity::EARTH, 19.6, 39.2].map(flown);
        assert!(moon.0 > 0 && earth.0 > 0);
        assert_eq!(twice.0, 0);
        assert_eq!((four.0, four.1), (0, 0), "they hang on nothing");
    }

    /// What fifty of them cost for one picture. Prints it.
    #[test]
    #[ignore = "a measurement"]
    fn what_fifty_cost() {
        let mut pen = Pen::new(1);
        let beasts: Vec<_> = pen.minds.iter().map(|m| m.kind.made(true)).collect();
        let clock = std::time::Instant::now();
        let mut sum = 0.0;
        // Each asked sixty times a second, as when they are drawn.
        for n in 0..6000 {
            let k = n % pen.minds.len();
            let beast = &beasts[k];
            let (bones, shut) = pen.stand(k, (n / pen.minds.len()) as f32 / 60.0);
            let frame = beast.frame.as_ref().expect("bones");
            sum += frame.bent(&beast.corners, &bones, shut)[0].x;
        }
        let ms = clock.elapsed().as_secs_f64() * 1e3 / 120.0;
        println!("{ms:.2} ms for fifty ({sum:.0})");
    }

    /// Their natures show in where they are: the hunter in the shade and out
    /// of sight of what it stalks, what is hunted by its own, and what basks
    /// in the sun.
    #[test]
    fn their_natures_tell() {
        let share = |(yes, all): (f32, f32)| yes / all.max(1.0);
        let (mut shaded, mut anywhere) = ((0.0, 0.0), (0.0, 0.0));
        let (mut unseen, mut chance) = ((0.0, 0.0), (0.0, 0.0));
        let (mut apart, mut alone) = ((0.0, 0.0), (0.0, 0.0));
        for seed in 10..34 {
            let mut pen = Pen::new(seed);
            for n in 0..9_000 {
                let now = n as f32 * STEP;
                // Half of it in the late afternoon, half at dusk.
                let hour = if seed % 2 == 0 { 16.0 } else { 20.6 };
                // At dusk somebody goes slowly round among them.
                let turn = now * 0.09;
                let walks = Stranger {
                    at: Vec2::from_angle(turn) * 6.5,
                    going: Vec2::from_angle(turn).perp() * 0.6,
                    looks: turn + PI / 2.0,
                };
                pen.live(now, hour, (hour > 17.0).then_some(walks));
                if n % 15 != 0 {
                    continue;
                }
                let count = |s: &mut (f32, f32), yes: bool| {
                    s.0 += f32::from(u8::from(yes));
                    s.1 += 1.0;
                };
                let any = Vec2::from_angle(lot(n, 5) * TAU) * 11.0 * lot(n, 6).sqrt();
                for m in &pen.minds {
                    let at = m.place(now).ground();
                    match m.kind {
                        Kind::BurrowLeopard if hour < 17.0 => {
                            count(&mut shaded, pen.yard.shaded(at, hour));
                            count(&mut anywhere, pen.yard.shaded(any, hour));
                        }
                        Kind::BurrowLeopard => {
                            let Some(f) = m
                                .focus
                                .filter(|f| m.act() == Act::Stalk && f.figure.id == 0)
                            else {
                                continue;
                            };
                            let of = |p: Vec2| {
                                f.figure.sees(&pen.yard, Vec3::new(p.x, 0.0, p.y)) == Sight::Nothing
                            };
                            count(&mut unseen, of(at));
                            count(&mut chance, of(any));
                        }
                        Kind::Cragwing => {
                            let near = |k: Kind| {
                                (pen.minds
                                    .iter()
                                    .filter(|o| o.kind == k && !std::ptr::eq(*o, m)))
                                .map(|o| o.place(now).ground().distance(at))
                                .fold(f32::MAX, f32::min)
                            };
                            apart.0 += near(Kind::Cragwing);
                            apart.1 += 1.0;
                            alone.0 += near(Kind::CrocLeaper).min(any.distance(at));
                            alone.1 += 1.0;
                        }
                        _ => {}
                    }
                }
            }
        }
        println!(
            "leopard in the shade {:.2}, anywhere {:.2}",
            share(shaded),
            share(anywhere)
        );
        println!(
            "stalks unseen {:.2} of {}, by chance {:.2}",
            share(unseen),
            unseen.1,
            share(chance)
        );
        println!(
            "cragwings {:.1} m apart, from others {:.1}",
            share(apart),
            share(alone)
        );
        assert!(share(shaded) > 1.5 * share(anywhere));
        assert!(share(unseen) > share(chance) + 0.06);
        assert!(share(apart) < share(alone));
    }

    /// Asked twice, it does the same.
    #[test]
    fn the_same_seed_lives_the_same() {
        let lived = |seed: u64| {
            let mut pen = Pen::new(seed);
            for n in 0..3000 {
                let now = n as f32 * STEP;
                pen.live(now, 19.0, comer(now));
            }
            pen.minds
                .iter()
                .map(|m| m.place(100.0).at)
                .collect::<Vec<_>>()
        };
        assert_eq!(lived(3), lived(3));
        assert_ne!(lived(3), lived(4));
    }

    /// One that walks up to the leopard is leapt at. One that runs at them: the leopard goes home and turns its back, the
    /// leaper is further off than before, the cragwing is up.
    #[test]
    fn each_has_its_own_answer() {
        let answer = |kind: Kind, pace: f32| {
            let mut pen = Pen::new(1);
            pen.minds.retain(|m| m.kind == kind);
            pen.minds.truncate(1);
            let mind = pen.minds.iter().position(|m| m.kind == kind).expect("one");
            let mut acts = Vec::new();
            for n in 0..450 {
                let now = n as f32 * STEP;
                let at = pen.minds[mind].place(now).ground();
                // Always at it.
                let from = Vec2::new(0.0, -8.0);
                let far = (8.0 - pace * now).max(0.6);
                let d = (from - at).normalize_or(Vec2::X);
                let stranger = Stranger {
                    at: at + d * far,
                    going: -d * if far > 0.7 { pace } else { 0.0 },
                    looks: (-d).to_angle(),
                };
                pen.live(now, 20.6, Some(stranger));
                let act = pen.minds[mind].act();
                if acts.last() != Some(&act) {
                    acts.push(act);
                }
            }
            println!("{kind:?}: {acts:?}");
            acts
        };
        assert!(answer(Kind::BurrowLeopard, 0.9).contains(&Act::Pounce));
        assert!(answer(Kind::BurrowLeopard, 2.6).contains(&Act::Block));
        let leaper = answer(Kind::CrocLeaper, 2.6);
        assert!(leaper.contains(&Act::Run) || leaper.contains(&Act::Kick));
        assert!(answer(Kind::Cragwing, 2.6).contains(&Act::Fly));
    }

    /// People go up a wall by its ledges and come down again on their feet;
    /// and where they are too heavy for their fingers none of them does.
    #[test]
    fn people_climb() {
        let climbs = |pull: f64| {
            let (mut up, mut high, mut fell, mut down) = ([0.0f32; 4], 0.0f32, 0, 0);
            for seed in 0..4 {
                let mut pen = Pen::new(seed);
                pen.yard.pull = Pull(pull);
                pen.minds.retain(|m| m.kind.is_person());
                for m in &mut pen.minds {
                    m.home = Vec2::new(2.0, -5.0);
                }
                let mut was = vec![false; pen.minds.len()];
                for n in 1..12_000 {
                    let now = n as f32 * STEP;
                    pen.live(now, 17.0, None);
                    for (k, m) in pen.minds.iter().enumerate() {
                        let place = m.place(now);
                        let on = place.on_wall();
                        if on {
                            up[m.kind as usize - Kind::LizardMan as usize] += STEP;
                            high = high.max(place.at.y);
                            let still = now - m.errand.began > 1.0;
                            assert!(!still || m.cling.holds() >= 3, "{:?} hangs", m.kind);
                        } else if was[k] {
                            fell += usize::from(matches!(m.errand.way, Way::Fall { .. }));
                            down += 1;
                        }
                        was[k] = on;
                    }
                }
            }
            println!(
                "{pull}: {up:.0?} s on the wall, up to {high:.1} m, down {down} times, {fell} of them fell"
            );
            (up, high, fell, down)
        };
        let (up, high, fell, down) = climbs(crate::gravity::EARTH);
        assert!(up.iter().all(|s| *s > 5.0) && high > 2.5, "{up:?} {high}");
        assert!(down > 4 && fell * 5 <= down);
        assert_eq!(climbs(60.0).0, [0.0; 4]);
    }
}
