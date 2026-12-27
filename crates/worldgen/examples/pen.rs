//! The pen: the designed beasts, alive, for a page to show. It is built for
//! the browser and does there what the game would do with them: it asks each
//! where it is and how it stands, and hands over the corners.
//!
//! `cargo build --release --example pen --target wasm32-unknown-unknown`,
//! and for the skins `cargo run --release --example beast -- DIR skins`.

use glam::{Quat, Vec2, Vec3};
use std::sync::Mutex;
use tc_worldgen::beast::Beast;
use tc_worldgen::beast::acts::{Act, Drive, Kind};
use tc_worldgen::beast::brawn::{Gait, Going, Style};
use tc_worldgen::beast::cling::{Cling, Holds, Stride, grip};
use tc_worldgen::beast::frame::BONES;
use tc_worldgen::beast::heft::{Body, Tuning, Works};
use tc_worldgen::beast::motion::Bone;
use tc_worldgen::beast::ways::{Pen, Place, Stranger};
use tc_worldgen::beast::yard::{Crag, Yard, daylight, sun};
use tc_worldgen::gravity::Pull;

struct Shown {
    pen: Pen,
    /// One of each kind.
    beasts: Vec<Beast>,
    /// One that does one act by itself, at a crag of its own.
    body: Body,
    cling: Cling,
    slab: Yard,
    /// How each kind goes under the pull there is.
    going: Vec<Going>,
    /// What the page reads: places of all corners of the beast last asked
    /// for, then where its bones begin and end.
    out: Vec<f32>,
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);

/// How far down the crag of its own one climbs before it is at the top again.
const DOWN: f32 = 3.6;

/// So far along its way on that: those with thumbs or pads go down it head
/// first, and those with hands up.
fn on_slab(far: f32, holds: Holds) -> Place {
    if holds == Holds::Hands {
        return Place {
            at: Vec3::new(0.0, 1.3 + far, 0.0),
            turn: Place::facing(Vec3::Y, Vec3::X),
        };
    }
    let down = far;
    Place {
        at: Vec3::new(0.0, 6.2 - down, 0.0),
        turn: Place::facing(Vec3::NEG_Y, Vec3::X),
    }
}

fn goings(beasts: &[Beast], pull: Pull) -> Vec<Going> {
    let brawn = |b: &Beast| {
        b.frame
            .as_ref()
            .expect("bones")
            .brawn
            .going(pull.get() as f32)
    };
    beasts.iter().map(brawn).collect()
}

/// A crag that all who climb can climb all the way.
fn slab(goings: &[Going]) -> Yard {
    let made = |seed: u64| Yard {
        crags: vec![Crag::new(Vec2::new(-1.75, 0.0), 1.75, 8.0, seed)],
        reach: 20.0,
        pull: Pull::EARTH,
        wind: Vec2::ZERO,
        land: None,
    };
    let holds = |y: &Yard| {
        let climbs = |g: &&Going| g.holds != Holds::Pads;
        goings.iter().filter(climbs).all(|g| {
            let on = |k: usize| on_slab(DOWN * k as f32 / 18.0, g.holds);
            (0..=18).all(|k| grip(g, y, &on(k), 0.0) >= 1.0)
        })
    };
    (0..4000).map(made).find(holds).unwrap_or_else(|| made(0))
}

fn with<T>(f: impl FnOnce(&mut Shown) -> T) -> T {
    let mut shown = SHOWN.lock().expect("one page");
    f(shown.get_or_insert_with(|| {
        let beasts = Kind::ALL.map(|k| k.made(true)).to_vec();
        let going = goings(&beasts, Pull::EARTH);
        Shown {
            pen: Pen::new(1),
            body: Body::default(),
            cling: Cling::default(),
            slab: slab(&going),
            going,
            beasts,
            out: Vec::new(),
        }
    }))
}

#[unsafe(no_mangle)]
pub extern "C" fn begin(seed: u32) {
    with(|s| s.pen = Pen::new(u64::from(seed)));
}

/// All of them at a moment, by the hour, and with somebody there or not.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn live(
    now: f32,
    hour: f32,
    there: u32,
    x: f32,
    z: f32,
    vx: f32,
    vz: f32,
    looks: f32,
) {
    let stranger = (there != 0).then(|| Stranger {
        at: Vec2::new(x, z),
        going: Vec2::new(vx, vz),
        looks,
    });
    with(|s| s.pen.live(now, hour, stranger));
}

