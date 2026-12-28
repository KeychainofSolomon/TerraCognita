//! What the designed beasts do with their bodies. Each kind has acts of its
//! own, after the animals it is made of; each act is a pose for every moment,
//! by formula, and says how far it has carried the beast by then. Feet that
//! bear stay where they stand, on a curve and on the spot too.
//!
//! When it does what is told in `ways.rs`.

mod burrow_leopard;
mod cragwing;
mod croc_leaper;
mod plain;

use super::brawn::{Gait, Going, Leap};
use super::frame::{BONES, Frame, Pose, Reach, TAILS};
use super::human::Human;
use super::motion::Bone;
use super::upright::{Race, Upright};
use super::{Beast, smooth};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    BurrowLeopard,
    CrocLeaper,
    Cragwing,
    CliffSquatter,
    Rollback,
    Condor,
    BogHorse,
    Silverleap,
    LizardMan,
    LizardWoman,
    Man,
    Woman,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Stand,
    Walk,
    Run,
    Sleep,
    /// The leopard: low and slow; the leap; earth thrown out behind; and its
    /// burrow shut with its rump, which kicks.
    Stalk,
    Pounce,
    Dig,
    Block,
    /// The leaper: head down for food, and thrown back to swallow it; both
    /// feet, from the tail; a bite; a scratch; flat in the sun, jaws open.
    Feed,
    Kick,
    Snap,
    Scratch,
    Bask,
    /// The cragwing: head first down a wall; its whole body a hammer; wings
    /// spread at whoever comes near; and flight.
    Climb,
    Hammer,
    Show,
    Rise,
    Fly,
    Glide,
    Land,
    /// Any of them: nodding off where it stands; people, on the ground with
    /// their knees up; and the rollback, shut, and off as a ball.
    Doze,
    Sit,
    Curl,
    Bowl,
}

impl Act {
    /// Whether its wings carry it meanwhile.
    pub fn flown(self) -> bool {
        matches!(self, Act::Fly | Act::Glide | Act::Land)
    }
}

/// How it goes while it does it: how much of its pace is ahead, and how far
/// it turns towards positive z for every metre of that pace.
#[derive(Clone, Copy, Debug)]
pub struct Drive {
    pub ahead: f32,
    pub turn: f32,
}

impl Drive {
    pub const AHEAD: Drive = Drive {
        ahead: 1.0,
        turn: 0.0,
    };
}

impl Kind {
    pub const ALL: [Kind; 12] = [
        Kind::BurrowLeopard,
        Kind::CrocLeaper,
        Kind::Cragwing,
        Kind::CliffSquatter,
        Kind::Rollback,
        Kind::Condor,
        Kind::BogHorse,
        Kind::Silverleap,
        Kind::LizardMan,
        Kind::LizardWoman,
        Kind::Man,
        Kind::Woman,
    ];

    /// Whether it is one of the people.
    pub fn is_person(self) -> bool {
        matches!(
            self,
            Kind::LizardMan | Kind::LizardWoman | Kind::Man | Kind::Woman
        )
    }

    pub fn made(self, crunched: bool) -> Beast {
        match self {
            Kind::BurrowLeopard => Beast::burrow_leopard(crunched),
            Kind::CrocLeaper => Beast::croc_leaper(crunched),
            Kind::Cragwing => Beast::cragwing(crunched),
            Kind::CliffSquatter => Beast::cliff_squatter(crunched),
            Kind::Rollback => Beast::rollback(crunched, false),
            Kind::Condor => Beast::condor(crunched),
            Kind::BogHorse => Beast::bog_horse(crunched),
            Kind::Silverleap => Beast::silverleap(crunched),
            Kind::LizardMan | Kind::LizardWoman => {
                let her = self == Kind::LizardWoman;
                let race = if her { Race::Slate } else { Race::Umber };
                Beast::boned_upright(&Upright::new(race, her), crunched)
            }
            Kind::Man | Kind::Woman => Beast::boned_human(&Human::new(self == Kind::Woman)),
        }
    }

