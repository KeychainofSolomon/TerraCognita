//! Those that live in the dark, in the caves of the world.
//!
//! What they are and do is `tc_worldgen::beast::delver`; it was made on a stage of
//! its own, and here that stage is a room of a real cave: the rock is the cave's,
//! the water stands as high as it does there, and who lives in it follows from what
//! `countries.rs` says of the place. They are reckoned on the thread of the beasts
//! above (`wildlife.rs`), and only the room that one is in or next to is awake.

use glam::{DMat3, DQuat, DVec3, Quat, Vec3};
use std::sync::Arc;
use tc_coords::WorldPos;
use tc_render::{Herd, Kind as Dressed, Placed, SmallLamp};
use tc_worldgen::beast::delver::life::Cave as Room;
use tc_worldgen::beast::delver::pose::{Pose, Waves};
use tc_worldgen::beast::delver::{Country, Delver, Goes, Kin, hall::Hall, wickling};
use tc_worldgen::caves::Cave;
use tc_worldgen::countries;
use tc_worldgen::gravity::Pull;

/// Metres from the wall of a room within which it wakes, and beyond which it is let
/// go again.
const WAKES: f64 = 30.0;
const SLEEPS: f64 = 60.0;
/// Metres beyond which one in a cave is not drawn.
const SHOWN: f32 = 55.0;
/// The longest step they think in, in seconds.
const STEP: f64 = 1.0 / 30.0;

/// A room of a cave, or a stretch of passage as wide as one.
#[derive(Clone)]
pub struct Den {
    cave: Arc<Cave>,
    /// The middle of its floor, by the measures of the cave, and half its width.
    at: DVec3,
    half: f64,
    /// How high water stands over that middle, if it does.
    level: Option<f64>,
    /// Whether it is a room.
    room: bool,
    /// How high a flood stands now, by the measures of the cave, if there is one.
    pub flood: Option<f64>,
}

impl Den {
    fn is(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.cave, &other.cave) && self.at == other.at
    }

    fn away(&self, eye: DVec3) -> f64 {
        self.cave.local(eye).distance(self.at) - self.half
    }

    /// The one that somebody is in or next to: a room before a passage.
    pub fn next_to(cave: &Arc<Cave>, eye: DVec3) -> Option<Self> {
        let nearest = |all: &mut dyn Iterator<Item = Self>| {
            all.map(|d| (d.away(eye), d))
                .filter(|(away, _)| *away < WAKES)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, d)| d)
        };
        let mut rooms = cave.halls.iter().map(|h| Self {
            cave: cave.clone(),
            at: h.at,
            half: h.half,
            level: (h.lake > 0.0).then_some(h.level - h.at.z),
            room: true,
            flood: None,
        });
        // (Of passages every fifth knot, or each step would wake another.)
        let mut wide = (cave.knots.iter().skip(2).step_by(5))
            .filter(|k| !k.shaft && k.half > 0.9 && k.way > 8.0)
            .map(|k| Self {
                cave: cave.clone(),
                at: k.at,
                half: k.half,
                level: None,
                room: false,
                flood: None,
            });
        nearest(&mut rooms).or_else(|| nearest(&mut wide))
    }

    /// Its country: that of most of the places in it where one can stand.
    fn country(&self) -> countries::Country {
        let of = |p: DVec3| {
            let p = p + DVec3::Z * 0.6;
            self.cave.place(p, &self.cave.air(p)).country()
        };
        let hall = (self.cave.halls.iter()).position(|h| self.room && h.at == self.at);
        let stands = hall.map_or(Vec::new(), |n| self.cave.stands(n));
        let all: Vec<_> = stands.iter().map(|s| of(s.0)).collect();
        (all.iter())
            .max_by_key(|c| all.iter().filter(|o| o == c).count())
            .copied()
            .unwrap_or_else(|| of(self.at))
    }
}

/// The lake of the room that one is in, if it has one.
pub fn lake(cave: &Cave, eye: DVec3, radius: f64) -> Option<tc_render::Lake> {
    let at = cave.local(eye);
    let off = |h: &tc_worldgen::caves::Hall| at.distance(h.at) - h.half;
    (cave.halls.iter())
        .filter(|h| h.lake > 0.0 && off(h) < WAKES)
        .min_by(|a, b| off(a).total_cmp(&off(b)))
        .map(|h| {
            let at = cave.world(h.at.with_z(h.level));
            tc_render::Lake {
                at: WorldPos(at),
                // (As wide as `cavewater.rs` lays it.)
                half: 0.94 * h.half as f32,
                high: (at.length() - radius) as f32,
            }
        })
}

