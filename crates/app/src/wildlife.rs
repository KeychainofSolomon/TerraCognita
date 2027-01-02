//! The beasts at large, handed to the renderer.
//!
//! What they are and do is reckoned in `tc_worldgen::beast::wild`, on a thread
//! of its own: while one picture is drawn the beasts of the next are put
//! where they will be. So the drawing never waits for them; at worst they are
//! a picture late.

use glam::{DQuat, DVec2, DVec3, Vec2, Vec3};
use std::sync::mpsc::{Receiver, Sender, channel};
use tc_render::{Herd, Kind as Dressed, Placed};
use tc_worldgen::Planet;
use tc_worldgen::beast::acts::Kind;
use tc_worldgen::beast::range::{Here, UNEASY};
use tc_worldgen::beast::wild::{Now, PATIENCE, Wild};
use tc_worldgen::beast::{Beast, Shape};

/// Metres: beyond that a beast is a dot or two, and not drawn.
const SHOWN: f64 = 260.0;
/// Which of all that is drawn is the first of their kinds: before them
/// stands the arch of the gate.
pub const FIRST: usize = crate::gates::ARCH + 1;
/// Seconds between two times that they think.
const THINKS: f64 = 1.0 / 15.0;
/// Metres round the gate's middle that its arch takes up.
const ARCH: f64 = 4.4;
/// Metres over the ground above which nobody is on foot.
const ON_FOOT: f64 = 4.0;
/// Metres over the ground from which on there is nothing to see of them.
pub const TOO_HIGH: f64 = 700.0;

/// What is asked of them for one picture.
#[derive(Clone)]
pub struct Asked {
    /// Seconds that have passed for them.
    pub at: f64,
    /// Of the day, from 0 to 24.
    pub hour: f32,
    /// The eye, from the middle of the world, and where it looks.
    pub eye: DVec3,
    pub forward: DVec3,
    /// Metres over the ground.
    pub high: f64,
    /// Metres a second.
    pub going: DVec3,
    pub wind: DVec3,
    /// Millimetres of rain that fall there in an hour now.
    pub rain: f64,
    /// Degrees that the air here is warmer now than over a whole year, by the
    /// season and the hour (`warmth::Moment::swing`). They live within a few
    /// kilometres, over which this hardly changes.
    pub warmer: f64,
    /// Of that, what the season alone makes.
    pub season: f64,
    /// Years that have gone, whole at each start of the northern spring.
    pub year: f64,
    /// The room of a cave that one is in or next to.
    pub den: Option<crate::dens::Den>,
}

/// What they have to show for it.
#[derive(Default)]
pub struct Told {
    pub herd: Herd,
    pub note: String,
    /// What light they make.
    pub lamps: Vec<tc_render::SmallLamp>,
    /// The air of the cave one is in.
    pub damp: tc_render::Damp,
    /// How many are alive in all they do, and how many are known.
    pub alive: usize,
    pub known: usize,
    /// Milliseconds: thinking, and taking their shape.
    pub thought: f32,
    pub shaped: f32,
}

/// The beasts themselves, and what is needed to show them.
pub struct Life {
    planet: Planet,
    pub wild: Wild,
    /// Those of the dark.
    pub dens: crate::dens::Dens,
    /// And those that live in what beasts built.
    pub tenants: crate::tenants::Tenants,
    beasts: Vec<Beast>,
    /// Where each of the living stands, kept until it has moved.
    stands: Vec<Ground>,
    thought: f64,
}

/// The ground under a beast.
#[derive(Clone, Copy, Debug)]
struct Ground {
    up: DVec3,
    high: f64,
    normal: DVec3,
}

