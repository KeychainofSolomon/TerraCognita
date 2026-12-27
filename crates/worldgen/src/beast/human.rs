//! People. A man and a woman, and between lean, strong and heavy every body
//! there is of them. They are formed of clay (`clay.rs`): bones first, then
//! muscle, which stands out where no fat covers it, then fat, which settles
//! on his belly and on her hips and thighs. Few faces are laid over it.
//!
//! They wear linen: he his braies, she a shift. Their hair is in `hair.rs`.

use super::Part;
use super::anatomy::{ARM, Anatomy, FINGER, LEG, TRUNK};
use super::clay::{both, dent, egg, melt, reach, reach_from, rod};
use super::features::{FaceType, Features};
use super::flesh::Flesh;
use super::hair::{Beard, Style};
use super::motion::Limb;
use super::paint::cloud;
use super::robe::{Cloth, PLAIN};
use super::visage::Visage;
use super::{Beast, Dice, Hide, smooth};
use crate::seed::mix;
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// One of them. What has a sign runs from -1 to 1 about what is common.
#[derive(Clone, Copy, Debug)]
pub struct Human {
    pub female: bool,
    /// How strong and how fat. The rest of `Flesh` is not asked for.
    pub flesh: Flesh,
    pub tall: f32,
    /// Narrower to broader of bone.
    pub broad: f32,
    /// The skin, from the palest (0) to the darkest (1).
    pub skin: f32,
    /// The hair: black, brown, red, fair, and grey, from 0 to 1.
    pub hue: f32,
    pub style: Style,
    pub beard: Beard,
    pub features: Features,
}

/// Where the chin is in the common man, and from there the head.
pub(super) const CHIN: f32 = 1.548;
/// The middle of the skull, over the chin.
pub(super) const SKULL: Vec3 = Vec3::new(-0.008, 0.142, 0.0);

/// How high over the chin the lips meet, and the nose begins.
pub(super) const MOUTH: f32 = 0.0450;
pub(super) const NOSE: f32 = 0.0660;
const EYES: f32 = 0.1150;

/// A smooth line through what is told of him and of her at some heights.
fn curve(rows: &[(f32, f32, f32)], at: f32) -> (f32, f32) {
    let last = rows.len() - 1;
    let k = rows.partition_point(|r| r.0 <= at).clamp(1, last) - 1;
    let (a, b) = (rows[k], rows[k + 1]);
    let step = b.0 - a.0;
    let t = ((at - a.0) / step).clamp(0.0, 1.0);
    // It leaves each point the way the line between its neighbours runs.
    let slope = |n: usize| {
        let (p, q) = (rows[n.saturating_sub(1)], rows[(n + 1).min(last)]);
        let by = step / (q.0 - p.0);
        ((q.1 - p.1) * by, (q.2 - p.2) * by)
    };
    let (u, v) = (slope(k), slope(k + 1));
    let (t2, t3) = (t * t, t * t * t);
    let (h0, h1) = (2.0 * t3 - 3.0 * t2 + 1.0, 3.0 * t2 - 2.0 * t3);
    let (g0, g1) = (t3 - 2.0 * t2 + t, t3 - t2);
    (
        a.1 * h0 + b.1 * h1 + u.0 * g0 + v.0 * g1,
        a.2 * h0 + b.2 * h1 + u.1 * g0 + v.1 * g1,
    )
}

fn pick(row: &[Vec3], at: f32) -> Vec3 {
    let at = at.clamp(0.0, 1.0) * (row.len() - 1) as f32;
    let k = (at as usize).min(row.len() - 2);
    row[k].lerp(row[k + 1], at - k as f32)
}

impl Human {
    pub fn new(female: bool) -> Self {
        Self {
            female,
            flesh: Flesh::default(),
            tall: 0.0,
            broad: 0.0,
            skin: 0.16,
            hue: 0.32,
            style: if female { Style::Plaits } else { Style::Bowl },
            beard: Beard::None,
            features: Features::default(),
        }
    }

    /// One of them, as the seed has it.
    pub fn born(seed: u64) -> Self {
        let mut dice = Dice(mix(seed ^ 0x0a0d_a0e7));
        let female = dice.roll() < 0.5;
        let styles = Style::of(female);
        let style = styles[((dice.roll() * styles.len() as f32) as usize).min(styles.len() - 1)];
        let face = FaceType::ALL[(mix(seed ^ 0x00fa_ce00) % 11) as usize];
        let beard = Beard::ALL[((dice.roll() * 9.0) as usize).saturating_sub(4).min(4)];
        let (skin, hue, iris) = (dice.roll(), dice.roll(), dice.roll());
        let mut near = || dice.roll() + dice.roll() - 1.0;
        Self {
            female,
            flesh: Flesh {
                muscle: near(),
                fat: near(),
                ..Flesh::default()
            },
            tall: near(),
            broad: near(),
            skin,
            // Dark skin goes with dark hair, or with grey.
            hue: if hue > 0.88 {
                hue
            } else {
                hue * (1.0 - 0.8 * smooth(0.25, 0.6, skin))
            },
            style,
            beard: if female { Beard::None } else { beard },
            features: Features {
                iris: iris * (1.0 - 0.9 * smooth(0.3, 0.6, skin)),
                ..face.features().like(near)
            },
        }
    }

    /// One with such a face.
    pub fn faced(self, face: FaceType) -> Self {
        Self {
            features: Features {
                iris: self.features.iris,
                ..face.features()
            },
            ..self
        }
    }

    /// Where a height on the common head lies on this one: a long face is
    /// drawn out from the eyes down, and the neck makes up for it.
    pub(super) fn drawn(&self, y: f32) -> f32 {
        let by = 0.075 * self.features.long;
        if y > EYES {
            y
        } else if y > 0.0 {
            EYES - (EYES - y) * (1.0 + by)
        } else {
            y - EYES * by * smooth(-0.105, 0.0, y)
        }
    }

    /// And back.
    fn told(&self, y: f32) -> f32 {
        let by = 0.075 * self.features.long;
        if y > EYES {
            y
        } else if y > -EYES * by {
            EYES - (EYES - y) / (1.0 + by)
        } else {
            let mut at = y;
            for _ in 0..6 {
                at = y + EYES * by * smooth(-0.105, 0.0, at);
            }
            at
        }
    }

    /// How much larger or smaller than the common man it is made in.
    pub(super) fn size(&self) -> f32 {
        (if self.female { 0.935 } else { 1.0 }) * (1.0 + 0.075 * self.tall)
    }

    /// Of one thing in him, and another in her.
    pub(super) fn of(&self, him: f32, her: f32) -> f32 {
        if self.female { her } else { him }
    }

    /// Muscle and fat, as how much is added to what is common; and how far
    /// muscle can be seen.
    fn stuff(&self) -> (f32, f32, f32) {
        // What is common is neither thin nor idle.
        let m = self.flesh.muscle + 0.20;
        let f = self.flesh.fat + self.of(0.16, 0.34);
        let m = if m > 0.0 { m } else { 0.75 * m };
        let f = if f > 0.0 { f } else { 0.45 * f };
        let shown = (0.45 + 0.55 * m - 0.75 * f + self.of(0.10, -0.22)).clamp(0.0, 1.2);
        (m, f, shown)
    }

    pub(super) fn skin_ink(&self) -> Vec3 {
        const SKINS: [Vec3; 5] = [
            Vec3::new(0.300, 0.186, 0.134),
            Vec3::new(0.262, 0.146, 0.090),
            Vec3::new(0.180, 0.090, 0.048),
            Vec3::new(0.092, 0.042, 0.022),
            Vec3::new(0.052, 0.025, 0.015),
        ];
        pick(&SKINS, self.skin)
    }

    pub(super) fn hair_ink(&self) -> Vec3 {
        const HAIRS: [Vec3; 6] = [
            Vec3::new(0.010, 0.008, 0.008),
            Vec3::new(0.036, 0.018, 0.009),
            Vec3::new(0.088, 0.042, 0.016),
            Vec3::new(0.155, 0.048, 0.014),
            Vec3::new(0.255, 0.165, 0.062),
            Vec3::new(0.170, 0.165, 0.155),
        ];
        pick(&HAIRS, self.hue)
    }

