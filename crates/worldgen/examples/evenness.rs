//! How uneven the ground is, at each size: for woods, grassland and mountains.
//!
//!   cargo run --release -p tc-worldgen --example evenness

use glam::DVec3;
use tc_worldgen::Planet;

fn main() {
    tc_worldgen::rivers::keep_in(std::env::temp_dir().join("terracognita-rivers"));
    let planet = Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    let (mut all, mut n): (Vec<(f64, Vec<f64>)>, u32) = (Vec::new(), 0);
    while all.len() < 160 && n < 60_000 {
        n += 1;
        let k = f64::from(n);
        let y = 0.9 - 1.8 * (k * 0.754_877_666).fract();
        let (a, r) = (2.399_963 * k, (1.0 - y * y).sqrt());
        let d = DVec3::new(r * a.sin(), y, r * a.cos());
        let h = planet.height(d, 200.0);
        if h.value < 8.0 {
            continue;
        }
        let c = tc_worldgen::biome::climate(d.as_vec3(), h.value as f32, planet.pull());
        // Where woods can stand.
        if c.rain < 0.45 || c.warmth < 0.0 || c.strange > 0.5 {
            continue;
        }
        let e = d.any_orthonormal_vector();
        let f = d.cross(e);
        let at = |x: f64, z: f64| {
            let p = (d + (e * x + f * z) / planet.radius).normalize();
            planet.height(p, 0.5).value
        };
        // The typical unevenness at a size: how far the middle of a stretch
        // stands off the straight line between its ends.
        let sizes = [4.0, 12.0, 40.0, 120.0, 400.0, 1200.0];
        let off: Vec<f64> = sizes
            .iter()
            .map(|s| {
                let mut sum = 0.0;
                for t in 0..24 {
                    let turn = 2.399 * f64::from(t);
                    let (x, z) = (
                        turn.cos() * 9.0 * f64::from(t),
                        turn.sin() * 9.0 * f64::from(t),
                    );
                    let (dx, dz) = (turn.sin() * 0.5 * s, turn.cos() * 0.5 * s);
                    let mid = at(x, z);
                    sum += (mid - 0.5 * (at(x - dx, z - dz) + at(x + dx, z + dz))).powi(2);
                }
                (sum / 24.0).sqrt()
            })
            .collect();
        // And what one sees from where one stands: the rise within 150 m.
        let ring: Vec<f64> = (0..60)
            .map(|t| {
                let turn = 2.399 * f64::from(t);
                let out = 150.0 * (f64::from(t) / 60.0).sqrt();
                at(turn.cos() * out, turn.sin() * out)
            })
            .collect();
        let (lo, hi) = ring
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
        all.push((hi - lo, off));
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    println!("{} places where woods can stand", all.len());
    let pick = |q: f64| ((all.len() - 1) as f64 * q) as usize;
    println!(
        "rise within 150 m:   10% {:.1}  half {:.1}  90% {:.1} m",
        all[pick(0.1)].0,
        all[pick(0.5)].0,
        all[pick(0.9)].0
    );
    println!("off the straight line, metres, at stretches of 4, 12, 40, 120, 400, 1200 m");
    for q in [0.1, 0.5, 0.9] {
        let mut line = String::new();
        for k in 0..6 {
            let mut v: Vec<f64> = all.iter().map(|a| a.1[k]).collect();
            v.sort_by(f64::total_cmp);
            line += &format!("{:8.2}", v[pick(q)]);
        }
        println!("  {:3.0}% {line}", q * 100.0);
    }
}
