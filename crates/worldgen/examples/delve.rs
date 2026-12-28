//! Cuts through the deepest caves that a world has, as pictures (SVG), to see
//! whether water has gone the ways that water goes.
//!
//!     cargo run --release -p tc-worldgen --example delve -- OUT_DIR [HOW MANY] [LOOK AT]

use glam::DVec3;
use std::fmt::Write;
use std::sync::Arc;
use tc_worldgen::caves::Cave;
use tc_worldgen::{Planet, gravity};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().cloned().unwrap_or_else(|| ".".into());
    let many: usize = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(4);
    let looks: u64 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(9000);
    let planet = Planet::new(1, 6_371_000.0, 0.0, gravity::EARTH);
    let mut caves: Vec<Arc<Cave>> = Vec::new();
    let mut land = 0;
    let began = std::time::Instant::now();
    for k in 0..looks {
        let y = 1.0 - 2.0 * (k as f64 + 0.5) / looks as f64;
        let t = k as f64 * 2.399_963;
        let r = (1.0 - y * y).sqrt();
        let d = DVec3::new(r * t.cos(), y, r * t.sin());
        if planet.height(d, 5000.0).value < 30.0 {
            continue;
        }
        land += 1;
        caves.extend(planet.cave_in(Planet::cave_square(d)));
    }
    let deep = |c: &Cave| -c.knots.iter().map(|k| k.at.z).fold(0.0, f64::min);
    caves.sort_by(|a, b| deep(b).total_cmp(&deep(a)));
    println!(
        "{} caves in {land} squares, {} deeper than 100 m, {} than 500, {} than 1000; {:.0} s",
        caves.len(),
        caves.iter().filter(|c| deep(c) > 100.0).count(),
        caves.iter().filter(|c| deep(c) > 500.0).count(),
        caves.iter().filter(|c| deep(c) > 1000.0).count(),
        began.elapsed().as_secs_f64()
    );
    for (n, cave) in caves.iter().take(many).enumerate() {
        let d = cave.origin.normalize();
        println!(
            "{n}: {:.0} m deep, {:.0} m long, {} tiles, {} halls, widest {:.0} m, cell {:.2}; at {:.6} {:.6} {:.6}",
            deep(cave),
            cave.length(),
            cave.tiles.len(),
            cave.halls.len(),
            2.0 * cave.halls.iter().map(|h| h.half).fold(0.0, f64::max),
            cave.cell,
            d.x,
            d.y,
            d.z
        );
        std::fs::write(format!("{out}/delve-{n}.svg"), cut(&planet, cave)).expect("written");
    }
}