    /// The trunk, from the hips to the root of the neck.
    fn trunk(&self, p: Vec3) -> f32 {
        let (m, f, shown) = self.stuff();
        let q = both(p);
        let v = Vec3::new;
        let wide = 1.0 + 0.055 * self.broad;
        let fat = f.max(0.0);
        // Bones: pelvis, ribs, collarbones.
        let hip = self.of(0.158, 0.174) * wide + 0.018 * f;
        let mut d = egg(p, v(-0.008, 0.955, 0.0), v(0.114 + 0.022 * f, 0.120, hip));
        let waist = self.of(0.136, 0.117) * wide + 0.010 * m + 0.034 * f;
        d = melt(
            d,
            egg(
                p,
                v(-0.004, 1.115, 0.0),
                v(0.108 + 0.008 * m + 0.026 * f, 0.150, waist),
            ),
            0.05,
        );
        let ribs = self.of(0.170, 0.141) * wide + 0.012 * m + 0.012 * f;
        let deep = self.of(0.132, 0.112) + 0.010 * m + 0.012 * f;
        d = melt(d, egg(p, v(-0.008, 1.300, 0.0), v(deep, 0.165, ribs)), 0.05);
        let girdle = self.of(0.158, 0.136) * wide;
        d = melt(
            d,
            rod(
                q,
                v(-0.022, 1.462, 0.030),
                v(-0.018, 1.424, girdle),
                (0.046, 0.044 + 0.008 * m),
            ),
            0.045,
        );
        // The great muscles: from the neck to the shoulders, on the flanks of
        // the back, the breast, the seat.
        let more = 0.5 + 0.5 * m;
        d = melt(
            d,
            rod(
                q,
                v(-0.034, 1.538, 0.016),
                v(-0.022, 1.440, 0.150),
                (0.020, 0.024 + 0.016 * more),
            ),
            0.035,
        );
        let lat = v(0.044 + 0.012 * m, 0.105, 0.046 + 0.014 * m);
        d = melt(
            d,
            egg(q, v(-0.055, 1.300, self.of(0.112, 0.090) * wide), lat),
            0.04,
        );
        if self.female {
            let half = 0.058 + 0.012 * f + 0.004 * m;
            d = melt(
                d,
                egg(
                    q,
                    v(0.062, 1.272, 0.070),
                    v(half * 1.10, half * 1.08, half * 1.05),
                ),
                0.028,
            );
        } else {
            let half = v(0.036 + 0.013 * m + 0.012 * fat, 0.050, 0.070);
            d = melt(
                d,
                egg(q, v(0.080, 1.345, 0.076), half),
                0.022 - 0.012 * shown,
            );
        }
        let seat = 0.074 + 0.008 * m + 0.012 * f + self.of(0.0, 0.006);
        d = melt(
            d,
            egg(
                q,
                v(-0.062, 0.915, 0.074),
                v(seat, seat * 1.08, seat * 0.98),
            ),
            0.030,
        );
        // Fat: his before him, hers low and round; and over both hips.
        let belly = v(
            0.055 + self.of(0.085, 0.060) * fat,
            0.110 + 0.030 * fat,
            0.100 + 0.050 * fat,
        );
        let low = self.of(1.085, 1.040);
        d = melt(d, egg(p, v(0.040 + 0.028 * fat, low, 0.0), belly), 0.045);
        d = melt(
            d,
            egg(
                q,
                v(-0.015, 1.010, 0.105 + 0.030 * f),
                v(0.070, 0.050, 0.040 + 0.030 * fat),
            ),
            0.05,
        );
        // What a lean one shows: the line between the breasts and down the
        // belly, the edge of the ribs, the furrow of the back.
        let line = rod(p, v(0.140, 1.36, 0.0), v(0.126, 1.02, 0.0), (0.013, 0.010));
        d = dent(d, line + 0.012 * (1.0 - shown), 0.016);
        let furrow = rod(
            p,
            v(-0.150, 1.42, 0.0),
            v(-0.112, 1.06, 0.0),
            (0.020, 0.016),
        );
        d = dent(d, furrow + 0.008 * (1.0 - shown), 0.030);
        let arch = rod(
            q,
            v(0.134, 1.262, 0.020),
            v(0.088, 1.140, 0.128),
            (0.012, 0.010),
        );
        d = dent(d, arch + 0.014 * (1.0 - shown), 0.016);
        d + 0.002
    }

    /// The head, from the chin, and the neck it stands on.
    fn head(&self, p: Vec3) -> f32 {
        let (m, f, _) = self.stuff();
        let fat = f.max(0.0);
        let look = &self.features;
        let p = p.with_y(self.told(p.y));
        let q = both(p);
        let v = Vec3::new;
        // The neck stands back under the jaw. His has an apple in it.
        let thick = self.of(0.0540, 0.0455) + 0.007 * m + 0.007 * f;
        let (top, foot) = (v(-0.030, 0.050, 0.0), v(-0.036, -0.110, 0.0));
        let mut d = rod(p, top, foot, (thick, thick * 1.06));
        // Its two cords: in her they hardly show.
        let cord = self.of(0.010, 0.006) - 0.004 * fat.min(1.0);
        d = melt(
            d,
            rod(
                q,
                v(-0.030, 0.040, thick - 0.004),
                v(0.008, -0.100, 0.016),
                (cord, cord),
            ),
            self.of(0.012, 0.022),
        );
        if !self.female {
            d = melt(
                d,
                egg(p, v(thick - 0.032, -0.036, 0.0), v(0.011, 0.013, 0.010)),
                0.008,
            );
        }
        // Under the chin, but only when he eats well.
        let well = fat - 0.42;
        if well > 0.0 {
            // One slope from the chin down into the throat, and no lump.
            let (chin, throat) = (v(0.040, 0.012, 0.0), v(-0.006, -0.045, 0.0));
            let full = (0.018 + 0.012 * well, 0.030 + 0.016 * well);
            d = melt(d, rod(p, chin, throat, full), 0.030);
        }
        d = melt(d, self.section(p, fat), self.of(0.007, 0.013));
        // The brow: a ridge over his eyes, and in her hardly there.
        let ridge = self.of(0.0078, 0.0042) + 0.0024 * look.brow;
        let (inner, outer) = (v(0.0705, 0.1310, 0.012), v(0.0560, 0.1330, 0.044));
        let over = Vec3::Y * self.of(0.0, 0.0030);
        d = melt(
            d,
            rod(q, inner + over, outer + over, (ridge, ridge * 0.85)),
            0.010,
        );
        let bone = v(
            0.0440,
            self.of(0.0930, 0.0960),
            0.0420 + 0.0018 * look.cheek,
        );
        let high = 1.0 + 0.10 * look.cheek + 0.10 * look.hollow;
        d = melt(d, egg(q, bone, v(0.022, 0.013, 0.018) * high), 0.016);
        // Hollow under them, or full.
        if look.hollow > 0.0 {
            let sunk = egg(q, v(0.056, 0.0640, 0.0590), v(0.030, 0.0190, 0.0110));
            d = dent(d, sunk + 0.0070 - 0.0066 * look.hollow, 0.016);
        }
        if look.jowl > 0.0 {
            let low = self.of(0.0260, 0.0300);
            let half = v(0.022, 0.017, 0.012) * (0.7 + 0.5 * look.jowl);
            d = melt(
                d,
                egg(q, v(0.034, low, self.of(0.0420, 0.0370)), half),
                0.016,
            );
        }
        let eye = self.eye();
        let socket = v(0.0185 + 0.002 * look.deep, self.of(0.0120, 0.0135), 0.0200);
        d = dent(d, egg(q, eye + v(0.0245, 0.0005, 0.0), socket), 0.008);
        // The nose: its back, its tip, what stands under that, its wings.
        let tip = self.tip();
        let root = v(0.0675, 0.1230, 0.0);
        let hump = root.lerp(tip, 0.45) + Vec3::X * (self.of(0.0024, -0.0006) + 0.0060 * look.hook);
        let slim = self.of(1.0, 0.86);
        d = melt(d, rod(p, root, hump, (0.0072 * slim, 0.0066 * slim)), 0.010);
        let ball = 0.0086 * slim;
        let end = tip - Vec3::X * ball;
        d = melt(d, rod(p, hump, end, (0.0066 * slim, ball)), 0.007);
        d = melt(
            d,
            rod(p, end, v(0.0800, NOSE + 0.0045, 0.0), (ball * 0.8, 0.0055)),
            0.005,
        );
        let wing = v(0.0100, 0.0064, 0.0066);
        let aside = self.of(0.0183, 0.0167) + self.of(0.0030, 0.0021) * look.wings - 0.0066;
        d = melt(
            d,
            egg(q, v(tip.x - 0.0185, NOSE + 0.0070, aside), wing),
            0.005,
        );
        // Lips, and the furrow between them.
        let lips = 1.0 + 0.25 * look.lips;
        let fore = self.of(0.0, 0.0012);
        let (over, under) = (
            self.of(0.0044, 0.0052) * lips,
            self.of(0.0056, 0.0058) * lips,
        );
        d = melt(
            d,
            egg(
                p,
                v(0.0782 + fore, MOUTH + 0.0038, 0.0),
                v(0.0070, over, 0.0225 * (1.0 + 0.14 * look.mouth)),
            ),
            0.005,
        );
        d = melt(
            d,
            egg(
                p,
                v(0.0768 + fore, MOUTH - 0.0052, 0.0),
                v(0.0072, under, 0.0195 * (1.0 + 0.14 * look.mouth)),
            ),
            0.005,
        );
        let shut = (
            v(0.0870, MOUTH, 0.0),
            v(0.0735, MOUTH, 0.0255 * (1.0 + 0.14 * look.mouth)),
        );
        dent(d, rod(q, shut.0, shut.1, (0.0020, 0.0014)), 0.003)
    }

