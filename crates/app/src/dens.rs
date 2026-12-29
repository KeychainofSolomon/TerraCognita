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
use tc_worldgen::beast::delver::life::{Cave as Room, Lies, Mark};
use tc_worldgen::beast::delver::pose::{Pose, Waves};
use tc_worldgen::beast::delver::{Country, Delver, Goes, Kin, hall::Hall, mushroom, wickling};
use tc_worldgen::caves::Cave;
use tc_worldgen::countries;
use tc_worldgen::gravity::Pull;
use tc_worldgen::vapour::Air;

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
    /// The hives that hang there, as faces, and the light each gives.
    hives: Vec<(Arc<Vec<[f32; 7]>>, SmallLamp)>,
    /// Up to when they have lived.
    lived: f64,
}

impl Awake {
    fn new(den: Den, pull: Pull, now: f64) -> Self {
        let cave = &den.cave;
        let local = |p: Vec3| den.at + DVec3::new(p.x.into(), (-p.z).into(), p.y.into());
        let here = country(den.country());
        // (Dry: its water stands far under its floor.)
        let level = den.level.map_or(-30.0, |l| l as f32);
        // (Each cave has a mouth of its own.)
        let seed = tc_worldgen::seed::mix(
            cave.origin.x.to_bits()
                ^ cave.origin.y.to_bits().rotate_left(21)
                ^ den.at.x.to_bits().rotate_left(43),
        );
        // (The stage is some 42 m by 30, and 11 high.)
        let wide = (den.half / 16.0).clamp(1.0, 2.4) as f32;
        let hall = Hall::of(here, seed, level, wide, |p| cave.air(local(p)).free as f32);
        let mut room = Room::peopled(hall, seed);
        room.pulls(pull);
        // In a small room there is not the food for large ones.
        let most = (0.16 * den.half as f32).max(0.35);
        room.bodies
            .retain(|b| b.genes.rare.swarm > 0 || b.genes.long < most);
        // Whoever found no place goes again: one in the rock, or one that holds on to
        // the end of the box that is known here as if that were a wall.
        for _ in 0..8 {
            room.step(STEP as f32);
        }
        let hall = &room.hall;
        let real = |p: Vec3| cave.air(local(p)).free as f32;
        (room.bodies).retain(|b| hall.off(b.mid()) > -0.3 && !false_wall(hall, &real, b.mid()));
        // And a narrow place feeds fewer of each: as many as on the stage live in a
        // room some thirty metres wide.
        let share = (den.half / 14.0).clamp(0.12, 1.0) as f32;
        let mut there = [0usize; Kin::ALL.len()];
        room.bodies.retain(|b| {
            there[b.kin] += 1;
            let feeds = (b.genes.way.together as f32 * share).ceil() as usize;
            there[b.kin] <= feeds.max(1)
        });
        for b in &mut room.bodies {
            b.whom = None;
        }
        let way = |p: Vec3| cave.world(local(p)) - cave.world(local(Vec3::ZERO));
        let turn = DQuat::from_mat3(&DMat3::from_cols(way(Vec3::X), way(Vec3::Y), way(Vec3::Z)));
        let (from, turn) = (cave.world(den.at), turn.normalize());
        let hives = (room.swarm.camps.iter())
            .filter_map(|c| Some((c, c.nest?)))
            .map(|(c, nest)| {
                let faces = wickling::comb(&nest, c.hive.ink, c.hive.id, |p| room.hall.near(p));
                let lamp = SmallLamp {
                    at: WorldPos(from + turn * (nest.at - Vec3::Y * nest.half * 1.8).as_dvec3()),
                    reach: 9.0,
                    color: c.hive.ink * 0.5,
                };
                (Arc::new(faces), lamp)
            })
            .collect();
        Self {
            from,
            turn,
            hives,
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

/// Whether what is taken for rock beside a place is only the end of what is known.
fn false_wall(hall: &Hall, real: &impl Fn(Vec3) -> f32, p: Vec3) -> bool {
    let off = hall.off(p);
    off < 1.0 && real(p) > off + 0.8
}

/// All of the dark that is awake, and the bodies they are drawn with.
pub struct Dens {
    made: Arc<Vec<Delver>>,
    awake: Option<Awake>,
    /// Whether their skins are laid out.
    dressed: bool,
}

/// How many kinds there are to dress: those of the dark, and the Wickling.
pub const KINDS: usize = Kin::ALL.len() + 1;

impl Default for Dens {
    fn default() -> Self {
        Self {
            made: Arc::new(Kin::ALL.map(|k| Delver::made(k.genes())).to_vec()),
            awake: None,
            dressed: false,
        }
    }
}

impl Dens {
    /// Their skins, which take seconds to paint: they are kept on disk, and until
    /// they are there nobody of the dark is shown. By this thread alone.
    pub fn dress(&mut self) -> Vec<Dressed> {
        self.dressed = true;
        skins(&self.made)
    }

    /// The same on a thread of its own, one after another, so that the game has
    /// all the others. Say `put_on` when they have come.
    pub fn dress_later(&self) -> std::sync::mpsc::Receiver<Vec<Dressed>> {
        let (tell, hear) = std::sync::mpsc::channel();
        let made = self.made.clone();
        std::thread::Builder::new()
            .name("skins".into())
            .spawn(move || {
                let _ = tell.send(skins(&made));
            })
            .expect("a thread for the skins");
        hear
    }

    pub fn put_on(&mut self) {
        self.dressed = true;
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

    /// The water in the air of the room.
    pub fn damp(&self) -> tc_render::Damp {
        let Some(a) = &self.awake else {
            return tc_render::Damp::default();
        };
        let country = a.room.hall.country;
        let (air, (water, rock)) = (country.air(), country.water_and_rock());
        // What rises from water has all it can hold.
        let rises = Air::new(water, 1.0).cloud(air);
        let comes = country.comes_in().map_or(0.0, |c| c.cloud(air));
        tc_render::Damp {
            dew: air.dew() - rock,
            over_water: rises,
            all_round: 0.35 * comes,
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
        let Some(a) = self.awake.as_ref().filter(|_| self.dressed) else {
            return lamps;
        };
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
            let cave = &a.den.cave;
            let real = |p: Vec3| cave.air(cave.local(out(p))).free as f32;
            if false_wall(&a.room.hall, &real, b.mid()) {
                continue;
            }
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
        for (faces, lamp) in &a.hives {
            if lamp.at.0.distance(eye) < 2.0 * f64::from(SHOWN) {
                lamps.push(*lamp);
                let lit = [1.0, 0.62, 0.22, 0.0];
                herd.dyed.push((
                    faces.clone(),
                    Placed {
                        light: lit,
                        ..whole
                    },
                ));
            }
        }
        // What grows on the shells of the great grazers, and their young on the floor.
        let near = |p: Vec3| p.distance(seen) < 0.7 * SHOWN;
        let bears = a
            .room
            .bodies
            .iter()
            .filter(|b| !b.garden.is_empty() && near(b.mid()));
        for b in bears {
            let mut out = Vec::new();
            mushroom::carried(&b.genes, &b.nodes(), &b.garden, &mut out);
            let corners = out.chunks_exact(7).map(|c| std::array::from_fn(|k| c[k]));
            herd.dyed.push((
                Arc::new(corners.collect()),
                Placed {
                    light: [0.5, 0.9, 0.8, 0.0],
                    ..whole
                },
            ));
        }
        let mut out: Vec<[f32; 7]> = Vec::new();
        for m in a.room.marks.iter().filter(|m| near(m.at)) {
            lies_there(m, &mut out);
        }
        if !out.is_empty() {
            let lit = [0.5, 0.9, 0.8, 0.0];
            herd.dyed.push((
                Arc::new(out),
                Placed {
                    light: lit,
                    ..whole
                },
            ));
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

/// What lies or sprouts on the rock, as faces.
fn lies_there(m: &Mark, out: &mut Vec<[f32; 7]>) {
    let mut face = |t: [Vec3; 3], ink: Vec3, glow: f32| {
        out.extend(t.map(|p| [p.x, p.y, p.z, ink.x, ink.y, ink.z, glow]));
    };
    let own = (m.at.x * 977.0) as i64 as u64;
    let ink = match m.what {
        Lies::Sprout => {
            let high = 0.05 + 0.24 * m.size;
            mushroom::draws(m.sort, m.at, m.up, high, own, &mut face);
            return;
        }
        Lies::Slime => Vec3::new(0.045, 0.100, 0.030),
        Lies::Guano => Vec3::new(0.150, 0.125, 0.085),
        Lies::Rest => Vec3::new(0.240, 0.185, 0.125),
    };
    // A low heap with an uneven rim.
    let (a, b) = m.up.any_orthonormal_pair();
    let wide = 0.03 + 0.15 * m.size;
    let rim: [Vec3; 7] = std::array::from_fn(|k| {
        let (s, c) = (k as f32 / 7.0 * std::f32::consts::TAU + own as f32).sin_cos();
        let r = wide * (0.75 + 0.5 * ((own >> (3 * k)) & 7) as f32 / 7.0);
        m.at + (a * c + b * s) * r - m.up * 0.01
    });
    let top = m.at + m.up * (0.012 + 0.22 * wide);
    for k in 0..7 {
        let tone = 0.8 + 0.06 * k as f32;
        face([rim[k], rim[(k + 1) % 7], top], ink * tone, 0.0);
    }
}

fn skins(made: &[Delver]) -> Vec<Dressed> {
    (made.iter().zip(Kin::ALL))
        .map(|(d, kin)| dress(d, &format!("skin-{kin:?}").to_lowercase()))
        .chain(std::iter::once_with(gnat))
        .collect()
}

/// Raise it when skins are painted otherwise and their genes do not tell.
const PAINTED: u32 = 2;

/// One of those of the dark, with its painted skin and its lights.
fn dress(d: &Delver, name: &str) -> Dressed {
    const DOTS: usize = (tc_render::BEAST_SIDE * tc_render::BEAST_SIDE) as usize;
    let corners = d.beast.triangles.len();
    // All that a skin hangs on.
    let head = format!("{PAINTED} {corners} {DOTS} {:?}", d.genes).into_bytes();
    let kept = tc_worldgen::rivers::kept_numbers(name, head, DOTS + 2 * corners, || {
        let it = crate::wildlife::laid_on(&d.painted(tc_render::BEAST_SIDE as usize), 1.45);
        // (Three bytes fit into a number without loss.)
        let dots = it
            .skin
            .chunks_exact(4)
            .map(|c| (u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2])) as f32);
        let on = it.on.iter().flat_map(|o| o.0.map(f32::from));
        dots.chain(on).collect()
    });
    let (dots, on) = kept.split_at(DOTS);
    let mut it = Dressed {
        skin: (dots.iter())
            .flat_map(|v| {
                let v = *v as u32;
                [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]
            })
            .collect(),
        on: on
            .chunks_exact(2)
            .map(|o| ([o[0] as u16, o[1] as u16], [0.0; 3]))
            .collect(),
        still: Vec::new(),
    };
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

#[cfg(test)]
mod tests {
    use super::*;
    use tc_worldgen::Planet;

    /// In rooms of a real cave there is somebody, nobody is in the rock, whoever
    /// swims is under water, and a flood takes them along.
    #[test]
    fn they_live_in_real_caves() {
        let planet = crate::config::Config::default().world();
        let mut seen = std::collections::HashSet::new();
        let cave = (0..60_000u32)
            .map(|k| {
                let y = 0.9 - 1.8 * f64::from(k) / 60_000.0;
                let (a, r) = (2.399_963 * f64::from(k), (1.0 - y * y).sqrt());
                Planet::cave_square(DVec3::new(r * a.sin(), y, r * a.cos()))
            })
            .filter(|id| seen.insert(*id))
            .filter_map(|id| planet.cave_in(id))
            .find(|c| c.halls.len() > 2 && c.halls.iter().any(|h| h.lake > 0.0))
            .expect("a great cave");
        let mut found = 0;
        let mut dens = Dens::default();
        let began = std::time::Instant::now();
        assert_eq!(dens.dress().len(), KINDS);
        println!("their skins take {:.1} s", began.elapsed().as_secs_f64());
        for h in cave.halls.iter().take(5) {
            let eye = cave.world(h.at + DVec3::Z * 1.7);
            let mut den = Den::next_to(&cave, eye).expect("a room");
            let began = std::time::Instant::now();
            dens.live(Some(&den), planet.pull(), 0.0, eye);
            let woken = began.elapsed().as_secs_f64() * 1000.0;
            assert!(den.room && den.at == h.at);
            for n in 0..300u32 {
                if n == 240 {
                    den.flood = Some(h.at.z + 2.5);
                }
                dens.live(Some(&den), planet.pull(), f64::from(n) / 30.0, eye);
            }
            let told = dens.told();
            println!(
                "a room {:.0} m wide, {:?}: {} there, woken in {woken:.0} ms; {:?}",
                2.0 * h.half,
                den.country(),
                told.len(),
                dens.damp()
            );
            for (kin, over, off) in &told {
                assert!(*off > -0.5, "{kin:?} is {off:.2} m in the rock");
                if kin.genes().way.goes == Goes::Water {
                    assert!(*over < 0.6, "{kin:?} swims {over:.2} m over the water");
                }
            }
            found += told.len();
            let mut herd = Herd::default();
            let ahead = eye.any_orthonormal_vector();
            dens.show(&mut herd, 0, eye, ahead);
            for (_, corners, p) in &herd.bodies {
                assert!(p.turn.is_normalized() && p.at.length() < 3.0 * h.half as f32 + 60.0);
                assert!(corners.iter().flatten().all(|c| c.is_finite()));
            }
        }
        assert!(found > 5, "{found} in five rooms");
    }
}