#[unsafe(no_mangle)]
pub extern "C" fn wind(x: f32, z: f32) {
    with(|s| s.pen.yard.wind = Vec2::new(x, z));
}

/// The one number for all of them: what everything there is pulled down
/// with, in metres to the second squared.
#[unsafe(no_mangle)]
pub extern "C" fn pull(to: f32) {
    with(|s| {
        let to = Pull(f64::from(to));
        if s.slab.pull != to {
            s.pen.yard.pull = to;
            s.slab.pull = to;
            s.going = goings(&s.beasts, to);
        }
    });
}

/// How the bodies go after what they do, one number at a time, for all of them:
/// muscles, legs, spine and how loose they hang.
#[unsafe(no_mangle)]
pub extern "C" fn tune(part: u32, to: f32) {
    with(|s| {
        let t = &mut s.pen.tuning;
        *[&mut t.muscles, &mut t.legs, &mut t.spine, &mut t.loose][part as usize] = to;
    });
}

/// And as they are set in the engine.
#[unsafe(no_mangle)]
pub extern "C" fn tuned(part: u32) -> f32 {
    let t = Tuning::SET;
    [t.muscles, t.legs, t.spine, t.loose][part as usize]
}

/// What that makes of a kind: its weight in kilograms and in newtons, how
/// much of its strength it takes to stand, whether it goes in bounds and how
/// fast, how fast it flees, how far and how high it leaps, and what its
/// wings do against what they must.
#[unsafe(no_mangle)]
pub extern "C" fn going_of(kind: u32, part: u32) -> f32 {
    with(|s| {
        let g = &s.going[kind as usize];
        let brawn = &s.beasts[kind as usize].frame.as_ref().expect("bones").brawn;
        // It steps, or goes in bounds, or runs.
        let bounds = |g: Gait| match g.style {
            Style::Steps => 0.0,
            Style::Bounds => 1.0,
            Style::Runs => 2.0,
        };
        [
            brawn.mass,
            g.weight,
            g.load,
            bounds(g.stroll),
            g.stroll.speed(),
            bounds(g.flee),
            g.flee.speed(),
            g.leap.far,
            g.leap.high,
            g.flight,
            brawn.made_of[0],
            brawn.made_of[1],
            brawn.made_of[2],
        ][part as usize]
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn light(hour: f32) -> f32 {
    daylight(hour)
}

#[unsafe(no_mangle)]
pub extern "C" fn sun_at(hour: f32, part: u32) -> f32 {
    sun(hour)[part as usize]
}

/// How many there are, and of which kind each is.
#[unsafe(no_mangle)]
pub extern "C" fn many() -> u32 {
    with(|s| s.pen.minds.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn kind_of(n: u32) -> u32 {
    with(|s| s.pen.minds[n as usize].kind as u32)
}

/// How many corners and how many triangles a beast has.
#[unsafe(no_mangle)]
pub extern "C" fn corners(n: u32) -> u32 {
    with(|s| s.beasts[n as usize].corners.len() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn faces(n: u32) -> u32 {
    with(|s| s.beasts[n as usize].triangles.len() as u32 / 3)
}

#[unsafe(no_mangle)]
pub extern "C" fn triangles(n: u32) -> *const u32 {
    with(|s| s.beasts[n as usize].triangles.as_ptr())
}

fn hand_over(s: &mut Shown, n: usize, bones: &[Bone; BONES], shut: f32) -> *const f32 {
    let beast = &s.beasts[n];
    let frame = beast.frame.as_ref().expect("bones");
    s.out.clear();
    for at in frame.bent(&beast.corners, bones, shut) {
        s.out.extend(at.to_array());
    }
    for (k, b) in bones.iter().enumerate() {
        let to = b.at + b.turn * (frame.to[k] - frame.from[k]);
        s.out.extend(b.at.to_array());
        s.out.extend(to.to_array());
    }
    s.out.as_ptr()
}

/// Where the corners of one of them are in the pen.
#[unsafe(no_mangle)]
pub extern "C" fn shape(n: u32, now: f32) -> *const f32 {
    with(|s| {
        let k = n as usize;
        let kind = s.pen.minds[k].kind;
        let (bones, shut) = s.pen.stand(k, now);
        hand_over(s, kind as usize, &bones, shut)
    })
}

/// And where they are if one does one act by itself, straight on or in a
/// curve, in the wind, and with its muscles or without; seen as one goes
/// along with it.
#[unsafe(no_mangle)]
pub extern "C" fn alone(
    n: u32,
    act: u32,
    t: f32,
    turn: f32,
    wind: f32,
    tone: f32,
    lift: f32,
) -> *const f32 {
    with(|s| {
        s.slab.wind = Vec2::new(-0.45, 0.89) * wind;
        let k = n as usize;
        let kind = Kind::ALL[k];
        let act = kind.acts()[act as usize];
        let frame = s.beasts[k].frame.as_ref().expect("bones");
        let drive = Drive { ahead: 1.0, turn };
        let going = s.going[k];
        let far = kind.gone(&going, act, t);
        let mut pose = kind.pose(frame, &going, act, t, drive);
        let climbs = act == Act::Climb;
        // Thumbs hold on by themselves; pads lie where the foot is.
        let grasps = climbs && going.holds != Holds::Pads;
        // By hand it goes up push by push.
        let by_hand = climbs && going.holds == Holds::Hands;
        let many = Stride::pushes(&going, DOWN);
        let share = far % DOWN / DOWN;
        let stride = by_hand.then(|| {
            let at = share * many as f32;
            Stride {
                many: at as usize,
                into: at.fract(),
                to: on_slab(DOWN * (at.floor() + 1.0) / many as f32, going.holds),
            }
        });
        let place = if by_hand {
            on_slab(DOWN * Stride::risen(many, share), going.holds)
        } else if climbs {
            on_slab(far % DOWN, going.holds)
        } else {
            let (s, c) = (far * turn).sin_cos();
            let at = if turn.abs() < 0.01 {
                Vec2::X * far
            } else {
                Vec2::new(s, 1.0 - c) / turn
            };
            let mut place = Place::on_ground(at + Vec2::X * 30.0, far * turn);
            place.at.y = lift;
            place
        };
        if grasps {
            s.cling.live(&going, &s.slab, &place, t, stride);
            pose = s.cling.pose(frame, &going, &pose, &place, t);
        } else {
            s.cling = Cling::default();
        }
        let mut want = frame.stand(&pose);
        for b in &mut want {
            b.at = place.at + place.turn * b.at;
            b.turn = place.turn * b.turn;
        }
        let works = Works {
            yard: &s.slab,
            tuning: s.pen.tuning,
            tone,
            hangs: climbs,
            borne: if act.flown() {
                // Wings that are too small beat for nothing.
                (if going.sails() {
                    3.0
                } else {
                    0.5 * going.flight
                }) * going.weight
            } else if climbs {
                1.6 * going.weight * grip(&going, &s.slab, &place, t)
            } else {
                0.0
            },
            others: &[],
        };
        let mut bones = s.body.follow(frame, &want, t, &works);
        if !climbs {
            let back: Quat = place.turn.inverse();
            for b in &mut bones {
                b.at = back * (b.at - place.at.with_y(0.0));
                b.turn = back * b.turn;
            }
        }
        hand_over(s, k, &bones, pose.shut)
    })
}

/// Pushes one in the pen, or the one that is by itself.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn shove(n: u32, x: f32, y: f32, z: f32, dx: f32, dy: f32, dz: f32, now: f32) {
    let (on, with_) = (Vec3::new(x, y, z), Vec3::new(dx, dy, dz));
    with(|s| s.pen.shove(n as usize, on, with_, now));
}

/// What the stranger had of the last blow: how much faster that made them go,
/// each way, and whether they fell. The last is asked last, and forgets it.
#[unsafe(no_mangle)]
pub extern "C" fn knocked(part: u32) -> f32 {
    with(|s| {
        let k = s.pen.knocked;
        if part == 2 {
            s.pen.knocked = Default::default();
        }
        [k.by.x, k.by.y, f32::from(u8::from(k.falls))][part as usize]
    })
}

/// How far they have to give way to bodies that are there.
#[unsafe(no_mangle)]
pub extern "C" fn crowds(x: f32, z: f32, now: f32, part: u32) -> f32 {
    with(|s| s.pen.crowds(Vec2::new(x, z), now)[part as usize])
}

/// Until when one lies where it was thrown down, and how drowsy it is.
#[unsafe(no_mangle)]
pub extern "C" fn down_of(n: u32) -> f32 {
    with(|s| s.pen.minds[n as usize].down)
}

#[unsafe(no_mangle)]
pub extern "C" fn drowsy_of(n: u32) -> f32 {
    with(|s| s.pen.minds[n as usize].drowsy)
}

#[unsafe(no_mangle)]
pub extern "C" fn shove_alone(n: u32, dx: f32, dy: f32, dz: f32) {
    with(|s| {
        let on = s.body.trunk();
        let frame = s.beasts[n as usize].frame.as_ref().expect("bones");
        s.body.shove(frame, on, Vec3::new(dx, dy, dz));
    });
}

/// How much what it sees with both eyes and with either is, half of each, in
/// radians.
#[unsafe(no_mangle)]
pub extern "C" fn eyes_of(kind: u32, part: u32) -> f32 {
    with(|s| {
        let m = s.pen.minds.iter().find(|m| m.kind as u32 == kind);
        let (both, either) = m.expect("one of each").eyes.told();
        [both, either][part as usize]
    })
}

/// Which way its nose points.
#[unsafe(no_mangle)]
pub extern "C" fn looks_of(n: u32, now: f32) -> f32 {
    with(|s| {
        let m = &s.pen.minds[n as usize];
        m.looks(s.pen.frame(m.kind), now)
    })
}

/// Whether a crag stands between two places.
#[unsafe(no_mangle)]
pub extern "C" fn hides(ax: f32, az: f32, bx: f32, bz: f32) -> u32 {
    with(|s| {
        let (a, b) = (Vec3::new(ax, 0.5, az), Vec3::new(bx, 0.5, bz));
        u32::from(s.pen.yard.between(a, b))
    })
}

/// Whom it heeds: 0 is the stranger, the beasts go on from there, and 99 is
/// nobody; and with how many feet and thumbs it holds on to a crag.
#[unsafe(no_mangle)]
pub extern "C" fn focus_of(n: u32) -> u32 {
    with(|s| {
        let m = &s.pen.minds[n as usize];
        m.focus.map_or(99, |f| f.figure.id as u32)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn holds_of(n: u32) -> u32 {
    with(|s| s.pen.minds[n as usize].cling.holds() as u32)
}

/// Seconds an act takes, and how far it goes in them; by how it is asked.
#[unsafe(no_mangle)]
pub extern "C" fn act_long(n: u32, act: u32) -> f32 {
    let kind = Kind::ALL[n as usize];
    with(|s| kind.time(&s.going[n as usize], kind.acts()[act as usize]).0)
}

#[unsafe(no_mangle)]
pub extern "C" fn act_gone(n: u32, act: u32, t: f32) -> f32 {
    let kind = Kind::ALL[n as usize];
    with(|s| kind.gone(&s.going[n as usize], kind.acts()[act as usize], t))
}

/// Which act it is at, by its place among all acts of its kind.
#[unsafe(no_mangle)]
pub extern "C" fn act_of(n: u32) -> u32 {
    with(|s| {
        let m = &s.pen.minds[n as usize];
        let at = m.kind.acts().iter().position(|a| *a == m.act());
        at.expect("one of its own") as u32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn mood_of(n: u32) -> u32 {
    with(|s| s.pen.minds[n as usize].mood as u32)
}

/// Which door it last met somebody by, or 9; and how strongly.
#[unsafe(no_mangle)]
pub extern "C" fn door_of(n: u32) -> u32 {
    with(|s| {
        s.pen.minds[n as usize]
            .contact
            .map_or(9, |c| c.0.door as u32)
    })
}

/// Its middle in the pen, one of three numbers.
#[unsafe(no_mangle)]
pub extern "C" fn place_of(n: u32, now: f32, part: u32) -> f32 {
    with(|s| {
        let at: Vec3 = s.pen.minds[n as usize].place(now).at;
        at[part as usize]
    })
}

/// The ledges of a crag, 9 being the one for climbing alone: side, height,
/// middle, half its length and how far it stands out.
#[unsafe(no_mangle)]
pub extern "C" fn ledge(crag: u32, n: u32, part: u32) -> f32 {
    with(|s| {
        let of = match crag {
            9 => s.slab.crags.first(),
            c => s.pen.yard.crags.get(c as usize),
        };
        of.and_then(|c| c.ledges.get(n as usize)).map_or(-1.0, |l| {
            [l.side as f32, l.high, l.mid, l.half, l.deep][part as usize]
        })
    })
}

/// The crags: x, z, half and height of each; then the homes.
#[unsafe(no_mangle)]
pub extern "C" fn crag(n: u32, part: u32) -> f32 {
    with(|s| {
        let of = match n {
            9 => s.slab.crags.first(),
            n => s.pen.yard.crags.get(n as usize),
        };
        of.map_or(-1.0, |c| [c.at.x, c.at.y, c.half, c.high][part as usize])
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn home(n: u32, part: u32) -> f32 {
    with(|s| s.pen.minds[n as usize].home[part as usize])
}

#[allow(dead_code)]
fn main() {}
