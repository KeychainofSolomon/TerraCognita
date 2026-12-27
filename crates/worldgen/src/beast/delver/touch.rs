//! Nothing goes through anybody: where a body is solid, and where a limb has
//! to be so as not to be in it. Bodies that press on each other are parted in
//! `life.rs`; here it is about their parts.

use super::pose::{JOINTS, Node, spine_at};
use super::{CUTS, Genes, mix};
use glam::Vec3;

/// Whether a place is inside a trunk, or closer to it than `room`; and then
/// the nearest that is not.
pub fn clears(g: &Genes, spine: &[Node; CUTS], p: Vec3, room: f32) -> Option<Vec3> {
    let near = |k: &usize| spine[*k].at.distance_squared(p);
    let k = (0..CUTS).min_by(|a, b| near(a).total_cmp(&near(b)))?;
    // Most are far off, and that is soon seen.
    if near(&k).sqrt() > (0.30 + g.rare.shell) * g.long + room {
        return None;
    }
    let ahead = (p - spine[k].at).dot(spine[k].turn * Vec3::X) / g.long;
    let f = k as f32 / (CUTS - 1) as f32 - ahead;
    if !(-0.01..=1.01).contains(&f) {
        return None;
    }
    let node = spine_at(spine, f);
    let own = node.turn.inverse() * (p - node.at);
    let [up, down, side, _] = g.cut(f).map(|v| v * g.long);
    let mut to = own;
    // A trunk is round, and a little higher on one side than on the other.
    let (high, wide) = (if own.y > 0.0 { up } else { down } + room, side + room);
    let within = (own.y / high).hypot(own.z / wide);
    if within < 1.0 {
        let out = if within > 0.05 {
            Vec3::new(own.x, own.y / within, own.z / within)
        } else {
            Vec3::new(own.x, -high, own.z)
        };
        to = out;
    }
    // Under a shell there is room, and through it there is none.
    if g.rare.shell > 0.0 && (0.12..0.92).contains(&f) {
        let rim = g.shelf(f.max(0.30), 1.0) * g.long;
        let (top, under) = (rim.y + room, rim.y - 0.045 * g.long - room);
        if to.z.abs() < rim.z + room && to.y > under && to.y < top + 0.02 * g.long {
            // Out by its rim or down, whichever is nearer.
            let (aside, below) = (rim.z + room - to.z.abs(), to.y - under);
            if aside < below {
                to.z += aside * to.z.signum();
            } else {
                to.y = under;
            }
        }
    }
    (to != own).then(|| node.at + node.turn * to)
}

/// Bends a limb round a trunk: its joints from `first` on leave it.
pub fn round(g: &Genes, spine: &[Node; CUTS], at: &mut [Vec3; JOINTS], first: usize, room: f32) {
    for p in &mut at[first..] {
        if let Some(to) = clears(g, spine, *p, room) {
            *p = to;
        }
    }
}

/// The legs of a body, whatever the ground does with them: none goes through
/// its trunk, through the rock or through another leg, and not only their
/// joints do not, but all that lies between those too. A foot that stands
/// stays where it is; what is over it gives way. `rock` tells how far off the
/// rock is, and which way that is.
pub fn legs(
    g: &Genes,
    spine: &[Node; CUTS],
    others: &[(Genes, [Node; CUTS])],
    all: &mut [(f32, f32, &mut [Vec3; JOINTS])],
    rock: impl Fn(Vec3) -> (f32, Vec3),
) {
    let last = (JOINTS - 1) as f32;
    // Moves a place on a leg, by moving the joints on both sides of it.
    let gives = |at: &mut [Vec3; JOINTS], t: f32, by: Vec3| {
        let j = (t as usize).min(JOINTS - 2);
        let u = t - j as f32;
        let (a, b) = (1.0 - u, u);
        let much = |k: usize| {
            if k < 2 {
                0.0
            } else if k == JOINTS - 1 {
                0.05
            } else {
                1.0
            }
        };
        let (a, b) = (a * much(j), b * much(j + 1));
        let sum = a * (1.0 - u) + b * u;
        if sum > 0.05 {
            at[j] += by * (a / sum).min(3.0);
            at[j + 1] += by * (b / sum).min(3.0);
        }
    };
    let on = |at: &[Vec3; JOINTS], t: f32| {
        let j = (t as usize).min(JOINTS - 2);
        at[j].lerp(at[j + 1], t - j as f32)
    };
    for _ in 0..4 {
        for (root, tip, at) in all.iter_mut() {
            for s in 4..=11 {
                let t = s as f32 * 0.5;
                let half = 0.85 * mix(*root, *tip, t / last);
                let p = on(at, t);
                if let Some(to) = clears(g, spine, p, half) {
                    gives(at, t, to - p);
                }
                for (o, nodes) in others {
                    if let Some(to) = clears(o, nodes, on(at, t), half) {
                        gives(at, t, to - on(at, t));
                    }
                }
                if s < 11 {
                    let p = on(at, t);
                    let (d, off) = rock(p);
                    if d < 0.6 * half {
                        gives(at, t, off * (0.6 * half - d));
                    }
                }
            }
        }
        for i in 1..all.len() {
            let (head, tail) = all.split_at_mut(i);
            let (r, e, at) = &mut tail[0];
            for (r2, e2, o) in head {
                if at[3].distance_squared(o[3]) > 9.0 * at[1].distance_squared(at[5]) {
                    continue;
                }
                for (s, z) in (5..=11).flat_map(|s| (5..=11).map(move |z| (s, z))) {
                    let (t, u) = (s as f32 * 0.5, z as f32 * 0.5);
                    let room = 0.9 * (mix(*r, *e, t / last) + mix(*r2, *e2, u / last));
                    let way = on(at, t) - on(o, u);
                    let d = way.length();
                    if d < room {
                        let by = way.normalize_or(Vec3::Y) * 0.5 * (room - d);
                        gives(at, t, by);
                        gives(o, u, -by);
                    }
                }
            }
        }
    }
}

