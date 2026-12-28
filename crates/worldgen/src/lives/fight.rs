//! Blows, given and warded off, as one would do it oneself: nothing is rolled
//! for. After the fighting of Mortal Online 2 at the owner's word, whose rules
//! are few: a blow comes from the left, the right, from above or straight on;
//! it is drawn back, and is the harder the longer; it does what the weapon
//! does where it touches, and when in its swing; and a guard on the same side
//! stops it, if it is raised in time, and opens the way for a quick answer.
//!
//! How hard and how quick is not set but reckoned: from the strength of an
//! arm, from the weight of a weapon and where it lies, and from the pull of
//! the world, which helps a blow from above and tires an arm that is held up.

use super::arms::{Arm, End, Make};
use super::table::Creature;
use crate::beast::body::Part;
use crate::beast::{Beast, Rod};
use crate::gravity::{EARTH, Pull};
use glam::Vec3;

/// Seconds that a raised guard turns a blow aside whole; after that it only
/// takes some of it. Seconds in which one may answer. (Both as published.)
pub const PARRIES: f64 = 2.0;
pub const ANSWERS: f64 = 2.0;
/// How much more a blow has that is held drawn two seconds longer.
const HELD: (f64, f64) = (2.0, 1.2);
/// What of a blow comes through a guard that is held.
const THROUGH: f64 = 0.45;
/// Joules a kilogram of body puts into its hardest blow. A choice: 130 J for a
/// grown human.
const GIVES: f64 = 1.9;

/// Where a blow comes from, as the one who deals it sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Way {
    Left,
    Right,
    Over,
    Thrust,
}

impl Way {
    pub const ALL: [Self; 4] = [Self::Left, Self::Right, Self::Over, Self::Thrust];

    /// The side on which the other has to stand guard against it.
    pub fn met(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            other => other,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Ready,
    /// Drawn back, for so many seconds.
    Draws {
        way: Way,
        held: f64,
    },
    /// On its way: how far, from 0 to 1, and with how much of its force.
    Swings {
        way: Way,
        at: f64,
        force: f64,
        done: bool,
    },
    /// Out of balance after a blow, for so many seconds more, of so many.
    Recovers {
        way: Way,
        left: f64,
        of: f64,
    },
    Guards {
        way: Way,
        held: f64,
    },
}

/// A blow where it lands.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub way: Way,
    /// Joules.
    pub force: f64,
    pub with: End,
    /// Whether the working end hit, and not the handle.
    pub clean: bool,
    pub at: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct Fighter {
    pub creature: Creature,
    pub pull: Pull,
    pub arm: Arm,
    pub mass: f64,
    /// What is left of its breath, and of its life, from 0 to 1.
    pub breath: f64,
    pub life: f64,
    pub phase: Phase,
    /// Seconds left in which it may answer a blow it has turned aside.
    pub answers: f64,
    /// How lively it is: less than 1 for cold blood in the cold.
    pub lively: f64,
    /// Where its last blow was stopped, if something stopped it.
    stopped: Option<(Vec3, Vec3)>,
}

/// What comes of a blow that is met by someone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Met {
    /// Turned aside: nothing comes through, and the other may answer.
    Parried,
    /// Held up: some of it comes through.
    Blocked(f64),
    /// So much of its life.
    Wounds(f64),
}

impl Fighter {
    pub fn new(creature: Creature, arm: Arm, pull: Pull) -> Self {
        Self {
            creature,
            pull,
            arm,
            mass: creature.mass(pull),
            breath: 1.0,
            life: 1.0,
            phase: Phase::Ready,
            answers: 0.0,
            lively: 1.0,
            stopped: None,
        }
    }

    pub fn make(&self) -> Make {
        let mut make = self.arm.make();
        if self.arm == Arm::Bare && self.creature.life().hide > 0.2 {
            // Claws.
            (make.name, make.side, make.end) = ("claws", End::Edge, End::Point);
        }
        // The large have large weapons.
        let size = self.size();
        make.long *= size;
        make.behind *= size;
        make.bites *= size;
        make.haft *= size.powi(3);
        make.head *= size.powi(3);
        make
    }

    /// Against a grown human.
    pub fn size(&self) -> f64 {
        (self.mass / 68.0).cbrt().min(1.6)
    }

    /// Metres from shoulder to hand.
    pub fn reach(&self) -> f64 {
        0.62 * self.size()
    }

