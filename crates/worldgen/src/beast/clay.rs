//! Clay: a form told as how far a place is from its skin, less than 0 within.
//! Lumps are pressed together and pressed in, and then a few faces are laid
//! over it, close where there is something to see and wide where there is not.

use super::{Beast, Corner, Hide};
use glam::Vec3;

/// A lump as far across each way as `half`.
pub(super) fn egg(p: Vec3, mid: Vec3, half: Vec3) -> f32 {
    let q = (p - mid) / half;
    let far = q.length();
    far * (far - 1.0) / (q / half).length().max(1e-6)
}

/// A rod with round ends, from one thickness to another.
pub(super) fn rod(p: Vec3, a: Vec3, b: Vec3, (from, to): (f32, f32)) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.length_squared().max(1e-9)).clamp(0.0, 1.0);
    p.distance(a + d * t) - (from + (to - from) * t)
}

/// Two forms pressed together, that run into each other over `soft` metres.
pub(super) fn melt(a: f32, b: f32, soft: f32) -> f32 {
    let t = (0.5 + 0.5 * (b - a) / soft).clamp(0.0, 1.0);
    b + (a - b) * t - soft * t * (1.0 - t)
}

/// What is left of one when the other is pressed into it.
pub(super) fn dent(a: f32, b: f32, soft: f32) -> f32 {
    -melt(-a, b, soft)
}

/// Mirrored: what is told of one side holds for both.
pub(super) fn both(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.y, p.z.abs())
}

/// How far it is from a place within to the skin, that way.
pub(super) fn reach(form: &dyn Fn(Vec3) -> f32, from: Vec3, way: Vec3) -> f32 {
    const STEP: f32 = 0.008;
    let mut far = 0.0;
    while far < 0.6 && form(from + way * (far + STEP)) < 0.0 {
        far += STEP;
    }
    let (mut low, mut high) = (far, far + STEP);
    for _ in 0..7 {
        let mid = 0.5 * (low + high);
        if form(from + way * mid) < 0.0 {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

/// The same, looked for from without: over a hollow, as that under a nose.
pub(super) fn reach_from(form: &dyn Fn(Vec3) -> f32, from: Vec3, way: Vec3, most: f32) -> f32 {
    let mut far = most;
    while far > 0.0 && form(from + way * far) > 0.0 {
        // No step is longer than the clay is far off.
        far -= (0.7 * form(from + way * far)).max(0.0002);
    }
    far.max(0.0)
}

impl Beast {
    /// Rows of places into a skin, each row as long as the next. `ink` tells
    /// the colour of a place by its row and its number.
    pub(super) fn spread(
        &mut self,
        rows: &[Vec<Vec3>],
        hide: Hide,
        ink: impl Fn(usize, usize, Vec3) -> Vec3,
    ) {
        let many = rows[0].len();
        let wide = |r: &Vec<Vec3>| r.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>();
        let widest = rows.iter().map(wide).fold(0.0, f32::max);
        let mut last: Vec<u32> = Vec::new();
        let mut far = 0.0;
        for (k, row) in rows.iter().enumerate() {
            if k > 0 {
                let step = row.iter().zip(&rows[k - 1]).map(|(a, b)| a.distance(*b));
                far += step.sum::<f32>() / many as f32;
            }
            // Laid flat by how far apart its places are, where it is widest.
            let ring: Vec<u32> = (0..many)
                .map(|n| {
                    let round = n as f32 / (many - 1) as f32;
                    self.point(Corner {
                        at: row[n],
                        tint: ink(k, n, row[n]),
                        hide,
                        on_hide: [round * widest, far],
                        on_marks: [round * widest, far, 0.0],
                    })
                })
                .collect();
            if !last.is_empty() {
                self.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// Skin round a limb of clay: its bone, and how many places round it.
    pub(super) fn cast(
        &mut self,
        form: &dyn Fn(Vec3) -> f32,
        bone: &[Vec3],
        sides: usize,
        hide: Hide,
        ink: impl Fn(Vec3) -> Vec3,
    ) {
        let end = bone.len() - 1;
        let mut aside = Vec3::Z;
        let rows: Vec<Vec<Vec3>> = (0..=end)
            .map(|k| {
                let along = (bone[(k + 1).min(end)] - bone[k.saturating_sub(1)]).normalize();
                aside = (aside - along * aside.dot(along)).normalize_or(Vec3::X);
                let other = along.cross(aside);
                (0..=sides)
                    .map(|n| {
                        let turn = n as f32 / sides as f32 * std::f32::consts::TAU;
                        let way = -aside * turn.cos() + other * turn.sin();
                        bone[k] + way * reach(form, bone[k], way).max(0.002)
                    })
                    .collect()
            })
            .collect();
        self.spread(&rows, hide, |_, _, at| ink(at));
    }
}
