//! The one who walks in the world, as he sees himself: his hands, what they
//! hold, and what he throws.
//!
//! How a blow goes is not decided here but in `tc_worldgen::lives::fight`,
//! by which every creature fights. This part turns the mouse into its four
//! directions, and lets what was thrown fly through this world's air, under
//! its pull, until it meets the ground or a trunk.

use crate::camera::{Camera, EYE_HEIGHT};
use crate::planet::PlanetWorld;
use glam::{DVec3, Vec3};
use tc_coords::WorldPos;
use tc_render::{Figure, FigureCorner, Gpu};
use tc_worldgen::beast::acts::Kind;
use tc_worldgen::beast::{Beast, EYES, Skin};
use tc_worldgen::gravity::Pull;
use tc_worldgen::lives::arms::Arm;
use tc_worldgen::lives::fight::{Fighter, Phase, Thrown, Way};
use tc_worldgen::lives::needs::Needs;
use tc_worldgen::lives::table::{Blood, Creature};
use tc_worldgen::sound::{Step, Tread};

/// Things thrown that are kept in the world; the oldest go first.
const KEPT: usize = 24;
/// Metres from which one picks up what lies there, or passes it.
const FAR: f64 = 400.0;
/// Radians a second of the mouse from which it tells a direction.
const TELLS: f64 = 0.35;
/// Seconds after pressing in which the mouse may still choose.
const CHOOSES: f64 = 0.16;

/// What the mouse and the keys ask of him, in one picture.
#[derive(Clone, Copy, Debug, Default)]
pub struct Asks {
    pub strikes: bool,
    pub guards: bool,
    /// How the view turns, in radians: to the right, and up.
    pub turns: (f64, f64),
    /// Steps to the right, from -1 to 1.
    pub aside: f64,
}

/// Something thrown: where, on its way or come to rest.
struct Missile {
    who: Creature,
    arm: Arm,
    /// Where it was thrown, and the ways there: ahead, up and to the right.
    from: DVec3,
    ways: [DVec3; 3],
    flight: Thrown,
    /// Which way it points; it keeps this once it sticks.
    points: Vec3,
    rests: bool,
}

impl Missile {
    fn world(&self, p: Vec3) -> DVec3 {
        let [x, y, z] = self.ways;
        x * f64::from(p.x) + y * f64::from(p.y) + z * f64::from(p.z)
    }

    fn at(&self) -> DVec3 {
        self.from + self.world(self.flight.at)
    }
}

pub struct Walker {
    pub who: Creature,
    arm: usize,
    /// Whether the hands are up.
    pub out: bool,
    fighter: Fighter,
    /// Which way the mouse went of late, in radians a second.
    drift: (f64, f64),
    pressed: bool,
    /// Metres walked, for the sway of the arms; and how far they are up.
    went: f32,
    up: f32,
    lag: (f32, f32),
    last: DVec3,
    /// The skins painted so far: of hands, then of what is thrown.
    skins: Vec<Option<Skin>>,
    missiles: Vec<Missile>,
    /// The warmth of a body with cold blood, and when it was last looked at.
    warmth: f64,
    looked: f64,
    pub note: String,
}

const PEOPLE: [Creature; 2] = [Creature::Human, Creature::Beast(Kind::LizardMan)];

fn slot(who: Creature, arm: Arm, thrown: bool) -> usize {
    let person = usize::from(who != Creature::Human);
    let arm = Arm::ALL.iter().position(|a| *a == arm).unwrap_or(0);
    (person * 2 + usize::from(thrown)) * Arm::ALL.len() + arm
}

impl Default for Walker {
    fn default() -> Self {
        Self {
            who: Creature::Human,
            arm: 0,
            out: false,
            fighter: Fighter::new(Creature::Human, Arm::Bare, Pull::EARTH),
            drift: (0.0, 0.0),
            pressed: false,
            went: 0.0,
            up: 0.0,
            lag: (0.0, 0.0),
            last: DVec3::ZERO,
            skins: vec![None; 4 * Arm::ALL.len()],
            missiles: Vec::new(),
            warmth: 33.0,
            looked: f64::MIN,
            note: String::new(),
        }
    }
}

