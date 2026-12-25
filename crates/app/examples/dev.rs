//! Tools for those who build this: finding things in a world, and looking
//! at them. See `docs/dev-tools.md`.
//!
//!   cargo run --release -p terracognita --example dev -- find eruptions
//!   cargo run --release -p terracognita --example dev -- map 3 --hours 12
//!   cargo run --release -p terracognita --example dev -- look 3 --night

use glam::DVec3;
use tc_render::{Asked, BackendChoice, OffscreenTarget, RETRO};
use tc_worldgen::Planet;
use tc_worldgen::flows::Coming;
use terracognita::{camera, config, headless, planet};

const YEAR: f64 = 31_557_600.0;
const USAGE: &str = "\
dev find eruptions [N] [--runny] [--land]   the eruptions to come, soonest first
dev find volcanoes [N]                      the volcanoes, by their number
dev buildings [--tall M] [--out FILE.png]   every ready building of the lab, from two sides
dev map  E [--hours H] [--out FILE.png]     eruption E's lava from above
dev look E [--hours H] [--day|--night] [--stand front,beside,above,vent]
           [--up METRES] [--size WxH] [--out FOLDER]   pictures of eruption E
E is the number in the first column of `find eruptions`.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let after = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let number = |at: usize, or: usize| args.get(at).and_then(|a| a.parse().ok()).unwrap_or(or);
    let config = config::Config::default();
    match (
        args.first().map(String::as_str),
        args.get(1).map(String::as_str),
    ) {
        (Some("find"), Some("eruptions")) => {
            find_eruptions(
                &config.world(),
                number(2, 20),
                has("--runny"),
                has("--land"),
            );
        }
        (Some("buildings"), _) => {
            // Every ready building from two sides, on one sheet.
            let out = after("--out").unwrap_or_else(|| "buildings.png".into());
            let tall = after("--tall").and_then(|t| t.parse().ok()).unwrap_or(1.7);
            let ready = tc_worldgen::built::Building::ready();
            let (w, h) = (480usize, 400usize);
            let mut sheet = vec![0u8; 2 * w * ready.len() * h * 4];
            for (row, (name, building)) in ready.iter().enumerate() {
                println!("{}: {name}; faults {:?}", row + 1, building.faults());
                for (col, turn) in [28.0f32, 215.0].into_iter().enumerate() {
                    let one =
                        terracognita::build_lab::picture(building, turn, 14.0, tall, (w, h), true);
                    for y in 0..h {
                        let to = ((row * h + y) * 2 * w + col * w) * 4;
                        sheet[to..to + w * 4].copy_from_slice(&one[y * w * 4..(y + 1) * w * 4]);
                    }
                }
            }
            save(&out, (2 * w as u32, (ready.len() * h) as u32), &sheet);
        }
        (Some("find"), Some("volcanoes")) => find_volcanoes(&config.world(), number(2, 20)),
        (Some("map"), Some(_)) => {
            let hours = after("--hours")
                .and_then(|h| h.parse().ok())
                .unwrap_or(10.0);
            let out = after("--out").unwrap_or_else(|| "lava-map.png".into());
            map(&config.world(), number(1, 0), hours, &out);
        }
        (Some("look"), Some(_)) => {
            let hours = after("--hours")
                .and_then(|h| h.parse().ok())
                .unwrap_or(10.0);
            let light = if has("--night") {
                Some(false)
            } else if has("--day") {
                Some(true)
            } else {
                None
            };
            let stands = after("--stand").unwrap_or_else(|| "front,beside".into());
            let up = after("--up").and_then(|u| u.parse().ok()).unwrap_or(3.0);
            let size = after("--size")
                .and_then(|s| {
                    let (w, h) = s.split_once('x')?;
                    Some((w.parse().ok()?, h.parse().ok()?))
                })
                .unwrap_or((960, 540));
            let out = after("--out").unwrap_or_else(|| "looks".into());
            look(&config, number(1, 0), hours, light, &stands, up, size, &out);
        }
        _ => println!("{USAGE}"),
    }
}

/// The eruptions to come, soonest first. An eruption's number is its place
/// in this list, whatever is left out of what is printed.
fn eruptions(planet: &Planet) -> Vec<Coming> {
    let mut all = planet.flows().map(|f| f.coming.clone()).unwrap_or_default();
    all.sort_by(|a, b| a.when.total_cmp(&b.when));
    all
}

/// Degrees north and east of a direction.
fn place(d: DVec3) -> (f64, f64) {
    (d.y.asin().to_degrees(), d.x.atan2(d.z).to_degrees())
}

fn find_eruptions(planet: &Planet, most: usize, runny: bool, land: bool) {
    println!("   #   in days   north    east   ground m   m3/s  silica  lasts days");
    let mut shown = 0;
    for (i, e) in eruptions(planet).iter().enumerate() {
        let ground = planet.ground(e.vent, 200.0).value;
        if (runny && e.silica >= 54.0) || (land && ground <= 0.0) {
            continue;
        }
        let (north, east) = place(e.vent);
        println!(
            "{i:4} {:9.1} {north:7.2} {east:7.2} {ground:10.0} {:6.1} {:7.1} {:11.1}",
            e.when * 365.25,
            e.rate,
            e.silica,
            e.lasts / 86_400.0
        );
        shown += 1;
        if shown == most {
            break;
        }
    }
}

