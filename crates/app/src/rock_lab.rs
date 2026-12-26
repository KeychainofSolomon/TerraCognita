//! The rock lab: a loose rock turned about, with a handle for everything it
//! is made of and has been through (`tc_worldgen::boulders`). What is seen
//! here is cut and worn by the same code as the rocks of the world, and as
//! its cliffs.

use egui::Sense;
use glam::Vec3;
use tc_worldgen::boulders::{BOULDERS, Made, ORDER, Past, Rock, STONES, Skin, TALLEST, shapes};
use tc_worldgen::rock::{BASALT, FAMILIES, GRANITE, Kind};

const SIZE: (usize, usize) = (640, 480);
/// The picture is drawn this many times smaller, as the game's own is.
const COARSE: usize = 2;

/// The colour a kind has in one of the four families of rock.
pub fn colour(kind: Kind, family: usize) -> [f32; 3] {
    match kind {
        Kind::Granite => GRANITE,
        Kind::Basalt => BASALT,
        Kind::Sandstone => FAMILIES[family % 4][0],
        Kind::Mudstone => FAMILIES[family % 4][1],
        Kind::Limestone => FAMILIES[family % 4][2],
    }
}

pub fn name(kind: Kind) -> &'static str {
    match kind {
        Kind::Granite => "granite",
        Kind::Sandstone => "sandstone",
        Kind::Limestone => "limestone",
        Kind::Basalt => "basalt",
        Kind::Mudstone => "mudstone",
    }
}

fn lot(x: i32, y: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9e37_79b9)
        ^ (y as u32).wrapping_mul(0x85eb_ca6b)
        ^ salt.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

fn wash(x: f32, y: f32, salt: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (u, v) = (s(x - i), s(y - j));
    let at = |a: i32, b: i32| lot(i as i32 + a, j as i32 + b, salt);
    let low = at(0, 0) + (at(1, 0) - at(0, 0)) * u;
    let top = at(0, 1) + (at(1, 1) - at(0, 1)) * u;
    low + (top - low) * v
}

/// The brush, as `by_hand` and `painted` in `planet.wgsl` have it.
fn brushed(c: Vec3, x: f32, y: f32, size: f32, much: f32) -> Vec3 {
    let (i, j) = ((x / size).floor(), (y / size).floor());
    let bent = 17.0 * (wash(i * 0.041, j * 0.041, 12) - 0.5);
    let (a, b) = (i + bent + 0.45 * j, j - 0.45 * i);
    let ease = |lo: f32, hi: f32, v: f32| {
        let t = ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let tone = 0.44 * wash(a * 0.115, b * 0.47, 13)
        + 0.42 * wash(i * 0.105, j * 0.105, 11)
        + 0.14 * lot(i as i32, j as i32, 14);
    let tone = (ease(0.24, 0.76, tone).min(0.999) * 6.0).floor() / 5.0;
    let hue = ease(0.3, 0.7, wash(i * 0.105, j * 0.105, 17));
    let grey = c.dot(Vec3::new(0.2126, 0.7152, 0.0722));
    let dark = c.lerp(grey * Vec3::new(0.45, 1.08, 1.45), 0.72) * 0.30;
    let light = c.lerp(grey * Vec3::new(1.22, 1.06, 0.58), 0.28) * 1.85;
    let out = if tone < 0.5 {
        dark.lerp(c, tone * 2.0)
    } else {
        c.lerp(light, tone * 2.0 - 1.0)
    };
    let out = out * Vec3::new(1.12, 0.97, 0.84).lerp(Vec3::new(0.95, 0.99, 1.06), hue);
    c.lerp(out, much)
}

/// One thing in the picture: a skin, how high it stands, where its middle is
/// across the picture's floor, how far it is turned, and its colour.
pub struct Shown<'a> {
    pub skin: &'a Skin,
    pub high: f32,
    pub at: [f32; 2],
    pub turn: f32,
    pub colour: [f32; 3],
}

