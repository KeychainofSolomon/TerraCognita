//! The pieces of cliff with an inside (`tc_worldgen::walls`) around the
//! camera: made on a thread beside the one that draws, nearest first, and let
//! go when they are far behind.

use crate::planet::instance;
use glam::{DVec3, Vec3};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use tc_coords::WorldPos;
use tc_render::{Gpu, GroundPoint, PatchGround, PatchSlot, PatchVertex, PlanetRenderer, SmallLamp};
use tc_worldgen::caves::Cave;
use tc_worldgen::flora::{Stand, Storey};
use tc_worldgen::walls::Hewn;
use tc_worldgen::{PatchId, Planet};

/// Metres within which they are made, and beyond which they are let go.
const MADE_WITHIN: f64 = 2500.0;
const KEPT_WITHIN: f64 = 4000.0;

/// Metres up from which none are made: they would be specks.
const MADE_BELOW: f64 = 6000.0;

/// The same for the tiles of caves: nobody sees them from outside.
const TILES_WITHIN: f64 = 130.0;
const TILES_KEPT: f64 = 210.0;

/// In a cave with great halls one sees further.
const HALLS_WITHIN: f64 = 175.0;
const HALLS_KEPT: f64 = 250.0;
/// Tiles made at one go, nearest first.
const AT_ONCE: usize = 4;

fn seen_within(cave: &Cave) -> f64 {
    if cave.halls.is_empty() {
        TILES_WITHIN
    } else {
        HALLS_WITHIN
    }
}

#[derive(Default)]
pub struct Cliffs {
    standing: HashMap<PatchId, (PatchSlot, Arc<Hewn>)>,
    /// Ground that is to be left open where pieces stand: which patch, and
    /// which pieces it needs before it is.
    open: HashMap<PatchId, (PatchSlot, Vec<PatchId>)>,
    /// The look around that is under way.
    looking: Option<Receiver<Hewn>>,
    /// Whether that look has found anything yet.
    found: bool,
    /// The caves that are being asked for: a deep one takes a second or two.
    asking: Option<Receiver<Vec<Arc<Cave>>>>,
    /// Where the last look that found nothing more to make was, from the
    /// planet's centre.
    done_at: Option<DVec3>,
    /// The caves near by, and where they were asked for.
    caves: Vec<Arc<Cave>>,
    asked_at: Option<DVec3>,
    /// Things that glow in the tiles that stand.
    lamps: HashMap<PatchId, Vec<SmallLamp>>,
    /// Great fungi that one can touch.
    trunks: HashMap<PatchId, Vec<tc_worldgen::trunks::Standing>>,
    /// The water of a flood: how high it stands in its cave, and about what
    /// place it was laid.
    flood: Option<(PatchSlot, f64, DVec3)>,
}

/// The tiles of these caves within so many metres of a place.
fn tiles(caves: &[Arc<Cave>], pos: DVec3) -> Vec<(Arc<Cave>, usize)> {
    let mut all: Vec<(f64, Arc<Cave>, usize)> = caves
        .iter()
        .flat_map(|cave| {
            (0..cave.tiles.len()).map(move |k| (cave.off_tile(k, pos), cave.clone(), k))
        })
        .filter(|t| t.0 < seen_within(&t.1))
        .collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter().map(|(_, cave, k)| (cave, k)).collect()
}

/// Crystals that shine a little by themselves, the largest of a tile: the
/// eye needs something to go by.
fn glowing(made: &Hewn) -> Vec<SmallLamp> {
    let up = made.center.normalize();
    let mut all: Vec<SmallLamp> = made
        .things
        .iter()
        .filter_map(|thing| {
            let kind = thing.kind();
            if kind.on == Stand::Deep {
                return crate::planet::fungus_lamp(thing, made.center);
            }
            let color = match kind.on {
                Stand::Gypsum if kind.storey == Storey::Giant => [0.55, 0.75, 1.0],
                Stand::Quartz if thing.height > 1.5 => [0.75, 0.55, 1.0],
                Stand::Glass if thing.height > 0.8 => [1.0, 0.45, 0.20],
                Stand::Frost if thing.height > 1.0 => [0.45, 0.80, 1.0],
                _ => return None,
            };
            let high = f64::from(thing.height);
            Some(SmallLamp {
                at: WorldPos(made.center + Vec3::from(thing.offset).as_dvec3() + up * high * 0.5),
                reach: 7.0 + 1.5 * thing.height,
                color: Vec3::from(color) * (0.5 + 0.35 * thing.height),
            })
        })
        .collect();
    all.sort_by(|a, b| b.reach.total_cmp(&a.reach));
    all.truncate(5);
    all
}

/// Points of rock or water as the card takes them.
pub(crate) fn vertices(points: &[tc_worldgen::SurfacePoint]) -> Vec<PatchVertex> {
    points
        .iter()
        .map(|v| {
            PatchVertex::from(GroundPoint {
                offset: v.offset,
                normal: v.normal,
                height: v.height,
                parent_offset: v.parent_offset,
                parent_normal: v.parent_normal,
                parent_height: v.parent_height,
                climate: v.climate,
                river: v.river,
                mud: v.mud,
                blown: v.blown,
                burnt: v.burnt,
            })
        })
        .collect()
}

