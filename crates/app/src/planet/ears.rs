//! What there is to be heard at a place in the world, gathered a little in
//! every picture so that no picture waits for it.
//!
//! It asks the world the same things that everything else does (where water
//! runs and how fast, how the wind comes round what stands there, what falls,
//! how large the cave is) and hands them on as numbers (`tc_worldgen::sound`).
//! Nothing here belongs to one place or one kind of thing.

use super::{PlanetWorld, storm_rain};
use glam::{DVec3, Vec3};
use tc_coords::WorldPos;
use tc_render::Asked;
use tc_worldgen::biome;
use tc_worldgen::burns::{Burn, RAYS};
use tc_worldgen::dice::random3;
use tc_worldgen::lives::needs::Needs;
use tc_worldgen::lives::table::{Bird, Hours};
use tc_worldgen::nesters::{self, Nester};
use tc_worldgen::rivers::Drop;
use tc_worldgen::sound::{
    self, Blaze, Call, Caller, Clap, Heard, Singer, Song, Step, Sward, Tread, Water,
};

/// How far off is listened, in metres, and to how many sides.
const RINGS: [f64; 6] = [3.0, 10.0, 28.0, 75.0, 190.0, 480.0];
const SIDES: usize = 9;
const SPOTS: usize = RINGS.len() * SIDES + 1;

/// Metres from which a waterfall is still heard.
const HEARS_FALLS: f64 = 2500.0;

/// Metres from which a bird at its nest is still heard, and the great one; and that
/// one goes before the nests are looked for anew.
const HEARS_BIRDS: f64 = 320.0;
const HEARS_ROC: f64 = 1600.0;
const LOOKS_AGAIN: f64 = 60.0;

/// Metres from which a fire is still heard; seconds from one look at how far it has
/// got to the next; and the pieces that its front is heard in.
const HEARS_FIRE: f64 = 3000.0;
const FIRE_AGAIN: f64 = 0.5;
const FRONT: usize = 128;

/// Places asked in one picture.
const EACH: usize = 2;

/// Waves come so many times a second, as they are drawn (`Conditions::surf`).
const WAVES: f64 = 0.115;

/// Metres in a cell of the storms' lightning, and seconds from one chance of
/// a flash there to the next. The same as in `falling.wgsl`.
const STRIKE_CELL: f64 = 8000.0;
const STRIKE_EVERY: f64 = 6.0;

/// What was found at one of the places.
#[derive(Clone, Copy, Default)]
struct Spot {
    at: DVec3,
    /// Watts that its river loses on each metre of its way, and metres deep.
    runs: [f64; 2],
    /// Metres of sea over the ground; less than nought on land.
    sea: f64,
    hot: f64,
    known: bool,
    wide: f64,
}

/// A pair of ears in the world.
pub struct Ears {
    spots: [Spot; SPOTS],
    turn: usize,
    since: usize,
    heard: Heard,
    before: f64,
    /// The falls about, and where it was that they were looked for.
    falls: (DVec3, Vec<Drop>),
    /// Where the last foot came down, when, and whether it was the left one.
    trod: (DVec3, f64),
    left: bool,
    nests: Nests,
    /// When the fires about were asked for; and those that burn, each with how much
    /// wood stands there.
    fires: (f64, Vec<(Burn, f64)>),
}

/// Somebody at a nest.
#[derive(Clone, Copy)]
struct Roost {
    at: DVec3,
    of: Nester,
    id: u32,
}

/// The nests about, looked for on a thread of its own: it takes a while where nobody
/// has asked for what beasts built there, and no picture waits for it.
#[derive(Default)]
struct Nests {
    /// Which world they are of (its seed), and about where they were looked for.
    looked: Option<(u64, DVec3)>,
    all: Vec<Roost>,
    asked: Option<std::thread::JoinHandle<Vec<Roost>>>,
}

impl Nests {
    fn look(&mut self, planet: &tc_worldgen::Planet, ear: DVec3) {
        if self.asked.as_ref().is_some_and(|a| a.is_finished())
            && let Some(asked) = self.asked.take()
        {
            self.all = asked.join().unwrap_or_default();
        }
        let near = self
            .looked
            .is_some_and(|(seed, at)| seed == planet.seed && at.distance(ear) < LOOKS_AGAIN);
        if near || self.asked.is_some() {
            return;
        }
        if self.looked.is_some_and(|l| l.0 != planet.seed) {
            self.all.clear();
        }
        self.looked = Some((planet.seed, ear));
        let planet = planet.clone();
        let up = ear.normalize();
        self.asked = std::thread::Builder::new()
            .name("nests".into())
            .spawn(move || roosts(&planet, up))
            .ok();
    }
}

fn roosts(planet: &tc_worldgen::Planet, up: DVec3) -> Vec<Roost> {
    let roost = |at: DVec3, of: Nester| Roost {
        at,
        of,
        // (Nought is nobody.)
        id: (nesters::number(planet, at) >> 32) as u32 | 1,
    };
    let mut all: Vec<Roost> = (planet.homes_near(up, HEARS_BIRDS).iter())
        .filter_map(|piece| {
            let (of, _) = nesters::of(planet, piece)?;
            let at = piece.to * (planet.radius + piece.high);
            (of != Nester::Roc).then(|| roost(at, of))
        })
        .collect();
    all.extend(
        (planet.cliffs_near(up, HEARS_ROC).iter())
            .filter_map(|wall| Some(roost(planet.lair_nest(wall)?.0, Nester::Roc))),
    );
    all
}