/// A place where that kind lives, or any if none is told: the nearest of
/// some thousands that suits it and has some, and where the first of them is.
pub fn found(planet: &Planet, near: DVec3, kind: Option<Kind>) -> Option<(DVec3, Kind)> {
    const MANY: u32 = 6000;
    let mut all: Vec<DVec3> = (0..MANY)
        .map(|n| {
            let y = 1.0 - (2.0 * f64::from(n) + 1.0) / f64::from(MANY);
            let r = (1.0 - y * y).sqrt();
            let (s, c) = (f64::from(n) * 2.399_963_229_728_653).sin_cos();
            DVec3::new(r * c, y, r * s)
        })
        .collect();
    all.sort_by(|a, b| a.distance(near).total_cmp(&b.distance(near)));
    let suits = |h: &Here| match kind {
        Some(k) => k.thrives(h) > 0.75,
        None => Kind::WILD.iter().any(|k| k.thrives(h) > 0.75),
    };
    let land = |to: DVec3| here(planet, to, 0.0);
    let good = all.into_iter().filter(|w| {
        let h = land(*w);
        h.high > 5.0 && h.steep < 9.0 && suits(&h)
    });
    for way in good.take(40) {
        let mut wild = Wild::new(planet.radius, planet.seed, planet.pull());
        for n in 0..14 {
            wild.live(
                &Now {
                    at: f64::from(n) * 0.1,
                    hour: 12.0,
                    eye: way,
                    walks: None,
                    wind: Vec2::ZERO,
                },
                &land,
            );
        }
        let one = (wild.beings.iter())
            .filter(|b| kind.is_none_or(|k| k == b.kind))
            .min_by(|a, b| a.up.distance(way).total_cmp(&b.up.distance(way)));
        if let Some(b) = one {
            return Some((b.up, b.kind));
        }
    }
    None
}

/// What the land is like in a direction.
pub fn here(planet: &Planet, way: DVec3, warmer: f64) -> Here {
    let field = planet.height(way, 12.0);
    let high = field.value as f32;
    let steep = planet.normal(way, field).dot(way).clamp(-1.0, 1.0).acos();
    // The gate's stones are in the way as a crag would be.
    let gate = planet.gate().up;
    let steep = if way.distance_squared(gate) * planet.radius.powi(2) < ARCH * ARCH {
        std::f64::consts::FRAC_PI_2
    } else {
        steep
    };
    let c = planet.climate(way, high);
    Here {
        mean: c.warmth,
        warmth: c.warmth + warmer as f32,
        rain: c.rain,
        steep: steep.to_degrees() as f32,
        high,
    }
}

/// Its painted skin (`Shape::brush`).
fn dressed(kind: Kind, beast: &Beast) -> Dressed {
    laid_on(&Shape::Of(kind).painted(beast), 2.36)
}

/// A painted skin as the renderer takes it, so many times as bright.
pub(crate) fn laid_on(painted: &tc_worldgen::beast::Skin, bright: f32) -> Dressed {
    // All lie on squares of one size, a small one in the corner of its own.
    let all = tc_render::BEAST_SIDE as usize;
    let mut skin = vec![0u8; all * all * 4];
    for (n, dot) in painted.dots.iter().enumerate() {
        let to = 4 * ((n / painted.side) * all + n % painted.side);
        let v = (*dot * bright).clamp(Vec3::ZERO, Vec3::ONE).to_array();
        for (k, v) in v.into_iter().enumerate() {
            skin[to + k] = (v.powf(1.0 / 2.2) * 255.0) as u8;
        }
        skin[to + 3] = 255;
    }
    let on = |v: f32| (v / all as f32 * 65535.0) as u16;
    Dressed {
        skin,
        on: (painted.at.iter().flatten())
            .map(|q| ([on(q.x), on(q.y)], [0.0; 3]))
            .collect(),
        still: Vec::new(),
    }
}

/// Where among all that is drawn those of the dark begin: behind the beasts of the
/// land and those that live in mounds and nests.
const DARK: usize = FIRST + Kind::WILD.len() + crate::tenants::KINDS;

impl Life {
    /// Takes a second or two: the skins are painted.
    pub fn new(planet: &Planet) -> (Self, Vec<Dressed>) {
        Self::with(planet, false)
    }

    /// `scouts`: the homes of small ones are looked for on another thread, and are
    /// there when they are found.
    fn with(planet: &Planet, scouts: bool) -> (Self, Vec<Dressed>) {
        let beasts: Vec<Beast> = Kind::WILD.iter().map(|k| k.made(true)).collect();
        let mut kinds: Vec<Dressed> = Kind::WILD
            .iter()
            .zip(&beasts)
            .map(|(k, b)| dressed(*k, b))
            .collect();
        kinds.extend(crate::tenants::Tenants::dress(planet.pull()));
        let life = Self {
            wild: Wild::new(planet.radius, planet.seed, planet.pull()),
            planet: planet.clone(),
            dens: Default::default(),
            tenants: crate::tenants::Tenants::new(planet, scouts),
            beasts,
            stands: Vec::new(),
            thought: f64::MIN,
        };
        (life, kinds)
    }