impl Cliffs {
    /// Forgets all, for another world. What was drawn is taken away.
    pub fn clear(&mut self, renderer: &mut PlanetRenderer) {
        for (_, (slot, _)) in self.standing.drain() {
            renderer.remove_patch(slot);
        }
        if let Some((slot, ..)) = self.flood.take() {
            renderer.remove_patch(slot);
        }
        *self = Self::default();
    }

    /// A patch of ground has come. `walls` stand on it.
    pub fn ground_came(&mut self, id: PatchId, slot: PatchSlot, walls: Option<&Vec<PatchId>>) {
        match walls {
            Some(walls) => self.open.insert(id, (slot, walls.clone())),
            None => self.open.remove(&id),
        };
    }

    pub fn ground_went(&mut self, id: PatchId) {
        self.open.remove(&id);
    }

    /// Takes what is finished, lets go what is far, and sets out to make the
    /// next. `wind` tells which wind blows most at a place.
    pub fn update(
        &mut self,
        gpu: &Gpu,
        renderer: &mut PlanetRenderer,
        planet: &Planet,
        wind: impl Fn(DVec3) -> DVec3,
        camera: DVec3,
    ) {
        while let Some(looking) = &self.looking {
            match looking.try_recv() {
                Ok(made) => {
                    self.found = true;
                    self.stand(gpu, renderer, made);
                }
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    // (Nothing came: all stands, or it failed at this one
                    // place. Not again and again.)
                    self.looking = None;
                    if !self.found {
                        self.done_at = Some(camera);
                    }
                }
            }
        }
        self.standing.retain(|_, (slot, made)| {
            let near = match &made.wall.cave {
                Some((cave, k)) if *k > 0 => {
                    let kept = if cave.halls.is_empty() {
                        TILES_KEPT
                    } else {
                        HALLS_KEPT
                    };
                    cave.off_tile(*k, camera) < kept
                }
                _ => made.center.distance(camera) < KEPT_WITHIN,
            };
            if !near {
                renderer.remove_patch(*slot);
            }
            near
        });
        let standing = &self.standing;
        self.lamps.retain(|id, _| standing.contains_key(id));
        self.trunks.retain(|id, _| standing.contains_key(id));
        for (slot, walls) in self.open.values() {
            let all = walls.iter().all(|w| self.standing.contains_key(w));
            renderer.set_open(*slot, all);
        }
        let high = camera.length() - planet.radius;
        // (Under the ground one looks again sooner: tiles are small.)
        let far = if self.caves.is_empty() { 150.0 } else { 20.0 };
        let moved = self.done_at.is_none_or(|at| at.distance(camera) > far);
        if high < MADE_BELOW && self.asked_at.is_none_or(|at| at.distance(camera) > 200.0) {
            self.asked_at = Some(camera);
            let (planet, at) = (planet.clone(), camera.normalize());
            let (tell, hear) = channel();
            self.asking = Some(hear);
            std::thread::spawn(move || {
                let _ = tell.send(planet.caves_and_ways(at, 1500.0));
            });
        }
        if let Some(asking) = &self.asking {
            match asking.try_recv() {
                Ok(caves) => {
                    self.caves = caves;
                    self.asking = None;
                    // (There may be more to make now.)
                    self.done_at = None;
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => self.asking = None,
            }
        }
        if self.looking.is_none() && moved && high < MADE_BELOW {
            let known: Vec<PatchId> = self.standing.keys().copied().collect();
            let (planet, blows) = (planet.clone(), wind(camera.normalize()));
            let caves = self.caves.clone();
            let (tell, hear) = channel();
            self.looking = Some(hear);
            self.found = false;
            std::thread::spawn(move || {
                // First what one may be about to walk into.
                let some: Vec<_> = tiles(&caves, camera)
                    .into_iter()
                    .map(|(cave, k)| Arc::new(cave.tile(k)))
                    .filter(|w| !known.contains(&w.id))
                    .take(AT_ONCE)
                    .collect();
                if !some.is_empty() {
                    std::thread::scope(|scope| {
                        for part in some.chunks(AT_ONCE.div_ceil(2)) {
                            let (tell, planet) = (tell.clone(), &planet);
                            scope.spawn(move || {
                                for tile in part {
                                    // (Whoever asked may be gone.)
                                    if tell.send(planet.hew(tile, blows)).is_err() {
                                        return;
                                    }
                                }
                            });
                        }
                    });
                    return;
                }
                let missing = planet
                    .walls_near(camera.normalize(), MADE_WITHIN)
                    .into_iter()
                    .filter(|w| !known.contains(&w.id))
                    .min_by(|a, b| {
                        let far = |w: &tc_worldgen::walls::Wall| w.middle().distance(camera);
                        far(a).total_cmp(&far(b))
                    });
                if let Some(w) = missing {
                    let _ = tell.send(planet.hew(&w, blows));
                }
            });
        }
    }

