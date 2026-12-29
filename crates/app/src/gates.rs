//! The gate of a world or a moon, handed to the renderer: its Builders' arch
//! and the mouth within it.
//!
//! What a gate is, how light bends in it and what its arch looks like is
//! said in `tc_worldgen::gate`. Here it is only put where it stands.

use glam::{DMat3, DQuat, DVec3, Vec3, Vec4};
use std::sync::{Arc, Mutex, OnceLock};
use tc_render::{Kind, MouthView, Placed};
use tc_worldgen::gate::built::{Built, SIDE, skin};
use tc_worldgen::gate::stand::{On, Site};
use tc_worldgen::gate::{Join, Shelf, Table};
use tc_worldgen::heavens::Heavens;
use tc_worldgen::moonland::MoonLand;
use tc_worldgen::{Planet, biome};

/// The arch's place among all that is drawn as beasts are: the first.
pub const ARCH: usize = 0;
/// Metres from the mouth's middle out to which light is bent: up to the arch.
const REACH: f64 = 2.5;
/// Metres from which on nothing of it is drawn.
const SHOWN: f64 = 2500.0;
/// The moon whose gate the world's leads to, and that can be stood on.
pub const MOON: usize = 2;

/// Where a body's gate stands and where the one it leads to does.
pub struct Doorway {
    site: Site,
    /// Whose gate this one leads to.
    leads_to: On,
    /// The far one's place and the colour of the ground there, once it is
    /// known: to look for it takes a moment and is done beside the drawing.
    far: Arc<OnceLock<(Site, Vec3)>>,
    asked: bool,
    filling: bool,
    /// How the lines of sight bend, for every distance.
    shelf: Arc<Shelf>,
}

/// One shelf for all gates of a shape.
fn shelf(gate: tc_worldgen::gate::Gate) -> Arc<Shelf> {
    static KNOWN: Mutex<Vec<Arc<Shelf>>> = Mutex::new(Vec::new());
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(s) = known.iter().find(|s| s.gate() == gate) {
        return s.clone();
    }
    let new = Arc::new(Shelf::new(gate));
    known.push(new.clone());
    new
}

/// The moon as a world of its own, for as much as its ground goes.
fn moon_of(planet: &Planet, heavens: &Heavens) -> Planet {
    let land = MoonLand {
        salt: (planet.seed % 97) as u32 * 17 + MOON as u32 * 130,
        radius: heavens.moons[MOON].radius,
    };
    Planet::moon(planet.seed, land, heavens.moon_gravity(MOON))
}

/// The colour of the ground round a gate on the world, near enough for what
/// is seen of it from another: bare where it is dry, white where it freezes.
fn ground_at(planet: &Planet, site: &Site) -> Vec3 {
    let c = biome::climate(site.up.as_vec3(), site.floor as f32, planet.pull());
    let green = ((c.rain - 0.15) / 0.35).clamp(0.0, 1.0);
    let bare = Vec3::new(0.22, 0.16, 0.095).lerp(Vec3::new(0.055, 0.085, 0.030), green);
    bare.lerp(Vec3::splat(0.62), ((-c.warmth - 2.0) / 6.0).clamp(0.0, 1.0))
}

const DUST: Vec3 = Vec3::new(0.115, 0.112, 0.108);

impl Doorway {
    pub fn on_world(planet: &Planet) -> Self {
        Self::new(*planet.gate(), On::Moon(MOON))
    }

    /// The moon's, which leads to the world's.
    pub fn on_moon(moon: &Planet, home: &Planet) -> Self {
        let own = Self::new(*moon.gate(), On::World);
        let site = *home.gate();
        let _ = own.far.set((site, ground_at(home, &site)));
        own
    }

    fn new(site: Site, leads_to: On) -> Self {
        Self {
            site,
            leads_to,
            far: Arc::default(),
            asked: false,
            filling: false,
            shelf: shelf(site.gate),
        }
    }