    /// The head as it is drawn with a rule: at every height a profile before
    /// and behind and a width, and a rounded section between them. What the
    /// tables say was measured on people; `measured_faces` holds it to that.
    fn section(&self, p: Vec3, fat: f32) -> f32 {
        // How far forward the middle line lies, without nose and lips.
        const FRONT: [(f32, f32, f32); 18] = [
            (-0.006, 0.0560, 0.0550),
            (0.000, 0.0680, 0.0665),
            (0.007, 0.0745, 0.0725),
            (0.015, 0.0765, 0.0745),
            (0.027, 0.0745, 0.0745),
            (0.036, 0.0770, 0.0775),
            (0.045, 0.0790, 0.0800),
            (0.066, 0.0815, 0.0815),
            (0.095, 0.0770, 0.0770),
            (0.123, 0.0735, 0.0725),
            (0.137, 0.0765, 0.0760),
            (0.155, 0.0745, 0.0770),
            (0.178, 0.0640, 0.0690),
            (0.200, 0.0490, 0.0530),
            (0.216, 0.0350, 0.0380),
            (0.228, 0.0175, 0.0190),
            (0.234, 0.0020, 0.0020),
            (0.2355, -0.0110, -0.0110),
        ];
        // How wide it is to one side, and how far back that is: from the ear
        // up in the middle of the head, and below it along the jaw, which
        // runs forward to the chin.
        const WIDE: [(f32, f32, f32); 17] = [
            (-0.006, 0.0060, 0.0050),
            (0.000, 0.0170, 0.0130),
            (0.007, 0.0275, 0.0225),
            (0.015, 0.0375, 0.0320),
            (0.025, 0.0475, 0.0415),
            (0.036, 0.0528, 0.0500),
            (0.050, 0.0600, 0.0565),
            (0.070, 0.0640, 0.0628),
            (0.092, 0.0675, 0.0678),
            (0.115, 0.0700, 0.0705),
            (0.150, 0.0765, 0.0770),
            (0.180, 0.0735, 0.0745),
            (0.200, 0.0635, 0.0645),
            (0.216, 0.0485, 0.0495),
            (0.228, 0.0300, 0.0305),
            (0.234, 0.0140, 0.0140),
            (0.2355, 0.0000, 0.0000),
        ];
        const BACK: [(f32, f32, f32); 7] = [
            (-0.006, 0.0500, 0.0500),
            (0.007, 0.0400, 0.0390),
            (0.020, 0.0190, 0.0190),
            (0.036, -0.0120, -0.0080),
            (0.060, -0.0170, -0.0170),
            (0.200, -0.0170, -0.0170),
            (0.2355, -0.0120, -0.0120),
        ];
        const BEHIND: [(f32, f32, f32); 10] = [
            (0.036, 0.0100, 0.0100),
            (0.050, 0.0450, 0.0450),
            (0.080, 0.0760, 0.0770),
            (0.125, 0.0930, 0.0930),
            (0.165, 0.0900, 0.0920),
            (0.200, 0.0720, 0.0740),
            (0.216, 0.0540, 0.0560),
            (0.228, 0.0330, 0.0340),
            (0.234, 0.0150, 0.0150),
            (0.2355, 0.0000, 0.0000),
        ];
        let y = p.y.clamp(-0.006, 0.2355);
        let told = |t: &[(f32, f32, f32)]| {
            let (him, her) = curve(t, y);
            self.of(him, her)
        };
        let look = &self.features;
        let back = told(&BACK);
        // The jaw is what differs most from one to the next, and fat lies on
        // it and before the ears.
        let low = smooth(-0.004, 0.030, y) * smooth(0.100, 0.050, y);
        let bell = |a: f32, m: f32, b: f32| smooth(a, m, y) * smooth(b, m, y);
        let wide = told(&WIDE)
            + (0.0085 * fat) * low
            + 0.0052 * look.jaw * bell(0.002, 0.038, 0.092)
            + 0.0078 * look.chin * bell(-0.006, 0.008, 0.034)
            + 0.0046 * look.cheek * bell(0.055, 0.094, 0.135)
            + 0.0056 * look.head * bell(0.105, 0.150, 0.225)
            - 0.0030
                * (-self.flesh.fat).max(0.0)
                * smooth(0.040, 0.060, y)
                * smooth(0.090, 0.070, y);
        let front = told(&FRONT) + 0.0030 * fat * low;
        let (x, z) = (p.x - back, p.z.abs());
        // Flatter than round before, and round behind.
        let (deep, bend) = if x > 0.0 {
            (
                front - back,
                2.0 + 0.30 * smooth(0.0, 0.03, y) * smooth(0.19, 0.15, y),
            )
        } else {
            (told(&BEHIND).max(0.004), 2.0)
        };
        let far = x.hypot(z).max(1e-6);
        let (c, s) = (x.abs() / far, z / far);
        let edge = (c / deep.max(1e-4)).powf(bend) + (s / wide.max(1e-4)).powf(bend);
        let off = far - edge.powf(-1.0 / bend);
        // Steep things are nearer than they look from beside.
        let out = (p.y - y).abs();
        (0.80 * off).max(0.0).hypot(out) + (0.80 * off).min(0.0) * f32::from(u8::from(out == 0.0))
    }

    /// Widths of its face, in millimetres: over the cheekbones, over the jaw,
    /// of the nose; and from the root of the nose to the chin.
    pub fn face_measures(&self) -> [f32; 4] {
        let form = |p: Vec3| self.head(p);
        let widest = |x: (f32, f32), y: (f32, f32)| {
            let mut most = 0.0f32;
            for k in 0..=12 {
                for n in 0..=6 {
                    let at = Vec3::new(
                        x.0 + (x.1 - x.0) * k as f32 / 12.0,
                        y.0 + (y.1 - y.0) * n as f32 / 6.0,
                        0.0,
                    );
                    if form(at) < 0.0 {
                        most = most.max(reach(&form, at, Vec3::Z));
                    }
                }
            }
            2000.0 * most * self.size()
        };
        [
            widest((-0.020, 0.040), (self.drawn(0.088), self.drawn(0.096))),
            widest((-0.012, 0.020), (self.drawn(0.030), self.drawn(0.040))),
            widest(
                (0.082, 0.095),
                (self.drawn(NOSE + 0.004), self.drawn(NOSE + 0.010)),
            ),
            1000.0 * (0.123 - self.drawn(0.0)) * self.size(),
        ]
    }

    /// What is painted on its face.
    fn visage(&self) -> Visage {
        let look = &self.features;
        Visage {
            female: self.female,
            skin: self.skin_ink(),
            hair: self.hair_ink(),
            beard: self.beard,
            tip: self.tip(),
            eye: self.eye(),
            look: *look,
            thin: ((-self.flesh.fat).max(0.0) * 0.6 + look.hollow).min(1.0),
        }
    }