    /// Whether every piece within so many metres stands.
    pub fn settled(&self, planet: &Planet, camera: DVec3, within: f64) -> bool {
        if camera.length() - planet.radius >= MADE_BELOW {
            return true;
        }
        planet
            .walls_near(camera.normalize(), within)
            .iter()
            .all(|w| self.standing.contains_key(&w.id))
            && self.asked_at.is_some()
            && self.asking.is_none()
            && tiles(&self.caves, camera)
                .iter()
                .all(|(cave, k)| self.standing.contains_key(&cave.tile(*k).id))
            || self.looking.is_none()
                && self.asking.is_none()
                && self.done_at.is_some_and(|at| at.distance(camera) < 150.0)
    }

    fn stand(&mut self, gpu: &Gpu, renderer: &mut PlanetRenderer, made: Hewn) {
        let vertices = vertices(&made.points);
        let slot = renderer.add_patch(
            gpu,
            PatchGround {
                center: WorldPos(made.center),
                vertices: &vertices,
                triangles: Some(&made.triangles),
                open: None,
            },
            &made.things.iter().map(instance).collect::<Vec<_>>(),
            &[],
            // (Nothing here is seen from afar.)
            true,
        );
        let trunks = made.things.iter();
        let trunks = trunks.filter_map(|t| tc_worldgen::trunks::Standing::of(t, made.center));
        self.trunks.insert(made.wall.id, trunks.collect());
        let glows = glowing(&made);
        if !glows.is_empty() {
            self.lamps.insert(made.wall.id, glows);
        }
        if let Some((old, _)) = self.standing.insert(made.wall.id, (slot, Arc::new(made))) {
            renderer.remove_patch(old);
        }
    }

    pub(crate) fn trunks(&self) -> impl Iterator<Item = &tc_worldgen::trunks::Standing> {
        self.trunks.values().flatten()
    }

    /// What is to be drawn.
    pub fn slots(&self) -> impl Iterator<Item = PatchSlot> + '_ {
        let flood = self.flood.iter().map(|f| f.0);
        self.standing.values().map(|(slot, _)| *slot).chain(flood)
    }

    /// Lays the water of a flood in the cave that one is in, so high; or
    /// takes it away.
    pub fn floods(
        &mut self,
        gpu: &Gpu,
        renderer: &mut PlanetRenderer,
        to: Option<(Arc<Cave>, f64)>,
        camera: DVec3,
    ) {
        let near = |a: DVec3| a.distance(camera) < 21.0;
        if let (Some((_, z, at)), Some((_, to))) = (&self.flood, &to)
            && (z - to).abs() < 0.04
            && near(*at)
        {
            return;
        }
        if let Some((slot, ..)) = self.flood.take() {
            renderer.remove_patch(slot);
        }
        let Some((cave, z)) = to else { return };
        // (Its rock and its climate, for the drawing.)
        let Some(like) = self
            .standing
            .values()
            .find(|(_, made)| made.wall.cave.is_some() && made.points.len() > 1)
            .map(|(_, made)| made.points[0])
        else {
            return;
        };
        let (center, points, triangles) =
            tc_worldgen::cavewater::flood(&cave, z, cave.local(camera), like);
        let slot = renderer.add_patch(
            gpu,
            PatchGround {
                center: WorldPos(center),
                vertices: &vertices(&points),
                triangles: Some(&triangles),
                open: None,
            },
            &[],
            &[],
            true,
        );
        self.flood = Some((slot, z, camera));
    }

    pub fn count(&self) -> usize {
        self.standing.len()
    }

    /// The piece that takes the ground's place at a position.
    pub fn at(&self, pos: DVec3) -> Option<&Hewn> {
        self.standing
            .values()
            .map(|(_, made)| &**made)
            .find(|made| made.wall.cave.is_none() && made.wall.holds(pos))
    }

    /// The cave that a position lies in or over, if there is one.
    pub fn cave(&self, pos: DVec3) -> Option<&Arc<Cave>> {
        // (Deep ones reach far, and may lie beside or over each other.)
        let mut near = self.caves.iter().filter(|cave| cave.near(pos));
        let first = near.next()?;
        let free = |cave: &Arc<Cave>| cave.air(cave.local(pos)).free;
        match near.next() {
            None => Some(first),
            Some(second) => std::iter::once(first)
                .chain(std::iter::once(second))
                .chain(near)
                .max_by(|a, b| free(a).total_cmp(&free(b))),
        }
    }

    /// Every piece that stands, and every cave near by.
    pub fn pieces(&self) -> impl Iterator<Item = Arc<Hewn>> + '_ {
        self.standing.values().map(|(_, made)| made.clone())
    }

    pub fn caves(&self) -> &[Arc<Cave>] {
        &self.caves
    }

    pub fn lamps(&self) -> impl Iterator<Item = &SmallLamp> {
        self.lamps.values().flatten()
    }
}