/// Draws rocks on level ground from `tilt` degrees up, `across` metres from
/// side to side. A post stands by them, as high as a person: 1.8 m.
pub fn picture(all: &[Shown], across: f32, tilt: f32, (w, h): (usize, usize)) -> Vec<u8> {
    let (sw, sh) = (w / COARSE, h / COARSE);
    let metres = across / sw as f32;
    let (s, c) = tilt.to_radians().sin_cos();
    let sun = Vec3::new(-0.62, 0.62, 0.48).normalize();
    // Each pixel: how near, and its colour. The floor first.
    let mut near = vec![f32::MIN; sw * sh];
    let mut seen = vec![Vec3::ZERO; sw * sh];
    let floor_at = sh as f32 * 0.80;
    let to_screen = |p: Vec3| {
        // From the front, from a little above, without any narrowing.
        let up = p.y * c - p.z * s;
        let to = p.y * s + p.z * c;
        (0.5 * sw as f32 + p.x / metres, floor_at - up / metres, to)
    };
    for y in 0..sh {
        for x in 0..sw {
            let px = (x as f32 + 0.5 - 0.5 * sw as f32) * metres;
            let pz = (y as f32 + 0.5 - floor_at) * metres / s.max(0.05);
            let ground = brushed(
                Vec3::new(0.105, 0.082, 0.056),
                px + 90.0,
                pz + 90.0,
                0.13,
                0.9,
            );
            // Soft dark under each rock, and its shadow away from the sun.
            let mut dark = 1.0f32;
            for r in all {
                let wide = r.high
                    * r.skin
                        .corners
                        .iter()
                        .map(|c| c.x.hypot(c.z))
                        .fold(0.0, f32::max);
                let (dx, dz) = (px - r.at[0] - 0.45 * r.high, pz - r.at[1] + 0.30 * r.high);
                let along = dx * 0.83 - dz * 0.55;
                let aside = dx * 0.55 + dz * 0.83;
                let off = (along / (wide + 0.35 * r.high)).hypot(aside / (0.8 * wide));
                dark = dark.min(0.34 + 0.66 * ((off - 0.75) / 0.35).clamp(0.0, 1.0));
            }
            near[y * sw + x] = pz * c;
            seen[y * sw + x] =
                ground * dark * (Vec3::new(2.3, 1.95, 1.45) * sun.y + Vec3::new(0.42, 0.44, 0.62));
        }
    }
    let mut triangle = |p: [Vec3; 3], paint: &dyn Fn(Vec3, Vec3) -> Vec3| {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        let n = if n.dot(Vec3::new(0.0, s, c)) < 0.0 {
            -n
        } else {
            n
        };
        let q = p.map(to_screen);
        let area = (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * (q[1].1 - q[0].1);
        if area.abs() < 1.0e-6 {
            return;
        }
        let least = |f: fn(&(f32, f32, f32)) -> f32| q.iter().map(f).fold(f32::MAX, f32::min);
        let most = |f: fn(&(f32, f32, f32)) -> f32| q.iter().map(f).fold(f32::MIN, f32::max);
        for y in least(|a| a.1).max(0.0) as usize..(most(|a| a.1).ceil().max(0.0) as usize).min(sh)
        {
            for x in
                least(|a| a.0).max(0.0) as usize..(most(|a| a.0).ceil().max(0.0) as usize).min(sw)
            {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let a = ((q[1].0 - px) * (q[2].1 - py) - (q[2].0 - px) * (q[1].1 - py)) / area;
                let b = ((q[2].0 - px) * (q[0].1 - py) - (q[0].0 - px) * (q[2].1 - py)) / area;
                let d = 1.0 - a - b;
                if a < 0.0 || b < 0.0 || d < 0.0 {
                    continue;
                }
                let to = q[0].2 * a + q[1].2 * b + q[2].2 * d;
                let at = p[0] * a + p[1] * b + p[2] * d;
                if to <= near[y * sw + x] || at.y < 0.0 {
                    continue;
                }
                near[y * sw + x] = to;
                seen[y * sw + x] = paint(at, n);
            }
        }
    };
    let light = |n: Vec3, foot: f32| {
        let sky = 0.5 + 0.5 * n.y;
        Vec3::new(2.3, 1.95, 1.45) * n.dot(sun).max(0.0)
            + Vec3::new(0.42, 0.44, 0.62) * sky * (0.45 + 0.55 * foot)
    };
    for r in all {
        let (rs, rc) = r.turn.to_radians().sin_cos();
        let stand = |k: u16| {
            let c = r.skin.corners[usize::from(k)] * r.high;
            Vec3::new(
                c.x * rc + c.z * rs + r.at[0],
                c.y,
                c.z * rc - c.x * rs + r.at[1],
            )
        };
        for t in r.skin.triangles.chunks(3) {
            let shade = t.iter().map(|k| r.skin.shade[usize::from(*k)]).sum::<f32>() / 3.0;
            let own = Vec3::from(r.colour) * shade;
            triangle([stand(t[0]), stand(t[1]), stand(t[2])], &|at, n| {
                let far = n.abs();
                let (x, y) = if far.y > far.x && far.y > far.z {
                    (at.x, at.z)
                } else if far.x > far.z {
                    (at.z, at.y)
                } else {
                    (at.x, at.y)
                };
                let size = (0.13f32).min(r.high * 0.06).max(metres);
                brushed(own, x + 40.0, y + 40.0, size, 0.8)
                    * light(n, (at.y / (0.5 * r.high)).clamp(0.0, 1.0))
            });
        }
    }
    // The post: red and white, a foot to a band.
    let post = -0.5 * across + 0.05 * across;
    let thick = (0.05f32).max(1.5 * metres);
    let corner = |x: f32, y: f32| Vec3::new(post + x * thick, y, 0.0);
    for band in 0..6 {
        let (a, b) = (0.3 * band as f32, 0.3 * (band + 1) as f32);
        let paint = if band % 2 == 0 {
            Vec3::new(0.45, 0.05, 0.04)
        } else {
            Vec3::splat(0.55)
        };
        for p in [
            [corner(-1.0, a), corner(1.0, a), corner(1.0, b)],
            [corner(-1.0, a), corner(1.0, b), corner(-1.0, b)],
        ] {
            triangle(p, &|_, _| paint * 1.6);
        }
    }
    let mut pixels = vec![255u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let c = seen[(y / COARSE).min(sh - 1) * sw + (x / COARSE).min(sw - 1)];
            let c = c * 1.7 / (c * 1.7 + Vec3::splat(0.75)) * 1.35;
            for n in 0..3 {
                pixels[(y * w + x) * 4 + n] = (c[n].clamp(0.0, 1.0).powf(1.0 / 2.0) * 255.0) as u8;
            }
        }
    }
    pixels
}