    /// The arch, cut and painted.
    pub fn arch(&self, seed: u64) -> Kind {
        let built = Built::round(seed, &self.site.gate, self.site.middle() as f32);
        let dots = skin(seed, self.leads_to);
        let skin = dots
            .iter()
            .flat_map(|dot| {
                // As the skins of beasts are kept: see `beasts.wgsl`.
                let v = (*dot * 2.36).clamp(Vec3::ZERO, Vec3::ONE).to_array();
                let [r, g, b] = v.map(|v| (v.powf(0.5) * 255.0) as u8);
                [r, g, b, 255]
            })
            .collect();
        let on = |v: f32| (v / SIDE as f32 * 65535.0) as u16;
        Kind {
            skin,
            on: (built.on.iter())
                .map(|q| ([on(q.x), on(q.y)], [0.0; 3]))
                .collect(),
            still: built.corners.iter().map(|c| c.to_array()).collect(),
        }
    }

    fn away(&self, eye: DVec3, radius: f64) -> f64 {
        eye.distance(self.site.up * (radius + self.site.floor))
    }

    /// The middle of its mouth, from the middle of the body it stands on.
    pub fn middle(&self, radius: f64) -> DVec3 {
        self.site.up * (radius + self.site.floor + self.site.middle())
    }

    /// Metres from the middle of the mouth to its rim.
    pub fn mouth_radius(&self) -> f64 {
        self.site.gate.mouth
    }

    /// Of one who goes into the mouth of this gate: where he comes out of the
    /// far one, and which way he then heads. `from` is where he is, counted
    /// from the middle of this mouth; both answers are counted from the
    /// middle of the far one and told in that place's directions.
    ///
    /// What goes in towards the middle comes out from it: the way along the
    /// line to the middle turns about, what lies across stays, and all of it is
    /// set down in the far bearings as the picture in the mouth is.
    pub fn through(&self, far: &Doorway, from: DVec3, heading: DVec3) -> (DVec3, DVec3) {
        let near = self.bearings();
        let there = |v: DVec3| {
            let own = DVec3::new(v.dot(near[0]), v.dot(near[1]), v.dot(near[2]));
            let own = Join::level(DVec3::Z).sky(own);
            let [east, up, north] = far.bearings();
            east * own.x + up * own.y + north * own.z
        };
        let out = from.normalize_or_zero();
        (there(from), there(heading - out * (2.0 * heading.dot(out))))
    }

    /// East, up and north where it stands.
    pub fn bearings(&self) -> [DVec3; 3] {
        let (up, north) = (self.site.up, self.site.through);
        [north.cross(up), up, north]
    }

    /// Where the arch stands, counted from `from`; nothing if it is too far.
    pub fn placed(&self, from: DVec3, radius: f64) -> Option<Placed> {
        if self.away(from, radius) > SHOWN {
            return None;
        }
        let (up, north) = (self.site.up, self.site.through);
        let turn = DQuat::from_mat3(&DMat3::from_cols(north.cross(up), up, -north));
        Some(Placed {
            at: (up * (radius + self.site.floor) - from).as_vec3(),
            turn: turn.as_quat().normalize(),
            size: 1.0,
            cloak: [0.0; 4],
            light: [0.0; 4],
            own: -1.0,
            lure: 0.0,
        })
    }

