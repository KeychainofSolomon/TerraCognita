//! What stands round the watcher as warmth meets it: from where the sun and
//! the sky can be seen, and how much heat comes over from lava. Looked at
//! anew, on a thread of its own, as one moves on. What is made of it is
//! `tc_worldgen::warmth`'s business.

use glam::DVec3;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};
use tc_worldgen::solid::Solid;
use tc_worldgen::warmth::{Open, glow_of};

/// Metres that one may go before it is looked at anew.
const MOVES: f64 = 2.5;
/// And how often in any case: lava runs on.
const EVERY: Duration = Duration::from_secs(8);
/// Metres to which rock and walls are felt for step by step; past them only
/// the land's own height counts.
const CLOSE: f64 = 60.0;

struct Seen {
    at: DVec3,
    open: Open,
    glow: f64,
}

#[derive(Default)]
pub struct Surroundings {
    now: Option<Seen>,
    making: Option<(Receiver<Seen>, Instant)>,
    last: Option<Instant>,
}

impl Surroundings {
    pub fn update(&mut self, at: DVec3, solid: impl FnOnce() -> Solid) {
        if let Some((making, _)) = &self.making {
            match making.try_recv() {
                Ok(made) => {
                    self.now = Some(made);
                    self.making = None;
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.making = None,
            }
        }
        let good = self.now.as_ref().is_some_and(|n| n.at.distance(at) < MOVES)
            && self.last.is_some_and(|l| l.elapsed() < EVERY);
        if good {
            return;
        }
        self.last = Some(Instant::now());
        let solid = solid();
        let (tell, hear) = channel();
        self.making = Some((hear, Instant::now()));
        std::thread::spawn(move || {
            let _ = tell.send(look(at, &solid));
        });
    }

    /// From where the sky is seen at a place, and the watts on a square
    /// metre that lava sends there. Open country until it has been looked at.
    pub fn at(&self, pos: DVec3) -> (Open, f64) {
        self.now
            .as_ref()
            .filter(|n| n.at.distance(pos) < 40.0)
            .map_or_else(
                || (Open::all(pos.normalize()), 0.0),
                |n| (n.open.clone(), n.glow),
            )
    }
}

fn look(at: DVec3, solid: &Solid) -> Seen {
    let up = at.normalize();
    let planet = &solid.planet;
    let open = Open::seen(up, |way| {
        // First through whatever is solid close by, then over the land.
        let mut far = 0.6;
        while far < 12_000.0 {
            let pos = at + way * far;
            if far < CLOSE {
                let free = solid.free(pos, solid.over(pos));
                if free < 0.0 {
                    return false;
                }
                far += free.clamp(0.7, 6.0);
            } else {
                let high = pos.length() - planet.radius;
                if high > 9000.0 {
                    break;
                }
                let step = 0.09 * far;
                if planet.height(pos.normalize(), step).value > high {
                    return false;
                }
                far *= 1.16;
            }
        }
        true
    });
    Seen {
        glow: glow_of(planet, at),
        at,
        open,
    }
}