    /// Joules of its hardest blow, all told.
    fn strength(&self) -> f64 {
        GIVES * self.mass * self.lively * (0.45 + 0.55 * self.breath)
    }

    /// Joules that a weapon has when it lands, if swung with all force; how
    /// fast its end goes then; and seconds from the shoulder to there.
    pub fn deals(&self, way: Way) -> (f64, f64, f64) {
        let (make, arm) = (self.make(), self.reach());
        // An arm is a twentieth of one, and its middle lies at 0.45 of it.
        let own = 0.055 * self.mass * (0.50 * arm).powi(2) * 1.3;
        let gives = self.strength() * if make.hands == 2 { 1.25 } else { 1.0 };
        match way {
            Way::Thrust => {
                // Straight on, the hand and what stands behind it go along.
                let along = 0.020 * self.mass;
                let all = make.mass() + along;
                let force = gives * 0.62;
                let speed = (2.0 * force / all).sqrt();
                // What sticks fast has the push of the arm behind it.
                let lands = force * (make.mass() + 0.6 * along) / all;
                (lands, speed, 2.0 * 0.55 * arm / speed)
            }
            _ => {
                let round = make.swings(arm);
                // From above, its own weight comes down with it.
                let falls = if way == Way::Over { 1.1 * arm } else { 0.0 };
                let force = gives + make.mass() * self.pull.get() * falls;
                let turns = (2.0 * force / (round + own)).sqrt();
                let share = if make.mass() > 0.0 {
                    round / (round + own)
                } else {
                    0.42
                };
                let end = turns * (arm + make.long);
                (force * share * make.stiff, end, 2.0 * 2.1 / turns)
            }
        }
    }

    /// Seconds to draw it back as far as it goes: what is heavy at its end
    /// takes longer.
    pub fn draws(&self) -> f64 {
        let make = self.make();
        let heavy = make.swings(self.reach()) * self.pull.get() / EARTH;
        (0.42 + 0.30 * (heavy / self.size().powi(4)).sqrt()) / self.lively.max(0.2)
    }

    // ---- What one can do.

    pub fn draw(&mut self, way: Way) {
        match self.phase {
            // In the time for an answer it is there at once, with all force.
            _ if self.answers > 0.0 => {
                self.answers = 0.0;
                self.phase = Phase::Swings {
                    way,
                    at: 0.0,
                    force: 1.0,
                    done: false,
                };
            }
            Phase::Ready | Phase::Guards { .. } => self.phase = Phase::Draws { way, held: 0.0 },
            _ => {}
        }
    }

    /// How much of its force a blow has that was drawn for so long.
    pub fn drawn(&self, held: f64) -> f64 {
        let full = self.draws();
        if held < full {
            held / full
        } else if held < full + HELD.0 {
            1.0
        } else {
            HELD.1
        }
    }

    pub fn release(&mut self) {
        if let Phase::Draws { way, held } = self.phase {
            let force = self.drawn(held);
            // One that was hardly drawn is let down again.
            self.phase = if force < 0.25 {
                Phase::Ready
            } else {
                Phase::Swings {
                    way,
                    at: 0.0,
                    force,
                    done: false,
                }
            };
        }
    }

    pub fn guard(&mut self, way: Way) {
        match self.phase {
            Phase::Guards { way: now, .. } if now == way => {}
            Phase::Ready | Phase::Draws { .. } | Phase::Guards { .. } => {
                self.phase = Phase::Guards { way, held: 0.0 };
            }
            _ => {}
        }
    }

    pub fn lower(&mut self) {
        if matches!(self.phase, Phase::Guards { .. }) {
            self.phase = Phase::Ready;
        }
    }

