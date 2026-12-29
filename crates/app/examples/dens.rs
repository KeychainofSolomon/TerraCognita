//! A room of a real cave with those that live in it, by the light of the torch.
//! `cargo run --release --example dens -- FOLDER [width] [great|lake|fungi|...] [which]`

use glam::DVec3;
use tc_coords::WorldPos;
use tc_render::{BackendChoice, OffscreenTarget};
use tc_worldgen::countries::Country;
use terracognita::config::Config;
use terracognita::headless;
use terracognita::planet::{InCave, PlanetWorld, streaming_settings};
use terracognita::wildlife::Life;

fn main() -> Result<(), String> {
    let started = std::time::Instant::now();
    let mut args = std::env::args().skip(1);
    let folder = args.next().ok_or("where to?")?;
    let wide: u32 = args.next().and_then(|w| w.parse().ok()).unwrap_or(640);
    let size = (wide, wide * 9 / 16);
    let only = args.next();
    let which: usize = args.next().and_then(|w| w.parse().ok()).unwrap_or(0);
    let config = Config::default();
    let gpu = headless::open(BackendChoice::Vulkan, false)?;
    let planet = config.world();
    // (What lies over the cave is not looked at: coarse ground will do.)
    let mut settings = streaming_settings(&planet, &config.terrain);
    settings.max_level = settings.max_level.min(12);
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
    world.exposure = config.exposure();
    world.time = 900.0;
    // (No flood, unless one is asked for.)
    let flood = std::env::var("TC_FLOOD").ok().and_then(|t| t.parse().ok());
    world.flood_by_hand = Some(flood.unwrap_or(0.0));
    let start = world.viewpoints[0].camera.pos;
    let (mut life, skins) = Life::whole(&world.planet);
    world.dress(&gpu, skins);
    use InCave::Room;
    for (name, at) in [
        ("great", Room(0)),
        ("second", Room(1)),
        ("lake", InCave::Country(Country::LakeShore, 0)),
        ("fungi", InCave::Country(Country::FungusWood, 0)),
        ("flood", InCave::Country(Country::FloodZone, 0)),
        ("drips", InCave::Country(Country::Dripstone, 0)),
        ("slime", InCave::Country(Country::Slime, 0)),
        ("sour", InCave::Country(Country::Sour, 0)),
        ("ice", InCave::Country(Country::IcePocket, 0)),
        ("hot", InCave::Country(Country::HotRoom, 0)),
    ] {
        if only.as_ref().is_some_and(|o| o != name) {
            continue;
        }
        let there = |over| world.cave_watch(start, None, over, at);
        let Some((camera, told)) = (which..which + 16).find_map(there) else {
            println!("{name}: none found");
            continue;
        };
        println!("{name}: {told}");
        println!("  found after {:.0} s", started.elapsed().as_secs_f64());
        let mut view = camera.view(camera.pos.0.normalize(), 70.0);
        // The ground and the rock first: only then is it known to be a cave.
        headless::draw_planet(&gpu, &mut world, &view, (32, 32))?;
        println!(
            "  the rock is there after {:.0} s",
            started.elapsed().as_secs_f64()
        );
        let began = std::time::Instant::now();
        let mut slowest = 0.0f32;
        let mut herd = Default::default();
        const PICTURES: u32 = 240;
        let mut den = None;
        for n in 0..PICTURES {
            let asked = world.asks_beasts(view.pos, view.forward, f64::from(n) / 60.0);
            den = asked.den.clone();
            let told = life.tells(&asked);
            if n > 0 {
                slowest = slowest.max(told.thought + told.shaped);
            }
            world.shone_on(told.lamps, told.damp);
            herd = told.herd;
        }
        println!(
            "  a room: {}, {} live there, {} bodies seen, {:.2} ms a picture, {slowest:.1} at worst",
            den.is_some(),
            life.dens.many(),
            herd.bodies.len() + herd.many.len(),
            began.elapsed().as_secs_f64() * 1000.0 / f64::from(PICTURES),
        );
        for (kin, over, off) in life.dens.told() {
            println!("    {kin:?}: {over:.2} m over the water, {off:.2} m from the rock");
        }
        // Look at the nearest that is not under one's nose.
        let near = (herd.bodies.iter().map(|b| (b.1[0], b.2)))
            .map(|(c, p)| p.at + p.turn * glam::Vec3::from(c))
            .filter(|p| p.length() > 2.0)
            .min_by(|a, b| a.length().total_cmp(&b.length()));
        world.show(herd, view.pos);
        let draw =
            |world: &mut PlanetWorld, view: &tc_render::View, what: &str| -> Result<(), String> {
                let picture = headless::draw_planet(&gpu, world, view, size)?;
                let path = format!("{folder}/{name}-{which}-{what}.png");
                headless::save_png(std::path::Path::new(&path), size, &picture)
            };
        draw(&mut world, &view, "room")?;
        if std::env::var("TC_BARE").is_ok() {
            world.shading.shadows = 0.0;
            draw(&mut world, &view, "unshaded")?;
            world.shading.shadows = 1.0;
        }
        let down = view.forward - view.pos.0.normalize() * 0.55;
        let low = tc_render::View {
            forward: down.normalize(),
            ..view
        };
        draw(&mut world, &low, "floor")?;
        println!("  drawn after {:.0} s", started.elapsed().as_secs_f64());
        if let Some(lake) = world.conditions(view.pos).lake {
            // Under its face, looking up and out.
            let up = lake.at.0.normalize();
            let out = up.any_orthonormal_vector();
            let dive = tc_render::View {
                pos: WorldPos(lake.at.0 - up * 0.9),
                forward: (out + up * 0.9).normalize(),
                ..view
            };
            draw(&mut world, &dive, "dive")?;
        }
        if let Some(to) = near {
            let to: DVec3 = to.as_dvec3();
            println!("  the nearest is {:.1} m off", to.length());
            view.forward = to.normalize();
            // (Up to three metres before it, as far as that is open.)
            view.pos = WorldPos(view.pos.0 + to * (1.0 - (3.0 / to.length()).min(1.0)) * 0.6);
            draw(&mut world, &view, "near")?;
        }
    }
    Ok(())
}
