//! Draws the beach with parts left out, to find what loses the card.
use tc_render::*;
use terracognita::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let case = a.get(1).map_or("all", |s| s.as_str()).to_string();
    let choice = if cfg!(windows) { BackendChoice::Dx12 } else { BackendChoice::Vulkan };
    let gpu = headless::open(choice, true).unwrap();
    let c = config::Config::default();
    let mut st = planet::streaming_settings(&c.world(), &c.terrain);
    st.quality *= 0.5;
    let mut w = planet::PlanetWorld::new(&gpu, OffscreenTarget::FORMAT, c.world(), st, c.heavens(), c.sky.size, c.sea.wind);
    w.squares = c.ground.squares;
    w.clouds = c.weather.clouds;
    w.rain = c.weather.rain;
    w.exposure = c.exposure();
    w.shading = Shading { shadows: 0.0, hollows: 0.0, mist: 0.0 };
    let has = |s: &str| case.contains(s);
    if has("norain") { w.rain = 0.0; }
    if has("clear") { w.asked = Asked::Clear; }
    if has("storm") { w.asked = Asked::Thunderstorm; }
    if has("noplants") { w.skip.plants = true; }
    if has("noclouds") { w.skip.clouds = true; }
    if has("shaded") { w.shading = c.shading(); }
    let view = if has("valley") { 4 } else { 5 };
    let cam = w.viewpoints[view].camera.clone();
    let v = cam.view(w.place(cam.pos).up, c.camera.field_of_view);
    let fall = w.conditions(cam.pos).fall;
    println!("{case}: warmth {:.1} strength {:.2}", fall.warmth, fall.strength);
    for size in [(64, 36), (800, 450)] {
        let t = std::time::Instant::now();
        w.settle(&gpu, cam.pos);
        let land = t.elapsed().as_secs_f32();
        let ok = headless::draw_planet(&gpu, &mut w, &v, size).is_ok();
        println!("RESULT {case} {size:?}: land {land:.1} all {:.1} s {}", t.elapsed().as_secs_f32(), if ok { "fine" } else { "LOST" });
        if !ok { return; }
    }
}
