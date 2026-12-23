//! Writes the pictures of bark, side by side and repeated once each way, as
//! a plain picture file: `cargo run --example barks -- barks.ppm`.

use std::io::Write;
use tc_worldgen::bark;

fn main() -> std::io::Result<()> {
    let to = std::env::args().nth(1).unwrap_or("barks.ppm".into());
    let n = bark::SIDE as usize;
    let all = bark::textures();
    let mut out = std::fs::File::create(to)?;
    writeln!(out, "P6 {} {} 255", n * 6, n * 2)?;
    for y in 0..n * 2 {
        for x in 0..n * 6 {
            let picture = &all[x / (n * 2)][0];
            let at = (y % n * n + x % n) * 4;
            out.write_all(&[picture[at]; 3])?;
        }
    }
    Ok(())
}