impl Walker {
    /// Takes up another weapon: the next, or a given one.
    pub fn takes(&mut self, arm: Option<Arm>) {
        self.arm = arm
            .and_then(|a| Arm::ALL.iter().position(|b| *b == a))
            .unwrap_or((self.arm + 1) % Arm::ALL.len());
        self.anew();
    }

    /// A human, or one of the lizardfolk.
    pub fn turns_into(&mut self, who: Creature) {
        self.who = who;
        self.warmth = 33.0;
        self.anew();
    }

    pub fn other(&self) -> Creature {
        PEOPLE[usize::from(self.who == PEOPLE[0])]
    }

    fn anew(&mut self) {
        let old = self.fighter;
        self.fighter = Fighter::new(self.who, Arm::ALL[self.arm], old.pull);
        (self.fighter.breath, self.fighter.life) = (old.breath, old.life);
        // It comes up from below.
        self.up = 0.0;
    }

    /// The side that is meant: where the mouse goes, else where one steps,
    /// else from above.
    fn meant(&self, asks: &Asks) -> Way {
        let (x, y) = self.drift;
        if x.hypot(y) > TELLS {
            if x.abs() > y.abs() {
                if x < 0.0 { Way::Left } else { Way::Right }
            } else if y > 0.0 {
                Way::Over
            } else {
                Way::Thrust
            }
        } else if asks.aside < -0.5 {
            Way::Left
        } else if asks.aside > 0.5 {
            Way::Right
        } else {
            Way::Over
        }
    }

    /// Hands up at once with one weapon, and so far into a blow, for a
    /// picture: 0 to 1 while it is drawn, 1 to 2 while it swings.
    pub fn poses(&mut self, who: Creature, arm: Arm, way: Way, far: f64) {
        self.turns_into(who);
        self.takes(Some(arm));
        (self.out, self.up) = (true, 1.0);
        if far > 0.0 {
            self.fighter.draw(way);
            self.fighter.step(self.fighter.draws() * far.min(1.0));
        }
        if far > 1.0 {
            self.fighter.release();
            self.fighter.step(self.fighter.deals(way).2 * (far - 1.0));
        }
    }

    /// Where the last thing thrown is, and whether it has come to rest.
    pub fn thrown(&self) -> Option<(DVec3, bool)> {
        self.missiles.last().map(|m| (m.at(), m.rests))
    }

