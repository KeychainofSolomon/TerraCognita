//! A nest and the pair that lives there, over some seconds, without a graphics card:
//! `cargo run --release -p tc-worldgen --example nests -- out.ppm roc 8 1.0`
//! which bird (gull, eagle, kestrel, goose, mallard, roc), how many seconds before its
//! mate leaves the first picture is, and how many from one to the next.

use glam::{DVec3, Vec2, Vec3};
use tc_worldgen::Planet;
use tc_worldgen::beast::{Beast, Shape, Skin};
use tc_worldgen::lives::table::Bird;
use tc_worldgen::tenants::{Fowl, Nest, Now, Shown, Wardrobe};

const CELL: usize = 300;
const COLUMNS: usize = 5;
const ROWS: usize = 4;

fn main() {
    let word = |n: usize| std::env::args().nth(n);
    let file = word(1).unwrap_or_else(|| "nests.ppm".into());
    let name = word(2).unwrap_or_else(|| "roc".into());
    let before: f64 = word(3).and_then(|w| w.parse().ok()).unwrap_or(1.0);
    let step: f64 = word(4).and_then(|w| w.parse().ok()).unwrap_or(0.5);
    let wanted = match name.as_str() {
        "gull" => Fowl::Bird(Bird::Gull),
        "eagle" => Fowl::Bird(Bird::Eagle),
        "kestrel" => Fowl::Bird(Bird::Kestrel),
        "goose" => Fowl::Bird(Bird::Goose),
        "mallard" => Fowl::Bird(Bird::Mallard),
        _ => Fowl::Roc,
    };
    let planet = Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    let pull = planet.pull();
    let mut nest = find(&planet, wanted).expect("a nest of that bird");
    let skin = match wanted {
        Fowl::Bird(b) => Beast::fowl_skin(b, true, pull),
        Fowl::Roc => Shape::Roc.painted(&Shape::Roc.grown(true, pull)),
    };
    let mut wear = Wardrobe::new(pull);
    let far = nest.foot * (1.0 + 2000.0 / planet.radius);
    let now = |at: f64| Now {
        at,
        hour: 12.0,
        warmer: 0.0,
        season: 6.0,
        year: 0.5,
        rain: 0.0,
        wind: 3.0,
        eye: far,
        walks: None,
    };
    // Up to where the mate leaves; then once more, and pictures.
    let mut at = 500.0;
    let mut was = 1;
    while at < 3000.0 && !wanted.swims() {
        nest.live(&planet, &mut wear, &now(at));
        let aloft = nest.aloft();
        if was == 0 && aloft > 0 {
            break;
        }
        was = aloft;
        at += 0.05;
    }
    let leaves = at;
    let mut nest = find(&planet, wanted).expect("the same");
    let mut at = 500.0;
    let (wide, tall) = (CELL * COLUMNS, CELL * ROWS);
    let mut all = vec![Vec3::new(0.24, 0.29, 0.33); wide * tall];
    for n in 0..COLUMNS * ROWS {
        let to = leaves - before + step * n as f64;
        while at < to {
            nest.live(&planet, &mut wear, &now(at));
            at += 0.05;
        }
        nest.live(&planet, &mut wear, &now(to));
        let mut pair: Vec<Shown> = Vec::new();
        nest.shows(&mut wear, &now(to), &|_| true, &mut |s| pair.push(s));
        let corner = (n % COLUMNS * CELL, n / COLUMNS * CELL);
        // The mate in the middle, from the side and a little above; as large as it is.
        let mate = pair.last().expect("a pair");
        let up = nest.foot.normalize().as_vec3();
        let side = up.any_orthonormal_vector();
        let side = (side * 0.8 + up.cross(side) * 0.6).normalize();
        let width = (2.6 * wanted.span()) as f32;
        let mut depth = vec![f32::MIN; CELL * CELL];
        for s in &pair {
            let off = (s.at - mate.at).as_vec3();
            draw(
                &mut all,
                wide,
                corner,
                s,
                off,
                &skin,
                (up, side),
                width,
                &mut depth,
            );
        }
        let high = mate.at.length() - nest.foot.length();
        println!(
            "{:>2}: {:+.1} s, {high:+.1} m over the nest, {:.1} m off",
            n,
            to - leaves,
            mate.at.distance(nest.foot)
        );
    }
    let mut out = format!("P6 {wide} {tall} 255\n").into_bytes();
    for v in all {
        let v = v.clamp(Vec3::ZERO, Vec3::ONE);
        out.extend(v.to_array().map(|v| (v.powf(1.0 / 2.2) * 255.0) as u8));
    }
    std::fs::write(&file, out).expect("the picture can be written");
}