fn find_volcanoes(planet: &Planet, most: usize) {
    let Some(volcanoes) = planet.volcanoes() else {
        println!("This world has no volcanoes.");
        return;
    };
    println!("   #   north    east   rises m  hole m  silica  source     next eruption in years");
    let mut shown = 0;
    for (i, m) in volcanoes.mounts.iter().enumerate() {
        let Some(shape) = volcanoes.shape(i) else {
            continue;
        };
        if shown == most {
            break;
        }
        shown += 1;
        let (north, east) = place(m.at);
        let next = m
            .eruption(m.before(0.0))
            .map_or("-".to_string(), |e| format!("{:.2}", e.when));
        println!(
            "{i:4} {north:7.2} {east:7.2} {:9.0} {:7.0} {:7.1}  {:<10} {next}",
            shape.rise,
            shape.hole.0,
            m.silica(),
            format!("{:?}", m.source)
        );
    }
}

/// Steps an eruption's lava to so many hours in and says where it lies:
/// the cell furthest from the vent, the open cell furthest from it, how
/// many cells, how thick at most.
struct Lies {
    front: (f64, f64),
    hot: (f64, f64),
    far: f64,
    cells: usize,
    thick: f64,
}

fn step_to(planet: &Planet, e: &Coming, clock: f64) -> Lies {
    planet.live().watch(e.vent);
    planet.set_years(clock / YEAR);
    let began = std::time::Instant::now();
    while planet.live().advance(planet, 5000) > 0 {}
    let (east, north) = axes(e.vent);
    let at = |x: f64, y: f64| (e.vent + (east * x + north * y) / planet.radius).normalize();
    let mut lies = Lies {
        front: (0.0, 0.0),
        hot: (0.0, 0.0),
        far: 0.0,
        cells: 0,
        thick: 0.0,
    };
    let mut hot_far = 0.0;
    for j in -125..125 {
        for i in -125..125 {
            let (x, y) = (f64::from(i) * 40.0, f64::from(j) * 40.0);
            let Some((lay, state, _)) = planet.live().at(at(x, y), planet.radius) else {
                continue;
            };
            if lay.value > 0.1 {
                lies.cells += 1;
                lies.thick = lies.thick.max(lay.value);
                let d = x.hypot(y);
                if d > lies.far {
                    (lies.far, lies.front) = (d, (x, y));
                }
                if state > 0.8 && d >= hot_far {
                    (hot_far, lies.hot) = (d, (x, y));
                }
            }
        }
    }
    println!(
        "lava: {} cells of 40 m, to {:.0} m from the vent, at most {:.1} m thick, open lava to {hot_far:.0} m; stepped in {:.1} s",
        lies.cells,
        lies.far,
        lies.thick,
        began.elapsed().as_secs_f64()
    );
    lies
}

fn axes(vent: DVec3) -> (DVec3, DVec3) {
    let east = DVec3::Y.cross(vent).normalize();
    (east, vent.cross(east))
}

fn chosen(planet: &Planet, which: usize) -> Option<Coming> {
    let e = eruptions(planet).get(which).cloned();
    match &e {
        Some(e) => println!(
            "eruption {which}: in {:.1} days, {:.1} m3/s for {:.1} days, silica {:.1}, vent at {:.0} m",
            e.when * 365.25,
            e.rate,
            e.lasts / 86_400.0,
            e.silica,
            planet.ground(e.vent, 200.0).value
        ),
        None => println!("No eruption has that number."),
    }
    e
}

fn save(path: &str, size: (u32, u32), pixels: &[u8]) {
    let file = std::fs::File::create(path).expect("a file to write the picture to");
    let mut encoder = png::Encoder::new(file, size.0, size.1);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(pixels))
        .expect("the picture written");
    println!("saved {path}");
}