impl Default for Ears {
    fn default() -> Self {
        Self {
            spots: [Spot::default(); SPOTS],
            turn: 0,
            since: 0,
            heard: Heard::default(),
            before: 0.0,
            falls: (DVec3::ZERO, Vec::new()),
            trod: (DVec3::ZERO, 0.0),
            left: false,
            nests: Nests::default(),
            fires: (f64::MIN, Vec::new()),
        }
    }
}

impl Ears {
    /// What is to be heard now by someone there whose right hand points so,
    /// and the lightning that struck since the last time.
    pub fn listen(
        &mut self,
        world: &PlanetWorld,
        ear: WorldPos,
        right: DVec3,
    ) -> (Heard, Vec<Clap>) {
        let up = ear.0.normalize();
        let radius = world.planet.radius;
        let high = ear.0.length() - radius;
        let under = world.under_the_ground(ear) > 1.0;
        if !world.no_sky() && !under && high < 6000.0 {
            for _ in 0..EACH {
                self.ask(world, up);
            }
            if self.falls.0.distance(ear.0) > 120.0 {
                let falls = world
                    .planet
                    .rivers()
                    .map_or_else(Vec::new, |r| r.falls_about(&world.planet, up, HEARS_FALLS));
                self.falls = (ear.0, falls);
            }
            self.nests.look(&world.planet, ear.0);
            if (world.time - self.fires.0).abs() > FIRE_AGAIN {
                let burning = (world.planet.burns_near(up, HEARS_FIRE + 2500.0).into_iter())
                    .filter(|b| b.share > 0.0 && b.share < 1.0)
                    .map(|b| {
                        let wood = crate::fires::wood(&world.planet, b.at);
                        (b, wood)
                    });
                self.fires = (world.time, burning.collect());
            }
        } else {
            self.spots = [Spot::default(); SPOTS];
            self.falls = (DVec3::ZERO, Vec::new());
            self.fires.1.clear();
        }
        // The rest changes slowly too, and the ensemble eases it over.
        self.since += 1;
        if self.since >= 8 {
            self.since = 0;
            self.heard = self.gather(world, ear, right, under);
        }
        let claps = if under || self.heard.air.thick <= 0.01 {
            Vec::new()
        } else {
            strikes(world, ear, right, self.before)
        };
        self.before = world.time;
        (self.heard, claps)
    }

    /// The foot that comes down now, if one does, of someone who walks there.
    pub fn step(&mut self, world: &PlanetWorld, eye: WorldPos) -> Option<Step> {
        let (from, when) = self.trod;
        let went = eye.0.distance(from);
        // (One was carried there, or stood long.)
        if went > 8.0 {
            self.trod = (eye.0, world.time);
            return None;
        }
        let took = (world.time - when).max(0.05);
        // The faster, the longer one's strides.
        let stride = (0.45 + 0.24 * went / took).clamp(0.62, 2.4);
        if went < stride {
            return None;
        }
        self.trod = (eye.0, world.time);
        self.left = !self.left;
        let place = world.place(eye);
        // In the air, or swimming, nobody treads on anything.
        if place.height > place.floor.max(0.0) + 0.25 || place.depth > 1.3 {
            return None;
        }
        let heavy = world.pull_at(eye) / tc_worldgen::gravity::EARTH;
        Some(Step {
            on: tread(world, eye, place.depth, self.heard.snow),
            force: heavy * (0.6 + 0.28 * went / took).clamp(0.5, 2.2),
            side: if self.left { -0.2 } else { 0.2 },
        })
    }

    /// Asks the next of the places around.
    fn ask(&mut self, world: &PlanetWorld, up: DVec3) {
        let k = self.turn;
        self.turn = (k + 1) % SPOTS;
        let planet = &world.planet;
        let way = if k == 0 {
            DVec3::ZERO
        } else {
            let (ring, side) = ((k - 1) / SIDES, (k - 1) % SIDES);
            // (Each ring turned against the last, so that nothing narrow
            // lies between the spokes.)
            let turn = std::f64::consts::TAU * ((side as f64 + 0.37 * ring as f64) / SIDES as f64);
            let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
            (east * turn.cos() + up.cross(east) * turn.sin()) * RINGS[ring]
        };
        let to = (up * planet.radius + way).normalize();
        let (ground, river) = planet.ground_and_water(to, 4.0);
        let tide = world.tide(to);
        let runs = river
            .filter(|w| w.deep > 0.02 && ground.value + w.deep > tide)
            .map_or([0.0; 2], |w| {
                let fast = w.runs.length();
                let ice = world.river_ice(to, ground.value, fast);
                let flow = w.wide.max(1.0) * w.deep * fast;
                // Ice shuts it in.
                let open = 1.0 - 0.97 * ice.clamp(0.0, 1.0);
                let pull = planet.pull().get();
                // (Where it falls at one go it is asked for by itself.)
                [
                    1000.0 * pull * flow * w.slope.clamp(0.0, 0.4) * open,
                    w.deep,
                ]
            });
        let high = ground.value.max(tide) + runs[1];
        self.spots[k] = Spot {
            at: to * (planet.radius + high),
            runs,
            sea: if river.is_some_and(|w| w.deep > 0.0) {
                -1.0
            } else {
                tide - ground.value
            },
            hot: f64::from(planet.heat(to)),
            known: true,
            wide: river.map_or(0.0, |w| w.wide),
        };
    }

