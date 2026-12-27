//! The painting of a face. The clay under it is plain; what makes it a face
//! is laid on it in light and shadow, as in the games it is after: beside the
//! nose, in the sockets, under the lip and the cheekbone. Places are told
//! from the chin, in the measure of the common man (`human.rs`).

use super::features::Features;
use super::hair::Beard;
use super::human::{MOUTH, NOSE, skin_of};
use super::paint::cloud;
use super::smooth;
use glam::{Vec2, Vec3};

/// What is painted on the face of one of them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Visage {
    pub female: bool,
    pub skin: Vec3,
    pub hair: Vec3,
    pub beard: Beard,
    /// Where the tip of its nose is, and its eye.
    pub tip: Vec3,
    pub eye: Vec3,
    pub look: Features,
    /// How hollow its cheeks are, from 0 to 1.
    pub thin: f32,
}

/// 1 in the middle of a spot and nothing at its rim, which lies `half` off.
pub(super) fn spot(at: Vec2, mid: (f32, f32), half: (f32, f32)) -> f32 {
    let q = (at - Vec2::from(mid)) / Vec2::from(half);
    smooth(1.0, 0.0, q.length())
}

/// The same along a line.
pub(super) fn stroke(at: Vec2, a: (f32, f32), b: (f32, f32), half: f32) -> f32 {
    let (a, b) = (Vec2::from(a), Vec2::from(b));
    let t = ((at - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
    smooth(1.0, 0.0, at.distance(a + (b - a) * t) / half)
}

impl Visage {
    fn of(&self, him: f32, her: f32) -> f32 {
        if self.female { her } else { him }
    }

    /// The colour at a place `on` the head, that lies at `p` in the world and
    /// looks towards `n`.
    pub(super) fn ink(&self, p: Vec3, n: Vec3, on: Vec3, deep: f32) -> Vec3 {
        // Before, and mirrored; but no face is quite the same on both sides.
        let before = smooth(0.012, 0.040, on.x);
        let askew = 0.0006 * (cloud(on, 0.03, 121) - 0.5);
        let at = Vec2::new(on.z.abs() + askew, on.y + askew);
        let blood = Vec3::new(1.14, 0.70, 0.66);

        // Light and shadow, and how red it is.
        let mut light = 0.0f32;
        let mut red = 0.10;
        // The forehead takes the light, the temples do not.
        light += 0.10 * spot(at, (0.012, 0.152), (0.040, 0.026));
        light -= 0.22 * smooth(0.043, 0.066, at.x) * smooth(0.02, 0.06, on.y);
        // The cheekbone, and the hollow that runs under it to the mouth.
        light += self.of(0.10, 0.13) * spot(at, (0.043, 0.0950), (0.018, 0.012));
        let hollow = stroke(at, (0.063, 0.078), (0.038, 0.048), 0.018);
        light -= (self.of(0.24, 0.13) + 0.26 * self.thin) * hollow;
        red += self.of(0.28, 0.46) * spot(at, (0.041, 0.0780), (0.025, 0.018));
        // The sockets: deepest within, beside the root of the nose, and over
        // the lid.
        let eye = (self.eye.z, self.eye.y);
        light -= self.of(0.30, 0.20) * spot(at, (0.0135, eye.1 + 0.005), (0.012, 0.012));
        light -= self.of(0.26, 0.20) * spot(at, (eye.0, eye.1 + 0.0075), (0.024, 0.0085));
        light -= self.of(0.09, 0.03) * spot(at, (eye.0 - 0.002, eye.1 - 0.011), (0.017, 0.0055));
        red += 0.20 * spot(at, eye, (0.024, 0.014));
        // The bone of the brow over them.
        light += self.of(0.08, 0.10) * spot(at, (eye.0 + 0.006, eye.1 + 0.0225), (0.018, 0.005));

        // Her lids are shadowed from the lashes up, darkest at the outer end.
        if self.female {
            light -= 0.16 * spot(at, (eye.0 + 0.007, eye.1 + 0.0075), (0.016, 0.0075));
        }
        // The lines of a life: over the brow, between the brows, beside the
        // eyes and under them, and down from the nose.
        let lines = self.look.lines;
        if lines > 0.0 {
            for (k, y) in [0.1475, 0.1555, 0.1630].into_iter().enumerate() {
                let y = y + 0.0012 * (at.x * 90.0 + k as f32).sin();
                light -= 0.22 * lines * stroke(at, (0.0, y), (0.036, y + 0.0015), 0.0026);
            }
            light -= 0.30 * lines * stroke(at, (0.0050, 0.1285), (0.0062, 0.1375), 0.0024);
            for up in [-0.006, 0.0, 0.006] {
                let (from, to) = ((0.0480, eye.1 + 0.3 * up), (0.0600, eye.1 + 1.3 * up));
                light -= 0.24 * lines * stroke(at, from, to, 0.0022);
            }
            light -= 0.26 * lines * stroke(at, (0.0200, 0.1045), (0.0400, 0.1055), 0.0034);
            light -= 0.26 * lines * stroke(at, (0.0205, NOSE + 0.006), (0.0320, 0.0400), 0.0040);
            light -= 0.18 * lines * stroke(at, (0.0290, 0.0400), (0.0300, 0.0220), 0.0036);
        }

        // The nose: lit along its back, dark down its sides.
        let (tip, slim) = (
            self.tip.y,
            self.of(1.0, 0.84) * (1.0 + 0.13 * self.look.wings),
        );
        let along = smooth(tip - 0.004, tip + 0.004, on.y) * smooth(0.133, 0.118, on.y);
        light += 0.17 * along * smooth(0.0052 * slim, 0.0015, at.x);
        let side =
            smooth(0.0045 * slim, 0.0080 * slim, at.x) * smooth(0.0175 * slim, 0.0110 * slim, at.x);
        light -= self.of(0.30, 0.20) * along * side;
        light += 0.13 * spot(at, (0.0, tip + 0.0015), (0.0055, 0.0045));
        red += self.of(0.32, 0.16) * spot(at, (0.0, tip), (0.016, 0.011));
        // Under it, its two holes, and the fold round its wing.
        light -= 0.32 * spot(at, (0.0, NOSE + 0.0005), (0.0185 * slim, 0.0050));
        let holes = spot(at, (0.0070 * slim, NOSE + 0.0035), (0.0050 * slim, 0.0028));
        let wing = (at - Vec2::new(0.0112 * slim, NOSE + 0.0075)).length();
        let fold = smooth(0.0016, 0.0004, (wing - 0.0066).abs())
            * smooth(0.0115 * slim, 0.0145 * slim, at.x);
        light -= 0.30 * fold;
        light -= self.of(0.17, 0.06)
            * stroke(
                at,
                (0.0195, NOSE + 0.0080),
                (0.0300, MOUTH + 0.0030),
                0.0042,
            );
        // The groove over the lip, between two edges.
        let groove =
            smooth(MOUTH + 0.0066, MOUTH + 0.0090, on.y) * smooth(NOSE, NOSE - 0.003, on.y);
        light -= 0.10 * groove * smooth(0.0026, 0.0008, at.x);
        light += 0.06 * groove * smooth(0.0016, 0.0002, (at.x - 0.0040).abs());

        // The mouth. Up and down from the line where the lips meet.
        let wide = self.of(0.0255, 0.0250) * (1.0 + 0.14 * self.look.mouth);
        let t = at.x / wide;
        let line = MOUTH - 0.0009 * smooth(0.0, 0.35, t) + 0.0012 * smooth(0.6, 1.1, t);
        let full = 1.0 + 0.42 * self.look.lips;
        let bow = 0.80 + 0.20 * smooth(0.02, 0.24, t);
        let over = self.of(0.0058, 0.0074) * full * bow * (1.0 - t.powf(1.7)).max(0.0);
        let under = self.of(0.0078, 0.0090) * full * (1.0 - t * t).max(0.0).powf(0.75);
        let up = on.y - line;
        let on_lip = before
            * if up > 0.0 {
                smooth(over + 0.0010, over - 0.0008, up)
            } else {
                smooth(under + 0.0014, under - 0.0010, -up)
            }
            * smooth(1.04, 0.92, t);
        // Under it the chin begins with a shadow.
        light -= self.of(0.20, 0.24)
            * spot(at, (0.0, line - under - 0.0030), (0.0165, 0.0050))
            * (1.0 - on_lip);
        light += 0.09 * spot(at, (0.0, 0.0150), (0.015, 0.009));
        light -= 0.12 * spot(at, (wide + 0.0025, line - 0.001), (0.006, 0.007));
        // The jaw darkens towards its edge, and all under it.
        let edge = -0.002 + 0.62 * at.x.min(0.056);
        light -= 0.20 * smooth(edge + 0.010, edge - 0.004, on.y);

        let light = 1.0 + light * before;
        let skin = self.skin.lerp(self.skin * blood, (red * before).min(1.0));
        let shade = Vec3::new(0.93, 0.80, 0.78).lerp(Vec3::ONE, light.clamp(0.0, 1.0));
        let mut ink = skin_of(p, n, skin, deep * 0.45) * light * shade;

        // The lips: the upper in shadow, the lower with a wet light on it.
        let lip = self.skin
            * if self.female {
                Vec3::new(0.94, 0.36, 0.38)
            } else {
                Vec3::new(0.84, 0.50, 0.47)
            };
        let wet = spot(at, (0.0045, line - 0.45 * under), (0.0085, 0.0020));
        let lip = lip * if up > 0.0 { 0.78 } else { 0.98 + 0.30 * wet };
        let lines = 0.92 + 0.16 * cloud(Vec3::new(at.x / 0.0015, on.y / 0.02, 0.0), 1.0, 122);
        ink = ink.lerp(lip * lines, on_lip * self.of(0.74, 0.92));
        let seam = smooth(0.0011, 0.0002, up.abs()) * smooth(1.10, 0.95, t) * before;
        ink *= 1.0 - 0.72 * seam;
        ink *= 1.0 - 0.80 * holes * before;

        // Hair by hair: brows, and a beard that was shaved or is to come.
        let hairs = |salt: u64, slope: f32| {
            let q = Vec3::new((at.x - on.y * slope) / 0.0016, on.y / 0.0066, 0.0);
            smooth(0.22, 0.62, cloud(q, 1.0, salt))
        };
        let t = (at.x - self.of(0.0095, 0.0115)) / self.of(0.0400, 0.0370);
        if (-0.1..1.1).contains(&t) {
            let u = t.clamp(0.0, 1.0);
            // His lies straight and low, hers is a bow.
            let mid = if self.female {
                0.1315 + 0.0075 * (u * 2.35).sin() - 0.0042 * u
            } else {
                0.1290 + 0.0034 * (u * 2.5).sin() - 0.0030 * u
            };
            // Its peak lies two thirds of the way out.
            let peak = smooth(0.0, 0.66, u) * smooth(1.25, 0.66, u);
            let mid = mid + self.look.arch * (0.0050 * peak - 0.0014) - 0.0008 * self.look.brow;
            let half = self.of(0.0036, 0.0019) * (1.0 + 0.48 * self.look.brow);
            let half = half * (0.62 + 0.38 * smooth(0.0, 0.25, u)) * (1.0 - 0.72 * u * u);
            let off = (on.y - mid).abs();
            let there = smooth(half * 1.45, half * 0.55, off)
                * smooth(-0.06, 0.06, t)
                * smooth(1.05, 0.88, t);
            let ground = self.hair.lerp(self.skin * 0.22, 0.45);
            ink = ink.lerp(ground, there * before * (0.62 + 0.38 * hairs(123, 0.9)));
        }
        let grows = self.beard.grows(on);
        let much = if self.beard.shows() {
            if self.beard == Beard::Stubble {
                0.74
            } else {
                1.0
            }
        } else {
            self.of(0.30, 0.0)
        };
        if much * grows > 0.0 {
            // Under a grown beard there is no skin to be seen.
            let least = if self.beard == Beard::Stubble || !self.beard.shows() {
                0.40
            } else {
                1.0
            };
            let dots = least + (1.0 - least) * smooth(0.30, 0.70, cloud(on, 0.0026, 124));
            let grey = self.hair.lerp(
                self.skin * Vec3::new(0.40, 0.44, 0.50),
                0.75 * (1.0 - least),
            );
            ink = ink.lerp(grey, much * grows * dots * (1.0 - on_lip));
        }
        ink
    }
}
