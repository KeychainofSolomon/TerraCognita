//! The fungus lab: any two parents crossed, seen at once, by the same code
//! that grows them in the world. `dev fungi` writes sheets of them.
//!
//! Drawn by the processor in the light of dusk, so that what glows shows;
//! the marks (gills, rings, threads) are laid on as `flesh` in
//! `planet.wgsl` does it.

use egui::{ColorImage, ComboBox, Slider, TextureHandle};
use glam::Vec3;
use tc_worldgen::flora::Shape;
use tc_worldgen::fruit::{Dice, Fruit, HUES, PARENTS, marks};

/// Draws a body into a picture, its foot in the middle near the lower rim,
/// so many pixels to its height.
pub fn draw(shape: &Shape, hue: [f32; 3], size: usize, scale: f32, turn: f32) -> Vec<[f32; 3]> {
    let mut picture = vec![[0.020, 0.018, 0.034]; size * size];
    let mut depth = vec![f32::MIN; size * size];
    let (s, c) = turn.sin_cos();
    // Seen a little from below, as one who stands before it sees it.
    let (ps, pc) = (-0.12f32).sin_cos();
    let see = |p: Vec3| {
        let (x, z) = (p.x * c + p.z * s, p.z * c - p.x * s);
        Vec3::new(x, p.y * pc - z * ps, z * pc + p.y * ps)
    };
    let foot = (size as f32 * 0.5, size as f32 * 0.92);
    let moon = Vec3::new(-0.45, 0.75, 0.50).normalize();
    for t in shape.triangles.chunks_exact(3) {
        let own = [0, 1, 2].map(|k| shape.corners[usize::from(t[k])]);
        let at = own.map(|c| see(Vec3::from(c.at)));
        let on = at.map(|p| (foot.0 + p.x * scale, foot.1 - p.y * scale, p.z));
        let mut n = (at[1] - at[0]).cross(at[2] - at[0]).normalize_or_zero();
        // (From the side it is seen from, the faces turned away are hidden.)
        if n.z < 0.0 {
            n = -n;
        }
        let area =
            (on[1].0 - on[0].0) * (on[2].1 - on[0].1) - (on[2].0 - on[0].0) * (on[1].1 - on[0].1);
        if area.abs() < 1.0e-4 {
            continue;
        }
        let range = |v: [f32; 3]| {
            let low = v[0].min(v[1]).min(v[2]).floor().max(0.0) as usize;
            let high = v[0].max(v[1]).max(v[2]).ceil().max(0.0) as usize;
            (low, high.min(size - 1))
        };
        let (x0, x1) = range(on.map(|p| p.0));
        let (y0, y1) = range(on.map(|p| p.1));
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let side = |a: (f32, f32, f32), b: (f32, f32, f32)| {
                    ((b.0 - a.0) * (py - a.1) - (px - a.0) * (b.1 - a.1)) / area
                };
                let w = [side(on[1], on[2]), side(on[2], on[0]), side(on[0], on[1])];
                if w.iter().any(|w| *w < -1.0e-4) {
                    continue;
                }
                let mix = |f: &dyn Fn(usize) -> f32| w[0] * f(0) + w[1] * f(1) + w[2] * f(2);
                let z = mix(&|k| on[k].2);
                if z <= depth[y * size + x] {
                    continue;
                }
                depth[y * size + x] = z;
                let along = mix(&|k| own[k].on_card[0]);
                let glow = mix(&|k| own[k].on_card[1]);
                let place = Vec3::new(
                    mix(&|k| own[k].at[0]),
                    mix(&|k| own[k].at[1]),
                    mix(&|k| own[k].at[2]),
                );
                let (light, shines) = marked(mix(&|k| own[k].part), along, place);
                let lit = 0.07 + 0.42 * n.dot(moon).max(0.0) + 0.05 * n.y.max(0.0);
                picture[y * size + x] = std::array::from_fn(|k| {
                    // The cap in another colour than the flesh, as many in the
                    // world have it.
                    let hue = if own[0].part > marks::SKIN {
                        0.4 * hue[k] + 0.6 * hue[(k + 2) % 3]
                    } else {
                        hue[k]
                    };
                    let flesh = mix(&|i| own[i].tint[k]) * hue;
                    flesh * light * lit + flesh * glow * shines * 2.6
                });
            }
        }
    }
    picture
}

