//! Draws a real planet and checks the picture.

use tc_render::{BackendChoice, OffscreenTarget};
use tc_worldgen::Planet;
use terracognita::{headless, planet::PlanetWorld};

const SIZE: (u32, u32) = (640, 360);

#[test]
fn globe_is_closed_and_surrounded_by_space() {
    let choice = match std::env::var("TC_TEST_BACKEND").as_deref() {
        Ok("vulkan") => BackendChoice::Vulkan,
        Ok("dx12") => BackendChoice::Dx12,
        _ => BackendChoice::Auto,
    };
    let gpu = match headless::open(choice, choice != BackendChoice::Auto) {
        Ok(g) => g,
        Err(e) if std::env::var_os("TC_REQUIRE_GPU").is_none() => {
            eprintln!("SKIPPED, no graphics device: {e}");
            return;
        }
        Err(e) => panic!("{e}"),
    };
    let planet = Planet {
        seed: 1,
        radius: tc_coords::EARTH_RADIUS,
    };
    let mut world = PlanetWorld::new(&gpu, OffscreenTarget::FORMAT, planet, 2);
    let camera = world.viewpoints[0].camera.clone();
    let view = camera.view(world.place(camera.pos).up, 60.0);

    let empty = headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap();
    world.generate_now(&gpu);
    assert_eq!(world.renderer.patch_count(), world.patches_wanted());
    let full = headless::draw_planet(&gpu, &mut world, &view, SIZE).unwrap();

    // Pixels that the ground changed: one solid disc, without holes.
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
    let changed: Vec<bool> = empty
        .chunks(4)
        .zip(full.chunks(4))
        .map(|(a, b)| a != b)
        .collect();
    let (mut covered, mut holes) = (0, 0);
    for row in changed.chunks(w) {
        if let (Some(first), Some(last)) =
            (row.iter().position(|c| *c), row.iter().rposition(|c| *c))
        {
            covered += last - first + 1;
            holes += row[first..=last].iter().filter(|c| !**c).count();
        }
    }
    println!(
        "globe covers {:.1}% of the picture, {holes} unchanged pixels inside",
        100.0 * covered as f64 / (w * h) as f64
    );
    assert!((0.10..0.45).contains(&(covered as f64 / (w * h) as f64)));
    assert!(holes * 1000 <= covered, "{holes} holes in {covered} pixels");
}
