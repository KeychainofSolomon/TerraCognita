//! Those that live in mounds, heaps, combs and nests, handed to the renderer.
//!
//! Who they are and what they do is `tc_worldgen::tenants`. Here somebody goes
//! ahead and looks for their homes, on a thread of its own, for that can take a
//! second where many trees must be looked through; and those that are near are put
//! into the picture, behind the beasts of the land (`wildlife.rs`).

use glam::{DVec3, Vec3};
use std::sync::mpsc::{Receiver, Sender, channel};
use tc_render::{Herd, Kind as Dressed, Placed};
use tc_worldgen::Planet;
use tc_worldgen::beast::{Beast, Shape};
use tc_worldgen::cube::PatchId;
use tc_worldgen::gravity::Pull;
use tc_worldgen::tenants::{Fowl, House, Nest, Now, Small, Wardrobe, bodies};

/// How many kinds of body there are, one after another among all that is drawn:
/// the small ones, then the birds.
pub const KINDS: usize = Small::ALL.len() + Fowl::ALL.len();

/// Metres within which each sort of home is looked for, and beyond which it is
/// forgotten.
const SMALL: f64 = 60.0;
const HIVES: f64 = 34.0;
const NESTS: f64 = 420.0;
const LAIRS: f64 = 7500.0;
const FORGETS: f64 = 1.35;
/// Metres that one goes before they are looked for anew.
const LOOKS_AGAIN: [f64; 4] = [14.0, 9.0, 110.0, 1500.0];
/// Dots of a picture's height that a bird must be tall to be drawn, and that a
/// picture is high seen a metre wide from a metre off: about a thousand.
const DOTS: f64 = 1.3;
const SHARP: f64 = 1000.0;

/// What was found, a little at a time.
enum Found {
    Small(Vec<House>),
    Nests(Vec<Nest>),
}

/// The homes about somebody, and those that live there.
pub struct Tenants {
    planet: Planet,
    small: Vec<House>,
    nests: Vec<Nest>,
    wear: Wardrobe,
    /// Patches whose trees have been looked through.
    trees: Vec<PatchId>,
    /// Where each sort was last looked for.
    looked: [Option<DVec3>; 4],
    scout: Option<(Sender<Errand>, Receiver<Found>)>,
}

/// What the scout is sent for, and what is known already.
enum Errand {
    Small(DVec3, Vec<u64>),
    Hives(Vec<PatchId>),
    Nests(DVec3, Vec<u64>),
    Lairs(DVec3, Vec<u64>),
}

impl Errand {
    fn runs(self, planet: &Planet, mut tell: impl FnMut(Found)) {
        match self {
            Self::Small(at, known) => {
                tell(Found::Small(
                    planet.small_houses(at, SMALL, &|id| known.contains(&id)),
                ));
            }
            Self::Hives(patches) => {
                for patch in patches {
                    tell(Found::Small(planet.hives_of(patch)));
                }
            }
            Self::Nests(at, known) => {
                tell(Found::Nests(
                    planet.nests_near(at, NESTS, &|id| known.contains(&id)),
                ));
            }
            Self::Lairs(at, known) => {
                for lair in planet.lairs_near(at, LAIRS) {
                    tell(Found::Nests(
                        planet.nests_near(lair, 6.0, &|id| known.contains(&id)),
                    ));
                }
            }
        }
    }
}

impl Tenants {
    /// `alone`: with a scout of its own, so that no picture waits. Without, all is
    /// there at once, for pictures and tests.
    pub fn new(planet: &Planet, alone: bool) -> Self {
        let scout = alone.then(|| {
            let (send, errands) = channel::<Errand>();
            let (tell, hear) = channel();
            let planet = planet.clone();
            std::thread::Builder::new()
                .name("homes".into())
                .spawn(move || {
                    while let Ok(errand) = errands.recv() {
                        let mut gone = false;
                        errand.runs(&planet, |f| gone |= tell.send(f).is_err());
                        if gone {
                            return;
                        }
                    }
                })
                .expect("a thread for the homes");
            (send, hear)
        });
        Self {
            planet: planet.clone(),
            small: Vec::new(),
            nests: Vec::new(),
            wear: Wardrobe::new(planet.pull()),
            trees: Vec::new(),
            looked: [None; 4],
            scout,
        }
    }

