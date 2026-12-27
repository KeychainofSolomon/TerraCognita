//! Drawing without a window, for tests and screenshots.

use crate::config::Config;
use crate::planet::{PlanetWorld, Wood};
use crate::scene::{TestScene, VIEWPOINTS};
use std::path::Path;
use tc_render::{BackendChoice, Gpu, OffscreenTarget, Precision, Renderer, SceneTarget, View};
use tc_streaming::Settings;
use tc_worldgen::Planet;
use tc_worldgen::beast::acts::Kind as Beast;

pub fn open(choice: BackendChoice, strict: bool) -> Result<Gpu, String> {
    Gpu::open::<std::sync::Arc<winit::window::Window>>(choice, strict, None).map(|(g, _)| g)
}

/// Draws one picture and returns it as rows of RGBA bytes.
pub fn draw(
    gpu: &Gpu,
    scene: &TestScene,
    view: &View,
    size: (u32, u32),
    precision: Precision,
) -> Result<Vec<u8>, String> {
    let target = OffscreenTarget::new(gpu, size);
    let mut renderer = Renderer::new(gpu, OffscreenTarget::FORMAT);
    let mut scene_target = SceneTarget::new(gpu, OffscreenTarget::FORMAT);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    renderer.draw(
        gpu,
        &mut scene_target,
        &mut encoder,
        &target.view,
        size,
        view,
        &scene.frame,
        scene.sun,
        &scene.objects,
        precision,
    );
    gpu.queue.submit([encoder.finish()]);
    target.read(gpu)
}

/// Draws one picture of a planet, once all its ground is ready.
/// Milliseconds that one picture of this view takes when many are drawn one
/// after another. Measured on the outside, so the program's own share is in
/// it; that share is small and always the same. The land must be loaded.
pub fn time_planet(gpu: &Gpu, world: &mut PlanetWorld, view: &View, size: (u32, u32)) -> f64 {
    const TOGETHER: u32 = 10;
    let target = OffscreenTarget::new(gpu, size);
    let mut scene_target = SceneTarget::new(gpu, OffscreenTarget::FORMAT);
    let patches = world.draw_list();
    let (radius, conditions) = (world.planet.radius, world.conditions(view.pos));
    let mut times = Vec::new();
    let began = std::time::Instant::now();
    while began.elapsed().as_secs_f64() < 1.5 || times.len() < 5 {
        let start = std::time::Instant::now();
        for _ in 0..TOGETHER {
            let mut encoder = gpu.device.create_command_encoder(&Default::default());
            world.renderer.draw(
                gpu,
                &mut scene_target,
                &mut encoder,
                &target.view,
                size,
                view,
                radius,
                &conditions,
                &patches,
            );
            gpu.queue.submit([encoder.finish()]);
        }
        let _ = gpu
            .device
            .poll(tc_render::wgpu::PollType::wait_indefinitely());
        times.push(start.elapsed().as_secs_f64() * 1000.0 / f64::from(TOGETHER));
    }
    // The first ones wake the card up.
    times.drain(..times.len() / 4);
    times.sort_by(f64::total_cmp);
    times[times.len() / 2]
}

pub fn draw_planet(
    gpu: &Gpu,
    world: &mut PlanetWorld,
    view: &View,
    size: (u32, u32),
) -> Result<Vec<u8>, String> {
    let target = OffscreenTarget::new(gpu, size);
    let mut scene_target = SceneTarget::new(gpu, OffscreenTarget::FORMAT);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    world.settle(gpu, view.pos);
    let patches = world.draw_list();
    let (radius, conditions) = (world.planet.radius, world.conditions(view.pos));
    world.renderer.draw(
        gpu,
        &mut scene_target,
        &mut encoder,
        &target.view,
        size,
        view,
        radius,
        &conditions,
        &patches,
    );
    gpu.queue.submit([encoder.finish()]);
    target.read(gpu)
}

