//! A look at the land in seconds, without a graphics card: the ground as the
//! world generator makes it, drawn by the processor. For shapes and for
//! where things lie; colours are plain and nothing grows but dots.
//!
//!   cargo run --release -p terracognita --example quick -- dunes
//!   cargo run --release -p terracognita --example quick -- oasis --number 2 --up 60
//!
//! Places: dunes, crescents, longdunes, stars, hulls, stones, oasis, or
//! `--at LAT,LON` in degrees. `--ask` prints what is known of the place, with
//! its warmth through a day, and draws nothing. `--warm HOUR` draws how hot
//! the ground is, so many hours after midnight. See `docs/dev-tools.md`.

use glam::{DVec3, Vec3};
use tc_worldgen::Planet;
use tc_worldgen::heavens::Heavens;
use tc_worldgen::warmth::{Moment, Open, Spot, Stuff};
use terracognita::config;

const WAYS: &str = "\
quick PLACE [--number N] [--up METRES] [--look DEGREES] [--wide METRES] [--size WxH]
            [--sun HEIGHT,BEARING] [--out FILE.png] [--ask] [--plan] [--warm HOUR]
            [--wind M/S] [--day OF YEAR]
PLACE: dunes crescents longdunes stars hulls stones oasis, or --at LAT,LON
--plan draws it from above; --wide is how far across that is (3000)";

/// Ground on a square grid about a place: height, sand, water over it.
struct Grid {
    side: usize,
    step: f64,
    /// Metres above the place's own height; blown sand; water over ground.
    cells: Vec<[f32; 3]>,
}

struct Land {
    planet: Planet,
    at: DVec3,
    east: DVec3,
    north: DVec3,
}

impl Land {
    fn to(&self, x: f64, y: f64) -> DVec3 {
        (self.at + (self.east * x + self.north * y) / self.planet.radius).normalize()
    }

    fn grid(&self, side: usize, step: f64) -> Grid {
        let half = 0.5 * (side - 1) as f64 * step;
        let base = 0.0;
        let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
        let mut cells = vec![[0.0f32; 3]; side * side];
        let part = (side * side).div_ceil(hands * 8);
        let work = std::sync::Mutex::new(cells.chunks_mut(part).enumerate());
        std::thread::scope(|scope| {
            for _ in 0..hands {
                scope.spawn(|| {
                    loop {
                        let next = work.lock().expect("nobody fails with it").next();
                        let Some((n, own)) = next else { break };
                        for (k, out) in own.iter_mut().enumerate() {
                            let k = n * part + k;
                            let (x, y) = (
                                (k % side) as f64 * step - half,
                                (k / side) as f64 * step - half,
                            );
                            let (h, water, blown) =
                                self.planet.ground_water_and_sand(self.to(x, y), step);
                            let bend = (x * x + y * y) / (2.0 * self.planet.radius);
                            let deep = water.map_or(-99.0, |w| w.deep);
                            let sea = (-h.value).max(-99.0);
                            *out = [
                                (h.value - base - bend) as f32,
                                blown as f32,
                                deep.max(sea) as f32,
                            ];
                        }
                    }
                });
            }
        });
        Grid { side, step, cells }
    }
}

impl Grid {
    fn half(&self) -> f64 {
        0.5 * (self.side - 1) as f64 * self.step
    }

    fn read(&self, x: f64, y: f64) -> Option<[f32; 3]> {
        let (a, b) = ((x + self.half()) / self.step, (y + self.half()) / self.step);
        let edge = (self.side - 1) as f64;
        if !(0.0..edge).contains(&a) || !(0.0..edge).contains(&b) {
            return None;
        }
        let (i, j) = (a as usize, b as usize);
        let (u, v) = ((a - i as f64) as f32, (b - j as f64) as f32);
        let c = |i: usize, j: usize| self.cells[j * self.side + i];
        let (p, q, r, s) = (c(i, j), c(i + 1, j), c(i, j + 1), c(i + 1, j + 1));
        Some(std::array::from_fn(|n| {
            (p[n] * (1.0 - u) + q[n] * u) * (1.0 - v) + (r[n] * (1.0 - u) + s[n] * u) * v
        }))
    }
}