    /// Their skins, in the order in which they are told of in the picture.
    pub fn dress(pull: Pull) -> Vec<Dressed> {
        (Small::ALL.iter().map(|s| small(*s)))
            .chain(Fowl::ALL.iter().map(|f| fowl(*f, pull)))
            .collect()
    }

    fn takes(&mut self, found: Found) {
        match found {
            Found::Small(new) => {
                for house in new {
                    if self.small.iter().all(|h| h.id != house.id) {
                        self.small.push(house);
                    }
                }
            }
            Found::Nests(new) => {
                for nest in new {
                    if self.nests.iter().all(|n| n.id != nest.id) {
                        self.nests.push(nest);
                    }
                }
            }
        }
    }

    /// Sends the scout out, if one has gone far enough since the last time, and takes
    /// in what it has found.
    fn looks(&mut self, eye: DVec3) {
        if let Some((_, hear)) = &self.scout {
            let new: Vec<Found> = hear.try_iter().collect();
            for found in new {
                self.takes(found);
            }
        }
        let at = eye.normalize();
        let radius = self.planet.radius;
        for (k, again) in LOOKS_AGAIN.into_iter().enumerate() {
            let near = self.looked[k].is_some_and(|w| w.distance(at) * radius < again);
            if near {
                continue;
            }
            self.looked[k] = Some(at);
            let errand = match k {
                0 => Errand::Small(at, self.small.iter().map(|h| h.id).collect()),
                1 => {
                    let mut patches = self.planet.hive_patches(at, HIVES);
                    self.trees.retain(|t| patches.contains(t));
                    patches.retain(|p| !self.trees.contains(p));
                    self.trees.extend(&patches);
                    Errand::Hives(patches)
                }
                2 => Errand::Nests(at, self.nests.iter().map(|n| n.id).collect()),
                _ => Errand::Lairs(at, self.nests.iter().map(|n| n.id).collect()),
            };
            match &self.scout {
                Some((send, _)) => {
                    let _ = send.send(errand);
                }
                None => {
                    let mut all = Vec::new();
                    errand.runs(&self.planet, |f| all.push(f));
                    all.into_iter().for_each(|f| self.takes(f));
                }
            }
        }
        // What is far behind is let go.
        let far = |foot: DVec3, reach: f64| foot.distance(eye) > FORGETS * reach + 40.0;
        self.small.retain(|h| !far(h.foot, SMALL));
        self.nests
            .retain(|n| !far(n.foot, if n.of == Fowl::Roc { LAIRS } else { NESTS }));
    }

    /// Everything up to a moment, and all that is to be seen of it from there;
    /// `first` is the place of the first of their kinds.
    pub fn show(&mut self, herd: &mut Herd, first: usize, now: &Now, forward: DVec3) {
        self.looks(now.eye);
        let eye = now.eye;
        let mut many: Vec<Vec<Placed>> = vec![Vec::new(); Small::ALL.len()];
        for house in &mut self.small {
            house.members(now, &mut |m| {
                let which = Small::ALL.iter().position(|s| *s == m.of).unwrap_or(0);
                many[which].push(placed(m.at - eye, m.turn, m.size));
            });
        }
        for (which, all) in many.into_iter().enumerate() {
            if !all.is_empty() {
                herd.many.push((first + which, all));
            }
        }
        Nest::meet(&mut self.nests, now);
        for nest in &mut self.nests {
            // (Too small to be seen from there: it need not even be reckoned.)
            let wide = nest.of.span();
            let sees = wide * SHARP / DOTS;
            let off = (nest.foot.distance(eye) - nest.of.ranges()).max(0.0);
            if off > sees {
                continue;
            }
            nest.live(&self.planet, &mut self.wear, now);
            if nest.of == Fowl::Roc && nest.foot.distance(eye) < 150.0 {
                if let Some((at, turn, size)) = nest.egg_shown(&mut self.wear, now) {
                    let egg = Small::ALL.iter().position(|s| *s == Small::Egg);
                    let egg = first + egg.unwrap_or(0);
                    herd.many.push((egg, vec![placed(at - eye, turn, size)]));
                }
            }
            nest.shows(
                &mut self.wear,
                now,
                &|at: DVec3| {
                    let to = at - eye;
                    let far = to.length();
                    far < sees && (far < 3.0 * wide + 4.0 || to.dot(forward) > -0.1 * far)
                },
                &mut |s| {
                    let which = Fowl::ALL.iter().position(|f| *f == s.of).unwrap_or(0);
                    herd.bodies.push((
                        first + Small::ALL.len() + which,
                        s.faces,
                        placed(s.at - eye, s.turn, 1.0),
                    ));
                },
            );
        }
    }