/// The same picture without any ground.
pub fn draw_sky(
    gpu: &Gpu,
    world: &mut PlanetWorld,
    view: &View,
    size: (u32, u32),
) -> Result<Vec<u8>, String> {
    let target = OffscreenTarget::new(gpu, size);
    let mut scene_target = SceneTarget::new(gpu, OffscreenTarget::FORMAT);
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let (radius, conditions) = (world.planet.radius, world.conditions(view.pos));
    world.renderer.draw(
        gpu,
        &mut scene_target,
        &mut encoder,
        &target.view,
        size,
        view,
        radius,
        &conditions,
        &[],
    );
    gpu.queue.submit([encoder.finish()]);
    target.read(gpu)
}

/// Saves a picture of every planet viewpoint into `folder`.
pub fn planet_screenshots(
    gpu: &Gpu,
    planet: Planet,
    settings: Settings,
    config: &Config,
    folder: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let fov = config.camera.field_of_view;
    let mut world = PlanetWorld::new(
        gpu,
        OffscreenTarget::FORMAT,
        planet.clone(),
        settings,
        config.heavens(),
        config.sky.size,
        config.sea.wind,
    );
    world.squares = config.ground.squares;
    world.clouds = config.weather.clouds;
    world.rain = config.weather.rain;
    world.exposure = config.exposure();
    world.shading = config.shading();
    for i in 0..world.viewpoints.len() {
        let start = std::time::Instant::now();
        let mut camera = world.viewpoints[i].camera.clone();
        let mut fov = fov;
        if world.viewpoints[i].name == crate::planet::MOON_WATCH {
            // The moon through the telescope.
            let (watch, clock) = world.moon_watch();
            world.set_clock(clock);
            camera = watch;
            fov = 8.0;
        }
        let view = camera.view(world.place(camera.pos).up, fov);
        let pixels = draw_planet(gpu, &mut world, &view, (1600, 900))?;
        let name = format!("planet-{}-view-{}.png", planet.seed, i + 1);
        save_png(&folder.join(&name), (1600, 900), &pixels)?;
        tracing::info!(
            "saved {name}: {} patches kept, {} drawn, {:.2} s",
            world.patches_kept(),
            world.renderer.patches_drawn(),
            start.elapsed().as_secs_f32()
        );
    }
    // Places where the ground once looked wrong, from where it was seen. The
    // ground's pattern is a share of the picture, so a small picture shows
    // what a large screen shows.
    for (name, from, yaw, pitch) in CHECKS {
        let pos = tc_coords::WorldPos(glam::DVec3::from_array(from));
        let frame = tc_coords::LocalFrame::on_sphere(pos.0.normalize(), planet.radius);
        let camera = crate::camera::Camera::new(&frame, pos, yaw, pitch, 1.0);
        let view = camera.view(world.place(pos).up, fov);
        let pixels = draw_planet(gpu, &mut world, &view, (1280, 684))?;
        let name = format!("planet-{}-check-{name}.png", planet.seed);
        save_png(&folder.join(&name), (1280, 684), &pixels)?;
        tracing::info!("saved {name}");
    }
    Ok(())
}

/// Hours by which light is judged: a name, the sine of the sun's height, and
/// whether it is rising. Night waits for a night with the green moon up.
const HOURS: [(&str, f64, bool); 5] = [
    ("morning", 0.17, true),
    ("noon", 0.80, true),
    ("dusk", 0.035, false),
    ("night", -0.35, false),
    ("afternoon", 0.33, false),
];