/// The same country, as those who live there know it.
fn country(of: countries::Country) -> Country {
    use countries::Country as C;
    match of {
        C::Ruins => Country::Ruins,
        C::Skylight => Country::Skylight,
        C::IcePocket => Country::IcePocket,
        C::FloodZone => Country::FloodZone,
        C::Sour => Country::Sour,
        C::Slime => Country::Slime,
        C::HotRoom => Country::HotRoom,
        C::LakeShore => Country::LakeShore,
        C::FungusWood => Country::FungusWood,
        C::Dripstone => Country::Dripstone,
        C::Bare => Country::Bare,
    }
}

/// A room that is awake.
struct Awake {
    den: Den,
    room: Room,
    /// From the room, whose floor's middle is nought and whose y is up, to the world.
    from: DVec3,
    turn: DQuat,
    /// How high its water stands when there is no flood.
    level: f32,
    /// Up to when they have lived.
    lived: f64,
}

impl Awake {
    fn new(den: Den, pull: Pull, now: f64) -> Self {
        let cave = &den.cave;
        let local = |p: Vec3| den.at + DVec3::new(p.x.into(), (-p.z).into(), p.y.into());
        let here = country(den.country());
        // (Dry: its water stands far under its floor.)
        let level = den.level.map_or(-9.0, |l| l as f32);
        // (Each cave has a mouth of its own.)
        let seed = tc_worldgen::seed::mix(
            cave.origin.x.to_bits()
                ^ cave.origin.y.to_bits().rotate_left(21)
                ^ den.at.x.to_bits().rotate_left(43),
        );
        let hall = Hall::of(here, seed, level, |p| cave.air(local(p)).free as f32);
        let mut room = Room::peopled(hall, seed);
        room.pulls(pull);
        // In a small room there is not the food for large ones.
        let most = (0.16 * den.half as f32).max(0.35);
        room.bodies
            .retain(|b| b.genes.rare.swarm > 0 || b.genes.long < most);
        let way = |p: Vec3| cave.world(local(p)) - cave.world(local(Vec3::ZERO));
        let turn = DQuat::from_mat3(&DMat3::from_cols(way(Vec3::X), way(Vec3::Y), way(Vec3::Z)));
        Self {
            from: cave.world(den.at),
            turn: turn.normalize(),
            room,
            level,
            lived: now,
            den,
        }
    }

    fn within(&self, at: DVec3) -> Vec3 {
        (self.turn.inverse() * (at - self.from)).as_vec3()
    }

    fn lives(&mut self, now: f64, eye: DVec3) {
        // (They saw nothing of the time in which nobody looked.)
        let passed = (now - self.lived).clamp(0.0, 0.12);
        self.lived = now;
        self.room.lamp = Some(self.within(eye));
        let steps = (passed / STEP).ceil().max(1.0);
        if passed > 0.0 {
            for _ in 0..steps as u32 {
                self.room.step((passed / steps) as f32);
            }
        }
    }
}

/// All of the dark that is awake, and the bodies they are drawn with.
pub struct Dens {
    made: Vec<Delver>,
    awake: Option<Awake>,
}

/// How many kinds there are to dress: those of the dark, and the Wickling.
pub const KINDS: usize = Kin::ALL.len() + 1;

impl Default for Dens {
    fn default() -> Self {
        Self {
            made: Kin::ALL.map(|k| Delver::made(k.genes())).to_vec(),
            awake: None,
        }
    }
}

impl Dens {
    /// Their skins. Takes a while: it is shared among all threads there are.
    pub fn dressed(&self) -> Vec<Dressed> {
        let many = std::thread::available_parallelism().map_or(2, |n| n.get());
        let mut all: Vec<Dressed> = Vec::with_capacity(KINDS);
        for some in self.made.chunks(many) {
            all.extend(std::thread::scope(|scope| {
                let each: Vec<_> = some.iter().map(|d| scope.spawn(move || dress(d))).collect();
                each.into_iter()
                    .map(|t| t.join().expect("a skin is painted"))
                    .collect::<Vec<_>>()
            }));
        }
        all.push(gnat());
        all
    }

