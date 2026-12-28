//! How much of the ground woods hide, against how much of it their cover takes:
//! what the ground beyond the last tree is painted with (`wood_hides` in
//! planet.wgsl). `cargo run --release -p tc-worldgen --example canopy`

use glam::DVec3;
use tc_worldgen::flora::Stand;
use tc_worldgen::ground::LAYERS;
use tc_worldgen::{PatchData, PatchId, Planet};

fn main() {
    let planet = Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    let level = tc_worldgen::flora::cell_level(planet.radius) - 6;
    let wide = std::f64::consts::FRAC_PI_2 * planet.radius / (1u64 << level) as f64;
    // By tenths of the cover: how many, how much hidden, mean height over width,
    // the tint of leaves, the share of spires.
    let mut sums = [[0.0f64; 8]; 11];
    for k in 0..6000u32 {
        let y = 0.9 - 1.8 * f64::from(k) / 6000.0;
        let (a, r) = (2.399_963 * f64::from(k), (1.0 - y * y).sqrt());
        let d = DVec3::new(r * a.sin(), y, r * a.cos());
        if planet.height(d, 400.0).value < 5.0 {
            continue;
        }
        let p = PatchData::generate(&planet, PatchId::containing(d, level));
        let up = d.normalize();
        let amount = |q: &tc_worldgen::SurfacePoint| {
            let c = tc_worldgen::biome::Climate {
                warmth: q.climate[0] - q.height.max(0.0) * planet.pull().cools() as f32,
                rain: q.climate[1],
                strange: q.climate[2],
                crystal: q.climate[3],
                pocket: q.climate[4],
                kind: q.climate[5],
            };
            let steep = 1.0 - glam::Vec3::from(q.normal).dot(up.as_vec3());
            let all = tc_worldgen::ground::amounts(c, q.height, steep);
            LAYERS
                .iter()
                .zip(all)
                .filter(|(l, _)| matches!(l.stand, Stand::Trees | Stand::Shore | Stand::Caps))
                .map(|(_, a)| f64::from(a))
                .sum::<f64>()
        };
        let share = p.points.iter().map(amount).sum::<f64>() / p.points.len() as f64;
        let of: Vec<_> = p.wood.iter().filter(|c| c.step == 1).collect();
        let hidden = |c: &&tc_worldgen::flora::Clump| {
            std::f64::consts::PI * f64::from(c.reach).powi(2) / (wide * wide)
        };
        let s = &mut sums[((share * 10.0) as usize).min(10)];
        s[0] += 1.0;
        s[7] += share;
        for c in &of {
            let h = hidden(c);
            s[1] += h;
            s[2] += h * f64::from(c.height) / f64::from(c.reach / 2.0);
            for i in 0..3 {
                s[3 + i] += h * f64::from(c.leaves[i]);
            }
            s[6] += h * f64::from(u8::from(c.spires));
        }
    }
    println!("cover  places  hides  height/reach  leaves             spires");
    for s in sums.iter().filter(|s| s[0] > 0.0) {
        let n = s[1].max(1.0e-9);
        println!(
            "{:.2}  {:6}   {:.3}   {:5.2}     {:.2} {:.2} {:.2}   {:.2}",
            s[7] / s[0],
            s[0],
            s[1] / s[0],
            s[2] / n,
            s[3] / n,
            s[4] / n,
            s[5] / n,
            s[6] / n
        );
    }
}