    /// So many seconds on.
    pub fn step(&mut self, dt: f64) {
        self.answers = (self.answers - dt).max(0.0);
        let hard = self.make().mass() * self.pull.get() / (0.02 * self.mass * EARTH);
        match &mut self.phase {
            Phase::Ready => self.breath += dt / 14.0,
            Phase::Guards { held, .. } => {
                *held += dt;
                self.breath -= dt * 0.012 * hard;
            }
            Phase::Draws { held, .. } => {
                *held += dt;
                let long = *held;
                // Held up too long it only tires.
                let late = long > self.draws() + HELD.0 + 1.0;
                self.breath -= dt * hard * if late { 0.12 } else { 0.015 };
            }
            Phase::Swings {
                way,
                at,
                force,
                done,
            } => {
                let (way, force, hit) = (*way, *force, *done);
                let new = *at + dt / self.deals(way).2;
                if new >= 1.0 {
                    // One that hit may go on at once, one that missed is
                    // carried round by its own weight.
                    let of = if hit {
                        0.12
                    } else {
                        0.35 + 0.35 * self.draws()
                    };
                    self.breath -= 0.035 + 0.035 * force * hard.min(3.0);
                    self.stopped = None;
                    self.phase = Phase::Recovers { way, left: of, of };
                } else if let Phase::Swings { at, .. } = &mut self.phase {
                    *at = new;
                }
            }
            Phase::Recovers { left, .. } => {
                *left -= dt;
                if *left <= 0.0 {
                    self.phase = Phase::Ready;
                }
            }
        }
        self.breath = self.breath.clamp(0.0, 1.0);
    }

    // ---- Where its weapon is.

    /// The hand that leads, and which way the weapon points, as the one who
    /// holds it stands: x on, y up, z to its right; from between the
    /// shoulders. This is what is seen, and what hits.
    pub fn holds(&self) -> (Vec3, Vec3) {
        let arm = self.reach() as f32;
        let ready = if self.arm == Arm::Spear || self.arm == Arm::Javelin {
            (Vec3::new(0.50, -0.06, 0.26), Vec3::new(0.97, 0.12, -0.16))
        } else {
            (Vec3::new(0.60, 0.00, 0.30), Vec3::new(0.40, 0.88, -0.24))
        };
        let back = |way: Way| match way {
            Way::Left => (Vec3::new(0.40, 0.12, -0.26), Vec3::new(-0.20, 0.62, -0.76)),
            Way::Right => (Vec3::new(0.50, 0.08, 0.42), Vec3::new(-0.05, 0.80, 0.52)),
            Way::Over => (Vec3::new(0.40, 0.46, 0.22), Vec3::new(-0.50, 0.86, 0.05)),
            Way::Thrust => (Vec3::new(0.26, 0.00, 0.30), Vec3::new(0.985, 0.03, -0.15)),
        };
        let through = |way: Way| match way {
            Way::Left => (Vec3::new(0.80, 0.00, 0.10), Vec3::new(1.0, 0.02, 0.10)),
            Way::Right => (Vec3::new(0.80, 0.00, 0.06), Vec3::new(1.0, 0.02, -0.10)),
            Way::Over => (Vec3::new(0.84, 0.02, 0.10), Vec3::new(1.0, 0.10, -0.02)),
            Way::Thrust => (Vec3::new(0.98, 0.02, 0.08), Vec3::new(1.0, 0.03, -0.02)),
        };
        let after = |way: Way| match way {
            Way::Left => (Vec3::new(0.46, -0.18, 0.58), Vec3::new(0.35, -0.30, 0.89)),
            Way::Right => (Vec3::new(0.46, -0.18, -0.32), Vec3::new(0.35, -0.30, -0.89)),
            Way::Over => (Vec3::new(0.56, -0.56, 0.10), Vec3::new(0.62, -0.78, 0.0)),
            Way::Thrust => (Vec3::new(1.00, 0.01, 0.08), Vec3::new(1.0, 0.0, -0.02)),
        };
        let guards = |way: Way| match way {
            Way::Left => (Vec3::new(0.52, -0.02, -0.30), Vec3::new(0.18, 0.98, 0.05)),
            Way::Right => (Vec3::new(0.52, -0.02, 0.44), Vec3::new(0.18, 0.98, -0.05)),
            Way::Over => (Vec3::new(0.50, 0.40, 0.34), Vec3::new(0.12, 0.20, -0.97)),
            Way::Thrust => (Vec3::new(0.54, -0.20, 0.20), Vec3::new(0.22, 0.40, -0.89)),
        };
        type Held = (Vec3, Vec3);
        let blend =
            |a: Held, b: Held, t: f32| (a.0.lerp(b.0, t), a.1.lerp(b.1, t).normalize_or(Vec3::X));
        let ease = |t: f64| {
            let t = t.clamp(0.0, 1.0) as f32;
            t * t * (3.0 - 2.0 * t)
        };
        let (hand, points) = match self.phase {
            Phase::Ready => ready,
            Phase::Guards { way, held } => blend(ready, guards(way), ease(held / 0.14)),
            Phase::Draws { way, held } => {
                let full = self.draws();
                let (hand, points) = blend(ready, back(way), ease(held / full));
                // Held back longer it goes a little further, and trembles.
                let more = ((held - full) / 2.0).clamp(0.0, 1.0) as f32;
                let shakes = 0.006 * more * (held as f32 * 47.0).sin();
                (hand * (1.0 + 0.05 * more) + Vec3::Y * shakes, points)
            }
            Phase::Swings { way, at, force, .. } => {
                let from = blend(ready, back(way), ease(force));
                let t = Self::gone(at);
                if t < LANDS {
                    blend(from, through(way), (t / LANDS) as f32)
                } else {
                    blend(
                        through(way),
                        after(way),
                        ((t - LANDS) / (1.0 - LANDS)) as f32,
                    )
                }
            }
            Phase::Recovers { way, left, of } => {
                let from = self.stopped.unwrap_or_else(|| after(way));
                blend(from, ready, ease(1.0 - left / of))
            }
        };
        (hand * arm * HELD_IN, points)
    }

