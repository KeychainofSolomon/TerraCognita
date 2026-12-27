//! A hall under the ground with the designed cave creatures in it, for a page
//! to show. Built for the browser like `sea.rs`: `cargo build --release
//! --example cave --target wasm32-unknown-unknown`.

use glam::{DVec3, Quat, Vec3};
use std::sync::Mutex;
use tc_worldgen::beast::delver::life::Cave;
use tc_worldgen::beast::delver::life::{Lies, Mood};
use tc_worldgen::beast::delver::mushroom::{self, Growth};
use tc_worldgen::beast::delver::pose::{Node, Pose, Waves};
use tc_worldgen::beast::delver::wickling;
use tc_worldgen::beast::delver::{Country, Delver, Goes, Kin, diet};
use tc_worldgen::colony::{Colony, Form, Ground, Level, MOST, Member, Walker, place};
use tc_worldgen::glimmer::{Glimmer, TILE, WAVES};
use tc_worldgen::gravity::Pull;
use tc_worldgen::vapour::{self, Air};

struct Shown {
    cave: Cave,
    kinds: Vec<Delver>,
    places: Vec<f32>,
    bytes: Vec<u8>,
    marks: Vec<u16>,
    glows: Vec<f32>,
    hall: Vec<f32>,
    found: [f32; 3],
    /// Of the one by itself: how far it has gone, its beat, and its members.
    gone: f32,
    beat: f32,
    strikes: f32,
    colony: Colony,
    /// Of the colony last asked for, eight numbers to a member.
    packed: Vec<f32>,
    trail: Vec<Vec3>,
    /// What grows on the one by itself, and what was last asked for.
    garden: Vec<Growth>,
    carried: Vec<f32>,
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);

fn with<T>(f: impl FnOnce(&mut Shown) -> T) -> T {
    let mut shown = SHOWN.lock().expect("one page");
    f(shown.get_or_insert_with(|| Shown {
        cave: Cave::empty(Country::LakeShore, 1),
        kinds: Kin::ALL.map(|k| Delver::made(k.genes())).to_vec(),
        places: Vec::new(),
        bytes: Vec::new(),
        marks: Vec::new(),
        glows: Vec::new(),
        hall: Vec::new(),
        found: [0.0; 3],
        gone: 0.0,
        beat: 0.0,
        strikes: 0.0,
        colony: Colony::default(),
        packed: Vec::new(),
        trail: Vec::new(),
        garden: mushroom::garden(&[0, 2, 4], 21, 9),
        carried: Vec::new(),
    }))
}