    pub fn acts(self) -> &'static [Act] {
        match self {
            Kind::BurrowLeopard => &[
                Act::Stand,
                Act::Walk,
                Act::Stalk,
                Act::Run,
                Act::Pounce,
                Act::Dig,
                Act::Block,
                Act::Sleep,
                Act::Doze,
            ],
            Kind::CrocLeaper => &[
                Act::Stand,
                Act::Walk,
                Act::Feed,
                Act::Run,
                Act::Kick,
                Act::Snap,
                Act::Scratch,
                Act::Bask,
                Act::Sleep,
                Act::Doze,
            ],
            Kind::Cragwing => &[
                Act::Stand,
                Act::Walk,
                Act::Climb,
                Act::Hammer,
                Act::Show,
                Act::Rise,
                Act::Fly,
                Act::Glide,
                Act::Land,
                Act::Sleep,
                Act::Doze,
            ],
            Kind::CliffSquatter => &[
                Act::Stand,
                Act::Walk,
                Act::Climb,
                Act::Run,
                Act::Snap,
                Act::Show,
                Act::Doze,
                Act::Sleep,
            ],
            Kind::Rollback => &[
                Act::Stand,
                Act::Walk,
                Act::Feed,
                Act::Run,
                Act::Curl,
                Act::Bowl,
                Act::Doze,
                Act::Sleep,
            ],
            Kind::BogHorse => &[
                Act::Stand,
                Act::Walk,
                Act::Feed,
                Act::Run,
                Act::Show,
                Act::Kick,
                Act::Doze,
                Act::Sleep,
            ],
            Kind::Condor | Kind::Silverleap => &[
                Act::Stand,
                Act::Walk,
                Act::Feed,
                Act::Run,
                Act::Show,
                Act::Doze,
                Act::Sleep,
            ],
            Kind::LizardMan | Kind::LizardWoman | Kind::Man | Kind::Woman => &[
                Act::Stand,
                Act::Walk,
                Act::Run,
                Act::Climb,
                Act::Show,
                Act::Sit,
                Act::Doze,
                Act::Sleep,
            ],
        }
    }

    /// How long an act takes in seconds, and from when on it goes round and
    /// round.
    pub fn time(self, going: &Going, act: Act) -> (f32, f32) {
        // Whoever nods off nods off in the same way.
        if act == Act::Doze {
            return plain::time(self, going, act);
        }
        match self {
            Kind::BurrowLeopard => burrow_leopard::time(going, act),
            Kind::CrocLeaper => croc_leaper::time(going, act),
            Kind::Cragwing => cragwing::time(going, act),
            _ => plain::time(self, going, act),
        }
    }

    /// How far it has gone, in metres, so many seconds into it.
    pub fn gone(self, going: &Going, act: Act, t: f32) -> f32 {
        let of = match self {
            Kind::BurrowLeopard => burrow_leopard::gone,
            Kind::CrocLeaper => croc_leaper::gone,
            Kind::Cragwing => cragwing::gone,
            _ => plain::gone,
        };
        if self.gathers(act) {
            return of(going, act, t);
        }
        let (long, from) = self.time(going, act);
        let round = long - from;
        if t < long {
            return of(going, act, t);
        }
        let times = ((t - from) / round).floor();
        of(going, act, t - times * round) + times * (of(going, act, long) - of(going, act, from))
    }

    /// Whether it does not go round and round, but comes into its pace from a
    /// stand: then its time is the time since that.
    pub(super) fn gathers(self, act: Act) -> bool {
        self == Kind::CrocLeaper && act == Act::Run
    }

    /// How many seconds it takes for so far, if it has been at it so long.
    pub fn lasts(self, going: &Going, act: Act, clock: f32, far: f32) -> f32 {
        let (long, _) = self.time(going, act);
        let whole = far / self.gone(going, act, long).max(1e-4) * long;
        if !self.gathers(act) {
            return whole;
        }
        let from = self.gone(going, act, clock);
        let (mut a, mut b) = (0.0, whole + 6.0 * long);
        for _ in 0..24 {
            let mid = 0.5 * (a + b);
            if self.gone(going, act, clock + mid) - from < far {
                a = mid;
            } else {
                b = mid;
            }
        }
        b
    }

    /// The pose at a moment of an act, at any time after its beginning.
    pub fn pose(self, frame: &Frame, going: &Going, act: Act, t: f32, drive: Drive) -> Pose {
        let (long, from) = self.time(going, act);
        let t = if t < long || self.gathers(act) {
            t.max(0.0)
        } else {
            from + (t - from) % (long - from)
        };
        match self {
            _ if act == Act::Doze => {
                plain::dozed(&self.pose(frame, going, Act::Stand, 0.0, drive), frame, t)
            }
            Kind::BurrowLeopard => burrow_leopard::pose(frame, going, act, t, drive),
            Kind::CrocLeaper => croc_leaper::pose(frame, going, act, t, drive),
            Kind::Cragwing => cragwing::pose(frame, going, act, t, drive),
            _ => plain::pose(self, frame, going, act, t, drive),
        }
    }

    /// And its bones, and how far its eyes are shut.
    pub fn moved(
        self,
        frame: &Frame,
        going: &Going,
        act: Act,
        t: f32,
        drive: Drive,
    ) -> ([Bone; BONES], f32) {
        let pose = self.pose(frame, going, act, t, drive);
        (frame.stand(&pose), pose.shut)
    }
}