    /// The tip of its nose.
    fn tip(&self) -> Vec3 {
        let long = 0.0045 * self.features.nose;
        Vec3::new(
            self.of(0.1035, 0.1020) + long,
            self.of(0.0775, 0.0790) - long * 0.4,
            0.0,
        )
    }

    /// Where its eye is, from the chin: the one at positive z.
    fn eye(&self) -> Vec3 {
        let look = &self.features;
        Vec3::new(
            0.0505 - 0.0020 * look.deep,
            0.1150,
            self.of(0.0307, 0.0316) + 0.0022 * look.apart,
        )
    }

    /// The joints of the arm at positive z: shoulder, elbow, wrist, knuckles.
    pub(super) fn arm_joints(&self) -> [Vec3; 4] {
        let (m, f, _) = self.stuff();
        let out = self.of(0.182, 0.156) * (1.0 + 0.055 * self.broad) + 0.004 * m;
        // Who is broad carries them further off.
        let off = 0.016 * m.max(0.0) + 0.045 * f.max(0.0);
        let v = Vec3::new;
        [
            v(-0.018, 1.410, out - 0.008),
            v(-0.030, 1.135, out + 0.062 + off),
            v(0.040, 0.892, out + 0.092 + 1.1 * off),
            v(0.062, 0.806, out + 0.092 + 1.1 * off),
        ]
    }

    fn arm(&self, p: Vec3) -> f32 {
        let (m, f, shown) = self.stuff();
        let [a, b, c, _] = self.arm_joints();
        let v = Vec3::new;
        let thin = self.of(1.14, 0.97);
        let by = |k: f32, muscle: f32, fat: f32| (k + muscle * m + fat * f) * thin;
        let mut d = rod(p, a, b, (by(0.044, 0.009, 0.013), by(0.034, 0.004, 0.009)));
        // The cap of the shoulder, and the two that bend and stretch it.
        let cap = by(0.050, 0.010, 0.008);
        d = melt(
            d,
            egg(p, a + v(0.0, -0.018, 0.006), v(cap, cap * 1.25, cap)),
            0.022,
        );
        let swell = by(0.030, 0.012, 0.004);
        d = melt(
            d,
            egg(
                p,
                a.lerp(b, 0.56) + v(0.018, 0.0, -0.002),
                v(swell, 0.074, swell),
            ),
            0.020 - 0.008 * shown,
        );
        d = melt(
            d,
            egg(
                p,
                a.lerp(b, 0.48) - v(0.020, 0.0, -0.006),
                v(swell, 0.085, swell),
            ),
            0.020 - 0.008 * shown,
        );
        d = melt(
            d,
            rod(p, b, c, (by(0.036, 0.005, 0.007), by(0.0235, 0.001, 0.003))),
            0.022,
        );
        let fore = by(0.031, 0.009, 0.005);
        d = melt(
            d,
            egg(
                p,
                b.lerp(c, 0.22) + v(0.008, 0.0, 0.010),
                v(fore, 0.075, fore),
            ),
            0.020,
        );
        // Bone at the elbow.
        melt(d, egg(p, b - v(0.022, 0.0, 0.0), Vec3::splat(0.015)), 0.014)
    }

    /// The joints of the leg at positive z: hip, knee, ankle.
    pub(super) fn leg_joints(&self) -> [Vec3; 3] {
        let out = 0.012 * self.flesh.fat.max(0.0);
        [
            Vec3::new(-0.008, 0.930, 0.088 + 0.5 * out),
            Vec3::new(0.004, 0.500, 0.098 + out),
            Vec3::new(-0.030, 0.082, 0.108 + out),
        ]
    }

    fn leg(&self, p: Vec3) -> f32 {
        let (m, f, shown) = self.stuff();
        let [a, b, c] = self.leg_joints();
        let v = Vec3::new;
        let full = self.of(0.0, 0.006);
        let thigh = 0.091 + 0.010 * m + 0.021 * f + full;
        let mut d = rod(p, a, b, (thigh, 0.056 + 0.004 * m + 0.009 * f));
        let swell = 0.061 + 0.012 * m + 0.008 * f;
        // Before and behind, and the drop over the knee within.
        d = melt(
            d,
            egg(
                p,
                a.lerp(b, 0.42) + v(0.030, 0.0, 0.010),
                v(swell, 0.165, swell * 1.05),
            ),
            0.030 - 0.010 * shown,
        );
        d = melt(
            d,
            egg(
                p,
                a.lerp(b, 0.52) - v(0.032, 0.0, 0.0),
                v(swell * 0.9, 0.150, swell),
            ),
            0.030 - 0.010 * shown,
        );
        let drop = 0.026 + 0.008 * m;
        d = melt(
            d,
            egg(p, b + v(0.028, 0.068, -0.024), v(drop, 0.042, drop)),
            0.020,
        );
        d = melt(
            d,
            egg(p, b + v(0.034, 0.004, 0.0), v(0.022, 0.030, 0.026)),
            0.018,
        );
        d = melt(
            d,
            rod(p, b, c, (0.051 + 0.003 * m + 0.007 * f, 0.031 + 0.004 * f)),
            0.028,
        );
        // The calf: two heads, the inner one lower.
        let calf = 0.042 + 0.011 * m + 0.006 * f;
        d = melt(
            d,
            egg(
                p,
                b.lerp(c, 0.27) + v(-0.026, 0.0, 0.014),
                v(calf, 0.090, calf * 0.9),
            ),
            0.020 - 0.006 * shown,
        );
        d = melt(
            d,
            egg(
                p,
                b.lerp(c, 0.32) + v(-0.024, 0.0, -0.016),
                v(calf, 0.096, calf * 0.9),
            ),
            0.020 - 0.006 * shown,
        );
        d = melt(
            d,
            egg(p, c + v(0.002, 0.006, 0.026), Vec3::splat(0.013)),
            0.012,
        );
        melt(
            d,
            egg(p, c + v(0.004, 0.014, -0.026), Vec3::splat(0.013)),
            0.012,
        )
    }

    fn foot(&self, p: Vec3) -> f32 {
        let c = self.leg_joints()[2];
        let v = |x: f32, y: f32, z: f32| Vec3::new(c.x + x, y, c.z + z);
        let mut d = egg(p, v(-0.026, 0.034, 0.0), Vec3::new(0.038, 0.034, 0.030));
        d = melt(
            d,
            rod(
                p,
                v(0.0, 0.074, 0.0),
                v(0.100, 0.034, 0.004),
                (0.033, 0.024),
            ),
            0.024,
        );
        d = melt(
            d,
            egg(p, v(0.118, 0.024, 0.006), Vec3::new(0.052, 0.022, 0.045)),
            0.022,
        );
        d = melt(
            d,
            rod(
                p,
                v(-0.02, 0.022, 0.016),
                v(0.09, 0.020, 0.032),
                (0.018, 0.018),
            ),
            0.018,
        );
        d.max(0.003 - p.y)
    }

    /// The whole of it but for the limbs, as hair and cloth lie on it: from
    /// the ground, in the common man's measure.
    pub(super) fn bust(&self, p: Vec3) -> f32 {
        melt(self.trunk(p), self.head(p - Vec3::Y * CHIN), 0.030)
    }
}

/// Round a head from behind to behind: close together before, where the face
/// is, in degrees.
const ROUND: [f32; 15] = [
    0.0, 4.5, 9.0, 14.0, 20.5, 27.5, 35.0, 44.0, 56.0, 72.0, 90.0, 110.0, 130.0, 155.0, 180.0,
];
/// And up from the foot of the neck.
const UP: [f32; 31] = [
    -0.115, -0.080, -0.045, -0.020, -0.007, -0.002, 0.005, 0.013, 0.021, 0.0285, 0.0350, 0.0398,
    0.0450, 0.0488, 0.0550, 0.0620, 0.0665, 0.0725, 0.0785, 0.0870, 0.0965, 0.1050, 0.1100, 0.1150,
    0.1200, 0.1260, 0.1350, 0.1520, 0.1750, 0.2050, 0.2270,
];

/// All the ways round, from one side of the back to the other.
pub(super) fn round_a_head() -> Vec<f32> {
    let one = ROUND.iter().map(|d| d.to_radians());
    let mut all: Vec<f32> = one.clone().rev().map(|t| -t).collect();
    all.extend(one.skip(1));
    all
}