    /// One picture on. Tells what is to be heard of it.
    pub fn step(
        &mut self,
        world: &PlanetWorld,
        camera: &Camera,
        asks: Asks,
        dt: f64,
    ) -> Option<Step> {
        let mut heard = self.fly(world, camera, dt);
        let up = camera.pos.0.normalize();
        let went = camera.pos.0.distance(self.last);
        self.last = camera.pos.0;
        if went < 5.0 {
            self.went += went as f32;
        }
        if dt <= 0.0 {
            return heard;
        }
        let keep = (-dt / 0.06).exp();
        self.drift.0 = self.drift.0 * keep + asks.turns.0 / dt * (1.0 - keep);
        self.drift.1 = self.drift.1 * keep + asks.turns.1 / dt * (1.0 - keep);
        let keep = (-dt / 0.10).exp() as f32;
        // The arms come a little after the eyes.
        self.lag.0 = self.lag.0 * keep + (asks.turns.0 as f32 / dt as f32) * 0.012 * (1.0 - keep);
        self.lag.1 = self.lag.1 * keep + (asks.turns.1 as f32 / dt as f32) * 0.012 * (1.0 - keep);
        let raise = dt as f32 / 0.30;
        self.up = (self.up + if self.out { raise } else { -raise }).clamp(0.0, 1.0);

        self.fighter.pull = Pull(world.pull_at(camera.pos));
        self.warms(world, camera);
        if !self.out {
            self.pressed = false;
            self.fighter.lower();
            self.fighter.step(dt);
            self.tells();
            return heard;
        }
        // ---- What the hands are told.
        // (An arrow is gone as soon as the string is let go.)
        let held = self.fighter.loosed();
        let way = self.meant(&asks);
        if asks.strikes {
            if !self.pressed {
                // (Pressed while a blow still runs, it waits for its turn.)
                self.fighter.draw(way);
                self.pressed = matches!(
                    self.fighter.phase,
                    Phase::Draws { .. } | Phase::Swings { .. }
                );
            } else if let Phase::Draws { way: now, held } = &mut self.fighter.phase
                && *held < CHOOSES
                && self.drift.0.hypot(self.drift.1) > TELLS
            {
                *now = way;
            }
        } else if self.pressed {
            self.pressed = false;
            self.fighter.release();
        } else if asks.guards {
            // A guard once taken stands until the mouse says otherwise.
            let still = self.drift.0.hypot(self.drift.1) <= 3.0 * TELLS && asks.aside == 0.0;
            if !(still && matches!(self.fighter.phase, Phase::Guards { .. })) {
                self.fighter.guard(way);
            }
        } else {
            self.fighter.lower();
        }
        // ---- What they do.
        let force = match self.fighter.phase {
            Phase::Swings { force, .. } => force,
            _ => 1.0,
        };
        // In short steps, so that a quick blow passes nothing by.
        let short = (dt / 0.008).ceil().max(1.0);
        for _ in 0..short as usize {
            self.fighter.step(dt / short);
            if let Some(joules) = self.meets(world, camera) {
                heard = Some(Step {
                    on: Tread::Stone,
                    force: (joules / 90.0).clamp(0.3, 1.6),
                    side: 0.1,
                });
            }
        }
        if self.fighter.loosed() && !held {
            let ahead = camera.forward(up);
            let right = ahead.cross(up).normalize_or(up.any_orthonormal_vector());
            let above = right.cross(ahead);
            // It leaves from beside the eye, and meets the line of sight some
            // twenty metres off.
            let from = Vec3::new(0.45, -0.06, 0.10);
            let aim = Vec3::new(20.0, 0.0, 0.0) - from;
            let level = [ahead - up * ahead.dot(up), up, right];
            let level = [level[0].normalize_or(ahead), level[1], level[2]];
            let world_of =
                |v: Vec3| ahead * f64::from(v.x) + above * f64::from(v.y) + right * f64::from(v.z);
            let told = |v: DVec3| level.map(|w| w.dot(v) as f32).into();
            if let Some(flight) = self.fighter.throws(Vec3::ZERO, told(world_of(aim)), force) {
                self.missiles.push(Missile {
                    who: self.who,
                    arm: self.fighter.arm,
                    from: camera.pos.0 + world_of(from),
                    ways: level,
                    points: flight.flies.normalize_or(Vec3::X),
                    flight,
                    rests: false,
                });
                if self.missiles.len() > KEPT {
                    self.missiles.remove(0);
                }
            }
        }
        self.tells();
        heard
    }

    /// Those with cold blood are as quick as they are warm.
    fn warms(&mut self, world: &PlanetWorld, camera: &Camera) {
        let blood = self.who.life().blood;
        let since = world.clock() - self.looked;
        if (0.0..60.0).contains(&since) {
            return;
        }
        let hours = if self.looked == f64::MIN {
            0.0
        } else {
            (since / 3600.0).clamp(0.0, 24.0)
        };
        self.looked = world.clock();
        if let Some(w) = world.warmth(camera.pos) {
            // Full sun of a thousand watts warms it by nine degrees, as in
            // `lives::day`.
            let sun = 9.0 * (w.sun / 1000.0).clamp(0.0, 1.2);
            self.warmth = Needs::warms(self.warmth, self.fighter.mass, w.air, sun, hours);
        }
        self.fighter.lively = if blood == Blood::Cold {
            Needs::lively(blood, self.warmth).max(0.15)
        } else {
            1.0
        };
    }

