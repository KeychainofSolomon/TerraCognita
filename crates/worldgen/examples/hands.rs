//! Draws the hands of the one who looks, with each weapon:
//! `cargo run --release -p tc-worldgen --example hands -- out.ppm [lizard]`,
//! or one weapon through a whole blow: `hands -- out.ppm axe over`.

use glam::{Vec2, Vec3};
use tc_worldgen::beast::acts::Kind;
use tc_worldgen::beast::{Beast, EYES, Skin};
use tc_worldgen::gravity::Pull;
use tc_worldgen::lives::arms::Arm;
use tc_worldgen::lives::fight::{Fighter, Way};
use tc_worldgen::lives::table::Creature;

const CELL: (usize, usize) = (480, 300);

/// As seen from the eyes, 70 degrees high.
fn draw(all: &mut [Vec3], wide: usize, (x0, y0): (usize, usize), f: &Fighter, skin: &Skin) {
    let b = Beast::hands(f);
    let (w, h) = CELL;
    let tall = h as f32 / 2.0 / 35f32.to_radians().tan();
    let eyes = EYES * f.size() as f32;
    let mut depth = vec![f32::MAX; w * h];
    let light = Vec3::new(-0.35, 0.80, 0.35).normalize();
    for (face, t) in b.triangles.chunks_exact(3).enumerate() {
        let k = [0, 1, 2].map(|i| b.corners[t[i] as usize].at - eyes);
        if k.iter().any(|p| p.x < 0.03) {
            continue;
        }
        let p = k.map(|p| {
            Vec3::new(
                w as f32 / 2.0 + p.z / p.x * tall,
                h as f32 / 2.0 - p.y / p.x * tall,
                1.0 / p.x,
            )
        });
        let n = (k[1] - k[0]).cross(k[2] - k[0]).normalize_or_zero();
        let n = if n.dot(k[0]) > 0.0 { -n } else { n };
        let lit = 0.50 + 0.16 * n.y + 0.72 * n.dot(light).max(0.0);
        let area = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate());
        if area.abs() < 1e-6 {
            continue;
        }
        let min = p[0].min(p[1]).min(p[2]).max(Vec3::ZERO);
        let max = p[0].max(p[1]).max(p[2]);
        for y in min.y as usize..=(max.y.max(0.0) as usize).min(h - 1) {
            for x in min.x as usize..=(max.x.max(0.0) as usize).min(w - 1) {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let a = (p[1].truncate() - at).perp_dot(p[2].truncate() - at) / area;
                let b = (p[2].truncate() - at).perp_dot(p[0].truncate() - at) / area;
                let c = 1.0 - a - b;
                if a < 0.0 || b < 0.0 || c < 0.0 {
                    continue;
                }
                let far = 1.0 / (p[0].z * a + p[1].z * b + p[2].z * c);
                if far >= depth[y * w + x] {
                    continue;
                }
                depth[y * w + x] = far;
                let q = skin.at[face];
                let q = (q[0] * a * p[0].z + q[1] * b * p[1].z + q[2] * c * p[2].z) * far;
                let q = q.as_uvec2().min(glam::UVec2::splat(skin.side as u32 - 1));
                let ink = skin.dots[q.y as usize * skin.side + q.x as usize];
                all[(y0 + y) * wide + x0 + x] = ink * lit * 2.2;
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let asked = |what: &str| args.iter().any(|a| a == what);
    let who = if asked("lizard") {
        Creature::Beast(Kind::LizardMan)
    } else {
        Creature::Human
    };
    let one = Arm::ALL
        .into_iter()
        .find(|a| asked(&format!("{a:?}").to_lowercase()));
    let way = Way::ALL
        .into_iter()
        .find(|a| asked(&format!("{a:?}").to_lowercase()))
        .unwrap_or(Way::Over);
    let mut shown = Vec::new();
    if let Some(arm) = one {
        let mut f = Fighter::new(who, arm, Pull::EARTH);
        let skin = Beast::hands_skin(&f);
        shown.push((f, skin.clone()));
        f.draw(way);
        let full = f.draws();
        for _ in 0..3 {
            f.step(full / 3.0);
            shown.push((f, skin.clone()));
        }
        f.release();
        let whole = f.deals(way).2;
        for _ in 0..5 {
            f.step(whole / 5.5);
            shown.push((f, skin.clone()));
        }
        f.step(0.4);
        shown.push((f, skin.clone()));
        let mut g = Fighter::new(who, arm, Pull::EARTH);
        g.guard(way);
        g.step(0.3);
        shown.push((g, skin.clone()));
    } else {
        for arm in Arm::ALL {
            let f = Fighter::new(who, arm, Pull::EARTH);
            shown.push((f, Beast::hands_skin(&f)));
        }
    }
    let columns = 4;
    let (wide, tall) = (CELL.0 * columns, CELL.1 * shown.len().div_ceil(columns));
    let mut all = vec![Vec3::new(0.17, 0.20, 0.21); wide * tall];
    for (n, (f, skin)) in shown.iter().enumerate() {
        draw(
            &mut all,
            wide,
            (n % columns * CELL.0, n / columns * CELL.1),
            f,
            skin,
        );
    }
    let mut out = format!("P6 {wide} {tall} 255\n").into_bytes();
    for v in all {
        let v = v.clamp(Vec3::ZERO, Vec3::ONE);
        out.extend(v.to_array().map(|v| (v.powf(1.0 / 2.2) * 255.0) as u8));
    }
    std::fs::write(&args[1], out).expect("the picture can be written");
}