fn find(planet: &Planet, of: Fowl) -> Option<Nest> {
    (0..60_000u32).find_map(|k| {
        let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 60_000.0;
        let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
        let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
        let high = planet.unwatered(to, 400.0).value;
        if of == Fowl::Roc {
            if high < tc_worldgen::walls::lair::HIGH {
                return None;
            }
            let lair = *planet.lairs_near(to, 900.0).first()?;
            return planet.nests_near(lair, 6.0, &|_| false).into_iter().next();
        }
        if high < -60.0 {
            return None;
        }
        (planet.nests_near(to, 160.0, &|_| false).into_iter()).find(|n| n.of == of)
    })
}

#[allow(clippy::too_many_arguments)]
fn draw(
    all: &mut [Vec3],
    wide: usize,
    (x0, y0): (usize, usize),
    s: &Shown,
    off: Vec3,
    skin: &Skin,
    (up, side): (Vec3, Vec3),
    width: f32,
    depth: &mut [f32],
) {
    let back = side.cross(up);
    let (sin, cos) = 0.20f32.sin_cos();
    let see = |p: Vec3| {
        Vec3::new(
            p.dot(side),
            p.dot(up) * cos - p.dot(back) * sin,
            p.dot(up) * sin + p.dot(back) * cos,
        )
    };
    let scale = CELL as f32 / width;
    let light = (up * 0.8 + side * -0.4 + back * 0.4).normalize();
    for (face, t) in s.faces.chunks_exact(3).enumerate() {
        let k = [0, 1, 2].map(|i| off + s.turn * Vec3::from(t[i]));
        let p = k.map(|q| {
            let q = see(q) * scale;
            Vec3::new(CELL as f32 * 0.5 + q.x, CELL as f32 * 0.5 - q.y, q.z)
        });
        let n = (k[1] - k[0]).cross(k[2] - k[0]).normalize_or_zero();
        let n = if see(n).z < 0.0 { -n } else { n };
        let lit = 0.46 + 0.14 * n.dot(up) + 0.72 * n.dot(light).max(0.0);
        let area = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate());
        if area.abs() < 1e-6 {
            continue;
        }
        let min = p[0].min(p[1]).min(p[2]).max(Vec3::ZERO);
        let max = p[0].max(p[1]).max(p[2]);
        for y in min.y as usize..=(max.y.max(0.0) as usize).min(CELL - 1) {
            for x in min.x as usize..=(max.x.max(0.0) as usize).min(CELL - 1) {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let a = (p[1].truncate() - at).perp_dot(p[2].truncate() - at) / area;
                let b = (p[2].truncate() - at).perp_dot(p[0].truncate() - at) / area;
                let c = 1.0 - a - b;
                let z = p[0].z * a + p[1].z * b + p[2].z * c;
                if a < 0.0 || b < 0.0 || c < 0.0 || z <= depth[y * CELL + x] {
                    continue;
                }
                depth[y * CELL + x] = z;
                let q = skin.at[face];
                let q = (q[0] * a + q[1] * b + q[2] * c).as_uvec2();
                let q = q.min(glam::UVec2::splat(skin.side as u32 - 1));
                let ink = skin.dots[q.y as usize * skin.side + q.x as usize];
                all[(y0 + y) * wide + x0 + x] = ink * lit * 2.9;
            }
        }
    }
}