/// One foot's way round: on the ground it goes from half a pace ahead to half
/// a pace behind, and through the air back again.
struct Tread {
    /// How far ahead, from a half to minus a half.
    ahead: f32,
    /// Off the ground, from 0 to 1.
    high: f32,
    heel: f32,
    toes: f32,
}

/// `at` is where in its round it is, and `bears` the share of that on the
/// ground.
fn tread(at: f32, bears: f32) -> Tread {
    let at = at.rem_euclid(1.0);
    if at < bears {
        let t = at / bears;
        return Tread {
            ahead: 0.5 - t,
            high: 0.0,
            heel: 0.55 * smooth(0.62, 1.0, t),
            toes: 0.35 * (1.0 - smooth(0.0, 0.12, t)),
        };
    }
    let t = (at - bears) / (1.0 - bears);
    // It leaves and comes down as fast as the ground goes by.
    let slope = (1.0 - bears) / bears;
    let (t2, t3) = (t * t, t * t * t);
    let ahead = 0.5 * (-2.0 * t3 + 3.0 * t2)
        - 0.5 * (2.0 * t3 - 3.0 * t2 + 1.0)
        - slope * (t3 - 2.0 * t2 + t)
        - slope * (t3 - t2);
    Tread {
        ahead,
        high: (PI * t.powf(0.85)).sin().max(0.0),
        heel: 0.55 * smooth(0.75, 0.0, t) + 0.35 * (PI * t).sin(),
        toes: 0.35 * smooth(0.6, 1.0, t) - 0.45 * (PI * t).sin(),
    }
}

impl Tread {
    /// That foot, for a pace so long and lifted so high.
    fn reach(&self, frame: &Frame, limb: usize, pace: f32, lift: f32, drive: Drive) -> Reach {
        // The ground turns under it as it goes by.
        let even = frame.even(limb);
        let turned = -self.ahead * pace * drive.turn;
        let (s, c) = turned.sin_cos();
        let spun = Vec3::new(
            even.x * c + even.z * s - even.x,
            0.0,
            even.z * c - even.x * s - even.z,
        );
        Reach {
            ball: spun + Vec3::new(self.ahead * pace * drive.ahead, self.high * lift, 0.0),
            heel: self.heel,
            toes: self.toes,
            yaw: -turned,
            ..Reach::default()
        }
    }
}

impl Gait {
    /// Its four feet, each coming down at its own time.
    fn limbs(&self, frame: &Frame, falls: [f32; 4], at: f32, drive: Drive) -> [Reach; 4] {
        std::array::from_fn(|k| {
            let foot = tread(at - falls[k], self.bears);
            foot.reach(frame, k, self.pace, self.lift + 0.6 * self.rises, drive)
        })
    }
}

