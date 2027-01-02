// No console window behind the program on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use tc_render::BackendChoice;
use terracognita::config::Config;
use terracognita::scene::TestScene;
use terracognita::window::{self, Mode};
use terracognita::{
    areas_bench, benchmark, headless, lava_bench, lava_test, planet, platform, speed_test,
};

const LOG_FILE: &str = "terracognita.log";
const USAGE: &str = "\
TerraCognita

  (no options)               open the window
  --backend dx12|vulkan      use this graphics system
  --benchmark                compare the graphics systems and save the result
  --speed-test               check that ground detail keeps up with travelling
  --almanac                  write every number of this world's sky to almanac.txt
  --who-answers              ask every living thing what it takes notice of, and write
                             who-answers.html: what is wired and what is missing
  --fall <number>            bring down a rock of the belt, by its number in the almanac,
                             and write what becomes of it, with its body as a shape
  --tectonics                measure this world's plates against the Earth, draw its maps and
                             its history, and write a page about it, in the folder tectonics
  --gate                     write how sight bends at a gate between two places, as gate.txt,
                             with where this world's gates stand, two pictures
                             and the stand-in frame as a shape
  --areas-benchmark          stand in every sort of place, in caves, under the sea, on the
                             moon, among the beasts, and save what each costs;
                             with --only, some of them
  --lava-test                measure what lava costs on this machine's processor
  --lava-benchmark           measure what lava costs to draw, step and stand on, and save the result
  --screenshots <folder>     save pictures without opening a window
  --light-study <folder>     save the same places at several hours, to judge the light
  --only <text>              of those, only pictures whose name contains this, or one of
                             several, parted by commas
  --style <retro/look>       of those, seen so, as in Crunch/Gloaming";

struct Arguments {
    backend: Option<BackendChoice>,
    action: Action,
    only: String,
    style: String,
}

enum Action {
    Open,
    Benchmark,
    BenchmarkRun(String),
    Trial(String),
    SpeedTest,
    Almanac,
    WhoAnswers,
    Tectonics,
    Fall(u32),
    Gate,
    LavaTest,
    LavaBenchmark,
    AreasBenchmark,
    SelfTest,
    Screenshots(PathBuf),
    LightStudy(PathBuf),
}

fn backend(name: &str) -> Result<BackendChoice, String> {
    match name {
        "dx12" => Ok(BackendChoice::Dx12),
        "vulkan" => Ok(BackendChoice::Vulkan),
        _ => Err(format!("Unknown graphics system \"{name}\".\n\n{USAGE}")),
    }
}

fn arguments() -> Result<Arguments, String> {
    let mut args = std::env::args().skip(1);
    let mut parsed = Arguments {
        backend: None,
        action: Action::Open,
        only: String::new(),
        style: String::new(),
    };
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value.\n\n{USAGE}"));
        match a.as_str() {
            "--backend" => parsed.backend = Some(backend(&value()?)?),
            "--benchmark" => parsed.action = Action::Benchmark,
            "--speed-test" => parsed.action = Action::SpeedTest,
            "--almanac" => parsed.action = Action::Almanac,
            "--who-answers" => parsed.action = Action::WhoAnswers,
            "--tectonics" => parsed.action = Action::Tectonics,
            "--fall" => {
                let number = value()?;
                parsed.action = Action::Fall(number.parse().map_err(|_| {
                    format!("--fall needs the number of a rock, not \"{number}\".\n\n{USAGE}")
                })?);
            }
            "--gate" => parsed.action = Action::Gate,
            "--lava-test" => parsed.action = Action::LavaTest,
            "--lava-benchmark" => parsed.action = Action::LavaBenchmark,
            "--areas-benchmark" => parsed.action = Action::AreasBenchmark,
            "--self-test" => parsed.action = Action::SelfTest,
            "--benchmark-run" => parsed.action = Action::BenchmarkRun(value()?),
            "--trial" => parsed.action = Action::Trial(value()?),
            "--screenshots" => parsed.action = Action::Screenshots(value()?.into()),
            "--light-study" => parsed.action = Action::LightStudy(value()?.into()),
            "--only" => parsed.only = value()?,
            "--style" => parsed.style = value()?,
            _ => return Err(format!("Unknown option \"{a}\".\n\n{USAGE}")),
        }
    }
    Ok(parsed)
}