    /// With those of the dark too, and all their skins at once.
    pub fn whole(planet: &Planet) -> (Self, Vec<Dressed>) {
        let (mut life, mut kinds) = Self::new(planet);
        kinds.extend(life.dens.dress());
        (life, kinds)
    }

    /// Everything up to a moment, and how it looks from there.
    pub fn tells(&mut self, asked: &Asked) -> Told {
        let began = std::time::Instant::now();
        let way = asked.eye.normalize();
        if asked.at - self.thought >= THINKS || asked.at < self.thought {
            self.thought = asked.at;
            let east = DVec3::Y.cross(way).normalize_or(DVec3::X);
            let north = way.cross(east);
            let level = |v: DVec3| DVec2::new(v.dot(east), v.dot(north)).as_vec2();
            let walks = asked.high < ON_FOOT && asked.going.length() < 14.0;
            let now = Now {
                at: asked.at,
                hour: asked.hour,
                eye: way,
                walks: walks.then(|| {
                    let looks = level(asked.forward).normalize_or(Vec2::Y);
                    (level(asked.going), looks)
                }),
                wind: level(asked.wind),
            };
            let planet = &self.planet;
            let land = |to: DVec3| here(planet, to, asked.warmer);
            // (Nobody up there is seen from deep in the ground.)
            if asked.high > -60.0 {
                self.wild.live(&now, &land);
                self.wild.learns(way, &|eye, reach| {
                    let mut near = planet.outcrops_near(eye, reach);
                    near.extend(planet.tall_near(eye, reach));
                    near.iter().flat_map(|o| o.rounds()).collect()
                });
            }
        }
        self.dens
            .live(asked.den.as_ref(), self.planet.pull(), asked.at, asked.eye);
        let thought = began.elapsed().as_secs_f32() * 1000.0;
        let mut herd = self.herd(asked);
        let lamps = self.dens.show(&mut herd, DARK, asked.eye, asked.forward);
        if asked.high > -8.0 {
            self.tenants.show(
                &mut herd,
                FIRST + Kind::WILD.len(),
                &tc_worldgen::tenants::Now {
                    at: asked.at,
                    hour: asked.hour.into(),
                    warmer: asked.warmer,
                    season: asked.season,
                    year: asked.year,
                    rain: asked.rain,
                    wind: asked.wind.length(),
                    eye: asked.eye,
                    walks: (asked.high < ON_FOOT && asked.going.length() < 14.0)
                        .then(|| asked.going.length()),
                },
                asked.forward,
            );
        }
        Told {
            herd,
            lamps,
            damp: self.dens.damp(),
            note: self.notes(way),
            alive: self.wild.alive(),
            known: self.wild.beings.len() + self.tenants.many(),
            thought,
            shaped: began.elapsed().as_secs_f32() * 1000.0 - thought,
        }
    }

