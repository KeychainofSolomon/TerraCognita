//! Measures what lava costs on this machine, on its processor: the cells
//! that carry it at any distance, and the pieces that carry it close by.
//! Nothing is drawn.

use std::time::Instant;
use tc_worldgen::flowing::{Body, Matter};
use tc_worldgen::gravity::Pull;
use tc_worldgen::pieces::Pieces;

/// How many pieces each trial steps.
const COUNTS: [usize; 5] = [10_000, 50_000, 200_000, 500_000, 1_000_000];
/// Metres: the size of a piece, and how deep the sheet of lava lies.
const PIECE: f32 = 0.1;
const DEEP: f32 = 0.3;
/// Milliseconds: one picture at sixty a second.
const PICTURE: f64 = 16.667;

/// Sloping ground with humps, for the pieces to run over.
fn ground(x: f32, y: f32) -> (f32, [f32; 2]) {
    let (a, b) = ((x * 0.21).sin(), (y * 0.17).cos());
    (
        50.0 - 0.08 * y + 0.4 * a * b,
        [
            0.4 * 0.21 * (x * 0.21).cos() * b,
            -0.08 - 0.4 * 0.17 * a * (y * 0.17).sin(),
        ],
    )
}

/// A sheet of so many pieces of runny lava, as wide as it is long.
fn sheet(count: usize) -> Pieces {
    let mut pieces = Pieces::new(Matter::lava(50.0), PIECE);
    let layers = (DEEP / PIECE).round() as usize;
    let side = ((count / layers) as f32).sqrt().ceil() as usize;
    'all: for layer in 0..layers {
        let shift = 0.37 * PIECE * layer as f32;
        for j in 0..side {
            for i in 0..side {
                if pieces.len() == count {
                    break 'all;
                }
                pieces.pour(i as f32 * PIECE + shift, j as f32 * PIECE + 0.5 * shift);
            }
        }
    }
    pieces
}

/// Milliseconds a step of the pieces takes, on so many threads.
fn step_of(pieces: &mut Pieces, threads: usize) -> f64 {
    for _ in 0..3 {
        pieces.step(0.05, Pull::EARTH, &ground, threads);
    }
    let began = Instant::now();
    let mut steps = 0;
    while steps < 40 && (steps < 4 || began.elapsed().as_secs_f64() < 1.5) {
        pieces.step(0.05, Pull::EARTH, &ground, threads);
        steps += 1;
    }
    began.elapsed().as_secs_f64() * 1000.0 / f64::from(steps)
}

/// Runs every trial and gives the result as text.
pub fn report() -> String {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut text = String::new();
    text += "TerraCognita: what lava costs on this machine\n";
    text += "=============================================\n\n";
    text += &format!("Threads of the processor: {threads}\n");
    text += "Nothing is drawn in this test. The graphics card is not used.\n\n";

    text += "1. Cells: lava at any distance\n";
    text += "------------------------------\n";
    let side = 256;
    let mut body = Body::new(side, 40.0, Matter::lava(50.0), |x, y| {
        2000.0 - 3.0 * y as f64 + 20.0 * ((x as f64 * 0.3).sin() * (y as f64 * 0.2).cos())
    });
    let vent = body.cell(side / 2, 20);
    for _ in 0..2000 {
        body.pour(vent, 600.0);
        body.step(10.0, Pull::EARTH);
    }
    let began = Instant::now();
    for _ in 0..500 {
        body.pour(vent, 600.0);
        body.step(10.0, Pull::EARTH);
    }
    let cells = began.elapsed().as_secs_f64() * 1000.0 / 500.0;
    let covered = (0..side * side).filter(|&c| body.lies(c) > 0.05).count();
    text += &format!(
        "One eruption, {} cells of 40 m, lava on {covered} of them.\n",
        side * side
    );
    text += &format!("A step of ten seconds of the world takes {cells:.3} ms on one thread.\n");
    text += &format!(
        "So one thread works a day of an eruption through in {:.1} s.\n\n",
        cells * 8640.0 / 1000.0
    );

    text += "2. Pieces: lava close by\n";
    text += "------------------------\n";
    text += &format!(
        "Pieces of {:.0} cm in a sheet {:.0} cm deep. A picture at 60 a second lasts {PICTURE:.1} ms.\n\n",
        PIECE * 100.0,
        DEEP * 100.0
    );
    text +=
        "   pieces   sheet covers   all threads   one thread   steps a second   in one picture?\n";
    let mut best = 0.0f64;
    for count in COUNTS {
        let mut pieces = sheet(count);
        let all = step_of(&mut pieces, threads);
        let one = if count <= 200_000 {
            format!("{:9.2} ms", step_of(&mut pieces, 1))
        } else {
            "           -".to_string()
        };
        let area = count as f32 / (DEEP / PIECE) * PIECE * PIECE;
        best = best.max(count as f64 / all);
        text += &format!(
            "{count:9}   {area:9.0} m2   {all:8.2} ms   {one}   {:14.1}   {}\n",
            1000.0 / all,
            if all <= PICTURE { "yes" } else { "no" }
        );
    }
    text += &format!(
        "\nAt its best this machine steps {:.0} pieces in a millisecond,\n",
        best
    );
    text += &format!(
        "which is {:.0} pieces in the time of one picture, on the processor alone.\n",
        best * PICTURE
    );
    text += &format!(
        "Lava is slow. Stepped ten times a second and not for every picture: {:.0} pieces.\n",
        best * 100.0
    );
    text += "Reckoned as needed within 150 m when everything there is molten: 1,700,000.\n";
    text += "Usually far fewer are live, since lava that has set is no longer a piece.\n";
    text
}