impl Gait {
    /// A pose put on two feet that go both at once: it sinks on its springs,
    /// is thrown, and flies as anything flies that was thrown.
    fn hopped(&self, frame: &Frame, at: f32, drive: Drive, mut p: Pose) -> Pose {
        let bears = self.bears;
        let feet = tread(at, bears);
        // Drawn up no higher than the body is thrown, and clear of the ground:
        // drawn up further, its knees would go up through its hips.
        let lift = 0.09 * frame.brawn.legs[0] + 0.55 * self.rises;
        for k in 0..2 {
            p.limbs[k] = feet.reach(frame, k, self.pace, lift, drive);
            p.limbs[k].ball.x += 0.10 * self.pace;
            // It leaves the ground heel up, and lays its long foot down again at
            // once: a heel held high would drive the knee up through the hip.
            let u = ((at - bears) / (1.0 - bears)).max(0.0);
            p.limbs[k].heel = if u > 0.0 {
                0.55 * smooth(0.50, 0.0, u) + 0.06 * feet.high
            } else {
                feet.heel
            };
        }
        // Off its springs as fast as it then flies.
        let up = if at < bears {
            let deep = 4.0 * self.rises * bears / (PI * (1.0 - bears));
            -deep * (at / bears * PI).sin()
        } else {
            let u = (at - bears) / (1.0 - bears);
            self.rises * 4.0 * u * (1.0 - u)
        };
        // Its feet stay out where it was thrown to; the rest lies over them.
        let leg = frame.brawn.legs[0];
        let over = self.lies_over(drive.turn);
        p.lean[0] = 0.55 * over;
        p.lean[4] = -0.25 * over;
        p.at = Vec3::new(
            0.0,
            0.10 * leg,
            0.35 * leg * over + self.beside(drive.turn, at),
        );
        // What its feet do in the air the rest of it does the other way: it
        // is the middle of all of it that flies.
        let mut still = p;
        for limb in &mut still.limbs[..2] {
            *limb = Reach::default();
        }
        let by = frame.middle(&frame.stand(&p)) - frame.middle(&frame.stand(&still));
        p.at += Vec3::new(-by.x, up - by.y, 0.0);
        p
    }
}

impl Leap {
    /// A moment of a leap that was drawn as one from `from` to `to`, and
    /// takes as long as it takes here.
    fn drawn(&self, t: f32, from: f32, to: f32) -> f32 {
        if t < from {
            t
        } else if t < from + self.air {
            from + (t - from) * (to - from) / self.air
        } else {
            t - self.air + to - from
        }
    }
}

/// A sway that runs down the tail, `late` of a turn behind at each joint.
fn swayed(much: f32, at: f32, late: f32) -> [f32; TAILS] {
    std::array::from_fn(|k| much * (0.5 + 0.25 * k as f32) * ((at - late * k as f32) * TAU).sin())
}

fn wave(at: f32) -> f32 {
    (at * TAU).sin()
}

/// Up at `a`, held, and down again at `b`, each within `soft`.
fn between(a: f32, b: f32, soft: f32, t: f32) -> f32 {
    smooth(a, a + soft, t) * smooth(b, b - soft, t)
}

#[cfg(test)]
mod tests {
    use super::super::frame::{CHEST, HEAD, HIPS, LIMB, TAIL};
    use super::*;
    use crate::gravity::Pull;

    fn all() -> impl Iterator<Item = (Kind, Act)> {
        Kind::ALL
            .into_iter()
            .flat_map(|k| k.acts().iter().map(move |a| (k, *a)))
    }

    /// Laid bones change nothing until they move.
    #[test]
    fn at_rest_it_is_as_it_was_built() {
        for kind in Kind::ALL {
            let beast = kind.made(true);
            let frame = beast.frame.as_ref().expect("bones");
            let bones = frame.stand(&frame.at_rest());
            for (c, at) in beast
                .corners
                .iter()
                .zip(frame.bent(&beast.corners, &bones, 0.0))
            {
                assert!(c.at.distance(at) < 4e-3, "{kind:?}: {} to {at}", c.at);
            }
        }
    }

