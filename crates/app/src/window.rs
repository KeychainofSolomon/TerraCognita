//! The window: input, frame loop and drawing to the screen.

use crate::benchmark::{self, PARTS, Part, Run, WARM_UP_SECONDS};
use crate::camera::{Camera, Input, Place};
use crate::config::Config;
use crate::opening::{Opened, Opening};
use crate::panel::{self, Controls, PanelData, SkyData, WorldData, WorldKind};
use crate::planet::{MOON_WATCH, PlanetWorld};
use crate::platform;
use crate::scene::{TestScene, VIEWPOINTS};
use crate::stats::History;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tc_render::wgpu::{self, CurrentSurfaceTexture as Frame};
use tc_render::{BackendChoice, Gpu, Overlay, Precision, Renderer, SceneTarget, ScreenDescriptor};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalSize};
use winit::event::{
    DeviceEvent, DeviceId, ElementState, MouseButton, MouseScrollDelta, WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Fullscreen, Window, WindowId};

/// Radians per unit of mouse movement at sensitivity 1.
const LOOK_SPEED: f64 = 0.0022;

pub enum Mode {
    Interactive,
    /// Fly the benchmark route and write the result here.
    Benchmark(PathBuf),
    /// Resize, switch and reopen the window by script, then close.
    SelfTest,
}

pub fn run(
    config: Config,
    backend: BackendChoice,
    mode: Mode,
    data: PathBuf,
) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        config,
        backend,
        mode,
        data,
        state: None,
        opening: None,
        error: None,
        script: 0,
        benchmark: None,
    };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
    app.error.map_or(Ok(()), Err)
}

struct App {
    config: Config,
    backend: BackendChoice,
    mode: Mode,
    data: PathBuf,
    state: Option<State>,
    /// The window before there is a world in it.
    opening: Option<Opening>,
    error: Option<String>,
    /// Frames drawn by the self-test.
    script: u32,
    /// A running benchmark. The window stays open but draws nothing meanwhile.
    benchmark: Option<JoinHandle<Result<String, String>>>,
}

impl App {
    fn self_test(&mut self, event_loop: &ActiveEventLoop) {
        let Some(s) = &mut self.state else { return };
        let note = |text: &str| tracing::info!("self-test, frame {}: {text}", self.script);
        match self.script {
            10 | 90 => {
                note("resize");
                let _ = s
                    .window
                    .request_inner_size(PhysicalSize::new(700 + self.script, 500));
            }
            20 | 30 | 100 => {
                note("vsync");
                s.controls.vsync = !s.controls.vsync;
            }
            40 | 50 => {
                note("full screen on or off");
                s.key_pressed(KeyCode::F11);
            }
            60 | 65 => {
                note("other world");
                s.key_pressed(KeyCode::KeyT);
            }
            70 => {
                note("ground");
                s.key_pressed(KeyCode::Digit5);
            }
            72 => {
                note("moon watch, telescope, an hour later");
                s.key_pressed(KeyCode::Digit7);
                s.key_pressed(KeyCode::KeyZ);
                s.key_pressed(KeyCode::KeyH);
            }
            76 => {
                note("eclipses");
                s.controls.sun_eclipse = true;
                s.controls.moon_eclipse = true;
            }
            78 => s.key_pressed(KeyCode::KeyZ),
            81 => s.key_pressed(KeyCode::KeyK),
            82 | 84 | 86 | 88 => {
                note("next look");
                s.key_pressed(KeyCode::KeyL);
            }
            80 => {
                note("reopen");
                self.state = None;
                match State::open(event_loop, &self.config, self.backend, &self.mode)
                    .and_then(|o| State::of(o, &self.config, &self.mode))
                {
                    Ok(mut s) => {
                        s.shelf = crate::ledger::Shelf::new(&self.data);
                        self.state = Some(s);
                    }
                    Err(e) => self.stop(event_loop, Some(e)),
                }
            }
            91 => s.key_pressed(KeyCode::Digit5),
            92 => {
                note("hands up, a blow with every weapon");
                s.controls.walking = true;
                s.key_pressed(KeyCode::KeyX);
                s.buttons.0 = true;
            }
            93..=102 if s.walker.out => {
                s.buttons.0 = !s.buttons.0;
                s.key_pressed(if self.script == 98 {
                    KeyCode::KeyN
                } else {
                    KeyCode::KeyC
                });
                tracing::info!("self-test: {}", s.walker.note.replace('\n', "; "));
            }
            103 => {
                note("hands down");
                s.hands_up(false);
            }
            104 => {
                note("to a moon");
                s.controls.travel = Some(Some(2));
            }
            108 => s.key_pressed(KeyCode::Digit4),
            114 => {
                note("back again");
                s.controls.travel = Some(None);
            }
            120 => {
                note("finished");
                self.stop(event_loop, None);
            }
            _ => {}
        }
    }