fn start_log(folder: &Path, append: bool) {
    use tracing_subscriber::{filter::Targets, fmt, prelude::*};
    let filter = Targets::new()
        .with_default(tracing::Level::WARN)
        .with_target("terracognita", tracing::Level::INFO)
        .with_target("tc_render", tracing::Level::INFO);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(append)
        .truncate(!append)
        .open(folder.join(LOG_FILE))
        .ok()
        .map(|f| {
            fmt::layer()
                .with_ansi(false)
                .with_writer(std::sync::Mutex::new(f))
        });
    tracing_subscriber::registry()
        .with(filter)
        .with(file)
        .with(fmt::layer().with_writer(std::io::stderr))
        .init();
    // Crashes would otherwise vanish, as there is no console.
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!("crash: {info}");
        default(info);
    }));
}

fn run(args: Arguments, folder: &Path) -> Result<(), String> {
    let config = Config::load(folder)?;
    // To lay a world's rivers takes long: once is enough.
    tc_worldgen::rivers::keep_in(folder.join("rivers"));

    let choice = args.backend.unwrap_or(config.graphics.backend.into());
    match args.action {
        Action::Open => window::run(config, choice, Mode::Interactive, folder.into()),
        Action::SelfTest => window::run(config, choice, Mode::SelfTest, folder.into()),
        Action::Benchmark => {
            println!("{}", benchmark::run_all(folder)?);
            Ok(())
        }
        Action::SpeedTest => {
            let text = speed_test::report(&config, 10.0);
            tracing::info!("\n{text}");
            std::fs::write(folder.join("speed-test.txt"), text).map_err(|e| e.to_string())
        }
        Action::Tectonics => {
            let world = config.world();
            let text = terracognita::tectonics_monitor::write(&world, &folder.join("tectonics"))?;
            println!("{text}");
            Ok(())
        }
        Action::WhoAnswers => {
            let rows = tc_worldgen::heeds::report();
            let [yes, lets, owed, unread] = tc_worldgen::heeds::counts(&rows);
            println!("{yes} answer, {lets} need not, {owed} do not yet, {unread} not looked into");
            std::fs::write(
                folder.join("who-answers.html"),
                tc_worldgen::heeds::page(&rows),
            )
            .map_err(|e| e.to_string())
        }
        Action::Almanac => {
            // The sky as the running world has it: the same settings, and
            // the sun where the world starts with it.
            let heavens = tc_worldgen::heavens::Heavens::new(
                config.heavens(),
                terracognita::planet::SUN_AT_START,
            );
            let almanac = tc_worldgen::almanac::Almanac::of(&heavens);
            // The belt's great rocks, each by its number.
            let rubble = tc_worldgen::rubble::Rubble::of(&heavens);
            let mut page = almanac.page();
            page.push_str(&rubble.page());
            println!("{page}");
            std::fs::write(folder.join("almanac.txt"), page)
                .and_then(|()| std::fs::write(folder.join("almanac.data"), almanac.data()))
                .and_then(|()| std::fs::write(folder.join("belt.data"), rubble.data()))
                .map_err(|e| e.to_string())
        }
        Action::Gate => {
            use tc_worldgen::gate::{Gate, Table, picture};
            // Three throats down the page, three distances across it:
            // a window, a short tunnel and a long one, each seen from
            // far, from near and from right at the mouth.
            const SIDE: usize = 240;
            let throats = [0.02, 1.0, 4.0];
            let aways = [6.0, 2.0, 0.6];
            // The gates this world is made with: one on the world, one
            // on the moon that can be stood on, each leading to the other.
            let world = config.world();
            let heavens = tc_worldgen::heavens::Heavens::new(
                config.heavens(),
                terracognita::planet::SUN_AT_START,
            );
            const MOON: usize = 2;
            let moon = tc_worldgen::Planet::moon(
                world.seed,
                tc_worldgen::moonland::MoonLand {
                    salt: (world.seed % 97) as u32 * 17 + MOON as u32 * 130,
                    radius: heavens.moons[MOON].radius,
                },
                heavens.moon_gravity(MOON),
            );
            let gates = tc_worldgen::gate::stand::Gates::of(*world.gate(), MOON, *moon.gate());
            let frame = world.gate().frame().as_obj();
            let mut page = gates.page();
            page.push_str(
                "\nIn the running world, press B (or \"Find the gate\" in the panel) to be told the way,\nand again to be taken there.\n\nHow sight bends at gates of several shapes, for the pictures:\n\n",
            );
            let mouth = 1.8;
            let mut sheet = vec![0u8; SIDE * 3 * SIDE * 3 * 3];
            for (down, throat) in throats.iter().enumerate() {
                for (across, away) in aways.iter().enumerate() {
                    let gate = Gate::new(mouth, mouth * throat, mouth * 0.1);
                    let table = Table::of(gate, mouth * away);
                    page.push_str(&table.page());
                    page.push('\n');
                    let dots = picture(&table, SIDE, SIDE, 1.2, false);
                    for row in 0..SIDE {
                        let from = row * SIDE * 3;
                        let to = ((down * SIDE + row) * SIDE * 3 + across * SIDE) * 3;
                        sheet[to..to + SIDE * 3].copy_from_slice(&dots[from..from + SIDE * 3]);
                    }
                }
            }
            // A walk through one gate, in seven stands from four radii
            // outside to four radii beyond: looking onward above,
            // looking back below.
            let stands = [4.0, 1.5, 0.7, 0.0, -0.7, -1.5, -4.0];
            let walked = Gate::new(mouth, mouth, mouth * 0.1);
            let mut walk = vec![0u8; SIDE * stands.len() * SIDE * 2 * 3];
            for (across, stand) in stands.iter().enumerate() {
                let table = Table::along(walked, mouth * stand);
                for (down, back) in [false, true].into_iter().enumerate() {
                    let dots = picture(&table, SIDE, SIDE, 1.6, back);
                    for row in 0..SIDE {
                        let from = row * SIDE * 3;
                        let to = ((down * SIDE + row) * SIDE * stands.len() + across * SIDE) * 3;
                        walk[to..to + SIDE * 3].copy_from_slice(&dots[from..from + SIDE * 3]);
                    }
                }
            }
            // Ten stands on the way through this world's gate to the
            // moon's, with made-up scenery: a day sky and green ground
            // here, a black sky, grey ground and the world hanging in
            // it there. The bending is the engine's own; the scenery
            // is not the engine's drawing.
            use tc_worldgen::gate::{Join, Side, picture_of};
            const WIDE: usize = 384;
            const HIGH: usize = 240;
            const EYE: f64 = 1.7;
            let site = *world.gate();
            let floor = tc_worldgen::gate::stand::FLOOR;
            let through_at = [8.0, 5.0, 3.2, 2.2, 1.3, 0.4, -0.5, -1.5, -3.0, -6.0];
            let tiles = |x: f64, z: f64| ((x * 0.5).floor() + (z * 0.5).floor()).rem_euclid(2.0);
            let speck = |d: glam::DVec3| {
                let cell = (d * 90.0).floor();
                let h = (cell.x * 127.1 + cell.y * 311.7 + cell.z * 74.7).sin() * 43_758.545;
                h - h.floor()
            };
            let mut clip = vec![0u8; WIDE * 5 * HIGH * 2 * 3];
            for (frame, along) in through_at.iter().enumerate() {
                let table = Table::along(site.gate, *along);
                // Where sight starts from in each place: the watcher,
                // or the mouth it came out of.
                let here = glam::DVec3::new(0.0, 0.0, *along);
                let paint = |side: Side, sky: glam::DVec3| -> [f64; 3] {
                    let from = match (side, *along >= 0.0) {
                        (Side::Near, true) | (Side::Far, false) => here,
                        _ => glam::DVec3::ZERO,
                    };
                    let ground = (sky.y < -1e-4).then(|| from - sky * (EYE / sky.y));
                    match side {
                        Side::Near => match ground {
                            Some(at) => {
                                let far = (at.x * at.x + at.z * at.z).sqrt();
                                let haze = (far / 400.0).clamp(0.0, 1.0);
                                let own = if far < floor {
                                    [0.55, 0.54, 0.50]
                                } else if tiles(at.x, at.z) > 0.5 {
                                    [0.25, 0.42, 0.18]
                                } else {
                                    [0.21, 0.37, 0.16]
                                };
                                [
                                    own[0] + (0.62 - own[0]) * haze,
                                    own[1] + (0.74 - own[1]) * haze,
                                    own[2] + (0.86 - own[2]) * haze,
                                ]
                            }
                            None => {
                                let up = sky.y.clamp(0.0, 1.0).sqrt();
                                [0.62 - 0.40 * up, 0.74 - 0.30 * up, 0.86 - 0.10 * up]
                            }
                        },
                        Side::Far => match ground {
                            Some(at) => {
                                let far = (at.x * at.x + at.z * at.z).sqrt();
                                let own = if far < floor {
                                    0.50
                                } else {
                                    0.30 + 0.05 * tiles(at.x, at.z)
                                };
                                let dim = 1.0 - 0.5 * (far / 300.0).clamp(0.0, 1.0);
                                [own * dim, own * dim, own * dim * 1.03]
                            }
                            None => {
                                let home = sky.dot(glam::DVec3::new(-0.25, 0.42, -1.0).normalize());
                                if home > 0.985 {
                                    let land = speck(sky * 0.3) > 0.55;
                                    if land {
                                        [0.30, 0.45, 0.25]
                                    } else {
                                        [0.15, 0.32, 0.60]
                                    }
                                } else if speck(sky) > 0.985 {
                                    [0.9, 0.9, 0.85]
                                } else {
                                    [0.01, 0.01, 0.02]
                                }
                            }
                        },
                    }
                };
                let dots = picture_of(
                    &table,
                    WIDE,
                    HIGH,
                    1.45,
                    false,
                    Join::level(glam::DVec3::Z),
                    &paint,
                    &|side| match side {
                        Side::Near => [0.42, 0.56, 0.60],
                        Side::Far => [0.12, 0.12, 0.13],
                    },
                );
                let (across, down) = (frame % 5, frame / 5);
                for row in 0..HIGH {
                    let from = row * WIDE * 3;
                    let to = ((down * HIGH + row) * WIDE * 5 + across * WIDE) * 3;
                    clip[to..to + WIDE * 3].copy_from_slice(&dots[from..from + WIDE * 3]);
                }
            }
            std::fs::write(
                folder.join("gate-through.bmp"),
                bmp(&clip, WIDE * 5, HIGH * 2),
            )
            .map_err(|e| e.to_string())?;
            println!("{page}");
            std::fs::write(folder.join("gate.txt"), page)
                .and_then(|()| {
                    std::fs::write(folder.join("gate.bmp"), bmp(&sheet, SIDE * 3, SIDE * 3))
                })
                .and_then(|()| std::fs::write(folder.join("gate-frame.obj"), frame))
                .and_then(|()| {
                    std::fs::write(
                        folder.join("gate-walk.bmp"),
                        bmp(&walk, SIDE * stands.len(), SIDE * 2),
                    )
                })
                .map_err(|e| e.to_string())
        }
        Action::Fall(number) => {
            use tc_worldgen::falls::Sky;
            use tc_worldgen::gravity::Pull;
            use tc_worldgen::rubble::Rubble;
            let heavens = tc_worldgen::heavens::Heavens::new(
                config.heavens(),
                terracognita::planet::SUN_AT_START,
            );
            let rubble = Rubble::of(&heavens);
            // If this rock falls of itself one day, that fall; if not, it is
            // called down now, over the equator, flying east, at 20 degrees.
            let fall = rubble
                .falls(&heavens, 0.0, f64::INFINITY)
                .into_iter()
                .find(|f| f.rock == Some(number))
                .or_else(|| {
                    rubble
                        .call(
                            &heavens,
                            number,
                            0.0,
                            tc_worldgen::rubble::OVER_THE_EQUATOR,
                            std::f64::consts::FRAC_PI_2,
                            20f64.to_radians(),
                        )
                        .map(|c| c.0)
                })
                .ok_or(format!(
                    "The belt has no rock {number}. Its rocks are numbered from 1 to {}.",
                    rubble.rocks.len()
                ))?;
            let pull = Pull(config.planet.gravity);
            let story = fall.story(pull, Sky::of(pull), false);
            let mut page = story.page(&fall);
            page.push_str(&fall.flight(pull, Sky::of(pull)).page(fall.turns_in()));
            if let Some(crater) = &story.crater {
                page.push_str(&crater.page());
            }
            println!("{page}");
            let write = |name: String, text: String| std::fs::write(folder.join(name), text);
            write(format!("fall-{number}.txt"), page)
                .and_then(|()| {
                    write(
                        format!("rock-{number}-in-the-belt.obj"),
                        fall.make.body(3).as_obj(),
                    )
                })
                .and_then(|()| {
                    write(
                        format!("rock-{number}-in-the-air.obj"),
                        fall.body(3).as_obj(),
                    )
                })
                .map_err(|e| e.to_string())
        }
        Action::LavaTest => {
            let text = lava_test::report();
            tracing::info!("\n{text}");
            std::fs::write(folder.join("lava-test.txt"), text).map_err(|e| e.to_string())
        }
        Action::LavaBenchmark => {
            let mut text = String::from(
                "TerraCognita: benchmark of lava\n===============================\n\n",
            );
            for name in ["dx12", "vulkan"] {
                text += &format!("Drawn with {name}\n-----------------\n");
                match headless::open(backend(name)?, true) {
                    Ok(gpu) => text += &lava_bench::report(&gpu, &config),
                    Err(why) => text += &format!("  Not on this machine: {why}\n"),
                }
                text += "\n";
                // Saved as it grows, so that a part that fails takes none
                // of what was measured before it.
                let _ = std::fs::write(folder.join("lava-benchmark.txt"), &text);
            }
            text += &lava_test::report();
            tracing::info!("\n{text}");
            std::fs::write(folder.join("lava-benchmark.txt"), text).map_err(|e| e.to_string())
        }
        Action::AreasBenchmark => {
            let path = folder.join("areas-benchmark.txt");
            let mut text = format!(
                "TerraCognita {}: every sort of place\n\n",
                env!("CARGO_PKG_VERSION")
            );
            match headless::open(choice, args.backend.is_some()) {
                Ok(gpu) => {
                    let card = gpu.adapter.get_info();
                    text += &format!("{}, {:?}\n\n", card.name, card.backend);
                    // Saved as it grows, so that a part that fails takes none
                    // of what was measured before it.
                    areas_bench::report(&gpu, &config, &args.only, |part| {
                        text += part;
                        let _ = std::fs::write(&path, &text);
                    });
                }
                Err(why) => text += &format!("  Nothing could be drawn: {why}\n"),
            }
            text += "\n";
            text += &areas_bench::alone(&config);
            tracing::info!("\n{text}");
            std::fs::write(&path, text).map_err(|e| e.to_string())
        }
        Action::BenchmarkRun(name) => {
            let out = folder.join(format!("benchmark-{name}.tmp"));
            window::run(config, backend(&name)?, Mode::Benchmark(out), folder.into())
        }
        Action::Trial(name) => {
            let gpu = headless::open(backend(&name)?, true)?;
            let text = benchmark::trial(&gpu, &config);
            std::fs::write(folder.join(format!("benchmark-{name}.tmp")), text)
                .map_err(|e| e.to_string())
        }
        Action::LightStudy(to) => {
            let gpu = headless::open(choice, args.backend.is_some())?;
            headless::light_study(&gpu, &config, &to, &args.only, &args.style)
        }
        Action::Screenshots(to) => {
            let gpu = headless::open(choice, args.backend.is_some())?;
            let scene = TestScene::new(config.planet.radius, config.scene.blocks);
            headless::screenshots(&gpu, &scene, config.camera.field_of_view, &to)?;
            let planet = config.world();
            let settings = planet::streaming_settings(&planet, &config.terrain);
            headless::planet_screenshots(&gpu, planet, settings, &config, &to)
        }
    }
}