/// How light a spot is by its marks, and how brightly it shines: `flesh` of
/// `planet.wgsl`, number for number but for its noise.
fn marked(part: f32, round: f32, own: Vec3) -> (f32, f32) {
    let (kind, out) = marks::told(part);
    let out = out.clamp(0.0, 1.0);
    let step = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let tent = |x: f32| 1.0 - (2.0 * x.rem_euclid(1.0) - 1.0).abs();
    let uneven = blotches(own * 9.0);
    match kind as i32 {
        0 => (0.85 + 0.30 * uneven, 1.0),
        1 => {
            let s = tent(round + 0.35 * uneven + 0.12 * (out * 9.0).sin());
            (0.58 + 0.44 * s + 0.18 * uneven, 0.55 + 0.65 * s)
        }
        2 => {
            let g = tent(round).powi(2);
            let g = g.max(step(0.38, 0.50, out) * tent(round + 0.5).powi(3) * 0.9);
            let s = g.max(step(0.70, 0.80, out) * tent(2.0 * round + 0.5).powi(4) * 0.7);
            (0.38 + 0.85 * s, (0.20 + 1.15 * s) * (1.15 - 0.35 * out))
        }
        3 => {
            let x = 1.0 - tent(0.5 * round + 0.04 * (uneven - 0.5));
            let fork = step(0.60, 1.0, out);
            let split = fork * (1.0 - step(0.04, 0.16, (x - (1.0 - 0.62 * fork)).abs()));
            let s = 1.0 - step(0.86 - 0.10 * out, 0.97, x).max(split);
            (
                0.25 + 0.95 * s,
                s * (1.45 - 0.85 * out) * (0.80 + 0.40 * uneven),
            )
        }
        4 => {
            let x = 0.5 * round + 0.55 * (uneven - 0.5) * out + 0.10 * (out * 13.0 + round).sin();
            let v = tent(x).powi(2);
            let s = v.max(step(0.35, 0.70, out) * tent(2.0 * x + 0.5).powi(2) * 0.8);
            let fleck = 1.0 - step(0.12, 0.30, cells(own * 15.0).0);
            (
                0.70 + 0.45 * s + 0.40 * fleck,
                (0.55 + 0.45 * s) * (1.10 - 0.55 * out * out) + 1.3 * fleck,
            )
        }
        5 => (0.82 + 0.36 * uneven, 1.0),
        6 => {
            let zone = out * 8.0
                + 1.1 * (out * 5.0 + 1.7).sin()
                + 0.9 * (uneven - 0.5)
                + 0.22 * (round * 1.571).sin();
            let band = (zone.floor() * 0.618 + 0.3).rem_euclid(1.0);
            let crease = 1.0 - 0.28 * (round * 1.571).cos().abs().powi(6) * step(0.2, 0.9, out);
            let pale = step(0.90, 0.97, out);
            let z = zone.rem_euclid(1.0);
            (
                (0.45 + 0.75 * band) * (0.72 + 0.50 * step(0.0, 0.7, z)) * crease + 0.75 * pale,
                0.7 + band + pale,
            )
        }
        7 => {
            let near = cells(own * (17.0 - 6.0 * out)).0;
            let kept = if (round.floor() * 0.37 + out * 3.0).rem_euclid(1.0) < 0.8 {
                1.0
            } else {
                1.0 - out
            };
            let scrap = (1.0 - step(0.26, 0.36, near)) * kept;
            (0.95 + 3.25 * scrap * (1.0 - 0.3 * out), 1.0 + scrap)
        }
        8 => {
            let (a, b) = cells(own * (20.0 - 11.0 * out));
            let seam = step(0.02, 0.22, b - a);
            (0.35 + 0.95 * seam * (1.15 - 0.6 * a), 0.4 + 0.9 * seam)
        }
        _ => {
            let (a, b) = cells(own * 11.0 + 5.0);
            let seam = step(0.02, 0.09, b - a);
            (0.40 + 0.62 * seam + 0.20 * uneven, 1.6 - 0.8 * seam)
        }
    }
}

fn random(p: Vec3) -> Vec3 {
    let mut q = (p * Vec3::new(0.1031, 0.1030, 0.0973)).fract_gl();
    q += Vec3::splat(q.dot(Vec3::new(q.y, q.x, q.z) + 33.33));
    ((Vec3::new(q.x, q.x, q.y) + Vec3::new(q.y, q.x, q.x)) * Vec3::new(q.z, q.y, q.x)).fract_gl()
}

fn corners(home: Vec3) -> impl Iterator<Item = (Vec3, Vec3)> {
    (0..8u32).map(move |c| {
        let o = Vec3::new((c & 1) as f32, (c >> 1 & 1) as f32, (c >> 2) as f32);
        (o, home + o)
    })
}

fn blotches(p: Vec3) -> f32 {
    let home = p.floor();
    let f = p - home;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    corners(home)
        .map(|(o, cell)| {
            let w = (Vec3::ONE - u) * (Vec3::ONE - o) + u * o;
            random(cell + 0.5).x * w.x * w.y * w.z
        })
        .sum()
}

fn cells(p: Vec3) -> (f32, f32) {
    corners((p - 0.5).floor()).fold((9.0f32, 9.0f32), |near, (_, cell)| {
        let d = (cell + 0.5 + (random(cell + 57.0) - 0.5) * 0.7 - p).length();
        if d < near.0 {
            (d, near.0)
        } else {
            (near.0, near.1.min(d))
        }
    })
}

