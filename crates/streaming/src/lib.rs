//! Decides which ground should exist right now, and gets it made.
//!
//! Every patch can be replaced by its four children. Close to the camera that
//! happens again and again; far away it does not. This module keeps the tree of
//! patches up to date, asks background workers for what is missing, and names
//! what may be forgotten. It knows nothing about graphics cards.

mod workers;

use glam::DVec3;
use std::collections::{HashMap, HashSet};
use tc_coords::WorldPos;
use tc_worldgen::{Face, PatchData, PatchId, Planet};
use workers::{Request, Workers};

/// Detail starts to appear below this share of the split distance.
pub const MORPH_END: f64 = 0.95;
/// Detail is complete below this share of the split distance.
pub const MORPH_START: f64 = 0.75;
/// Work starts this much before a patch could be shown.
const HEAD_START: f64 = 1.15;
/// Seconds ahead of whoever moves that ground is asked for.
const AHEAD: f64 = 0.9;
/// Ground that is crossed in less time than this, in seconds, is not made
/// finer: nobody could look at it, and coarser ground further on is wanted.
const GLANCE: f64 = 0.7;
/// Seconds in which late detail grows into place instead of popping up.
const FADE_SECONDS: f64 = 0.4;

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Finest level that will be made.
    pub max_level: u8,
    /// A patch splits when it is closer than this many times its own width.
    pub quality: f64,
    /// Patches to keep before the oldest unused ones are forgotten.
    pub max_patches: usize,
    pub workers: usize,
    /// What each worker does first: it may tell the system that it is less
    /// urgent than the drawing.
    pub settle_in: fn(),
}

/// A patch to draw this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub id: PatchId,
    /// Distances between which this patch blends into its parent's shape.
    pub morph: [f64; 2],
    /// 1: looks like its parent. 0: shows its own detail, as far as `morph` allows.
    pub fade: f64,
}

/// What to do this frame.
#[derive(Default)]
pub struct Plan {
    pub draw: Vec<Shown>,
    pub forget: Vec<PatchId>,
    /// Patches still being made or waiting.
    pub missing: usize,
    /// Places where detail should already be visible but is not ready.
    pub late: usize,
}

#[derive(Clone, Copy)]
struct Known {
    center: DVec3,
    /// Metres from the centre to the farthest point.
    reach: f64,
    last_used: u64,
    last_drawn: u64,
    appeared: f64,
}

pub struct Streamer {
    planet: Planet,
    settings: Settings,
    /// `settings.quality`, lowered while memory is short.
    quality: f64,
    known: HashMap<PatchId, Known>,
    /// Known ground that is to be made anew because the world under it
    /// has changed. It is drawn as it is until the new has come.
    stale: HashSet<PatchId>,
    workers: Workers,
    frame: u64,
    /// Where the camera was and when, and how it moves, in metres a second.
    was: Option<(DVec3, f64)>,
    moves: DVec3,
}

impl Streamer {
    pub fn new(planet: Planet, settings: Settings) -> Self {
        Self {
            workers: Workers::start(planet.clone(), settings.workers, settings.settle_in),
            planet,
            settings,
            quality: settings.quality,
            known: HashMap::new(),
            stale: HashSet::new(),
            frame: 1,
            was: None,
            moves: DVec3::ZERO,
        }
    }

    /// Asks for all known ground within an angle of a direction to be made
    /// anew, because the world there has changed (lava has run, say). What
    /// is drawn stays until its new form has come; ground that is not in
    /// use is made anew when it is next used.
    pub fn refresh(&mut self, middle: DVec3, reach: f64) {
        let radius = self.planet.radius;
        for (id, k) in &self.known {
            if k.center.angle_between(middle) < reach + k.reach / radius {
                self.stale.insert(*id);
            }
        }
    }

    /// Typical width of a patch, in metres.
    pub fn width(&self, level: u8) -> f64 {
        PatchId::spacing(level, 1) * self.planet.radius
    }

    /// Finished patches, at most `limit`. Each counts as available from now on.
    pub fn take_finished(&mut self, limit: usize) -> Vec<PatchData> {
        let done = self.workers.finished(limit);
        for p in &done {
            self.stale.remove(&p.id);
            let far = |q: &[f32; 3]| glam::Vec3::from(*q).length();
            let reach = p.points.iter().map(|v| far(&v.offset)).fold(0.0, f32::max);
            self.known.insert(
                p.id,
                Known {
                    center: p.center,
                    reach: f64::from(reach),
                    last_used: self.frame,
                    last_drawn: 0,
                    appeared: 0.0,
                },
            );
        }
        done
    }