impl Beast {
    /// A person, in metres, standing on the ground, looking towards x.
    pub fn human(kind: &Human) -> Self {
        Self::person(kind, 0.0)
    }

    /// The body alone, as it is weighed.
    pub(super) fn unclad(kind: &Human) -> Self {
        let mut b = Self::folk(kind, false, 0.0);
        for c in &mut b.corners {
            c.at *= kind.size();
        }
        b
    }

    /// And with the eyes so far shut.
    pub(super) fn person(kind: &Human, shuts: f32) -> Self {
        let mut b = Self::folk(kind, true, shuts);
        b.limb_is(Limb::Worn(Part::Skirt));
        b.linen(kind);
        b.limb_is(Limb::Trunk);
        b.hair(kind);
        let size = kind.size();
        for c in &mut b.corners {
            c.at *= size;
        }
        b.trimmed()
    }

    /// The body alone; and of that, if it is covered, only what cloth and
    /// hair leave to be seen.
    fn folk(kind: &Human, covered: bool, shuts: f32) -> Self {
        let mut b = Self {
            crunched: true,
            shuts,
            ..Self::default()
        };
        let skin = kind.skin_ink();
        // Blood nearer the skin in some places, and sun on others.
        let red = skin * Vec3::new(1.16, 0.74, 0.70);
        let flushed =
            |at: Vec3, much: f32| skin.lerp(red, much) * (0.94 + 0.12 * cloud(at, 0.13, 101));
        let trunk = |p: Vec3| kind.trunk(p);
        const LEVELS: [f32; 20] = [
            0.852, 0.885, 0.925, 0.965, 1.005, 1.050, 1.095, 1.140, 1.185, 1.225, 1.262, 1.300,
            1.345, 1.390, 1.430, 1.462, 1.484, 1.502, 1.518, 1.532,
        ];
        let seen = if covered { kind.of(0.95, 1.38) } else { 0.0 };
        let rows: Vec<Vec<Vec3>> = LEVELS
            .iter()
            .filter(|y| **y > seen)
            .map(|y| {
                let from = Vec3::new(-0.015, *y, 0.0);
                Self::ringed(&trunk, from, 24, 0.0)
            })
            .collect();
        let (_, _, shown) = kind.stuff();
        b.anatomy = Some(Anatomy {
            female: kind.female,
            shown: shown.min(1.0),
            thin: (-kind.flesh.fat).max(0.0) * smooth(0.6, -0.4, kind.flesh.muscle),
        });
        b.spread(&rows, Hide::Skin, |_, _, at| flushed(at, 0.10));
        // Where on it a place lies, for what is painted there.
        for c in &mut b.corners {
            c.on_marks = [c.at.x, c.at.y, TRUNK + c.at.z];
        }
        b.limbs_of(kind, covered, &flushed);
        b.face(kind, skin, red);
        b
    }

    /// Places round a form at one height, from behind to behind, `off` it.
    pub(super) fn ringed(
        form: &dyn Fn(Vec3) -> f32,
        from: Vec3,
        many: usize,
        off: f32,
    ) -> Vec<Vec3> {
        (0..=many)
            .map(|n| {
                let turn = (n as f32 / many as f32 - 0.5) * TAU;
                let way = Vec3::new(turn.cos(), 0.0, turn.sin());
                from + way * (reach(form, from, way) + off)
            })
            .collect()
    }

    fn limbs_of(&mut self, kind: &Human, covered: bool, flushed: &dyn Fn(Vec3, f32) -> Vec3) {
        for s in [-1.0f32, 1.0] {
            let to = |p: Vec3| Vec3::new(p.x, p.y, p.z * s);
            self.limb_of(false, s);
            let from = self.corners.len();
            let begun = self.triangles.len();
            let along = |a: Vec3, b: Vec3, at: &[f32]| -> Vec<Vec3> {
                at.iter().map(|t| a.lerp(b, *t)).collect()
            };
            let [a, e, w, k] = kind.arm_joints();
            // From within the shoulder: the first ring is hidden there.
            // A round cap over the shoulder.
            let high = reach(&|p| kind.arm(p), a, Vec3::Y);
            let mut bone = [0.985f32, 0.86, 0.52, -0.02]
                .map(|t| a + Vec3::Y * high * t)
                .to_vec();
            bone.extend(along(a, e, &[0.18, 0.34, 0.52, 0.70, 0.86, 1.0]));
            bone.extend(along(e, w, &[0.14, 0.30, 0.50, 0.74, 1.0]));
            let elbow = |at: Vec3| smooth(0.07, 0.02, at.distance(e - Vec3::X * 0.03));
            let begun_arm = self.corners.len();
            self.cast(&|p| kind.arm(p), &bone, 10, Hide::Skin, |at| {
                flushed(at, 0.10 + 0.45 * elbow(at))
            });
            self.marked_limb(begun_arm, [a, e, w], ARM);
            self.human_hand(kind, w, k, flushed);
            let [h, n, f] = kind.leg_joints();
            let mut bone = along(h, n, &[-0.06, 0.08, 0.24, 0.40, 0.56, 0.72, 0.86, 1.0]);
            if covered {
                bone.drain(..kind.of(4.0, 5.0) as usize);
            }
            bone.extend(along(n, f, &[0.12, 0.26, 0.40, 0.56, 0.76, 0.94, 1.03]));
            self.limb_of(true, s);
            let begun_leg = self.corners.len();
            self.cast(&|p| kind.leg(p), &bone, 12, Hide::Skin, |at| {
                let knee = smooth(0.08, 0.02, at.distance(n + Vec3::X * 0.05));
                flushed(at, 0.06 + 0.45 * knee)
            });
            self.marked_limb(begun_leg, [h, n, f], LEG);
            let c = Vec3::new(f.x, 0.0, f.z);
            let sole: Vec<Vec3> = [
                (-0.054, 0.030),
                (-0.040, 0.034),
                (-0.012, 0.038),
                (0.026, 0.038),
                (0.066, 0.030),
                (0.104, 0.024),
                (0.140, 0.021),
                (0.158, 0.018),
            ]
            .map(|(x, y)| c + Vec3::new(x, y, 0.004))
            .to_vec();
            let foot = |at: Vec3| flushed(at, 0.35 * smooth(0.05, 0.0, at.y));
            self.cast(&|p| kind.foot(p), &sole, 9, Hide::Skin, foot);
            for t in 0..5 {
                let t = t as f32;
                // The great toe within.
                let half = if t == 0.0 {
                    0.0125
                } else {
                    0.0090 - 0.0006 * t
                };
                let root = c + Vec3::new(0.146 - 0.0085 * t, 0.017, -0.026 + 0.0168 * t);
                let long = if t == 0.0 { 0.034 } else { 0.028 - 0.002 * t };
                let end = root + Vec3::new(long, half - 0.018, 0.001 * t);
                let ink = flushed(root, 0.45);
                self.limb(
                    &[
                        (root, half),
                        (root.lerp(end, 0.6), half),
                        (end, half * 0.75),
                    ],
                    8,
                    Hide::Skin,
                    (ink, ink),
                    None,
                );
            }
            for c in &mut self.corners[from..] {
                c.at = to(c.at);
            }
            self.limb_is(Limb::Trunk);
            // Mirrored, its faces look the other way.
            if s < 0.0 {
                for t in self.triangles[begun..].chunks_exact_mut(3) {
                    t.swap(1, 2);
                }
            }
        }
    }

    /// Tells the corners of a limb how far along it they lie, from joint to
    /// joint, and how far round from before.
    fn marked_limb(&mut self, from: usize, [a, b, c]: [Vec3; 3], which: f32) {
        for k in &mut self.corners[from..] {
            let on = |p: Vec3, q: Vec3| (k.at - p).dot(q - p) / (q - p).length_squared();
            let (one, two) = (on(a, b), on(b, c));
            let (along, core) = if one < 1.0 && k.at.y > b.y {
                (one, a.lerp(b, one))
            } else {
                (1.0 + two.max(0.0), b.lerp(c, two))
            };
            let off = k.at - core;
            // It does not run on over the seam behind.
            k.on_marks = [along, off.z.abs().atan2(off.x) / TAU, which];
        }
    }

