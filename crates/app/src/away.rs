//! Away from the planet: standing on one of its moons.
//!
//! A moon is a world like the planet, with its own ground, its own pull and its
//! own sky. While we are on it, the planet's world lives on: it paints the
//! portrait that hangs in the moon's sky, with its true lands, clouds and
//! night, and is there at once when we return.

use crate::camera::{Camera, EYE_HEIGHT};
use crate::config::Terrain;
use crate::planet::{Going, PlanetWorld, Viewpoint};
use glam::DVec3;
use tc_coords::{LocalFrame, WorldPos};
use tc_render::{Gpu, SceneTarget, View, wgpu};
use tc_worldgen::Planet;
use tc_worldgen::moonland::MoonLand;

/// Points along each side of the portrait.
const PORTRAIT: u32 = 1024;
/// The portrait shows this much more than the planet's ball, for its air.
pub const MARGIN: f64 = 1.1;
/// Seconds of the world's time after which it is painted again: the planet has
/// turned by a third of a degree.
const KEEP: f64 = 80.0;

/// Moons that can be stood on so far, by their place in the table.
pub fn can_land(moon: usize) -> bool {
    moon == 2
}

/// The planet, while we are on a moon.
pub struct Away {
    pub home: PlanetWorld,
    view: wgpu::TextureView,
    scene: SceneTarget,
    /// When it was painted last: the world's time, and whether all was ready.
    painted: Option<(f64, bool)>,
    /// How the planet was shaded when we left it.
    shading: tc_render::Shading,
    /// While one is near the moon's gate: where on the planet he would come
    /// out. Its ground is kept ready there, and the last portrait stays.
    pub waits: Option<WorldPos>,
}

/// A moon made ready as a world of its own.
pub struct Made {
    pub there: PlanetWorld,
    moon: usize,
}

impl Made {
    /// Takes a second or more, and may be done on a thread.
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat, going: Going, moon: usize) -> Self {
        let mut there = PlanetWorld::on_moon(gpu, format, going, moon);
        there.viewpoints = viewpoints(&there);
        Self { there, moon }
    }
}

/// What a moon's world needs to know of the planet's.
pub fn going(home: &PlanetWorld, moon: usize, terrain: &Terrain) -> Going {
    let m = &home.heavens.moons[moon];
    let land = MoonLand {
        salt: home.moon_salt(moon),
        radius: m.radius,
    };
    home.going_to(
        Planet::moon(home.planet.seed, land, home.heavens.moon_gravity(moon)),
        terrain,
    )
}