    fn gather(&self, world: &PlanetWorld, ear: WorldPos, right: DVec3, under: bool) -> Heard {
        let planet = &world.planet;
        let up = ear.0.normalize();
        let high = ear.0.length() - planet.radius;
        let mut h = Heard {
            every: 1.0 / WAVES,
            ..Heard::default()
        };
        if world.moon.is_some() {
            // No air, no sound.
            h.air.thick = 0.0;
            return h;
        }
        let side = |at: DVec3| (at - ear.0).normalize_or_zero().dot(right);
        let warmth = world.warmth(ear);
        h.air.warmth = warmth.as_ref().map_or(10.0, |w| w.air);
        h.air.thick = (-high / planet.pull().air_thins()).exp().min(1.3);
        let place = world.place(ear);
        h.under = place.depth > 0.0 && place.height < 0.0;
        let pull = planet.pull().get();

        let height = planet.height(up, 60.0).value;
        let here = planet.climate(up, height.max(0.0) as f32);
        let over = high - height.max(0.0);
        if !under {
            // ---- What the wind and the clouds bring.
            let blows = world.breeze(up).length();
            h.wind = world.airs.at(ear.0).map_or(blows, |a| a.length() * blows);
            if height > 0.0 {
                let grows =
                    tc_worldgen::erosion::Here::under(f64::from(here.rain), f64::from(here.warmth));
                let near = (1.0 - (over - 25.0) / 80.0).clamp(0.0, 1.0);
                // (Herbs and brush. The grass between them is told by itself.)
                h.leaves = grows.trees.max(0.15 * grows.plants) * near;
            }
            h.grass = grass(world, ear, right, &here, over);
            h.blaze = blaze(&self.fires.1, planet.radius, ear.0, right, over);
            self.singers(world, ear, right, &mut h, &here, over);
            self.callers(world, ear, right, &mut h, over);
            let falls = world.fall(ear);
            let cold = f64::from(falls.warmth) < 0.75;
            let much = match world.asked {
                Asked::Rain | Asked::Thunderstorm => 1.0,
                Asked::AsItComes => {
                    let storms = world.storms();
                    let storms = storms
                        .iter()
                        .map(|s| (s.center, s.radius / planet.radius, s.strength));
                    storm_rain(storms, up, here.rain)
                }
                _ => 0.0,
            } * f64::from(falls.strength).clamp(0.0, 1.0);
            // A drizzle is a millimetre an hour, a cloudburst fifty.
            if !cold && much > 0.03 && high < 5000.0 {
                h.rain = 50.0f64.powf(much) * much;
            }
            if cold || world.asked == Asked::Snow {
                let fell = world.fell(up, here.rain);
                let lies = tc_worldgen::lingers::left(
                    &fell,
                    tc_worldgen::lingers::melts_in(f64::from(falls.warmth)),
                );
                h.snow = 1.0 - (-lies / tc_worldgen::lingers::SOAKS[1]).exp();
            }

            // ---- Rivers: the nearest, and the loudest of the others.
            let mut places = [ear.0; 4];
            let mut rivers: Vec<(f64, Water, DVec3)> = self
                .spots
                .iter()
                .filter(|s| s.known && s.runs[0] > 0.0)
                .map(|s| {
                    let far = s.at.distance(ear.0).max(1.0);
                    // (As much of its way as is about as near.)
                    let watts = s.runs[0] * (2.0 * far).max(6.0);
                    let water = Water {
                        far,
                        side: side(s.at),
                        watts,
                        deep: s.runs[1],
                        // It runs by on both sides of whoever stands there.
                        wide: s.wide + 0.8 * far,
                        ..Water::default()
                    };
                    let level = sound::at_a_distance(sound::of_falling(watts), far);
                    (level, water, s.at)
                })
                .collect();
            rivers.sort_by(|a, b| b.0.total_cmp(&a.0));
            if let Some(first) = rivers.first() {
                (h.waters[0], places[0]) = (first.1, first.2);
                // Another one, or the same far off to the other side.
                let other = rivers
                    .iter()
                    .find(|r| (r.1.side - first.1.side).abs() > 0.7 && r.0 > first.0 - 14.0);
                if let Some(other) = other {
                    (h.waters[1], places[1]) = (other.1, other.2);
                }
            }

            // ---- What falls: the loudest.
            let falls = self.falls.1.iter().map(|f| {
                let at = f.at * (planet.radius + f.foot + 0.3 * f.tall);
                let far = at.distance(ear.0).max(4.0);
                let ice = world.river_ice(f.at, f.foot, 3.0).clamp(0.0, 1.0);
                let watts = 1000.0 * pull * f.flow * f.tall * (1.0 - 0.97 * ice);
                let water = Water {
                    far,
                    side: side(at),
                    watts,
                    deep: 0.3 * f.flow.powf(0.4),
                    tall: f.tall,
                    wide: 4.0 * f.flow.sqrt(),
                    longer: 0.0,
                };
                let level = sound::at_a_distance(sound::of_falling(watts), far);
                (level, water, at)
            });
            if let Some(loudest) = falls.max_by(|a, b| a.0.total_cmp(&b.0)) {
                (h.waters[3], places[3]) = (loudest.1, loudest.2);
            }

            // ---- The sea: a shore is where it is near to land.
            let at_sea = height < 0.0;
            let shore = self
                .spots
                .iter()
                .filter(|s| s.known && (s.sea > 0.0) != at_sea)
                .map(|s| (s.at.distance(ear.0), s))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            // (Ice lets none through.)
            let waves = world.wave_height() * (1.0 - world.sea_ice(up, -100.0));
            if let Some((far, s)) = shore {
                h.surf = Water {
                    far: far.max(3.0),
                    side: side(s.at),
                    watts: sound::surf(waves, h.every, pull) * (2.0 * far).clamp(20.0, 600.0),
                    deep: waves.max(0.3),
                    wide: 2.2 * far,
                    ..Water::default()
                };
            }
            if at_sea && over < 60.0 {
                // Out at sea only what the wind breaks.
                h.waters[2] = Water {
                    far: over.max(3.0),
                    side: 0.0,
                    watts: 0.02 * blows.powi(3) * 40.0,
                    deep: 0.4 * waves,
                    wide: 60.0,
                    ..Water::default()
                };
            }

            // ---- What stands between.
            for (water, at) in h.waters.iter_mut().zip(places) {
                if water.watts > 0.0 {
                    water.longer = longer(planet, ear.0, at);
                }
            }
            if let Some((_, s)) = shore {
                h.surf.longer = longer(planet, ear.0, s.at);
            }

            // ---- A volcano, as far as it carries.
            let vent = world.vent(ear);
            let far = f64::from(vent.at.length());
            if vent.smoke > 0.05 && far < 120_000.0 {
                // (Without ash there is no column, and it only steams.)
                let column = if vent.ash > 0.05 {
                    f64::from(vent.high) / 1000.0
                } else {
                    0.0
                };
                h.roar = Some([
                    far,
                    side(ear.0 + vent.at.as_dvec3()),
                    sound::of_eruption(column, f64::from(vent.smoke)),
                ]);
            }

            // ---- Lava.
            h.lava = self
                .spots
                .iter()
                .filter(|s| s.hot > 0.75)
                .map(|s| (s.at.distance(ear.0), s))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(far, s)| [far, side(s.at), 4.0 * (s.hot - 0.75)]);
            return h;
        }