    /// What is seen in its mouth. `planet` is the body it stands on.
    pub fn mouth(
        &mut self,
        planet: &Planet,
        heavens: &Heavens,
        clock: f64,
        eye: DVec3,
    ) -> Option<MouthView> {
        if self.away(eye, planet.radius) > SHOWN {
            return None;
        }
        if !self.asked && self.far.get().is_none() {
            self.asked = true;
            let (far, planet, heavens) = (self.far.clone(), planet.clone(), heavens.clone());
            std::thread::spawn(move || far.set((*moon_of(&planet, &heavens).gate(), DUST)));
        }
        let gate = self.site.gate;
        let distance = eye.distance(self.middle(planet.radius)).max(gate.mouth);
        // Where along the tunnel space is as wide as that.
        let (mut low, mut high) = (gate.throat * 0.5, distance * 4.0 + 4.0);
        for _ in 0..50 {
            let middle = 0.5 * (low + high);
            if gate.wide(middle) < distance {
                low = middle;
            } else {
                high = middle;
            }
        }
        if !std::mem::replace(&mut self.filling, true) {
            let hands = std::thread::available_parallelism().map_or(1, |n| n.get());
            let hands = (hands / 2).clamp(1, 4);
            for k in 0..hands {
                let shelf = self.shelf.clone();
                std::thread::spawn(move || {
                    crate::platform::give_way();
                    shelf.fill(low, k, hands);
                });
            }
        }
        let (far, ground) = *self.far.get()?;
        let (up, north) = (self.site.up, self.site.through);
        let at = self.middle(planet.radius);
        let table = self.shelf.read(low)?;
        let there = |v: DVec3| {
            let v = v.normalize_or_zero();
            let (up, north) = (far.up, far.through);
            Vec3::new(
                v.dot(north.cross(up)) as f32,
                v.dot(up) as f32,
                v.dot(north) as f32,
            )
        };
        let on_world = self.leads_to == On::World;
        let (sun, home) = if on_world {
            (heavens.at(clock).sun, Vec4::ZERO)
        } else {
            let (sky, home) = heavens.from_moon(MOON, clock);
            let size = planet.radius / home.center.length();
            (sky.sun, there(home.center).extend(size as f32))
        };
        Some(MouthView {
            at,
            rim: table.rim as f32,
            reach: (REACH / distance).min(1.0).asin().max(table.rim) as f32,
            bearings: [north.cross(up), up, north].map(|v| v.as_vec3()),
            lines: table.data(),
            closes: Table::CLOSES as f32,
            on_world,
            sun: there(sun),
            home,
            ground,
            hangs: far.middle() as f32,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whoever walks into a gate comes out of the other on his feet, heading
    /// away from it, and what was on his left still is.
    #[test]
    fn one_comes_out_of_the_far_gate_heading_on() {
        let site = |up: DVec3| {
            let up = up.normalize();
            Site {
                up,
                through: (DVec3::Y - up * up.y).normalize(),
                floor: 100.0,
                gate: tc_worldgen::gate::Gate::new(1.25, 0.5, 0.5),
            }
        };
        let near = Doorway::new(site(DVec3::new(0.3, 0.2, 0.9)), On::Moon(MOON));
        let far = Doorway::new(site(DVec3::new(-0.7, -0.5, 0.1)), On::World);
        let ([east, up, north], [far_east, far_up, far_north]) = (near.bearings(), far.bearings());
        for (side, on) in [(north, -far_north), (-north, far_north)] {
            // Out to the side of the gate he came from, and on from there.
            let heading = -side;
            let (at, goes) = near.through(&far, side * 1.25, heading);
            assert!(
                goes.dot(at.normalize()) > 0.999,
                "he heads away from the gate"
            );
            assert!(at.normalize().dot(on) > 0.999);
            assert!((at.length() - 1.25).abs() < 1.0e-9);
            // His up and his right hand.
            let carried = |v: DVec3| near.through(&far, side * 1.25, v).1;
            assert!(carried(up).dot(far_up) > 0.999);
            let right = heading.cross(up);
            assert!(
                carried(right).dot(goes.cross(far_up)) > 0.999,
                "not mirrored"
            );
        }
        assert!(east.dot(up).abs() < 1.0e-9 && far_east.dot(far_up).abs() < 1.0e-9);
        // And back again to where he was.
        let from = (north * 0.9 + east * 0.3).normalize() * 1.25;
        let (at, goes) = near.through(&far, from, -north);
        let (back, _) = far.through(&near, at, -goes);
        assert!(back.distance(from) < 1.0e-9);
    }
}
