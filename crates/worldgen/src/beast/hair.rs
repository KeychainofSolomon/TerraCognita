//! Hair, as it was worn between about 1100 and 1500. It is one cap over the
//! skull, that ends where the style has it end and hangs on what is under
//! it, and with it what is plaited, coiled or bound. And beards.

use super::clay::reach;
use super::human::{CHIN, Human, SKULL};
use super::paint::cloud;
use super::{Beast, Hide, smooth, table};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

/// How the hair is worn: six of the men's, and six of the women's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Cut round as under a bowl, and shorn beneath it: about 1420.
    Bowl,
    /// To the jaw, with a fringe, its ends rolled under: a page's.
    Page,
    Cropped,
    /// A monk's.
    Tonsure,
    /// Parted, and down over the shoulders.
    Long,
    /// In curls round the ears: about 1300.
    Curls,
    /// Parted, two plaits down before her.
    Plaits,
    /// Plaits laid round the head.
    Crown,
    /// Plaits coiled over the ears.
    Coils,
    /// Down to the waist, under a circlet: a maid's.
    Loose,
    /// Gathered behind in a net of gold thread.
    Net,
    /// One thick plait down her back.
    Tail,
    /// Combed back from the brow, full above, to the nape: an Italian's.
    Slick,
    /// Parted at one side, and swept over to the jaw.
    Swept,
    /// Drawn back and knotted at the crown.
    Knot,
    /// Cut clean at the jaw, longer before than behind, with a fringe.
    Bob,
    /// Long, with a fringe that is swept aside over one brow.
    Fringe,
    /// Drawn back full into a low knot, and a lock let fall at each cheek.
    Chignon,
}

impl Style {
    pub const HIS: [Style; 9] = [
        Style::Bowl,
        Style::Page,
        Style::Cropped,
        Style::Tonsure,
        Style::Long,
        Style::Curls,
        Style::Slick,
        Style::Swept,
        Style::Knot,
    ];
    pub const HERS: [Style; 9] = [
        Style::Plaits,
        Style::Crown,
        Style::Coils,
        Style::Loose,
        Style::Net,
        Style::Tail,
        Style::Bob,
        Style::Fringe,
        Style::Chignon,
    ];

    pub fn of(female: bool) -> [Style; 9] {
        if female { Self::HERS } else { Self::HIS }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beard {
    None,
    /// A few days old.
    Stubble,
    Short,
    Full,
    /// Combed into two points.
    Forked,
    Moustache,
}

impl Beard {
    pub const ALL: [Beard; 6] = [
        Beard::None,
        Beard::Stubble,
        Beard::Short,
        Beard::Full,
        Beard::Forked,
        Beard::Moustache,
    ];

    /// Whether the skin under it is dark with it.
    pub(super) fn shows(self) -> bool {
        self != Beard::None && self != Beard::Moustache
    }

    /// How thick a beard would stand at a place on a head, from its chin.
    pub(super) fn grows(self, at: Vec3) -> f32 {
        let at = at.with_y(longer(at.y));
        let turn = at.z.abs().atan2(at.x + 0.002).to_degrees();
        let top = table(&CHEEK, turn);
        let cheek = smooth(top + 0.006, top - 0.006, at.y) * smooth(-0.035, -0.010, at.y);
        // And over the lip.
        let lip = smooth(0.030, 0.022, at.z.abs())
            * smooth(0.0785, 0.0740, at.y)
            * smooth(0.0610, 0.0640, at.y);
        let bare = smooth(0.020, 0.012, at.z.abs()) * smooth(0.036, 0.042, at.y);
        (cheek * (1.0 - bare)).max(lip) * smooth(100.0, 84.0, turn)
    }
}

/// Beards were drawn on a longer face: from heights on that to this one, and
/// back.
const FACE: [(f32, f32); 6] = [
    (-0.5, -0.5),
    (0.0, 0.0),
    (0.0547, 0.0450),
    (0.0760, 0.0680),
    (0.1000, 0.0960),
    (0.5, 0.5),
];

fn longer(y: f32) -> f32 {
    table(&FACE.map(|(a, b)| (b, a)), y)
}

/// Where a beard begins, by how far round from before.
const CHEEK: [(f32, f32); 7] = [
    (0.0, 0.0370),
    (13.0, 0.0390),
    (24.0, 0.0560),
    (38.0, 0.0600),
    (54.0, 0.0680),
    (70.0, 0.0860),
    (90.0, 0.1180),
];

/// Where hair ends that grows and is not cut. How far down is told in
/// quarters from the crown to the level of the brow, 1, and from there in
/// tenths of a metre.
const LINE: [(f32, f32); 10] = [
    (0.0, 0.745),
    (26.0, 0.76),
    (46.0, 0.86),
    (60.0, 0.98),
    (70.0, 1.30),
    (81.0, 1.30),
    (90.0, 1.10),
    (110.0, 1.12),
    (124.0, 1.75),
    (180.0, 2.05),
];

/// What hair is drawn as.
const LOOSE: f32 = 0.0;
const PLAITED: f32 = 1.0;
const NETTED: f32 = 2.0;
const PARTED: f32 = 3.0;
/// Parted on one side.
const ASIDE: f32 = 4.0;
/// Combed back: its strands run from before to behind.
const COMBED: f32 = 5.0;

/// How a cap of hair lies. Turns are in degrees from before.
struct Cap<'a> {
    /// Where it begins under the crown, and where it ends.
    from: &'a dyn Fn(f32) -> f32,
    to: &'a dyn Fn(f32) -> f32,
    /// How thick it lies, by turn and by how far down of all, from 0 to 1.
    thick: &'a dyn Fn(f32, f32) -> f32,
    /// Its ends hang free, and are seen from below.
    free: bool,
    rows: usize,
    how: f32,
}

impl Cap<'_> {
    /// Cut with care: no lock is longer than the next.
    fn even(&self) -> bool {
        self.how == ASIDE || self.how == COMBED
    }