    /// Whether the blow meets a trunk now.
    fn meets(&mut self, world: &PlanetWorld, camera: &Camera) -> Option<f64> {
        if !matches!(self.fighter.phase, Phase::Swings { done: false, .. })
            || matches!(self.fighter.arm, Arm::Bow | Arm::Sling)
            || self.fighter.loosed()
        {
            return None;
        }
        let up = camera.pos.0.normalize();
        let ahead = camera.forward(up);
        let right = ahead.cross(up).normalize_or_zero();
        let above = right.cross(ahead);
        let (hand, points) = self.fighter.holds();
        let eyes = EYES * self.fighter.size() as f32;
        let long = self.fighter.make().long as f32;
        for far in [1.0f32, 0.6, 0.2] {
            let p = hand + points * long * far - eyes;
            let p = camera.pos.0
                + ahead * f64::from(p.x)
                + above * f64::from(p.y)
                + right * f64::from(p.z);
            if world.bark_near(p, 0.02).is_some() {
                return self.fighter.stops();
            }
        }
        None
    }

    /// All that is under way flies on, and stays where it meets something.
    fn fly(&mut self, world: &PlanetWorld, camera: &Camera, dt: f64) -> Option<Step> {
        let mut heard = None;
        let eye = camera.pos.0;
        self.missiles.retain(|m| m.at().distance(eye) < FAR);
        for m in self.missiles.iter_mut().filter(|m| !m.rests) {
            let far = f64::from(m.flight.flies.length()) * dt;
            let steps = (far / 0.25).ceil().clamp(1.0, 24.0);
            let pull = Pull(world.pull_at(WorldPos(m.at())));
            let wind = world.breeze(m.at().normalize());
            let wind = Vec3::from(m.ways.map(|w| w.dot(wind) as f32));
            for _ in 0..steps as usize {
                m.flight.step((dt / steps) as f32, pull, wind);
                m.points = m.flight.flies.normalize_or(m.points);
                let at = m.at();
                let up = at.normalize();
                // (What is asked of a place is asked for eyes over it.)
                let place = world.place(WorldPos(at + up * EYE_HEIGHT));
                let wood = world.bark_near(at, 0.02).is_some();
                let ground = place.height <= place.floor;
                if !wood && !ground {
                    continue;
                }
                m.rests = true;
                if ground {
                    // Its point goes in by a hand; a stone lies on it.
                    let deep = if m.arm == Arm::Sling { -0.015 } else { 0.06 };
                    let off = place.floor - place.height - deep;
                    m.flight.at.y += off.clamp(-0.5, 0.5) as f32;
                }
                let away = at.distance(eye);
                heard = Some(Step {
                    on: if wood { Tread::Stone } else { Tread::Earth },
                    force: (m.flight.force() / 100.0).clamp(0.2, 1.2) / (1.0 + away / 12.0),
                    side: 0.0,
                });
                break;
            }
        }
        heard
    }

    fn tells(&mut self) {
        self.note.clear();
        if !self.out {
            return;
        }
        use std::fmt::Write;
        let f = &self.fighter;
        let _ = write!(
            self.note,
            "{} with {}, breath {:.0} %",
            self.who.life().name,
            f.make().name,
            f.breath * 100.0
        );
        if f.lively < 0.95 {
            let _ = write!(self.note, ", stiff with cold ({:.0} %)", f.lively * 100.0);
        }
        let _ = match f.phase {
            Phase::Draws { way, held } => {
                write!(self.note, "\n{way:?}: {:.0} % drawn", f.drawn(held) * 100.0)
            }
            Phase::Swings { way, .. } => write!(self.note, "\n{way:?}: strikes"),
            Phase::Guards { way, .. } => write!(self.note, "\n{way:?}: on guard"),
            _ => Ok(()),
        };
    }

