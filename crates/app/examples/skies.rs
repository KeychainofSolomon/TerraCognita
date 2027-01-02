//! The sky alone, without any ground, at several hours on one sheet: to judge
//! its colour, its clouds and its stars, and to hold one state of the light
//! against another. No ground is made, so it takes minutes and not hours.
//!
//!     cargo run --release -p terracognita --example skies -- OUT.png [clouds] [mist]
//!
//! With `alive`, one night sky instead, two seconds of it as OUT-00.png and so on, to
//! see how the stars shake.
//!
//! With `watched`, twenty seconds in which somebody looks at it.
//!
//! With `stranger`, five hours of a night with the light that stands in no chart.
//!
//! With `trails`, six hours of a clear night on one plate, towards the pole of the sky:
//! the paths of the stars.
//!
//! Rows: morning, noon, afternoon, dusk, night. Columns: four places of the
//! world. `clouds` or `mist` leaves those out. It also writes, for each picture, how
//! bright and how colourful it came out, and how far its brightest points
//! stand out from the rest (at night: the stars).

use terracognita::{config::Config, headless, planet::PlanetWorld};

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or("skies.png".into());
    let less: Vec<String> = args.collect();
    let without = |what: &str| less.iter().any(|a| a == what);
    let folder = std::env::current_dir().map_err(|e| e.to_string())?;
    let config = Config::load(&folder)?;
    let gpu = headless::open(tc_render::BackendChoice::Vulkan, false)?;
    let planet = config.world();
    let settings = terracognita::planet::streaming_settings(&planet, &config.terrain);
    let mut world = PlanetWorld::new(
        &gpu,
        tc_render::OffscreenTarget::FORMAT,
        planet,
        settings,
        config.heavens(),
        config.sky.size,
        config.sea.wind,
    );
    world.squares = config.ground.squares;
    world.clouds = if without("clouds") {
        0.0
    } else {
        config.weather.clouds
    };
    world.exposure = config.exposure();
    world.shading = config.shading();
    if without("mist") {
        world.shading.mist = 0.0;
    }
    world.retro = tc_render::RETRO.iter().position(|r| r.name == "Crunch");
    let look = tc_render::LOOKS.iter().position(|l| l.name == "Gloaming");
    world.look = look.expect("the look");

    const HOURS: [(&str, f64, bool); 5] = [
        ("morning", 0.17, true),
        ("noon", 0.80, true),
        ("afternoon", 0.33, false),
        ("dusk", 0.035, false),
        ("night", -0.35, false),
    ];
    let size = (640u32, 360u32);
    let places = [3usize, 4, 5, 4];
    if without("stranger") {
        // The light that stands in no chart, about the first of its halts that falls into a
        // night: from a third of the way to the horizon off, 96 pictures over five hours.
        use tc_worldgen::heavens::stranger::Stranger;
        let gate = world.planet.gate().up;
        let it = Stranger::new(&world.heavens, gate);
        let day = world.heavens.settings.day;
        let sky = world.heavens.clone();
        let night = |up: glam::DVec3, c: f64| sky.sun_at(c).dot(up) < -0.25;
        let halts: Vec<f64> = (0..200)
            .filter_map(|k| it.halt((f64::from(k) + 0.5) * 3.3 * day))
            .filter(|h| night(gate, *h))
            .collect();
        for h in halts.iter().take(5) {
            world.set_clock(*h);
            let hour = world.local_time(tc_coords::WorldPos(gate * world.planet.radius));
            println!(
                "it hangs over the gate on day {}, about {:.0}:{:02.0} there",
                (h / day).floor() + 1.0,
                hour.floor(),
                (hour.fract() * 60.0).floor()
            );
        }
        let to_east = glam::DVec3::Y.cross(gate).normalize();
        let up = (gate - to_east * 0.45).normalize();
        let halt = (halts.into_iter())
            .find(|h| night(up, h - 9000.0) && night(up, h + 9000.0))
            .ok_or("no such night")?;
        world.clouds = 0.0;
        world.shading.mist = 0.0;
        let eye = tc_coords::WorldPos(up * (world.planet.radius + 2.0));
        let frame = tc_coords::LocalFrame::on_sphere(up, world.planet.radius);
        let to = (it.at(halt).at - eye.0).normalize();
        let yaw = to.dot(frame.east).atan2(to.dot(frame.north)).to_degrees();
        let high = to.dot(up).asin().to_degrees();
        let camera = terracognita::camera::Camera::new(&frame, eye, yaw, high - 6.0, 5.0);
        let view = camera.view(up, 84.0);
        for n in 0..96 {
            world.set_clock(halt + (f64::from(n) / 95.0 - 0.5) * 18_000.0);
            world.time = 100.0 + f64::from(n) * 0.4;
            let pixels = headless::draw_sky(&gpu, &mut world, &view, size)?;
            let to = out.replace(".png", &format!("-{n:02}.png"));
            headless::save_png(std::path::Path::new(&to), size, &pixels)?;
        }
        return Ok(());
    }
    if without("watched") {
        // Twenty seconds of life with it: seen from the corner of the eye, looked at, and
        // looked away from again. Ten pictures a second.
        world.clouds = 0.0;
        world.shading.mist = 0.0;
        use tc_worldgen::heavens::stranger::Stranger;
        let gate = world.planet.gate().up;
        let it = Stranger::new(&world.heavens, gate);
        let up = gate;
        let eye = tc_coords::WorldPos(up * (world.planet.radius + 2500.0));
        let high = |c: f64| (it.at(c).at - eye.0).normalize().dot(up);
        let start = (0..200_000)
            .map(|k| f64::from(k) * 300.0)
            .find(|c| {
                world.heavens.sun_at(*c).dot(up) < -0.4
                    && (0..5).all(|k| {
                        let c = c + f64::from(k) * 300.0;
                        it.at(c).hangs == 0.0 && (0.55..0.85).contains(&high(c))
                    })
            })
            .ok_or("never high by night")?;
        let first = (it.at(start).at - eye.0).normalize();
        let aside = first.cross(up).normalize();
        for n in 0..200 {
            let t = f64::from(n) / 10.0;
            world.time = 100.0 + t;
            world.set_clock(start + 60.0 * t);
            // Away, over to it from the fifth second to the sixth, and off from the 13th.
            let ease =
                |x: f64| x.clamp(0.0, 1.0) * x.clamp(0.0, 1.0) * (3.0 - 2.0 * x.clamp(0.0, 1.0));
            let off = 0.42 * (1.0 - ease(t - 5.0) + ease(t - 13.0));
            let forward = (first + aside * off).normalize();
            let view = tc_render::View {
                pos: eye,
                forward,
                up,
                fov_y: 60.0_f32.to_radians(),
            };
            world.watches(0, eye, forward, 60.0);
            let pixels = headless::draw_sky(&gpu, &mut world, &view, size)?;
            let to = out.replace(".png", &format!("-{n:03}.png"));
            headless::save_png(std::path::Path::new(&to), size, &pixels)?;
        }
        return Ok(());
    }
    if without("trails") {
        // Six hours of a night on one plate, towards the pole that is up: how the stars go.
        let up = world.viewpoints[4].camera.pos.0.normalize();
        world.clouds = 0.0;
        world.shading.mist = 0.0;
        let clock = world.clock_when(up, -0.12, false);
        let frame = tc_coords::LocalFrame::on_sphere(up, world.planet.radius);
        let eye = tc_coords::WorldPos(up * (world.planet.radius + 2.0));
        let yaw = if up.y > 0.0 { 0.0 } else { 180.0 };
        let high = up.y.abs().asin().to_degrees();
        println!("{high:.1} degrees from the equator");
        let camera = terracognita::camera::Camera::new(&frame, eye, yaw, high.max(20.0), 5.0);
        let view = camera.view(up, 70.0);
        let size = (960u32, 540u32);
        let mut plate = vec![0u8; (size.0 * size.1 * 4) as usize];
        const MANY: u32 = 90;
        for n in 0..MANY {
            world.set_clock(clock + f64::from(n) * 6.0 * 3600.0 / f64::from(MANY));
            let pixels = headless::draw_sky(&gpu, &mut world, &view, size)?;
            for (a, b) in plate.iter_mut().zip(&pixels) {
                *a = (*a).max(*b);
            }
            if n == 0 {
                let to = out.replace(".png", "-first.png");
                headless::save_png(std::path::Path::new(&to), size, &pixels)?;
            }
        }
        return headless::save_png(std::path::Path::new(&out), size, &plate);
    }
    if without("alive") {
        // The third place, towards its moons.
        let up = world.viewpoints[5].camera.pos.0.normalize();
        world.set_clock(2.0 * 86_164.0 * 3.0);
        let clock = world.clock_when(up, -0.35, false);
        world.set_clock(clock);
        let frame = tc_coords::LocalFrame::on_sphere(up, world.planet.radius);
        let yaw = world.sun.dot(frame.east).atan2(world.sun.dot(frame.north));
        let eye = tc_coords::WorldPos(up * (world.planet.radius + 2.0));
        let yaw = yaw.to_degrees() + 180.0;
        let camera = terracognita::camera::Camera::new(&frame, eye, yaw, 24.0, 5.0);
        let view = camera.view(up, config.camera.field_of_view);
        for n in 0..32 {
            world.time = 100.0 + f64::from(n) / 16.0;
            let pixels = headless::draw_sky(&gpu, &mut world, &view, size)?;
            let to = out.replace(".png", &format!("-{n:02}.png"));
            headless::save_png(std::path::Path::new(&to), size, &pixels)?;
        }
        return Ok(());
    }
    let (wide, high) = (size.0 * places.len() as u32, size.1 * HOURS.len() as u32);
    let mut sheet = vec![0u8; (wide * high * 4) as usize];
    for (row, (hour, height, rising)) in HOURS.iter().enumerate() {
        for (col, i) in places.iter().enumerate() {
            let camera = world.viewpoints[*i].camera.clone();
            let up = camera.pos.0.normalize();
            // (On the ground or on the water, though neither is drawn: lower down one may be
            // in a lake, where it is dark.)
            let (ground, water) = world.planet.ground_and_water(up, 2.0);
            let deep = water.map_or(0.0, |w| w.deep.max(0.0));
            if row == 0 {
                println!(
                    "place {col}: ground {:.0} m, water {deep:.1} m deep",
                    ground.value
                );
            }
            let stands = (ground.value + deep).max(0.0) + 2.0;
            let eye = tc_coords::WorldPos(up * (world.planet.radius + stands));
            // (The fourth is the second's place some days on.)
            world.set_clock(col as f64 * 86_164.0 * 3.0);
            let clock = world.clock_when(up, *height, *rising);
            world.set_clock(clock);
            let frame = tc_coords::LocalFrame::on_sphere(up, world.planet.radius);
            let yaw = world.sun.dot(frame.east).atan2(world.sun.dot(frame.north));
            // Half of them away from the sun.
            let yaw = yaw.to_degrees() + [130.0, 50.0, 180.0, 90.0][col];
            let camera = terracognita::camera::Camera::new(&frame, eye, yaw, 24.0, 5.0);
            let view = camera.view(up, config.camera.field_of_view);
            let pixels = headless::draw_sky(&gpu, &mut world, &view, size)?;
            let mut lum: Vec<f64> = Vec::new();
            let (mut sat, mut mean) = (0.0, [0.0; 3]);
            for (k, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
                if k as u32 / size.0 > size.1 * 7 / 10 {
                    break;
                }
                let c = [p[0], p[1], p[2]].map(f64::from);
                let (a, b) = (
                    c.iter().fold(0.0f64, |a, x| a.max(*x)),
                    c.iter().fold(255.0f64, |a, x| a.min(*x)),
                );
                sat += if a > 0.0 { (a - b) / a } else { 0.0 };
                (0..3).for_each(|d| mean[d] += c[d]);
                lum.push(0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]);
            }
            let n = lum.len() as f64;
            lum.sort_by(f64::total_cmp);
            let at = |s: f64| lum[((n - 1.0) * s) as usize];
            println!(
                "{hour:>9} {col}: middle {:5.1}, darkest tenth {:5.1}, brightest hundredth {:5.1}, colour {:.2}, mean {:3.0} {:3.0} {:3.0}",
                at(0.5),
                at(0.1),
                at(0.99),
                sat / n,
                mean[0] / n,
                mean[1] / n,
                mean[2] / n
            );
            for y in 0..size.1 {
                let to = ((row as u32 * size.1 + y) * wide + col as u32 * size.0) * 4;
                let from = y * size.0 * 4;
                sheet[to as usize..(to + size.0 * 4) as usize]
                    .copy_from_slice(&pixels[from as usize..(from + size.0 * 4) as usize]);
            }
        }
    }
    headless::save_png(std::path::Path::new(&out), (wide, high), &sheet)
}