fn cut(planet: &Planet, cave: &Cave) -> String {
    let all = || cave.knots.iter().map(|k| k.at);
    let of = |f: fn(f64, f64) -> f64, v: fn(DVec3) -> f64, s: f64| all().map(v).fold(s, f);
    // Seen from the side it is widest from.
    let wide = |a: f64| {
        let along = |p: DVec3| p.x * a.cos() + p.y * a.sin();
        let (l, h) = all()
            .map(along)
            .fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(v), h.max(v)));
        h - l
    };
    let a = (0..18)
        .map(|k| f64::from(k) * 0.1745)
        .max_by(|a, b| wide(*a).total_cmp(&wide(*b)))
        .unwrap();
    let along = |p: DVec3| p.x * a.cos() + p.y * a.sin();
    let (l, h) = all()
        .map(along)
        .fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(v), h.max(v)));
    let low = of(f64::min, |p| p.z, 0.0) - 40.0;
    let (l, h) = (l - 120.0, h + 120.0);
    let ground = |x: f64| {
        let p = cave.origin + (cave.ways[0] * a.cos() + cave.ways[1] * a.sin()) * x;
        planet.height(p.normalize(), 8.0).value - cave.base
    };
    let line: Vec<(f64, f64)> = (0..=120)
        .map(|k| {
            let x = l + (h - l) * f64::from(k) / 120.0;
            (x, ground(x))
        })
        .collect();
    let top = line.iter().map(|p| p.1).fold(20.0, f64::max) + 30.0;
    let (w, t) = (h - l, top - low);
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{l:.0} {:.0} {w:.0} {t:.0}\" height=\"1100\" width=\"{:.0}\"><rect x=\"{l}\" y=\"{}\" width=\"{w}\" height=\"{t}\" fill=\"#dfe9f2\"/>",
        -top,
        1100.0 * w / t,
        -top
    );
    // The rock by its layers.
    let mut path = format!("M{l:.0} {:.0}", -low);
    for (x, y) in &line {
        let _ = write!(path, " L{x:.1} {:.1}", -y);
    }
    let _ = write!(path, " L{h:.0} {:.0} Z", -low);
    let _ = write!(
        s,
        "<clipPath id=\"r\"><path d=\"{path}\"/></clipPath><g clip-path=\"url(#r)\">"
    );
    let beds = planet.beds(cave.origin.normalize(), 4.0);
    let mut z = top;
    while z > low {
        let c = beds
            .at(cave.base + z)
            .colour
            .map(|c| (c.powf(0.4545) * 150.0) as u8);
        let _ = write!(
            s,
            "<rect x=\"{l:.0}\" y=\"{:.0}\" width=\"{w:.0}\" height=\"5\" fill=\"rgb({},{},{})\"/>",
            -z, c[0], c[1], c[2]
        );
        z -= 4.0;
    }
    let _ = write!(
        s,
        "</g><line x1=\"{l}\" x2=\"{h}\" y1=\"{0}\" y2=\"{0}\" stroke=\"#58b7ff\" stroke-dasharray=\"8 6\" stroke-width=\"1.5\"/>",
        -cave.table
    );
    for wet in [false, true] {
        for k in cave.knots.iter().skip(1) {
            let b = cave.knots[k.from];
            if wet && k.flow <= 0.0 {
                continue;
            }
            let (thick, colour) = if wet {
                (1.6f64.max(t / 900.0), "#49a8ff")
            } else {
                ((2.0 * k.half).max(t / 330.0), "#f6ead2")
            };
            let lift = if wet { 0.0 } else { 0.4 * k.high.min(6.0) };
            let _ = write!(
                s,
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{colour}\" stroke-width=\"{thick:.1}\" stroke-linecap=\"round\"/>",
                along(b.at),
                -b.at.z - lift,
                along(k.at),
                -k.at.z - lift
            );
        }
        for r in &cave.halls {
            let x = along(r.at);
            if !wet {
                let _ = write!(
                    s,
                    "<path d=\"M{:.1} {:.1} A{:.1} {:.1} 0 0 1 {:.1} {:.1} Z\" fill=\"#f6ead2\"/>",
                    x - r.half,
                    -r.at.z,
                    r.half,
                    r.high,
                    x + r.half,
                    -r.at.z
                );
            } else if r.lake > 0.0 {
                let _ = write!(
                    s,
                    "<path d=\"M{:.1} {:.1} A{:.1} {:.1} 0 0 0 {:.1} {:.1} Z\" fill=\"#2f86e0\"/>",
                    x - 0.86 * r.half,
                    -r.at.z,
                    0.86 * r.half,
                    r.lake.max(3.0),
                    x + 0.86 * r.half,
                    -r.at.z
                );
            }
        }
    }
    let mut z = 0.0;
    while z > low {
        let _ = write!(
            s,
            "<text x=\"{:.0}\" y=\"{:.0}\" font-family=\"sans-serif\" font-size=\"{:.0}\" fill=\"#fff\">{:.0} m</text>",
            h - 0.09 * t,
            -z,
            t / 55.0,
            -z
        );
        z -= if t > 700.0 { 100.0 } else { 50.0 };
    }
    s.push_str("</svg>");
    s
}