    /// Hands his picture to the renderer. `seen` is false where one looks
    /// through the telescope, flies or swims.
    pub fn show(&mut self, gpu: &Gpu, world: &mut PlanetWorld, camera: &Camera, seen: bool) {
        let mut figures = Vec::new();
        let up = camera.pos.0.normalize();
        if seen && self.up > 0.0 {
            let ahead = camera.forward(up);
            let right = ahead.cross(up).normalize_or_zero();
            let above = right.cross(ahead);
            let body = Beast::hands(&self.fighter);
            let eyes = EYES * self.fighter.size() as f32;
            // They sway with every step, and come up from below.
            let (s, c) = (self.went * std::f32::consts::PI / 0.75).sin_cos();
            let rise = 1.0 - self.up * self.up * (3.0 - 2.0 * self.up);
            let sway = Vec3::new(
                0.0,
                0.006 * (s * c).abs() * 2.0 - 0.45 * rise - self.lag.1.clamp(-0.04, 0.04),
                0.007 * s - self.lag.0.clamp(-0.06, 0.06),
            );
            let slot = slot(self.who, self.fighter.arm, false);
            let fighter = self.fighter;
            self.wears(gpu, world, slot, || Some(Beast::hands_skin(&fighter)));
            let to = |p: Vec3| {
                let p = p - eyes + sway;
                (ahead * f64::from(p.x) + above * f64::from(p.y) + right * f64::from(p.z)).as_vec3()
            };
            figures.extend(self.figure(slot, &body, to, 1.0));
        }
        let eye = world.eye(camera.pos).0;
        for k in 0..self.missiles.len() {
            let m = &self.missiles[k];
            let thrower = Fighter::new(m.who, m.arm, Pull::EARTH);
            let Some(body) = Beast::missile(&thrower) else {
                continue;
            };
            let slot = slot(m.who, m.arm, true);
            self.wears(gpu, world, slot, || Beast::missile_skin(&thrower));
            let m = &self.missiles[k];
            let x = m.points;
            let y = Vec3::Y
                .reject_from(x)
                .normalize_or(x.any_orthonormal_vector());
            let z = x.cross(y);
            let (at, from) = (m.at() - eye, m);
            let to = |p: Vec3| (at + from.world(x * p.x + y * p.y + z * p.z)).as_vec3();
            figures.extend(self.figure(slot, &body, to, 0.0));
        }
        world.renderer.set_figures(gpu, &figures);
    }

    /// Has a skin painted the first time it is worn, and handed over.
    fn wears(
        &mut self,
        gpu: &Gpu,
        world: &mut PlanetWorld,
        slot: usize,
        paint: impl FnOnce() -> Option<Skin>,
    ) {
        if self.skins[slot].is_none() {
            self.skins[slot] = paint();
        }
        // (Every world has a renderer of its own.)
        if let Some(skin) = &self.skins[slot]
            && !world.renderer.has_skin(slot)
        {
            let dots: Vec<[f32; 3]> = skin.dots.iter().map(|d| d.to_array()).collect();
            world.renderer.set_skin(gpu, slot, skin.side as u32, &dots);
        }
    }

    fn figure(
        &self,
        slot: usize,
        body: &Beast,
        to: impl Fn(Vec3) -> Vec3,
        near: f32,
    ) -> Option<Figure> {
        let skin = self.skins[slot].as_ref()?;
        let mut corners = Vec::with_capacity(body.triangles.len());
        for (face, on) in body.triangles.chunks_exact(3).zip(&skin.at) {
            let at = [0, 1, 2].map(|k| to(body.corners[face[k] as usize].at));
            let n = (at[1] - at[0]).cross(at[2] - at[0]);
            if n.length_squared() < 1.0e-16 {
                continue;
            }
            let normal = n.normalize().to_array();
            for k in 0..3 {
                corners.push(FigureCorner {
                    rel: at[k].to_array(),
                    normal,
                    on: on[k].to_array(),
                    near,
                });
            }
        }
        Some(Figure {
            skin: slot,
            corners,
        })
    }
}
