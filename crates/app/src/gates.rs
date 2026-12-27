//! The gate of a world or a moon, handed to the renderer: its Builders' arch
//! and the mouth within it.
//!
//! What a gate is, how light bends in it and what its arch looks like is
//! said in `tc_worldgen::gate`. Here it is only put where it stands.

use glam::{DMat3, DQuat, DVec3, Vec3, Vec4};
use std::sync::{Arc, OnceLock};
use tc_render::{Kind, MouthView, Placed};
use tc_worldgen::gate::Table;
use tc_worldgen::gate::built::{Built, SIDE, skin};
use tc_worldgen::gate::stand::{On, Site};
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
    /// How the lines of sight bend, for a watcher at this distance.
    table: Option<(f64, Table)>,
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
    let green = ((c.rain - 150.0) / 500.0).clamp(0.0, 1.0);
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
            table: None,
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
        let (far, ground) = *self.far.get()?;
        let (up, north) = (self.site.up, self.site.through);
        let at = up * (planet.radius + self.site.floor + self.site.middle());
        let gate = self.site.gate;
        let distance = eye.distance(at);
        // Within the mouth itself there is no way through yet.
        if distance < gate.mouth * 1.02 {
            return None;
        }
        // The table is made anew when the distance has changed by a part
        // in two hundred: the eye sees no less.
        let stale = |t: &(f64, Table)| (t.0 / distance - 1.0).abs() > 0.005;
        if self.table.as_ref().is_none_or(stale) {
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
            self.table = Some((distance, Table::along(gate, low)));
        }
        let (_, table) = self.table.as_ref()?;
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
            reach: (REACH / distance).min(1.0).asin() as f32,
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