    /// Who is awake there, up to now.
    pub fn live(&mut self, den: Option<&Den>, pull: Pull, now: f64, eye: DVec3) {
        if let Some(a) = &self.awake
            && a.den.away(eye) > SLEEPS
        {
            self.awake = None;
        }
        if let Some(den) = den
            && self.awake.as_ref().is_none_or(|a| !a.den.is(den))
        {
            self.awake = Some(Awake::new(den.clone(), pull, now));
        }
        if let Some(a) = &mut self.awake {
            // A flood fills the room: whoever swims goes where it goes.
            let flood = den.and_then(|d| d.flood).map(|z| (z - a.den.at.z) as f32);
            a.room.hall.level = flood.unwrap_or(a.level).max(a.level);
            a.lives(now, eye);
        }
    }

    /// Of all in the room: which kind, metres over its water, and metres from rock.
    pub fn told(&self) -> Vec<(Kin, f32, f32)> {
        self.awake.as_ref().map_or(Vec::new(), |a| {
            let bodies = a.room.bodies.iter();
            bodies
                .map(|b| {
                    let mid = b.mid();
                    let over = mid.y - a.room.hall.level;
                    (Kin::ALL[b.kin], over, a.room.hall.off(mid))
                })
                .collect()
        })
    }

    pub fn many(&self) -> usize {
        self.awake.as_ref().map_or(0, |a| a.room.bodies.len())
    }

    /// Puts them into the picture; `first` is the place of the first of their kinds.
    /// Gives what light they make.
    pub fn show(&self, herd: &mut Herd, first: usize, eye: DVec3, ahead: DVec3) -> Vec<SmallLamp> {
        let mut lamps = Vec::new();
        let Some(a) = &self.awake else { return lamps };
        let (seen, ahead) = (a.within(eye), (a.turn.inverse() * ahead).as_vec3());
        let whole = Placed {
            at: (a.from - eye).as_vec3(),
            turn: a.turn.as_quat(),
            size: 1.0,
            cloak: [0.0; 4],
            light: [0.0; 4],
            own: -1.0,
            lure: 0.0,
        };
        let out = |p: Vec3| a.from + a.turn * p.as_dvec3();
        for (n, b) in a.room.bodies.iter().enumerate() {
            // (Who cannot swim has gone up before a flood.)
            if a.room.hall.level > a.level + 0.5
                && b.genes.way.goes != Goes::Water
                && b.mid().y < a.room.hall.level
            {
                continue;
            }
            let to = b.mid() - seen;
            let far = to.length();
            let glow = b.genes.glow;
            if let Some(g) = glow
                && far < 2.0 * SHOWN
            {
                lamps.push(SmallLamp {
                    at: WorldPos(out(b.mid())),
                    reach: 7.0,
                    color: g.ink * 0.55 * (1.0 - 0.7 * b.cloak),
                });
            }
            // (Those behind one's back throw no shadow that is seen, either.)
            if far > SHOWN || (far > 5.0 && to.dot(ahead) < -0.2 * far) {
                continue;
            }
            let kind = first + b.kin;
            let light = glow.map_or([0.0; 4], |g| g.ink.extend(g.beat).to_array());
            let cloak = b.rock.extend(b.cloak).to_array();
            if b.genes.rare.swarm == 0 {
                let faces = self.made[b.kin].faces(&a.room.held(n));
                let one = Placed {
                    light,
                    cloak,
                    ..whole
                };
                herd.bodies.push((kind, faces, one));
            } else {
                let turn = a.turn.as_quat();
                let all = (a.room.colony(n).at.iter().enumerate())
                    .map(|(k, m)| Placed {
                        at: (out(m.at) - eye).as_vec3(),
                        turn: turn * m.turn,
                        own: ((k * 40_503) >> 5) as f32 % 997.0 / 997.0,
                        light,
                        cloak,
                        ..whole
                    })
                    .collect();
                herd.many.push((kind, all));
            }
        }
        self.gnats(a, herd, first + self.made.len(), eye, seen, &mut lamps);
        lamps
    }

