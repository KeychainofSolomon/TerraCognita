//! A piece of sea with the designed fish in it, for a page to show. Built for
//! the browser like `pen.rs`: `cargo build --release --example sea --target
//! wasm32-unknown-unknown`. It paints them itself, for young ones cannot be
//! painted beforehand.

use glam::{Quat, Vec3};
use std::sync::Mutex;
use tc_worldgen::beast::fish::life::{BLEEDS, Mood, Sea};
use tc_worldgen::beast::fish::{
    Able, DEPTHS, Fish, Genes, Habit, Hybrid, Motion, Stock, Zone, spouts,
};
use tc_worldgen::beast::yard::daylight;
use tc_worldgen::beast::{Hide, smooth};
use tc_worldgen::gravity::Pull;

struct Shown {
    sea: Sea,
    /// Every kind there is a body of: those made, the hybrids, and the young.
    kinds: Vec<Fish>,
    /// Which breed of the sea is of which kind.
    of: Vec<usize>,
    /// What came of whom, for the young last made.
    shares: Vec<(&'static str, f32)>,
    places: Vec<f32>,
    bytes: Vec<u8>,
    marks: Vec<u16>,
    glows: Vec<f32>,
    faces: Vec<u32>,
    /// One by itself: how far it is in its beat.
    phase: f32,
    spouts: f32,
    wound: [f32; 4],
    bends: [f32; 2],
    /// How long the one by itself is dying, if it is.
    dying: f32,
}

impl Shown {
    /// Puts down where the corners of a kind are, held so, there.
    fn puts(&mut self, k: usize, held: &Motion, at: Vec3, turn: Quat) -> *const f32 {
        let fish = &self.kinds[k];
        let bent = fish.bent(held);
        self.wound = fish.stump(held).map_or([0.0; 4], |(p, half)| {
            let p = at + turn * p;
            [p.x, p.y, p.z, half]
        });
        self.places.clear();
        let places = bent.iter().flat_map(|p| (at + turn * *p).to_array());
        self.places.extend(places);
        self.places.as_ptr()
    }
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut Shown) -> T) -> T {
    let mut shown = SHOWN.lock().expect("one page");
    f(shown.get_or_insert_with(|| {
        let wild = Stock::ALL.map(Stock::genes);
        let kinds = wild.into_iter().chain(Hybrid::ALL.map(Hybrid::genes));
        Shown {
            sea: Sea::new(1),
            kinds: kinds.map(Fish::made).collect(),
            of: Vec::new(),
            shares: Vec::new(),
            places: Vec::new(),
            bytes: Vec::new(),
            marks: Vec::new(),
            glows: Vec::new(),
            faces: Vec::new(),
            phase: 0.0,
            spouts: 0.0,
            wound: [0.0; 4],
            bends: [0.0; 2],
            dying: -1.0,
        }
    }))
}

/// How many of each kind there are to begin with.
const MANY: [usize; Stock::ALL.len() + Hybrid::ALL.len()] = [
    // The first twelve.
    1, 7, 2, 2, 5, 4, 2, 34, 2, 1, 1, 1, // Of dead seas.
    1, 2, 1, 1, 2, 1, 1, 4, 4, 1, // Of this one.
    3, 1, 1, 4, 2, 1, 2, 1, 1, 6, 4, 1, 3, 1, 1, 4, // Of rivers.
    1, 1, 5, 10, // Of the climates: ice,
    1, 4, 14, 3, 1, // cold,
    2, 2, 6, 22, 3, 1, // mild,
    3, 3, 2, 7, // warm,
    4, 4, 1, 3, // and tropical.
    2, 3, 5, 2, 5, 1, // Hybrids.
    22, 5, 3, 6, 1, 1, 3, 3, 1, 1, 1, 1, 1, // Those across.
    4, 3, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, // And those of the climates.
    1, 3, 3, 2, 2, 3, 2, 2, 6, 2, 2, 1, 1, // And the children of hybrids.
    34, 2, 1, 3, 2, 1, 1, 3, 1, 4,
];