    /// How many homes are known about here.
    pub fn many(&self) -> usize {
        self.small.len() + self.nests.len()
    }

    /// What there is to say of them.
    pub fn note(&self) -> String {
        let aloft: usize = self.nests.iter().map(Nest::aloft).sum();
        if self.small.is_empty() && self.nests.is_empty() {
            return String::new();
        }
        format!(
            "{} mounds, heaps and combs and {} nests near by, {aloft} birds aloft",
            self.small.len(),
            self.nests.len()
        )
    }
}

fn placed(at: DVec3, turn: glam::Quat, size: f32) -> Placed {
    Placed {
        at: at.as_vec3(),
        turn,
        size,
        cloak: [0.0; 4],
        light: [0.0; 4],
        own: -1.0,
        lure: 0.0,
    }
}

/// A bird with its painted skin.
fn fowl(of: Fowl, pull: Pull) -> Dressed {
    match of {
        Fowl::Bird(b) => crate::wildlife::laid_on(&Beast::fowl_skin(b, true, pull), 2.36),
        Fowl::Roc => {
            let beast = Shape::Roc.grown(true, pull);
            crate::wildlife::laid_on(&Shape::Roc.painted(&beast), 2.36)
        }
    }
}

/// A small one: each of its colours lies on a square of its skin, uneven as what
/// lives is.
fn small(of: Small) -> Dressed {
    const SQUARES: usize = 8;
    let side = tc_render::BEAST_SIDE as usize;
    let square = side / SQUARES;
    let faces = bodies::faces(of);
    let mut inks: Vec<Vec3> = Vec::new();
    let mut it = Dressed {
        skin: vec![255; side * side * 4],
        on: Vec::new(),
        still: Vec::new(),
    };
    for (n, face) in faces.iter().enumerate() {
        let which = inks.iter().position(|i| *i == face.ink).unwrap_or_else(|| {
            inks.push(face.ink);
            inks.len() - 1
        });
        let which = which.min(SQUARES * SQUARES - 1);
        let corner = [which % SQUARES, which / SQUARES].map(|v| v * square);
        for (k, p) in face.at.iter().enumerate() {
            it.still.push(p.to_array());
            // (Every face on a spot of its own.)
            let spot = [
                (n * 13 + k * 5) % (square - 8),
                (n * 29 + k * 7) % (square - 8),
            ];
            let on =
                [0, 1].map(|d| ((corner[d] + spot[d] + 4) as f32 / side as f32 * 65535.0) as u16);
            it.on.push((on, [0.0, 0.0, face.thin]));
        }
    }
    for y in 0..side {
        for x in 0..side {
            let which = y / square * SQUARES + x / square;
            let Some(ink) = inks.get(which) else { continue };
            let lot = tc_worldgen::seed::mix((y * side + x) as u64) % 1000;
            let v = *ink * (0.78 + 0.44 * lot as f32 / 1000.0) * 1.18;
            for (k, v) in v.to_array().into_iter().enumerate() {
                // (`fs_beast` takes the square of what it reads.)
                it.skin[4 * (y * side + x) + k] = (v.clamp(0.0, 1.0).sqrt() * 255.0) as u8;
            }
        }
    }
    it
}
