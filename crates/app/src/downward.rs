//! The way into the world beneath, and back.
//!
//! The owner: the caves "start to act as a loading screen for that world,
//! while loading out the world above". So: whoever is far enough down a deep
//! cave has the world beneath made behind his back, on a thread, and its
//! first shore laid ready; the ground above has been let go by then
//! (`PlanetWorld::over_the_floor`). The lakes at the foot of a deep cave are
//! the door: who dives in one comes up below, and the other way round. Who
//! turns back before that lets it go again.

use crate::camera::Camera;
use crate::config::Terrain;
use crate::planet::PlanetWorld;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_render::{Gpu, wgpu};

/// Metres of rock over one from which on the world beneath is made ready.
const FROM: f64 = 260.0;
/// And over which, going up, it is let go.
const UNTIL: f64 = 120.0;
/// Metres round where one came up within which the water leads back.
const DOOR: f64 = 90.0;

struct Ready {
    there: Box<PlanetWorld>,
    /// Where one comes up.
    arrive: Camera,
}

enum State {
    Above,
    Coming(Receiver<Ready>),
    Waits(Ready),
    /// Below: the world above, and where to come back to it.
    Below {
        home: Box<PlanetWorld>,
        back: Camera,
        arrive: Camera,
        /// Whether one has been out of the water since.
        dry: bool,
    },
}

pub struct Downward {
    state: State,
    /// The last place above where one stood dry.
    dry: Option<Camera>,
    /// Asked for by hand: down, or up.
    asked: Option<bool>,
}

impl Default for Downward {
    fn default() -> Self {
        Self {
            state: State::Above,
            dry: None,
            asked: None,
        }
    }
}

impl Downward {
    pub fn is_below(&self) -> bool {
        matches!(self.state, State::Below { .. })
    }

    /// Whether the world beneath is being made or waits.
    pub fn note(&self) -> Option<&'static str> {
        match &self.state {
            State::Coming(_) => Some("The world beneath is being made ready"),
            State::Waits(_) => Some("The world beneath waits at the foot of this cave"),
            _ => None,
        }
    }

    /// Down by hand, or up.
    pub fn ask(&mut self, down: bool) {
        self.asked = (down != self.is_below()).then_some(down);
    }

    /// Lets go of everything, and gives back the world above if one is below.
    pub fn leave(&mut self, world: &mut PlanetWorld, camera: &mut Camera) {
        if let State::Below { home, back, .. } = std::mem::replace(&mut self.state, State::Above) {
            let clock = world.clock();
            *world = *home;
            world.set_clock(clock);
            *camera = back;
        }
        self.asked = None;
    }

    /// Once a frame. Gives a note when one has gone from world to world.
    pub fn tend(
        &mut self,
        gpu: &Gpu,
        format: wgpu::TextureFormat,
        world: &mut PlanetWorld,
        camera: &mut Camera,
        terrain: &Terrain,
        now: f64,
    ) -> Option<&'static str> {
        let down = self.asked == Some(true);
        let under = if self.is_below() {
            0.0
        } else {
            world.under_the_ground(camera.pos)
        };
        let wet = under > FROM && world.in_a_sump(camera.pos);
        if under > FROM && !wet {
            self.dry = Some(camera.clone());
        }
        match &mut self.state {
            State::Above => {
                if world.moon.is_some() || !(down || under > FROM) {
                    return None;
                }
                let (tell, hear) = channel();
                let (gpu, bundle) = (gpu.clone(), world.going(terrain));
                let towards = camera.pos.0.normalize();
                std::thread::spawn(move || {
                    crate::platform::give_way();
                    let there = PlanetWorld::beneath(&gpu, format, bundle);
                    let arrive = there.shore_below(towards);
                    // (Nobody may be waiting any more.)
                    let _ = tell.send(Ready {
                        there: Box::new(there),
                        arrive,
                    });
                });
                self.state = State::Coming(hear);
            }
            State::Coming(hear) => match hear.try_recv() {
                Ok(ready) => self.state = State::Waits(ready),
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.state = State::Above,
            },
            State::Waits(ready) => {
                // Its first ground is laid while one is still on the way.
                ready.there.update(gpu, ready.arrive.pos, now);
                if !down && under < UNTIL {
                    self.state = State::Above;
                    return None;
                }
                if !(wet || down) || !ready.there.is_ready() {
                    return None;
                }
                let State::Waits(ready) = std::mem::replace(&mut self.state, State::Above) else {
                    unreachable!("it was just looked at");
                };
                self.asked = None;
                let mut there = ready.there;
                there.set_clock(world.clock());
                let home = std::mem::replace(world, *there);
                let back = match (down, self.dry.take()) {
                    (false, Some(dry)) => dry,
                    _ => camera.clone(),
                };
                *camera = ready.arrive.clone();
                self.state = State::Below {
                    home: Box::new(home),
                    back,
                    arrive: ready.arrive,
                    dry: true,
                };
                return Some("The world beneath. The water you came by leads back up");
            }
            State::Below { arrive, dry, .. } => {
                let place = world.place(camera.pos);
                let near = camera.pos.0.distance(arrive.pos.0) < DOOR;
                let dives = place.height < -0.3 && place.depth > 1.5;
                *dry |= !dives;
                if self.asked == Some(false) || (near && dives && *dry) {
                    self.leave(world, camera);
                    return Some("Back up in the caves");
                }
            }
        }
        None
    }
}
