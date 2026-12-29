//! Woods as they are seen from the air: looks at one wood from several heights,
//! and says how much is drawn for it.
//! `cargo run --release --example woods -- FOLDER [width] [crowns|spires|rocks] [metres up]`

use glam::DVec3;
use tc_coords::LocalFrame;
use tc_render::{BackendChoice, OffscreenTarget};
use tc_worldgen::{PatchData, PatchId};
use terracognita::camera::Camera;
use terracognita::config::Config;
use terracognita::headless;
use terracognita::planet::{PlanetWorld, streaming_settings};

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let folder = args.next().ok_or("where to?")?;
    let wide: u32 = args.next().and_then(|w| w.parse().ok()).unwrap_or(640);
    let size = (wide, wide * 9 / 16);
    let (sort, only) = (args.next(), args.next().and_then(|m| m.parse::<f64>().ok()));
    let config = Config::default();
    let gpu = headless::open(BackendChoice::Vulkan, false)?;
    let planet = config.world();
    let settings = streaming_settings(&planet, &config.terrain);
    let mut world = PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        config.sea.wind,
    );
    world.squares = config.ground.squares;
    world.skip.clouds = true;
    world.clouds = 0.0;
    world.time = 900.0;
    let radius = world.planet.radius;
    let level = settings.max_level.min(12);
    // Ground with much wood on it, but not everywhere.
    let mut best: Vec<(usize, bool, DVec3)> = (0..900u32)
        .filter_map(|k| {
            let y = 0.8 - 1.6 * f64::from(k) / 900.0;
            let (a, r) = (2.399_963 * f64::from(k), (1.0 - y * y).sqrt());
            let d = DVec3::new(r * a.sin(), y, r * a.cos());
            (world.planet.height(d, 400.0).value > 30.0).then(|| {
                let p = PatchData::generate(&world.planet, PatchId::containing(d, level));
                let spires = p.wood.iter().filter(|c| c.spires).count();
                (p.wood.len(), 2 * spires > p.wood.len(), d)
            })
        })
        .collect();
    best.sort_by_key(|b| b.0);
    // And ground with great rocks on it, and no wood.
    let rocky: Vec<(usize, bool, DVec3)> = (0..600u32)
        .filter(|_| sort.as_deref() == Some("rocks"))
        .filter_map(|k| {
            let y = 0.7 - 1.4 * f64::from(k) / 600.0;
            let (a, r) = (2.399_963 * f64::from(k), (1.0 - y * y).sqrt());
            let d = DVec3::new(r * a.sin(), y, r * a.cos());
            let level = tc_worldgen::flora::cell_level(radius) - 7;
            (world.planet.height(d, 400.0).value > 30.0).then(|| {
                let p = PatchData::generate(&world.planet, PatchId::containing(d, level));
                (p.plants.len(), !p.wood.is_empty(), d)
            })
        })
        .filter(|b| !b.1)
        .collect();
    if let Some((many, _, up)) = rocky.iter().max_by_key(|b| b.0) {
        println!("rocks: {many} great ones on this patch");
        world.set_clock(world.clock_when(*up, 0.4, true));
        let frame = LocalFrame::on_sphere(*up, radius);
        let ground = world.planet.height(*up, 30.0).value.max(0.0);
        for high in [150.0, 1500.0] {
            let pos = tc_coords::WorldPos(*up * (radius + ground + high));
            let view = Camera::new(&frame, pos, 30.0, -35.0, 1.0).view(*up, 40.0);
            let picture = headless::draw_planet(&gpu, &mut world, &view, size)?;
            let path = format!("{folder}/rocks-{high}.png");
            headless::save_png(std::path::Path::new(&path), size, &picture)?;
            println!("  {high} m: {} drawn", world.renderer.plants_drawn());
        }
    }
    for spires in [false, true] {
        let of: Vec<_> = best.iter().filter(|b| b.0 > 20 && b.1 == spires).collect();
        let Some((clumps, _, up)) = of.get(of.len() * 3 / 4) else {
            continue;
        };
        let name = if spires { "spires" } else { "crowns" };
        if sort.as_ref().is_some_and(|s| *s != name) {
            continue;
        }
        println!(
            "{name}: {} such places, {clumps} clumps on this patch",
            of.len()
        );
        // What the ground there is covered with.
        let c = tc_worldgen::biome::climate(
            up.as_vec3(),
            world.planet.height(*up, 30.0).value as f32,
            world.planet.pull(),
        );
        let all = tc_worldgen::ground::amounts(c, 100.0, 0.02);
        for (layer, much) in tc_worldgen::ground::LAYERS.iter().zip(all) {
            if much > 0.01 {
                println!("  {} {much:.2}", layer.name);
            }
        }
        world.set_clock(world.clock_when(*up, 0.6, true));
        let frame = LocalFrame::on_sphere(*up, radius);
        let ground = world.planet.height(*up, 30.0).value.max(0.0);
        for (high, pitch) in [(1000.0, -18.0), (3000.0, -28.0), (10000.0, -45.0)] {
            if only.is_some_and(|o| o != high) {
                continue;
            }
            let pos = tc_coords::WorldPos(*up * (radius + ground + high));
            let view = Camera::new(&frame, pos, 30.0, pitch, 1.0).view(*up, 60.0);
            let picture = headless::draw_planet(&gpu, &mut world, &view, size)?;
            let path = format!("{folder}/{name}-{high}.png");
            headless::save_png(std::path::Path::new(&path), size, &picture)?;
            if std::env::var("TC_TIME").is_ok() {
                // What each part takes: all, and all but one thing.
                let time = |what: &str, world: &mut PlanetWorld| -> Result<(), String> {
                    let began = std::time::Instant::now();
                    headless::draw_planet(&gpu, world, &view, size)?;
                    println!("  {what:24} {:9.1} s", began.elapsed().as_secs_f64());
                    Ok(())
                };
                let shading = world.shading;
                time("all", &mut world)?;
                world.skip.plants = true;
                time("without plants", &mut world)?;
                world.skip.ground = true;
                time("without paint either", &mut world)?;
                world.skip.ground = false;
                world.shading.mist = 0.0;
                time("plants, mist", &mut world)?;
                world.shading.hollows = 0.0;
                time("plants, mist, hollows", &mut world)?;
                world.shading.shadows = 0.0;
                time("and shadows", &mut world)?;
                world.shading = shading;
                world.skip.plants = false;
            }
            let (drawn, calls) = (world.renderer.plants_drawn(), world.renderer.plant_calls());
            println!("  {high} m: {drawn} plants, clumps and rocks in {calls} calls");
        }
    }
    Ok(())
}