/// The finest grid that knows a place.
fn read(grids: &[Grid], x: f64, y: f64) -> Option<([f32; 3], f64)> {
    grids.iter().find_map(|g| g.read(x, y).map(|c| (c, g.step)))
}

fn surface(c: [f32; 3]) -> f32 {
    c[0] + c[2].max(0.0)
}

/// Whether the sun reaches a place.
fn lit(grids: &[Grid], x: f64, y: f64, z: f32, sun: Vec3) -> f32 {
    let mut t = 3.0f64;
    let mut open = 1.0f32;
    while t < 4000.0 {
        let (a, b) = (x + f64::from(sun.x) * t, y + f64::from(sun.y) * t);
        let ray = z + sun.z * t as f32;
        let Some((c, step)) = read(grids, a, b) else {
            break;
        };
        open = open.min(0.5 + (ray - surface(c)) / (0.03 * t as f32 + 0.3 * step as f32));
        if open <= 0.0 {
            return 0.0;
        }
        t = t * 1.06 + 0.5 * step;
    }
    open.clamp(0.0, 1.0)
}

fn colour(grids: &[Grid], x: f64, y: f64, sun: Vec3) -> Vec3 {
    let Some((c, step)) = read(grids, x, y) else {
        return Vec3::new(0.6, 0.65, 0.75);
    };
    if c[2] > 0.0 {
        let deep = (c[2] / 4.0).min(1.0);
        return Vec3::new(0.20, 0.36, 0.42).lerp(Vec3::new(0.05, 0.13, 0.20), deep);
    }
    let e = step;
    let h = |x: f64, y: f64| read(grids, x, y).map_or(c[0], |c| surface(c.0));
    let n = Vec3::new(
        h(x - e, y) - h(x + e, y),
        h(x, y - e) - h(x, y + e),
        2.0 * e as f32,
    )
    .normalize();
    let steep = 1.0 - n.z;
    let rock = Vec3::new(0.34, 0.25, 0.19);
    let mut own = if c[1] > 0.0 {
        rock.lerp(Vec3::new(0.86, 0.60, 0.33), (c[1] * 2.2).min(1.0))
    } else {
        rock.lerp(Vec3::new(0.27, 0.21, 0.18), (-c[1] * 1.6).min(1.0))
    };
    // Green where water is near below.
    let near = (1.0 - (-c[2] - 0.4).abs() / 4.0).clamp(0.0, 1.0);
    own = own.lerp(Vec3::new(0.20, 0.30, 0.12), near * 0.85);
    if c[1] < 0.3 {
        own *= 1.0 - (steep * 2.0).min(0.35);
    }
    let direct = n.dot(sun).max(0.0) * lit(grids, x, y, surface(c) + 0.3, sun);
    own * (Vec3::new(1.25, 1.12, 0.92) * direct + Vec3::new(0.24, 0.28, 0.38) * (0.6 + 0.4 * n.z))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let after = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let number = |flag: &str, or: f64| after(flag).and_then(|a| a.parse().ok()).unwrap_or(or);
    let pair = |flag: &str, by: char, or: (f64, f64)| {
        after(flag)
            .and_then(|a| {
                let (x, y) = a.split_once(by)?;
                Some((x.parse().ok()?, y.parse().ok()?))
            })
            .unwrap_or(or)
    };
    let place = args.first().cloned().unwrap_or_default();
    if place.is_empty() || has("--help") {
        println!("{WAYS}");
        return;
    }
    let clock = std::time::Instant::now();
    tc_worldgen::rivers::keep_in(std::env::temp_dir().join("terracognita-rivers"));
    let planet = config::Config::default().world();
    let which = number("--number", 0.0) as usize;
    let sands = planet.sands().expect("a world with wind");
    let at = match place.as_str() {
        "--at" => {
            let (lat, lon) = pair("--at", ',', (0.0, 0.0));
            let (lat, lon) = (lat.to_radians(), lon.to_radians());
            DVec3::new(lat.cos() * lon.sin(), lat.sin(), lat.cos() * lon.cos())
        }
        "oasis" => {
            let mut all = sands.oases(4000);
            all.sort_by(|a, b| b.deep.total_cmp(&a.deep));
            println!("{} hollows down to the water", all.len());
            let wet = |o: &&tc_worldgen::sands::Oasis| {
                let water = planet.ground_and_water(o.at, 4.0).1;
                water.is_some_and(|w| w.deep > 0.3)
            };
            let Some(own) = all.iter().filter(wet).nth(which * 9) else {
                println!("none holds water");
                for o in all.iter().take(8) {
                    println!("{o:?} {:?}", planet.ground_and_water(o.at, 4.0));
                }
                return;
            };
            println!("water {:.0} m down, {:.1} m deep", own.down, own.deep);
            own.at
        }
        form => {
            let form = match form {
                "dunes" => "across",
                "longdunes" => "along",
                form => form,
            };
            let all = sands.places(form);
            println!("{} places", all.len());
            let Some(own) = all.get(all.len() / 5 + which * 7) else {
                println!("{WAYS}");
                return;
            };
            own.0
        }
    };
    let east = DVec3::Y.cross(at).normalize_or(DVec3::X);
    let land = Land {
        north: at.cross(east),
        east,
        at,
        planet: planet.clone(),
    };
    let (ground, water, blown) = planet.ground_water_and_sand(at, 2.0);
    let climate = tc_worldgen::biome::climate(at.as_vec3(), ground.value as f32, planet.pull());
    println!(
        "at {:.3},{:.3}: {:.1} m high, slope {:.2}, sand {blown:.2}, warmth {:.0}, rain {:.2}, water under it {} m down, {:?}",
        at.y.asin().to_degrees(),
        at.x.atan2(at.z).to_degrees(),
        ground.value,
        ground.slope.length() / planet.radius,
        climate.warmth,
        climate.rain,
        sands.down(at).map_or("?".into(), |d| format!("{d:.0}")),
        water.map(|w| w.deep),
    );
    // The clock at midnight here, on the day of the year that is asked for.
    let config = config::Config::default();
    let heavens = Heavens::new(config.heavens(), DVec3::new(0.4, 0.2, 0.9));
    let day = heavens.day();
    let whole = number("--day", 0.0) * day;
    let midnight = (0..288)
        .map(|k| whole + f64::from(k) / 288.0 * day)
        .min_by(|a, b| {
            let high = |t: f64| heavens.sun_at(t).dot(at);
            high(*a).total_cmp(&high(*b))
        })
        .unwrap_or(whole);
    let blows = number("--wind", 3.0);
    let moment = |hour: f64| {
        Moment::new(
            &planet,
            &heavens,
            midnight + hour / 24.0 * day,
            at,
            ground.value.max(0.0),
            0.0,
        )
    };
    let stuff = |blown: f64, slope: f64, over_water: f64| {
        Stuff::of_ground(
            blown,
            f64::from(climate.rain),
            slope,
            f64::from(climate.warmth),
            over_water,
        )
    };
    if has("--ask") {
        println!("hour  sun W/m2  air  ground  feels  0.3 m down  5 m down");
        let spot = Spot {
            faces: at,
            stuff: stuff(blown, 0.0, water.map_or(99.0, |w| -w.deep)),
            open: Open::all(at),
            wind: blows,
            high: 1.7,
            under: None,
            glow: 0.0,
        };
        for hour in (0..24).step_by(2) {
            let now = moment(f64::from(hour));
            let w = now.at(&spot);
            println!(
                "{hour:4}  {:8.0}  {:3.0}  {:6.0}  {:5.0}  {:10.0}  {:8.0}",
                w.sun,
                w.air,
                w.ground,
                w.feels,
                now.ground(&spot, 0.3),
                now.ground(&spot, 5.0)
            );
        }
        return;
    }
    let size = pair("--size", 'x', (960.0, 540.0));
    let (w, h) = (size.0 as usize, size.1 as usize);
    let (rise, bearing) = pair("--sun", ',', (24.0, 250.0));
    let (rise, bearing) = (rise.to_radians(), bearing.to_radians());
    let sun = DVec3::new(
        rise.cos() * bearing.sin(),
        rise.cos() * bearing.cos(),
        rise.sin(),
    )
    .as_vec3();
    let wide = number("--wide", 3000.0);
    let plan = has("--plan");
    let grids = if plan {
        vec![land.grid(700, wide / 699.0)]
    } else {
        vec![
            land.grid(320, 1.5),
            land.grid(460, 6.0),
            land.grid(420, 45.0),
        ]
    };
    println!("ground in {:.1} s", clock.elapsed().as_secs_f64());
    let heat = after("--warm")
        .and_then(|h| h.parse().ok())
        .map(|hour: f64| {
            let now = moment(hour);
            let grid = &grids[if plan { 0 } else { 1 }];
            let side = 230usize;
            let step = 2.0 * grid.half() * 0.995 / side as f64;
            let mut cells = vec![0.0f32; side * side];
            let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
            let rows = std::sync::Mutex::new(cells.chunks_mut(side).enumerate());
            std::thread::scope(|scope| {
                for _ in 0..hands {
                    scope.spawn(|| {
                        loop {
                            let next = rows.lock().expect("nobody fails with it").next();
                            let Some((j, row)) = next else { break };
                            for (i, out) in row.iter_mut().enumerate() {
                                let x = (i as f64 + 0.5 - 0.5 * side as f64) * step;
                                let y = (j as f64 + 0.5 - 0.5 * side as f64) * step;
                                *out = warm(&grids, &land, &now, (x, y), &stuff, blows) as f32;
                            }
                        }
                    });
                }
            });
            let ends = cells
                .iter()
                .fold((f32::MAX, f32::MIN), |(a, b), c| (a.min(*c), b.max(*c)));
            Heat {
                side,
                step,
                cells,
                ends,
            }
        });
    if let Some(heat) = &heat {
        let (low, high) = heat.ends;
        println!("ground from {low:.0} to {high:.0} degrees: blue the coldest, red the hottest");
    }
    // From a third of the way out, looking over the middle.
    let look = number("--look", 60.0).to_radians();
    let up = number("--up", 45.0);
    let back = if up < 5.0 { 0.0 } else { 380.0 + 2.0 * up };
    let ahead = DVec3::new(look.sin(), look.cos(), 0.0);
    let eye = -ahead * back;
    let foot = read(&grids, eye.x, eye.y).map_or(0.0, |c| f64::from(surface(c.0)));
    let eye = DVec3::new(eye.x, eye.y, foot + up.max(1.7));
    let down = number("--down", if up < 5.0 { 3.0 } else { 11.0 }).to_radians();
    let ahead = ahead * down.cos() - DVec3::Z * down.sin();
    let right = ahead.cross(DVec3::Z).normalize();
    let over = right.cross(ahead);
    let mut pixels = vec![255u8; w * h * 4];
    let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
    let rows = std::sync::Mutex::new(pixels.chunks_mut(w * 4).enumerate());
    std::thread::scope(|scope| {
        for _ in 0..hands {
            scope.spawn(|| {
                loop {
                    let next = rows.lock().expect("nobody fails with it").next();
                    let Some((j, row)) = next else { break };
                    for i in 0..w {
                        let c = if plan {
                            let x = (i as f64 / w as f64 - 0.5) * wide;
                            let y = (0.5 * h as f64 - j as f64) / w as f64 * wide;
                            let own = colour(&grids, x, y, sun);
                            heat.as_ref().and_then(|h| h.tint(x, y)).unwrap_or(own)
                        } else {
                            let a = (2.0 * (i as f64 + 0.5) / w as f64 - 1.0) * 0.70;
                            let b = (1.0 - 2.0 * (j as f64 + 0.5) / h as f64) * 0.70 * h as f64
                                / w as f64;
                            seen(&grids, eye, (ahead + right * a + over * b).normalize(), sun)
                        };
                        let c = c * 0.9 / (c * 0.45 + 0.75);
                        for n in 0..3 {
                            row[i * 4 + n] = (c[n].clamp(0.0, 1.0).powf(1.0 / 1.9) * 255.0) as u8;
                        }
                    }
                }
            });
        }
    });
    let out = after("--out").unwrap_or_else(|| "quick.png".into());
    let file = std::fs::File::create(&out).expect("a file to write to");
    let mut encoder = png::Encoder::new(file, w as u32, h as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut to| to.write_image_data(&pixels))
        .expect("the picture written");
    println!("saved {out} after {:.1} s", clock.elapsed().as_secs_f64());
}