    /// Works out what to draw, make and forget for a camera position.
    /// `now` is any clock in seconds that only moves forward.
    pub fn plan(&mut self, camera: WorldPos, now: f64) -> Plan {
        self.frame += 1;
        self.follow(camera.0, now);
        let mut walk = Walk {
            camera: camera.0,
            ahead: camera.0 + self.moves * AHEAD,
            speed: self.moves.length(),
            radius: self.planet.radius,
            highest: self.planet.highest_ground(),
            quality: self.quality,
            max_level: self.settings.max_level,
            frame: self.frame,
            now,
            known: &mut self.known,
            requests: Vec::new(),
            plan: Plan::default(),
        };
        for face in Face::ALL {
            let root = PatchId::root(face);
            if walk.known.contains_key(&root) {
                walk.visit(root);
            } else {
                walk.requests.push(Request {
                    urgency: 0.0,
                    id: root,
                });
                walk.plan.late += 1;
            }
        }
        let Walk {
            mut requests,
            mut plan,
            ..
        } = walk;
        // Ground that has changed and is in use is asked for again, after
        // what is missing altogether.
        for id in &self.stale {
            if self
                .known
                .get(id)
                .is_some_and(|k| k.last_used == self.frame)
            {
                requests.push(Request {
                    urgency: 1.0,
                    id: *id,
                });
            }
        }
        plan.missing = self.workers.replace_requests(requests);
        self.forget_old(&mut plan);
        self.stale.retain(|id| self.known.contains_key(id));
        plan
    }

    /// How the camera moves, over the last few frames. A leap is no movement.
    fn follow(&mut self, camera: DVec3, now: f64) {
        if let Some((was, then)) = self.was {
            let past = now - then;
            if past <= 1.0e-4 {
                return;
            }
            let moves = (camera - was) / past;
            let height = (camera.length() - self.planet.radius).abs().max(50.0);
            // (Nobody flies on past their own height ten times in a second.)
            self.moves = if past > 0.5 || moves.length() > 10.0 * height {
                DVec3::ZERO
            } else {
                self.moves.lerp(moves, (past / 0.15).min(1.0))
            };
        }
        self.was = Some((camera, now));
    }

    /// Drops the longest unused patches once there are too many.
    fn forget_old(&mut self, plan: &mut Plan) {
        let limit = self.settings.max_patches;
        let excess = self.known.len().saturating_sub(limit);
        if excess > 0 {
            let mut old: Vec<(u64, PatchId)> = self
                .known
                .iter()
                .filter(|(_, k)| k.last_used < self.frame)
                .map(|(id, k)| (k.last_used, *id))
                .collect();
            old.sort_unstable();
            plan.forget
                .extend(old.into_iter().take(excess).map(|(_, id)| id));
            for id in &plan.forget {
                self.known.remove(id);
            }
        }
        // Everything left is in use: settle for less detail rather than more memory.
        if self.known.len() > limit {
            self.quality *= 0.98;
        } else if self.known.len() < limit * 8 / 10 && self.quality < self.settings.quality {
            self.quality = (self.quality * 1.005).min(self.settings.quality);
        }
    }

    pub fn patch_count(&self) -> usize {
        self.known.len()
    }

    /// Finest level available below a direction from the planet's centre.
    pub fn level_at(&self, direction: DVec3) -> Option<u8> {
        let mut id = PatchId::containing(direction, 0);
        self.known.get(&id)?;
        while id.level < self.settings.max_level {
            let next = PatchId::containing(direction, id.level + 1);
            if !self.known.contains_key(&next) {
                break;
            }
            id = next;
        }
        Some(id.level)
    }
}

struct Walk<'a> {
    camera: DVec3,
    /// Where it will be in a moment, and how fast it goes.
    ahead: DVec3,
    speed: f64,
    radius: f64,
    /// Highest mountains to allow for when deciding what is behind the horizon.
    highest: f64,
    quality: f64,
    max_level: u8,
    frame: u64,
    now: f64,
    known: &'a mut HashMap<PatchId, Known>,
    requests: Vec<Request>,
    plan: Plan,
}

