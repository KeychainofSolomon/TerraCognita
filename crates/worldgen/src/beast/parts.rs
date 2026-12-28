//! What the lizardman has no need of and others have: warts, spots, feathers,
//! fur, and ragged strips. Each is a way to build or to paint, for any beast.

use super::{Beast, Corner, DARK, Hide, MUD, Rib, lot, smooth};
use glam::Vec3;

/// A spot of colour that lies in the skin at a place, by hand.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dab {
    pub at: Vec3,
    pub half: f32,
    pub ink: Vec3,
}

/// A line of colour laid in the skin by hand, from one place to another: a
/// bar, a streak, the edge of a mask.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stroke {
    pub ends: [Vec3; 2],
    pub half: f32,
    pub ink: Vec3,
}

/// Soft noise and how it is spread belong to the painter; these are what it
/// asks for the new hides. `across` and `along` are metres on the hide.
/// Returns how light a spot is, and its dye.
pub(super) fn strewn(
    hide: Hide,
    (across, along): (f32, f32),
    plates: f32,
    kept: f32,
    dye: Vec3,
    cloud: impl Fn(f32, f32, u64) -> f32,
) -> (f32, Vec3) {
    match hide {
        Hide::Feathers => {
            let plates = plates * 1.5;
            // Rows that lie over each other, each feather round at its end
            // with a worn, pale rim; the next row starts in the gaps.
            let v = along / (plates * 0.80) + 0.30 * cloud(1.0, 1.0, 3);
            let row = v.floor();
            let u = across / plates + 0.5 * (row.rem_euclid(2.0)) + 0.24 * cloud(0.7, 0.7, 4);
            let (x, y) = (u - u.floor() - 0.5, v - row);
            let round = y - 0.72 * (1.0 - (2.0 * x).powi(2)).max(0.0).sqrt() - 0.10;
            let rim = smooth(-0.15, -0.04, round) * smooth(0.05, 0.0, round);
            let under = smooth(0.0, 0.10, round);
            let own = lot(
                (row as i64 as usize) ^ ((u.floor() as i64 as usize) << 9),
                33,
            ) - 0.5;
            let drawn = 0.12 + 0.88 * kept;
            let tone = 0.50 + 0.30 * own - 0.40 * under * drawn + 0.10 * rim * drawn;
            let worn = dye * 2.6 + Vec3::new(0.0050, 0.0056, 0.0070);
            let pale = dye.lerp(worn, rim * drawn);
            (tone, pale)
        }
        Hide::Palm => {
            // Lumps of light and dark, redder and browner by turns; fine
            // creases across; and dirt that has settled where it folds.
            let lump = cloud(1.5, 1.7, 13);
            let red = cloud(2.6, 3.4, 14);
            let crease = smooth(0.10, 0.0, (cloud(1.9, 0.42, 15) - 0.5).abs());
            let grime = smooth(0.52, 0.78, cloud(3.2, 2.3, 16));
            let tone = 0.46 + 0.30 * (lump - 0.5) - 0.15 * crease - 0.20 * grime;
            let warm = dye * Vec3::new(1.18, 0.86, 0.80);
            let sallow = dye * Vec3::new(0.86, 0.94, 0.84);
            let skin = sallow.lerp(warm, smooth(0.35, 0.68, red));
            (
                tone,
                skin.lerp(Vec3::new(0.030, 0.021, 0.014), 0.55 * grime),
            )
        }
        Hide::Quill => {
            // A pale shaft, barbs that slant away from it towards the end,
            // and slits where they have come apart, wider to the edge.
            let off = (across / plates).abs();
            let slant = (along / plates - 0.9 * off) / 0.34 + 1.6 * cloud(0.9, 1.6, 12);
            let barb = (std::f32::consts::TAU * slant).sin();
            let own = lot(slant.floor() as i64 as usize & 0xffff, 34);
            let slit = smooth(0.80, 0.90, own) * smooth(0.12, 0.55, off);
            let shaft = smooth(0.13, 0.04, off);
            let tone = 0.45 + 0.17 * barb + 0.34 * (own - 0.5) + 0.20 * shaft - 0.42 * slit;
            (tone, dye.lerp(dye * 1.7 + Vec3::splat(0.006), 0.7 * shaft))
        }
        Hide::Coat => {
            // Matted: clumps with dark partings between them, dull at the
            // root and worn pale at the end; and mange, where the skin is
            // bare and has crusted.
            let clump = cloud(0.55, 1.7, 5);
            let part = 1.0 - smooth(0.0, 0.16, (clump - 0.5).abs());
            let hair = cloud(0.20, 0.95, 6);
            let end = cloud(0.8, 1.1, 9);
            let bare = smooth(0.66, 0.74, cloud(3.1, 3.4, 10));
            let crust = cloud(0.42, 0.42, 11);
            let coat = 0.30 + 0.38 * hair + 0.22 * end - 0.34 * part;
            let tone = coat + (0.22 + 0.62 * crust - coat) * bare;
            let scab = Vec3::new(0.034, 0.026, 0.022).lerp(Vec3::new(0.036, 0.019, 0.015), crust);
            (tone, dye.lerp(scab, 0.70 * bare))
        }
        Hide::Wet => {
            // Slime over pores: lumps, dark where it has pooled, and a
            // dull film here and there that is green at its rim.
            let lump = cloud(0.50, 0.50, 7);
            let pool = smooth(0.52, 0.74, cloud(1.5, 2.6, 8));
            let film = smooth(0.62, 0.72, cloud(2.3, 2.9, 12)) * (0.3 + 0.7 * kept);
            let dyed = dye.lerp(Vec3::new(0.040, 0.043, 0.026), 0.55 * film);
            (0.34 + 0.42 * lump - 0.24 * pool + 0.10 * film, dyed)
        }
        _ => (0.5, dye),
    }
}