/// How hot the ground is, on a square grid.
struct Heat {
    side: usize,
    step: f64,
    cells: Vec<f32>,
    /// The coldest and the hottest.
    ends: (f32, f32),
}

impl Heat {
    fn tint(&self, x: f64, y: f64) -> Option<Vec3> {
        let at = |v: f64| (v / self.step + 0.5 * self.side as f64).floor();
        let (i, j) = (at(x), at(y));
        let inside = 0.0..self.side as f64;
        if !inside.contains(&i) || !inside.contains(&j) {
            return None;
        }
        let (low, high) = self.ends;
        let t = (self.cells[j as usize * self.side + i as usize] - low) / (high - low).max(0.1);
        const TINTS: [Vec3; 5] = [
            Vec3::new(0.03, 0.05, 0.25),
            Vec3::new(0.05, 0.35, 0.55),
            Vec3::new(0.45, 0.55, 0.25),
            Vec3::new(0.95, 0.50, 0.08),
            Vec3::new(0.90, 0.08, 0.03),
        ];
        let k = (t * 4.0).clamp(0.0, 3.999);
        Some(TINTS[k as usize].lerp(TINTS[k as usize + 1], k.fract()))
    }
}

/// The warmth of the ground at a place on the grids, with its own shade.
fn warm(
    grids: &[Grid],
    land: &Land,
    now: &Moment,
    (x, y): (f64, f64),
    stuff: &dyn Fn(f64, f64, f64) -> Stuff,
    wind: f64,
) -> f64 {
    let Some((c, step)) = read(grids, x, y) else {
        return 0.0;
    };
    let h = |x: f64, y: f64| read(grids, x, y).map_or(c[0], |c| surface(c.0));
    let e = step;
    let lean = Vec3::new(
        h(x - e, y) - h(x + e, y),
        h(x, y - e) - h(x, y + e),
        2.0 * e as f32,
    );
    let n = lean.normalize().as_dvec3();
    let open = Open::seen(land.at, |way| {
        let (a, b, up) = (way.dot(land.east), way.dot(land.north), way.dot(land.at));
        let mut t = 2.0 * step;
        while t < 3000.0 {
            let Some((c, _)) = read(grids, x + a * t, y + b * t) else {
                break;
            };
            if f64::from(surface(c)) > f64::from(h(x, y)) + 0.3 + up * t {
                return false;
            }
            t = t * 1.12 + 0.5 * step;
        }
        true
    });
    let slope = f64::from(lean.x.hypot(lean.y) / lean.z);
    let spot = Spot {
        faces: land.east * n.x + land.north * n.y + land.at * n.z,
        stuff: stuff(f64::from(c[1]), slope, f64::from(-c[2])),
        open,
        wind,
        high: 1.7,
        under: None,
        glow: 0.0,
    };
    now.ground(&spot, 0.0)
}

