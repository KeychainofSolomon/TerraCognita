//! Times each part of the drawing, for finding what is slow.
use std::time::Instant;
use tc_render::*;
use terracognita::*;

fn main() {
    let choice = if cfg!(windows) { BackendChoice::Dx12 } else { BackendChoice::Vulkan };
    let gpu = headless::open(choice, true).unwrap();
    let c = config::Config::default();
    let st = planet::streaming_settings(&c.world(), &c.terrain);
    println!("workers {}", st.workers);
    let mut w = planet::PlanetWorld::new(&gpu, OffscreenTarget::FORMAT, c.world(), st, c.heavens(), c.sky.size, c.sea.wind);
    w.squares = c.ground.squares;
    w.clouds = c.weather.clouds;
    w.rain = c.weather.rain;
    w.exposure = c.exposure();
    let full = c.shading();
    let none = Shading { shadows: 0.0, hollows: 0.0, mist: 0.0 };
    for view in [5usize, 6] {
        let mut cam = w.viewpoints[view].camera.clone();
        let mut fov = c.camera.field_of_view;
        if view == 6 {
            let (watch, clock) = w.moon_watch();
            w.set_clock(clock);
            cam = watch;
            fov = 8.0;
        }
        let v = cam.view(w.place(cam.pos).up, fov);
        let t = Instant::now();
        w.settle(&gpu, cam.pos);
        let made = t.elapsed().as_secs_f32();
        let _ = gpu.device.poll(wgpu::PollType::wait_indefinitely());
        println!("view {}: land {made:.1} s, then uploading {:.1} s more", view + 1, t.elapsed().as_secs_f32() - made);
        for (name, s) in [
            ("nothing", none),
            ("shadows", Shading { shadows: 1.0, ..none }),
            ("hollows", Shading { hollows: 1.0, ..none }),
            ("mist", Shading { mist: 1.0, ..none }),
            ("all", full),
        ] {
            w.shading = s;
            for size in [(64, 36), (64, 36), (400, 225), (800, 450)] {
                let t = Instant::now();
                let ok = headless::draw_planet(&gpu, &mut w, &v, size).is_ok();
                println!("  {name} {size:?}: {:.2} s {}", t.elapsed().as_secs_f32(), if ok { "" } else { "LOST" });
                if !ok { return; }
            }
        }
    }
}