    /// Its blow meets something that does not give way, a trunk or a rock:
    /// it goes no further. Tells how hard it struck, in joules.
    pub fn stops(&mut self) -> Option<f64> {
        let Phase::Swings {
            way,
            at,
            force,
            done: false,
        } = self.phase
        else {
            return None;
        };
        let (hand, points) = self.holds();
        self.stopped = Some((hand / (self.reach() as f32 * HELD_IN), points));
        let of = 0.25 + 0.25 * self.draws();
        self.phase = Phase::Recovers { way, left: of, of };
        self.breath = (self.breath - 0.05 * force).max(0.0);
        Some(self.deals(way).0 * force * Self::ripe(at))
    }

    /// Whether what it throws has left its hand, and no other is taken up
    /// yet. An arrow leaves at once, a javelin and a stone where the arm is
    /// out. A javelin is thrown from above; else it is thrust.
    pub fn loosed(&self) -> bool {
        let thrown = |way: Way| match self.arm {
            Arm::Javelin => way == Way::Over,
            arm => arm.make().throws.is_some(),
        };
        match self.phase {
            Phase::Swings { way, at, .. } => {
                thrown(way) && (self.arm == Arm::Bow || Self::gone(at) >= LANDS)
            }
            Phase::Recovers { way, .. } => thrown(way) && self.stopped.is_none(),
            _ => false,
        }
    }

    /// How far round a blow has come at a moment of its swing: slow out of
    /// the shoulder, fastest where it is to land, then carried on.
    fn gone(at: f64) -> f64 {
        at * at * (1.0 + 0.4 * (1.0 - at))
    }

    /// How much of its force a blow has at a moment of its swing: most where
    /// the arm is out before it.
    fn ripe(at: f64) -> f64 {
        let t = Self::gone(at);
        (1.0 - ((t - LANDS) / 0.55).powi(2)).clamp(0.15, 1.0)
    }

    /// Whether its weapon touches a body now, and with what. The rods are
    /// those of the other, told as this one stands (from between its
    /// shoulders). A blow lands once.
    pub fn touches(&mut self, rods: &[Rod]) -> Option<(Blow, Part)> {
        let Phase::Swings {
            way,
            at,
            force,
            done: false,
        } = self.phase
        else {
            return None;
        };
        let make = self.make();
        let (hand, points) = self.holds();
        let mut best: Option<(f32, f32, Part, Vec3)> = None;
        // From the hand to the end; the end first.
        for k in (0..=24).rev() {
            let far = k as f32 / 24.0;
            let p = hand + points * make.long as f32 * far;
            for r in rods {
                let (on, own) = r.nearest(p);
                let into = own - on.distance(p);
                if into > 0.0 && best.is_none_or(|b| far > b.0) {
                    best = Some((far, into, r.part, p));
                }
            }
        }
        let (far, _, part, p) = best?;
        let clean = f64::from(1.0 - far) * make.long <= make.bites;
        let arm = self.reach();
        // Nearer the hand it goes slower.
        let slower = ((arm + make.long * f64::from(far)) / (arm + make.long)).powi(2);
        let whole = self.deals(way).0
            * force
            * Self::ripe(at)
            * if way == Way::Thrust { 1.0 } else { slower };
        if let Phase::Swings { done, .. } = &mut self.phase {
            *done = true;
        }
        let with = match (clean, way) {
            (false, _) => End::Blunt,
            (true, Way::Thrust) => make.end,
            (true, _) => make.side,
        };
        let force = whole * if clean { 1.0 } else { 0.35 };
        Some((
            Blow {
                way,
                force,
                with,
                clean,
                at: p,
            },
            part,
        ))
    }

