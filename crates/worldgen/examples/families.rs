//! A trial: the kinds of the table taken as families. Each family is the
//! kinds of one build; a member of it is two of those crossed, with every
//! measure a little off. `cargo run --release --example families -- sheet.ppm`.
//!
//! Nothing in the world uses this. It is here to be looked at.

use glam::Vec3;
use tc_worldgen::sea::body::{Body, grow};
use tc_worldgen::sea::dwellers::{Dweller, Form, kinds};
use tc_worldgen::sea::medusa::Plan;

const BOX: usize = 220;
const ACROSS: usize = 10;
/// Members drawn of each family.
const EACH: usize = 20;

struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    /// A share to multiply by: within `by` of one, either way.
    fn near(&mut self, by: f32) -> f32 {
        (1.0 + by).powf(2.0 * self.roll() - 1.0)
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn count(a: u8, b: u8, t: f32, dice: &mut Dice, by: f32) -> u8 {
    (mix(f32::from(a), f32::from(b), t) * dice.near(by))
        .round()
        .clamp(0.0, 250.0) as u8
}

/// A colour between two, turned a little.
fn colour(a: [f32; 3], b: [f32; 3], t: f32, dice: &mut Dice) -> [f32; 3] {
    let turn = [dice.near(0.35), dice.near(0.35), dice.near(0.35)];
    [0, 1, 2].map(|k| (mix(a[k], b[k], t) * turn[k]).clamp(0.01, 0.95))
}

/// A member of a family: two of its kinds crossed, and every measure off
/// by up to a third or so.
fn member(of: &[&Dweller], dice: &mut Dice) -> Dweller {
    let a = of[(dice.roll() * of.len() as f32) as usize % of.len()];
    let b = of[(dice.roll() * of.len() as f32) as usize % of.len()];
    let t = dice.roll();
    let mut d = *a;
    d.tallest = mix(a.tallest, b.tallest, t) * dice.near(0.4);
    d.many = count(a.many, b.many, t, dice, 0.5).max(1);
    d.wide = mix(a.wide, b.wide, t) * dice.near(0.4);
    d.thick = mix(a.thick, b.thick, t) * dice.near(0.4);
    for k in 0..3 {
        d.colours[k] = colour(a.colours[k], b.colours[k], t, dice);
    }
    d.tip = colour(a.tip, b.tip, t, dice);
    if dice.roll() < 0.5 {
        (d.skin, d.traits) = (b.skin, b.traits);
    }
    if dice.roll() < 0.5 {
        (d.frill, d.frill_traits) = (b.frill, b.frill_traits);
    }
    if dice.roll() < 0.3 {
        d.glow = b.glow;
    }
    if let (Some(x), Some(y)) = (a.medusa, b.medusa) {
        let mut m = x;
        m.across = mix(x.across, y.across, t) * dice.near(0.4);
        m.fine = (mix(x.fine, y.fine, t) * dice.near(0.5)).clamp(0.1, 2.5);
        m.flare = (mix(x.flare, y.flare, t) + 0.3 * (dice.roll() - 0.5)).clamp(0.0, 1.0);
        m.crown = (mix(x.crown, y.crown, t) + 0.3 * (dice.roll() - 0.6)).clamp(0.0, 0.8);
        m.lobes = count(x.lobes, y.lobes, t, dice, 0.4);
        m.cut = (mix(x.cut, y.cut, t) * dice.near(0.6)).clamp(0.0, 0.6);
        m.tiers = count(x.tiers, y.tiers, t, dice, 0.4).clamp(1, 4);
        m.tentacles = count(x.tentacles, y.tentacles, t, dice, 0.5);
        if dice.roll() < 0.5 {
            m.seat = y.seat;
        }
        m.long = mix(x.long, y.long, t) * dice.near(0.6);
        m.arms = count(x.arms, y.arms, t, dice, 0.3);
        m.arm_long = mix(x.arm_long, y.arm_long, t) * dice.near(0.6);
        m.arm_wide = mix(x.arm_wide, y.arm_wide, t) * dice.near(0.4);
        d.medusa = Some(m);
    }
    d
}

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "families.ppm".into());
    let bells = |d: &&Dweller| {
        d.medusa
            .is_some_and(|m| matches!(m.plan, Plan::Bell | Plan::Box))
    };
    let families: [(&str, Vec<&Dweller>); 3] = [
        ("jellyfish", kinds().iter().filter(bells).collect()),
        (
            "clams",
            kinds().iter().filter(|d| d.form == Form::Clam).collect(),
        ),
        (
            "anemones",
            kinds().iter().filter(|d| d.form == Form::Anemone).collect(),
        ),
    ];
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    let mut bodies: Vec<Body> = Vec::new();
    for (name, of) in &families {
        println!(
            "{name}: {} kinds of the table, {EACH} members drawn",
            of.len()
        );
        for k in 0..EACH {
            let d = member(of, &mut dice);
            bodies.push(grow(&d, 1 + k as u64, k));
        }
    }
    let skins = tc_worldgen::sea::skins::textures();
    const SIDE: usize = tc_worldgen::sea::skins::SIDE as usize;
    let down = bodies.len().div_ceil(ACROSS);
    let (w, h) = (BOX * ACROSS, BOX * down);
    let mut picture = vec![[10u8, 22, 30]; w * h];
    let mut depth = vec![f32::MIN; w * h];
    let light = Vec3::new(0.4, 0.8, 0.45).normalize();
    for (k, body) in bodies.iter().enumerate() {
        let shape = &body.full;
        // Seen from a little above.
        let (s, c) = 0.45f32.sin_cos();
        let (ts, tc) = 0.6f32.sin_cos();
        let seen: Vec<Vec3> = shape
            .corners
            .iter()
            .map(|p| {
                let p = Vec3::from(p.at);
                let p = Vec3::new(p.x * tc + p.z * ts, p.y, p.z * tc - p.x * ts);
                Vec3::new(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
            })
            .collect();
        let low = seen.iter().fold(Vec3::MAX, |a, b| a.min(*b));
        let high = seen.iter().fold(Vec3::MIN, |a, b| a.max(*b));
        let scale = (BOX as f32 - 16.0) / (high - low).truncate().max_element();
        let middle = (low + high) * 0.5;
        let corner = (
            ((k % ACROSS) * BOX) as f32 + BOX as f32 * 0.5,
            ((k / ACROSS) * BOX) as f32 + BOX as f32 * 0.5,
        );
        for t in shape.triangles.chunks_exact(3) {
            let p = [0, 1, 2].map(|i| {
                let q = (seen[t[i] as usize] - middle) * scale;
                Vec3::new(corner.0 + q.x, corner.1 - q.y, q.z)
            });
            let ink = [0, 1, 2].map(|i| Vec3::from(shape.corners[t[i] as usize].tint));
            let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            let n = Vec3::new(n.x, -n.y, n.z);
            let n = if n.z < 0.0 { -n } else { n };
            let lit = 0.45 + 1.0 * n.dot(light).max(0.0);
            let area = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate());
            if area.abs() < 1.0e-6 {
                continue;
            }
            let min = p[0].min(p[1]).min(p[2]);
            let max = p[0].max(p[1]).max(p[2]);
            for y in min.y.max(0.0) as usize..=(max.y as usize).min(h - 1) {
                for x in min.x.max(0.0) as usize..=(max.x as usize).min(w - 1) {
                    let at = glam::Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let a = (p[1].truncate() - at).perp_dot(p[2].truncate() - at) / area;
                    let b = (p[2].truncate() - at).perp_dot(p[0].truncate() - at) / area;
                    let c = 1.0 - a - b;
                    if a < 0.0 || b < 0.0 || c < 0.0 {
                        continue;
                    }
                    let z = p[0].z * a + p[1].z * b + p[2].z * c;
                    if z <= depth[y * w + x] {
                        continue;
                    }
                    let first = &shape.corners[t[0] as usize];
                    let skin = (first.part / 100.0) as usize;
                    let deep = (first.part % 100.0 / 10.0).floor() / 9.0;
                    let mut worn = 1.0;
                    if skin > 0 {
                        let uv = [0, 1].map(|i| {
                            let on = |k: usize| shape.corners[t[k] as usize].on_card[i];
                            let v = on(0) * a + on(1) * b + on(2) * c;
                            ((v.rem_euclid(1.0)) * SIDE as f32) as usize % SIDE
                        });
                        let p = &skins[skin - 1][0][(uv[1] * SIDE + uv[0]) * 4..];
                        if p[3] < 64 {
                            continue;
                        }
                        worn = 1.0 + (f32::from(p[0]) / 127.5 - 1.0) * (0.3 + 0.7 * deep);
                    }
                    depth[y * w + x] = z;
                    let col = (ink[0] * a + ink[1] * b + ink[2] * c) * lit * 1.5 * worn;
                    picture[y * w + x] = col
                        .to_array()
                        .map(|v| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
                }
            }
        }
    }
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    out.extend(picture.iter().flatten());
    std::fs::write(&file, out).expect("the picture can be written");
    println!("{} bodies in {file}", bodies.len());
}
