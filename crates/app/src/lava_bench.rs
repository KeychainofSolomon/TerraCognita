//! Measures what the lava that runs in the world costs on this machine:
//! to draw, to step, and in ground made anew.

use crate::benchmark::SIZE;
use crate::camera::Camera;
use crate::config::Config;
use crate::planet::PlanetWorld;
use glam::DVec3;
use std::time::Instant;
use tc_coords::LocalFrame;
use tc_render::Gpu;

const YEAR: f64 = 31_557_600.0;
/// Hours into the eruption at which it is looked at.
const HOURS: f64 = 10.0;

/// One graphics system's part of the result.
pub fn report(gpu: &Gpu, config: &Config) -> String {
    let planet = config.world();
    let radius = planet.radius;
    let settings = crate::planet::streaming_settings(&planet, &config.terrain);
    let mut world = PlanetWorld::new(
        gpu,
        tc_render::OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        9.0,
    );
    world.squares = config.ground.squares;
    world.clouds = config.weather.clouds;
    world.rain = config.weather.rain;
    world.exposure = config.exposure();
    world.look = tc_render::RETRO[0].look;
    world.retro = Some(0);
    let planet = world.planet.clone();
    // The soonest eruption of runny lava on land that is fed well.
    let Some(eruption) = planet.flows().and_then(|flows| {
        flows
            .coming
            .iter()
            .filter(|e| {
                e.silica < 54.0 && e.rate > 8.0 && e.rate < 200.0 && e.lasts > 2.0 * 86_400.0
            })
            .filter(|e| planet.ground(e.vent, 200.0).value > 300.0)
            .min_by(|a, b| a.when.total_cmp(&b.when))
            .cloned()
    }) else {
        return "  No eruption of runny lava on land in this world.\n".to_string();
    };
    let mut text = format!(
        "  The eruption: {:.0} m3 a second, silica {:.0}, looked at {HOURS:.0} hours in.\n",
        eruption.rate, eruption.silica
    );

    // Step the lava to its moment, and find where it lies.
    planet.live().watch(eruption.vent);
    let then = eruption.when * YEAR + HOURS * 3600.0;
    world.set_clock(then);
    let began = Instant::now();
    while planet.live().advance(&planet, 5000) > 0 {}
    let stepped = began.elapsed().as_secs_f64();
    let east = DVec3::Y.cross(eruption.vent).normalize();
    let north = eruption.vent.cross(east);
    let at = |x: f64, y: f64| (eruption.vent + (east * x + north * y) / radius).normalize();
    let (mut front, mut far, mut cells) = ((0.0, 0.0), 0.0f64, 0);
    let mut hot = ((0.0, 0.0), 0.0f64);
    for j in -125..125 {
        for i in -125..125 {
            let (x, y) = (f64::from(i) * 40.0, f64::from(j) * 40.0);
            let Some((lies, state, _)) = planet.live().at(at(x, y), radius) else {
                continue;
            };
            if lies.value > 0.1 {
                cells += 1;
                let d = x.hypot(y);
                if d > far {
                    (far, front) = (d, (x, y));
                }
                if state > 0.8 && d > hot.1 {
                    hot = ((x, y), d);
                }
            }
        }
    }
    text +=
        &format!("  Lava lies on {cells} cells of 40 m and reaches {far:.0} m from its vent.\n");
    text +=
        &format!("  Working those {HOURS:.0} hours through took {stepped:.1} s on one thread.\n\n");

    // Three places to look from: where, how high, towards what, how steeply.
    let out = |p: (f64, f64), by: f64| {
        let d = p.0.hypot(p.1).max(1.0);
        at(p.0 + p.0 / d * by, p.1 + p.1 / d * by)
    };
    let side = (-hot.0.1 / hot.1.max(1.0), hot.0.0 / hot.1.max(1.0));
    let stops = [
        (
            "3 m up, beside open lava",
            at(hot.0.0 + side.0 * 14.0, hot.0.1 + side.1 * 14.0),
            3.0,
            at(hot.0.0, hot.0.1),
            -18.0,
        ),
        (
            "On the ground, before its front",
            out(front, 15.0),
            1.7,
            eruption.vent,
            0.0,
        ),
        (
            "300 m above its field",
            out(front, 400.0),
            300.0,
            at(0.5 * front.0, 0.5 * front.1),
            -35.0,
        ),
    ];
    let look = |world: &mut PlanetWorld, from: DVec3, up: f64, to: DVec3, pitch: f64| {
        let frame = LocalFrame::on_sphere(from, radius);
        let towards = to - from;
        let bearing = towards
            .dot(frame.east)
            .atan2(towards.dot(frame.north))
            .to_degrees();
        let ground = world.true_height(from);
        let camera = Camera::new(
            &frame,
            frame.at(0.0, 0.0, ground.max(0.0) + up),
            bearing,
            pitch,
            1.0,
        );
        let view = camera.view(world.place(camera.pos).up, config.camera.field_of_view);
        let began = Instant::now();
        world.settle(gpu, view.pos);
        let made = began.elapsed().as_secs_f64();
        (crate::headless::time_planet(gpu, world, &view, SIZE), made)
    };

    // With the lava there.
    let with: Vec<(f64, f64)> = stops
        .iter()
        .map(|&(_, from, up, to, pitch)| look(&mut world, from, up, to, pitch))
        .collect();
    // The volcano's smoke, from where it fills the picture and from afar.
    let mount = planet
        .volcanoes()
        .map_or(eruption.vent, |v| v.mounts[eruption.mount].at);
    let beside = |metres: f64| (mount + east * (metres / radius)).normalize();
    let smokes = [
        ("In its mouth, looking up", mount, 3.0, beside(50.0), 60.0),
        (
            "500 m off, towards the column",
            beside(500.0),
            3.0,
            mount,
            25.0,
        ),
        (
            "5 km off, the whole of it",
            beside(5000.0),
            3.0,
            mount,
            15.0,
        ),
    ];
    let mut smoke = Vec::new();
    for &(_, from, up, to, pitch) in &smokes {
        world.skip.smoke = false;
        let (with, _) = look(&mut world, from, up, to, pitch);
        world.skip.smoke = true;
        let (bare, _) = look(&mut world, from, up, to, pitch);
        smoke.push((bare, with));
    }
    world.skip.smoke = false;
    // Before the eruption: the same places without lava.
    world.set_clock(eruption.when * YEAR - 3600.0);
    planet.live().advance(&planet, 1);
    let without: Vec<(f64, f64)> = stops
        .iter()
        .map(|&(_, from, up, to, pitch)| look(&mut world, from, up, to, pitch))
        .collect();

    text += &format!(
        "  One picture of {} x {}                  without lava      with lava     lava costs\n",
        SIZE.0, SIZE.1
    );
    for (k, stop) in stops.iter().enumerate() {
        let (b, a) = (without[k].0, with[k].0);
        text += &format!(
            "    {:<34} {b:>7.2} ms {:>5.0}/s   {a:>7.2} ms {:>5.0}/s   {:>+6.2} ms\n",
            stop.0,
            1000.0 / b,
            1000.0 / a,
            a - b
        );
    }
    text += "\n  The same eruption's smoke                 without smoke     with smoke    smoke costs\n";
    for (stop, (b, a)) in smokes.iter().zip(&smoke) {
        text += &format!(
            "    {:<34} {b:>7.2} ms {:>5.0}/s   {a:>7.2} ms {:>5.0}/s   {:>+6.2} ms\n",
            stop.0,
            1000.0 / b,
            1000.0 / a,
            a - b
        );
    }
    text
}