/// A picture as a plain .bmp file, which every machine can open.
/// `dots` holds red, green, blue for each dot, top row first.
fn bmp(dots: &[u8], width: usize, height: usize) -> Vec<u8> {
    let row = (width * 3).div_ceil(4) * 4;
    let size = 54 + row * height;
    let mut file = Vec::with_capacity(size);
    file.extend_from_slice(b"BM");
    file.extend_from_slice(&(size as u32).to_le_bytes());
    file.extend_from_slice(&[0; 4]);
    file.extend_from_slice(&54u32.to_le_bytes());
    file.extend_from_slice(&40u32.to_le_bytes());
    file.extend_from_slice(&(width as i32).to_le_bytes());
    file.extend_from_slice(&(height as i32).to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&24u16.to_le_bytes());
    file.extend_from_slice(&[0; 24]);
    // This kind of file keeps its rows bottom first, and blue first.
    for line in (0..height).rev() {
        for dot in dots[line * width * 3..(line + 1) * width * 3].chunks_exact(3) {
            file.extend_from_slice(&[dot[2], dot[1], dot[0]]);
        }
        file.resize(file.len() + row - width * 3, 0);
    }
    file
}

fn main() -> std::process::ExitCode {
    let folder = platform::data_folder();
    let args = arguments();
    // Message boxes are only for someone sitting in front of the window.
    let interactive = matches!(
        &args,
        Err(_)
            | Ok(Arguments {
                action: Action::Open,
                ..
            })
    );
    let child = matches!(
        &args,
        Ok(Arguments {
            action: Action::BenchmarkRun(_) | Action::Trial(_),
            ..
        })
    );
    start_log(&folder, child);
    tracing::info!("TerraCognita {} started", env!("CARGO_PKG_VERSION"));

    let result = args.and_then(|a| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(a, &folder))).unwrap_or_else(
            |_| {
                Err(format!(
                    "TerraCognita stopped unexpectedly.\nDetails are in:\n{}",
                    folder.join(LOG_FILE).display()
                ))
            },
        )
    });
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!("{e}");
            if interactive {
                platform::show_error(&e);
            }
            std::process::ExitCode::FAILURE
        }
    }
}