/// Which pool a kind is in: the first twelve, dead seas, this one, rivers,
/// hybrids, those of the climates, or children of hybrids.
#[unsafe(no_mangle)]
pub extern "C" fn pool(k: u32) -> u32 {
    match k as usize {
        k if k >= Stock::ALL.len() => {
            let child = Hybrid::ALL[(k - Stock::ALL.len()).min(Hybrid::ALL.len() - 1)];
            if child.parents().is_some() { 6 } else { 4 }
        }
        k if Stock::ALL[k].sweet() => 3,
        0..12 => 0,
        12..22 => 1,
        22..42 => 2,
        _ => 5,
    }
}

/// How well a kind can live in a climate, 0 to 1: `Zone::ALL`, from the pole.
#[unsafe(no_mangle)]
pub extern "C" fn lives_in(k: u32, zone: u32) -> f32 {
    with(|s| {
        let way = &s.kinds[k as usize].genes.way;
        Zone::ALL
            .get(zone as usize)
            .map_or(1.0, |z| way.lives_under(z.top()))
    })
}

/// How warm it is in this sea at a height, in degrees.
#[unsafe(no_mangle)]
pub extern "C" fn warmth(y: f32) -> f32 {
    with(|s| s.sea.water.warmth(y).unwrap_or(15.0))
}

#[unsafe(no_mangle)]
pub extern "C" fn grove(n: u32, part: u32) -> f32 {
    with(|s| {
        let grove = s.sea.water.groves.get(n as usize);
        grove.map_or(
            0.0,
            |(at, half)| if part < 3 { at[part as usize] } else { *half },
        )
    })
}

/// A new sea of a climate, with those of every pool that has its bit set and
/// that can live there. In no climate (5 or more) all can.
#[unsafe(no_mangle)]
pub extern "C" fn begin(seed: u32, pools: u32, zone: u32, hour: f32) {
    with(|s| {
        let pull = s.sea.water.pull;
        s.sea = Sea::new(u64::from(seed));
        s.sea.water.pull = pull;
        s.sea.hour = hour;
        s.sea.water.top = Zone::ALL.get(zone as usize).map(|z| z.top());
        s.of.clear();
        for (k, many) in MANY.iter().enumerate() {
            let way = s.kinds[k].genes.way;
            let lives = s.sea.water.top.is_none_or(|t| way.lives_under(t) > 0.35);
            if lives && pools >> pool(k as u32) & 1 > 0 {
                s.sea.add(s.kinds[k].genes, *many);
                s.of.push(k);
            }
        }
    });
}

