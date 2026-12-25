//! Draws the surfaces of sea life side by side, lit from the left, for
//! judging them: `cargo run --release --example skins -- skins.ppm`.

use tc_worldgen::sea::skins::{SIDE, textures};

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "skins.ppm".into());
    let all = textures();
    let n = SIDE as usize;
    let (zoom, across) = (2, 6);
    let (w, h) = (across * n * zoom, all.len().div_ceil(across) * n * zoom);
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            let k = y / (n * zoom) * across + x / (n * zoom);
            let at = ((h - 1 - y) / zoom % n * n + x / zoom % n) * 4;
            let c = all.get(k).map_or(0.0, |t| {
                let p = &t[0][at..at + 4];
                if p[3] < 90 {
                    return 0.0;
                }
                let v = |i: usize| f32::from(p[i]) / 255.0;
                let lit = 1.0 - 1.6 * (v(1) - 0.5) + 1.2 * (v(2) - 0.5);
                (v(0) * lit).clamp(0.0, 1.0)
            });
            let c = (c.powf(0.8) * 255.0) as u8;
            out.extend([c, c, c]);
        }
    }
    std::fs::write(&file, out).expect("the picture can be written");
}