    /// What is alike on both sides is told by how far round alone.
    fn turn(&self, turn: f32) -> f32 {
        if self.how == ASIDE { turn } else { turn.abs() }
    }
}

const COLUMNS: [f32; 12] = [
    0.0, 11.0, 22.0, 33.0, 45.0, 57.0, 70.0, 86.0, 104.0, 124.0, 150.0, 180.0,
];

impl Beast {
    /// A place on what the hair lies on: so far round, so far down.
    fn on_head(turn: f32, down: f32) -> (Vec3, Vec3) {
        let (s, c) = turn.to_radians().sin_cos();
        let mid = SKULL + Vec3::Y * CHIN;
        if down < 1.0 {
            let (out, up) = (down * PI * 0.5).sin_cos();
            (mid, Vec3::new(c * out, up, s * out))
        } else {
            (mid - Vec3::Y * 0.1 * (down - 1.0), Vec3::new(c, 0.0, s))
        }
    }

    fn cap(&mut self, kind: &Human, cap: &Cap) {
        let form = |p: Vec3| kind.bust(p);
        let mut turns: Vec<f32> = COLUMNS.iter().rev().map(|t| -t).collect();
        turns.extend(&COLUMNS[1..]);
        let mut rows: Vec<Vec<Vec3>> = vec![Vec::new(); cap.rows + 1];
        let mut under = Vec::new();
        for (n, turn) in turns.iter().enumerate() {
            let told = cap.turn(*turn);
            let (from, to) = ((cap.from)(told), (cap.to)(told));
            // No two locks end alike.
            let own = if cap.free && !cap.even() {
                0.05 * ((n * 7 % 5) as f32 - 2.0) * (to - 0.6).min(1.0)
            } else {
                0.0
            };
            let mut last: Option<(f32, f32)> = None;
            for (k, row) in rows.iter_mut().enumerate() {
                let t = k as f32 / cap.rows as f32;
                let down = from + (to + own - from) * t;
                let (mid, way) = Self::on_head(*turn, down);
                let mut far = reach(&form, mid, way);
                if down > 1.0 {
                    // It hangs: over what stands out, and not into a hollow.
                    if let Some((before, high)) = last {
                        let drop = (high - mid.y).max(0.0);
                        far = far.clamp(before - 0.16 * drop, before + 0.75 * drop);
                    }
                    last = Some((far, mid.y));
                } else {
                    last = Some((far, mid.y));
                }
                row.push(mid + way * (far + (cap.thick)(told, t)));
                if k == cap.rows {
                    under.push(mid + way * (far - 0.004) + Vec3::Y * 0.008);
                }
            }
        }
        if cap.free {
            rows.push(under);
        }
        let ink = kind.hair_ink();
        let begun = self.corners.len();
        let end = cap.rows;
        self.spread(&rows, Hide::Hair, |k, n, _| {
            // Lock beside lock, and dark below.
            let lock = match (n.is_multiple_of(2), cap.even()) {
                (true, false) => 1.10,
                (false, false) => 0.80,
                (true, true) => 1.05,
                (false, true) => 0.92,
            };
            let low = if k > end { 0.25 } else { 1.0 };
            ink * lock * low
        });
        for c in &mut self.corners[begun..] {
            c.on_marks[2] = cap.how;
            if cap.how == COMBED {
                let q = c.at - SKULL - Vec3::Y * CHIN;
                c.on_marks[0] = 0.10 * q.y.atan2(q.z);
                c.on_marks[1] = 0.3 - q.x;
            }
        }
    }