    /// Takes a blow, on its guard or on its body.
    pub fn takes(&mut self, blow: &Blow, part: Part) -> Met {
        if let Phase::Guards { way, held } = self.phase
            && way == blow.way.met()
        {
            // A great blunt weight is not turned aside by a light thing.
            let heavy = blow.with == End::Blunt && blow.force > 1.5 * self.strength();
            if held <= PARRIES && !heavy {
                self.answers = ANSWERS;
                self.breath = (self.breath - 0.02).max(0.0);
                return Met::Parried;
            }
            let left = wound(blow, self.creature, part, self.mass) * THROUGH;
            self.life = (self.life - left).max(0.0);
            self.breath = (self.breath - 0.08).max(0.0);
            return Met::Blocked(left);
        }
        let takes = wound(blow, self.creature, part, self.mass);
        self.life = (self.life - takes).max(0.0);
        // Struck, it loses what it was about to do.
        if takes > 0.12 && matches!(self.phase, Phase::Draws { .. }) {
            self.phase = Phase::Ready;
        }
        Met::Wounds(takes)
    }
}

/// How far along its swing a blow is to land.
const LANDS: f64 = 0.62;
/// Hands are held a little nearer than the stances are written.
const HELD_IN: f32 = 0.80 / 0.62;

/// How much of its life a blow takes from a creature. An edge and a point go
/// far where nothing stops them and are turned by a hide; a blunt weight does
/// less, and does it through armour as well.
pub fn wound(blow: &Blow, to: Creature, part: Part, mass: f64) -> f64 {
    let hide = to.life().hide;
    let bites = match blow.with {
        End::Blunt => 1.0 - 0.45 * hide,
        End::Edge => 0.25 + 1.55 * (1.0 - hide).powi(2),
        End::Point => 0.30 + 2.30 * (1.0 - hide).powf(1.5),
    };
    let where_ = match part {
        Part::Trunk => 1.0,
        Part::Limb(_) => 0.5,
    };
    blow.force * bites * where_ / holds_out(mass)
}

/// Joules of blunt blows on its trunk that kill one of so many kilograms.
pub fn holds_out(mass: f64) -> f64 {
    17.0 * mass.powf(0.75)
}

// ---- What is thrown.

/// Something in the air: metres and metres a second.
#[derive(Clone, Copy, Debug)]
pub struct Thrown {
    pub at: Vec3,
    pub flies: Vec3,
    pub mass: f64,
    pub end: End,
}

impl Fighter {
    /// Lets fly with so much of its force, that way.
    pub fn throws(&self, from: Vec3, way: Vec3, force: f64) -> Option<Thrown> {
        let make = self.arm.make();
        let (mass, joules) = make.throws?;
        let size = self.size().powi(3);
        // A bow gives back what was put into it; an arm gives by its strength.
        let gives = joules * size * force * (self.lively * (0.45 + 0.55 * self.breath)).max(0.2);
        let mass = mass * size;
        Some(Thrown {
            at: from,
            flies: way.normalize_or(Vec3::X) * (2.0 * gives / mass).sqrt() as f32,
            mass,
            end: if self.arm == Arm::Sling {
                End::Blunt
            } else {
                End::Point
            },
        })
    }
}

impl Thrown {
    pub fn force(&self) -> f64 {
        0.5 * self.mass * f64::from(self.flies.length_squared())
    }

    /// So many seconds on: it falls, the air slows it, and the wind takes it.
    pub fn step(&mut self, dt: f32, pull: Pull, wind: Vec3) {
        // Slim for its weight, a spear loses little; a stone more.
        let slim = match self.end {
            End::Blunt => 0.0125,
            _ => 0.0035,
        } * (0.05 / self.mass as f32).cbrt();
        let by = self.flies - wind;
        self.flies -= by * by.length() * slim * dt;
        self.flies -= Vec3::Y * pull.get() as f32 * dt;
        self.at += self.flies * dt;
    }