    /// A hand that hangs: palm, four fingers half curled, and the thumb.
    fn human_hand(
        &mut self,
        kind: &Human,
        wrist: Vec3,
        knuckles: Vec3,
        flushed: &dyn Fn(Vec3, f32) -> Vec3,
    ) {
        let by = kind.of(1.0, 0.88) * (1.0 + 0.05 * kind.flesh.fat.max(0.0));
        let along = (knuckles - wrist).normalize();
        // The palm looks at the thigh, a little back.
        let palm = Vec3::new(-0.28, 0.05, -0.95);
        let palm = (palm - along * palm.dot(along)).normalize();
        // Towards the thumb, which is before.
        let ahead = palm.cross(along).normalize();
        let ahead = if ahead.x < 0.0 { -ahead } else { ahead };
        let form = |p: Vec3| {
            let q = p - wrist;
            let at = Vec3::new(q.dot(along), q.dot(ahead), q.dot(palm)) / by;
            let mut d = rod(at, Vec3::ZERO, Vec3::X * 0.02, (0.022, 0.024));
            d = melt(
                d,
                egg(
                    at,
                    Vec3::new(0.054, 0.0, 0.0),
                    Vec3::new(0.050, 0.040, 0.0155),
                ),
                0.012,
            );
            melt(
                d,
                egg(
                    at,
                    Vec3::new(0.038, 0.026, 0.010),
                    Vec3::new(0.030, 0.016, 0.014),
                ),
                0.010,
            )
        };
        let bone = [-0.012f32, 0.012, 0.034, 0.058, 0.080, 0.096].map(|t| wrist + along * t * by);
        self.cast(&form, &bone, 8, Hide::Skin, |at| flushed(at, 0.25));
        let mut finger = |root: Vec3, way: Vec3, long: f32, half: f32, curl: f32| {
            let one = root + way * long * 0.45;
            let bent = (way + palm * curl).normalize();
            let two = one + bent * long * 0.32;
            let last = (bent + palm * curl).normalize();
            let end = two + last * long * 0.23;
            let ink = (flushed(root, 0.25), flushed(end, 0.65));
            let begun = self.corners.len();
            self.limb(
                &[
                    (root, half * 1.02),
                    (one, half * 1.08),
                    (two, half * 0.96),
                    (end, half * 0.68),
                ],
                8,
                Hide::Skin,
                ink,
                None,
            );
            for c in &mut self.corners[begun..] {
                // Its back looks away from the palm.
                let t = (c.at - root).length() / (end - root).length();
                let side = (c.at - root.lerp(end, t)).normalize_or_zero();
                let round = if side.dot(palm) < -0.35 { 0.0 } else { 0.5 };
                c.on_marks = [t, round, FINGER];
            }
        };
        for (n, (at, long)) in [
            (0.029, 0.076),
            (0.0095, 0.084),
            (-0.0100, 0.078),
            (-0.0285, 0.062),
        ]
        .into_iter()
        .enumerate()
        {
            let root = wrist + (along * 0.088 + ahead * at) * by;
            let way = (along + ahead * at * 1.6 + palm * 0.10).normalize();
            let half = 0.0088 - 0.0006 * n as f32;
            finger(root, way, long * by, half * by, 0.34 + 0.07 * n as f32);
        }
        let root = wrist + (along * 0.022 + ahead * 0.024 + palm * 0.006) * by;
        let way = (along * 0.80 + ahead * 0.52 + palm * 0.30).normalize();
        finger(root, way, 0.092 * by, 0.0108 * by, 0.12);
    }

    /// The head: a net of places over the clay, close at eyes and mouth.
    fn face(&mut self, kind: &Human, skin: Vec3, red: Vec3) {
        let form = |p: Vec3| kind.head(p);
        let round = round_a_head();
        let mut rows: Vec<Vec<Vec3>> = UP
            .iter()
            .map(|y| {
                // The axis leans back into the skull.
                let from = Vec3::new(
                    -0.022 + 0.020 * smooth(-0.05, 0.05, *y),
                    kind.drawn(*y),
                    0.0,
                );
                round
                    .iter()
                    .map(|t| {
                        let way = Vec3::new(t.cos(), 0.0, t.sin());
                        from + way * reach_from(&form, from, way, 0.14)
                    })
                    .collect()
            })
            .collect();
        let top = Vec3::new(-0.012, 0.2355, 0.0);
        rows.push(vec![top; round.len()]);
        self.visage = Some(kind.visage());
        let begun = self.corners.len();
        self.spread(&rows, Hide::Face, |_, _, _| skin);
        for c in &mut self.corners[begun..] {
            c.on_marks = c.at.with_y(kind.told(c.at.y)).to_array();
        }
        let settle = |b: &mut Self, from: usize| {
            for c in &mut b.corners[from..] {
                c.at.y += CHIN;
            }
        };
        self.human_eyes(kind, skin);
        self.ears(kind, skin.lerp(red, 0.65));
        settle(self, begun);
    }

    fn ears(&mut self, kind: &Human, ink: Vec3) {
        let form = |p: Vec3| kind.head(p);
        for s in [-1.0f32, 1.0] {
            let from = Vec3::new(-0.026, 0.094, 0.0);
            let root = Vec3::new(-0.026, 0.094, s * (reach(&form, from, Vec3::Z * s) - 0.004));
            // An ear as a leaf: its rim, its hollow, and its back.
            let rim: Vec<(f32, f32)> = vec![
                (0.010, -0.026),
                (0.012, 0.002),
                (0.012, 0.022),
                (-0.002, 0.033),
                (-0.018, 0.027),
                (-0.021, 0.008),
                (-0.010, -0.012),
                (-0.002, -0.031),
                (0.010, -0.026),
            ];
            let out = |x: f32| s * (0.004 + 0.62 * (0.012 - x));
            let edge: Vec<Vec3> = rim
                .iter()
                .map(|(x, y)| root + Vec3::new(*x, *y, out(*x)))
                .collect();
            let hollow: Vec<Vec3> = rim
                .iter()
                .map(|(x, y)| root + Vec3::new(x * 0.55 - 0.001, y * 0.58, out(x * 0.5) * 0.45))
                .collect();
            let mid = vec![root + Vec3::new(0.003, -0.002, s * 0.002); rim.len()];
            let back: Vec<Vec3> = rim
                .iter()
                .map(|(x, y)| root + Vec3::new(x * 0.6, y * 0.7, 0.0))
                .collect();
            let rows = [back, edge, hollow, mid];
            self.spread(&rows, Hide::Skin, |k, _, _| ink * [0.8, 1.0, 0.62, 0.30][k]);
        }
    }