/// Every rock that the world uses, a row for each kind: its boulders, then
/// its stones.
pub fn sheet(turn: f32) -> (Vec<u8>, (usize, usize)) {
    let (w, h) = (300usize, 250usize);
    let across = BOULDERS + STONES;
    let size = (w * across, h * ORDER.len());
    let mut all = vec![255u8; size.0 * size.1 * 4];
    for (k, made) in shapes().iter().enumerate() {
        let (row, col) = (k / across, k % across);
        let high = made.rock.high as f32;
        let one = picture(
            &[Shown {
                skin: &made.skins[0],
                high,
                at: [0.0, 0.0],
                turn,
                colour: colour(made.rock.kind, 0),
            }],
            high * 2.6,
            16.0,
            (w, h),
        );
        for y in 0..h {
            let to = ((row * h + y) * size.0 + col * w) * 4;
            all[to..to + w * 4].copy_from_slice(&one[y * w * 4..(y + 1) * w * 4]);
        }
    }
    (all, size)
}

pub struct RockLab {
    rock: Rock,
    past: Past,
    family: usize,
    turn: f32,
    tilt: f32,
    spins: bool,
    made: Option<(Rock, Made)>,
    drawn: Option<(Rock, f32, f32, usize)>,
    shown: Option<egui::TextureHandle>,
}

impl Default for RockLab {
    fn default() -> Self {
        Self {
            rock: Rock::of(Kind::Sandstone, Past::Weathered, 4.0, 7),
            past: Past::Weathered,
            family: 0,
            turn: 25.0,
            tilt: 14.0,
            spins: false,
            made: None,
            drawn: None,
            shown: None,
        }
    }
}