    /// How far it goes over level ground, and how fast it is then.
    pub fn lands(mut self, pull: Pull) -> (f32, f32) {
        for _ in 0..4000 {
            if self.at.y <= 0.0 && self.flies.y < 0.0 {
                break;
            }
            self.step(0.005, pull, Vec3::ZERO);
        }
        (self.at.x, self.flies.length())
    }

    pub fn blow(&self) -> Blow {
        Blow {
            way: Way::Thrust,
            force: self.force(),
            with: self.end,
            clean: true,
            at: self.at,
        }
    }
}

// ---- What it comes to in a hunt.

/// The rods of a body that stands so far before someone, turned to them.
pub fn before(beast: &Beast, far: f32, shoulders: f32) -> Vec<Rod> {
    let front = beast
        .solid
        .iter()
        .flat_map(|r| [0, 1].map(|k| r.ends[k].x + r.half[k]))
        .fold(f32::MIN, f32::max);
    beast
        .solid
        .iter()
        .map(|r| Rod {
            ends: r
                .ends
                .map(|p| Vec3::new(far + front - p.x, p.y - shoulders, -p.z)),
            ..*r
        })
        .collect()
}

/// How much of its life one good blow with that takes from prey: what a
/// hunter goes by when it chooses what to carry.
pub fn best_way(hunter: &Fighter, prey: Creature, pull: Pull) -> (Way, f64) {
    let mass = prey.mass(pull);
    let make = hunter.make();
    Way::ALL
        .into_iter()
        .map(|way| {
            let with = if way == Way::Thrust {
                make.end
            } else {
                make.side
            };
            let (force, _, takes) = hunter.deals(way);
            let blow = Blow {
                way,
                force,
                with,
                clean: true,
                at: Vec3::ZERO,
            };
            // By what it does in a time.
            (
                way,
                wound(&blow, prey, Part::Trunk, mass) / (hunter.draws() + takes + 0.12),
            )
        })
        .fold((Way::Over, 0.0), |a, b| if b.1 > a.1 { b } else { a })
}