    /// A rope of hair through some places.
    fn rope(&mut self, places: &[Vec3], half: f32, how: f32, ink: Vec3) {
        // Each turn of a plait swells.
        let end = places.len() - 1;
        let rows: Vec<(Vec3, f32)> = places
            .iter()
            .enumerate()
            .map(|(k, p)| {
                let t = k as f32 / end as f32;
                let swell = if how == PLAITED && k.is_multiple_of(2) {
                    0.82
                } else {
                    1.0
                };
                let thin = if how == LOOSE {
                    (1.0 - 0.92 * t * t) * (0.18 + 6.0 * t).min(1.0)
                } else {
                    1.0 - 0.45 * t
                };
                (
                    *p,
                    half * swell * thin * if k == end && how != LOOSE { 0.35 } else { 1.0 },
                )
            })
            .collect();
        let begun = self.corners.len();
        self.limb(&rows, 9, Hide::Hair, (ink, ink), None);
        for c in &mut self.corners[begun..] {
            if how == PLAITED {
                // Three strands, each up over the last and down again.
                let turn = c.on_hide[0] * 2.0 + c.on_hide[1] / (4.4 * half);
                c.tint *= 1.25 + 0.65 * (turn * TAU).sin();
            }
            c.on_marks = [c.on_hide[0] * TAU * half, c.on_hide[1], how];
        }
    }

    /// Places on the body for a rope, by height and turn, `off` the skin.
    fn laid(kind: &Human, way: &[(f32, f32)], many: usize, off: f32) -> Vec<Vec3> {
        let form = |p: Vec3| kind.bust(p);
        let place = |t: f32| {
            let at = t * (way.len() - 1) as f32;
            let k = (at as usize).min(way.len() - 2);
            let u = smooth(0.0, 1.0, at - k as f32) * 0.5 + (at - k as f32) * 0.5;
            let (y, turn) = (
                way[k].0 + (way[k + 1].0 - way[k].0) * u,
                way[k].1 + (way[k + 1].1 - way[k].1) * u,
            );
            let from = Vec3::new(-0.012, y, 0.0);
            let (s, c) = turn.to_radians().sin_cos();
            let out = Vec3::new(c, 0.0, s);
            from + out * (reach(&form, from, out) + off)
        };
        let mut all: Vec<Vec3> = (0..=many).map(|k| place(k as f32 / many as f32)).collect();
        // It hangs, and does not follow every fold.
        for _ in 0..5 {
            for k in 1..many {
                let even = (all[k - 1] + all[k + 1]) * 0.5;
                let form = |p: Vec3| kind.bust(p);
                let moved = all[k].lerp(even, 0.6);
                if form(moved) > off * 0.7 {
                    all[k] = moved;
                }
            }
        }
        all
    }

