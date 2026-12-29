//! Measures what no other benchmark covers: every sort of place there is to
//! stand in, the beasts, and the work the program does by itself.
//!
//! The journey (`benchmark.rs`) tells how smooth a flight over the land and
//! the sea is, and what clouds, shadows and the like cost there; the lava has
//! `lava_bench.rs`. This one stands still in each of the other places and
//! draws the same picture again and again, so that two runs can be compared
//! line by line.

use crate::benchmark::SIZE;
use crate::camera::{Camera, EYE_HEIGHT};
use crate::config::Config;
use crate::planet::{InCave, PlanetWorld, Wood};
use crate::wildlife::{Asked, Life};
use glam::DVec3;
use std::hint::black_box;
use std::time::Instant;
use tc_coords::{LocalFrame, WorldPos};
use tc_render::{Gpu, OffscreenTarget};
use tc_worldgen::beast::delver::life::Cave as Room;
use tc_worldgen::beast::delver::{Country, Delver, Kin};
use tc_worldgen::beast::fish::{Fish, Stock, life::Sea};
use tc_worldgen::caves::Cause;
use tc_worldgen::countries::Country as Under;
use tc_worldgen::{PatchData, PatchId, biome};

/// As many beasts at once as are measured.
const HERDS: [usize; 3] = [10, 30, 48];

/// The places whose picture is taken apart: the slowest, and the commonest.
const TAKEN_APART: [&str; 3] = ["Airliner", "Ground", "Moon"];