/// What someone takes along against that prey: what kills it soonest, and
/// something to throw for what does not let one come near.
pub fn takes_along(who: Creature, prey: Creature, pull: Pull) -> (Arm, Arm) {
    let near = [Arm::Knife, Arm::Club, Arm::Axe, Arm::Spear, Arm::Bare]
        .into_iter()
        .map(|arm| {
            let f = Fighter::new(who, arm, pull);
            // What strikes back is better kept at a distance.
            let far = if prey
                .life()
                .defence
                .contains(&super::table::Defence::Charges)
            {
                f.make().long.sqrt() + 0.5
            } else {
                1.0
            };
            (arm, best_way(&f, prey, pull).1 * far)
        })
        .fold((Arm::Bare, 0.0), |a, b| if b.1 > a.1 { b } else { a })
        .0;
    let small = prey.mass(pull) < 6.0;
    let far = match who {
        // Claws are poor at a bowstring.
        Creature::Human if small => Arm::Bow,
        Creature::Human => Arm::Javelin,
        _ if small => Arm::Sling,
        _ => Arm::Javelin,
    };
    (near, far)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beast::acts::Kind;

    const MAN: Creature = Creature::Human;
    const LIZARD: Creature = Creature::Beast(Kind::LizardMan);

    fn drawn(who: Creature, arm: Arm, way: Way, held: f64) -> Fighter {
        let mut f = Fighter::new(who, arm, Pull::EARTH);
        f.draw(way);
        let mut t = 0.0;
        while t < held {
            f.step(0.01);
            t += 0.01;
        }
        f.release();
        f
    }

    /// Swings at a body until it lands or is over.
    fn lands(mut f: Fighter, rods: &[Rod]) -> Option<(Blow, Part)> {
        while matches!(f.phase, Phase::Swings { .. }) {
            if let Some(hit) = f.touches(rods) {
                return Some(hit);
            }
            f.step(0.002);
        }
        None
    }

    fn post(far: f32) -> Vec<Rod> {
        vec![Rod {
            part: Part::Trunk,
            ends: [Vec3::new(far, -1.4, 0.0), Vec3::new(far, 0.4, 0.0)],
            half: [0.16; 2],
        }]
    }

    /// Each weapon by its weight: how hard, how fast, how long it takes.
    #[test]
    fn weapons_differ_by_what_they_are() {
        for who in [MAN, LIZARD] {
            for arm in Arm::ALL {
                let f = Fighter::new(who, arm, Pull::EARTH);
                let (hard, fast, takes) = f.deals(Way::Over);
                let (stab, ..) = f.deals(Way::Thrust);
                println!(
                    "{:10} {:12} {:.2} kg: from above {hard:4.0} J at {fast:4.1} m/s in {takes:.2} s, thrust {stab:4.0} J, drawn in {:.2} s",
                    who.life().name,
                    f.make().name,
                    f.make().mass(),
                    f.draws()
                );
            }
        }
        let of = |arm| Fighter::new(MAN, arm, Pull::EARTH);
        assert!(of(Arm::Club).deals(Way::Over).0 > 1.5 * of(Arm::Knife).deals(Way::Over).0);
        assert!(of(Arm::Knife).draws() < 0.75 * of(Arm::Axe).draws());
        assert!(of(Arm::Spear).make().long > 2.0 * of(Arm::Club).make().long);
        // A real arm swings a club's end at some ten to twenty metres a second.
        assert!((8.0..24.0).contains(&of(Arm::Club).deals(Way::Over).1));
    }

    /// Drawn longer it lands harder; and best with its working end.
    #[test]
    fn a_blow_goes_by_how_and_where() {
        let hard =
            |held: f64| lands(drawn(MAN, Arm::Club, Way::Right, held), &post(1.05)).map(|b| b.0);
        let (half, full, held) = (hard(0.5).unwrap(), hard(1.4).unwrap(), hard(3.4).unwrap());
        println!(
            "club: {:.0} J half drawn, {:.0} full, {:.0} held",
            half.force, full.force, held.force
        );
        assert!(half.force < 0.8 * full.force && held.force > 1.1 * full.force);
        assert!(full.clean);
        // Too near, only the handle hits; too far, nothing.
        let near = lands(drawn(MAN, Arm::Axe, Way::Over, 1.5), &post(0.55))
            .unwrap()
            .0;
        assert!(!near.clean && near.with == End::Blunt);
        assert!(hard(1.4).is_some());
        assert!(lands(drawn(MAN, Arm::Club, Way::Right, 1.4), &post(2.2)).is_none());
        for way in Way::ALL {
            let b = lands(drawn(MAN, Arm::Spear, way, 1.6), &post(1.5));
            println!("spear {way:?}: {b:?}");
        }
        let stab = lands(drawn(MAN, Arm::Spear, Way::Thrust, 1.6), &post(2.1))
            .unwrap()
            .0;
        assert!(stab.with == End::Point);
    }

    /// The guard: right side, in time, and the answer that follows.
    #[test]
    fn a_guard_in_time_opens_the_way() {
        let (blow, part) = lands(drawn(LIZARD, Arm::Club, Way::Left, 2.0), &post(1.4)).unwrap();
        let meets = |way: Way, held: f64| {
            let mut f = Fighter::new(MAN, Arm::Axe, Pull::EARTH);
            f.guard(way);
            let mut t = 0.0;
            while t < held {
                f.step(0.05);
                t += 0.05;
            }
            let met = f.takes(
                &Blow {
                    force: 90.0,
                    ..blow
                },
                part,
            );
            (f, met)
        };
        // His left is my right.
        let (mut f, met) = meets(Way::Right, 0.5);
        assert_eq!(met, Met::Parried);
        assert!(f.life == 1.0);
        f.draw(Way::Over);
        assert!(matches!(f.phase, Phase::Swings { force: 1.0, .. }));
        let Met::Blocked(some) = meets(Way::Right, 3.0).1 else {
            panic!()
        };
        let Met::Wounds(all) = meets(Way::Left, 0.5).1 else {
            panic!()
        };
        println!("held too long {some:.2} of a life, on the wrong side {all:.2}");
        assert!(some < 0.6 * all && all > 0.1);
        // Held for ever, a drawn weapon tires.
        let mut f = Fighter::new(MAN, Arm::Club, Pull::EARTH);
        f.draw(Way::Over);
        for _ in 0..1000 {
            f.step(0.01);
        }
        assert!(f.breath < 0.5, "{}", f.breath);
    }

    /// Where more pulls, a drawn weapon is heavier and falls harder; a throw
    /// goes less far. Aimed throws of a spear left the hand at 16 m/s.
    #[test]
    fn pull_is_in_every_blow() {
        let (light, heavy) = (Pull(4.9), Pull(14.0));
        let mut a = Fighter::new(MAN, Arm::Axe, light);
        let mut b = Fighter::new(MAN, Arm::Axe, heavy);
        // The same arm on both.
        (a.mass, b.mass) = (68.0, 68.0);
        assert!(b.deals(Way::Over).0 > a.deals(Way::Over).0);
        assert!(b.draws() > a.draws());
        let f = Fighter::new(MAN, Arm::Javelin, Pull::EARTH);
        let t = f
            .throws(Vec3::Y * 1.8, Vec3::new(1.0, 0.7, 0.0), 1.0)
            .unwrap();
        let speed = t.flies.length();
        let (far, fast) = t.lands(Pull::EARTH);
        println!("a javelin leaves at {speed:.1} m/s, goes {far:.0} m and lands at {fast:.1} m/s");
        assert!((15.0..18.0).contains(&speed) && (20.0..33.0).contains(&far));
        assert!(t.lands(heavy).0 < far && t.lands(light).0 > far);
        for arm in [Arm::Bow, Arm::Sling] {
            let t = Fighter::new(MAN, arm, Pull::EARTH)
                .throws(Vec3::Y * 1.6, Vec3::new(1.0, 0.8, 0.0), 1.0)
                .unwrap();
            println!(
                "{arm:?}: {:.0} m/s, {:.0} m",
                t.flies.length(),
                t.lands(Pull::EARTH).0
            );
        }
    }

    /// Everyone picks what suits the prey: weight against armour, a point
    /// against what charges.
    #[test]
    fn they_choose_by_their_prey() {
        for who in [MAN, LIZARD] {
            for prey in [
                Creature::Beast(Kind::Rollback),
                Creature::Horned,
                Creature::Beast(Kind::BogHorse),
                Creature::Beast(Kind::Silverleap),
            ] {
                let (near, far) = takes_along(who, prey, Pull::EARTH);
                let f = Fighter::new(who, near, Pull::EARTH);
                let (way, _) = best_way(&f, prey, Pull::EARTH);
                let with = if way == Way::Thrust {
                    f.make().end
                } else {
                    f.make().side
                };
                let blow = Blow {
                    way,
                    force: f.deals(way).0,
                    with,
                    clean: true,
                    at: Vec3::ZERO,
                };
                let many = 1.0 / wound(&blow, prey, Part::Trunk, prey.mass(Pull::EARTH));
                println!(
                    "{} against {}: {near:?} ({way:?}), {far:?}; {many:.0} blows",
                    who.life().name,
                    prey.life().name
                );
            }
        }
        let shell = takes_along(MAN, Creature::Beast(Kind::Rollback), Pull::EARTH).0;
        assert!(matches!(shell, Arm::Club | Arm::Axe));
        assert_eq!(
            takes_along(MAN, Creature::Horned, Pull::EARTH).0,
            Arm::Spear
        );
    }

    /// What is thrown leaves the hand once in a throw; and a blow that meets
    /// a trunk ends there, without a jump of the hand.
    #[test]
    fn what_is_thrown_leaves_and_what_is_stopped_stays() {
        for arm in Arm::ALL {
            let mut f = Fighter::new(Creature::Human, arm, Pull::EARTH);
            f.draw(Way::Over);
            f.step(f.draws() + 0.01);
            assert!(!f.loosed());
            f.release();
            let (mut before, mut left) = (f.loosed(), usize::from(f.loosed()));
            for _ in 0..600 {
                f.step(1.0 / 120.0);
                left += usize::from(f.loosed() && !before);
                before = f.loosed();
            }
            assert_eq!(
                left,
                usize::from(f.throws(Vec3::ZERO, Vec3::X, 1.0).is_some())
            );
            assert_eq!(f.phase, Phase::Ready);
        }
        let mut f = Fighter::new(Creature::Human, Arm::Axe, Pull::EARTH);
        f.draw(Way::Right);
        f.step(f.draws() + 0.01);
        f.release();
        f.step(f.deals(Way::Right).2 * 0.75);
        let before = f.holds();
        let force = f.stops().expect("it was on its way");
        assert!(force > 20.0, "{force} J");
        assert!(f.holds().0.distance(before.0) < 0.01);
        assert!(f.stops().is_none());
    }
}