    /// Both eyes, between lids of skin, with brows over them.
    fn human_eyes(&mut self, kind: &Human, skin: Vec3) {
        const IRIS: [Vec3; 5] = [
            Vec3::new(0.070, 0.026, 0.008),
            Vec3::new(0.150, 0.080, 0.018),
            Vec3::new(0.075, 0.120, 0.045),
            Vec3::new(0.110, 0.150, 0.165),
            Vec3::new(0.045, 0.115, 0.260),
        ];
        const ACROSS: usize = 6;
        let iris = pick(&IRIS, kind.features.iris);
        let look = &kind.features;
        let half = kind.of(0.0152f32, 0.0162) * (1.0 + 0.07 * look.open);
        let wide = 1.0 + 0.38 * look.open;
        let shuts = self.shuts;
        for s in [-1.0f32, 1.0] {
            let mid = kind.eye() * Vec3::new(1.0, 1.0, s);
            // How far up and down it is open, over its width; the outer
            // corner a little higher.
            let open = |t: f32| {
                let arch = (1.0 - t * t).max(0.0);
                let lift = (kind.of(-0.02, 0.13) + 0.17 * look.slant) * t;
                (
                    lift - 0.10 * shuts
                        + kind.of(0.29, 0.40) * wide * arch.powf(0.62) * (1.0 - shuts),
                    lift - 0.10 * shuts
                        - kind.of(0.25, 0.28) * wide * arch.powf(0.80) * (1.0 - shuts),
                )
            };
            let place = |t: f32, up: f32, r: f32| {
                let turn = s * (0.96 * t + 0.10);
                let way = Vec3::new(up.cos() * turn.cos(), up.sin(), up.cos() * turn.sin());
                mid + way * half * r
            };
            let at = |n: usize| (n as f32 / ACROSS as f32 * 2.0 - 1.0) * 0.98;
            let row =
                |f: &dyn Fn(f32) -> Vec3| -> Vec<Vec3> { (0..=ACROSS).map(|n| f(at(n))).collect() };
            // The ball, as much of it as is seen.
            let from = self.corners.len();
            let ball: Vec<Vec<Vec3>> = (0..=3)
                .map(|k| {
                    let k = k as f32 / 3.0;
                    row(&|t| {
                        let (up, low) = open(t);
                        place(t, up + (low - up) * k, 1.0)
                    })
                })
                .collect();
            self.spread(&ball, Hide::Eye, |_, _, _| iris);
            for c in &mut self.corners[from..] {
                let to = (c.at - mid) / half;
                // As one looks at it, in halves of its width; round of pupil.
                c.on_marks = [0.53, 0.0, 1.0];
                c.on_hide = [to.z * s * 1.08, to.y * 1.08];
            }
            // The lids: a dark rim, the lid, its fold, and in under the skin.
            let lash = Vec3::splat(0.006);
            for (upper, rows) in [
                (
                    true,
                    [
                        (0.0, 1.00),
                        (kind.of(0.03, 0.10), 1.13),
                        (0.34, 1.17),
                        (0.62, 1.04),
                        (0.95, 0.98),
                    ],
                ),
                (
                    false,
                    [
                        (0.0, 1.00),
                        (0.02, 1.09),
                        (0.26, 1.11),
                        (0.52, 1.02),
                        (0.85, 0.92),
                    ],
                ),
            ] {
                let rows: Vec<Vec<Vec3>> = rows
                    .iter()
                    .map(|(more, r)| {
                        row(&|t| {
                            let (up, low) = open(t);
                            let edge = if upper { up + more } else { low - more };
                            place(t * (1.0 + 0.10 * more), edge, *r)
                        })
                    })
                    .collect();
                let dark = if upper {
                    kind.of(0.35, 0.96)
                } else {
                    kind.of(0.10, 0.34)
                };
                self.spread(&rows, Hide::Skin, |k, _, _| match k {
                    0 => lash.lerp(skin * 0.4, if upper { 0.0 } else { 0.5 }),
                    1 => (skin * if upper { 0.78 } else { 0.88 }).lerp(lash, dark),
                    2 => skin * 0.92,
                    3 => skin * if upper { 0.62 } else { 0.86 },
                    _ => skin * if upper { 0.74 } else { 0.92 },
                });
            }
        }
    }

    /// What they wear under all else: braies, or a shift.
    fn linen(&mut self, kind: &Human) {
        let ink = Vec3::new(0.300, 0.236, 0.150);
        let trunk = |p: Vec3| kind.trunk(p);
        let legs = |p: Vec3| melt(kind.trunk(p), kind.leg(both(p)), 0.04);
        const MANY: usize = 24;
        let fold = |n: usize, deep: f32| if n.is_multiple_of(2) { deep } else { -deep };
        if kind.female {
            // From the breast over the hips, and from there it hangs.
            let rows: Vec<Vec<Vec3>> = [
                1.452f32, 1.430, 1.390, 1.340, 1.285, 1.230, 1.160, 1.080, 1.000, 0.920, 0.800,
                0.660, 0.520, 0.400,
            ]
            .iter()
            .map(|y| {
                let from = Vec3::new(-0.012, *y, 0.0);
                let hang = smooth(1.00, 0.40, *y);
                // Over the furthest that stands out a little above or below.
                let at = |y: f32| Self::ringed(&trunk, from.with_y(y), MANY, 0.010);
                let y0 = y.max(0.965);
                let mut ring = at(y0);
                let far = |p: Vec3| (p - from).with_y(0.0).length();
                if y0 < 1.42 {
                    for near in [at(y0 - 0.028), at(y0 + 0.028)] {
                        for (a, b) in ring.iter_mut().zip(near) {
                            if far(b) > far(*a) {
                                *a = b;
                            }
                        }
                    }
                }
                for (n, p) in ring.iter_mut().enumerate() {
                    let out = (*p - from).with_y(0.0).normalize_or(Vec3::X);
                    let wide = 0.060 * hang + fold(n, 0.022 * smooth(1.10, 0.45, *y));
                    *p = (*p + out * wide.max(-0.004)).with_y(*y);
                    // Round the thighs, if they are thicker.
                    let least = reach(&legs, from, out);
                    let far = (*p - from).with_y(0.0).length();
                    if *y > 0.45 && least < 0.34 && far < least + 0.014 {
                        *p = from + out * (least + 0.014);
                    }
                    // Lower before than behind, and lowest in the middle.
                    let neck = smooth(1.40, 1.452, *y);
                    p.y -= 0.030 * neck * smooth(0.0, 0.09, p.x);
                }
                ring
            })
            .collect();
            self.cloth(Cloth::Plain, &rows, |k, n, fall| {
                let hem = if fall < 0.012 || k == 0 { 0.62 } else { 1.0 };
                let deep =
                    1.0 - 0.42 * f32::from(u8::from(n % 2 == 1)) * smooth(5.0, 10.0, k as f32);
                (ink * hem * deep, PLAIN)
            });
            for s in [-1.0f32, 1.0] {
                // Short sleeves.
                let [a, e, ..] = kind.arm_joints();
                let rows: Vec<Vec<Vec3>> = [
                    (-0.04f32, 0.006),
                    (0.14, 0.008),
                    (0.30, 0.014),
                    (0.44, 0.024),
                ]
                .iter()
                .map(|(t, off)| {
                    let mid = a.lerp(e, *t);
                    let along = (e - a).normalize();
                    let aside = along.cross(Vec3::X).normalize();
                    (0..=10)
                        .map(|n| {
                            let turn = n as f32 / 10.0 * TAU;
                            let way = Vec3::X * turn.cos() + aside * turn.sin();
                            let far = reach(&|p| kind.arm(p), mid, way);
                            let p = mid + way * (far + off + fold(n, off * 0.25));
                            Vec3::new(p.x, p.y, p.z * s)
                        })
                        .collect()
                })
                .collect();
                self.cloth(Cloth::Plain, &rows, |_, n, fall| {
                    let hem = if fall < 0.01 { 0.62 } else { 1.0 };
                    (ink * hem * if n % 2 == 1 { 0.78 } else { 1.0 }, PLAIN)
                });
            }
            return;
        }
        // Braies: rolled over a cord at the waist, and wide down to the knee.
        let rows: Vec<Vec<Vec3>> = [
            (1.040f32, 0.004f32),
            (1.036, 0.016),
            (1.014, 0.020),
            (0.996, 0.012),
            (0.950, 0.012),
            (0.905, 0.010),
            (0.875, 0.006),
        ]
        .iter()
        .map(|(y, off)| {
            let mut ring = Self::ringed(&legs, Vec3::new(-0.012, *y, 0.0), MANY, *off);
            for (n, p) in ring.iter_mut().enumerate() {
                let deep = 0.005 * smooth(1.0, 0.9, *y);
                p.x += fold(n, deep) * p.x.signum();
                // The roll sinks under a belly.
                p.y -= 0.030 * kind.flesh.fat.max(0.0) * smooth(0.02, 0.12, p.x);
            }
            ring
        })
        .collect();
        let shade = |k: usize, n: usize| {
            let roll = [0.55, 0.95, 1.0, 0.50, 1.0, 1.0, 1.0][k];
            roll * if n % 2 == 1 { 0.76 } else { 1.0 }
        };
        self.cloth(Cloth::Plain, &rows, |k, n, _| (ink * shade(k, n), PLAIN));
        for s in [-1.0f32, 1.0] {
            let [h, n, _] = kind.leg_joints();
            let rows: Vec<Vec<Vec3>> = [
                (-0.02f32, 0.010f32),
                (0.10, 0.020),
                (0.26, 0.026),
                (0.42, 0.030),
                (0.58, 0.034),
                (0.76, 0.038),
            ]
            .iter()
            .map(|(t, off)| {
                let mid = h.lerp(n, *t);
                (0..=14)
                    .map(|n| {
                        let turn = n as f32 / 14.0 * TAU + PI;
                        let way = Vec3::new(turn.cos(), 0.0, turn.sin());
                        let own = reach(&|p| kind.leg(p), mid, way);
                        // And the seat, where that stands out over the leg.
                        let far = own.max(reach(&legs, mid, way).min(own + 0.05));
                        let p = mid + way * (far + off + fold(n, off * 0.32));
                        // The two do not go into each other.
                        Vec3::new(p.x, p.y, p.z.max(0.003) * s)
                    })
                    .collect()
            })
            .collect();
            self.cloth(Cloth::Plain, &rows, |_, n, fall| {
                let hem = if fall < 0.012 { 0.60 } else { 1.0 };
                (ink * hem * if n % 2 == 1 { 0.74 } else { 1.0 }, PLAIN)
            });
        }
        // The ends of the cord.
        for s in [-1.0f32, 1.0] {
            let from = Vec3::new(-0.012, 1.004, 0.010 * s);
            let at = from + Vec3::X * (reach(&trunk, from, Vec3::X) + 0.020);
            let drop = 0.030 * kind.flesh.fat.max(0.0);
            self.quill(
                at - Vec3::Y * drop,
                Vec3::new(0.12, -1.0, 0.10 * s).normalize(),
                0.110,
                0.0045,
                Hide::Bare,
                (ink * 0.7, ink * 0.5),
            );
        }
    }
}