    #[test]
    fn no_bone_is_stretched() {
        for (kind, act) in all() {
            let beast = kind.made(true);
            let frame = beast.frame.as_ref().expect("bones");
            let going = frame.brawn.going(Pull::EARTH.get() as f32);
            let (long, _) = kind.time(&going, act);
            for n in 0..50 {
                let t = long * n as f32 / 50.0;
                let (bones, _) = kind.moved(frame, &going, act, t, Drive::AHEAD);
                assert!(bones.iter().all(|b| b.at.is_finite() && b.turn.is_finite()));
                for chain in [HIPS..HEAD, TAIL..TAIL + TAILS - 1]
                    .into_iter()
                    .chain((0..4).map(|k| LIMB + 4 * k..LIMB + 4 * k + 3))
                {
                    for k in chain {
                        let far = bones[k].at.distance(bones[k + 1].at);
                        let long = frame.from[k].distance(frame.from[k + 1]);
                        assert!((far - long).abs() < 0.012, "{kind:?} {act:?} {n}: bone {k}");
                    }
                }
            }
        }
    }

    /// What goes round closes, and nothing jumps.
    #[test]
    fn nothing_jumps() {
        let mut bad = Vec::new();
        for (kind, act) in all() {
            let beast = kind.made(true);
            let frame = beast.frame.as_ref().expect("bones");
            let going = frame.brawn.going(Pull::EARTH.get() as f32);
            let (long, from) = kind.time(&going, act);
            let at = |t: f32| kind.moved(frame, &going, act, t, Drive::AHEAD).0;
            let apart = |a: &[Bone; BONES], b: &[Bone; BONES]| {
                let far = a.iter().zip(b).map(|(a, b)| a.at.distance(b.at));
                far.fold(0.0, f32::max)
            };
            if act != Act::Rise && act != Act::Land {
                let off = apart(&at(from), &at(long - 1e-3));
                if off > 0.03 {
                    bad.push(format!("{kind:?} {act:?} is {off} from closing"));
                }
            }
            let step = 1.0 / 120.0;
            let mut worst = (0.0f32, 0.0f32);
            for n in 0..(long / step) as usize - 1 {
                let t = n as f32 * step;
                let far = apart(&at(t), &at(t + step)) / step;
                if far > worst.0 {
                    worst = (far, t);
                }
            }
            println!("{kind:?} {act:?}: {worst:.2?}");
            assert!(
                worst.0 < 22.0,
                "{kind:?} {act:?}: {worst:?} metres a second"
            );
        }
    }

