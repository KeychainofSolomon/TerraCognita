//! What is heard goes by where one is, with nothing told about the place.

use glam::DVec3;
use tc_coords::WorldPos;
use tc_render::OffscreenTarget;
use tc_worldgen::sound::Song;
use terracognita::config::Config;
use terracognita::planet::ears::Ears;
use terracognita::{headless, planet};

#[test]
fn a_river_is_heard_by_whoever_stands_by_it_and_not_from_afar_or_on_high() {
    let Ok(gpu) = headless::open(tc_render::BackendChoice::Vulkan, true) else {
        return;
    };
    let config: Config = toml::from_str(terracognita::config::DEFAULT_TEXT).unwrap();
    let mut world = planet::PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        config.world(),
        planet::streaming_settings(&config.world(), &config.terrain),
        config.heavens(),
        config.sky.size,
        4.0,
    );
    let ground = world.planet.clone();
    let rivers = ground.rivers().expect("rivers");
    let mild = |d: DVec3| {
        d.y.abs() < 0.6
            && ground.height(d, 400.0).value < 600.0
            && ground.climate(d, 0.0).rain > 0.35
    };
    let (at, along) = rivers.a_creek(&ground, mild).expect("a creek");
    let aside = at.cross(along).normalize();
    let mut hear = |far: f64, high: f64| {
        let to = (at + aside * (far / ground.radius)).normalize();
        let up = ground.height(to, 2.0).value.max(0.0) + high;
        let ear = WorldPos(to * (ground.radius + up));
        let mut ears = Ears::default();
        let mut last = Default::default();
        for _ in 0..90 {
            world.time += 1.0 / 60.0;
            last = ears.listen(&world, ear, along).0;
        }
        last
    };
    let by = hear(6.0, 1.7);
    assert!(
        by.waters[0].watts > 0.0 && by.waters[0].far < 30.0,
        "{by:?}"
    );
    // It lies to one side of whoever looks across.
    assert!(by.air.thick > 0.5 && by.room.is_none() && !by.under);
    // Its own banks do not hide it from whoever stands on them.
    assert!(by.waters[0].longer < 1.0, "{by:?}");
    let high = hear(6.0, 9000.0);
    assert_eq!(high.waters[0].watts, 0.0, "{high:?}");
    assert!(high.air.thick < by.air.thick);
    // The wind at one's ears is the weather's.
    assert!(by.wind < 60.0 && by.leaves > 0.0);

    // By night, and in summer, somebody is there to be heard.
    let to = at.normalize();
    let ear = WorldPos(to * (ground.radius + ground.height(to, 2.0).value.max(0.0) + 1.7));
    let mut most = (0, 0.0);
    let mut noon = (9, 0);
    for k in 0..480 {
        world.set_clock(f64::from(k) * 86_400.0 * 0.77);
        world.update(&gpu, ear, f64::from(k));
        let mut ears = Ears::default();
        let mut last = Default::default();
        for _ in 0..9 {
            last = ears.listen(&world, ear, along).0;
        }
        let many = last.singers.iter().filter(|s| s.id != 0).count();
        let high = to.dot(world.sun);
        if high < -0.2 && many > most.0 {
            most = (many, last.air.warmth);
        }
        if high > 0.4 {
            let of = |song| {
                last.singers
                    .iter()
                    .filter(|s| s.id != 0 && s.sings == song)
                    .count()
            };
            noon = (
                of(Song::Chirps) + of(Song::Trills),
                noon.1 + of(Song::Buzzes),
            );
        }
    }
    println!("{} sing at {:.0} degrees; by day {noon:?}", most.0, most.1);
    assert!(most.0 > 2);
    // By day the crickets are still, and in the heat the cicadas begin.
    assert_eq!(noon.0, 0);
    // Rain is one number: those that live there are told what is heard there. And
    // what asking it costs.
    let to = (at + aside * (6.0 / ground.radius)).normalize();
    let ear = WorldPos(to * (ground.radius + ground.height(to, 2.0).value.max(0.0) + 1.7));
    // (Asked at one moment it is reckoned once; a second apart, each time anew.)
    let timed = |step: f64| {
        let began = std::time::Instant::now();
        let told = (0..200)
            .map(|n| {
                world
                    .asks_beasts(ear, along, 10.0 + step * f64::from(n))
                    .rain
            })
            .fold(0.0, f64::max);
        (told, began.elapsed().as_secs_f64() * 5.0)
    };
    let ((told, kept), (_, anew)) = (timed(0.0), timed(1.0));
    println!(
        "  what the beasts are asked: {kept:.3} ms a time; with the rain reckoned anew {anew:.3}"
    );
    assert_eq!(told, by.rain);
}
