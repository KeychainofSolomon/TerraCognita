//! Draws real pictures and compares them.
//!
//! The same scene is drawn on a tiny planet and on an Earth-sized one. Seen
//! from the ground, the two must look the same: any difference is lost precision.

use tc_coords::EARTH_RADIUS;
use tc_render::{BackendChoice, Precision};
use terracognita::headless;
use terracognita::scene::{TestScene, VIEWPOINTS};

const SIZE: (u32, u32) = (640, 360);

/// Share of pixels, from 0 to 1, that differ visibly.
fn difference(a: &[u8], b: &[u8]) -> f64 {
    let changed = a
        .chunks(4)
        .zip(b.chunks(4))
        .filter(|(p, q)| (0..3).any(|i| p[i].abs_diff(q[i]) > 12));
    changed.count() as f64 / (a.len() / 4) as f64
}

#[test]
fn picture_does_not_depend_on_distance_from_the_centre() {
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
    let picture = |radius: f64, precision| {
        let scene = TestScene::new(radius, 500);
        let mut camera = VIEWPOINTS[0].camera(&scene.frame);
        // Off the round numbers, so rounding has something to round.
        camera.pos = camera
            .pos
            .offset(scene.frame.east * 0.137 + scene.frame.up * 0.271);
        headless::draw(
            &gpu,
            &scene,
            &camera.view(scene.frame.up, 60.0),
            SIZE,
            precision,
        )
        .unwrap()
    };
    let reference = picture(1_000.0, Precision::CameraRelative);
    let first = &reference[..4];
    assert!(
        reference.chunks(4).any(|p| p != first),
        "the picture is empty"
    );

    let good = difference(
        &reference,
        &picture(EARTH_RADIUS, Precision::CameraRelative),
    );
    let bad = difference(&reference, &picture(EARTH_RADIUS, Precision::Naive));
    println!(
        "{}: changed pixels: correct {:.4}%, naive {:.2}%",
        gpu.info.name,
        good * 100.0,
        bad * 100.0
    );
    assert!(good < 0.002, "correct method changed {good}");
    assert!(bad > 0.02, "naive method changed only {bad}");
}