/// Saves the same few places at the same hours, to compare one state of the
/// light with another. `only` keeps the pictures whose name contains it, or
/// one of several parts with commas between them.
/// `style` names the retro look to see them through, and may name a look after a
/// slash, as in "Crunch/Gloaming"; empty is what the program starts with.
pub fn light_study(
    gpu: &Gpu,
    config: &Config,
    folder: &Path,
    only: &str,
    style: &str,
) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let wanted = |label: &str| only.split(',').any(|part| label.contains(part));
    let planet = config.world();
    let settings = crate::planet::streaming_settings(&planet, &config.terrain);
    let mut world = PlanetWorld::new(
        gpu,
        OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        config.sea.wind,
    );
    world.squares = config.ground.squares;
    world.clouds = config.weather.clouds;
    world.exposure = config.exposure();
    world.shading = config.shading();
    world.retro = Some(0);
    let (retro, look) = style.split_once('/').unwrap_or((style, ""));
    if !retro.is_empty() {
        world.retro = tc_render::RETRO.iter().position(|r| r.name == retro);
    }
    world.look = tc_render::LOOKS
        .iter()
        .position(|l| l.name == look)
        .unwrap_or(world.retro.map_or(0, |r| tc_render::RETRO[r].look));
    let mut places: Vec<(&str, crate::camera::Camera)> = [
        ("valley", 4),
        ("sunward", 4),
        ("beach", 5),
        ("mountains", 3),
        ("orbit", 2),
        ("globe", 0),
    ]
    .map(|(name, i)| (name, world.viewpoints[i].camera.clone()))
    .to_vec();
    for (name, kind) in [
        ("wood", Wood::Dense),
        ("trees", Wood::Sparse),
        ("caps", Wood::Fungal),
    ] {
        if !only.contains(name) && !only.is_empty() {
            continue;
        }
        if let Some(camera) = world.find_wood(kind) {
            places.insert(1, (name, camera));
        }
    }
    // Bark, from three metres away.
    for (name, kind) in [
        ("trunk-oak", "oak"),
        ("trunk-pine", "pine"),
        ("trunk-redwood", "coast redwood"),
        ("trunk-sequoia", "giant sequoia"),
        ("trunk-ash", "ash"),
        ("trunk-yew", "yew"),
        ("trunk-spruce", "spruce"),
        ("trunk-teak", "teak"),
        ("trunk-willow", "willow"),
        ("trunk-hazel", "hazel"),
    ] {
        if !wanted(name) && !only.contains(name) {
            continue;
        }
        match world.find_trunk(kind) {
            Some(camera) => places.push((name, camera)),
            None => tracing::warn!("no {kind} found"),
        }
    }
    // Beasts, each kind where it lives, and the gate.
    let mut life = None;
    for (name, kind) in [
        ("beast-leopard", Beast::BurrowLeopard),
        ("beast-croc", Beast::CrocLeaper),
        ("beast-cragwing", Beast::Cragwing),
        ("beast-rollback", Beast::Rollback),
        ("beast-condor", Beast::Condor),
        ("beast-boghorse", Beast::BogHorse),
        ("beast-silverleap", Beast::Silverleap),
    ] {
        if !wanted(name) && !only.contains(name) {
            continue;
        }
        let near = world.viewpoints[4].camera.pos;
        match world.beast_watch(near, Some(kind)) {
            Some((camera, _)) => places.push((name, camera)),
            None => tracing::warn!("no {name} found"),
        }
        if life.is_none() {
            let (new, skins) = crate::wildlife::Life::new(&world.planet);
            world.dress(gpu, skins);
            life = Some(new);
        }
    }
    if let (Some(camera), _) = world.gate_watch(world.viewpoints[4].camera.pos, true) {
        places.push(("gate", camera));
    }
    places.push(("slope", world.slope()));
    for (name, camera) in places {
        let up = camera.pos.0.normalize();
        for (hour, height, rising) in HOURS {
            let label = format!("{name}-{hour}");
            if !wanted(&label) {
                continue;
            }
            let start = std::time::Instant::now();
            world.set_clock(world.clock_when(up, height, rising));
            let mut camera = camera.clone();
            if name == "sunward" {
                // The valley, turned towards the sun.
                let frame = tc_coords::LocalFrame::on_sphere(up, world.planet.radius);
                let yaw = world.sun.dot(frame.east).atan2(world.sun.dot(frame.north));
                let pitch = (height.clamp(0.0, 0.5) * 45.0).max(6.0);
                camera =
                    crate::camera::Camera::new(&frame, camera.pos, yaw.to_degrees(), pitch, 5.0);
            }
            let mut view = camera.view(up, config.camera.field_of_view);
            // They live for some seconds before the picture is taken, and the
            // watcher then steps up to the nearest and looks at it.
            let mut herd = tc_render::Herd::default();
            if let Some(life) = life.as_mut().filter(|_| name.starts_with("beast")) {
                *life = crate::wildlife::Life::new(&world.planet).0;
                for n in 0..150 {
                    let at = f64::from(n) / 15.0;
                    let mut asked = world.asks_beasts(view.pos, view.forward, at);
                    asked.going = glam::DVec3::ZERO;
                    let told = life.tells(&asked);
                    if n == 149 {
                        let many = told.herd.bodies.len();
                        tracing::info!("{} alive, {many} to be seen. {}", told.alive, told.note);
                    }
                    herd = told.herd;
                }
                if let Some(seen) = world.stand_before(&life.nearest(up), 7.0) {
                    view = seen.view(seen.pos.0.normalize(), config.camera.field_of_view);
                    let mut asked = world.asks_beasts(view.pos, view.forward, 10.0);
                    asked.going = glam::DVec3::ZERO;
                    herd = life.tells(&asked).herd;
                }
            }
            world.show(herd, view.pos);
            if name == "gate" {
                // Its far side is looked for on a thread of its own.
                std::thread::sleep(std::time::Duration::from_secs(8));
                world.show(Default::default(), view.pos);
            }
            let pixels = draw_planet(gpu, &mut world, &view, (1600, 900))?;
            save_png(&folder.join(format!("{label}.png")), (1600, 900), &pixels)?;
            tracing::info!("saved {label}, {:.1} s", start.elapsed().as_secs_f32());
        }
    }
    Ok(())
}

