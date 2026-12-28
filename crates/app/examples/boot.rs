//! How long the start takes, stage by stage: `cargo run --release --example
//! boot`. On a machine without a graphics card the drawing's part says little.

use terracognita::boot::stage;
use terracognita::config::Config;
use terracognita::headless;
use terracognita::opening;

fn main() -> Result<(), String> {
    tracing_subscriber::fmt().init();
    let config = Config::default();
    tc_worldgen::rivers::keep_in(std::env::temp_dir().join("terracognita-rivers"));
    let gpu = stage("the graphics card", || {
        headless::open(
            match std::env::var("TC_TEST_BACKEND").as_deref() {
                Ok("dx12") => tc_render::BackendChoice::Dx12,
                _ => tc_render::BackendChoice::Vulkan,
            },
            false,
        )
    })?;
    let format = tc_render::OffscreenTarget::FORMAT;
    let mut world = stage("all of it", || {
        opening::make(&gpu, format, &config, config.sea.wind)
    });
    let camera = world.viewpoints[0].camera.clone();
    stage("the first view's ground", || world.settle(&gpu, camera.pos));
    Ok(())
}
