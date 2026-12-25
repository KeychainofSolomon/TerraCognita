// No console window behind the program on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use tc_render::BackendChoice;
use terracognita::config::Config;
use terracognita::scene::TestScene;
use terracognita::window::{self, Mode};
use terracognita::{benchmark, headless, lava_bench, lava_test, planet, platform, speed_test};

const LOG_FILE: &str = "terracognita.log";
const USAGE: &str = "\
TerraCognita

  (no options)               open the window
  --backend dx12|vulkan      use this graphics system
  --benchmark                compare the graphics systems and save the result
  --speed-test               check that ground detail keeps up with travelling
  --almanac                  write every number of this world's sky to almanac.txt
  --fall <number>            bring down a rock of the belt, by its number in the almanac,
                             and write what becomes of it, with its body as a shape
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
    Fall(u32),
    LavaTest,
    LavaBenchmark,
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
            "--fall" => {
                let number = value()?;
                parsed.action = Action::Fall(number.parse().map_err(|_| {
                    format!("--fall needs the number of a rock, not \"{number}\".\n\n{USAGE}")
                })?);
            }
            "--lava-test" => parsed.action = Action::LavaTest,
            "--lava-benchmark" => parsed.action = Action::LavaBenchmark,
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