    pub(super) fn hair(&mut self, kind: &Human) {
        let ink = kind.hair_ink();
        let none = |_: f32| 0.0;
        let line = |turn: f32| table(&LINE, turn);
        // What lies close to the skull and ends where hair ends.
        let close =
            |thick: f32| move |_: f32, t: f32| thick * (1.0 - smooth(0.80, 1.0, t)) + 0.0012;
        let flat = |b: &mut Self, thick: f32, how: f32| {
            b.cap(
                kind,
                &Cap {
                    from: &none,
                    to: &line,
                    thick: &close(thick),
                    free: false,
                    rows: 9,
                    how,
                },
            );
        };
        match kind.style {
            Style::Bowl => {
                flat(self, 0.0015, LOOSE);
                self.cap(
                    kind,
                    &Cap {
                        from: &none,
                        to: &|turn| {
                            table(
                                &[(0.0, 0.93), (50.0, 0.99), (80.0, 1.12), (180.0, 1.42)],
                                turn,
                            )
                        },
                        thick: &|_, t| 0.013 + 0.014 * t,
                        free: true,
                        rows: 8,
                        how: LOOSE,
                    },
                );
            }
            Style::Page => self.cap(
                kind,
                &Cap {
                    from: &none,
                    to: &|turn| {
                        table(
                            &[
                                (0.0, 0.94),
                                (33.0, 0.97),
                                (45.0, 1.6),
                                (57.0, 2.35),
                                (180.0, 2.55),
                            ],
                            turn,
                        )
                    },
                    thick: &|turn, t| {
                        let long = smooth(40.0, 60.0, turn);
                        0.014
                            + 0.010 * t
                            + long * 0.030 * smooth(0.55, 0.86, t) * smooth(1.15, 0.90, t)
                    },
                    free: true,
                    rows: 11,
                    how: LOOSE,
                },
            ),
            Style::Cropped => flat(self, 0.0085, LOOSE),
            Style::Tonsure => self.cap(
                kind,
                &Cap {
                    from: &|_| 0.60,
                    to: &|turn| {
                        table(
                            &[
                                (0.0, 0.84),
                                (50.0, 0.96),
                                (80.0, 1.14),
                                (112.0, 1.14),
                                (180.0, 1.75),
                            ],
                            turn,
                        )
                    },
                    thick: &|_, t| 0.0010 + 0.014 * smooth(0.0, 0.22, t) + 0.003 * t,
                    free: true,
                    rows: 6,
                    how: LOOSE,
                },
            ),
            Style::Long | Style::Loose => {
                let back = if kind.style == Style::Loose { 6.4 } else { 4.1 };
                self.cap(
                    kind,
                    &Cap {
                        from: &none,
                        to: &|turn| {
                            table(
                                &[
                                    (0.0, 0.70),
                                    (22.0, 0.72),
                                    (45.0, 0.95),
                                    (57.0, 2.3),
                                    (70.0, 3.1),
                                    (104.0, 3.2),
                                    (124.0, back - 0.4),
                                    (180.0, back),
                                ],
                                turn,
                            )
                        },
                        thick: &|turn, t| {
                            let free = smooth(40.0, 60.0, turn);
                            0.010 * smooth(0.0, 0.1, t) * (free + (1.0 - free) * (1.0 - t))
                                + 0.0015
                                + free * (0.012 * smooth(0.2, 0.5, t) + 0.016 * smooth(0.6, 0.9, t))
                        },
                        free: true,
                        rows: 14,
                        how: PARTED,
                    },
                );
                let low = if kind.style == Style::Loose {
                    1.08
                } else {
                    1.30
                };
                for s in [-1.0f32, 1.0] {
                    for (k, half) in [(0.0f32, 0.026f32), (1.0, 0.020)] {
                        let way = [
                            (CHIN + 0.060, s * (68.0 + 10.0 * k)),
                            (CHIN - 0.040, s * (62.0 + 8.0 * k)),
                            (1.440, s * (50.0 + 9.0 * k)),
                            (1.350, s * (36.0 + 11.0 * k)),
                            (low + 0.05 * k, s * (31.0 + 12.0 * k)),
                        ];
                        let mut places = Self::laid(kind, &way, 11, 0.012);
                        for (n, p) in places.iter_mut().enumerate() {
                            p.z += 0.007 * (n as f32 * 1.1 + k * 2.0).sin();
                        }
                        self.rope(&places, half, LOOSE, ink);
                    }
                }
                if kind.style == Style::Loose {
                    self.circlet(kind);
                }
            }
            Style::Curls => {
                self.cap(
                    kind,
                    &Cap {
                        from: &none,
                        to: &|turn| {
                            table(
                                &[
                                    (0.0, 0.88),
                                    (40.0, 0.96),
                                    (55.0, 1.5),
                                    (75.0, 1.95),
                                    (180.0, 2.15),
                                ],
                                turn,
                            )
                        },
                        thick: &|turn, t| {
                            0.014 + 0.012 * t + 0.006 * (t * 15.0 + turn * 0.09).sin()
                        },
                        free: true,
                        rows: 10,
                        how: LOOSE,
                    },
                );
                // Locks that turn up at their ends.
                for n in 0..13usize {
                    let turn = 52.0 + 256.0 * n as f32 / 12.0;
                    let far = if turn > 180.0 { 360.0 - turn } else { turn };
                    let down = table(&[(50.0, 1.75), (75.0, 2.0), (180.0, 2.2)], far);
                    let (mid, way) = Self::on_head(turn, down);
                    let form = |p: Vec3| kind.bust(p);
                    let out = reach(&form, mid, way) + 0.022;
                    let side = way.cross(Vec3::Y);
                    let places: Vec<Vec3> = (0..6)
                        .map(|k| {
                            let (s, c) = (k as f32 * 0.95).sin_cos();
                            mid + way * (out + 0.012 * s)
                                + Vec3::Y * (0.018 - 0.016 * (1.0 - c))
                                + side * (0.004 * k as f32 - 0.010)
                        })
                        .collect();
                    self.rope(
                        &places,
                        0.0125,
                        LOOSE,
                        ink * if n.is_multiple_of(2) { 1.1 } else { 0.85 },
                    );
                }
            }
            Style::Plaits => {
                flat(self, 0.011, PARTED);
                for s in [-1.0f32, 1.0] {
                    let way = [
                        (CHIN + 0.062, 124.0 * s),
                        (CHIN + 0.010, 100.0 * s),
                        (CHIN - 0.045, 66.0 * s),
                        (1.455, 42.0 * s),
                        (1.360, 34.0 * s),
                        (1.200, 30.0 * s),
                        (1.050, 29.0 * s),
                        (0.940, 29.0 * s),
                    ];
                    let places = Self::laid(kind, &way, 26, 0.020);
                    self.rope(&places, 0.0235, PLAITED, ink);
                    self.bound(&places[21..25]);
                }
            }
            Style::Crown => {
                flat(self, 0.011, PARTED);
                let form = |p: Vec3| kind.bust(p);
                for (down, off, half) in [(0.62f32, 0.014f32, 0.0185f32), (0.92, 0.014, 0.0150)] {
                    let places: Vec<Vec3> = (0..=30)
                        .map(|k| {
                            let turn = 180.0 + 372.0 * k as f32 / 30.0;
                            // Higher before than behind.
                            let down = down + 0.13 * -turn.to_radians().cos();
                            let (mid, way) = Self::on_head(turn, down);
                            mid + way * (reach(&form, mid, way) + off)
                        })
                        .collect();
                    self.rope(&places, half, PLAITED, ink);
                }
            }
            Style::Coils => {
                flat(self, 0.011, PARTED);
                for s in [-1.0f32, 1.0] {
                    let mid = Vec3::new(-0.004, CHIN + 0.100, s * 0.086);
                    let places: Vec<Vec3> = (0..=26)
                        .map(|k| {
                            let t = k as f32 / 26.0;
                            let (y, x) = (t * TAU * 2.1 + 1.2).sin_cos();
                            let far = 0.041 * (1.0 - t) + 0.006;
                            mid + Vec3::new(x * far, y * far, s * (0.004 + 0.020 * t))
                        })
                        .collect();
                    self.rope(&places, 0.0155, PLAITED, ink);
                }
            }
            Style::Net => {
                flat(self, 0.012, PARTED);
                let mid = Vec3::new(-0.108, CHIN + 0.070, 0.0);
                let rows: Vec<Vec<Vec3>> = (0..=7)
                    .map(|k| {
                        let (out, up) = (k as f32 / 7.0 * PI).sin_cos();
                        (0..=12)
                            .map(|n| {
                                let (s, c) = (n as f32 / 12.0 * TAU).sin_cos();
                                mid + Vec3::new(-0.052 * out * c, 0.062 * up, 0.064 * out * s)
                            })
                            .collect()
                    })
                    .collect();
                let begun = self.corners.len();
                self.spread(&rows, Hide::Hair, |_, _, _| ink * 0.9);
                for c in &mut self.corners[begun..] {
                    c.on_marks[2] = NETTED;
                }
                self.circlet(kind);
            }
            Style::Slick => self.cap(
                kind,
                &Cap {
                    from: &none,
                    to: &|turn| {
                        let nape = table(&[(100.0, 0.0), (124.0, 0.50), (180.0, 0.62)], turn);
                        line(turn) + nape
                    },
                    thick: &|turn, t| {
                        // It rises from the brow, and lies close at the sides.
                        let before = smooth(62.0, 20.0, turn);
                        let nape = smooth(110.0, 140.0, turn) * smooth(0.62, 0.92, t);
                        (0.010 + 0.016 * before * smooth(0.10, 0.60, t))
                            * (1.0 - smooth(0.88, 1.0, t) * (1.0 - nape))
                            + 0.010 * nape
                            + 0.0012
                    },
                    free: false,
                    rows: 11,
                    how: COMBED,
                },
            ),
            Style::Swept => self.cap(
                kind,
                &Cap {
                    from: &none,
                    to: &|turn| {
                        table(
                            &[
                                (-180.0, 2.10),
                                (-104.0, 2.05),
                                (-70.0, 1.95),
                                (-57.0, 1.30),
                                (-45.0, 0.90),
                                (-33.0, 0.76),
                                (-11.0, 0.78),
                                (11.0, 0.86),
                                (33.0, 0.98),
                                (45.0, 1.22),
                                (57.0, 1.95),
                                (70.0, 2.25),
                                (104.0, 2.15),
                                (180.0, 2.10),
                            ],
                            turn,
                        )
                    },
                    thick: &|turn, t| {
                        let over = smooth(-25.0, 10.0, turn) * smooth(80.0, 50.0, turn);
                        0.012 + 0.010 * over * smooth(0.1, 0.5, t) + 0.010 * smooth(0.45, 0.80, t)
                            - 0.012 * smooth(0.85, 1.0, t)
                    },
                    free: true,
                    rows: 11,
                    how: ASIDE,
                },
            ),
            Style::Knot => {
                flat(self, 0.0125, COMBED);
                self.knot(
                    ink,
                    Vec3::new(-0.082, CHIN + 0.216, 0.0),
                    Vec3::new(0.034, 0.030, 0.032),
                );
                let mid = Vec3::new(-0.070, CHIN + 0.200, 0.0);
                self.tie(mid, Vec3::new(-0.6, 0.8, 0.0), 0.022);
            }
            Style::Bob => self.cap(
                kind,
                &Cap {
                    from: &none,
                    to: &|turn| {
                        table(
                            &[
                                (-180.0, 2.12),
                                (-104.0, 2.30),
                                (-57.0, 2.62),
                                (-45.0, 2.10),
                                (-38.0, 0.99),
                                (0.0, 0.955),
                                (38.0, 0.99),
                                (45.0, 2.10),
                                (57.0, 2.62),
                                (104.0, 2.30),
                                (180.0, 2.12),
                            ],
                            turn,
                        )
                    },
                    thick: &|turn, t| {
                        // Full at the ears, and in again at the jaw.
                        let side = smooth(36.0, 60.0, turn.abs());
                        0.013 + 0.004 * t + side * 0.017 * smooth(0.35, 0.68, t)
                            - side * 0.014 * smooth(0.78, 1.0, t)
                    },
                    free: true,
                    rows: 13,
                    how: ASIDE,
                },
            ),
            Style::Fringe => {
                self.cap(
                    kind,
                    &Cap {
                        from: &none,
                        to: &|turn| {
                            table(
                                &[
                                    (-180.0, 5.0),
                                    (-124.0, 4.7),
                                    (-104.0, 3.2),
                                    (-70.0, 3.0),
                                    (-57.0, 2.2),
                                    (-45.0, 0.96),
                                    (-33.0, 0.77),
                                    (-22.0, 0.77),
                                    (0.0, 0.90),
                                    (22.0, 1.02),
                                    (33.0, 1.09),
                                    (45.0, 1.45),
                                    (57.0, 2.5),
                                    (70.0, 3.1),
                                    (104.0, 3.2),
                                    (124.0, 4.7),
                                    (180.0, 5.0),
                                ],
                                turn,
                            )
                        },
                        thick: &|turn, t| {
                            let over = smooth(-25.0, 5.0, turn) * smooth(62.0, 42.0, turn);
                            let side = smooth(50.0, 70.0, turn.abs());
                            0.012
                                + 0.008 * over * smooth(0.2, 0.7, t)
                                + side * (0.010 * smooth(0.2, 0.5, t) + 0.012 * smooth(0.6, 0.9, t))
                        },
                        free: true,
                        rows: 14,
                        how: ASIDE,
                    },
                );
                for s in [-1.0f32, 1.0] {
                    for (k, half) in [(0.0f32, 0.027f32), (1.0, 0.022)] {
                        let way = [
                            (CHIN + 0.115, s * (76.0 + 9.0 * k)),
                            (CHIN + 0.030, s * (68.0 + 9.0 * k)),
                            (CHIN - 0.040, s * (58.0 + 9.0 * k)),
                            (1.440, s * (46.0 + 9.0 * k)),
                            (1.340, s * (34.0 + 11.0 * k)),
                            (1.210 + 0.06 * k, s * (30.0 + 12.0 * k)),
                        ];
                        let places = Self::laid(kind, &way, 11, 0.014);
                        self.rope(&places, half, LOOSE, ink);
                    }
                }
            }
            Style::Chignon => {
                self.cap(
                    kind,
                    &Cap {
                        from: &none,
                        to: &line,
                        thick: &|turn, t| {
                            let before = smooth(75.0, 30.0, turn);
                            (0.013 + 0.012 * before * smooth(0.10, 0.60, t))
                                * (1.0 - smooth(0.88, 1.0, t))
                                + 0.0012
                        },
                        free: false,
                        rows: 11,
                        how: COMBED,
                    },
                );
                let mid = Vec3::new(-0.112, CHIN + 0.052, 0.0);
                self.knot(ink, mid, Vec3::new(0.036, 0.036, 0.050));
                // A pin of gold through it.
                let gold = Vec3::new(0.250, 0.155, 0.042);
                let aside = Vec3::new(0.0, 0.018, 0.074);
                self.limb(
                    &[
                        (mid - aside, 0.0022),
                        (mid + aside, 0.0022),
                        (mid + aside * 1.05, 0.0062),
                        (mid + aside * 1.16, 0.0030),
                    ],
                    8,
                    Hide::Bare,
                    (gold * 0.8, gold * 1.3),
                    None,
                );
                for s in [-1.0f32, 1.0] {
                    let way = [
                        (CHIN + 0.158, 50.0 * s),
                        (CHIN + 0.128, 60.0 * s),
                        (CHIN + 0.085, 63.0 * s),
                        (CHIN + 0.040, 58.0 * s),
                        (CHIN - 0.010, 60.0 * s),
                        (CHIN - 0.050, 54.0 * s),
                    ];
                    let places = Self::laid(kind, &way, 11, 0.006);
                    self.rope(&places, 0.0080, LOOSE, ink);
                }
            }
            Style::Tail => {
                flat(self, 0.012, PARTED);
                let way = [
                    (CHIN + 0.050, 180.0),
                    (CHIN - 0.040, 180.0),
                    (1.400, 180.0),
                    (1.250, 180.0),
                    (1.100, 180.0),
                    (0.960, 180.0),
                ];
                let mut places = Self::laid(kind, &way, 28, 0.024);
                // It hangs straight, and not into the small of the back.
                let mut least = 0.0f32;
                for p in &mut places {
                    least = least.min(p.x).max(p.x - 0.045);
                    p.x = p.x.min(least);
                }
                self.rope(&places, 0.0270, PLAITED, ink);
                self.bound(&places[23..27]);
            }
        }
        self.bearded(kind, ink);
    }