impl RockLab {
    pub fn show(&mut self, ctx: &egui::Context) {
        egui::Window::new("Rock lab")
            .default_open(std::env::var("TC_ROCK_LAB").is_ok())
            .default_pos([340.0, 90.0])
            .default_width(980.0)
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(310.0);
                        self.controls(ui);
                    });
                    ui.vertical(|ui| self.view(ctx, ui));
                });
            });
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        let before = (self.rock.kind, self.past, self.rock.seed);
        ui.label("The rock it is cut from");
        ui.horizontal_wrapped(|ui| {
            for k in ORDER {
                ui.selectable_value(&mut self.rock.kind, k, name(k));
            }
        });
        ui.label("How it came to lie here");
        ui.horizontal_wrapped(|ui| {
            for (p, says) in [
                (Past::Weathered, "stood for ages"),
                (Past::Fallen, "fell from a cliff"),
                (Past::Rolled, "rolled by water"),
            ] {
                ui.selectable_value(&mut self.past, p, says);
            }
        });
        if ui.button("Another one").clicked() {
            self.rock.seed = tc_worldgen::seed::mix(self.rock.seed);
        }
        if before != (self.rock.kind, self.past, self.rock.seed) {
            self.rock = Rock::of(self.rock.kind, self.past, self.rock.high, self.rock.seed);
        }
        ui.separator();
        let r = &mut self.rock;
        ui.add(egui::Slider::new(&mut r.high, 0.2..=TALLEST).text("Metres high"));
        ui.add(egui::Slider::new(&mut r.wide[0], 0.5..=2.0).text("Wide, in heights"));
        ui.add(egui::Slider::new(&mut r.wide[1], 0.4..=2.0).text("Deep, in heights"));
        ui.add(egui::Slider::new(&mut r.hard, 0.1..=1.0).text("How hard"));
        ui.add(egui::Slider::new(&mut r.apart, 0.1..=8.0).text("Metres between cracks"));
        let mut beds = r.bed.is_some();
        ui.checkbox(&mut beds, "Laid down in beds");
        r.bed = beds.then(|| r.bed.unwrap_or(0.6));
        if let Some(bed) = &mut r.bed {
            ui.add(egui::Slider::new(bed, 0.05..=3.0).text("Metres to a bed"));
            ui.add(egui::Slider::new(&mut r.lean, -0.9..=0.9).text("How far they lean"));
        }
        ui.separator();
        ui.label("What has worked on it");
        ui.add(egui::Slider::new(&mut r.age, 0..=60).text("How long"));
        ui.add(egui::Slider::new(&mut r.rain, 0.0..=1.0).text("Rain"));
        ui.add(egui::Slider::new(&mut r.wind, 0.0..=20.0).text("Wind, m/s (blows sand if dry)"));
        ui.add(egui::Slider::new(&mut r.rolled, 0.0..=1.0).text("Rolled by water"));
        ui.add(egui::Slider::new(&mut r.pull.0, 1.0..=25.0).text("The world's pull, m/s\u{b2}"));
        ui.separator();
        ui.add(egui::Slider::new(&mut self.family, 0..=3).text("Family of colours"));
        ui.checkbox(&mut self.spins, "Turn");
        if let Some((_, m)) = &self.made {
            ui.label(format!(
                "{:.1} m wide. {} faces near, {} far",
                2.0 * m.reach * m.rock.high as f32,
                m.skins[0].triangles.len() / 3,
                m.skins[1].triangles.len() / 3
            ));
        }
    }

    fn view(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if self.spins {
            self.turn = (self.turn + 0.6) % 360.0;
            ctx.request_repaint();
        }
        if self.made.as_ref().is_none_or(|m| m.0 != self.rock) {
            self.made = Some((self.rock, self.rock.made([2, 5])));
        }
        let now = (self.rock, self.turn, self.tilt, self.family);
        if self.drawn != Some(now) || self.shown.is_none() {
            let (_, m) = self.made.as_ref().expect("just made");
            let high = m.rock.high as f32;
            let pixels = picture(
                &[Shown {
                    skin: &m.skins[0],
                    high,
                    at: [0.0, 0.0],
                    turn: self.turn,
                    colour: colour(m.rock.kind, self.family),
                }],
                (high * 2.8).max(2.4),
                self.tilt,
                SIZE,
            );
            let image = egui::ColorImage::from_rgba_unmultiplied([SIZE.0, SIZE.1], &pixels);
            self.shown = Some(ctx.load_texture("rock lab", image, egui::TextureOptions::NEAREST));
            self.drawn = Some(now);
        }
        if let Some(shown) = &self.shown {
            let size = egui::vec2(SIZE.0 as f32, SIZE.1 as f32);
            let seen = ui.add(egui::Image::new((shown.id(), size)).sense(Sense::drag()));
            let moved = seen.drag_delta();
            if moved != egui::Vec2::ZERO {
                self.turn = (self.turn + moved.x * 0.5).rem_euclid(360.0);
                self.tilt = (self.tilt + moved.y * 0.3).clamp(4.0, 80.0);
            }
            ui.weak("Drag to turn it. The post is as high as a person: 1.8 m.");
        }
    }
}