/// The lava from above, north up, as wide as shows all of it. Open lava yellow to
/// orange, skinned lava dark red, set stone black, on grey ground shaded
/// by its height.
fn map(planet: &Planet, which: usize, hours: f64, out: &str) {
    let Some(e) = chosen(planet, which) else {
        return;
    };
    let lies = step_to(planet, &e, e.when * YEAR + hours * 3600.0);
    let (east, north) = axes(e.vent);
    let side = 500u32;
    // As wide as shows all the lava with room round it.
    let across = (2.6 * lies.far).max(1000.0);
    let step = across / f64::from(side);
    println!("the picture is {across:.0} m across, north up, a white mark at the vent");
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    let high = planet.ground(e.vent, 40.0).value;
    for py in 0..side {
        for px in 0..side {
            let x = (f64::from(px) - 250.0) * step;
            let y = (250.0 - f64::from(py)) * step;
            let d = (e.vent + (east * x + north * y) / planet.radius).normalize();
            let shade =
                (0.62 + (planet.ground(d, 40.0).value - high) / (0.2 * across)).clamp(0.4, 0.9);
            let mut rgb = [shade, shade * 0.97, shade * 0.9];
            if let Some((lay, state, _)) = planet.live().at(d, planet.radius)
                && lay.value > 0.05
            {
                let state = f64::from(state);
                rgb = if state > 0.8 {
                    [1.0, 0.45 + 2.0 * (state - 0.8), 0.1]
                } else if state > 0.45 {
                    [0.25 + 1.3 * (state - 0.45), 0.06, 0.03]
                } else {
                    [0.0, 0.0, 0.0]
                };
            }
            if (px.abs_diff(250) < 2 && py.abs_diff(250) < 7)
                || (py.abs_diff(250) < 2 && px.abs_diff(250) < 7)
            {
                rgb = [1.0, 1.0, 1.0];
            }
            pixels.extend(rgb.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8));
            pixels.push(255);
        }
    }
    save(out, (side, side), &pixels);
}

#[allow(clippy::too_many_arguments)]
fn look(
    config: &config::Config,
    which: usize,
    hours: f64,
    light: Option<bool>,
    stands: &str,
    up: f64,
    size: (u32, u32),
    out: &str,
) {
    let choice = if cfg!(windows) {
        BackendChoice::Dx12
    } else {
        BackendChoice::Vulkan
    };
    let gpu = headless::open(choice, true).expect("a graphics system to draw with");
    let radius = config.world().radius;
    let settings = planet::streaming_settings(&config.world(), &config.terrain);
    let mut world = planet::PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        config.world(),
        settings,
        config.heavens(),
        config.sky.size,
        9.0,
    );
    world.look = RETRO[0].look;
    world.retro = Some(0);
    // For trying the fewer lines of a slower card (see `ease.rs`).
    world.lines = std::env::var("TC_LINES")
        .ok()
        .and_then(|l| l.parse().ok())
        .unwrap_or(1.0);
    world.shading = config.shading();
    world.asked = Asked::Clear;
    let planet = world.planet.clone();
    let Some(e) = chosen(&planet, which) else {
        return;
    };
    // The moment: so many hours in, moved on to day or to night if asked.
    let mut clock = e.when * YEAR + hours * 3600.0;
    if let Some(day) = light {
        while clock < e.when * YEAR + e.lasts {
            let sun = world.heavens.at(clock).sun.dot(e.vent);
            if (day && sun > 0.3) || (!day && sun < -0.25) {
                break;
            }
            clock += 600.0;
        }
    }
    println!(
        "{:.1} hours in, sun {:+.2} (above 0 is day)",
        (clock - e.when * YEAR) / 3600.0,
        world.heavens.at(clock).sun.dot(e.vent)
    );
    world.set_clock(clock);
    let lies = step_to(&planet, &e, clock);
    let (east, north) = axes(e.vent);
    let at = |p: (f64, f64)| (e.vent + (east * p.0 + north * p.1) / radius).normalize();
    let out_by = |p: (f64, f64), by: f64| {
        let d = p.0.hypot(p.1).max(1.0);
        (p.0 + p.0 / d * by, p.1 + p.1 / d * by)
    };
    let d = lies.hot.0.hypot(lies.hot.1).max(1.0);
    let aside = (
        lies.hot.0 - lies.hot.1 / d * 14.0,
        lies.hot.1 + lies.hot.0 / d * 14.0,
    );
    std::fs::create_dir_all(out).expect("a folder for the pictures");
    for stand in stands.split(',') {
        // Where from, how high, towards what, how steeply.
        let (from, high, to, pitch) = match stand {
            "front" => (at(out_by(lies.front, 15.0)), up, e.vent, 0.0),
            "beside" => (at(aside), up, at(lies.hot), -15.0),
            "above" => (
                at(out_by(lies.front, 400.0)),
                300.0,
                at((0.5 * lies.front.0, 0.5 * lies.front.1)),
                -35.0,
            ),
            "vent" => (at(out_by((1.0, 0.0), 120.0)), up, e.vent, 0.0),
            other => {
                println!("no stand called {other}: front, beside, above, vent");
                continue;
            }
        };
        let frame = tc_coords::LocalFrame::on_sphere(from, radius);
        let towards = to - from;
        let bearing = towards
            .dot(frame.east)
            .atan2(towards.dot(frame.north))
            .to_degrees();
        let ground = world.true_height(from);
        let eye = camera::Camera::new(
            &frame,
            frame.at(0.0, 0.0, ground.max(0.0) + high),
            bearing,
            pitch,
            1.0,
        );
        let view = eye.view(world.place(eye.pos).up, 62.0);
        world.time = 100.0;
        let began = std::time::Instant::now();
        let pixels = headless::draw_planet(&gpu, &mut world, &view, size).expect("a picture");
        save(&format!("{out}/{stand}.png"), size, &pixels);
        println!("  drawn in {:.0} s", began.elapsed().as_secs_f64());
    }
}
