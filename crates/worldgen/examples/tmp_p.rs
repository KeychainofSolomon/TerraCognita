use glam::DVec3;
use std::time::Instant;
use tc_worldgen::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    rivers::keep_in(a[1].clone().into());
    let p = Planet::new(1, 6_371_000.0, 0.0, 9.80665);
    p.rivers();
    let mut land = vec![];
    for k in 0..4000 {
        let y = 1.0 - 2.0 * (k as f64 + 0.5) / 4000.0;
        let r = (1.0 - y * y).sqrt();
        let t = 2.399963 * k as f64;
        let d = DVec3::new(r * t.cos(), y, r * t.sin());
        let h = p.unwatered(d, 2000.0).value;
        if h > 300.0 {
            land.push(d)
        }
    }
    for l in [8u8, 10, 14, 17] {
        let mut v = vec![];
        for d in land.iter().step_by(land.len() / 250) {
            let id = PatchId::containing(*d, l);
            std::hint::black_box(PatchData::generate(&p, id));
            let mut b = 9e9f64;
            for _ in 0..2 {
                let q = p.clone();
                let t = Instant::now();
                std::hint::black_box(PatchData::generate(&q, id));
                b = b.min(t.elapsed().as_secs_f64() * 1000.0);
            }
            v.push(b);
        }
        v.sort_by(f64::total_cmp);
        println!(
            "level {l}: middling {:.2} ms, mean {:.2}, nine in ten under {:.2}",
            v[v.len() / 2],
            v.iter().sum::<f64>() / v.len() as f64,
            v[v.len() * 9 / 10]
        );
    }
}