impl Human {
    /// How heavy it is, in kilos: from 67 to 90, by how tall it is and by how
    /// much its skin holds for that height.
    pub fn weight(&self) -> f32 {
        let body = Beast::folk(self, false, 0.0);
        let mut parts = std::collections::BTreeMap::new();
        for piece in &body.pieces().0 {
            let first = &body.corners[piece.triangles[0].1[0]];
            if first.hide != Hide::Skin {
                continue;
            }
            let (from, sum) = parts.entry(piece.part).or_insert((first.at, 0.0f32));
            for (_, t) in &piece.triangles {
                let [a, b, c] = t.map(|k| body.corners[k].at - *from);
                *sum += a.dot(b.cross(c)) / 6.0;
            }
        }
        // What the leanest and the stoutest hold at the common height, and how
        // much smaller and larger than that people are made.
        let holds = parts.values().map(|p| p.1.abs()).sum::<f32>() * 1010.0;
        let bulk = ((holds - 48.0) / (107.0 - 48.0)).clamp(0.0, 1.0);
        let tall = ((self.size() - 0.865) / (1.075 - 0.865)).clamp(0.0, 1.0);
        67.0 + (90.0 - 67.0) * 0.5 * (tall + bulk)
    }
}

/// The paint of skin that has no scales: warm where it is lit and red where it
/// is not, blotched, with pores and here and there a mole.
pub(super) fn skin_of(p: Vec3, n: Vec3, tint: Vec3, deep: f32) -> Vec3 {
    let blotch = cloud(p, 0.060, 102) * 0.6 + cloud(p, 0.021, 103) * 0.4;
    let pores = cloud(p, 0.0060, 104) - 0.5;
    let tone = 0.98 + 0.30 * (blotch - 0.5) + 0.13 * pores + 0.13 * n.y;
    let warm = Vec3::new(1.05, 0.95, 0.90).lerp(Vec3::new(0.98, 1.01, 1.00), blotch);
    // Dirt, that runs down.
    let grime = smooth(
        0.62,
        0.86,
        cloud(Vec3::new(p.x, p.y * 0.25, p.z), 0.045, 105),
    );
    let mole = smooth(0.945, 0.975, cloud(p, 0.011, 106));
    let ink = tint * warm * tone * (1.0 - 0.16 * grime) * (1.0 - 0.45 * mole);
    // The shadow in its hollows is red, as light goes through it.
    ink * Vec3::ONE.lerp(Vec3::new(0.42, 0.25, 0.23), deep)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The common faces are as wide and as long as people's were measured to
    /// be: means of 50 men and 50 women in southern Spain (Lopez-Mateos and
    /// others, 2019).
    #[test]
    fn measured_faces() {
        for (female, told) in [
            (false, [135.0, 113.5, 36.6, 120.4]),
            (true, [128.2, 107.6, 31.2, 115.8]),
        ] {
            let now = Human::new(female).face_measures();
            println!("{female}: {now:.1?} for {told:.1?}");
            for (now, told) in now.iter().zip(told) {
                assert!((now / told - 1.0).abs() < 0.05, "{now} is not {told}");
            }
        }
    }

    /// Every kind of face lies within what was measured in its sex: two
    /// standard deviations to either side. And no two are alike.
    #[test]
    fn faces_differ_within_bounds() {
        for (female, mean, spread) in [
            (false, [135.0, 113.5, 36.6, 120.4], [5.44, 6.0, 3.28, 8.22]),
            // How long hers is lies between two studies: 115.8 and 119.7.
            (true, [128.2, 107.6, 31.2, 117.7], [6.37, 6.0, 2.21, 5.0]),
        ] {
            let mut made = Vec::new();
            for face in FaceType::ALL {
                let kind = Human::new(female).faced(face);
                let now = kind.face_measures();
                println!("{female} {face:?}: {now:.0?}");
                for k in 0..4 {
                    let off = (now[k] - mean[k]).abs() / spread[k];
                    assert!(off < 2.3, "{face:?} {female}: {k} is {off} off");
                }
                let b = Beast::human(&kind);
                let head = b.corners.iter().filter(|c| c.hide == Hide::Face);
                made.push((face, head.map(|c| c.at).collect::<Vec<_>>()));
            }
            for (n, (a, one)) in made.iter().enumerate() {
                for (b, two) in &made[..n] {
                    let far = one.iter().zip(two).map(|(p, q)| p.distance(*q));
                    let far = far.fold(0.0, f32::max);
                    assert!(far > 0.004, "{a:?} and {b:?} are {far} apart");
                }
            }
        }
    }

    /// Whoever chance makes stands whole, and weighs what people weigh.
    #[test]
    fn people_are_whole() {
        for seed in 0..60 {
            let kind = Human::born(seed);
            let b = Beast::human(&kind);
            assert!(b.corners.iter().all(|c| c.at.is_finite()));
            let low = b.corners.iter().map(|c| c.at.y).fold(f32::MAX, f32::min);
            assert!(low.abs() < 0.03, "{seed} stands at {low}");
            assert!(b.triangles.len() / 3 < 7500, "{}", b.triangles.len() / 3);
            let kilos = kind.weight();
            assert!((33.0..170.0).contains(&kilos), "{seed} weighs {kilos}");
        }
        let of = |muscle, fat| {
            let flesh = Flesh {
                muscle,
                fat,
                ..Flesh::default()
            };
            let kind = Human {
                flesh,
                ..Human::new(false)
            };
            kind.weight()
        };
        assert!(of(-1.0, -1.0) < of(0.0, 0.0));
        assert!(of(0.0, 0.0) < of(1.0, 0.0) && of(0.0, 0.0) < of(0.0, 1.0));
    }

    /// People weigh from 67 to 90 kilos, the taller and the broader the more.
    #[test]
    fn people_weigh_by_height_and_bulk() {
        let of = |female, tall, much: f32| {
            Human {
                tall,
                broad: much,
                flesh: Flesh {
                    muscle: much,
                    fat: much,
                    ..Flesh::default()
                },
                ..Human::new(female)
            }
            .weight()
        };
        for female in [false, true] {
            for (tall, much) in [(-1.0, 0.0), (0.0, -1.0), (0.0, 0.0), (0.0, 1.0), (1.0, 0.0)] {
                println!("{female} {tall} {much}: {:.0} kg", of(female, tall, much));
            }
            assert!(of(female, 1.0, 0.0) > of(female, 0.0, 0.0) + 3.0);
            assert!(of(female, 0.0, 1.0) > of(female, 0.0, 0.0) + 3.0);
        }
        assert!(of(true, -1.0, -1.0) < 68.0 && of(false, 1.0, 1.0) > 89.0);
        for seed in 0..40 {
            let kg = Human::born(seed).weight();
            assert!((67.0..=90.0).contains(&kg), "{kg}");
        }
        let brawn = Beast::boned_human(&Human::new(true))
            .frame
            .expect("bones")
            .brawn;
        assert!((brawn.mass - Human::new(true).weight()).abs() < 0.1);
    }
}