/// What a ray from the eye meets.
fn seen(grids: &[Grid], eye: DVec3, ray: DVec3, sun: Vec3) -> Vec3 {
    let sky = Vec3::new(0.55, 0.68, 0.90).lerp(
        Vec3::new(0.22, 0.38, 0.75),
        (ray.z as f32 * 2.2).clamp(0.0, 1.0),
    );
    let mut t = 0.6f64;
    let mut last = t;
    while t < 9000.0 {
        let p = eye + ray * t;
        let Some((c, step)) = read(grids, p.x, p.y) else {
            break;
        };
        let gap = p.z - f64::from(surface(c));
        if gap < 0.0 {
            let (mut a, mut b) = (last, t);
            for _ in 0..12 {
                let m = 0.5 * (a + b);
                let q = eye + ray * m;
                let under = read(grids, q.x, q.y).is_none_or(|c| q.z < f64::from(surface(c.0)));
                if under { b = m } else { a = m }
            }
            let q = eye + ray * b;
            let own = colour(grids, q.x, q.y, sun);
            let far = (1.0 - (-b / 9000.0).exp()) as f32;
            return own.lerp(Vec3::new(0.62, 0.66, 0.74), far * 0.8);
        }
        last = t;
        t += (0.35 * gap).max(0.12 * step + 0.0015 * t);
    }
    sky
}