/// Name, position from the planet's centre in metres, heading and tilt in degrees.
const CHECKS: [(&str, [f64; 3], f64, f64); 4] = [
    (
        "snow-edge",
        [1822810.94, 3675473.15, 4878366.94],
        315.0,
        -14.0,
    ),
    (
        "odd-soil-plain",
        [1617897.95, 3501311.21, 5071170.53],
        30.0,
        -15.0,
    ),
    (
        "odd-soil-from-35-km",
        [1552586.75, 3507009.53, 5132034.81],
        0.0,
        -89.0,
    ),
    (
        "island-from-orbit",
        [1920443.6, 4337863.3, 6348011.9],
        0.0,
        -89.0,
    ),
];

/// Saves a picture of every test scene viewpoint into `folder`.
pub fn screenshots(gpu: &Gpu, scene: &TestScene, fov: f32, folder: &Path) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let size = (1600, 900);
    let mut shots: Vec<_> = (0..VIEWPOINTS.len())
        .map(|i| (format!("test-{}.png", i + 1), i, Precision::CameraRelative))
        .collect();
    shots.push(("test-1-precision-problem.png".into(), 0, Precision::Naive));
    for (name, i, precision) in shots {
        let view = VIEWPOINTS[i].camera(&scene.frame).view(scene.frame.up, fov);
        let pixels = draw(gpu, scene, &view, size, precision)?;
        save_png(&folder.join(&name), size, &pixels)?;
        tracing::info!("saved {name}");
    }
    Ok(())
}

fn save_png(path: &Path, size: (u32, u32), pixels: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut e = png::Encoder::new(std::io::BufWriter::new(file), size.0, size.1);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    let mut w = e.write_header().map_err(|e| e.to_string())?;
    w.write_image_data(pixels).map_err(|e| e.to_string())
}