    fn herd(&mut self, asked: &Asked) -> Herd {
        let mut herd = Herd {
            from: asked.eye,
            seconds: asked.at.rem_euclid(4096.0) as f32,
            ..Default::default()
        };
        let Some([east, up, south]) = self.wild.ways() else {
            return herd;
        };
        // (From under the ground nobody up there is seen.)
        if asked.high < -8.0 {
            return herd;
        }
        let radius = self.planet.radius;
        let nothing = Ground {
            up: DVec3::ZERO,
            high: 0.0,
            normal: up,
        };
        self.stands.resize(self.wild.alive(), nothing);
        let flat = DQuat::from_mat3(&glam::DMat3::from_cols(east, up, south));
        for k in 0..self.wild.alive() {
            // Whoever is behind one's back, or too far off, takes no shape.
            let mind = &self.wild.pen.minds[k];
            let place = mind.place(asked.at as f32);
            let way = self.wild.direction(place.ground());
            // Where the ground has not been asked for yet: as high as here.
            let known = self.stands[k].up != DVec3::ZERO;
            let level = asked.eye.length() - radius - asked.high;
            let high = if known { self.stands[k].high } else { level };
            let to = way * (radius + high) - asked.eye;
            let far = to.length();
            if far > SHOWN || (far > 6.0 && to.dot(asked.forward) < -0.1 * far) {
                continue;
            }
            // The ground is asked again when it has gone a hand's breadth.
            if self.stands[k].up.distance(way) * radius > 0.12 {
                let field = self.planet.height(way, 0.7);
                self.stands[k] = Ground {
                    up: way,
                    high: field.value,
                    normal: self.planet.normal(way, self.planet.height(way, 1.6)),
                };
            }
            let ground = self.stands[k];
            let which = Kind::WILD.iter().position(|w| *w == mind.kind);
            let Some(which) = which else { continue };
            let stood = self.wild.stands(k, asked.at, &self.beasts[which].corners);
            // Three corners to a face, as its skin is laid on.
            let faces = (self.beasts[which].triangles.iter())
                .map(|c| stood.corners[*c as usize])
                .collect();
            // On four feet it lies along the slope, on two hardly; and in
            // the air not at all.
            let share = match stood.kind {
                Kind::CrocLeaper | Kind::Cragwing | Kind::Condor => 0.35,
                _ => 0.85,
            };
            let share = share * f64::from((1.0 - stood.lift / 1.5).clamp(0.0, 1.0));
            let lies = ground.up.lerp(ground.normal, share).normalize();
            let turn = DQuat::from_rotation_arc(up, lies) * flat;
            let at = ground.up * (radius + ground.high) - asked.eye;
            herd.bodies.push((
                FIRST + which,
                faces,
                Placed {
                    at: at.as_vec3(),
                    turn: turn.as_quat().normalize(),
                    size: 1.0,
                    cloak: [0.0; 4],
                    light: [0.0; 4],
                    own: -1.0,
                    lure: 0.0,
                },
            ));
        }
        herd
    }

    /// Where the nearest of the living is.
    pub fn nearest(&self, eye: DVec3) -> Option<DVec3> {
        let minds = &self.wild.pen.minds;
        (0..self.wild.alive())
            .map(|k| {
                let place = minds[k].place(self.thought as f32);
                self.wild.direction(place.ground())
            })
            .min_by(|a, b| a.distance(eye).total_cmp(&b.distance(eye)))
    }

    fn notes(&self, eye: DVec3) -> String {
        let more = self.tenants.note();
        let first = self.note(eye);
        if more.is_empty() {
            first
        } else {
            format!("{first}. {more}")
        }
    }

    /// What there is to say of the nearest.
    fn note(&self, eye: DVec3) -> String {
        let Some((far, b)) = self.wild.told_of(eye) else {
            return "No beast near by".into();
        };
        let name = name(b.kind);
        let how = if b.goal.is_some() {
            format!("it has had enough ({}) and moves on", b.minds.told())
        } else if b.lacks > UNEASY {
            format!(
                "ill at ease, {}: moves on in {:.0} s",
                b.minds.told(),
                PATIENCE - b.uneasy
            )
        } else {
            "at ease".into()
        };
        format!("{name}, {far:.0} m away: {how}")
    }
}

pub fn name(kind: Kind) -> &'static str {
    match kind {
        Kind::BurrowLeopard => "Burrow leopard",
        Kind::CrocLeaper => "Croc leaper",
        Kind::Cragwing => "Cragwing",
        Kind::Rollback => "Rollback",
        Kind::Condor => "Condor",
        Kind::BogHorse => "Bog horse",
        Kind::Silverleap => "Silverleap",
        _ => "Somebody",
    }
}

enum Said {
    Skins(Vec<Dressed>),
    /// Those of the dark, which go behind the others.
    More(Vec<Dressed>),
    Picture(Box<Told>),
}

/// The thread they live on, as the program sees it.
pub struct Wildlife {
    ask: Sender<Asked>,
    hear: Receiver<Said>,
    /// A picture has been asked for and not come yet.
    owed: bool,
    dressed: bool,
    /// Those of the land, until the others have come.
    skins: Vec<Dressed>,
    pub last: Told,
}