    /// Hair wound into a ball, as far across as `half`.
    fn knot(&mut self, ink: Vec3, mid: Vec3, half: Vec3) {
        let rows: Vec<Vec<Vec3>> = (0..=6)
            .map(|k| {
                let (out, aside) = (k as f32 / 6.0 * PI).sin_cos();
                (0..=10)
                    .map(|n| {
                        let turn = n as f32 / 10.0 * TAU + k as f32 * 0.35;
                        let (s, c) = turn.sin_cos();
                        // Wound: it swells and sinks as it goes round.
                        let out = out * (1.0 + 0.07 * (turn * 2.0 + k as f32).sin());
                        mid + Vec3::new(out * c, out * s, aside) * half
                    })
                    .collect()
            })
            .collect();
        self.spread(&rows, Hide::Hair, |k, n, _| {
            ink * if (k + n).is_multiple_of(3) {
                0.72
            } else {
                1.05
            }
        });
    }

    /// A cord round hair that is drawn together.
    fn tie(&mut self, mid: Vec3, along: Vec3, half: f32) {
        let red = Vec3::new(0.110, 0.016, 0.014);
        let along = along.normalize() * 0.010;
        self.limb(
            &[(mid - along, half), (mid, half * 1.12), (mid + along, half)],
            9,
            Hide::Bare,
            (red, red * 0.7),
            None,
        );
    }

