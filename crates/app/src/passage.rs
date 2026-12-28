//! Through a gate, and the true picture of what lies behind it.
//!
//! Whoever comes near a gate has the place it leads to made ready behind his
//! back, on a thread, and its ground laid there where he would come out. Once
//! that stands, it is painted from the middle of the far mouth, a side at a
//! time, and that picture is what the near mouth shows. Who steps into the mouth
//! then stands in the far place in the very next frame, heading as he did.
//!
//! The planet and the moon take turns at being the world one stands in; the
//! other is kept (`away.rs`), so the way back is as short.

use crate::away::{Away, Made, going};
use crate::camera::Camera;
use crate::config::Terrain;
use crate::gates::MOON;
use crate::planet::PlanetWorld;
use glam::DVec3;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_coords::WorldPos;
use tc_render::{Behind, Gpu, SceneTarget, View, wgpu};

/// Metres from a gate within which the far place is made, and beyond which it
/// is let go again.
const FROM: f64 = 90.0;
const UNTIL: f64 = 400.0;
/// Dots along each side of the six pictures of the far place.
const SIDE: u32 = 640;
/// Pictures of the game after which the next of the six is painted anew.
const PAUSE: u32 = 90;

enum State {
    Shut,
    Coming(Receiver<Box<Made>>),
    Open(Box<Made>),
}

pub struct Passage {
    state: State,
    /// Whether one has been out of the mouth since coming through.
    clear: bool,
    was: Option<DVec3>,
    seen: Option<Seen>,
}

impl Default for Passage {
    fn default() -> Self {
        Self {
            state: State::Shut,
            clear: true,
            was: None,
            seen: None,
        }
    }
}

/// The far place, painted from the middle of its mouth.
struct Seen {
    behind: Behind,
    scene: SceneTarget,
    /// What a picture is developed into. Only its light is wanted.
    spare: wgpu::TextureView,
    painted: u32,
    wait: u32,
    /// Whether what is painted is the planet, seen from a moon.
    planet: bool,
}

impl Seen {
    fn new(gpu: &Gpu, format: wgpu::TextureFormat, planet: bool) -> Self {
        let spare = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("beside the light behind the gate"),
            size: wgpu::Extent3d {
                width: SIDE,
                height: SIDE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        Self {
            behind: Behind::new(gpu, SIDE),
            scene: SceneTarget::new(gpu, format),
            spare: spare.create_view(&Default::default()),
            painted: 0,
            wait: 0,
            planet,
        }
    }

    /// Paints the next side, if it is time.
    fn paint(&mut self, gpu: &Gpu, encoder: &mut wgpu::CommandEncoder, there: &mut PlanetWorld) {
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        self.wait = if self.painted < 6 { 3 } else { PAUSE };
        let side = self.painted % 6;
        let (middle, _, own) = there.gate();
        let way = |v: glam::Vec3| {
            own[0] * f64::from(v.x) + own[1] * f64::from(v.y) + own[2] * f64::from(v.z)
        };
        let [forward, up] = Behind::WAYS[side as usize].map(way);
        let view = View {
            pos: WorldPos(middle),
            forward,
            up,
            fov_y: std::f32::consts::FRAC_PI_2,
        };
        // Drawn dot for dot, with all that grows there. How the light is
        // developed is left to the picture in which it is seen.
        let kept = (there.retro.take(), there.skip.plants);
        there.skip.plants = false;
        let (patches, conditions) = (there.draw_list(), there.conditions(view.pos));
        there.renderer.draw(
            gpu,
            &mut self.scene,
            encoder,
            &self.spare,
            (SIDE, SIDE),
            &view,
            there.planet.radius,
            &conditions,
            &patches,
        );
        there.renderer.keep_light(encoder, &self.behind, side);
        (there.retro, there.skip.plants) = kept;
        self.painted += 1;
    }
}

impl Passage {
    /// Whether the far side stands ready and is shown.
    pub fn is_open(&self) -> bool {
        self.painted() >= 6
    }

    /// Sides of it painted so far.
    pub fn painted(&self) -> u32 {
        self.seen.as_ref().map_or(0, |s| s.painted)
    }

    /// Lets go of what was made ready.
    pub fn shut(&mut self) {
        *self = Self::default();
    }