impl Wildlife {
    pub fn new(planet: &Planet) -> Self {
        let (ask, asked) = channel::<Asked>();
        let (say, hear) = channel();
        let planet = planet.clone();
        let live = move || {
            let (mut life, kinds) = Life::with(&planet, true);
            if say.send(Said::Skins(kinds)).is_err() {
                return;
            }
            let mut more = Some(life.dens.dress_later());
            while let Ok(asked) = asked.recv() {
                if let Some(Ok(skins)) = more.as_ref().map(|m| m.try_recv()) {
                    more = None;
                    if say.send(Said::More(skins)).is_err() {
                        return;
                    }
                    life.dens.put_on();
                }
                let told = Box::new(life.tells(&asked));
                if say.send(Said::Picture(told)).is_err() {
                    return;
                }
            }
        };
        std::thread::Builder::new()
            .name("beasts".into())
            .spawn(live)
            .expect("a thread for the beasts");
        Self {
            ask,
            hear,
            owed: false,
            dressed: false,
            skins: Vec::new(),
            last: Told::default(),
        }
    }

    /// Takes what is ready and asks for the next. The skins come first: those of
    /// the land, and all once those of the dark are painted; whether there is a
    /// new picture is told.
    pub fn turn(&mut self, asked: Asked) -> (Option<Vec<Dressed>>, bool) {
        let (mut skins, mut new) = (None, false);
        while let Ok(said) = self.hear.try_recv() {
            match said {
                Said::Skins(kinds) => {
                    self.skins = kinds;
                    skins = Some(self.skins.clone());
                    self.dressed = true;
                }
                Said::More(kinds) => {
                    let mut all = std::mem::take(&mut self.skins);
                    all.extend(kinds);
                    skins = Some(all);
                }
                Said::Picture(told) => {
                    self.last = *told;
                    self.owed = false;
                    new = true;
                }
            }
        }
        if self.dressed && !self.owed && self.ask.send(asked).is_ok() {
            self.owed = true;
        }
        (skins, new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Somewhere on the real world: there are some, they stand on the
    /// ground, and what it costs is printed.
    #[test]
    fn they_live_on_the_real_ground() {
        let config = crate::config::Config::default();
        let planet = config.world();
        let (mut life, kinds) = Life::new(&planet);
        assert_eq!(kinds.len(), Kind::WILD.len() + crate::tenants::KINDS);
        // The first gentle land that suits somebody.
        let mut good = (0..4000).map(|n| {
            let y = 0.9 - 1.8 * f64::from(n) / 4000.0;
            let a = f64::from(n) * 2.399_963;
            let r = (1.0 - y * y).sqrt();
            DVec3::new(a.cos() * r, y, a.sin() * r)
        });
        let suits = |w: &DVec3| {
            let h = here(&planet, *w, 0.0);
            h.high > 20.0 && h.steep < 8.0 && Kind::WILD.iter().any(|k| k.thrives(&h) > 0.8)
        };
        let way = good.find(suits).expect("some land");
        let eye = way * (planet.radius + planet.height(way, 0.7).value + 1.7);
        let (mut thought, mut shaped, mut worst, mut seen) = (0.0, 0.0, 0.0f32, 0);
        let pictures = 900;
        for n in 0..pictures {
            let told = life.tells(&Asked {
                at: f64::from(n) / 30.0,
                hour: 12.0,
                eye,
                // Ahead and back by turns.
                forward: way.any_orthonormal_vector() * f64::from(1 - 2 * (n % 2)),
                high: 1.7,
                going: DVec3::ZERO,
                wind: way.any_orthonormal_vector() * 3.0,
                warmer: 0.0,
                season: 0.0,
                year: 0.5,
                rain: 0.0,
                den: None,
            });
            thought += told.thought;
            shaped += told.shaped;
            worst = worst.max(told.thought + told.shaped);
            seen = seen.max(told.herd.bodies.len());
            for (_, corners, placed) in &told.herd.bodies {
                let low = corners.iter().map(|c| c[1]).fold(f32::MAX, f32::min);
                assert!(low > -1.2, "sunk by {low}");
                assert!(placed.at.is_finite() && placed.turn.is_normalized());
            }
        }
        let each = 1.0 / pictures as f32;
        println!(
            "{} alive, {seen} seen at once; thinking {:.2} ms, shapes {:.2} ms a picture, at worst {worst:.1}; {}",
            life.wild.alive(),
            thought * each,
            shaped * each,
            life.note(way),
        );
        assert!(life.wild.alive() > 0 && seen > 0);
    }
}