    /// A ribbon wound round the end of a plait.
    fn bound(&mut self, places: &[Vec3]) {
        let red = Vec3::new(0.110, 0.016, 0.014);
        let rows: Vec<(Vec3, f32)> = places.iter().map(|p| (*p, 0.0150)).collect();
        self.limb(&rows, 8, Hide::Bare, (red, red * 0.6), None);
    }

    /// A band of metal round the brow.
    fn circlet(&mut self, kind: &Human) {
        let form = |p: Vec3| kind.bust(p);
        let gold = Vec3::new(0.230, 0.140, 0.035);
        let rows: Vec<Vec<Vec3>> = [
            (0.030f32, 0.012f32),
            (0.0, 0.0165),
            (-0.055, 0.0165),
            (-0.085, 0.012),
        ]
        .iter()
        .map(|(up, off)| {
            (0..=20)
                .map(|n| {
                    let turn = 360.0 * n as f32 / 20.0;
                    let down = 0.80 - 0.17 * turn.to_radians().cos() - up;
                    let (mid, way) = Self::on_head(turn, down);
                    mid + way * (reach(&form, mid, way) + off)
                })
                .collect()
        })
        .collect();
        self.spread(&rows, Hide::Bare, |k, n, _| {
            gold * [0.35, 1.25, 0.8, 0.3][k] * if n.is_multiple_of(5) { 1.4 } else { 1.0 }
        });
    }