    /// A foot on the ground stays where it stands, straight on and in a
    /// curve; and no foot goes into the ground.
    #[test]
    fn feet_bear() {
        let mut bad = Vec::new();
        for (kind, act) in all() {
            // What climbs by its hands has its feet where the holds are.
            let by_hand = act == Act::Climb && kind.is_person();
            if by_hand || !matches!(act, Act::Walk | Act::Stalk | Act::Run | Act::Climb) {
                continue;
            }
            let beast = kind.made(true);
            let frame = beast.frame.as_ref().expect("bones");
            let going = frame.brawn.going(Pull::EARTH.get() as f32);
            let (long, _) = kind.time(&going, act);
            for turn in [0.0, 0.5] {
                let drive = Drive { ahead: 1.0, turn };
                // Hands bear only where it goes on them.
                let legs = match (kind, act) {
                    (Kind::Cragwing, _) | (Kind::CrocLeaper, _) => 2,
                    _ => 4,
                };
                for limb in 0..legs {
                    let ball = LIMB + 4 * limb + 3;
                    let world = |t: f32| {
                        let far = kind.gone(&going, act, t);
                        let p = kind.moved(frame, &going, act, t, drive).0[ball].at;
                        // Where the body is by then, on its curve.
                        let a = far * turn;
                        let (s, c) = a.sin_cos();
                        let on = if turn == 0.0 {
                            Vec3::X * far
                        } else {
                            Vec3::new(s, 0.0, 1.0 - c) / turn
                        };
                        on + Vec3::new(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
                    };
                    let low = frame.from[ball].y.min(0.05);
                    let (mut slid, mut deep) = (0.0f32, 0.0f32);
                    for n in 0..60 {
                        let t = long * n as f32 / 60.0;
                        let (a, b) = (world(t), world(t + long / 60.0));
                        deep = deep.max(low - a.y);
                        if a.y < low + 0.002 && b.y < low + 0.002 {
                            slid = slid.max(a.distance(b));
                        }
                    }
                    if slid > 0.03 || deep > 0.012 {
                        bad.push(format!(
                            "{kind:?} {act:?} {limb} {turn}: slides {slid}, sinks {deep}"
                        ));
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// However it goes, no knee goes up through the hip it hangs on, and no
    /// arm that swallows or walks is drawn out like a stick.
    #[test]
    fn no_knee_goes_through_a_hip() {
        for (kind, act) in all() {
            // What sprawls has its knees up beside it.
            let sprawls = matches!(kind, Kind::CliffSquatter | Kind::Rollback);
            if sprawls || !matches!(act, Act::Walk | Act::Run | Act::Feed) {
                continue;
            }
            let beast = kind.made(true);
            let frame = beast.frame.as_ref().expect("bones");
            for pull in [1.62, Pull::EARTH.get(), 16.0] {
                let going = frame.brawn.going(pull as f32);
                let (long, from) = kind.time(&going, act);
                let (mut over, mut drawn) = (f32::MIN, 0.0f32);
                for n in 0..200 {
                    let t = 5.0 * long * n as f32 / 200.0;
                    let (b, _) = kind.moved(frame, &going, act, t, Drive::AHEAD);
                    for limb in 0..2 {
                        over = over.max(b[LIMB + 4 * limb + 1].at.y - b[LIMB + 4 * limb].at.y);
                    }
                    for limb in 2..4 {
                        let [a, e, h] = [0, 1, 2].map(|k| b[LIMB + 4 * limb + k].at);
                        let whole = a.distance(e) + e.distance(h);
                        // Down near the ground it may reach for it.
                        if t > from && a.y > 0.8 {
                            drawn = drawn.max(a.distance(h) / whole);
                        }
                    }
                }
                println!("{kind:?} {act:?} {pull:.1}: knee {over:+.2}, arm {drawn:.2}");
                // An ape sits on its heels as it goes.
                // And a leg of more than a metre comes up higher.
                let big = matches!(kind, Kind::Silverleap | Kind::BogHorse);
                let most = if big { 0.30 } else { 0.06 };
                assert!(over < most, "{kind:?} {act:?} {pull}: {over}");
                assert!(drawn < 0.97 || kind != Kind::CrocLeaper, "{act:?} {drawn}");
            }
        }
    }

    /// Nothing of it goes far into the ground it stands on.
    #[test]
    fn it_stays_above_the_ground() {
        let mut bad = Vec::new();
        for (kind, act) in all() {
            if matches!(act, Act::Rise | Act::Fly | Act::Glide | Act::Land) {
                continue;
            }
            let beast = kind.made(true);
            let frame = beast.frame.as_ref().expect("bones");
            let going = frame.brawn.going(Pull::EARTH.get() as f32);
            let (long, _) = kind.time(&going, act);
            let mut worst = (0.0f32, 0.0, Vec3::ZERO);
            for n in 0..40 {
                let t = long * n as f32 / 40.0;
                let (bones, shut) = kind.moved(frame, &going, act, t, Drive::AHEAD);
                let at = frame.bent(&beast.corners, &bones, shut);
                for (c, p) in beast.corners.iter().zip(at) {
                    // Claws dig in, and dig they may.
                    if p.y < worst.0 && c.at.y > 0.08 {
                        worst = (p.y, t, c.at);
                    }
                }
                assert!(bones[CHEST].at.y > 0.1);
            }
            // A frill that is lain on folds.
            let least = if kind.is_person() { -0.13 } else { -0.07 };
            if worst.0 < least {
                bad.push(format!("{kind:?} {act:?}: {worst:.2?}"));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
}