/// Where two bodies press on each other the most: the way the first has to give,
/// by how much, and at which share of the length of each. A body is one tube
/// from ball to ball, so that nothing slips through between them. `bare`:
/// without what is before its head, for one that bites the other just now.
pub fn press(
    own: &[(Vec3, f32); 6],
    his: &[(Vec3, f32); 6],
    bare: [bool; 2],
    flat: Option<Vec3>,
) -> Option<(Vec3, f32, f32)> {
    let parts = |b: &[(Vec3, f32); 6], bare: bool| {
        let mut out: Vec<(Vec3, f32, Vec3, f32, f32)> = (usize::from(bare)..4)
            .map(|k| (b[k].0, b[k].1, b[k + 1].0, b[k + 1].1, k as f32 * 0.25))
            .collect();
        if !bare && b[5].1 > 0.0 {
            out.push((b[5].0, b[5].1, b[0].0, b[0].1, -0.25));
        }
        out
    };
    let mut worst: Option<(Vec3, f32, f32)> = None;
    let mut most = 0.0;
    let theirs = parts(his, bare[1]);
    for (p, r, q, s, f) in parts(own, bare[0]) {
        for (a, t, b, u, g) in &theirs {
            let (x, y) = closest(p, q, *a, *b);
            let (on, to) = (p.lerp(q, x), a.lerp(*b, y));
            let room = mix(r, s, x) + mix(*t, *u, y);
            let d = on - to;
            let deep = room - d.length();
            if deep <= most {
                continue;
            }
            // On the ground they part aside, and do not climb each other: and
            // where they lie across, along the shorter way out.
            let way = match flat {
                Some(up) => {
                    let level = d - up * d.dot(up);
                    if level.length() > 0.35 * room {
                        level.normalize()
                    } else {
                        let side = (*b - *a).cross(up).normalize_or(Vec3::X);
                        side * (own[2].0 - to).dot(side).signum()
                    }
                }
                None => d.normalize_or(Vec3::Y),
            };
            most = deep;
            let at = |f: f32, x: f32| (f + 0.25 * x).max(0.0);
            worst = Some((way * deep, at(f, x), at(*g, y)));
        }
    }
    worst
}

/// Of two stretches, how far along each they are nearest to one another.
fn closest(p: Vec3, q: Vec3, a: Vec3, b: Vec3) -> (f32, f32) {
    let (d, e, r) = (q - p, b - a, p - a);
    let (dd, ee, de) = (d.length_squared(), e.length_squared(), d.dot(e));
    let (dr, er) = (d.dot(r), e.dot(r));
    let den = dd * ee - de * de;
    let mut x = if den > 1e-9 {
        ((de * er - dr * ee) / den).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let mut y = if ee > 1e-9 { (de * x + er) / ee } else { 0.0 };
    if !(0.0..=1.0).contains(&y) {
        y = y.clamp(0.0, 1.0);
        x = if dd > 1e-9 {
            ((de * y - dr) / dd).clamp(0.0, 1.0)
        } else {
            0.0
        };
    }
    (x, y)
}

/// The balls a body is made of when others press on it: where, and how wide;
/// the last is what it carries before its head.
pub fn balls(g: &Genes, spine: &[Node; CUTS]) -> [(Vec3, f32); 6] {
    std::array::from_fn(|n| {
        if n == 5 {
            let long = 0.5 * g.rare.horns.max(g.head.gape) * g.long;
            return (spine[0].put(Vec3::X * long), 0.75 * long);
        }
        let k = n * 2;
        let f = k as f32 / (CUTS - 1) as f32;
        let [up, down, side, _] = g.cut(f);
        let shell = if (0.12..0.92).contains(&f) {
            g.shelf(f.max(0.30), 1.0).z
        } else {
            0.0
        };
        let stone = if n == 2 { 0.35 * g.rare.stone } else { 0.0 };
        let half = side.max(0.5 * (up + down)).max(shell).max(stone);
        (spine[k].at, half * g.long)
    })
}