impl Beast {
    /// A body of cuts, each a flat round: where it is, across it which way
    /// and how far, and how thick.
    pub(super) fn slab(
        &mut self,
        cuts: &[(Vec3, Vec3, Vec3, f32, f32)],
        hide: Hide,
        ink: (Vec3, Vec3),
    ) {
        const SIDES: usize = 8;
        let mut far = 0.0;
        let mut last: Option<[u32; SIDES + 1]> = None;
        for (k, (at, wide, up, w, t)) in cuts.iter().enumerate() {
            if k > 0 {
                far += at.distance(cuts[k - 1].0);
            }
            let tint = ink.0.lerp(ink.1, k as f32 / (cuts.len() - 1) as f32);
            let ring = std::array::from_fn(|n| {
                let (s, c) = (n as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
                // Squarer than round.
                let (s, c) = (
                    s.signum() * s.abs().powf(0.7),
                    c.signum() * c.abs().powf(0.7),
                );
                self.point(Corner {
                    at: *at + *wide * c * *w + *up * s * *t,
                    tint,
                    hide,
                    on_hide: [n as f32 / SIDES as f32 * 3.0 * (w + t), far],
                    on_marks: [0.0; 3],
                })
            });
            if let Some(l) = last {
                for n in 0..SIDES {
                    self.triangles.extend([l[n], l[n + 1], ring[n + 1]]);
                    self.triangles.extend([l[n], ring[n + 1], ring[n]]);
                }
            }
            last = Some(ring);
        }
        // Shut at both ends.
        for (cut, turn) in [(0, true), (cuts.len() - 1, false)] {
            let (at, wide, up, w, t) = cuts[cut];
            let tint = if turn { ink.0 } else { ink.1 };
            let ring: [u32; SIDES] = std::array::from_fn(|n| {
                let (s, c) = (n as f32 / SIDES as f32 * std::f32::consts::TAU).sin_cos();
                let (s, c) = (
                    s.signum() * s.abs().powf(0.7),
                    c.signum() * c.abs().powf(0.7),
                );
                self.point(Corner {
                    at: at + wide * c * w + up * s * t,
                    tint,
                    hide,
                    on_hide: [c * w, s * t],
                    on_marks: [0.0; 3],
                })
            });
            for n in 1..SIDES - 1 {
                self.triangles.extend([ring[0], ring[n], ring[n + 1]]);
            }
        }
    }

    /// A place on the skin over a spine: at a cut (and between two), and at a
    /// turn about it, a half being the back. And which way the skin faces.
    pub(super) fn on_skin(spine: &[Rib], k: f32, turn: f32) -> (Vec3, Vec3) {
        let one = |k: usize| {
            let r = spine[k];
            let (mid, _, aside, up) = Self::rib(spine, k);
            let (s, c) = ((turn - 0.25) * std::f32::consts::TAU).sin_cos();
            let bulge = 1.0 + r.6 * (super::angular(s) - 1.0);
            let reach = if s > 0.0 { r.4 } else { r.5 };
            (
                mid + (aside * c * r.3 + up * s * reach) * bulge,
                (aside * c * reach + up * s * r.3).normalize_or(up),
            )
        };
        let a = (k as usize).min(spine.len() - 2);
        let t = (k - a as f32).clamp(0.0, 1.0);
        let ((p, n), (q, m)) = (one(a), one(a + 1));
        (p.lerp(q, t), n.lerp(m, t).normalize_or(n))
    }

    /// A wart: four faces to a blunt point, on the skin.
    pub(super) fn wart(&mut self, at: Vec3, out: Vec3, half: f32, high: f32, tint: Vec3) {
        let a = out.any_orthonormal_vector();
        let b = out.cross(a);
        let foot = at - out * half * 0.35;
        let mut put = |p: Vec3, tint: Vec3, on: [f32; 2]| {
            self.point(Corner {
                at: p,
                tint,
                hide: Hide::Beads,
                on_hide: on,
                on_marks: [0.0; 3],
            })
        };
        let top = put(foot + out * (high + half * 0.35), tint * 1.25, [half; 2]);
        let rim = [
            (a, [0.0, 0.0]),
            (b, [1.0, 0.0]),
            (-a, [1.0, 1.0]),
            (-b, [0.0, 1.0]),
        ]
        .map(|(w, on)| {
            put(
                foot + w * half,
                tint * 0.62,
                on.map(|v: f32| v * half * 2.0),
            )
        });
        for n in 0..4 {
            self.triangles.extend([rim[n], rim[(n + 1) % 4], top]);
        }
    }

    /// A ragged strip that hangs from a place: a lock of hair, a tassel. Wide
    /// at its root and lost in a point, bent on its way by `falls`.
    pub(super) fn lock(
        &mut self,
        root: Vec3,
        way: Vec3,
        falls: Vec3,
        wide: Vec3,
        long: f32,
        ink: (Vec3, Vec3),
    ) {
        const ROWS: [(f32, f32); 4] = [(0.0, 0.42), (0.34, 0.50), (0.72, 0.30), (1.0, 0.0)];
        let mut last: Option<[u32; 2]> = None;
        for (t, half) in ROWS {
            let mid = root + way * long * t + falls * long * t * t;
            let tint = ink.0.lerp(ink.1, t);
            let pair = [-1.0f32, 1.0].map(|s| {
                self.point(Corner {
                    at: mid + wide * half * s,
                    tint,
                    hide: Hide::Coat,
                    on_hide: [s * wide.length() * half, long * t],
                    on_marks: [0.0; 3],
                })
            });
            if let Some(l) = last {
                self.triangles.extend([l[0], l[1], pair[1]]);
                if half > 0.0 {
                    self.triangles.extend([l[0], pair[1], pair[0]]);
                }
            }
            last = Some(pair);
        }
    }

    /// One long feather: a blade in two planes that meet at its shaft.
    pub(super) fn feather(
        &mut self,
        root: Vec3,
        way: Vec3,
        out: Vec3,
        (long, half): (f32, f32),
        ink: (Vec3, Vec3),
    ) {
        self.bent_feather(0.0, root, way, out, (long, half), ink);
    }

    /// The same, bent outwards: its end so many of its lengths off.
    pub(super) fn bent_feather(
        &mut self,
        bend: f32,
        root: Vec3,
        way: Vec3,
        out: Vec3,
        (long, half): (f32, f32),
        ink: (Vec3, Vec3),
    ) {
        let aside = way.cross(out).normalize_or(Vec3::Z);
        let mut last: Option<[u32; 3]> = None;
        for (t, w) in [(0.0, 0.55), (0.45, 1.0), (0.85, 0.80), (1.0, 0.12)] {
            let mid = root + (way * t + out * bend * t * t) * long;
            let tint = ink.0.lerp(ink.1, t);
            let ring = [-1.0f32, 0.0, 1.0].map(|s| {
                self.point(Corner {
                    at: mid + aside * s * half * w + out * half * 0.22 * (1.0 - s.abs()),
                    tint: if s == 0.0 { tint * 0.72 } else { tint },
                    hide: Hide::Quill,
                    on_hide: [s * half * w, long * t],
                    on_marks: [0.0; 3],
                })
            });
            if let Some(l) = last {
                for n in 0..2 {
                    self.triangles.extend([l[n], l[n + 1], ring[n + 1]]);
                    self.triangles.extend([l[n], ring[n + 1], ring[n]]);
                }
            }
            last = Some(ring);
        }
    }

    /// A sheet of so many squares, from a function of how far across and how
    /// far along it is, each from 0 to 1.
    pub(super) fn sheet(
        &mut self,
        (across, along): (usize, usize),
        hide: Hide,
        place: impl Fn(f32, f32) -> (Vec3, Vec3),
    ) {
        let mut last: Vec<u32> = Vec::new();
        let mut far = 0.0;
        let mut before = place(0.5, 0.0).0;
        for j in 0..=along {
            let v = j as f32 / along as f32;
            let mid = place(0.5, v).0;
            far += mid.distance(before);
            before = mid;
            let mut wide = 0.0;
            let mut beside = place(0.0, v).0;
            let ring: Vec<u32> = (0..=across)
                .map(|i| {
                    let (at, tint) = place(i as f32 / across as f32, v);
                    wide += at.distance(beside);
                    beside = at;
                    self.point(Corner {
                        at,
                        tint,
                        hide,
                        on_hide: [wide, far],
                        on_marks: [0.0; 3],
                    })
                })
                .collect();
            if !last.is_empty() {
                self.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// The pad at the end of a climber's toe: a flat, blunt leaf.
    pub(super) fn pad(&mut self, root: Vec3, way: Vec3, up: Vec3, half: f32, tint: Vec3) {
        let aside = way.cross(up).normalize_or(Vec3::Z);
        let mid = root + way * half * 0.9;
        let mut put = |p: Vec3, tint: Vec3, x: f32, y: f32| {
            self.point(Corner {
                at: p,
                tint,
                hide: Hide::Beads,
                on_hide: [x * half, y * half],
                on_marks: [0.0; 3],
            })
        };
        let top = put(mid + up * half * 0.55, tint * 1.15, 0.0, 0.0);
        let rim: [u32; 6] = [
            (-1.0f32, 0.30f32),
            (-0.35, 0.90),
            (0.55, 0.85),
            (0.95, 0.0),
            (0.55, -0.85),
            (-0.35, -0.90),
        ]
        .map(|(x, y)| put(mid + way * x * half + aside * y * half, tint * 0.75, y, x));
        for n in 0..6 {
            self.triangles.extend([rim[n], rim[(n + 1) % 6], top]);
        }
    }

    /// An eye that stands out of its head: a ball, a pupil so wide and so
    /// high upon it, a spark of light, and a lid that comes over it from
    /// `up`, as far down as `shut` says.
    pub(super) fn globe(
        &mut self,
        (mid, out, up): (Vec3, Vec3, Vec3),
        half: f32,
        iris: Vec3,
        pupil: (f32, f32),
        (shut, lid): (f32, Vec3),
    ) {
        let shut = shut + (0.98 - shut) * self.shuts;
        let out = out.normalize();
        let aside = up.cross(out).normalize_or(Vec3::Z);
        let up = out.cross(aside);
        // A place on the ball, off its middle by so much of its radius.
        let ball = |x: f32, y: f32, lift: f32| {
            let deep = (1.0 - x * x - y * y).max(0.0).sqrt();
            mid + (aside * x + up * y + out * deep) * half * lift
        };
        let round = std::f32::consts::TAU;
        self.sheet((8, 2), Hide::Globe, |u, v| {
            let (s, c) = (u * round).sin_cos();
            let r = 1.0 - v;
            (ball(c * r, s * r, 1.0), iris * (0.30 + 0.90 * v))
        });
        self.sheet((6, 1), Hide::Globe, |u, v| {
            let (s, c) = (u * round).sin_cos();
            let r = 1.0 - v;
            (ball(c * r * pupil.0, s * r * pupil.1, 1.05), DARK * 0.25)
        });
        self.sheet((1, 1), Hide::Globe, |u, v| {
            let (x, y) = (0.26 + 0.12 * u, 0.30 + 0.12 * v);
            (ball(x, y, 1.09), Vec3::new(0.190, 0.175, 0.140))
        });
        // The lids: a wide one above, a narrow one below.
        for (from, over, deep) in [(1.0f32, 1.0 - 2.0 * shut, 1.28), (-1.0, 0.72, 1.16)] {
            self.sheet((6, 2), Hide::Beads, |u, v| {
                let (s, c) = ((u - 0.5) * round * 0.5).sin_cos();
                let edge = c * over * from;
                let y = [c * from * 1.02, (c * from).midpoint(edge), edge][(v * 2.0) as usize];
                let reach = [0.92, deep, deep * 0.93][(v * 2.0) as usize];
                let room = (1.0 - y * y).max(0.0).sqrt();
                let x = s * [1.05, 1.0, 0.98][(v * 2.0) as usize];
                let x = x.clamp(-room.max(0.2), room.max(0.2));
                (
                    ball(x, y.clamp(-1.0, 1.0), reach) + up * from * half * 0.10,
                    lid * (1.15 - 0.45 * v),
                )
            });
        }
    }

    /// A bird's eye: round, lidless and flat in the side of its head, with
    /// a narrow bare ring about it. It has no expression; that is its
    /// expression.
    pub(super) fn bead(&mut self, (mid, out): (Vec3, Vec3), half: f32, iris: Vec3, ring: Vec3) {
        let out = out.normalize();
        let along = (Vec3::X - out * out.x).normalize_or(Vec3::Y);
        let up = along.cross(out);
        let up = up * up.y.signum();
        let on = |u: f32, r: f32, high: f32| {
            let (s, c) = (u * std::f32::consts::TAU).sin_cos();
            mid + ((along * c + up * s) * r + out * high) * half
        };
        // The ring rises out of the skin and goes down again to the ball.
        self.sheet((12, 3), Hide::Globe, |u, v| {
            let n = (v * 3.0).round() as usize;
            let r = [1.75, 1.42, 1.16, 0.98][n];
            let high = [-0.45, 0.22, 0.26, 0.05][n];
            (on(u, r, high), ring * [0.9, 1.25, 0.8, 0.25][n])
        });
        self.sheet((12, 2), Hide::Globe, |u, v| {
            let n = (v * 2.0).round() as usize;
            let (r, high) = ([1.0, 0.82, 0.54][n], [0.04, 0.22, 0.34][n]);
            (on(u, r, high), iris * [0.35, 0.85, 1.0][n])
        });
        self.sheet((12, 1), Hide::Globe, |u, v| {
            (on(u, 0.55 * (1.0 - v), 0.35 + 0.05 * v), DARK * 0.2)
        });
        self.sheet((1, 1), Hide::Globe, |u, v| {
            let at = along * (0.10 + 0.20 * u) + up * (0.18 + 0.20 * v);
            (
                mid + (at + out * 0.42) * half,
                Vec3::new(0.190, 0.175, 0.140),
            )
        });
    }

    /// The eye of a hunter: an opening of straight edges, low towards the
    /// beak and high behind, with a burning iris and a pupil that its upper
    /// edge cuts off. A ledge of bone stands out over it; a hard lid comes up
    /// from below. `half` is half its length.
    pub(super) fn hunting_eye(
        &mut self,
        (mid, out): (Vec3, Vec3),
        half: f32,
        iris: Vec3,
        (bone, raw): (Vec3, Vec3),
    ) {
        let along = (Vec3::X - out * out.x).normalize_or(Vec3::Y);
        let up = along.cross(out);
        let up = up * up.y.signum();
        let set = |x: f32, y: f32, high: f32| mid + (along * x + up * y + out * high) * half;
        // Its corners, from the front one over the top and round below.
        const OPEN: [(f32, f32); 6] = [
            (1.00, -0.36),
            (0.30, 0.02),
            (-0.62, 0.42),
            (-1.00, 0.44),
            (-0.60, -0.16),
            (0.22, -0.46),
        ];
        let rim = |u: f32| {
            let k = (u * 6.0).round() as usize % 6;
            OPEN[k]
        };
        // The socket round it, raw and dark, sinks to the ball.
        self.sheet((6, 2), Hide::Globe, |u, v| {
            let (x, y) = rim(u);
            let n = (v * 2.0).round() as usize;
            let wide = [1.55, 1.18, 1.0][n];
            (
                set(x * wide, y * wide - 0.03, [-0.20, 0.12, 0.02][n]),
                raw * [1.0, 0.7, 0.15][n],
            )
        });
        let heart = (-0.10, -0.03);
        self.sheet((6, 1), Hide::Globe, |u, v| {
            let (x, y) = rim(u);
            let (x, y) = (x + (heart.0 - x) * v, y + (heart.1 - y) * v);
            (set(x, y, 0.04 + 0.10 * v), iris * (0.35 + 0.85 * v))
        });
        // Round below, and cut by the brow above.
        self.sheet((8, 1), Hide::Globe, |u, v| {
            let (s, c) = (u * std::f32::consts::TAU).sin_cos();
            let r = 0.27 * (1.0 - v);
            let (x, y) = (heart.0 + c * r, heart.1 + s * r);
            (set(x, y.min(0.17 - 0.43 * x), 0.17), DARK * 0.2)
        });
        self.sheet((1, 1), Hide::Globe, |u, v| {
            (
                set(-0.22 + 0.10 * u, 0.02 + 0.09 * v, 0.19),
                Vec3::new(0.190, 0.165, 0.110),
            )
        });
        // The ledge: three-sided, sharp, from behind the eye to the beak.
        let ledge = [
            (-1.75, 0.62, -0.25, 0.05),
            (-1.00, 0.68, 0.16, 0.30),
            (-0.10, 0.36, 0.30, 0.32),
            (0.75, -0.02, 0.22, 0.26),
            (1.60, -0.40, -0.10, 0.04),
        ]
        .map(|(x, y, high, r)| (set(x, y, high), r * half));
        self.tube(&ledge, 4, Hide::Cracks, (bone, bone * 0.8));
        let lid = [
            (-1.25, 0.22, -0.10, 0.03),
            (-0.60, -0.30, 0.10, 0.15),
            (0.25, -0.60, 0.10, 0.15),
            (1.15, -0.48, -0.08, 0.03),
        ]
        .map(|(x, y, high, r)| (set(x, y, high), r * half));
        self.tube(&lid, 4, Hide::Cracks, (bone * 1.3, bone));
    }

    /// The same, so many times as large in every way.
    pub(super) fn sized(mut self, by: f32) -> Self {
        for c in &mut self.corners {
            c.at *= by;
            c.on_hide = c.on_hide.map(|v| v * by);
        }
        for d in &mut self.dabs {
            d.at *= by;
            d.half *= by;
        }
        for l in &mut self.strokes {
            l.ends = l.ends.map(|p| p * by);
            l.half *= by;
        }
        for r in &mut self.solid {
            r.ends = r.ends.map(|p| p * by);
            r.half = r.half.map(|h| h * by);
        }
        self
    }

    /// What time and weather do to every beast alike: no colour stays pure,
    /// the brightest are pressed down furthest, and what goes near the
    /// ground is caked with it as far up as `mud` metres.
    pub(super) fn weathered(mut self, mud: f32) -> Self {
        let aged = |c: Vec3| {
            let light = c.dot(Vec3::new(0.30, 0.59, 0.11)).max(1e-5);
            // Grey that is brown.
            let dull = Vec3::new(1.12, 1.0, 0.80) * light;
            let c = c.lerp(dull, 0.34);
            // Half as light at a tenth, hardly less where it was dark.
            c * (0.94 / (1.0 + light * 7.0))
        };
        for d in &mut self.dabs {
            d.ink = aged(d.ink);
        }
        for l in &mut self.strokes {
            l.ink = aged(l.ink);
        }
        for c in &mut self.corners {
            if matches!(c.hide, Hide::Bare | Hide::Globe) {
                continue;
            }
            c.tint = aged(c.tint);
            // Splashed, not dipped: higher on some sides than on others.
            let high = mud * (0.75 + 0.5 * (c.at.x * 9.0 + c.at.z * 13.0).sin().abs());
            if mud > 0.0 {
                c.tint = c.tint.lerp(MUD * 0.75, 0.62 * smooth(high, 0.0, c.at.y));
            }
        }
        self
    }

    /// A dark hole: a nostril, an ear.
    pub(super) fn hole(&mut self, at: Vec3, out: Vec3, half: f32) {
        self.tube(
            &[
                (at - out * half * 0.5, half),
                (at + out * half * 0.4, half * 0.6),
            ],
            5,
            Hide::Bare,
            (DARK * 0.8, DARK * 0.2),
        );
    }
}