    fn stop(&mut self, event_loop: &ActiveEventLoop, error: Option<String>) {
        self.error = self.error.take().or(error);
        event_loop.exit();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.state.is_none() && self.opening.is_none() {
            match State::open(event_loop, &self.config, self.backend, &self.mode) {
                Ok(o) => self.opening = Some(o),
                Err(e) => self.stop(event_loop, Some(e)),
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        // Before there is a world, the window can only be sized and closed.
        if let Some(o) = self.opening.as_mut().filter(|o| o.window.id() == id) {
            let _ = o.panel_input.on_window_event(&o.window, &event);
            match event {
                WindowEvent::Resized(size) => o.resize(size.width, size.height),
                WindowEvent::CloseRequested => self.stop(event_loop, None),
                _ => {}
            }
            return;
        }
        // Late events may still arrive for a window that is already gone.
        let Some(state) = self.state.as_mut().filter(|s| s.window.id() == id) else {
            return;
        };
        // While the hands are up the mouse is theirs, and not the panel's.
        let mouse = matches!(
            event,
            WindowEvent::MouseInput { .. } | WindowEvent::CursorMoved { .. }
        );
        let used_by_panel = !(state.walker.out && mouse)
            && state
                .panel_input
                .on_window_event(&state.window, &event)
                .consumed;
        match event {
            WindowEvent::CloseRequested => {
                let unfinished = matches!(self.mode, Mode::Benchmark(_));
                self.stop(
                    event_loop,
                    unfinished.then(|| "The benchmark was closed early.".into()),
                );
            }
            WindowEvent::Resized(size) => state.resize(size),
            WindowEvent::Focused(false) => {
                state.keys.clear();
                state.hands_up(false);
                state.set_looking(false);
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(key) = event.physical_key {
                    if event.state == ElementState::Released {
                        state.keys.remove(&key);
                    } else if !used_by_panel {
                        state.keys.insert(key);
                        if !event.repeat {
                            state.key_pressed(key);
                        }
                    }
                }
            }
            WindowEvent::MouseInput {
                button, state: s, ..
            } if state.walker.out => {
                let down = s == ElementState::Pressed;
                match button {
                    MouseButton::Left => state.buttons.0 = down,
                    MouseButton::Right => state.buttons.1 = down,
                    _ => {}
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state: s,
                ..
            } => {
                state.set_looking(s == ElementState::Pressed && !used_by_panel);
            }
            WindowEvent::MouseWheel { delta, .. } if !used_by_panel => {
                let steps = match delta {
                    MouseScrollDelta::LineDelta(_, y) => f64::from(y),
                    MouseScrollDelta::PixelDelta(p) => p.y / 40.0,
                };
                if state.controls.telescope {
                    // The wheel brings things closer.
                    state.controls.telescope_view =
                        (state.controls.telescope_view * 0.85f64.powf(steps)).clamp(0.5, 25.0);
                } else {
                    state.input.speed_steps += steps;
                }
            }
            WindowEvent::RedrawRequested if self.benchmark.is_none() => {
                match state.frame(&self.config, &self.mode) {
                    Ok(Next::Continue) => {
                        if matches!(self.mode, Mode::SelfTest) {
                            self.script += 1;
                            self.self_test(event_loop);
                        }
                    }
                    Ok(Next::Exit) => self.stop(event_loop, None),
                    Ok(Next::RunBenchmark) => {
                        state
                            .window
                            .set_title("TerraCognita: benchmark is running, please wait");
                        let data = self.data.clone();
                        self.benchmark =
                            Some(std::thread::spawn(move || benchmark::run_all(&data)));
                    }
                    Err(e) => self.stop(event_loop, Some(e)),
                }
            }
            _ => {}
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let (Some(state), DeviceEvent::MouseMotion { delta: (x, y) }) = (&mut self.state, event)
            && state.looking
        {
            // Through the telescope, the view turns as slowly as it is narrow.
            let narrow = if state.controls.telescope {
                state.controls.telescope_view / f64::from(self.config.camera.field_of_view)
            } else {
                1.0
            };
            let k = LOOK_SPEED * self.config.camera.mouse_sensitivity * narrow;
            state.input.yaw += x * k;
            state.input.pitch -= y * k;
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(opening) = self.opening.take_if(|o| o.is_ready()) {
            match State::of(opening, &self.config, &self.mode) {
                Ok(mut s) => {
                    s.shelf = crate::ledger::Shelf::new(&self.data);
                    self.state = Some(s);
                }
                Err(e) => self.stop(event_loop, Some(e)),
            }
        }
        if let Some(opening) = &mut self.opening {
            opening.draw();
            return;
        }
        if let Some(running) = self.benchmark.take_if(|b| b.is_finished()) {
            let result = running
                .join()
                .unwrap_or_else(|_| Err("The benchmark crashed. See the log file.".into()));
            match (result, &mut self.state) {
                (Ok(text), Some(state)) => {
                    tracing::info!("\n{text}");
                    state.window.set_title("TerraCognita");
                    state.last_frame = Instant::now();
                    state.benchmark_report = Some(text);
                    state.shelf.read_again();
                    state.shelf.open = true;
                }
                (Err(e), _) => self.stop(event_loop, Some(e)),
                _ => {}
            }
        }
        if self.benchmark.is_some() {
            std::thread::sleep(Duration::from_millis(50));
            return;
        }
        if let Some(state) = &self.state {
            state.window.request_redraw();
        }
    }
}

enum Next {
    Continue,
    Exit,
    RunBenchmark,
}

struct BenchmarkProgress {
    /// Set once the first picture is complete.
    started: Option<Instant>,
    parts: Vec<Part>,
    /// Part of the journey being measured, once warmed up.
    now: Option<usize>,
    restarts: u32,
    at_sea: bool,
    /// Round an eruption: where its vent is, and since when it is waited
    /// for to be ready.
    at_fire: Option<glam::DVec3>,
    fire_asked: Option<Instant>,
    /// Frames in a row in which nothing in view was missing or late.
    ready: u32,
}

impl BenchmarkProgress {
    fn new(restarts: u32) -> Self {
        Self {
            started: None,
            parts: (0..PARTS.len() + benchmark::COSTS.len())
                .map(|_| Part::default())
                .collect(),
            now: None,
            restarts,
            at_sea: false,
            at_fire: None,
            fire_asked: None,
            ready: 0,
        }
    }
}

struct State {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    /// The window changed; adapt before drawing the next frame.
    reconfigure: bool,
    failed_attempts: u32,
    gpu: Gpu,
    card_memory: Option<u64>,
    target: SceneTarget,
    renderer: Renderer,
    /// The world we are on: the planet, or a moon.
    planet: PlanetWorld,
    /// The planet, while we are on a moon.
    away: Option<crate::away::Away>,
    /// The way into the world beneath.
    downward: crate::downward::Downward,
    passage: crate::passage::Passage,
    ears: crate::planet::ears::Ears,
    walker: crate::walker::Walker,
    /// The left and the right button, while the hands are up.
    buttons: (bool, bool),
    speaker: crate::speaker::Speaker,
    terrain: crate::config::Terrain,
    overlay: Overlay,
    panel_input: egui_winit::State,
    panel_visible: bool,
    scene: TestScene,
    /// The world currently shown.
    world: WorldKind,
    camera: Camera,
    controls: Controls,
    /// The evolution lab: a window of its own, apart from the world.
    lab: crate::lab::Lab,
    /// The same for the sea.
    sea_lab: crate::sea_lab::SeaLab,
    /// The same for buildings.
    build_lab: crate::build_lab::BuildLab,
    rock_lab: crate::rock_lab::RockLab,
    fungus_lab: crate::fungus_lab::FungusLab,
    erosion: crate::erosion_monitor::Monitor,
    tectonics: crate::tectonics_monitor::Monitor,
    laws: crate::laws_monitor::LawsMonitor,
    congruence: crate::congruence_monitor::CongruenceMonitor,
    caves: crate::cave_monitor::CaveMonitor,
    chart: crate::star_chart::StarChart,
    keys: HashSet<KeyCode>,
    input: Input,
    looking: bool,
    started: Instant,
    last_frame: Instant,
    frame_times: History,
    gpu_times: History,
    ease: crate::ease::Ease,
    memory: (Instant, Option<u64>, Option<u64>),
    benchmark: Option<BenchmarkProgress>,
    benchmark_report: Option<String>,
    shelf: crate::ledger::Shelf,
}

impl State {
    /// Opens the window; its world is made meanwhile.
    fn open(
        event_loop: &ActiveEventLoop,
        config: &Config,
        backend: BackendChoice,
        mode: &Mode,
    ) -> Result<Opening, String> {
        let measuring = matches!(mode, Mode::Benchmark(_));
        // (The report tells which part of the ground takes how long.)
        tc_worldgen::stopwatch::run(measuring);
        let mut attributes = Window::default_attributes().with_title("TerraCognita");
        attributes = if measuring {
            // The same number of pixels on every computer, whatever its display scaling.
            attributes
                .with_inner_size(PhysicalSize::<u32>::from(benchmark::SIZE))
                .with_resizable(false)
                .with_title("TerraCognita benchmark: please wait")
        } else {
            attributes
                .with_inner_size(LogicalSize::new(config.window.width, config.window.height))
                .with_min_inner_size(LogicalSize::new(320, 240))
                .with_fullscreen(
                    config
                        .window
                        .fullscreen
                        .then_some(Fullscreen::Borderless(None)),
                )
        };
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .map_err(|e| e.to_string())?,
        );
        let (gpu, surface) = Gpu::open(backend, measuring, Some(window.clone()))?;
        let surface = surface.expect("a window was given");

        let size = window.inner_size();
        let mut surface_config = surface
            .get_default_config(&gpu.adapter, size.width.max(1), size.height.max(1))
            .ok_or("The graphics card cannot draw to this window.")?;
        let formats = surface.get_capabilities(&gpu.adapter).formats;
        if let Some(f) = formats.iter().find(|f| {
            matches!(
                f,
                wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Rgba8UnormSrgb
            )
        }) {
            surface_config.format = *f;
        }
        let vsync = config.graphics.vsync && !measuring;
        surface_config.present_mode = present_mode(vsync);
        let egui = egui::Context::default();
        egui.set_theme(egui::Theme::Dark);
        let panel_input = egui_winit::State::new(
            egui,
            egui::ViewportId::ROOT,
            &window,
            Some(window.scale_factor() as f32),
            None,
            Some(gpu.device.limits().max_texture_dimension_2d as usize),
        );
        let wind = if measuring { 9.0 } else { config.sea.wind };
        Ok(Opening::new(
            window,
            gpu,
            surface,
            surface_config,
            panel_input,
            config,
            wind,
        ))
    }

    /// The window with its world, once that is made.
    fn of(opening: Opening, config: &Config, mode: &Mode) -> Result<Self, String> {
        let measuring = matches!(mode, Mode::Benchmark(_));
        let vsync = config.graphics.vsync && !measuring;
        let (mut planet, opened) = opening.done()?;
        let Opened {
            window,
            gpu,
            surface,
            surface_config,
            panel_input,
            overlay,
        } = opened;
        let scene = TestScene::new(config.planet.radius, config.scene.blocks);
        planet.squares = config.ground.squares;
        planet.clouds = config.weather.clouds;
        planet.rain = config.weather.rain;
        // The lab's life grows under the world's own pull.
        let pull = planet.planet.pull();
        planet.exposure = config.exposure();
        planet.shading = config.shading();
        let world = WorldKind::Planet;
        let camera = match world {
            WorldKind::Test => VIEWPOINTS[0].camera(&scene.frame),
            WorldKind::Planet => planet.viewpoints[0].camera.clone(),
        };

        let now = Instant::now();
        Ok(Self {
            card_memory: platform::card_memory(gpu.info.vendor, gpu.info.device),
            target: SceneTarget::new(&gpu, surface_config.format),
            renderer: Renderer::new(&gpu, surface_config.format),
            overlay,
            camera,
            world,
            lab: crate::lab::Lab::under(pull),
            sea_lab: crate::sea_lab::SeaLab::default(),
            build_lab: Default::default(),
            rock_lab: Default::default(),
            fungus_lab: Default::default(),
            erosion: Default::default(),
            tectonics: Default::default(),
            laws: Default::default(),
            congruence: Default::default(),
            caves: Default::default(),
            chart: Default::default(),
            controls: Controls {
                precision: Precision::CameraRelative,
                vsync,
                viewpoint: None,
                run_benchmark: false,
                benchmark_memory: false,
                erosion_monitor: false,
                tectonics_monitor: false,
                laws_monitor: false,
                congruence_monitor: false,
                cave_monitor: false,
                star_chart: false,
                ring_watch: false,
                walking: false,
                volume: config.sound.volume.clamp(0.0, 1.0),
                lamp: true,
                wind: planet.wind,
                world,
                seed_text: planet.planet.seed.to_string(),
                new_seed: None,
                // Every benchmark sees the same sky.
                time_speed: if measuring { 0.0 } else { config.time.speed },
                skip: 0.0,
                first_morning: false,
                sun_eclipse: false,
                moon_eclipse: false,
                fall: false,
                beasts: true,
                gate: false,
                gate_start: false,
                gate_told: false,
                telescope: false,
                asked: Default::default(),
                storm_watch: false,
                volcano_watch: None,
                cave_watch: None,
                downward: None,
                is_below: false,
                eruption_watch: None,
                travel: None,
                // The soft look is the main one.
                look: tc_render::RETRO[0].look,
                retro: Some(0),

                telescope_view: 8.0,
                fight: String::new(),
                note: String::new(),
            },
            panel_visible: !measuring,
            benchmark: measuring.then(|| BenchmarkProgress::new(0)),
            window,
            surface,
            surface_config,
            reconfigure: true,
            failed_attempts: 0,
            gpu,
            panel_input,
            scene,
            planet,
            away: None,
            downward: Default::default(),
            passage: Default::default(),
            ears: Default::default(),
            walker: Default::default(),
            buttons: (false, false),
            speaker: crate::speaker::Speaker::new(),
            terrain: config.terrain.clone(),
            keys: HashSet::new(),
            input: Input::default(),
            looking: false,
            started: now,
            last_frame: now,
            frame_times: History::new(240),
            gpu_times: History::new(120),
            ease: Default::default(),
            memory: (now, platform::process_memory(), None),
            benchmark_report: None,
            shelf: Default::default(),
        })
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        // A minimised window has no size. Keep the old one until it returns.
        if size.width > 0 && size.height > 0 {
            self.surface_config.width = size.width;
            self.surface_config.height = size.height;
            self.reconfigure = true;
        }
    }

    /// A benchmark whose window changed size starts over in the right size.
    fn keep_benchmark_size(&mut self) {
        let size = (self.surface_config.width, self.surface_config.height);
        if let Some(b) = &mut self.benchmark
            && size != benchmark::SIZE
            && b.restarts < benchmark::MAX_RESTARTS
        {
            tracing::warn!(
                "benchmark window became {} x {}, starting over",
                size.0,
                size.1
            );
            *b = BenchmarkProgress::new(b.restarts + 1);
            self.window.set_maximized(false);
            if let Some(now) = self
                .window
                .request_inner_size(PhysicalSize::<u32>::from(benchmark::SIZE))
            {
                self.resize(now);
            }
            // The window system needs a moment to answer.
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Fits the drawing area to the window.
    ///
    /// Only called between frames: Windows refuses while any part of the last
    /// picture is still held. Should it refuse all the same, the next frame
    /// tries again.
    fn prepare_surface(&mut self) -> Result<(), String> {
        let wait = wgpu::PollType::Wait {
            submission_index: None,
            timeout: Some(Duration::from_secs(2)),
        };
        let _ = self.gpu.device.poll(wait);
        let errors = self
            .gpu
            .device
            .push_error_scope(wgpu::ErrorFilter::Validation);
        self.surface
            .configure(&self.gpu.device, &self.surface_config);
        match pollster::block_on(errors.pop()) {
            None => {
                self.reconfigure = false;
                self.failed_attempts = 0;
            }
            Some(e) => {
                self.failed_attempts += 1;
                tracing::warn!("window not ready, attempt {}: {e}", self.failed_attempts);
                if self.failed_attempts > 100 {
                    return Err(format!(
                        "Windows does not allow drawing to the window.\n\n{e}"
                    ));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        Ok(())
    }

    fn set_looking(&mut self, on: bool) {
        if on == self.looking {
            return;
        }
        self.looking = on;
        let result = if on {
            self.window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| self.window.set_cursor_grab(CursorGrabMode::Confined))
        } else {
            self.window.set_cursor_grab(CursorGrabMode::None)
        };
        if let Err(e) = result {
            tracing::debug!("cursor: {e}");
        }
        self.window.set_cursor_visible(!on);
    }

    /// Hands up to fight, or down again. While they are up the mouse looks
    /// around without a button held.
    fn hands_up(&mut self, on: bool) {
        if on != self.walker.out {
            self.walker.out = on;
            self.buttons = (false, false);
            self.set_looking(on);
        }
    }

    fn key_pressed(&mut self, key: KeyCode) {
        match key {
            KeyCode::KeyX => {
                if self.controls.walking && self.world == WorldKind::Planet {
                    self.hands_up(!self.walker.out);
                } else {
                    self.controls.note = "Walk first (G), then take up a weapon".into();
                }
            }
            KeyCode::KeyC if self.walker.out => self.walker.takes(None),
            KeyCode::KeyN if self.walker.out => {
                let other = self.walker.other();
                self.walker.turns_into(other);
            }
            KeyCode::Digit1 => self.controls.viewpoint = Some(0),
            KeyCode::Digit2 => self.controls.viewpoint = Some(1),
            KeyCode::Digit3 => self.controls.viewpoint = Some(2),
            KeyCode::Digit4 => self.controls.viewpoint = Some(3),
            KeyCode::Digit5 => self.controls.viewpoint = Some(4),
            KeyCode::Digit6 => self.controls.viewpoint = Some(5),
            KeyCode::Digit7 => self.controls.viewpoint = Some(6),
            KeyCode::KeyZ => self.controls.telescope = !self.controls.telescope,
            KeyCode::KeyK => {
                self.controls.retro = match self.controls.retro {
                    None => Some(0),
                    Some(i) if i + 1 < tc_render::RETRO.len() => Some(i + 1),
                    Some(_) => None,
                };
                if let Some(i) = self.controls.retro {
                    self.controls.look = tc_render::RETRO[i].look;
                }
            }
            KeyCode::KeyL => self.controls.look = (self.controls.look + 1) % tc_render::LOOKS.len(),
            KeyCode::KeyH => self.controls.skip += 3600.0,
            KeyCode::KeyM => self.controls.fall = true,
            KeyCode::KeyB => self.controls.gate = true,
            KeyCode::KeyJ => self.chart.open = !self.chart.open,
            KeyCode::Digit8 => self.controls.viewpoint = Some(7),
            KeyCode::Digit9 => self.controls.viewpoint = Some(8),
            KeyCode::Digit0 => self.controls.viewpoint = Some(9),
            KeyCode::KeyG => self.controls.walking = !self.controls.walking,
            KeyCode::KeyF => self.controls.lamp = !self.controls.lamp,
            KeyCode::KeyT => {
                self.hands_up(false);
                self.controls.world = match self.world {
                    WorldKind::Planet => WorldKind::Test,
                    WorldKind::Test => WorldKind::Planet,
                }
            }
            KeyCode::KeyV => self.controls.vsync = !self.controls.vsync,
            KeyCode::KeyP => {
                self.controls.precision = match self.controls.precision {
                    Precision::Naive => Precision::CameraRelative,
                    Precision::CameraRelative => Precision::Naive,
                }
            }
            KeyCode::F1 => self.panel_visible = !self.panel_visible,
            KeyCode::F11 => {
                let on = self.window.fullscreen().is_some();
                self.window
                    .set_fullscreen((!on).then_some(Fullscreen::Borderless(None)));
            }
            _ => {}
        }
    }

    fn frame(&mut self, config: &Config, mode: &Mode) -> Result<Next, String> {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            std::thread::sleep(Duration::from_millis(20));
            self.last_frame = Instant::now();
            return Ok(Next::Continue);
        }
        if self.reconfigure {
            self.prepare_surface()?;
            if self.reconfigure {
                return Ok(Next::Continue);
            }
        }
        self.keep_benchmark_size();
        let texture = match self.surface.get_current_texture() {
            Frame::Success(t) | Frame::Suboptimal(t) => t,
            Frame::Timeout | Frame::Occluded => {
                std::thread::sleep(Duration::from_millis(10));
                return Ok(Next::Continue);
            }
            Frame::Outdated | Frame::Lost => {
                self.reconfigure = true;
                return Ok(Next::Continue);
            }
            Frame::Validation => {
                return Err("The graphics driver refused to draw. See the log file.".into());
            }
        };

        let now = Instant::now();
        let dt = now - self.last_frame;
        self.last_frame = now;
        let ms = dt.as_secs_f32() * 1000.0;
        self.frame_times.push(ms);

        let mut finished = false;
        let mut struck = None;
        if let Some(b) = &mut self.benchmark {
            let seconds = config.benchmark.seconds;
            let passed = b.started.map_or(0.0, |s| s.elapsed().as_secs_f64()) - WARM_UP_SECONDS;
            let t = (passed / seconds).clamp(0.0, 1.0);
            // Round the eruption time runs, and fast: what is measured
            // there is the lava being stepped and the ground under it
            // being made anew, not a still picture of it.
            if b.at_fire.is_some() && b.started.is_some() {
                let clock = self.planet.clock() + dt.as_secs_f64().min(0.1) * benchmark::FIRE_SPEED;
                self.planet.set_clock(clock);
            }
            self.camera = if let Some(vent) = b.at_fire {
                benchmark::round_the_fire(&self.planet, vent, passed.max(0.0))
            } else if b.at_sea {
                benchmark::over_the_sea(&self.planet, passed)
            } else {
                benchmark::journey(&self.planet, t, seconds)
            };
            let cost = benchmark::cost(passed - seconds)
                .filter(|_| !b.at_sea && b.at_fire.is_none() && passed >= seconds);
            b.now = if passed <= 0.0 {
                None
            } else if b.at_fire.is_some() {
                Some(benchmark::FIRE)
            } else if b.at_sea {
                Some(benchmark::SEA)
            } else if let Some((i, settled)) = cost {
                settled.then_some(PARTS.len() + i)
            } else {
                Some(benchmark::part(t))
            };
            let left_out = cost.map(|c| c.0);
            benchmark::leave_out(
                &mut self.planet,
                left_out,
                config.exposure(),
                config.shading(),
            );
            self.controls.retro = (left_out != Some(benchmark::EVERY_PIXEL)).then_some(0);
            if let Some(i) = b.now {
                b.parts[i].add_frame(ms, self.planet.late() > 0);
                b.parts[i].plants.0 += self.planet.renderer.plants_drawn();
                b.parts[i].plants.1 += self.planet.renderer.plant_calls();
            }
            // The plan of one frame ago may still belong to another place, so a
            // single good frame is not enough.
            // Round an eruption the lava must have been worked through to
            // its moment as well.
            let ready = self.planet.patches_kept() > 0
                && self.planet.patches_missing() == 0
                && self.planet.late() == 0
                && (b.at_fire.is_none()
                    || self.planet.lava_owed() == 0
                    // Other eruptions near by may take long to work
                    // through; three minutes is waited for them, no more.
                    || b.fire_asked.is_some_and(|a| a.elapsed().as_secs() > 180));
            b.ready = if ready { b.ready + 1 } else { 0 };
            if b.started.is_none() && b.ready >= 4 {
                b.started = Some(now);
            }
            if passed >= seconds && cost.is_none() && !b.at_sea && b.at_fire.is_none() {
                // Move to the coast, and wait until it is ready.
                b.at_sea = true;
                b.started = None;
                b.ready = 0;
                self.controls.wind = benchmark::SEA_WIND;
            } else if b.at_sea && passed >= seconds * benchmark::SEA_SHARE {
                // Move to an eruption, at a moment while it runs, and wait
                // until the ground and the lava are ready.
                match benchmark::eruption(&self.planet, true) {
                    Some((vent, clock, stormy)) => {
                        tracing::info!(
                            "benchmark: round an eruption, {}",
                            if stormy {
                                "with a storm over it"
                            } else {
                                "no storm found over one"
                            }
                        );
                        b.at_sea = false;
                        b.at_fire = Some(vent);
                        b.fire_asked = Some(now);
                        b.started = None;
                        b.ready = 0;
                        self.planet.planet.live().watch(vent);
                        self.planet.set_clock(clock);
                    }
                    None => finished = true,
                }
            } else {
                finished = b.at_fire.is_some() && passed >= seconds * benchmark::FIRE_SHARE;
            }
        } else {
            let clock = self.planet.clock() + dt.as_secs_f64().min(0.1) * self.controls.time_speed;
            self.planet.set_clock(clock);
            let axis = |plus, minus| {
                f64::from(u8::from(self.keys.contains(&plus)))
                    - f64::from(u8::from(self.keys.contains(&minus)))
            };
            let input = Input {
                right: axis(KeyCode::KeyD, KeyCode::KeyA),
                forward: axis(KeyCode::KeyW, KeyCode::KeyS),
                up: (axis(KeyCode::KeyE, KeyCode::KeyQ) + axis(KeyCode::Space, KeyCode::KeyQ))
                    .clamp(-1.0, 1.0),
                fast: self.keys.contains(&KeyCode::ShiftLeft),
                ..std::mem::take(&mut self.input)
            };
            // A long pause must not throw the camera across the world.
            let dt = dt.as_secs_f64().min(0.1);
            let asks = crate::walker::Asks {
                strikes: self.buttons.0,
                guards: self.buttons.1,
                turns: (input.yaw, input.pitch),
                aside: input.right,
            };
            match self.world {
                WorldKind::Test => self
                    .camera
                    .update(&input, dt, |p| Place::flat(&self.scene.frame, p)),
                WorldKind::Planet => {
                    if self.controls.walking {
                        let gravity = self.planet.pull_at(self.camera.pos);
                        self.camera
                            .walk(&input, dt, gravity, |p| self.planet.place(p));
                        struck = self.walker.step(&self.planet, &self.camera, asks, dt);
                    } else {
                        self.hands_up(false);
                        let before = self.planet.place(self.camera.pos).height;
                        self.camera.update(&input, dt, |p| self.planet.place(p));
                        self.camera
                            .adapt_speed(before, self.planet.place(self.camera.pos).height);
                    }
                }
            }
        }

        let output = self.run_panel();
        self.apply_controls();

        let view = texture.texture.create_view(&Default::default());
        let pixels = (self.surface_config.width, self.surface_config.height);
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        if self.world == WorldKind::Planet {
            let now = self.started.elapsed().as_secs_f64();
            if self.benchmark.is_none() {
                let moved = self.downward.tend(
                    &self.gpu,
                    self.surface_config.format,
                    &mut self.planet,
                    &mut self.camera,
                    &self.terrain,
                    now,
                );
                if let Some(note) = moved {
                    self.controls.note = note.into();
                    self.controls.walking = true;
                    self.controls.is_below = self.downward.is_below();
                }
                self.controls.is_below = self.downward.is_below();
            }
            self.planet.time = now;
            self.planet.update(
                &self.gpu,
                self.camera.pos,
                self.started.elapsed().as_secs_f64(),
            );
            self.planet.beasts = self.controls.beasts;
            let forward = self.camera.forward(self.place().up);
            self.planet.beasts(
                &self.gpu,
                self.camera.pos,
                forward,
                self.started.elapsed().as_secs_f64(),
            );
        }
        if self.world == WorldKind::Planet && self.benchmark.is_none() {
            let gone = self.passage.tend(
                &self.gpu,
                self.surface_config.format,
                &mut encoder,
                &mut self.planet,
                &mut self.away,
                &mut self.camera,
                &self.terrain,
                self.started.elapsed().as_secs_f64(),
            );
            if let Some(note) = gone {
                self.controls.note = note.into();
                self.controls.asked = Default::default();
            }
        }
        if self.world == WorldKind::Planet
            && let Some(away) = &mut self.away
        {
            away.paint(
                &self.gpu,
                &mut encoder,
                &self.planet,
                self.camera.pos,
                self.started.elapsed().as_secs_f64(),
            );
        }
        // What there is to hear. (Not while something is measured, and no work
        // for it where it is turned off.)
        let volume = if self.world == WorldKind::Planet && self.benchmark.is_none() {
            self.controls.volume
        } else {
            0.0
        };
        if volume > 0.0 {
            let up = self.camera.pos.0.normalize();
            let right = self.camera.heading.cross(up).normalize_or_zero();
            let (heard, claps) = self.ears.listen(&self.planet, self.camera.pos, right);
            self.speaker.tell(heard, claps, volume);
            if let Some(blow) = struck {
                self.speaker.tread(blow);
            }
            if self.controls.walking
                && let Some(step) = self.ears.step(&self.planet, self.camera.pos)
            {
                self.speaker.tread(step);
            }
        } else {
            self.speaker.tell(Default::default(), Vec::new(), 0.0);
        }
        if self.world == WorldKind::Planet && self.benchmark.is_none() {
            let seen = self.controls.walking && !self.controls.telescope;
            self.walker
                .show(&self.gpu, &mut self.planet, &self.camera, seen);
            self.controls.fight.clone_from(&self.walker.note);
            // (Alone in the world, one is number nought.)
            let up = self.camera.pos.0.normalize();
            let sight = f64::from(self.chart.fov);
            self.planet
                .watches(0, self.camera.pos, self.camera.forward(up), sight);
        }
        let patches = self.planet.draw_list();
        let conditions = self.planet.conditions(self.planet.eye(self.camera.pos));
        let up = self.place().up;
        let fov = if self.controls.telescope && self.world == WorldKind::Planet {
            self.controls.telescope_view as f32
        } else {
            config.camera.field_of_view
        };
        self.chart.fov = fov;
        let mut camera = self.camera.view(up, fov);
        if self.world == WorldKind::Planet {
            camera.pos = self.planet.eye(camera.pos);
        }
        match self.world {
            WorldKind::Test => self.renderer.draw(
                &self.gpu,
                &mut self.target,
                &mut encoder,
                &view,
                pixels,
                &camera,
                &self.scene.frame,
                self.scene.sun,
                &self.scene.objects,
                self.controls.precision,
            ),
            WorldKind::Planet => self.planet.renderer.draw(
                &self.gpu,
                &mut self.target,
                &mut encoder,
                &view,
                pixels,
                &camera,
                self.planet.planet.radius,
                &conditions,
                &patches,
            ),
        }
        if let Some(out) = &output {
            let ctx = self.panel_input.egui_ctx();
            let shapes = ctx.tessellate(out.shapes.clone(), out.pixels_per_point);
            let screen = ScreenDescriptor {
                size_in_pixels: [pixels.0, pixels.1],
                pixels_per_point: out.pixels_per_point,
            };
            self.overlay.draw(
                &self.gpu,
                &mut encoder,
                &view,
                &screen,
                &shapes,
                &out.textures_delta,
            );
        }
        self.gpu.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.gpu.queue.present(texture);
        if let Some(out) = &output {
            self.overlay.free(&out.textures_delta);
        }
        for ms in self.target.collect_gpu_times(&self.gpu) {
            self.gpu_times.push(ms);
            if let Some(b) = &mut self.benchmark
                && let Some(i) = b.now
            {
                b.parts[i].gpu_ms.push(ms);
            }
            // A slower card gives up ornaments to keep the pace. Not while
            // measuring: a benchmark must time everything.
            let play = matches!(mode, Mode::Interactive) && self.benchmark.is_none();
            let changed = if play && config.graphics.ease {
                self.ease.told(ms, dt.as_secs_f32())
            } else {
                self.ease.rest()
            };
            if changed {
                let step = self.ease.step();
                tracing::info!("the card took {ms:.1} ms: now drawing {}", step.name);
                let usual = config.shading();
                self.planet.shading = tc_render::Shading {
                    shadows: usual.shadows * step.shadows,
                    hollows: usual.hollows * step.hollows,
                    mist: usual.mist * step.mist,
                };
                self.planet.lines = step.lines;
                self.controls.note = if step == crate::ease::STEPS[0] {
                    String::new()
                } else {
                    format!("To keep the pace: {}", step.name)
                };
            }
        }

        let wanted = present_mode(self.controls.vsync);
        if wanted != self.surface_config.present_mode {
            self.surface_config.present_mode = wanted;
            self.reconfigure = true;
        }
        let limit = config.graphics.max_fps;
        if !self.controls.vsync && limit > 0 && self.benchmark.is_none() {
            let due = self.last_frame + Duration::from_secs_f64(1.0 / f64::from(limit));
            std::thread::sleep(due.saturating_duration_since(Instant::now()));
        }
        if finished {
            self.save_benchmark(mode)?;
            return Ok(Next::Exit);
        }
        if std::mem::take(&mut self.controls.run_benchmark) {
            return Ok(Next::RunBenchmark);
        }
        Ok(Next::Continue)
    }

    fn place(&self) -> Place {
        match self.world {
            WorldKind::Test => Place::flat(&self.scene.frame, self.camera.pos),
            WorldKind::Planet => self.planet.place(self.camera.pos),
        }
    }

    /// Carries out what was chosen in the panel or by key.
    /// To one of the moons, or back to the planet.
    fn travel(&mut self, to: Option<usize>) {
        if to == self.planet.moon {
            return;
        }
        self.passage.shut();
        // From moon to moon the way leads over the planet.
        if let Some(away) = self.away.take() {
            let clock = self.planet.clock();
            self.planet = away.back(clock, self.planet.exposure);
            self.camera = self.planet.viewpoints[4].camera.clone();
            self.controls.walking = true;
            self.controls.note.clear();
        }
        let Some(moon) = to else { return };
        let format = self.surface_config.format;
        let going = crate::away::going(&self.planet, moon, &self.terrain);
        let made = crate::away::Made::new(&self.gpu, format, going, moon);
        self.away = Some(crate::away::Away::to(
            &self.gpu,
            format,
            &mut self.planet,
            made,
        ));
        self.controls.asked = Default::default();
        // The rim of a crater, on foot.
        self.camera = self.planet.viewpoints[2].camera.clone();
        self.controls.walking = true;
        self.controls.note = format!(
            "On {}. Space jumps, high. 1 to 5: other places",
            self.planet.heavens.moons[moon].row.name
        );
    }

    fn apply_controls(&mut self) {
        self.planet.wind = self.controls.wind;
        self.planet.lamp = self.controls.lamp;
        self.planet.look = self.controls.look;
        self.planet.retro = self.controls.retro;
        if self.benchmark.is_none() {
            self.planet.asked = self.controls.asked;
        }
        if self.controls.world != self.world {
            self.world = self.controls.world;
            self.controls.viewpoint.get_or_insert(0);
        }
        // Down, or up again.
        if let Some(down) = self.controls.downward.take() {
            if down && self.away.is_some() {
                self.travel(None);
            }
            self.downward.ask(down);
            if down {
                self.controls.note = "The world beneath is being made ready".into();
            }
        }
        if self.downward.is_below()
            && (self.controls.new_seed.is_some()
                || self.controls.storm_watch
                || self.controls.volcano_watch.is_some()
                || self.controls.cave_watch.is_some()
                || self.controls.eruption_watch.is_some()
                || self.controls.ring_watch
                || self.controls.sun_eclipse
                || self.controls.moon_eclipse
                || self.controls.travel.is_some())
        {
            self.downward.leave(&mut self.planet, &mut self.camera);
        }
        // Another world, a storm or an eclipse of the sun: all for those who
        // stand on the planet.
        if self.away.is_some()
            && (self.controls.new_seed.is_some()
                || self.controls.storm_watch
                || self.controls.volcano_watch.is_some()
                || self.controls.cave_watch.is_some()
                || self.controls.eruption_watch.is_some()
                || self.controls.ring_watch
                || self.controls.sun_eclipse
                || self.controls.moon_eclipse)
        {
            self.controls.travel = Some(None);
        }
        if let Some(to) = self.controls.travel.take() {
            self.travel(to);
        }
        if let Some(seed) = self.controls.new_seed.take() {
            // A word that was typed in stays visible as a word.
            if panel::seed_from(&self.controls.seed_text) != seed {
                self.controls.seed_text = seed.to_string();
            }
            self.passage.shut();
            self.planet.regenerate(seed);
        }
        let there = match self.world {
            WorldKind::Test => VIEWPOINTS.len(),
            WorldKind::Planet => self.planet.viewpoints.len(),
        };
        if let Some(i) = self.controls.viewpoint.take().filter(|i| *i < there.max(7)) {
            // Arrive on the ground on foot, and anywhere else in flight.
            self.controls.walking =
                self.world == WorldKind::Planet && i >= if self.away.is_some() { 2 } else { 4 };
            let i = i.min(self.planet.viewpoints.len().saturating_sub(1));
            self.camera = match self.world {
                WorldKind::Test => {
                    VIEWPOINTS[i.min(VIEWPOINTS.len() - 1)].camera(&self.scene.frame)
                }
                WorldKind::Planet if self.planet.viewpoints[i].name == MOON_WATCH => {
                    let (camera, clock) = self.planet.moon_watch();
                    self.planet.set_clock(clock);
                    self.controls.note = "A night with the green moon high. Z: telescope".into();
                    camera
                }
                WorldKind::Planet => self.planet.viewpoints[i].camera.clone(),
            };
        }
        if std::mem::take(&mut self.controls.storm_watch) {
            self.controls.asked = Default::default();
            self.controls.note = match self.planet.storm_watch(&self.gpu, self.camera.pos) {
                Some(camera) => {
                    self.controls.walking = true;
                    self.camera = camera;
                    "Inside the nearest storm".into()
                }
                None => "No storm rains on land just now. Try a day later".into(),
            };
        }
        if let Some(which) = self.controls.eruption_watch.take() {
            self.controls.note = match benchmark::eruption(&self.planet, which == 1) {
                Some((vent, clock, stormy)) => {
                    // A leap in time to a moment while it runs.
                    self.planet.planet.live().watch(vent);
                    self.planet.set_clock(clock);
                    self.controls.walking = true;
                    self.camera = benchmark::round_the_fire(&self.planet, vent, 0.0);
                    if stormy {
                        "An eruption with a storm over it. Its lava is being worked through".into()
                    } else {
                        "An eruption. Its lava is being worked through".into()
                    }
                }
                None => "This world has no eruption to come on land".into(),
            };
        }
        if std::mem::take(&mut self.controls.ring_watch) {
            let from = self.camera.pos.0.normalize();
            let radius = self.planet.planet.radius;
            // Wider and wider about.
            let near = [3_000.0, 9_000.0, 27_000.0].into_iter().find_map(|reach| {
                let rings = self.planet.planet.fairy_rings(from, reach);
                rings.into_iter().min_by(|a, b| {
                    let far = |r: &tc_worldgen::fairy::Ring| r.middle.normalize().distance(from);
                    far(a).total_cmp(&far(b))
                })
            });
            self.controls.note = match near {
                Some(ring) => {
                    let foot = ring.middle.normalize();
                    let side = foot.any_orthonormal_vector();
                    let stand = (foot + side * ((ring.radius + 1.8) / radius)).normalize();
                    let frame = tc_coords::LocalFrame::on_sphere(stand, radius);
                    let to = foot - stand;
                    let yaw = to.dot(frame.east).atan2(to.dot(frame.north)).to_degrees();
                    let high = self.planet.true_height(stand) + crate::camera::EYE_HEIGHT;
                    self.controls.walking = true;
                    self.camera = Camera::new(&frame, frame.at(0.0, 0.0, high), yaw, -20.0, 4.0);
                    format!(
                        "A fairy ring, {:.0} m across and {:.0} years old",
                        2.0 * ring.radius,
                        ring.age
                    )
                }
                None => "No fairy ring within 27 km: they are rare".into(),
            };
        }
        if let Some(which) = self.controls.cave_watch.take() {
            let cause = crate::panel::CAVES[usize::from(which)].1;
            let found =
                self.planet
                    .cave_watch(self.camera.pos, cause, 0, crate::planet::InCave::Mouth);
            self.controls.note = match found {
                Some((camera, note)) => {
                    self.controls.walking = true;
                    self.camera = camera;
                    note
                }
                None => "This world has no such cave".into(),
            };
        }
        if self.controls.world == WorldKind::Planet && std::env::var("TC_FLOOD").is_err() {
            self.planet.flood_by_hand = self.caves.by_hand();
        }
        if let Some((cave, spot)) = self.caves.go.take() {
            let up = self.camera.pos.0.normalize();
            self.controls.note = match self.planet.stand_in(&cave, spot, up) {
                Some((camera, note)) => {
                    self.controls.walking = true;
                    self.camera = camera;
                    note
                }
                None => "This cave has none".into(),
            };
        }
        if let Some(which) = self.controls.volcano_watch.take() {
            self.controls.note = match self.planet.volcano_watch(self.camera.pos, which) {
                Some((camera, note)) => {
                    self.controls.walking = true;
                    self.camera = camera;
                    note
                }
                None => "This world has no such volcano".into(),
            };
        }
        let skip = std::mem::take(&mut self.controls.skip);
        if skip != 0.0 {
            self.planet.set_clock(self.planet.clock() + skip);
            self.controls.note.clear();
        }
        if std::mem::take(&mut self.controls.first_morning) {
            self.planet.set_clock(0.0);
            self.controls.note.clear();
        }
        if std::mem::take(&mut self.controls.fall) {
            self.controls.note = self.planet.bring_down(self.camera.pos.0.normalize());
        }
        if std::mem::take(&mut self.controls.gate) {
            // Asked once, the way is told; asked again, we are taken there.
            let go = std::mem::take(&mut self.controls.gate_told);
            let (camera, note) = self.planet.gate_watch(self.camera.pos, go);
            match camera {
                Some(camera) => {
                    self.controls.walking = true;
                    self.camera = camera;
                }
                None => self.controls.gate_told = true,
            }
            self.controls.note = note;
        }
        if std::mem::take(&mut self.controls.gate_start)
            && let (Some(camera), note) = self.planet.gate_watch(self.camera.pos, true)
        {
            self.controls.walking = true;
            self.controls.note = note;
            self.camera = camera;
        }
        // Arrive twenty minutes of the world's time before the darkest moment.
        const BEFORE: f64 = 1200.0;
        let heavens = &self.planet.heavens;
        let place = self.camera.pos.0.normalize() * self.planet.planet.radius;
        let found = if std::mem::take(&mut self.controls.sun_eclipse) {
            Some(
                heavens
                    .next_sun_eclipse(self.planet.clock() + BEFORE, place, self.planet.sky_size)
                    .map(|(clock, left)| {
                        let covered = 100.0 * (1.0 - left);
                        (
                            clock,
                            format!(
                                "Eclipse of the sun: {covered:.0}% covered at most. Look at the sun"
                            ),
                        )
                    }),
            )
        } else if std::mem::take(&mut self.controls.moon_eclipse) {
            Some(
                heavens
                    .next_moon_eclipse(self.planet.clock() + BEFORE)
                    .map(|(clock, _)| {
                        (
                            clock,
                            "Eclipse of the moon. It may be below the horizon here".to_string(),
                        )
                    }),
            )
        } else {
            None
        };
        match found {
            Some(Some((clock, note))) => {
                self.planet.set_clock(clock - BEFORE);
                self.controls.note = note;
            }
            Some(None) => self.controls.note = "None in the next thirty years".into(),
            None => {}
        }
    }

    fn run_panel(&mut self) -> Option<egui::FullOutput> {
        if self.benchmark.is_some() {
            return None;
        }
        if self.memory.0.elapsed() > Duration::from_millis(500) || self.memory.2.is_none() {
            let graphics = self
                .gpu
                .device
                .generate_allocator_report()
                .map(|r| r.total_allocated_bytes);
            self.memory = (Instant::now(), platform::process_memory(), graphics);
        }
        let raw = self.panel_input.take_egui_input(&self.window);
        let ctx = self.panel_input.egui_ctx().clone();
        let driver = format!("{} {}", self.gpu.info.driver, self.gpu.info.driver_info);
        let names: Vec<&str> = match self.world {
            WorldKind::Test => VIEWPOINTS.iter().map(|v| v.name).collect(),
            WorldKind::Planet => self.planet.viewpoints.iter().map(|v| v.name).collect(),
        };
        let data = PanelData {
            card: &self.gpu.info.name,
            card_memory: self.card_memory,
            backend: self.gpu.backend_name(),
            driver: driver.trim(),
            size: (self.surface_config.width, self.surface_config.height),
            frame_times: &self.frame_times,
            gpu_times: &self.gpu_times,
            process_memory: self.memory.1,
            graphics_memory: self.memory.2,
            height: self.place().height,
            position: self.camera.pos.0.to_array(),
            speed_setting: if self.controls.walking {
                self.camera.walk_speed
            } else {
                self.camera.speed
            },
            speed: self.camera.current_speed(),
            viewpoints: &names,
            world: match self.world {
                WorldKind::Test => WorldData::Test {
                    objects: self.scene.objects.len(),
                },
                WorldKind::Planet => WorldData::Planet {
                    seed: self.planet.planet.seed,
                    patches: self.planet.patches_kept(),
                    missing: self.planet.patches_missing(),
                    drawn: self.planet.renderer.patches_drawn(),
                    plants: (
                        self.planet.renderer.plants_drawn(),
                        self.planet.renderer.plant_calls(),
                    ),
                    spacing: self.planet.spacing_below(self.camera.pos),
                    waves: self.planet.wave_height(),
                    biome: self.planet.biome(self.camera.pos),
                    weather: self.planet.weather_note(self.camera.pos),
                    ground: self.planet.ground_note(self.camera.pos),
                    beasts: self.planet.beasts_note(),
                    sky: {
                        let p = &self.planet;
                        let up = self.camera.pos.0.normalize();
                        let later = p.heavens.at(p.clock() + 60.0).tide(up);
                        Box::new(SkyData {
                            day: (p.clock() / p.heavens.settings.day).floor() as i64 + 1,
                            hour: p.local_time(self.camera.pos),
                            moons: p
                                .heavens
                                .moons
                                .iter()
                                .zip(&p.sky.moons)
                                .enumerate()
                                .map(|(i, (m, now))| {
                                    let to = now.center - self.camera.pos.0;
                                    panel::MoonNote {
                                        name: m.row.name,
                                        lit: now.lit,
                                        up: to.dot(up) > 0.0,
                                        distance: to.length(),
                                        radius: m.radius,
                                        days: m.orbit.period() / 86_400.0,
                                        tide: m.tide,
                                        heat: m.heat,
                                        here: p.moon == Some(i),
                                        open: crate::away::can_land(i),
                                    }
                                })
                                .collect(),
                            waxing: p.sky.waxing,
                            tide: p.tide(up),
                            rising: later > p.tide(up),
                            daylight: p.daylight(self.camera.pos),
                        })
                    },
                },
            },
        };
        let controls = &mut self.controls;
        let report = &mut self.benchmark_report;
        let visible = self.panel_visible;
        let lab = &mut self.lab;
        let sea_lab = &mut self.sea_lab;
        let build_lab = &mut self.build_lab;
        let rock_lab = &mut self.rock_lab;
        let fungus_lab = &mut self.fungus_lab;
        let caves = &mut self.caves;
        caves.open |= std::mem::take(&mut controls.cave_monitor);
        let chart = &mut self.chart;
        chart.open |= std::mem::take(&mut controls.star_chart);
        let over = {
            let up = self.camera.pos.0.normalize();
            crate::star_chart::Over {
                heavens: &self.planet.heavens,
                clock: self.planet.clock(),
                up,
                sun: self.planet.sun.dot(up),
                charted: self.planet.charted() && self.world == WorldKind::Planet,
                view: self.camera.view(up, chart.fov.max(1.0)),
            }
        };
        let laws = &mut self.laws;
        laws.open |= std::mem::take(&mut controls.laws_monitor);
        let congruence = &mut self.congruence;
        congruence.open |= std::mem::take(&mut controls.congruence_monitor);
        let erosion = &mut self.erosion;
        erosion.open |= std::mem::take(&mut controls.erosion_monitor);
        let plates = &mut self.tectonics;
        plates.open |= std::mem::take(&mut controls.tectonics_monitor);
        let (ground, walker) = (&self.planet.planet, self.camera.pos.0.normalize());
        let shelf = &mut self.shelf;
        shelf.open |= std::mem::take(&mut controls.benchmark_memory);
        let output = ctx.run_pass(raw, |ctx| {
            if visible {
                panel::show(ctx, &data, controls);
                lab.show(ctx);
                sea_lab.show(ctx);
                build_lab.show(ctx);
                rock_lab.show(ctx);
                fungus_lab.show(ctx);
                erosion.show(ctx, ground, walker);
                plates.show(ctx, ground, walker);
                laws.show(ctx);
                congruence.show(ctx, ground, walker);
                caves.show(ctx, ground, walker);
                shelf.show(ctx);
            }
            chart.show(ctx, &over);
            if let Some(text) = report {
                let mut open = true;
                egui::Window::new("Benchmark result")
                    .default_width(640.0)
                    .open(&mut open)
                    .default_pos([360.0, 12.0])
                    .show(ctx, |ui| {
                        ui.monospace(text.as_str());
                        ui.label(format!("Saved as {}", benchmark::RESULT_FILE));
                    });
                if !open {
                    *report = None;
                }
            }
        });
        if !self.looking {
            self.panel_input
                .handle_platform_output(&self.window, output.platform_output.clone());
        }
        Some(output)
    }

    fn save_benchmark(&mut self, mode: &Mode) -> Result<(), String> {
        let (Some(b), Mode::Benchmark(path)) = (self.benchmark.take(), mode) else {
            return Ok(());
        };
        let run = Run {
            backend: self.gpu.backend_name().into(),
            card: self.gpu.info.name.clone(),
            driver: format!("{} {}", self.gpu.info.driver, self.gpu.info.driver_info),
            size: (self.surface_config.width, self.surface_config.height),
            parts: b.parts,
            graphics_memory: self
                .gpu
                .device
                .generate_allocator_report()
                .map(|r| r.total_allocated_bytes),
            program_memory: platform::process_memory(),
        };
        std::fs::write(path, run.report()).map_err(|e| e.to_string())
    }
}

fn present_mode(vsync: bool) -> wgpu::PresentMode {
    // Both choose the best mode that the card supports.
    if vsync {
        wgpu::PresentMode::AutoVsync
    } else {
        wgpu::PresentMode::AutoNoVsync
    }
}