impl Shown {
    fn puts(&mut self, places: &[Vec3]) -> *const f32 {
        self.places.clear();
        self.places.extend(places.iter().flat_map(|p| p.to_array()));
        self.places.as_ptr()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn begin(seed: u32, country: u32) {
    with(|s| {
        let pull = s.cave.pull;
        let country = Country::ALL[country as usize % Country::ALL.len()];
        s.cave = Cave::new(country, u64::from(seed));
        s.cave.pull = pull;
        s.hall = s.cave.hall.faces().into_flattened();
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn live(seconds: f32) {
    with(|s| s.cave.step(seconds));
}

#[unsafe(no_mangle)]
pub extern "C" fn pull(to: f32) {
    with(|s| s.cave.pulls(Pull(f64::from(to))));
}

/// The hall: how many numbers, seven to a corner; and where they are.
#[unsafe(no_mangle)]
pub extern "C" fn hall_long() -> u32 {
    with(|s| s.hall.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn hall() -> *const f32 {
    with(|s| s.hall.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn level() -> f32 {
    with(|s| s.cave.hall.level)
}

#[unsafe(no_mangle)]
pub extern "C" fn off(x: f32, y: f32, z: f32) -> f32 {
    with(|s| s.cave.hall.off(Vec3::new(x, y, z)))
}

/// The same with all else that is solid, but for one body.
#[unsafe(no_mangle)]
pub extern "C" fn clear(x: f32, y: f32, z: f32, but: i32) -> f32 {
    with(|s| s.cave.off(Vec3::new(x, y, z), usize::try_from(but).ok()))
}

/// How far off the rock is, every half metre: see `Hall::known`.
#[unsafe(no_mangle)]
pub extern "C" fn field() -> *const f32 {
    with(|s| s.cave.hall.known().0.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn hall_rock() -> u32 {
    with(|s| s.cave.hall.rock_corners() as u32)
}

/// What of a body is in the way of light, four numbers each: how many, and
/// then `carried` tells where they are. The first six are its trunk.
#[unsafe(no_mangle)]
pub extern "C" fn solids(n: u32) -> u32 {
    with(|s| {
        s.carried = s.cave.solids(n as usize).into_flattened();
        s.carried.len() as u32 / 4
    })
}

/// Where somebody who looks so sees rock; `found` tells where. 0 if nowhere.
#[unsafe(no_mangle)]
pub extern "C" fn hit(x: f32, y: f32, z: f32, a: f32, b: f32, c: f32) -> u32 {
    with(|s| {
        let way = Vec3::new(a, b, c).normalize_or(Vec3::X);
        match s.cave.hall.hit(Vec3::new(x, y, z), way) {
            Some(p) => {
                s.found = p.to_array();
                1
            }
            None => 0,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn found(part: u32) -> f32 {
    with(|s| s.found[part as usize % 3])
}

/// The ripples of its water, for the net of light they throw: of each its two
/// parts of `k`, half its height, its phase and its beat; and how long the
/// piece is after which they repeat.
#[unsafe(no_mangle)]
pub extern "C" fn wave(n: u32, part: u32) -> f32 {
    with(|s| {
        let deep = s.cave.hall.country.is_like().1.max(0.1);
        let g = Glimmer::new(5, 0.017, deep, s.cave.pull);
        let w = g.waves[n as usize % WAVES];
        [w.k.x, w.k.y, w.high, w.phase, w.beat, TILE][part as usize % 6]
    })
}

/// How high over it these ripples bring light together, in metres.
#[unsafe(no_mangle)]
pub extern "C" fn focus() -> f32 {
    Glimmer::new(5, 0.017, 1.0, Pull::EARTH).focus()
}

/// Where the day falls in, if it does.
#[unsafe(no_mangle)]
pub extern "C" fn shaft(part: u32) -> f32 {
    with(|s| match (s.cave.hall.shaft, part) {
        (Some(p), 0..3) => p[part as usize],
        (Some(_), _) => 1.0,
        _ => 0.0,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn stars() -> u32 {
    with(|s| s.cave.hall.stars.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn star(n: u32, part: u32) -> f32 {
    with(|s| {
        let star = s.cave.hall.stars[n as usize];
        if part < 3 {
            star.at[part as usize]
        } else {
            star.size
        }
    })
}

/// The light of all of them at a place: how much from all round, and from
/// where.
#[unsafe(no_mangle)]
pub extern "C" fn starlit(x: f32, y: f32, z: f32, part: u32) -> f32 {
    with(|s| {
        let (all, from) = s.cave.hall.starlit(Vec3::new(x, y, z));
        if part == 0 {
            all
        } else {
            from[part as usize - 1]
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn midges() -> u32 {
    with(|s| s.cave.midges.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn midge(n: u32, part: u32) -> f32 {
    with(|s| s.cave.midges[n as usize][part as usize % 3])
}

#[unsafe(no_mangle)]
pub extern "C" fn spots() -> u32 {
    with(|s| s.cave.marks.len() as u32)
}

/// What lies on the rock: where, which way is up, what, and how large.
#[unsafe(no_mangle)]
pub extern "C" fn spot(n: u32, part: u32) -> f32 {
    with(|s| {
        let m = s.cave.marks[n as usize];
        match part {
            0..3 => m.at[part as usize],
            3..6 => m.up[part as usize - 3],
            6 => m.what as u8 as f32,
            _ => m.size,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn sounds() -> u32 {
    with(|s| s.cave.heard.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn sound(n: u32, part: u32) -> f32 {
    with(|s| {
        let h = s.cave.heard[n as usize];
        match part {
            0..3 => h.at[part as usize],
            3 => h.what as u8 as f32,
            _ => h.age,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn knock(x: f32, y: f32, z: f32) {
    with(|s| s.cave.knock(Vec3::new(x, y, z)));
}

#[unsafe(no_mangle)]
pub extern "C" fn lamp(on: u32, x: f32, y: f32, z: f32) {
    with(|s| s.cave.lamp = (on > 0).then_some(Vec3::new(x, y, z)));
}

#[unsafe(no_mangle)]
pub extern "C" fn many() -> u32 {
    with(|s| s.cave.bodies.len() as u32)
}

/// One of those that live there: which kind, where, what it does, and what a
/// page wants to know besides.
#[unsafe(no_mangle)]
pub extern "C" fn body(n: u32, part: u32) -> f32 {
    with(|s| {
        let b = &s.cave.bodies[n as usize];
        match part {
            0 => b.kin as f32,
            1..4 => b.mid()[part as usize - 1],
            4 => b.mood as u8 as f32,
            5 => b.whom.map_or(-1.0, |k| k as f32),
            6 => b.speed,
            7 => b.hunger,
            8 => b.gauge,
            9 => b.form as u8 as f32,
            10 => {
                if b.other.is_some() {
                    b.band as u8 as f32
                } else {
                    -1.0
                }
            }
            11 => b.genes.rare.swarm as f32,
            12 => b.cloak,
            13..16 => b.rock[part as usize - 13],
            16 => b.shut,
            17 => b.scouts.out.len() as f32,
            18 => b.sail * f32::from(b.steams),
            _ => 0.0,
        }
    })
}

/// What one bears on its shell, seven numbers to a corner, as the hall has
/// them: how many numbers, and then `carried` tells where they are.
#[unsafe(no_mangle)]
pub extern "C" fn bears(n: i32) -> u32 {
    with(|s| {
        if n >= 0 {
            let b = &s.cave.bodies[n as usize];
            mushroom::carried(&b.genes, &b.nodes(), &b.garden, &mut s.carried);
        }
        s.carried.len() as u32
    })
}

/// The young ones on the floor, likewise.
#[unsafe(no_mangle)]
pub extern "C" fn sprouts() -> u32 {
    with(|s| {
        s.carried.clear();
        for m in s.cave.marks.iter().filter(|m| m.what == Lies::Sprout) {
            let high = 0.05 + 0.24 * m.size;
            let own = (m.at.x * 977.0) as i64 as u64;
            mushroom::draws(m.sort, m.at, m.up, high, own, &mut |t, ink, glow| {
                for p in t {
                    s.carried.extend([p.x, p.y, p.z, ink.x, ink.y, ink.z, glow]);
                }
            });
        }
        s.carried.len() as u32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn carried() -> *const f32 {
    with(|s| s.carried.as_ptr())
}

/// How many of what it bears are of a sort; and whether that is poisonous in
/// this cave.
#[unsafe(no_mangle)]
pub extern "C" fn bears_of(n: u32, sort: u32) -> u32 {
    with(|s| {
        let of = |m: &&Growth| m.sort == sort as usize;
        s.cave.bodies[n as usize].garden.iter().filter(of).count() as u32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn poisons(sort: u32) -> u32 {
    with(|s| mushroom::poisonous(sort as usize, s.cave.hall.seed).into())
}

#[unsafe(no_mangle)]
pub extern "C" fn wards(n: u32) -> u32 {
    with(|s| s.cave.wards(&s.cave.bodies[n as usize]).into())
}

#[unsafe(no_mangle)]
pub extern "C" fn counts(n: u32, many: u32) {
    with(|s| s.cave.counts(n as usize, many as usize));
}

#[unsafe(no_mangle)]
pub extern "C" fn shape(n: u32) -> *const f32 {
    with(|s| {
        let held = s.cave.held(n as usize);
        let kin = s.cave.bodies[n as usize].kin;
        let places = s.kinds[kin].bent(&held);
        s.puts(&places)
    })
}

/// Where all of a colony are, eight numbers each: where, how turned, and its
/// own. `n` below nought is the one that `alone` shows.
#[unsafe(no_mangle)]
pub extern "C" fn members(n: i32) -> *const f32 {
    with(|s| {
        if n >= 0 {
            s.cave.colony(n as usize).packed(&mut s.packed);
        }
        s.packed.as_ptr()
    })
}

/// A member of a size, half as long as this, and so strong; nought for one of
/// the Concord.
fn member(half: f32, strong: f32) -> Member {
    if half > 0.0 {
        Member {
            strong,
            ..Member::beetle(half)
        }
    } else {
        Kin::Concord.genes().member()
    }
}

/// How many times its own weight one bears here, and how heavy one is.
#[unsafe(no_mangle)]
pub extern "C" fn holds(half: f32, strong: f32) -> f32 {
    with(|s| member(half, strong).holds(s.cave.pull))
}

#[unsafe(no_mangle)]
pub extern "C" fn weighs(half: f32) -> f32 {
    member(half, 0.0).mass()
}

/// The fewest that can make a shape here; 0 if none can.
#[unsafe(no_mangle)]
pub extern "C" fn least(form: u32, half: f32, strong: f32) -> u32 {
    let form = Form::ALL[form as usize % Form::ALL.len()];
    form.least(holds(half, strong)).map_or(0, |few| few as u32)
}

/// How far a shape of so many reaches, in metres.
#[unsafe(no_mangle)]
pub extern "C" fn reach(form: u32, many: u32, half: f32, strong: f32) -> f32 {
    let form = Form::ALL[form as usize % Form::ALL.len()];
    form.reach(many as usize, holds(half, strong)) * member(half, strong).half
}

/// The bench: any members in a shape, on their way there from the one before.
/// `members(-1)` tells where they are.
#[unsafe(no_mangle)]
pub extern "C" fn bench(
    form: u32,
    many: u32,
    half: f32,
    strong: f32,
    time: f32,
    step: f32,
    hard: f32,
) {
    with(|s| {
        let one = member(half, strong);
        let holds = one.holds(s.cave.pull);
        let form = Form::ALL[form as usize % Form::ALL.len()];
        let many = (many as usize).clamp(1, MOST);
        let fast = if form.stays() { 0.0 } else { hard };
        s.gone += fast * 18.0 * one.half * step;
        let walker = Walker::new(many, one.half, holds, s.gone, fast);
        let to = walker.places(form, many, one.half, holds, time, s.gone);
        let floor = (&Level, one.half);
        s.colony.goes(|n| to[n], many, 22.0 * one.half, floor, step);
        s.colony.packed(&mut s.packed);
    });
}

/// Who a kind takes in a country, and who takes it, one bit for each kind; and
/// what that makes it.
#[unsafe(no_mangle)]
pub extern "C" fn eats(k: u32, country: u32, eaten: u32) -> u32 {
    let web = diet::web(Kin::ALL[k as usize], Country::ALL[country as usize]);
    let who = if eaten > 0 { web.1 } else { web.0 };
    Kin::ALL
        .iter()
        .enumerate()
        .filter(|(_, o)| who.contains(o))
        .map(|(n, _)| 1 << n)
        .sum()
}

#[unsafe(no_mangle)]
pub extern "C" fn role(k: u32) -> u32 {
    diet::role(Kin::ALL[k as usize]) as u32
}

/// The heaviest prey of a kind, in kilograms; for a colony, of so many.
#[unsafe(no_mangle)]
pub extern "C" fn takes(k: u32, many: u32) -> f32 {
    with(|s| {
        let g = Kin::ALL[k as usize].genes();
        let colony = g.rare.swarm > 0 && many > 0;
        let g = if colony {
            g.crowd(many as usize, s.cave.pull)
        } else {
            g
        };
        g.takes_up_to()
    })
}

/// The wall a colony lives in: how many holes; of each where it is and how
/// wide; and the way in for somebody who crawls.
#[unsafe(no_mangle)]
pub extern "C" fn pores() -> u32 {
    with(|s| {
        s.cave
            .hall
            .nest
            .as_ref()
            .map_or(0, |n| n.pores.len() as u32)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn pore(n: u32, part: u32) -> f32 {
    with(|s| {
        let nest = s.cave.hall.nest.as_ref().expect("it has holes");
        let p = nest.pores[n as usize];
        match part {
            0..3 => p.at[part as usize],
            3..6 => p.up[part as usize - 3],
            _ => p.half,
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn crawl(n: u32, part: u32) -> f32 {
    with(|s| {
        let nest = s.cave.hall.nest.as_ref();
        let way = nest.and_then(|n| n.crawl.as_ref());
        let at = way.and_then(|w| w.get(n as usize));
        at.map_or(f32::NAN, |p| p[part as usize % 3])
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn kinds() -> u32 {
    with(|s| s.kinds.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn kind(k: u32, part: u32) -> f32 {
    with(|s| {
        let g = &s.kinds[k as usize].genes;
        let ink = g.glow.map_or(Vec3::ZERO, |l| l.ink);
        match part {
            0 => g.long,
            1 => g.mass(),
            2 => g.way.cruise,
            3 => g.way.burst,
            4 => g.way.goes as u8 as f32,
            5 => g.way.sense as u8 as f32,
            6 => g.way.together as f32,
            7..10 => ink[part as usize - 7],
            10 => g.glow.map_or(0.0, |l| l.beat),
            11 => g.rare.swarm as f32,
            // From tip to tip.
            12 => {
                let ends = s.kinds[k as usize].beast.corners.iter();
                let far = ends
                    .map(|c| (c.at.x * c.at.x + c.at.z * c.at.z).sqrt())
                    .fold(0.0, f32::max);
                2.0 * far * g.long / 1.6
            }
            13 => s.kinds[k as usize].lamps.len() as f32,
            _ => 0.0,
        }
    })
}

/// Whether a country is a home of a kind: 0 for none, or 3 for the first.
#[unsafe(no_mangle)]
pub extern "C" fn home(k: u32, country: u32) -> u32 {
    with(|s| {
        let homes = s.kinds[k as usize].genes.homes;
        let at = homes
            .iter()
            .position(|h| *h == Some(Country::ALL[country as usize]));
        at.map_or(0, |p| 3 - p as u32)
    })
}

/// Grams of drops to a cubic metre of a country's air with `share` of another
/// in it: 0 what lies on its water, 1 breath, 2 steam out of a Kilnback, 3
/// what comes in from elsewhere.
#[unsafe(no_mangle)]
pub extern "C" fn drops(country: u32, what: u32, share: f32) -> f32 {
    let c = Country::ALL[country as usize];
    let from = match what {
        0 => Air::new(c.water_and_rock().0, 1.0),
        1 => Air::new(34.0, 0.97),
        2 => Air::new(78.0, 1.0),
        _ => match c.comes_in() {
            Some(air) => air,
            None => return 0.0,
        },
    };
    from.drops(c.air(), share)
}

#[unsafe(no_mangle)]
pub extern "C" fn damp(country: u32) -> f32 {
    Country::ALL[country as usize].air().damp
}

/// How many degrees its rock is colder than what makes its air leave water.
#[unsafe(no_mangle)]
pub extern "C" fn dew(country: u32) -> f32 {
    let c = Country::ALL[country as usize];
    c.air().dew() - c.water_and_rock().1
}

/// Of the breath of one: where its mouth is, which way it looks, how often in
/// a second, and how many litres. None of all that if it is as cold as the air.
#[unsafe(no_mangle)]
pub extern "C" fn breath(n: u32, part: u32) -> f32 {
    with(|s| {
        let b = &s.cave.bodies[n as usize];
        if !Kin::ALL[b.kin].is_warm() || b.mood == Mood::Gone {
            return 0.0;
        }
        let head = b.nodes()[0];
        let (often, much) = vapour::breath(b.genes.mass());
        match part {
            0..3 => head.put(Vec3::X * b.genes.head.gape * b.genes.long * 0.6)[part as usize],
            3..6 => (head.turn * Vec3::X)[part as usize - 3],
            6 => often,
            _ => much * 1000.0,
        }
    })
}

/// Of one wickling: where it is, how bright, its colour, what it is, what it
/// does, of which hive here, and which way it flies.
#[unsafe(no_mangle)]
pub extern "C" fn bug(n: u32, part: u32) -> f32 {
    with(|s| {
        let w = &s.cave.swarm;
        let Some(b) = w.bugs.get(n as usize) else {
            return 0.0;
        };
        match part {
            0..3 => b.at[part as usize],
            3 => b.light,
            4..7 => b.burns[part as usize - 4],
            7 => b.kind as u8 as f32,
            8 => b.act as u8 as f32,
            9 => b.hive as f32,
            10..13 => b.way[part as usize - 10],
            _ => 0.0,
        }
    })
}

/// Of a hive that has to do with this hall: whether there is one, who rules it
/// (0 a queen, 1 a duke, 2 nobody), whether it obeys another, whether it hangs
/// here, how many of it are about, and its call.
#[unsafe(no_mangle)]
pub extern "C" fn camp(k: u32, part: u32) -> f32 {
    with(|s| {
        let w = &s.cave.swarm;
        let Some(c) = w.camps.get(k as usize) else {
            return 0.0;
        };
        match part {
            0 => 1.0,
            1 => c.hive.rule as u8 as f32,
            2 => f32::from(c.hive.under.is_some()),
            3 => f32::from(c.nest.is_some()),
            4 => w.bugs.iter().filter(|b| b.hive == k as usize).count() as f32,
            5 => f32::from(c.hive.call),
            6..9 => c.hive.ink[part as usize - 6],
            9..12 => c.nest.map_or(0.0, |n| n.at[part as usize - 9]),
            12 => c.nest.map_or(0.0, |n| n.half),
            13 => f32::from(w.at_war(k as usize)),
            _ => 0.0,
        }
    })
}

/// The hives that hang here, as faces, like those of the hall.
#[unsafe(no_mangle)]
pub extern "C" fn combs() -> u32 {
    with(|s| {
        let camps = &s.cave.swarm.camps;
        let nests = camps.iter().filter_map(|c| c.nest.map(|n| (n, c.hive)));
        let hall = &s.cave.hall;
        let faces = nests.flat_map(|(n, h)| wickling::comb(&n, h.ink, h.id, |p| hall.near(p)));
        s.carried = faces.flatten().collect();
        s.carried.len() as u32
    })
}

/// Another hive marches in, with its queen.
#[unsafe(no_mangle)]
pub extern "C" fn invades(many: u32) {
    with(|s| {
        let cave = &mut s.cave;
        let own = cave.swarm.camps.first().map(|c| c.hive);
        let mut at = DVec3::new(500.0, 500.0, 500.0);
        let mut foe = wickling::land_of(9, at).0;
        // One of another colour, or nobody could tell them apart.
        while own.is_some_and(|o| o.ink == foe.ink) {
            at.x += 1000.0;
            foe = wickling::land_of(9, at).0;
        }
        (foe.rule, foe.under) = (wickling::Rule::Queen, None);
        cave.swarm.invade(&cave.hall, foe, many as usize);
    });
}

/// What happened last among them: which, of which hive, and how long ago.
#[unsafe(no_mangle)]
pub extern "C" fn news(part: u32) -> f32 {
    use wickling::News;
    with(|s| {
        let Some((age, what)) = s.cave.swarm.last() else {
            return -1.0;
        };
        let (kind, hive) = match what {
            News::Alarm => (0, 0),
            News::War => (1, 0),
            News::QueenFell(k) => (2, k),
            News::Taken(k) => (3, k),
            News::Duke(k) => (4, k),
            News::Beaten(k) => (5, k),
            News::Crowned(k) => (6, k),
        };
        [kind as f32, hive as f32, age][part as usize % 3]
    })
}

/// The mushrooms of the hall that give light: how many numbers, seven to each
/// (where, how large the light is, its colour), and `carried` has them.
#[unsafe(no_mangle)]
pub extern "C" fn shining() -> u32 {
    with(|s| {
        let lit = s.cave.hall.caps.iter().filter_map(|c| {
            let (ink, high) = mushroom::shines(c.sort)?;
            let (at, ink) = (c.at + Vec3::Y * high * c.high, ink * c.high);
            Some([at.x, at.y, at.z, 0.16 + 0.22 * c.high, ink.x, ink.y, ink.z])
        });
        s.carried = lit.flatten().collect();
        s.carried.len() as u32
    })
}

/// How warm it is there.
#[unsafe(no_mangle)]
pub extern "C" fn warmth(country: u32) -> f32 {
    Country::ALL[country as usize].is_like().0
}

#[unsafe(no_mangle)]
pub extern "C" fn corners(k: u32) -> u32 {
    with(|s| s.kinds[k as usize].beast.corners.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn faces(k: u32) -> u32 {
    with(|s| s.kinds[k as usize].beast.triangles.len() as u32 / 3)
}

#[unsafe(no_mangle)]
pub extern "C" fn triangles(k: u32) -> *const u32 {
    with(|s| s.kinds[k as usize].beast.triangles.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn glows(k: u32) -> *const f32 {
    with(|s| {
        s.glows = s.kinds[k as usize]
            .glows
            .iter()
            .flatten()
            .copied()
            .collect();
        s.glows.as_ptr()
    })
}

/// Corners from which steam comes; -1 behind the last.
#[unsafe(no_mangle)]
pub extern "C" fn vents(k: u32, n: u32) -> i32 {
    with(|s| {
        let p = s.kinds[k as usize].pores.get(n as usize);
        p.map_or(-1, |c| *c as i32)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn lamps(k: u32, n: u32) -> i32 {
    with(|s| {
        let l = s.kinds[k as usize].lamps.get(n as usize);
        l.map_or(-1, |c| *c as i32)
    })
}

/// Paints a kind on a square of so many dots; `marks` then says where on it the
/// corners of its faces lie.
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

/// One by itself on level ground: how fast from 0 to 1, how it turns, whether
/// it does what it can do, and for a colony its shape and how many it is.
#[unsafe(no_mangle)]
pub extern "C" fn alone(
    k: u32,
    time: f32,
    step: f32,
    hard: f32,
    curve: f32,
    acts: u32,
    form: u32,
    many: u32,
) -> *const f32 {
    with(|s| {
        let whole = s.kinds[k as usize].genes;
        let swarm = whole.rare.swarm > 0;
        let g = if swarm {
            whole.crowd(many.max(1) as usize, s.cave.pull)
        } else {
            whole
        };
        let floats = matches!(g.way.goes, Goes::Air | Goes::Water);
        let form = Form::ALL[form as usize % Form::ALL.len()];
        let fast = if swarm && form.stays() { 0.0 } else { hard };
        let speed = fast * g.way.burst.min(1.6 * g.long);
        s.gone += speed * step;
        let beats = match g.way.goes {
            Goes::Air => std::f32::consts::TAU * g.beats(s.cave.pull).unwrap_or(4.0),
            _ => 1.2 + 9.0 * speed / g.long.max(0.3),
        };
        s.beat += beats * step;
        let to = if acts > 0 { 1.0 } else { 0.0 };
        s.strikes += (to - s.strikes) * (1.0 - (-7.0 * step).exp());
        let folds = if g.way.goes == Goes::Air {
            s.strikes
        } else {
            0.0
        };
        let waves = Waves {
            time,
            beat: s.beat,
            hard: if floats {
                hard.max(0.25)
            } else {
                fast.max(0.12)
            },
            strikes: if g.way.goes == Goes::Roof {
                s.strikes * 0.9
            } else {
                s.strikes
            },
            folds,
            fast: ((hard - 0.35) * 2.2).clamp(0.0, 1.0),
            turn: -curve,
        };
        let mut pose = Pose::formed(&g, s.gone, fast, curve, &waves, s.strikes, form);
        pose.sail = s.strikes;
        let garden: &[Growth] = if g.rare.shell > 0.0 { &s.garden } else { &[] };
        mushroom::carried(&g, &pose.spine, garden, &mut s.carried);
        if swarm {
            // A rope that winds as it goes.
            let way = |far: f32| {
                let x = 0.75 - far;
                let t = s.gone - far;
                Vec3::new(
                    x,
                    0.0,
                    0.22 * (t * 2.6 + curve).sin() * (0.2 + far.min(1.0)),
                )
            };
            s.trail = (0..60).map(|k| way(k as f32 * 0.1)).collect();
            let legs: Vec<&[Vec3]> = pose.limbs.iter().map(|c| &c.at[..]).collect();
            let trunk = |f: f32| g.trunk_at(f);
            let ground = Ground {
                size: g.rare.mote * g.long,
                holds: g.rare.holds,
                here: Node::looking(Vec3::ZERO, Vec3::X, Vec3::Y),
                spine: &pose.spine,
                legs: &legs,
                trunk: &trunk,
                time,
                gone: s.gone,
                trail: &s.trail,
            };
            let all = g.rare.swarm;
            let floor = (&Level, ground.size);
            s.colony.goes(
                |n| place(form, n, all, &ground),
                all,
                1.1 + speed,
                floor,
                step,
            );
            s.colony.packed(&mut s.packed);
        }
        let places = s.kinds[k as usize].bent(&pose);
        // One that hangs is shown hanging, and one that swims on its back so.
        let turn = match Kin::ALL[k as usize] {
            Kin::Oarwraith => Quat::from_rotation_x(std::f32::consts::PI),
            _ => Quat::IDENTITY,
        };
        let places: Vec<Vec3> = places.iter().map(|p| turn * *p).collect();
        s.puts(&places)
    })
}
