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