    fn bearded(&mut self, kind: &Human, ink: Vec3) {
        // How far it stands off, and how far below the chin it ends.
        let (thick, long) = match kind.beard {
            Beard::None | Beard::Stubble => return,
            Beard::Short => (0.011, 0.006),
            Beard::Full => (0.022, 0.062),
            Beard::Forked => (0.021, 0.105),
            Beard::Moustache => (0.0, 0.0),
        };
        let form = |p: Vec3| kind.bust(p);
        if long > 0.0 {
            const TURNS: [f32; 8] = [0.0, 9.0, 18.0, 28.0, 40.0, 54.0, 70.0, 88.0];
            let mut turns: Vec<f32> = TURNS.iter().rev().map(|t| -t).collect();
            turns.extend(&TURNS[1..]);
            const ROWS: usize = 8;
            let rows: Vec<Vec<Vec3>> = (0..=ROWS)
                .map(|k| {
                    let t = k as f32 / ROWS as f32;
                    turns
                        .iter()
                        .enumerate()
                        .map(|(n, turn)| {
                            let side = turn.abs();
                            let top = table(&CHEEK, side);
                            // It follows the jaw up to the ear.
                            let jaw = table(
                                &[(0.0, -0.004), (40.0, 0.000), (70.0, 0.026), (90.0, 0.075)],
                                side,
                            );
                            let down = match kind.beard {
                                Beard::Forked => table(
                                    &[
                                        (0.0, 0.35),
                                        (13.0, 1.0),
                                        (24.0, 0.90),
                                        (45.0, 0.15),
                                        (60.0, 0.0),
                                    ],
                                    side,
                                ),
                                _ => table(
                                    &[(0.0, 1.0), (24.0, 0.85), (50.0, 0.25), (70.0, 0.0)],
                                    side,
                                ),
                            };
                            let own = 1.0 + 0.10 * ((n * 5 % 3) as f32 - 1.0);
                            let low = jaw - long * down * own;
                            let y = table(&FACE, top + (low - top) * t);
                            let from =
                                Vec3::new(-0.002, CHIN + kind.drawn(y.max(jaw + 0.004)), 0.0);
                            let (s, c) = turn.to_radians().sin_cos();
                            let way = Vec3::new(c, 0.0, s);
                            // Below the jaw it draws together to its end.
                            let hangs = ((jaw - y) / (long * down).max(0.004)).clamp(0.0, 1.0);
                            let off =
                                thick * smooth(0.0, 0.16, t) * smooth(95.0, 60.0, side) + 0.0008;
                            let far =
                                (reach(&form, from, way) + off) * (1.0 - 0.34 * hangs * hangs);
                            let gather = if kind.beard == Beard::Forked {
                                1.0
                            } else {
                                1.0 - 0.32 * hangs
                            };
                            let p = from.with_y(CHIN + kind.drawn(y)) + way * far;
                            Vec3::new(p.x, p.y, p.z * gather)
                        })
                        .collect()
                })
                .collect();
            let mut rows = rows;
            // Closed below, in towards the throat.
            let last = rows[ROWS]
                .iter()
                .map(|p| Vec3::new(p.x - 0.022, p.y + 0.016, p.z * 0.8))
                .collect();
            rows.push(last);
            self.spread(&rows, Hide::Hair, |k, n, _| {
                let end = if k > ROWS { 0.3 } else { 1.0 };
                ink * 0.92 * end * if n.is_multiple_of(2) { 1.12 } else { 0.82 }
            });
        }
        // Over the lip, from the middle down past its corners.
        let droop = match kind.beard {
            Beard::Short => 0.010,
            Beard::Moustache => 0.030,
            _ => 0.020,
        };
        for s in [-1.0f32, 1.0] {
            let places: Vec<(Vec3, f32)> = (0..=5)
                .map(|k| {
                    let t = k as f32 / 5.0;
                    let y = table(&FACE, 0.0690 - 0.0045 * t - droop * t.powi(3));
                    let turn = (s * (2.0 + 24.0 * t)).to_radians();
                    let from = Vec3::new(-0.002, CHIN + kind.drawn(y), 0.0);
                    let way = Vec3::new(turn.cos(), 0.0, turn.sin());
                    let half = 0.0062 * (1.0 - 0.75 * t * t) + 0.0004;
                    (from + way * (reach(&form, from, way) + 0.0012), half)
                })
                .collect();
            let begun = self.corners.len();
            self.limb(&places, 8, Hide::Hair, (ink, ink * 0.9), None);
            for c in &mut self.corners[begun..] {
                c.on_marks = [c.on_hide[0] * 0.04, c.on_hide[1], LOOSE];
            }
        }
    }
}

