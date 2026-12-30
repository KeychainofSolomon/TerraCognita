//! The tectonics report and maps from the command line:
//! `cargo run --release -p tc-worldgen --example tectonics -- <seed> <folder>`,
//! and with `<north> <east> <km>` behind it one stretch of land, from above and
//! in the round.

use std::path::Path;
use tc_worldgen::tectonics::{
    Map, Report, View, direction, in_the_round, on_sheet, picture_of, sheet_of_coasts,
};

fn save(file: &Path, wide: usize, picture: &[[u8; 3]]) {
    let out = std::fs::File::create(file).expect("the picture could be made");
    let mut png = png::Encoder::new(
        std::io::BufWriter::new(out),
        wide as u32,
        (picture.len() / wide) as u32,
    );
    png.set_color(png::ColorType::Rgb);
    let mut writer = png.write_header().expect("a png begins");
    writer
        .write_image_data(picture.as_flattened())
        .expect("a png is written");
}

fn main() {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>().into_iter();
    let seed = args.next().and_then(|s| s.parse().ok()).unwrap_or(7);
    let folder = std::path::PathBuf::from(args.next().unwrap_or_else(|| "tectonics".into()));
    std::fs::create_dir_all(&folder).expect("a folder");
    tc_worldgen::rivers::keep_in(folder.join("kept"));
    let from = std::time::Instant::now();
    let planet = tc_worldgen::Planet::new(seed, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    println!("world {seed} made in {:.1} s", from.elapsed().as_secs_f64());
    // `<north> <east> <km>`: the land about a place, and nothing more.
    let place: Vec<f64> = args
        .as_slice()
        .iter()
        .filter_map(|a| a.parse().ok())
        .collect();
    // (Or the direction from the planet's middle, as code has it.)
    let place = match place[..] {
        [x, y, z, km] => {
            let (across, down) = on_sheet(glam::DVec3::new(x, y, z).normalize());
            vec![90.0 - 180.0 * down, 360.0 * across - 180.0, km]
        }
        _ => place,
    };
    if let [north, east, across] = place[..] {
        let at = direction((east + 180.0) / 360.0, 0.5 - north / 180.0);
        let near = Map::about(&planet, at, across * 1000.0, 700).expect("it has plates");
        for (k, view) in [View::Land, View::Plates].into_iter().enumerate() {
            let name = format!("{seed}-near-{north}-{east}-{k}.png");
            save(&folder.join(name), near.wide, &near.picture(view));
        }
        let round = in_the_round(&planet, at, across * 1000.0, 24.0, 1200);
        save(
            &folder.join(format!("{seed}-round-{north:.1}-{east:.1}-{across:.0}.png")),
            1200,
            &round,
        );
        return;
    }
    let report = Report::of(&planet).expect("it has plates");
    println!("{}", report.text());
    let map = Map::of(&planet, 1600).expect("it has plates");
    for (k, view) in View::ALL.into_iter().enumerate() {
        save(
            &folder.join(format!("{seed}-{k}.png")),
            map.wide,
            &map.picture(view),
        );
    }
    let (wide, coasts) = sheet_of_coasts(&planet, &report.coasts).expect("it has coasts");
    save(&folder.join(format!("{seed}-coasts.png")), wide, &coasts);
    if args.next().is_some() {
        let history = planet.plates().expect("it has plates").history();
        for (k, then) in history.pictures.iter().enumerate() {
            save(
                &folder.join(format!("{seed}-then-{k:02}.png")),
                800,
                &picture_of(then, 800),
            );
        }
    }
    println!("all done in {:.1} s", from.elapsed().as_secs_f64());
}