    /// Once a frame, before the world is brought up to date. Gives a note when
    /// one has gone through.
    #[allow(clippy::too_many_arguments)]
    pub fn tend(
        &mut self,
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        encoder: &mut wgpu::CommandEncoder,
        world: &mut PlanetWorld,
        away: &mut Option<Away>,
        camera: &mut Camera,
        terrain: &Terrain,
        now: f64,
    ) -> Option<&'static str> {
        if world.below {
            self.shut();
            return None;
        }
        let (middle, mouth, _) = world.gate();
        let from = camera.pos.0 - middle;
        let far_off = from.length();
        // Whoever is fast may be on one side in one frame and on the other in
        // the next: so the nearest point of his way counts.
        let last = self.was.replace(from).filter(|w| w.distance(from) < 60.0);
        let nearest = last.map_or(far_off, |last| {
            let way = from - last;
            let part = (-last.dot(way) / way.length_squared().max(1.0e-9)).clamp(0.0, 1.0);
            (last + way * part).length()
        });
        self.clear |= far_off > mouth * 1.06;
        let goes = self.clear && nearest < mouth;
        // From where one goes in: the last place outside.
        let enters = last.filter(|l| l.length() > mouth).unwrap_or(from);

        if world.moon.is_some() {
            let kept = away.as_mut()?;
            let near = far_off < FROM;
            // The planet's own gate is laid ready while one is near this one.
            kept.waits = near.then(|| WorldPos(kept.home.gate().0));
            if !near {
                world.renderer.set_behind(None);
                self.seen = None;
                return None;
            }
            if kept.home.is_ready() {
                self.look(gpu, format, encoder, world, &mut kept.home, true);
            }
            if !(goes && kept.home.is_ready()) {
                return None;
            }
            let arrive = world.beyond_gate(&kept.home, enters, camera);
            let (clock, exposure) = (world.clock(), world.exposure);
            let home = away.take()?.back(clock, exposure);
            *world = home;
            *camera = arrive;
            self.shut();
            self.clear = false;
            return Some("Back in the world, by its gate");
        }

        match &mut self.state {
            State::Shut => {
                if far_off < FROM {
                    let (tell, hear) = channel();
                    let (gpu, going) = (gpu.clone(), going(world, MOON, terrain));
                    std::thread::spawn(move || {
                        crate::platform::give_way();
                        // (Nobody may be waiting any more.)
                        let _ = tell.send(Box::new(Made::new(&gpu, format, going, MOON)));
                    });
                    self.state = State::Coming(hear);
                }
            }
            State::Coming(hear) => match hear.try_recv() {
                Ok(made) => self.state = State::Open(made),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.state = State::Shut,
            },
            State::Open(_) => {
                let State::Open(mut made) = std::mem::replace(&mut self.state, State::Shut) else {
                    unreachable!("it was just looked at");
                };
                if far_off > UNTIL {
                    world.renderer.set_behind(None);
                    self.shut();
                    return None;
                }
                let there = &mut made.there;
                there.set_clock(world.clock());
                (there.look, there.retro) = (world.look, world.retro);
                there.time = world.time;
                there.update(gpu, WorldPos(there.gate().0), now);
                let ready = there.is_ready();
                if ready {
                    self.look(gpu, format, encoder, world, &mut made.there, false);
                }
                if ready && goes {
                    *camera = world.beyond_gate(&made.there, enters, camera);
                    *away = Some(Away::to(gpu, format, world, *made));
                    self.shut();
                    self.clear = false;
                    return Some("Through the gate: this is the moon. The gate leads back");
                }
                self.state = State::Open(made);
            }
        }
        None
    }

    /// Paints a side of the far place, and shows it once there are all six.
    fn look(
        &mut self,
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        encoder: &mut wgpu::CommandEncoder,
        world: &mut PlanetWorld,
        there: &mut PlanetWorld,
        planet: bool,
    ) {
        if self.seen.as_ref().is_none_or(|s| s.planet != planet) {
            self.seen = Some(Seen::new(gpu, format, planet));
        }
        let Some(seen) = &mut self.seen else { return };
        seen.paint(gpu, encoder, there);
        if seen.painted == 6 {
            world.renderer.set_behind(Some(&seen.behind));
        }
    }
}