        // ---- Under the ground.
        let Some(cave) = world.cliffs.cave(ear.0) else {
            if world.below {
                h.room = Some([9.0, 300.0]);
                h.drips = 0.2;
            }
            return h;
        };
        let p = cave.local(ear.0);
        let air = cave.air(p);
        let blows = world.breeze(up).length();
        h.wind = world
            .airs
            .at(ear.0)
            .map_or(blows * 0.3 * (1.0 - cave.fades(air.way)), |a| {
                a.length() * blows
            });
        let hall = cave
            .halls
            .iter()
            .find(|q| (p - q.at).with_z(0.0).length() < q.half && (p.z - q.at.z).abs() < q.high);
        let warm = h.air.warmth;
        h.room = Some(match hall {
            Some(q) => {
                let floor = std::f64::consts::PI * q.half * q.half;
                let wall = 2.0 * floor + 4.0 * q.half * q.high;
                [
                    sound::rings(0.65 * floor * q.high, wall, warm),
                    1.6 * q.half,
                ]
            }
            None => {
                // A tube loses only what goes off along it: that of thirty
                // metres or so comes back.
                let (half, tall) = (air.half.max(0.4), air.high.max(0.8));
                let wall = 30.0 * (4.0 * half + 2.0 * tall);
                [sound::rings(60.0 * half * tall, wall, warm), half + tall]
            }
        });
        // Where it rains much above, much drips: more after a wet week, and
        // none out of ice.
        let runs = world.runs_under(up);
        if warm > 0.0 {
            h.drips = (0.25 + 1.6 * f64::from(here.rain)) * runs.clamp(0.3, 4.0).sqrt();
        }
        // Water along the passages: what falls between one bend and the next.
        let mut streams: Vec<(f64, Water, DVec3)> = cave
            .knots
            .iter()
            .filter(|k| k.flow > 0.0005 && k.at.distance_squared(p) < 160.0 * 160.0)
            .filter_map(|k| {
                let from = cave.knots.get(k.from)?;
                let drop = (from.at.z - k.at.z).abs().max(0.02);
                let far = k.at.distance(p).max(1.5);
                let watts = 1000.0 * pull * k.flow * runs.min(40.0) * drop;
                let water = Water {
                    far,
                    side: side(cave.world(k.at)),
                    watts,
                    deep: (k.flow * runs).sqrt().clamp(0.05, 4.0),
                    tall: if drop > 2.0 { drop } else { 0.0 },
                    wide: 0.3 * far,
                    longer: 0.0,
                };
                Some((
                    sound::at_a_distance(sound::of_falling(watts), far),
                    water,
                    k.at,
                ))
            })
            .collect();
        streams.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (to, s) in h.waters.iter_mut().zip(&streams) {
            *to = s.1;
            // Rock lies between, unless the passages lead straight there: then
            // the sound comes by them, and by them only.
            let way = (cave.air(s.2).way - air.way).abs();
            if way > s.1.far {
                to.longer = way - s.1.far;
                to.far = way;
            }
        }
        h
    }
}