    fn gnats(
        &self,
        a: &Awake,
        herd: &mut Herd,
        kind: usize,
        eye: DVec3,
        seen: Vec3,
        lamps: &mut Vec<SmallLamp>,
    ) {
        let bugs = &a.room.swarm.bugs;
        if bugs.is_empty() {
            return;
        }
        let out = |p: Vec3| a.from + a.turn * p.as_dvec3();
        let all = bugs
            .iter()
            .filter(|b| b.at.distance(seen) < SHOWN)
            .map(|b| {
                let ahead = b.way.normalize_or(Vec3::X);
                let turn = Quat::from_rotation_arc(Vec3::X, ahead);
                Placed {
                    at: (out(b.at) - eye).as_vec3(),
                    turn: a.turn.as_quat() * turn,
                    size: if b.kind == wickling::Kind::Worker {
                        1.0
                    } else {
                        3.0
                    },
                    cloak: [0.0; 4],
                    // (Its beat is in how bright it is.)
                    light: (b.burns * b.light * 9.0).extend(0.0).to_array(),
                    own: -1.0,
                    lure: 0.0,
                }
            })
            .collect();
        herd.many.push((kind, all));
        // The three that shine most on what one sees.
        let mut near: Vec<_> = bugs
            .iter()
            .map(|b| (b.light / (1.0 + b.at.distance_squared(seen)), b))
            .collect();
        near.sort_by(|p, q| q.0.total_cmp(&p.0));
        lamps.extend(near.iter().take(3).map(|(_, b)| SmallLamp {
            at: WorldPos(out(b.at)),
            reach: 4.0,
            color: b.burns * b.light * 0.30,
        }));
    }
}

/// One of those of the dark, with its painted skin and its lights.
fn dress(d: &Delver) -> Dressed {
    let painted = d.painted(tc_render::BEAST_SIDE as usize);
    let mut it = crate::wildlife::laid_on(&painted);
    for (on, c) in it.on.iter_mut().zip(&d.beast.triangles) {
        on.1 = d.glows[*c as usize];
    }
    if d.genes.rare.swarm > 0 {
        it.still = d.faces(&Pose::shown(
            &d.genes,
            0.0,
            0.0,
            0.0,
            &Waves::default(),
            0.0,
        ));
    }
    it
}

/// A Wickling: a finger's breadth of body with its lamp behind, and two wings.
fn gnat() -> Dressed {
    let side = tc_render::BEAST_SIDE as usize;
    // Its skin: brown on the one half, the wings' grey on the other.
    let skin = (0..side * side)
        .flat_map(|n| {
            if n % side < side / 2 {
                [96u8, 70, 44, 255]
            } else {
                [120, 116, 108, 255]
            }
        })
        .collect();
    let mut it = Dressed {
        skin,
        on: Vec::new(),
        still: Vec::new(),
    };
    let mut face = |t: [Vec3; 3], wing: bool, glow: f32| {
        let at = [if wing { 49_000 } else { 16_000 }, 30_000];
        for p in t {
            it.still.push((p * 0.010).to_array());
            it.on.push((at, [glow, 0.0, if wing { 0.8 } else { 0.0 }]));
        }
    };
    let ring = |x: f32, r: f32| -> [Vec3; 4] {
        std::array::from_fn(|k| {
            let a = std::f32::consts::FRAC_PI_2 * k as f32;
            Vec3::new(x, a.sin() * r, a.cos() * r)
        })
    };
    // Head, breast, waist, and the fat end that shines.
    let rings = [
        (0.55, 0.05),
        (0.32, 0.16),
        (0.02, 0.09),
        (-0.45, 0.20),
        (-0.80, 0.03),
    ];
    for (n, w) in rings.windows(2).enumerate() {
        let (p, q) = (ring(w[0].0, w[0].1), ring(w[1].0, w[1].1));
        let glow = f32::from(u8::from(n >= 2));
        for k in 0..4 {
            let l = (k + 1) % 4;
            face([p[k], q[k], p[l]], false, glow);
            face([p[l], q[k], q[l]], false, glow);
        }
    }
    for s in [-1.0f32, 1.0] {
        let root = Vec3::new(0.25, 0.14, 0.05 * s);
        let tip = Vec3::new(-0.35, 0.50, 0.95 * s);
        face([root, tip, Vec3::new(-0.55, 0.30, 0.45 * s)], true, 0.0);
    }
    it
}