impl Walk<'_> {
    fn split_distance(&self, level: u8) -> f64 {
        self.quality * PatchId::spacing(level, 1) * self.radius
    }

    /// `id` is known. Draws it, or its children where they are needed and ready.
    fn visit(&mut self, id: PatchId) {
        let frame = self.frame;
        let k = self
            .known
            .get_mut(&id)
            .expect("only known patches are visited");
        k.last_used = frame;
        let k = *k;
        if self.behind_horizon(&k) {
            return;
        }
        let distance = (k.center - self.camera).length() - k.reach;
        let soon = distance.min((k.center - self.ahead).length() - k.reach);
        let split = self.split_distance(id.level);
        let glimpsed = split < self.speed * GLANCE;
        if id.level < self.max_level && !glimpsed && soon < split * HEAD_START {
            let children = id.children();
            let mut ready = true;
            for c in children {
                match self.known.get_mut(&c) {
                    Some(c) => c.last_used = frame,
                    None => {
                        ready = false;
                        self.requests.push(Request {
                            // What is needed now comes before what will be.
                            urgency: distance.min(soon + 0.25 * split) / split,
                            id: c,
                        });
                    }
                }
            }
            if distance < split {
                if ready {
                    children.into_iter().for_each(|c| self.visit(c));
                    return;
                }
                if distance < split * MORPH_END {
                    self.plan.late += 1;
                }
            }
        }
        self.show(id);
    }

    fn show(&mut self, id: PatchId) {
        let (frame, now) = (self.frame, self.now);
        let parent_drawn = id
            .parent()
            .and_then(|p| self.known.get(&p))
            .is_some_and(|p| p.last_drawn + 1 == frame);
        let k = self
            .known
            .get_mut(&id)
            .expect("only known patches are shown");
        if k.last_drawn + 1 != frame {
            // Grow out of the parent if that is what was on screen until now.
            k.appeared = if parent_drawn { now } else { f64::NEG_INFINITY };
        }
        k.last_drawn = frame;
        let fade = (1.0 - (now - k.appeared) / FADE_SECONDS).clamp(0.0, 1.0);
        let morph = match id.level {
            0 => [f64::MAX, f64::MAX],
            l => [MORPH_START, MORPH_END].map(|m| m * self.split_distance(l - 1)),
        };
        self.plan.draw.push(Shown { id, morph, fade });
    }

    fn behind_horizon(&self, k: &Known) -> bool {
        let dip = |height: f64| (self.radius / (self.radius + height.max(0.0))).acos();
        let height = self.camera.length() - self.radius;
        let own = 2.0 * (k.reach / (2.0 * self.radius)).min(1.0).asin();
        k.center.angle_between(self.camera) > dip(height) + dip(self.highest) + own
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// One world for all tests: making one takes seconds.
    static PLANET: std::sync::LazyLock<Planet> =
        std::sync::LazyLock::new(|| Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH));

    fn settings() -> Settings {
        Settings {
            max_level: 12,
            quality: 3.5,
            max_patches: 4000,
            workers: 2,
            settle_in: || {},
        }
    }

    fn settle(s: &mut Streamer, camera: WorldPos) -> Plan {
        for i in 0..600_000 {
            s.take_finished(usize::MAX);
            let plan = s.plan(camera, f64::from(i));
            if plan.missing == 0 {
                s.take_finished(usize::MAX);
                return s.plan(camera, 1e9);
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        panic!("never finished");
    }

    fn above(height: f64) -> WorldPos {
        WorldPos(DVec3::new(0.3, 0.5, 0.8).normalize() * (PLANET.radius + height))
    }

    /// What is drawn must cover the ground exactly once: no gaps, no overlaps.
    #[test]
    fn drawn_patches_cover_the_ground_once() {
        let mut s = Streamer::new(PLANET.clone(), settings());
        for height in [9.0e6, 2.0e5, 5.0e3] {
            let camera = above(height);
            let plan = settle(&mut s, camera);
            assert_eq!(plan.late, 0);
            let drawn: HashSet<PatchId> = plan.draw.iter().map(|d| d.id).collect();
            assert_eq!(drawn.len(), plan.draw.len());
            let down = camera.0.normalize();
            let side = down.any_orthonormal_vector();
            for i in 0..400 {
                let angle =
                    f64::from(i) / 400.0 * (PLANET.radius / (PLANET.radius + height)).acos();
                let d = (down * angle.cos() + side * angle.sin()).normalize();
                let cover = (0..=12)
                    .filter(|l| drawn.contains(&PatchId::containing(d, *l)))
                    .count();
                assert_eq!(cover, 1, "height {height}, angle {angle}");
            }
        }
    }

    #[test]
    fn detail_is_finest_below_the_camera_and_old_ground_is_forgotten() {
        let mut s = Streamer::new(
            PLANET.clone(),
            Settings {
                max_patches: 900,
                ..settings()
            },
        );
        settle(&mut s, above(100.0));
        assert_eq!(s.level_at(above(0.0).0.normalize()), Some(12));
        for i in 0..6 {
            let a = f64::from(i) * 0.3;
            settle(
                &mut s,
                WorldPos(DVec3::new(a.sin(), 0.1, a.cos()).normalize() * (PLANET.radius + 100.0)),
            );
            assert!(
                s.patch_count() <= 900 + 300,
                "{} patches kept",
                s.patch_count()
            );
        }
        assert!(
            s.level_at(above(0.0).0.normalize()).unwrap() < 12,
            "the first place was let go"
        );
    }

    /// Patches meeting at an edge differ by one level at most, far enough away
    /// for the finer one to have taken the coarser one's shape there.
    #[test]
    fn finer_patches_match_coarser_neighbours() {
        let mut s = Streamer::new(PLANET.clone(), settings());
        let camera = above(300.0);
        let plan = settle(&mut s, camera);
        let drawn: HashMap<PatchId, Shown> = plan.draw.iter().map(|d| (d.id, *d)).collect();
        let mut checked = 0;
        for d in plan.draw.iter().filter(|d| d.id.level > 0) {
            for edge in tc_worldgen::Edge::ALL {
                let n = d.id.neighbour(edge);
                let Some(coarse) = n.parent().and_then(|p| drawn.get(&p)) else {
                    continue;
                };
                let k = s.known[&coarse.id];
                assert!(
                    (k.center - camera.0).length() - k.reach >= d.morph[1],
                    "{d:?} beside {coarse:?}"
                );
                checked += 1;
            }
        }
        assert!(checked > 50, "only {checked} edges compared");
    }
}