/// Metres that the way over the land between is longer than the straight one.
fn longer(planet: &tc_worldgen::Planet, from: DVec3, to: DVec3) -> f64 {
    let far = from.distance(to);
    if far < 15.0 {
        return 0.0;
    }
    [0.12, 0.28, 0.45, 0.62, 0.78, 0.9]
        .into_iter()
        .map(|t| {
            let p = from.lerp(to, t);
            let up = p.normalize();
            let over = planet.radius + planet.height(up, (0.06 * far).max(4.0)).value - p.length();
            if over <= 0.0 {
                return 0.0;
            }
            let top = p + up * over;
            from.distance(top) + top.distance(to) - far
        })
        .fold(0.0, f64::max)
}

/// Metres from one place where somebody may sit and sing to the next.
const SEATS: f64 = 9.0;

impl Ears {
    /// Who sings about here: crickets by night, cicadas in the heat of the day,
    /// where anything grows. Each has its seat in the world, so that one can
    /// go and look for it (and it falls silent).
    fn singers(
        &self,
        world: &PlanetWorld,
        ear: WorldPos,
        right: DVec3,
        h: &mut Heard,
        here: &biome::Climate,
        over: f64,
    ) {
        let grows = tc_worldgen::erosion::Here::under(f64::from(here.rain), f64::from(here.warmth));
        // In rain and in a gale nobody sings, nor where nothing grows.
        if over > 40.0 || grows.plants < 0.15 || self.heard.rain > 1.0 || h.wind > 11.0 {
            return;
        }
        let up = ear.0.normalize();
        // (An eclipse is a night to them.)
        let light = ease(-0.12, 0.25, up.dot(world.sun)) * world.daylight(ear);
        let night = 1.0 - ease(0.05, 0.35, light);
        let heat = ease(22.0, 28.0, h.air.warmth) * ease(0.4, 0.8, light) * grows.trees;
        let chance = (0.32 * night * grows.plants, 0.10 * heat);
        if chance.0 + chance.1 < 0.01 {
            return;
        }
        let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
        let north = up.cross(east);
        let foot = ear.0 - up * over.max(0.0);
        let mut all: Vec<Singer> = Vec::new();
        for i in -5..=5 {
            for k in -5..=5 {
                let near = foot + (east * f64::from(i) + north * f64::from(k)) * SEATS;
                let cell = (near / SEATS).floor().as_vec3();
                let r = random3(cell + 41.0);
                let sings = if f64::from(r.x) < chance.0 {
                    if r.y < 0.22 && grows.trees > 0.3 {
                        Song::Trills
                    } else {
                        Song::Chirps
                    }
                } else if f64::from(1.0 - r.x) < chance.1 {
                    Song::Buzzes
                } else {
                    continue;
                };
                let id = (cell.x as i32 as u32).wrapping_mul(73_856_093)
                    ^ (cell.y as i32 as u32).wrapping_mul(19_349_663)
                    ^ (cell.z as i32 as u32).wrapping_mul(83_492_791);
                if id == 0 || all.iter().any(|s| s.id == id) {
                    continue;
                }
                let within = random3(cell + 97.0).as_dvec3();
                let seat = (cell.as_dvec3() + within) * SEATS;
                // On the ground as it is here, or up in a tree.
                let high = if sings == Song::Chirps { 0.1 } else { 5.0 };
                let seat = seat.normalize() * (foot.length() + high);
                let far = seat.distance(ear.0).max(0.5);
                let own = f64::from(r.z);
                all.push(Singer {
                    id,
                    sings,
                    hertz: match sings {
                        Song::Chirps => 4000.0 + 1100.0 * own,
                        Song::Trills => 2700.0 + 700.0 * own,
                        Song::Buzzes => 4800.0 + 1800.0 * own,
                    },
                    far,
                    side: (seat - ear.0).normalize_or_zero().dot(right),
                });
            }
        }
        all.sort_by(|a, b| a.far.total_cmp(&b.far));
        for (to, s) in h.singers.iter_mut().zip(all) {
            *to = s;
        }
    }
}

/// The voice of one who nests.
fn voice(of: Nester) -> Call {
    match of {
        Nester::Roc => Call::Roc,
        Nester::Bird(Bird::Eagle) => Call::Eagle,
        Nester::Bird(Bird::Kestrel) => Call::Kestrel,
        Nester::Bird(Bird::Goose) => Call::Goose,
        Nester::Bird(Bird::Mallard) => Call::Mallard,
        Nester::Bird(_) => Call::Gull,
    }
}