/// The paint of hair: strands beside each other, that shine in a band where
/// they bend. `on` is how far round it lies and how far along, in metres, and
/// what it is drawn as.
pub(super) fn hair_of(p: Vec3, n: Vec3, tint: Vec3, on: Vec3, deep: f32) -> Vec3 {
    let how = on.z.round();
    let mut shade = 1.0;
    let (mut u, mut v) = (on.x, on.y);
    if how == PLAITED {
        // Two strands that cross, each over the other in turn.
        let across = (u / 0.032).fract() * 2.0 - 1.0;
        let row = v / 0.030 + 0.55 * across.abs();
        let t = row - row.floor();
        shade = 0.62 + 0.55 * smooth(0.0, 0.30, t) * smooth(1.08, 0.72, t);
        shade *= 0.72 + 0.28 * smooth(0.02, 0.22, across.abs());
        // Its hairs run askew.
        (u, v) = (v * 0.7 + across.abs() * 0.010, u);
    }
    if how == COMBED {
        // Wider strands, that do not break up where they run askew.
        u *= 0.45;
        v *= 0.5;
    }
    let strand = cloud(Vec3::new(u / 0.0042, v / 0.085, how * 9.0), 1.0, 111);
    let lock = cloud(Vec3::new(u / 0.017, v / 0.16, 3.0), 1.0, 112);
    let tone = 0.26 + 0.98 * strand + 0.75 * (lock - 0.5);
    // A band of light where the head turns down, broken by the strands.
    let band = smooth(0.20, 0.52, n.y) * smooth(0.92, 0.66, n.y);
    let shine = band * smooth(0.36, 0.74, strand);
    let mut ink = tint * tone.max(0.12) * shade * (0.86 + 0.22 * n.y);
    ink += (tint * 1.0 + 0.007) * 0.85 * shine * shade;
    // Here and there one is bleached, or rusty.
    let odd = cloud(Vec3::new(u / 0.0075, v / 0.60, 7.0), 1.0, 114);
    ink *= Vec3::ONE.lerp(Vec3::new(1.35, 1.18, 0.95), smooth(0.66, 0.84, odd));
    ink *= Vec3::ONE.lerp(Vec3::new(1.05, 0.70, 0.55), smooth(0.34, 0.18, odd));
    if how == PARTED && p.x > -0.055 || how == ASIDE && p.x > -0.035 {
        let line = if how == ASIDE { -0.030 } else { 0.0 };
        // The parting: a line of skin, between two dark ones.
        let off = (p.z - line).abs() + 0.0015 * (cloud(p, 0.02, 113) - 0.5);
        ink *= 1.0 - 0.45 * smooth(0.0085, 0.0030, off) * smooth(0.4, 0.9, n.y);
        ink = ink.lerp(
            Vec3::new(0.150, 0.080, 0.054),
            smooth(0.0034, 0.0016, off) * smooth(0.3, 0.7, n.y),
        );
    }
    if how == NETTED {
        let (a, b) = ((on.x + on.y) / 0.020, (on.x - on.y) / 0.020);
        let line = |t: f32| smooth(0.17, 0.09, (t - t.round()).abs());
        let (a, b) = (line(a), line(b));
        let gold = Vec3::new(0.260, 0.165, 0.045) * (0.8 + 0.6 * a * b);
        ink = ink.lerp(gold, a.max(b));
    }
    ink * (1.0 - 0.50 * deep) + 0.0015
}