/// A sea with nobody in it but one hunter and what it is to hunt. 0 if it
/// cannot eat that.
#[unsafe(no_mangle)]
pub extern "C" fn duel(seed: u32, a: u32, b: u32, hour: f32) -> u32 {
    with(|s| {
        let pull = s.sea.water.pull;
        s.sea = Sea::new(u64::from(seed));
        s.sea.water.pull = pull;
        s.sea.water.rocks.clear();
        s.of = vec![a as usize, b as usize];
        let many = (s.kinds[b as usize].genes.way.shoals as usize).clamp(1, 24);
        s.sea.hour = hour;
        s.sea.add(s.kinds[a as usize].genes, 1);
        s.sea.add(s.kinds[b as usize].genes, many);
        u32::from(s.sea.sets_on())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn live(seconds: f32, hour: f32) {
    with(|s| {
        s.sea.hour = hour;
        s.sea.lives(seconds);
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn pull(to: f32) {
    with(|s| s.sea.water.pull = Pull(f64::from(to)));
}

#[unsafe(no_mangle)]
pub extern "C" fn many() -> u32 {
    with(|s| s.sea.fish.len() as u32)
}

/// Of a fish in the sea: its kind; where it is; what it is about and with
/// whom; its speed; how hard it was struck.
#[unsafe(no_mangle)]
pub extern "C" fn fish_of(n: u32, part: u32) -> f32 {
    with(|s| {
        let f = &s.sea.fish[n as usize];
        let (mood, whom) = match f.mood {
            Mood::Calm => (0, usize::MAX),
            Mood::Drowsy => (1, usize::MAX),
            Mood::Hunts(k) => (2, k),
            Mood::Flees(k) => (3, k),
            Mood::Feeds => (4, usize::MAX),
            Mood::Waits => (5, usize::MAX),
            Mood::Stunned => (6, usize::MAX),
            Mood::Held(k) => (7, k),
            Mood::Dying => (8, usize::MAX),
            Mood::Dead => (9, usize::MAX),
            Mood::Gone => (10, usize::MAX),
            Mood::Rivals(k) => (11, k),
            Mood::Acts(_) => (0, usize::MAX),
        };
        match part {
            0 => s.of[f.breed] as f32,
            1 => f.at.x,
            2 => f.at.y,
            3 => f.at.z,
            4 => mood as f32,
            5 if whom == usize::MAX => -1.0,
            5 => whom as f32,
            6 => f.going.length(),
            8 => s.sea.pale(n as usize),
            9 => f.harm,
            10 => f.stage as u8 as f32,
            12 => f.mind.hid,
            14 => s.sea.flash(n as usize),
            // Which of its habits it is at, if at any.
            13 => match f.mood {
                Mood::Acts(h) => h as usize as f32,
                _ => -1.0,
            },
            11 => s.sea.schools[f.breed].shape as u8 as f32,
            _ => f.struck,
        }
    })
}

/// Kills one, to see how it dies.
#[unsafe(no_mangle)]
pub extern "C" fn kill(n: u32) {
    with(|s| s.sea.dies(n as usize));
}

#[unsafe(no_mangle)]
pub extern "C" fn bits() -> u32 {
    with(|s| s.sea.bits.len() as u32)
}

/// Of a half: its kind, and where it is.
#[unsafe(no_mangle)]
pub extern "C" fn bit(n: u32, part: u32) -> f32 {
    with(|s| {
        let b = &s.sea.bits[n as usize];
        if part == 0 {
            s.of[b.breed] as f32
        } else {
            b.at[part as usize - 1]
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn half(n: u32) -> *const f32 {
    with(|s| {
        let b = s.sea.bits[n as usize];
        let held = s.sea.half(n as usize);
        s.puts(s.of[b.breed], &held, b.at, b.turn)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn bloods() -> u32 {
    with(|s| s.sea.blood.len() as u32)
}

/// Of a cloud of blood: where, how much, and how old against how old it gets.
#[unsafe(no_mangle)]
pub extern "C" fn blood(n: u32, part: u32) -> f32 {
    with(|s| {
        let b = &s.sea.blood[n as usize];
        match part {
            3 => b.much,
            4 => b.age / BLEEDS,
            _ => b.at[part as usize],
        }
    })
}

/// Where the wound of the last one shown is, and half how wide.
#[unsafe(no_mangle)]
pub extern "C" fn wound(part: u32) -> f32 {
    with(|s| s.wound[part as usize])
}

/// How hard one in the sea blows water now, and which way that goes.
#[unsafe(no_mangle)]
pub extern "C" fn jet(n: u32, part: u32) -> f32 {
    with(|s| {
        let (much, to) = s.sea.jet(n as usize);
        if part == 0 {
            much
        } else {
            to[part as usize - 1]
        }
    })
}

/// And the one by itself.
#[unsafe(no_mangle)]
pub extern "C" fn blows() -> f32 {
    with(|s| s.spouts)
}

#[unsafe(no_mangle)]
pub extern "C" fn feed(x: f32, y: f32, z: f32) {
    with(|s| s.sea.feed(Vec3::new(x, y, z)));
}

#[unsafe(no_mangle)]
pub extern "C" fn crumbs() -> u32 {
    with(|s| s.sea.crumbs.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn crumb(n: u32, part: u32) -> f32 {
    with(|s| s.sea.crumbs[n as usize].at[part as usize])
}

#[unsafe(no_mangle)]
pub extern "C" fn poke(n: u32, x: f32, y: f32, z: f32) {
    with(|s| {
        let k = n as usize;
        let at = s.sea.fish[k].at;
        let mass = s.sea.breeds[s.sea.fish[k].breed].able.mass;
        let much = mass * 0.9 + 2.0 * mass.min(30.0) / 30.0;
        s.sea.poke(k, at, Vec3::new(x, y, z) * much);
    });
}

/// Where somebody looks from, so that who is curious can come and see.
#[unsafe(no_mangle)]
pub extern "C" fn looks(x: f32, y: f32, z: f32) {
    with(|s| s.sea.eye = Some(Vec3::new(x, y, z)));
}

#[unsafe(no_mangle)]
pub extern "C" fn puffs() -> u32 {
    with(|s| s.sea.puffs.len() as u32)
}

/// Of a cloud in the water: where, what of, how wide it is now, and how old
/// against how old it gets.
#[unsafe(no_mangle)]
pub extern "C" fn puff(n: u32, part: u32) -> f32 {
    with(|s| {
        let p = &s.sea.puffs[n as usize];
        let t = p.age / p.lasts;
        match part {
            3 => p.what as u8 as f32,
            4 => p.wide * (0.35 + 0.65 * t.sqrt()),
            5 => t,
            _ => p.at[part as usize],
        }
    })
}

/// Where one guards its home, if it does: a place, and which way is up from
/// there; and then whether it does.
#[unsafe(no_mangle)]
pub extern "C" fn home(n: u32, part: u32) -> f32 {
    with(|s| {
        let f = &s.sea.fish[n as usize];
        let guards = s.sea.breeds[f.breed].genes.habits.has(Habit::Guards);
        match f.mind.home.filter(|_| guards) {
            None => 0.0,
            Some((at, _)) if part < 3 => at[part as usize],
            Some((_, out)) if part < 6 => out[part as usize - 3],
            Some(_) => 1.0,
        }
    })
}

/// How keen a kind is on a habit.
#[unsafe(no_mangle)]
pub extern "C" fn habit(k: u32, which: u32) -> f32 {
    with(|s| {
        let g = &s.kinds[k as usize].genes;
        Habit::ALL
            .get(which as usize)
            .map_or(0.0, |h| g.habits.keen(*h))
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn ground(x: f32, z: f32) -> f32 {
    with(|s| s.sea.water.ground(x, z))
}

/// How far this sea reaches, and how many metres of depth one stands for.
#[unsafe(no_mangle)]
pub extern "C" fn reach() -> f32 {
    with(|s| s.sea.water.reach)
}

#[unsafe(no_mangle)]
pub extern "C" fn depths() -> f32 {
    DEPTHS
}

#[unsafe(no_mangle)]
pub extern "C" fn rock(n: u32, part: u32) -> f32 {
    with(|s| {
        let rock = s.sea.water.rocks.get(n as usize);
        rock.map_or(
            0.0,
            |(at, half)| if part < 3 { at[part as usize] } else { *half },
        )
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn day(hour: f32) -> f32 {
    daylight(hour)
}

#[unsafe(no_mangle)]
pub extern "C" fn kinds() -> u32 {
    with(|s| s.kinds.len() as u32)
}

/// What a kind is: its length, its mass, how fast all day and in a burst,
/// how high it leaps, how far its mouth opens, how many are together, and its
/// light: colour, beat, ebb, run, and how large its lamp is; and what a page wants to know besides.
#[unsafe(no_mangle)]
pub extern "C" fn kind(n: u32, part: u32) -> f32 {
    with(|s| {
        let g = &s.kinds[n as usize].genes;
        let able = Able::of(g);
        let pull = s.sea.water.pull.get() as f32;
        let light = |f: fn(&tc_worldgen::beast::fish::Glow) -> f32| g.glow.as_ref().map_or(0.0, f);
        match part {
            0 => g.long * (1.0 + g.tail.long + g.rare.arms + g.rare.bill + 0.5 * g.rare.claws),
            1 => able.mass,
            2 => able.cruise,
            3 => able.burst,
            4 => able.leaps(pull),
            5 => able.gape,
            6 => g.way.shoals,
            7 => light(|l| l.ink.x),
            8 => light(|l| l.ink.y),
            9 => light(|l| l.ink.z),
            10 => light(|l| l.beat),
            11 => light(|l| l.ebbs),
            12 => light(|l| l.runs),
            13 => light(|l| l.lamp),
            14 => g.coat.gloss,
            15 => f32::from(u8::from(able.taxis().powi(2) > able.glides(pull))),
            16 => g.long,
            17 => g.way.hunts,
            18 => g.way.hours as u8 as f32,
            20 => g.rare.arms,
            22 => g.way.sinks,
            23 => able.kills as u8 as f32,
            21 => s.kinds[n as usize].spout.map_or(-1.0, |c| c as f32),
            24 => g.way.day[0],
            25 => g.way.day[1],
            26 => g.way.night[0],
            27 => g.way.night[1],
            28 => g.way.floor,
            29 => able.bite,
            30 => able.holds,
            31 => g.way.warmth[1] - 0.5,
            32 => g.way.warmth[2] + 0.5,
            33 => g.way.place as u8 as f32,
            _ => 0.0,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn corners(k: u32) -> u32 {
    with(|s| s.kinds[k as usize].beast.corners.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn faces(k: u32) -> u32 {
    with(|s| s.kinds[k as usize].beast.triangles.len() as u32 / 3)
}

/// Which corners its faces have.
#[unsafe(no_mangle)]
pub extern "C" fn triangles(k: u32) -> *const u32 {
    with(|s| {
        s.faces.clone_from(&s.kinds[k as usize].beast.triangles);
        s.faces.as_ptr()
    })
}

/// For every corner how much light it gives and when, and whether it is of a
/// fin, through which light falls.
#[unsafe(no_mangle)]
pub extern "C" fn glows(k: u32) -> *const f32 {
    with(|s| {
        let fish = &s.kinds[k as usize];
        s.glows.clear();
        for (g, c) in fish.glows.iter().zip(&fish.beast.corners) {
            let thin = f32::from(u8::from(c.hide == Hide::Ray));
            s.glows.extend([g[0], g[1], thin]);
        }
        s.glows.as_ptr()
    })
}

/// Paints a kind on a square of so many dots, and returns that, as a screen
/// shows it. After it, `marks` says where on that the corners of its faces
/// lie.
#[unsafe(no_mangle)]
pub extern "C" fn paint(k: u32, side: u32) -> *const u8 {
    with(|s| {
        let skin = s.kinds[k as usize].painted(side as usize);
        s.bytes.clear();
        for dot in &skin.dots {
            let v = (*dot * 2.36).clamp(Vec3::ZERO, Vec3::ONE);
            let v = v.to_array().map(|v| (v.powf(1.0 / 2.2) * 255.0) as u8);
            s.bytes.extend(v);
        }
        s.marks.clear();
        for q in skin.at.iter().flatten() {
            let to = |v: f32| (v / skin.side as f32 * 65535.0) as u16;
            s.marks.extend([to(q.x), to(q.y)]);
        }
        s.bytes.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn marks() -> *const u16 {
    with(|s| s.marks.as_ptr())
}

/// Where the corners of one in the sea are now.
#[unsafe(no_mangle)]
pub extern "C" fn shape(n: u32) -> *const f32 {
    with(|s| {
        let k = n as usize;
        let f = &s.sea.fish[k];
        let held = s.sea.held(k);
        let (at, turn) = (f.at, f.turn());
        let kind = s.of[f.breed];
        let scar = s.sea.scar(k);
        let (f_whole, raw) = (f.taken <= 0.0, s.sea.is_raw(k));
        let shown = s.puts(kind, &held, at, turn);
        // Skin has closed over where a tail came off.
        if f_whole && !raw {
            s.wound = [0.0; 4];
        }
        if let Some((p, half)) = scar.filter(|_| held.part == 0) {
            s.wound = [p.x, p.y, p.z, half];
        }
        shown
    })
}

/// The one by itself dies, for so many seconds now; or lives, below 0.
#[unsafe(no_mangle)]
pub extern "C" fn dying(seconds: f32) {
    with(|s| s.dying = seconds);
}

/// And of a kind by itself, as one goes along with it: how hard it swims,
/// how it turns, and how far its mouth, its ball or its arms are open. All
/// are shown as one metre long.
#[unsafe(no_mangle)]
pub extern "C" fn alone(
    k: u32,
    time: f32,
    dt: f32,
    hard: f32,
    curve: f32,
    open: f32,
    puff: f32,
) -> *const f32 {
    with(|s| {
        if s.dying >= 0.0 {
            // It goes over, and then up or down.
            let g = s.kinds[k as usize].genes;
            let t = s.dying;
            let mut m = Motion::dies(&g, t, 0.7, time);
            let over = smooth(0.5, 3.5, t)
                * if g.way.sinks > 0.003 {
                    1.32
                } else {
                    std::f32::consts::PI
                };
            let hangs = smooth(0.5, 4.0, t) * if g.way.sinks > 0.003 { -0.35 } else { 0.15 };
            let turn = Quat::from_rotation_z(hangs) * Quat::from_rotation_x(over);
            m.down = turn.inverse() * Vec3::NEG_Y;
            let kick = 0.12 * Motion::cramps(t, 0.7) * (t * 5.0).sin();
            s.puts(k as usize, &m, Vec3::ZERO, turn);
            for p in s.places.chunks_mut(3) {
                p[0] = p[0] / g.long + kick;
                p[1] /= g.long;
                p[2] /= g.long;
            }
            s.wound = [0.0; 4];
            return s.places.as_ptr();
        }
        let fish = &s.kinds[k as usize];
        let g = &fish.genes;
        let able = Able::of(g);
        let speed = hard * able.burst;
        let beat = if g.way.jets > 0.5 {
            able.strokes(hard, g.long)
        } else {
            able.beat(speed, g.long).max(2.2)
        };
        s.phase += beat * dt;
        // The bend begins at the head, and the tail comes after.
        s.bends[0] += (curve - s.bends[0]) * (1.0 - (-7.0 * dt).exp());
        s.bends[1] += (s.bends[0] - s.bends[1]) * (1.0 - (-3.5 * dt).exp());
        let mut m = Motion::swims(g, &able, speed, s.bends[0], s.phase, time);
        m.after = s.bends[1];
        m.jaw = m.jaw.max(open);
        m.shot = open;
        m.apart += 0.5 * open * f32::from(u8::from(g.rare.arms > 0.0));
        // It turns its funnel round to go for something.
        m.aims = 1.0 - 2.0 * open;
        m.puff = puff;
        let turn = Quat::from_rotation_x(g.way.tips - 0.25 * m.curve);
        let bent = fish.bent(&m);
        let long = g.long;
        // One goes along with it as fast as it goes on the whole; so a squid
        // darts ahead at each thrust, and falls back while it fills.
        let u = (s.phase / std::f32::consts::TAU).rem_euclid(1.0);
        let ahead = if u < 0.30 { u / 0.30 } else { (1.0 - u) / 0.70 };
        let ahead = ahead * ahead * (3.0 - 2.0 * ahead) - 0.5;
        let darts = if g.way.jets > 0.5 {
            0.10 + 0.32 * hard
        } else {
            0.0
        };
        s.spouts = if g.way.jets > 0.5 {
            spouts(s.phase) / 6.0 * (0.3 + 0.7 * hard)
        } else {
            0.0
        };
        let off = Vec3::X * -ahead * darts * m.aims;
        s.places.clear();
        s.places.extend(
            bent.iter()
                .flat_map(|p| (turn * *p / long + off).to_array()),
        );
        s.places.as_ptr()
    })
}

/// A young one of two kinds, moved on a little by chance. Returns its number.
#[unsafe(no_mangle)]
pub extern "C" fn young(a: u32, b: u32, much: f32, seed: u32) -> u32 {
    with(|s| {
        let (p, q) = (s.kinds[a as usize].genes, s.kinds[b as usize].genes);
        let (g, of) = Genes::cross(&p, &q, u64::from(seed));
        let g = if much > 0.0 {
            g.drift(much, u64::from(seed))
        } else {
            g
        };
        s.shares = of;
        s.kinds.push(Fish::made(g));
        s.kinds.len() as u32 - 1
    })
}

/// Of the young one last made, whose each of its parts is: 0 the first's, 1
/// the second's.
#[unsafe(no_mangle)]
pub extern "C" fn share(part: u32) -> f32 {
    with(|s| s.shares.get(part as usize).map_or(-1.0, |o| o.1))
}

/// And what that part is called, letter by letter, and then 0.
#[unsafe(no_mangle)]
pub extern "C" fn share_name(part: u32, letter: u32) -> u32 {
    with(|s| {
        let name = s.shares.get(part as usize).map_or("", |o| o.0);
        name.as_bytes()
            .get(letter as usize)
            .copied()
            .map_or(0, u32::from)
    })
}

/// Lets some of a kind into the sea.
#[unsafe(no_mangle)]
pub extern "C" fn release(k: u32) -> u32 {
    with(|s| {
        let g = s.kinds[k as usize].genes;
        let many = if g.long < 0.3 {
            g.way.shoals.clamp(1.0, 16.0)
        } else {
            g.way.shoals.clamp(1.0, 4.0)
        };
        let first = s.sea.fish.len() as u32;
        s.sea.add(g, many as usize);
        s.of.push(k as usize);
        first
    })
}