impl Ears {
    /// Who calls at the nests about here: by day, most at dawn; the more of them
    /// there are together, the more; and loudest when somebody comes too close.
    fn callers(&self, world: &PlanetWorld, ear: WorldPos, right: DVec3, h: &mut Heard, over: f64) {
        let hour = world.local_time(ear);
        if self.nests.all.is_empty() || h.wind > 16.0 || !Needs::awake(Hours::Day, hour) {
            return;
        }
        let dawn = 1.0 + 0.8 * (-((hour - 6.5) / 1.3).powi(2)).exp();
        let mut all: Vec<(f64, Caller)> = Vec::new();
        for roost in &self.nests.all {
            let far = roost.at.distance(ear.0);
            // Where ponds freeze, those that swim are gone.
            let gone = roost.of.swims() && h.air.warmth < -1.0;
            let reach = if roost.of == Nester::Roc {
                HEARS_ROC
            } else {
                HEARS_BIRDS
            };
            if gone || far > reach {
                continue;
            }
            let many = (self.nests.all.iter())
                .filter(|o| o.of == roost.of && o.at.distance_squared(roost.at) < 60.0 * 60.0)
                .count();
            let calm = 0.10 + 0.07 * (many - 1).min(6) as f64;
            let close = over < 4.0 && far < 1.4 * roost.of.shy() + 2.0;
            let caller = Caller {
                id: roost.id,
                calls: voice(roost.of),
                far,
                side: (roost.at - ear.0).normalize_or_zero().dot(right),
                longer: 0.0,
                eager: if close { 1.0 } else { (calm * dawn).min(0.75) },
            };
            all.push((sound::birds::at_the_ear(&caller, h.air), caller));
        }
        all.retain(|c| c.0 > 8.0);
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (to, (_, mut caller)) in h.callers.iter_mut().zip(all) {
            let at = self.nests.all.iter().find(|r| r.id == caller.id);
            // (They sit on what they nest on: over it, not in it.)
            let at = at.map_or(ear.0, |r| r.at + r.at.normalize() * 1.0);
            caller.longer = longer(&world.planet, ear.0, at);
            *to = caller;
        }
    }
}

/// What is heard of the fires about: of every piece of their fronts as much as its
/// heat makes and its distance leaves, put together as one that is as far as the
/// nearest of them. It is the fire that is seen: its front, and its flames' height.
/// `over`: metres of the ears over the ground.
fn blaze(fires: &[(Burn, f64)], radius: f64, ear: DVec3, right: DVec3, over: f64) -> Blaze {
    let up = ear.normalize();
    // (Of each piece: what it gives at the ear, which side, how far, how much is
    // wood, how much is of the crowns, and how far it reaches to either side.)
    let mut pieces: Vec<[f64; 6]> = Vec::new();
    for (burn, wood) in fires {
        let before = burn.before();
        let across = burn.at.cross(before);
        let place = |k: usize| {
            let turn = k as f64 / FRONT as f64 * std::f64::consts::TAU;
            let at = (k % FRONT) as f64 / FRONT as f64 * RAYS as f64;
            let (ray, part) = (at as usize % RAYS, at.fract());
            let far = f64::from(burn.reach[ray]) * (1.0 - part)
                + f64::from(burn.reach[(ray + 1) % RAYS]) * part;
            let way = (before * turn.cos() + across * turn.sin()) * (far * burn.share);
            (burn.at + way / radius).normalize()
        };
        for k in 0..FRONT {
            let (a, b) = (place(k), place(k + 1));
            // The nearest of this piece, and as much of it as is about as near.
            let run = b - a;
            let t = ((up - a).dot(run) / run.length_squared().max(1.0e-30)).clamp(0.0, 1.0);
            let off = (a + run * t - up) * radius;
            let far = off.length().hypot(over.max(1.0)).max(2.0);
            if far > HEARS_FIRE {
                continue;
            }
            let long = (run.length() * radius).min(std::f64::consts::PI * far);
            let turn = (k as f64 + 0.5) / FRONT as f64 * std::f64::consts::TAU;
            let all = crate::fires::flames(burn, turn, *wood, false);
            let low = crate::fires::flames(burn, turn, *wood, true);
            let watts = sound::blaze::of_flames(all) * long;
            pieces.push([
                watts / (far * far),
                off.normalize_or_zero().dot(right),
                far,
                *wood,
                1.0 - low / all.max(0.01),
                run.normalize_or_zero().dot(right) * (0.5 * long).atan2(far).sin(),
            ]);
        }
    }
    let sum: f64 = pieces.iter().map(|p| p[0]).sum();
    if sum <= 0.0 {
        return Blaze::default();
    }
    let mean = |n: usize| pieces.iter().map(|p| p[0] * p[n]).sum::<f64>() / sum;
    let side = mean(1);
    let apart = pieces
        .iter()
        .map(|p| p[0] * ((p[1] - side).powi(2) + p[5] * p[5] / 3.0));
    let far = pieces.iter().map(|p| p[2]).fold(f64::MAX, f64::min);
    Blaze {
        far,
        side,
        watts: sum * far * far,
        wide: (1.5 * (apart.sum::<f64>() / sum).sqrt()).min(1.0),
        wood: mean(3),
        crowns: mean(4),
    }
}

