//! The air round the camera (`tc_worldgen::airs`), worked out anew on a
//! thread of its own as one moves on, as the wind turns, or as something
//! solid comes or goes.

use glam::DVec3;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_render::{AirsData, Gpu, PlanetRenderer};
use tc_worldgen::airs::{Airs, CELL, SIZE};
use tc_worldgen::solid::Solid;

/// Metres over the ground above which nothing stands in the wind.
const LOW: f64 = 70.0;
/// Metres that one may go before it is worked out anew.
const MOVES: f64 = 9.0;

#[derive(Default)]
pub struct AirAround {
    now: Option<(Airs, DVec3, usize)>,
    making: Option<Receiver<(Airs, DVec3, usize)>>,
}

impl AirAround {
    /// `blows`: the weather's wind here. `solid` gives what stands about;
    /// `things`: how many that are, to tell when one has come or gone.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        gpu: &Gpu,
        renderer: &mut PlanetRenderer,
        camera: DVec3,
        high: f64,
        blows: DVec3,
        things: usize,
        solid: impl FnOnce() -> Solid,
    ) {
        if let Some(making) = &self.making {
            match making.try_recv() {
                Ok(made) => {
                    self.making = None;
                    renderer.set_airs(
                        gpu,
                        Some(&AirsData {
                            corner: made.0.corner,
                            ways: made.0.ways,
                            size: SIZE,
                            cell: CELL,
                            flow: &made.0.flow,
                        }),
                    );
                    self.now = Some(made);
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.making = None,
            }
        }
        if high > LOW {
            if self.now.take().is_some() {
                renderer.set_airs(gpu, None);
            }
            return;
        }
        let way = blows.normalize_or_zero();
        let still_good = self.now.as_ref().is_some_and(|(airs, at, had)| {
            at.distance(camera) < MOVES && airs.blows.dot(way) > 0.97 && *had == things
        });
        if still_good || way == DVec3::ZERO {
            return;
        }
        let solid = solid();
        let (tell, hear) = channel();
        self.making = Some(hear);
        std::thread::spawn(move || {
            let airs = Airs::around(
                camera,
                way,
                |pos| solid.over(pos),
                |pos, over| solid.free(pos, over),
            );
            let _ = tell.send((airs, camera, things));
        });
    }

    /// Whether what there is belongs to a place, or none is needed there.
    pub fn settled(&self, camera: DVec3, high: f64) -> bool {
        high > LOW
            || self.making.is_none()
                && self
                    .now
                    .as_ref()
                    .is_some_and(|(_, at, _)| at.distance(camera) < MOVES)
    }

    /// The wind at a place against the weather's as one.
    pub fn at(&self, pos: DVec3) -> Option<DVec3> {
        self.now.as_ref()?.0.at(pos)
    }
}