impl Away {
    /// Leaves the planet for a moon that has been made ready: afterwards
    /// `world` is the moon's, and what is given back holds the planet's.
    pub fn to(gpu: &Gpu, format: wgpu::TextureFormat, world: &mut PlanetWorld, made: Made) -> Self {
        let Made { mut there, moon } = made;
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("portrait of the planet"),
            size: wgpu::Extent3d {
                width: PORTRAIT,
                height: PORTRAIT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        there.renderer.set_portrait(gpu, &view);
        there.set_clock(world.clock());
        there.exposure = world.exposure;
        (there.look, there.retro) = (world.look, world.retro);
        let mut home = std::mem::replace(world, there);
        let shading = home.shading;
        // From this far no shadow of a tree or a hill is seen.
        home.shading = tc_render::Shading {
            shadows: 0.0,
            hollows: 0.0,
            mist: 0.0,
        };
        home.left_for = Some(moon);
        Self {
            home,
            view,
            scene: SceneTarget::new(gpu, format),
            painted: None,
            shading,
            waits: None,
        }
    }

    /// Paints the planet as it is seen from `here`, if the last portrait has
    /// grown old. Call before the moon itself is drawn.
    pub fn paint(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        here: &PlanetWorld,
        camera: WorldPos,
        now: f64,
    ) {
        let Some(sight) = here.home_now() else { return };
        let clock = here.clock();
        self.home.set_clock(clock);
        self.home.time = here.time;
        if let Some(at) = self.waits {
            self.home.update(gpu, at, now);
            self.painted = None;
            return;
        }
        // Out here the planet's frame differs from the moon's.
        let from = WorldPos(sight.turn * (camera.0 - sight.center));
        self.home.update(gpu, from, now);
        let ready = self.home.patches_kept() > 0
            && self.home.patches_missing() == 0
            && self.home.late() == 0;
        if self
            .painted
            .is_some_and(|(at, was_ready)| (clock - at).abs() < KEEP && was_ready == ready)
        {
            return;
        }
        self.painted = Some((clock, ready));
        self.home.look = here.look;
        self.home.retro = None;
        self.home.skip.plants = true;
        // A portrait is not an eye: it must not open up in the dark, or the
        // planet's night would shine.
        self.home.exposure = tc_render::Exposure {
            adapt: 0.0,
            glow: 0.0,
        };
        let view = View {
            pos: from,
            forward: -from.0.normalize(),
            up: sight.turn * DVec3::Y,
            fov_y: 2.0 * half_angle(self.home.planet.radius, from.0.length()) as f32,
        };
        let patches = self.home.draw_list();
        let conditions = self.home.conditions(from);
        self.home.renderer.draw(
            gpu,
            &mut self.scene,
            encoder,
            &self.view,
            (PORTRAIT, PORTRAIT),
            &view,
            self.home.planet.radius,
            &conditions,
            &patches,
        );
    }

    /// Back to the planet, at the time it is now.
    pub fn back(self, clock: f64, exposure: tc_render::Exposure) -> PlanetWorld {
        let mut home = self.home;
        home.set_clock(clock);
        home.skip = Default::default();
        home.left_for = None;
        home.shading = self.shading;
        home.exposure = exposure;
        home
    }
}

/// Half the angle that the portrait of a ball covers.
pub fn half_angle(radius: f64, distance: f64) -> f64 {
    (radius / distance).asin() * MARGIN
}

/// Places to look from: chosen where the sun is up and the planet stands over
/// the horizon, so that the first step shows what there is to see.
fn viewpoints(world: &PlanetWorld) -> Vec<Viewpoint> {
    let Some(land) = world.planet.moon_land() else {
        return Vec::new();
    };
    let r = world.planet.radius;
    let home = DVec3::Z;
    // `towards` is where to look, as a direction from the moon's centre.
    let at = |place: DVec3, height: f64, towards: DVec3, pitch: f64, speed: f64| {
        let frame = LocalFrame::on_sphere(place, r);
        let yaw = towards.dot(frame.east).atan2(towards.dot(frame.north));
        let ground = world.true_height(place);
        let eye = frame.at(0.0, 0.0, ground + height);
        Camera::new(&frame, eye, yaw.to_degrees(), pitch, speed)
    };
    // The best crater of some twenty kilometres: fresh, in a low sun, with the
    // planet a third of the way up the sky.
    let best = (0..4000)
        .map(|i| {
            let y = 1.0 - (2.0 * f64::from(i) + 1.0) / 4000.0;
            let (s, c) = (f64::from(i) * 2.399_963).sin_cos();
            let flat = (1.0 - y * y).sqrt();
            DVec3::new(flat * c, y, flat * s)
        })
        .filter(|d| (0.30..0.75).contains(&d.dot(home)))
        .flat_map(|d| land.craters(d, 3))
        .map(|c| {
            let wide = 2.0 * c.size * land.radius / 1000.0;
            let sun = c.middle.dot(world.sun);
            let score = c.fresh * 1.5
                - ((wide - 9.0) / 5.0).powi(2) * 0.3
                - ((c.middle.dot(home) - 0.50) / 0.2).powi(2) * 0.6
                - ((sun - 0.35) / 0.25).powi(2);
            (score, c)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, c)| c);
    let Some(crater) = best else {
        return Vec::new();
    };
    let middle = crater.middle;
    let ahead = (home - middle * home.dot(middle)).normalize();
    let beside = |m: f64| (middle + ahead * (m / land.radius)).normalize();
    let size = crater.size * land.radius;
    vec![
        Viewpoint {
            name: "Above",
            camera: at(middle, 1_100.0e3, ahead, -88.0, 300.0e3),
        },
        Viewpoint {
            name: "Low orbit",
            camera: at(beside(-90.0e3), 40.0e3, home, 4.0, 8.0e3),
        },
        Viewpoint {
            name: "Crater rim",
            camera: at(beside(-size * 0.97), EYE_HEIGHT, home, 6.0, 5.0),
        },
        Viewpoint {
            name: "In the crater",
            camera: at(beside(-size * 0.35), EYE_HEIGHT, home, 12.0, 5.0),
        },
        Viewpoint {
            name: "Far side",
            camera: at(-DVec3::Z, EYE_HEIGHT, DVec3::X, 8.0, 5.0),
        },
    ]
}