/// The grass about the ears and the wind that goes through it. Where it grows is what
/// the ground is covered by (`ground::closed_cover`); how it blows on either side is
/// the gust that bends it there.
fn grass(
    world: &PlanetWorld,
    ear: WorldPos,
    right: DVec3,
    here: &biome::Climate,
    over: f64,
) -> Sward {
    let planet = &world.planet;
    let up = ear.0.normalize();
    if over > 60.0 {
        return Sward::default();
    }
    let (ground, water, blown) = planet.ground_water_and_sand(up, 4.0);
    let wet = ground.value < world.tide(up) + 0.3 || water.is_some_and(|w| w.deep > 0.1);
    if wet || world.cliffs.at(ear.0).is_some() || planet.burnt(up).is_some_and(|b| b.cleared()) {
        return Sward::default();
    }
    let grows = tc_worldgen::erosion::Here::under(f64::from(here.rain), f64::from(here.warmth));
    let steep = (ground.slope.length() / planet.radius) as f32;
    let lies = tc_worldgen::ground::closed_cover(here.rain, here.warmth, grows.trees as f32, steep);
    // Fern and moss under trees do not rustle as a meadow does; and none grows on
    // blown sand or bare stone, nor where it is too cold for it.
    let much = f64::from(lies)
        * (1.0 - 0.7 * grows.trees)
        * (1.0 - blown.abs().clamp(0.0, 1.0))
        * ease(-10.0, -2.0, here.warmth.into())
        * (1.0 - over / 60.0).clamp(0.0, 1.0);
    // Tall where it is warm and it rains some, short in the cold and in the dry.
    let tall = 0.14
        + 0.75 * ease(6.0, 22.0, here.warmth.into()) * ease(0.15, 0.40, here.rain.into())
        + 0.20 * ease(0.35, 0.60, here.rain.into());
    let breeze = world.breeze(up);
    let side = |s: f64| {
        let at = ear.0 + right * (s * 2.2);
        // (What stands about shelters it, as it does all else.)
        let share = world.airs.at(at).map_or(1.0, |a| a.length());
        let foot = at.normalize() * (planet.radius + ground.value);
        breeze.length() * share * (0.45 + 1.1 * sound::meadow::gust(foot, breeze, world.time))
    };
    Sward {
        much,
        tall,
        blows: [side(-1.0), side(1.0)],
    }
}

/// What the ground is to a foot.
fn tread(world: &PlanetWorld, eye: WorldPos, depth: f64, snow: f64) -> Tread {
    if depth > 0.03 {
        return Tread::Water;
    }
    let planet = &world.planet;
    let up = eye.0.normalize();
    if world.moon.is_some() {
        return Tread::Sand;
    }
    if world.below {
        return Tread::Earth;
    }
    if world.under_the_ground(eye) > 1.0 {
        let Some(cave) = world.cliffs.cave(eye.0) else {
            return Tread::Stone;
        };
        let p = cave.local(eye.0);
        let here = cave.place(p, &cave.air(p));
        return if here.ice > 0.4 {
            Tread::Ice
        } else if here.slime > 0.4 {
            Tread::Slime
        } else if here.lit > 0.2 && here.hewn < 0.5 {
            Tread::Earth
        } else {
            Tread::Stone
        };
    }
    let (ground, river, blown) = planet.ground_water_and_sand(up, 2.0);
    let on_ice = ground.value < world.tide(up) || river.is_some_and(|w| w.deep > 0.05);
    if on_ice {
        return Tread::Ice;
    }
    if snow > 0.45 {
        return Tread::Snow;
    }
    let steep = ground.slope.length() / planet.radius;
    if world.cliffs.at(eye.0).is_some() || steep > 0.8 || blown < -0.4 {
        return Tread::Stone;
    }
    if blown > 0.3 || ground.value - world.tide(up) < 2.5 {
        return Tread::Sand;
    }
    let here = planet.climate(up, ground.value as f32);
    let grows =
        tc_worldgen::erosion::Here::under(f64::from(here.rain), f64::from(here.warmth)).plants;
    if grows > 0.35 {
        Tread::Growth
    } else {
        Tread::Earth
    }
}