/// Milliseconds that one run of it takes: the middle one of many.
fn takes(times: usize, mut what: impl FnMut()) -> f64 {
    let mut all: Vec<f64> = (0..times)
        .map(|_| {
            let began = Instant::now();
            what();
            began.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    all.sort_by(f64::total_cmp);
    all[all.len() / 2]
}

fn made(gpu: &Gpu, config: &Config) -> PlanetWorld {
    let planet = config.world();
    let settings = crate::planet::streaming_settings(&planet, &config.terrain);
    let mut world = PlanetWorld::new(
        gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        9.0,
    );
    world.squares = config.ground.squares;
    world.clouds = config.weather.clouds;
    world.rain = config.weather.rain;
    world.exposure = config.exposure();
    world.shading = config.shading();
    world.look = tc_render::RETRO[0].look;
    world.retro = Some(0);
    world
}

/// All that is drawn, line by line as it is measured: `say` is handed each
/// part, so that one that fails takes none of what came before it.
/// `only` keeps the places whose name holds one of its parts, between commas.
pub fn report(gpu: &Gpu, config: &Config, only: &str, mut say: impl FnMut(&str)) {
    let wanted = |name: &str| only.split(',').any(|part| name.contains(part));
    let mut world = made(gpu, config);
    let start = world.viewpoints[4].camera.pos;
    say(&format!(
        "  Standing in every sort of place, {} x {}\n    {:<34} {:>9} {:>7} {:>10} {:>10} {:>10}\n",
        SIZE.0, SIZE.1, "", "picture", "a second", "to load", "program", "patches"
    ));
    let mut places: Vec<(String, Camera)> = Vec::new();
    for v in &world.viewpoints {
        places.push((v.name.into(), v.camera.clone()));
    }
    for (name, kind) in [
        ("Dense wood", Wood::Dense),
        ("Single trees", Wood::Sparse),
        ("Fungal wood", Wood::Fungal),
    ] {
        if !wanted(name) {
            continue;
        }
        println!("Looking for: {name}");
        if let Some(c) = world.find_wood(kind) {
            places.push((name.into(), c));
        }
    }
    for (name, cause) in [
        ("limestone", Cause::Water),
        ("gypsum", Cause::Below),
        ("quartz", Cause::Veins),
        ("lava tube", Cause::Lava),
        ("frost", Cause::Frost),
    ] {
        for (spot, at) in [("mouth", InCave::Mouth), ("hall", InCave::Hall)] {
            let name = format!("Cave, {name}: {spot}");
            if !wanted(&name) {
                continue;
            }
            println!("Looking for: {name}");
            if let Some((c, _)) = world.cave_watch(start, Some(cause), 0, at) {
                places.push((name, c));
            }
        }
    }
    // The countries under the ground, each in the first of the nearest caves
    // that has it.
    for which in [
        Under::Skylight,
        Under::IcePocket,
        Under::Slime,
        Under::Sour,
        Under::HotRoom,
        Under::LakeShore,
        Under::FungusWood,
        Under::Dripstone,
    ] {
        let name = format!("Under the ground: {}", which.name());
        if !wanted(&name) {
            continue;
        }
        println!("Looking for: {name}");
        let there = |over| world.cave_watch(start, None, over, InCave::Country(which, 0));
        if let Some((c, _)) = (0..8).find_map(there) {
            places.push((name, c));
        }
    }
    if wanted("Beside the wormhole")
        && let (Some(c), _) = world.gate_watch(start, true)
    {
        places.push(("Beside the wormhole".into(), c));
    }
    for (name, which) in [("Volcano by a shore", 1), ("Volcano, an island", 2)] {
        if wanted(name)
            && let Some((c, _)) = world.volcano_watch(start, which)
        {
            places.push((name.into(), c));
        }
    }
    let all = places.iter().filter(|p| wanted(&p.0)).count();
    for (n, (name, camera)) in places.iter().filter(|p| wanted(&p.0)).enumerate() {
        println!("Place {} of {all}: {name}", n + 1);
        say(&one(gpu, &mut world, config, name, camera, 0.75));
    }
    for name in TAKEN_APART {
        if let Some((_, camera)) = places.iter().find(|p| p.0 == name && wanted(&p.0)) {
            say(&apart(gpu, &mut world, config, name, camera));
        }
    }
    // Night, and what falls from the sky, where the ground is that all know.
    let ground = world.viewpoints[4].camera.clone();
    if wanted("Ground, at night") {
        say(&one(
            gpu,
            &mut world,
            config,
            "Ground, at night",
            &ground,
            -0.75,
        ));
    }
    for asked in tc_render::Asked::ALL {
        world.asked = asked.0;
        let name = format!("Ground: {}", asked.1);
        if !wanted(&name) {
            continue;
        }
        say(&one(gpu, &mut world, config, &name, &ground, 0.75));
    }
    world.asked = Default::default();
    if wanted("Beasts") {
        say(&beasts(gpu, &mut world, config));
    }
    if wanted("Beneath") {
        say("\n  The world beneath\n");
        let home = world.going(&config.terrain);
        let mut below = PlanetWorld::beneath(gpu, OffscreenTarget::FORMAT, home);
        let shore = below.viewpoints[0].camera.clone();
        say(&one(gpu, &mut below, config, "On its shore", &shore, 0.75));
    }
    if wanted("Moon") {
        say(&moon(gpu, &mut world, config));
    }
}

/// What the picture of one place is made of: each thing left out in turn.
/// What is left out may uncover something else, so the parts need not add up.
fn apart(
    gpu: &Gpu,
    world: &mut PlanetWorld,
    config: &Config,
    name: &str,
    camera: &Camera,
) -> String {
    let view = camera.view(camera.pos.0.normalize(), config.camera.field_of_view);
    world.settle(gpu, view.pos);
    let time = |world: &mut PlanetWorld, line, size| {
        crate::benchmark::leave_out(world, line, config.exposure(), config.shading());
        crate::headless::time_planet(gpu, world, &view, size)
    };
    let whole = time(world, None, SIZE);
    let mut text = format!("\n  Taken apart: {name}, {whole:.2} ms\n");
    for (i, line) in crate::benchmark::COSTS.iter().enumerate().skip(1) {
        if i == crate::benchmark::EVERY_PIXEL {
            continue;
        }
        let ms = time(world, Some(i), SIZE);
        text += &format!("    {line:<34} {ms:>6.2} ms {:>+7.2}\n", ms - whole);
    }
    // What is left with hardly any pixels is the shapes, and what is made
    // once for the whole picture.
    let few = time(world, None, (SIZE.0 / 16, SIZE.1 / 16));
    text += &format!("    {:<34} {few:>6.2} ms\n\n", "Hardly any pixels");
    text
}

/// One place: the picture, how long its land took to come, and what the
/// program does for each picture beside the drawing.
fn one(
    gpu: &Gpu,
    world: &mut PlanetWorld,
    config: &Config,
    name: &str,
    camera: &Camera,
    sun: f64,
) -> String {
    let up = camera.pos.0.normalize();
    if world.moon.is_none() {
        world.set_clock(world.clock_when(up, sun, true));
    }
    let view = camera.view(up, config.camera.field_of_view);
    let began = Instant::now();
    world.settle(gpu, view.pos);
    // The gate's far side is looked for beside the drawing: once is enough.
    world.show(Default::default(), view.pos);
    let loaded = began.elapsed().as_secs_f64();
    let picture = crate::headless::time_planet(gpu, world, &view, SIZE);
    let mut now = 1.0e6;
    let program = takes(40, || {
        now += 1.0 / 60.0;
        world.update(gpu, view.pos, now);
        black_box((world.draw_list(), world.conditions(view.pos)));
    });
    format!(
        "    {name:<34} {picture:>6.2} ms {:>6.0} {loaded:>8.1} s {program:>7.2} ms {:>10}\n",
        1000.0 / picture,
        world.renderer.patches_drawn()
    )
}

/// The beasts: what thinking, shaping, sending and drawing them costs.
fn beasts(gpu: &Gpu, world: &mut PlanetWorld, config: &Config) -> String {
    let mut text = String::from("\n  Beasts, all in view and awake\n");
    let camera = match world.beast_watch(world.viewpoints[4].camera.pos, None) {
        Some((c, _)) => c,
        None => world.viewpoints[4].camera.clone(),
    };
    let up = camera.pos.0.normalize();
    world.set_clock(world.clock_when(up, 0.75, true));
    let view = camera.view(up, config.camera.field_of_view);
    world.settle(gpu, view.pos);
    world.show(Default::default(), view.pos);
    let bare = crate::headless::time_planet(gpu, world, &view, SIZE);
    let began = Instant::now();
    let (_, skins) = Life::new(&world.planet);
    text += &format!(
        "    Their skins painted, once, in the background: {:.1} s\n",
        began.elapsed().as_secs_f64()
    );
    world.dress(gpu, skins);
    text += &format!(
        "    {:<8} {:>11} {:>11} {:>11} {:>12} {:>10}\n",
        "", "thinking", "shapes", "worst", "drawing", "corners"
    );
    for many in HERDS {
        let (mut life, _) = Life::new(&world.planet);
        let ahead = (view.pos.0 + view.forward * 24.0).normalize();
        life.wild.gathers(ahead, many, 0.0);
        let (mut thought, mut shaped, mut worst) = (Vec::new(), Vec::new(), 0.0f32);
        for n in 0..450 {
            let told = life.tells(&asks(world, view.pos, view.forward, n));
            if n > 60 {
                // It thinks fifteen times a second and not for each picture.
                if told.thought > 0.02 {
                    thought.push(told.thought);
                }
                shaped.push(told.shaped);
                worst = worst.max(told.thought + told.shaped);
            }
            world.show(told.herd, view.pos);
        }
        let mid = |v: &mut Vec<f32>| {
            v.sort_by(f32::total_cmp);
            v.get(v.len() / 2).copied().unwrap_or(0.0)
        };
        let with = crate::headless::time_planet(gpu, world, &view, SIZE);
        text += &format!(
            "    {:<8} {:>8.2} ms {:>8.2} ms {worst:>8.2} ms {:>+9.2} ms {:>10}\n",
            life.wild.alive(),
            mid(&mut thought),
            mid(&mut shaped),
            with - bare,
            world.renderer.beasts_drawn()
        );
    }
    world.show(Default::default(), view.pos);
    text += "    (Thinking and shapes run beside the drawing, on a thread of their own.)\n";
    text
}

fn asks(world: &PlanetWorld, eye: WorldPos, forward: DVec3, n: u32) -> Asked {
    Asked {
        going: DVec3::ZERO,
        ..world.asks_beasts(eye, forward, f64::from(n) / 60.0)
    }
}

/// The moon one can stand on, with the planet in its sky.
fn moon(gpu: &Gpu, world: &mut PlanetWorld, config: &Config) -> String {
    const WHICH: usize = 2;
    let began = Instant::now();
    let format = OffscreenTarget::FORMAT;
    let going = crate::away::going(world, WHICH, &config.terrain);
    let made = crate::away::Made::new(gpu, format, going, WHICH);
    let mut away = crate::away::Away::to(gpu, format, world, made);
    let mut text = format!(
        "\n  On the moon (made in {:.1} s)\n",
        began.elapsed().as_secs_f64()
    );
    let site = *world.planet.gate();
    let frame = LocalFrame::on_sphere(site.up, world.planet.radius);
    let camera = Camera::new(
        &frame,
        frame.at(0.0, -12.0, site.floor + EYE_HEIGHT),
        0.0,
        4.0,
        5.0,
    );
    text += &one(gpu, world, config, "Beside its wormhole", &camera, 0.0);
    let mut now = 0.0;
    let portrait = takes(5, || {
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        now += 100.0;
        away.paint(gpu, &mut encoder, world, camera.pos, now);
        gpu.queue.submit([encoder.finish()]);
        let _ = (gpu.device).poll(tc_render::wgpu::PollType::wait_indefinitely());
    });
    text += &format!("    The planet's portrait in its sky   {portrait:.2} ms, now and then\n");
    text
}

/// What the program does without the card, on one thread.
pub fn alone(config: &Config) -> String {
    let began = Instant::now();
    let planet = config.world();
    let mut text = format!(
        "  Without the card, one thread\n    {:<46} {:>10.2} s\n",
        "The world made",
        began.elapsed().as_secs_f64()
    );
    let mut line = |name: &str, ms: f64| {
        let (n, unit) = if ms < 0.1 {
            (ms * 1000.0, "us")
        } else {
            (ms, "ms")
        };
        text += &format!("    {name:<46} {n:>10.2} {unit}\n");
    };
    let ways: Vec<DVec3> = (0..2000)
        .map(|n| {
            let y = 0.95 - 1.9 * f64::from(n) / 2000.0;
            let (s, c) = (f64::from(n) * 2.399_963).sin_cos();
            let r = (1.0 - y * y).sqrt();
            DVec3::new(r * c, y, r * s)
        })
        .collect();
    let many = ways.len() as f64;
    for (name, spacing) in [
        ("Height of one place, fine", 0.7),
        ("Height of one place, coarse", 200.0),
    ] {
        let all = takes(5, || {
            for w in &ways {
                black_box(planet.height(*w, spacing));
            }
        });
        line(name, all / many);
    }
    let all = takes(5, || {
        for w in &ways {
            black_box(biome::climate(w.as_vec3(), 100.0, planet.pull()));
        }
    });
    line("Climate of one place", all / many);
    let land: Vec<DVec3> = (ways.iter().copied())
        .filter(|w| (5.0..1500.0).contains(&planet.height(*w, 200.0).value))
        .take(12)
        .collect();
    let finest = crate::planet::streaming_settings(&planet, &config.terrain).max_level;
    for (name, level) in [
        ("A patch of ground, far (level 8)", 8),
        ("A patch of ground, near", finest.saturating_sub(4)),
        ("A patch of ground, finest, with its plants", finest),
    ] {
        let mut next = land.iter().cycle();
        let ms = takes(land.len().max(1), || {
            if let Some(w) = next.next() {
                black_box(PatchData::generate(&planet, PatchId::containing(*w, level)));
            }
        });
        line(name, ms);
    }
    let mut next = land.iter().cycle();
    let ms = takes(land.len().max(1), || {
        if let Some(w) = next.next() {
            black_box(planet.caves_near(*w, 3000.0));
        }
    });
    line("Caves within 3 km looked for", ms);
    line(
        "The gate's place chosen",
        takes(1, || {
            black_box(planet.gate());
        }),
    );

    // Those that are made and wait to be let into the world.
    let pull = planet.pull();
    text += "\n  Not in the world yet: a room of a cave, and a sea\n";
    let mut line = |name: String, ms: f64| {
        text += &format!("    {name:<46} {ms:>10.3} ms\n");
    };
    for country in [Country::LakeShore, Country::FungusWood] {
        let mut room = Room::new(country, 7);
        room.pulls(pull);
        for _ in 0..90 {
            room.step(1.0 / 30.0);
        }
        let there = room.bodies.len();
        let ms = takes(200, || room.step(1.0 / 60.0));
        line(format!("{country:?}: {there} think and go, a picture"), ms);
        let kinds = Kin::ALL.map(|k| Delver::made(k.genes()));
        let ms = takes(60, || {
            for n in 0..room.bodies.len() {
                if room.bodies[n].genes.rare.swarm == 0 {
                    black_box(kinds[room.bodies[n].kin].faces(&room.held(n)));
                }
            }
        });
        line(format!("{country:?}: their shapes"), ms);
    }
    let mut sea = Sea::new(3);
    let mut fish = Vec::new();
    for stock in Stock::ALL.into_iter().step_by(8) {
        let genes = stock.genes();
        fish.push(Fish::made(genes));
        sea.add(genes, 5);
    }
    sea.lives(3.0);
    let ms = takes(200, || sea.lives(1.0 / 60.0));
    line(format!("{} fish swim, a picture", sea.fish.len()), ms);
    let ms = takes(40, || {
        for n in 0..sea.fish.len() {
            black_box(fish[sea.fish[n].breed].bent(&sea.held(n)));
        }
    });
    line("their shapes".into(), ms);
    text
}