/// From light to what a screen shows.
fn shown(c: [f32; 3]) -> [u8; 3] {
    c.map(|c| ((c / (1.0 + 0.35 * c)).max(0.0).powf(1.0 / 2.2) * 255.0).min(255.0) as u8)
}

/// Many side by side, so many to a row; four numbers to a pixel.
pub fn sheet(
    all: &[(Fruit, [f32; 3], u64)],
    across: usize,
    size: usize,
) -> (Vec<u8>, (usize, usize)) {
    let rows = all.len().div_ceil(across);
    let (w, h) = (across * size, rows * size);
    let mut out = vec![255u8; w * h * 4];
    for (n, (fruit, hue, seed)) in all.iter().enumerate() {
        let body = fruit.body(true, *seed);
        let reach = body
            .corners
            .iter()
            .map(|c| c.at[0].hypot(c.at[2]))
            .fold(0.3, f32::max);
        let scale = size as f32 * (0.84f32).min(0.48 / reach);
        let picture = draw(&body, *hue, size, scale, 0.5);
        for (k, c) in picture.iter().enumerate() {
            let (x, y) = (n % across * size + k % size, n / across * size + k / size);
            out[(y * w + x) * 4..][..3].copy_from_slice(&shown(*c));
        }
    }
    (out, (w, h))
}

/// What a picture was asked for with: when it changes, a new one is drawn.
type Asked = (usize, usize, u32, u64, usize, i32);

/// The window.
pub struct FungusLab {
    pair: (usize, usize),
    leans: f32,
    seed: u64,
    hue: usize,
    turn: f32,
    /// What the picture shown is of, and the picture.
    shown: Option<(Asked, TextureHandle)>,
    faces: usize,
}

impl Default for FungusLab {
    fn default() -> Self {
        Self {
            pair: (0, 4),
            leans: 0.5,
            seed: 1,
            hue: 0,
            turn: 30.0,
            shown: None,
            faces: 0,
        }
    }
}

impl FungusLab {
    fn child(&self) -> Fruit {
        let (a, b) = (PARENTS[self.pair.0].1, PARENTS[self.pair.1].1);
        if self.pair.0 == self.pair.1 {
            return a.settled();
        }
        a.cross(&b, self.leans, &mut Dice(self.seed))
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        egui::Window::new("Fungus lab")
            .default_open(std::env::var("TC_FUNGUS_LAB").is_ok())
            .default_pos([340.0, 156.0])
            .show(ctx, |ui| {
                for (name, which) in [
                    ("One parent", &mut self.pair.0),
                    ("The other", &mut self.pair.1),
                ] {
                    ComboBox::from_label(name)
                        .selected_text(PARENTS[*which].0)
                        .show_ui(ui, |ui| {
                            for (k, p) in PARENTS.iter().enumerate() {
                                ui.selectable_value(which, k, p.0);
                            }
                        });
                }
                ui.add(Slider::new(&mut self.leans, 0.0..=1.0).text("how much of the other"));
                ComboBox::from_label("Colour")
                    .selected_text(HUES[self.hue].0)
                    .show_ui(ui, |ui| {
                        for (k, h) in HUES.iter().enumerate() {
                            ui.selectable_value(&mut self.hue, k, h.0);
                        }
                    });
                ui.add(Slider::new(&mut self.turn, 0.0..=360.0).text("turned, degrees"));
                ui.horizontal(|ui| {
                    if ui.button("Another child").clicked() {
                        self.seed += 1;
                    }
                    if ui.button("Any two").clicked() {
                        self.seed += 1;
                        let mut dice = Dice(self.seed ^ 0x5e1f);
                        let mut any = || (dice.roll() * PARENTS.len() as f32) as usize;
                        self.pair = (any(), any());
                        self.hue = (dice.roll() * HUES.len() as f32) as usize;
                    }
                });
                let asked = (
                    self.pair.0,
                    self.pair.1,
                    self.leans.to_bits(),
                    self.seed,
                    self.hue,
                    self.turn as i32,
                );
                if self.shown.as_ref().is_none_or(|s| s.0 != asked) {
                    const SIZE: usize = 360;
                    let body = self.child().body(true, self.seed);
                    self.faces = body.triangles.len() / 3;
                    let picture = draw(
                        &body,
                        HUES[self.hue].1,
                        SIZE,
                        SIZE as f32 * 0.66,
                        self.turn.to_radians(),
                    );
                    let bytes: Vec<u8> = picture.iter().flat_map(|c| shown(*c)).collect();
                    let image = ColorImage::from_rgb([SIZE, SIZE], &bytes);
                    let texture = ctx.load_texture("fungus", image, Default::default());
                    self.shown = Some((asked, texture));
                }
                if let Some((_, texture)) = &self.shown {
                    ui.image((texture.id(), texture.resolution_vec2()));
                }
                ui.label(format!("{} triangles", self.faces));
            });
    }
}