fn ease(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The flashes of storms that began since a moment: `strike` in falling.wgsl.
/// The same cells, the same dice and the same clock, so that each flash that
/// is seen has its thunder. How hard it rains is drawn from a map that lives
/// on the graphics card, though, and is only near to what is taken here.
fn strikes(world: &PlanetWorld, ear: WorldPos, right: DVec3, before: f64) -> Vec<Clap> {
    let mut all = Vec::new();
    let falls = world.fall(ear);
    let warm = ease(4.0, 12.0, f64::from(falls.warmth));
    if warm <= 0.0 || falls.strength <= 0.0 || world.no_sky() {
        return all;
    }
    // A leap in time is no thunder.
    let now = world.time;
    if now <= before || now - before > 1.0 {
        return all;
    }
    let planet = &world.planet;
    let reach = planet.pull().reach();
    let storms = world.storms();
    let top = 12_000.0 * reach;
    let base = 1700.0 * reach + world.broad_ground(ear.0.normalize());
    let cools = planet.pull().cools();
    for n in 0..27 {
        let step = DVec3::new(f64::from(n % 3), f64::from((n / 3) % 3), f64::from(n / 9));
        let cell = ((ear.0 / STRIKE_CELL).floor() + step - 1.0).as_vec3();
        let own = random3(cell + 700.0);
        for surge in 0..2 {
            let surge = surge as f32;
            let time = |t: f64| (t.rem_euclid(4096.0) / STRIKE_EVERY) as f32 + own.x + 0.5 * surge;
            let beat = time(now).floor();
            if beat == time(before).floor() {
                continue;
            }
            let r = random3(cell + 700.0 + Vec3::new(beat * 0.71, beat * 1.37, 3.0 + 17.0 * surge));
            let within = random3(cell + 900.0 + beat * 0.53 + 29.0 * surge);
            let p = (cell + 0.15 + 0.7 * within).as_dvec3() * STRIKE_CELL;
            if (p.length() - planet.radius).abs() > STRIKE_CELL * 0.5 {
                continue;
            }
            let up = p.normalize();
            let much = if world.asked == Asked::Thunderstorm {
                1.0
            } else if world.asked == Asked::AsItComes {
                let here = planet.climate(up, 0.0);
                let storms = storms
                    .iter()
                    .map(|s| (s.center, s.radius / planet.radius, s.strength));
                storm_rain(storms, up, here.rain)
            } else {
                0.0
            } * f64::from(falls.strength);
            let tall = base + 1500.0 * reach + (top - base - 1500.0 * reach) * ease(0.3, 0.9, much);
            let freezing = f64::from(falls.warmth.max(0.0)) / cools;
            let ice = (freezing + 40.0 / cools).min(top).min(tall) - freezing.max(base);
            let charged = ease(0.62, 0.92, much) * ease(800.0 * reach, 4200.0 * reach, ice);
            let crowd = if surge > 0.0 {
                ease(0.55, 0.9, charged)
            } else {
                1.0
            };
            if f64::from(r.x) > charged * 0.75 * crowd {
                continue;
            }
            let more =
                random3(cell + 300.0 + Vec3::new(beat * 0.91, 5.0 + 3.0 * surge, beat * 0.37));
            let strength = f64::from(((more.y + r.y + r.z - 1.5) * 1.5).exp());
            let foot = up * planet.radius;
            // Three in four stay in the cloud, and are heard from there.
            let grounds = more.x < 0.25;
            let far = foot.distance(ear.0);
            all.push(Clap {
                far: if grounds { far } else { far.hypot(base) },
                high: if grounds { base + 500.0 } else { 1500.0 },
                side: (foot - ear.0).normalize_or_zero().dot(right),
                strength: if grounds { strength } else { 0.5 * strength },
            });
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fire that is heard is the one that is seen: as far off as its front, on the
    /// side where it burns, louder from nearer by, and not at all from far away.
    #[test]
    fn a_fire_is_heard_where_it_burns() {
        let planet = tc_worldgen::Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
        let radius = planet.radius;
        let mut burn = (0..4000u32)
            .find_map(|k| {
                let y = 0.8 - 1.6 * (f64::from(k) + 0.5) / 4000.0;
                let (r, a) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
                let to = DVec3::new(r * a.cos(), y, r * a.sin());
                (planet.burns_near(to, 20_000.0).into_iter()).find(|b| b.farthest() > 300.0)
            })
            .expect("a fire somewhere");
        burn.share = 0.6;
        let before = burn.before();
        let head = f64::from(burn.reach[0]) * 0.6;
        let fires = [(burn.clone(), 0.5)];
        let sees = |ahead: f64, right: DVec3| {
            let to = (burn.at + before * ((head + ahead) / radius)).normalize();
            blaze(&fires, radius, to * radius, right, 1.7)
        };
        // With the fire, which lies back along the wind, on the right.
        let hears = |ahead: f64| sees(ahead, -before);
        let (near, off) = (hears(15.0), hears(400.0));
        let level = |b: &Blaze| sound::at_a_distance(sound::blaze::of_burning(b.watts), b.far);
        println!(
            "from 15 m before it {near:?}, {:.0} dB; from 400 m {off:?}, {:.0} dB",
            level(&near),
            level(&off)
        );
        assert!(near.far < 20.0 && (250.0..410.0).contains(&off.far));
        assert!(near.side > 0.3 && off.side > 0.6, "on its side");
        assert!(level(&near) > level(&off) + 8.0);
        // Face to face with its front it is all about when near, and not from afar.
        let across = burn.at.cross(before);
        let (faced, far) = (sees(15.0, across), sees(1500.0, across));
        println!(
            "face to face {:.2} wide, from 1500 m {:.2}",
            faced.wide, far.wide
        );
        assert!(faced.wide > 0.35 && far.wide < 0.3 * faced.wide);
        assert_eq!(hears(HEARS_FIRE + head + 9000.0), Blaze::default());
        assert_eq!(
            blaze(&[], radius, burn.at * radius, before, 1.7),
            Blaze::default()
        );
    }
}
