//! The building lab: a window in which one building is put together from
//! bodies, parts and stuff, and turned about.
//!
//! The kit is `tc_worldgen::built`. This is only the window. It draws with
//! the processor into a picture, so that what a test draws to a file is
//! what is seen here. Nothing here touches the world.

use egui::{ComboBox, RichText, Sense, Slider, TextureHandle};
use glam::DVec3;
use tc_worldgen::built::{
    Body, Building, Crown, Family, Form, Gallery, Kind, Made, Mark, Opening, Shape, Solid, Stands,
    Stuff, Style, Top,
};
use tc_worldgen::within::{CELL, Plan, Wishes, Within, rooms::ROLES};

/// What a face is painted as.
#[derive(Clone, Copy, PartialEq)]
enum Paint {
    Of(Stuff),
    Ground,
    Figure,
}

struct Piece {
    corners: [DVec3; 3],
    normal: DVec3,
    paint: Paint,
    dark: f32,
    /// How far plants have taken it.
    grown: f32,
    /// How much of the ancient builders' skin is gone.
    bared: f32,
    mark: Mark,
}

/// A number from 0 to 1 for a pair of whole numbers.
fn chance(a: i64, b: i64) -> f32 {
    let mut h = (a as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (b as u64).wrapping_mul(0xc2b2_ae3d_27d4_eb4f);
    h ^= h >> 29;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 32;
    (h & 0xffff) as f32 / 65_535.0
}

/// A number from 0 to 1 that changes smoothly from place to place.
fn drifting(x: f64, y: f64) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = ((x - i) as f32, (y - j) as f32);
    let (u, v) = (u * u * (3.0 - 2.0 * u), v * v * (3.0 - 2.0 * v));
    let at = |a: i64, b: i64| chance(i as i64 + a, j as i64 + b);
    let low = at(0, 0) + (at(1, 0) - at(0, 0)) * u;
    let high = at(0, 1) + (at(1, 1) - at(0, 1)) * u;
    low + (high - low) * v
}

/// One of several colours, by a number from 0 to 1, mixed between its
/// neighbours.
fn of_these(colours: &[[f32; 3]], pick: f32) -> [f32; 3] {
    let at = pick.clamp(0.0, 0.999) * (colours.len() - 1) as f32;
    let (i, t) = (at as usize, at.fract());
    [0, 1, 2].map(|k| colours[i][k] + (colours[i + 1][k] - colours[i][k]) * t)
}

/// Which of scattered seeds, one to a square, is nearest a place: its
/// square, how much further the next one is, and the way from the seed.
fn shard_at(x: f64, y: f64, seed: i64) -> (i64, i64, f64, f64, f64) {
    let (mut best, mut second) = ((f64::MAX, 0, 0, 0.0, 0.0), f64::MAX);
    for j in -1..=1 {
        for i in -1..=1 {
            let (a, b) = (x.floor() as i64 + i, y.floor() as i64 + j);
            let cx = a as f64 + 0.1 + 0.8 * f64::from(chance(a * 3 + seed, b * 5 + 1));
            let cy = b as f64 + 0.1 + 0.8 * f64::from(chance(a * 7 + 2, b * 11 + seed));
            let d = (x - cx).hypot(y - cy);
            if d < best.0 {
                second = best.0;
                best = (d, a, b, x - cx, y - cy);
            } else if d < second {
                second = d;
            }
        }
    }
    (best.1, best.2, second - best.0, best.3, best.4)
}

/// What time has done to a carved face.
struct Wear {
    /// From 0 to 1: how far a flake has come off here, and how high the
    /// rough floor of where it was stands.
    flaked: f32,
    floor: f32,
    /// From 0 to 1: a crack.
    crack: f32,
    /// From 0 to 1: how far carving is worn away.
    faded: f32,
}

/// The wear at a place of a face, so many metres from the edge of its
/// plate: edges lose more than middles, and some stretches more than
/// others.
fn wear(s: f64, v: f64, from_edge: f64) -> Wear {
    let shake = |k: f64, by: f64| {
        (
            s + by * f64::from(drifting(s * k, v * k + 17.0) - 0.5),
            v + by * f64::from(drifting(s * k + 29.0, v * k) - 0.5),
        )
    };
    let rough = f64::from(drifting(s * 0.55 + 70.0, v * 0.55));
    let near_edge = (1.0 - from_edge / 0.3).clamp(0.0, 1.0);
    let (mut flaked, mut floor) = (0.0f32, 0.0f32);
    // Great flakes, and small ones round them and by themselves.
    for (size, share, seed) in [(0.42, 0.85, 3), (0.13, 1.0, 8)] {
        let (x, y) = shake(5.0, 0.12);
        let (a, b, edge, dx, dy) = shard_at(x / size, y / size, seed);
        let likely = share * ((rough - 0.46) * 1.3).clamp(0.0, 0.55) + 0.34 * near_edge * rough;
        if f64::from(chance(a * 17 + seed, b * 23 + 5)) < likely {
            let deep = (edge / 0.16).clamp(0.0, 1.0) as f32;
            let tilt = f64::from(chance(a * 31, b * 7 + seed) - 0.5) * dx
                + f64::from(chance(a * 11 + 4, b * 37) - 0.5) * dy;
            if deep > flaked {
                flaked = deep;
                floor = (0.22 + 0.55 * tilt as f32).clamp(0.0, 0.6);
            }
        }
    }
    // Cracks run between great pieces, only where the stone is strained.
    let (x, y) = shake(1.6, 0.5);
    let (x, y) = (
        x + 0.05 * f64::from(drifting(s * 11.0, v * 11.0)),
        y + 0.05 * f64::from(drifting(s * 11.0 + 5.0, v * 11.0)),
    );
    let (_, _, edge, _, _) = shard_at(x / 1.7, y / 1.7, 5);
    let strained = drifting(s * 0.4 + 11.0, v * 0.4 + 90.0) > 0.47;
    let crack = if strained {
        1.0 - (edge * 1.7 / 0.022).clamp(0.0, 1.0) as f32
    } else {
        0.0
    };
    Wear {
        flaked,
        floor,
        crack,
        faded: ((drifting(s * 0.45 + 9.0, v * 0.45 + 50.0) - 0.40) / 0.3).clamp(0.0, 1.0),
    }
}

/// The ancient builders' stone: dark, in great plates grown together, worn
/// pale and rusty at their edges. By itself it is plain: what is carved
/// has its place, the same in all they built (`docs/builders-order.md`).
fn dark_stone(s: f64, v: f64, high: f64) -> ([f32; 3], f32) {
    let (rgb, stands, _) = dark_stone_cut(s, v, high, 0.0);
    (rgb, stands)
}

/// The same with something more cut in it, so deep from 0 to 1; and how far
/// that is still to be seen.
fn dark_stone_cut(s: f64, v: f64, high: f64, more: f32) -> ([f32; 3], f32, f32) {
    let (long, tall) = (6.2, 4.6);
    let row = (v / tall).floor();
    let along = s / long + 0.37 * (row as i64).rem_euclid(3) as f64;
    let (x, y) = (along - along.floor(), v / tall - row);
    let plate = chance(along.floor() as i64 * 5 + 3, row as i64 * 7 + 1);
    // Metres from the nearest edge of the plate; the edges waver.
    let waver = 0.09 * f64::from(drifting(s * 1.7, v * 1.7) - 0.5);
    let from_edge = ((0.5 - (x - 0.5).abs()) * long).min((0.5 - (y - 0.5).abs()) * tall) + waver;
    let stands = ((from_edge / 0.12).clamp(0.0, 1.0) as f32).sqrt();
    let old = wear(s, v, from_edge);
    let left = (1.0 - 0.8 * old.faded) * (1.0 - old.flaked);
    let grain = 0.5 * drifting(s * 1.1, v * 1.1)
        + 0.3 * drifting(s * 4.0 + 7.0, v * 4.0)
        + 0.2 * drifting(s * 17.0, v * 17.0);
    let own = of_these(
        &[
            [0.25, 0.24, 0.235],
            [0.36, 0.335, 0.315],
            [0.47, 0.43, 0.39],
        ],
        0.75 * grain + 0.25 * plate,
    );
    // Rust in patches, dust where an edge is worn, damp at the foot.
    let rust = ((drifting(s * 0.55 + 40.0, v * 0.55) + 0.3 * drifting(s * 3.1, v * 3.1) - 0.78)
        / 0.25)
        .clamp(0.0, 1.0);
    let worn = (1.0 - ((from_edge - 0.09) / 0.12).abs().min(1.0)) as f32
        * drifting(s * 2.3, v * 2.3 + 60.0);
    let damp = (1.0 - high / 1.6).clamp(0.0, 1.0) as f32;
    let toward =
        |rgb: [f32; 3], to: [f32; 3], by: f32| [0, 1, 2].map(|k| rgb[k] + (to[k] - rgb[k]) * by);
    let rgb = toward(own, [0.47, 0.30, 0.19], 0.32 * rust);
    let rgb = toward(rgb, [0.68, 0.61, 0.53], 0.5 * worn);
    let rgb = toward(rgb, [0.14, 0.145, 0.13], 0.4 * damp);
    // Where a flake came off the stone is rough and a little paler; a
    // crack is dark.
    let raw = 0.86 + 0.28 * drifting(s * 23.0, v * 23.0);
    let rgb = toward(rgb, [0.52, 0.475, 0.43].map(|c| c * raw), 0.5 * old.flaked);
    let rgb = toward(rgb, [0.10, 0.09, 0.085], 0.8 * old.crack);
    let stands = stands * (1.0 - 0.8 * more * left) * (0.85 + 0.15 * grain);
    let broken = old.floor + 0.12 * drifting(s * 31.0, v * 31.0);
    let stands = stands + (stands.min(broken) - stands) * old.flaked;
    (rgb, stands * (1.0 - 0.7 * old.crack), left)
}

/// Their ceilings: in each small square two quarter rounds, turned one way
/// or the other, join up with their neighbours' into a labyrinth.
fn labyrinth(s: f64, v: f64) -> f32 {
    let size = 0.5;
    let (i, j) = ((s / size).floor(), (v / size).floor());
    let (mut a, b) = (s / size - i, v / size - j);
    if chance(i as i64 * 3 + 11, j as i64 * 13 + 5) > 0.5 {
        a = 1.0 - a;
    }
    let near = (a.hypot(b) - 0.5)
        .abs()
        .min((1.0 - a).hypot(1.0 - b) - 0.5)
        .abs();
    1.0 - ((near - 0.13) / 0.08).clamp(0.0, 1.0) as f32
}

/// The chain along the foot of all they built: eight-sided links, each held
/// to the next by a lozenge, between two lines. It is as high as its stone
/// and always ends on a whole link.
fn chain(s: f64, over: f64, mark: Mark) -> f32 {
    let (high, wide) = (f64::from(mark.high), f64::from(mark.wide));
    if high <= 0.0 {
        return 0.0;
    }
    let pace = 1.55 * high;
    let (x, pace) = if wide > 0.0 {
        let pace = wide / (wide / pace).round().max(1.0);
        (s - f64::from(mark.mid) + 0.5 * wide, pace)
    } else {
        (s, pace)
    };
    let x = ((x / pace).rem_euclid(1.0) - 0.5) * pace / high;
    let y = over / high - 0.5;
    let (ax, ay) = (x.abs(), y.abs());
    let link = ax.max(ay).max((ax + ay) * std::f64::consts::FRAC_1_SQRT_2);
    let to = 0.5 * pace / high - ax;
    let ring = (link - 0.27).abs() - 0.035;
    let heart = 0.8 * (ax + ay) - 0.07;
    let tie = 0.7 * (to + ay) - 0.085;
    let bar = (ay - 0.025).max(0.30 - ax).max(0.13 - to);
    let lines = (ay - 0.40).abs() - 0.022;
    let near = ring.min(heart).min(tie).min(bar).min(lines);
    1.0 - (near / 0.03).clamp(0.0, 1.0) as f32
}

/// How deep their writing is cut at a place of its stone. A low stone
/// carries its saying in one line, whole, as often as it goes; a high one
/// carries signs in rows, from its top down.
fn writing(s: f64, over: f64, mark: Mark) -> f32 {
    let line = tc_worldgen::within::rooms::saying(mark.says);
    let (high, wide) = (f64::from(mark.high), f64::from(mark.wide));
    let many = line.signs.len();
    if many == 0 || high <= 0.0 {
        return 0.0;
    }
    if high < 0.75 {
        let size = high / 1.55;
        let y = (over - 0.5 * (high - size)) / size;
        if wide <= 0.0 {
            return line.cut((s / size).rem_euclid(line.long + 1.4), y);
        }
        let room = (wide - 0.12) / size;
        let times = ((room + 1.4) / (line.long + 1.4)).floor().max(1.0);
        let long = times * (line.long + 1.4) - 1.4;
        // A long saying on a short stone is cut smaller, not cut off.
        let less = (room / long).min(1.0);
        let x = ((s - f64::from(mark.mid)) / size) / less + 0.5 * long;
        let y = (y - 0.5) / less + 0.5;
        if !(-0.2..long + 0.2).contains(&x) {
            return 0.0;
        }
        return line.cut(x.max(0.0) % (line.long + 1.4), y);
    }
    let wide = if wide > 0.0 { wide } else { 1.0 };
    let size = 0.32f64.min((wide - 0.04) / 1.1);
    let (over_x, over_y) = (1.1 * size, 1.42 * size);
    let across = ((wide - 0.04) / over_x).floor().max(1.0);
    let rows = ((high - 0.08) / over_y).floor().max(1.0);
    let x = (s - f64::from(mark.mid)) / over_x + 0.5 * across;
    let y = (0.5 * high - over) / over_y + 0.5 * rows;
    if !(0.0..across).contains(&x) || !(0.0..rows).contains(&y) {
        return 0.0;
    }
    let k = (y.floor() * across + x.floor()) as usize % many;
    let (x, y) = (
        (x.fract() - 0.5) * 1.1 + 0.5,
        (0.5 - y.fract()) * 1.42 + 0.5,
    );
    line.signs[k].1.cut(x, y)
}

/// The ancient builders' writing, cut in their stone.
fn written(s: f64, v: f64, mark: Mark, over: f64) -> ([f32; 3], f32) {
    let cut = writing(s, over, mark);
    let (rgb, stands, left) = dark_stone_cut(s * 0.9 + 31.0, v * 0.9 + 1.7, 3.0, cut);
    let dark = 1.0 - 0.6 * cut * left;
    (rgb.map(|c| c * 1.08 * dark), stands)
}

/// The outside of one of their masses, by their order: the chain at its
/// foot, writing under its edge, and plain plates between.
fn ordered(s: f64, v: f64, high: f64, mark: Mark, over: f64) -> ([f32; 3], f32) {
    let whole = f64::from(mark.high);
    if whole < 3.0 || over < 0.0 {
        return dark_stone(s, v, high);
    }
    let foot = (0.075 * whole).clamp(0.5, 1.5);
    let line = (0.055 * whole).clamp(0.45, 1.05);
    let cut = if over < foot {
        let own = Mark {
            high: foot as f32,
            wide: 0.0,
            ..mark
        };
        chain(s, over, own)
    } else {
        let low = whole - 2.3 * line;
        if over > low && over < low + line {
            let size = line / 1.55;
            let saying = tc_worldgen::within::rooms::saying(0);
            let y = (over - low - 0.5 * (line - size)) / size;
            saying.cut((s / size).rem_euclid(saying.long + 1.4), y)
        } else {
            0.0
        }
    };
    let (rgb, stands, left) = dark_stone_cut(s, v, high, cut);
    (rgb.map(|c| c * (1.0 - 0.5 * cut * left)), stands)
}

/// What a scrying pool shows: a far place at dusk, the ruin the ancient
/// builders left there, and the gate that stands over it, in it or before
/// it. Sight bends round the gate's mouth by the rule of `gate.rs`, and
/// through it lies yet another place, where it is day.
fn far_sight(s: f64, v: f64, mark: Mark) -> [f32; 3] {
    use tc_worldgen::gate::{Gate, Side, Table};
    static BENT: std::sync::OnceLock<Table> = std::sync::OnceLock::new();
    let r = f64::from(mark.wide).max(0.1);
    let (x, y) = (
        (s - f64::from(mark.mid)) / r,
        -(v - f64::from(mark.foot)) / r,
    );
    // The water is never wholly still.
    let round = x.hypot(y);
    let stir = 0.012 * (26.0 * round).sin() * (1.2 - round).max(0.0);
    let (x, y) = (x + stir * x, y + stir * y);
    let mix = |a: [f32; 3], b: [f32; 3], t: f64| {
        let t = t.clamp(0.0, 1.0) as f32;
        [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
    };
    let hills = |x: f64, k: f64| 0.34 * f64::from(drifting(x * 1.6 + k, k)) - 0.36;
    // The place itself, and the one through the gate.
    let dusk = |x: f64, y: f64| {
        let sky = mix([0.62, 0.34, 0.42], [0.07, 0.08, 0.24], (y + 0.25) / 0.9);
        let star = chance((x * 60.0).floor() as i64, (y * 60.0).floor() as i64);
        let sky = if star > 0.985 { [0.8, 0.85, 1.0] } else { sky };
        let far = mix([0.27, 0.19, 0.33], sky, 0.35);
        let land = if y < hills(x, 5.0) + 0.05 { far } else { sky };
        // The ruin: a stepped mass, its top broken off, one claw standing.
        let (u, h) = (x + 0.42, y + 0.36);
        let steps = 0.34 - 0.085 * (h / 0.13).floor();
        let broken = 0.52 + 0.10 * (u * 34.0).sin() * (u * 13.0).cos() - 0.5 * u.max(0.0);
        let mass = h > 0.0 && u.abs() < steps && h < broken;
        let claw = (u - 0.34 - 0.9 * (h - 0.2).powi(2)).abs() < 0.022 && h > 0.0 && h < 0.5;
        let lit = (h - 0.09).abs() < 0.03 && u.abs() < 0.018;
        let land = if mass || claw {
            [0.055, 0.04, 0.075]
        } else {
            land
        };
        let land = if lit { [1.0, 0.6, 0.3] } else { land };
        if y < hills(x, 1.0) - 0.12 {
            mix([0.10, 0.09, 0.12], [0.17, 0.13, 0.17], (y + 1.0) / 0.7)
        } else {
            land
        }
    };
    let day = |x: f64, y: f64| {
        let sky = mix([0.98, 0.84, 0.56], [0.30, 0.66, 0.78], y + 0.3);
        if y < 1.4 * hills(x, 9.0) + 0.1 {
            mix([0.62, 0.36, 0.16], [0.86, 0.60, 0.30], (y + 1.0) * 0.9)
        } else {
            sky
        }
    };
    // In the sky, in the ground, or standing before the ruin.
    let (gx, gy, flat) =
        [(0.34, 0.34, 1.0), (0.36, -0.52, 0.42), (0.38, -0.16, 1.0)][usize::from(mark.says % 3)];
    let (dx, dy) = (x - gx, (y - gy) / flat);
    let off = dx.hypot(dy);
    // Seen from four mouths' width off.
    let table = BENT.get_or_init(|| Table::of(Gate::new(1.6, 0.9, 1.1), 6.4));
    let aim = off * 1.12;
    let rgb = if aim < 1.35 && off > 1.0e-4 {
        let seen = table.look(aim);
        let k = seen.lands / 1.12 / off;
        let (px, py) = (gx + dx * k, gy + dy * k * flat);
        match seen.side {
            Side::Near => dusk(px, py),
            Side::Far => day(dx * k * 1.3, dy * k * 1.3),
        }
    } else {
        dusk(x, y)
    };
    // Light gathers at its rim.
    let rim = (-((off - 0.225) / 0.022).powi(2)).exp() + 0.35 * (-(off - 0.225).abs() / 0.07).exp();
    let rgb = [0, 1, 2].map(|k| rgb[k] + [0.75, 0.9, 1.0][k] * rim as f32);
    let edge = ((1.0 - round) / 0.12).clamp(0.0, 1.0) as f32;
    rgb.map(|c| 0.9 * c * edge)
}

/// The ancient builders' frame: black crystal in long facets, each tilted
/// its own way. Most are black; a few throw back sea-green, violet or rose.
fn black_crystal(s: f64, v: f64) -> ([f32; 3], f32) {
    // Which of the scattered seeds is nearest, upright cells being longer.
    let (x, y) = (s / 0.30, v / 0.85);
    let (mut best, mut second) = ((f64::MAX, 0i64, 0i64), f64::MAX);
    for j in -1..=1 {
        for i in -1..=1 {
            let (a, b) = (x.floor() as i64 + i, y.floor() as i64 + j);
            let (cx, cy) = (
                a as f64 + 0.15 + 0.7 * f64::from(chance(a * 3, b * 5 + 1)),
                b as f64 + 0.15 + 0.7 * f64::from(chance(a * 7 + 2, b * 11)),
            );
            let d = (x - cx).hypot(y - cy);
            if d < best.0 {
                second = best.0;
                best = (d, a, b);
            } else if d < second {
                second = d;
            }
        }
    }
    let (_, a, b) = best;
    let edge = ((second - best.0) / 0.09).clamp(0.0, 1.0) as f32;
    let tilt = (
        chance(a * 13 + 4, b * 3) - 0.5,
        chance(a * 5, b * 17 + 9) - 0.5,
    );
    let slope = 0.5 + tilt.0 * (x - a as f64 - 0.5) as f32 + tilt.1 * (y - b as f64 - 0.5) as f32;
    let shine = chance(a * 19 + 1, b * 23 + 7);
    let colour = of_these(
        &[
            [0.16, 0.62, 0.62],
            [0.30, 0.34, 0.72],
            [0.52, 0.26, 0.66],
            [0.74, 0.40, 0.52],
        ],
        chance(a * 29, b * 31 + 3),
    );
    let lit = if shine > 0.78 {
        0.30 + 0.85 * slope.clamp(0.0, 1.0)
    } else {
        0.16 * shine
    };
    let rgb = [0, 1, 2].map(|k| 0.055 + colour[k] * lit + 0.16 * (1.0 - edge));
    (rgb, slope.clamp(0.0, 1.0))
}

/// What a place on a face is like: its own colour, and how far it stands
/// out, from 0 in a joint or a gap to 1 on the face of a stone or the lip
/// of a tile. None where one sees through it.
///
/// The patterns follow what the owner's pictures show (see
/// `docs/research/buildings-from-parts.md`, "Patterns, colour and depth"):
/// every stone, brick and tile has a colour of its own out of a few that
/// belong together; what stands back is dark; tiles are tongues that
/// overlap, slates thin and square, bricks long with pale mortar, clay
/// smooth with blotches and bare patches.
fn surface(
    paint: Paint,
    s: f64,
    v: f64,
    high: f64,
    mark: Mark,
    over: f64,
) -> Option<([f32; 3], f32)> {
    let part = |x: f64| x - x.floor();
    // How near the edge of a cell a place is, as a rise from 0 to 1 over
    // so wide a border.
    let rise =
        |x: f64, border: f64| ((0.5 - (part(x) - 0.5).abs()) / border).clamp(0.0, 1.0) as f32;
    let tone = |rgb: [f32; 3], by: f32| rgb.map(|c| c * by);
    Some(match paint {
        Paint::Ground => {
            let patch = chance((s * 1.5).floor() as i64, (v * 1.5).floor() as i64);
            (tone([0.36, 0.42, 0.24], 0.92 + 0.12 * patch), 0.5)
        }
        Paint::Figure => ([0.72, 0.20, 0.16], 0.5),
        Paint::Of(Stuff::Stone) => {
            // Courses of one height; in each, blocks of their own lengths,
            // two to three times as long as high, their edges worn round.
            let course = 0.36;
            let r = (v / course).floor() as i64;
            let along = s / 0.9 + chance(r, 91) as f64;
            let block = along.floor() as i64;
            let stands = rise(v / course, 0.07).min(rise(along, 0.035));
            let own = of_these(
                &[
                    [0.50, 0.49, 0.44],
                    [0.60, 0.58, 0.52],
                    [0.68, 0.66, 0.60],
                    [0.56, 0.57, 0.56],
                ],
                chance(r * 7 + 3, block),
            );
            // Damp and green low down, streaked under what stands out.
            let damp = ((1.4 - high) / 1.4).clamp(0.0, 1.0) as f32 * drifting(s * 0.8, v * 0.5);
            let worn = 0.9 + 0.2 * drifting(s * 3.0, v * 3.0);
            let rgb = tone(own, worn);
            (
                [0, 1, 2].map(|k| rgb[k] + ([0.30, 0.36, 0.22][k] - rgb[k]) * 0.55 * damp),
                stands,
            )
        }
        Paint::Of(Stuff::Script) => written(s, v, mark, over),
        Paint::Of(Stuff::Glow) => {
            let deep = drifting(s * 7.0, v * 3.0);
            let rgb = [1.0, 0.97, 0.90].map(|c| c * (0.85 + 0.15 * deep));
            (rgb, 1.0)
        }
        Paint::Of(Stuff::Skin) => ordered(s, v, high, mark, over),
        Paint::Of(Stuff::Chain) => {
            let cut = chain(s, over, mark);
            let (rgb, stands, left) = dark_stone_cut(s, v, high, cut);
            (rgb.map(|c| c * (1.0 - 0.45 * cut * left)), stands)
        }
        Paint::Of(Stuff::Maze) => {
            let cut = labyrinth(s, v);
            let (rgb, stands, left) = dark_stone_cut(s, v, 3.0, cut);
            (rgb.map(|c| c * (1.0 - 0.35 * cut * left)), stands)
        }
        Paint::Of(Stuff::Water) => {
            let run = drifting(s * 2.2, v * 2.2 + 3.0);
            (tone([0.05, 0.13, 0.15], 0.7 + 0.9 * run * run), run)
        }
        Paint::Of(Stuff::Sight) => (far_sight(s, v, mark), 1.0),
        Paint::Of(Stuff::Diamond) => black_crystal(s, v),
        Paint::Of(Stuff::Brick) => {
            let (long, tall, joint) = (0.24, 0.075, 0.014);
            let r = (v / tall).floor() as i64;
            let along = s / long + 0.5 * r.rem_euclid(2) as f64;
            let stands = rise(v / tall, joint / tall).min(rise(along, joint / long));
            let pick = chance(r, along.floor() as i64);
            let own = of_these(
                &[
                    [0.36, 0.17, 0.13],
                    [0.55, 0.26, 0.18],
                    [0.66, 0.33, 0.22],
                    [0.72, 0.44, 0.30],
                    [0.50, 0.30, 0.24],
                ],
                pick,
            );
            let mortar = [0.74, 0.70, 0.60];
            let speck = 0.92 + 0.16 * drifting(s * 40.0, v * 40.0);
            (
                [0, 1, 2].map(|k| mortar[k] + (own[k] * speck - mortar[k]) * stands.min(1.0)),
                stands,
            )
        }
        Paint::Of(Stuff::Plaster) => {
            // Clay smoothed by hand: slow swells, blotches, a darker foot
            // where rain splashes; here and there it has fallen and the
            // brick under it shows.
            let blotch = 0.6 * drifting(s * 0.7, v * 0.7) + 0.4 * drifting(s * 2.3 + 9.0, v * 2.3);
            let bare =
                drifting(s * 0.45 + 31.0, v * 0.45 + 7.0) + 0.25 * drifting(s * 3.0, v * 3.0);
            if bare > 1.12 {
                let (rgb, stands) = surface(Paint::Of(Stuff::Brick), s, v, high, mark, over)?;
                return Some((tone(rgb, 0.9), 0.35 * stands));
            }
            let edge = ((1.12 - bare) / 0.03).clamp(0.0, 1.0);
            let splash = ((0.7 - high) / 0.7).clamp(0.0, 1.0) as f32;
            let own = of_these(
                &[[0.70, 0.58, 0.42], [0.82, 0.72, 0.55], [0.90, 0.83, 0.66]],
                blotch,
            );
            (
                tone(
                    own,
                    1.0 - 0.28 * splash * (0.5 + 0.5 * drifting(s * 2.0, 3.0)),
                ),
                0.6 + 0.3 * drifting(s * 1.3, v * 1.3) * edge + 0.1 * edge,
            )
        }
        Paint::Of(Stuff::Timber) => {
            let plank = (s / 0.24).floor() as i64;
            let grain = drifting(s * 60.0 + plank as f64 * 5.0, v * 1.5);
            let own = of_these(
                &[[0.30, 0.20, 0.13], [0.42, 0.29, 0.18], [0.50, 0.36, 0.23]],
                0.5 * chance(plank, 7) + 0.5 * grain,
            );
            (own, rise(s / 0.24, 0.05) * (0.85 + 0.15 * grain))
        }
        Paint::Of(Stuff::Lattice) => {
            let strip = |x: f64| (part(x / 0.2) - 0.5).abs() > 0.34;
            // Posts every 1.2 m keep it together.
            let post = (part(s / 1.2) - 0.5).abs() > 0.45;
            if !(strip(s + v) || strip(s - v) || post) {
                return None;
            }
            // One set of strips lies over the other.
            let over = if post {
                1.0
            } else if strip(s + v) {
                0.8
            } else {
                0.45
            };
            (tone([0.62, 0.44, 0.24], if post { 0.8 } else { 1.0 }), over)
        }
        Paint::Of(Stuff::Thatch) => {
            // Layers a pace deep, each ending in a thick shaggy edge over
            // the next; fine straws down the slope.
            let layer = part(v / 0.9) as f32;
            let straw = drifting(s * 45.0, v * 2.0);
            let shag = 0.08 * drifting(s * 9.0, 1.0);
            let own = of_these(
                &[[0.40, 0.33, 0.18], [0.58, 0.49, 0.27], [0.70, 0.62, 0.36]],
                0.6 * straw + 0.4 * (1.0 - layer),
            );
            // Rows run with the height, so the low end of a layer is at 0.
            (
                own,
                (0.35 + 0.65 * (1.0 - layer) - shag).clamp(0.0, 1.0) * (0.85 + 0.15 * straw),
            )
        }
        Paint::Of(Stuff::Framed) => {
            // Posts a long pace apart, rails at every storey, and in some
            // panels a slanting brace; plaster between.
            let (post, storey, thick) = (1.15, 1.35, 0.085);
            let near =
                |x: f64, every: f64| (part(x / every) - 0.5).abs() * every > 0.5 * every - thick;
            let panel = ((s / post).floor() as i64, (v / storey).floor() as i64);
            let (px, pv) = (part(s / post), part(v / storey));
            let lean = chance(panel.0, panel.1);
            let slant = if lean > 0.66 {
                ((px - pv) * post.min(storey)).abs() < thick
            } else if lean < 0.2 {
                ((px + pv - 1.0) * post.min(storey)).abs() < thick
            } else {
                false
            };
            if near(s, post) || near(v, storey) || slant {
                let grain = drifting(s * 30.0, v * 30.0);
                (
                    of_these(
                        &[[0.16, 0.11, 0.09], [0.24, 0.16, 0.12], [0.30, 0.21, 0.15]],
                        grain,
                    ),
                    1.0,
                )
            } else {
                let (rgb, stands) = surface(Paint::Of(Stuff::Plaster), s, v, high, mark, over)?;
                (rgb, 0.45 * stands)
            }
        }
        Paint::Of(Stuff::Turf) => {
            let tuft = 0.6 * drifting(s * 9.0, v * 9.0) + 0.4 * drifting(s * 1.3, v * 1.3);
            (
                of_these(
                    &[
                        [0.17, 0.17, 0.09],
                        [0.27, 0.28, 0.15],
                        [0.42, 0.44, 0.22],
                        [0.49, 0.51, 0.28],
                    ],
                    tuft,
                ),
                drifting(s * 14.0, v * 14.0),
            )
        }
        Paint::Of(Stuff::Tile | Stuff::Slate | Stuff::Copper) => {
            let copper = paint == Paint::Of(Stuff::Copper);
            let slate = paint == Paint::Of(Stuff::Slate);
            // Rows up the slope; each tile covers the top of the one below
            // and is seen from its lip up to the next lip.
            let (shows, wide) = if slate { (0.20, 0.30) } else { (0.21, 0.24) };
            let r = (v / shows).floor() as i64;
            // Clay tiles are laid by eye: each row a little off, each tile
            // a little wider or narrower.
            let wobble = if slate {
                0.0
            } else {
                0.012 * (drifting(s * 2.0, r as f64) as f64 - 0.5)
            };
            let y = 1.0 - part(v / shows + wobble / shows);
            let along = s / wide + 0.5 * r.rem_euclid(2) as f64 + 0.3 * chance(r, 5) as f64;
            let tile = along.floor() as i64;
            let x = part(along) - 0.5;
            // A clay tile's lip is a rounded tongue; a slate's is square.
            let lip = if slate {
                1.0
            } else {
                1.0 - 0.38 * (1.0 - (1.0 - (2.0 * x).powi(2)).max(0.0).sqrt())
            };
            let beside = ((0.5 - x.abs()) / if slate { 0.02 } else { 0.05 }).clamp(0.0, 1.0);
            // Past its lip one looks down on the tile below, in its shadow.
            let gap = y > lip;
            let pick = chance(r * 13 + 1, tile);
            let own = if copper {
                // Gone green, paler where the rain runs.
                of_these(
                    &[
                        [0.15, 0.22, 0.17],
                        [0.24, 0.36, 0.30],
                        [0.36, 0.50, 0.42],
                        [0.55, 0.68, 0.58],
                    ],
                    pick,
                )
            } else if slate {
                of_these(
                    &[
                        [0.20, 0.23, 0.29],
                        [0.28, 0.32, 0.39],
                        [0.35, 0.39, 0.45],
                        [0.30, 0.36, 0.36],
                    ],
                    pick,
                )
            } else {
                of_these(
                    &[
                        [0.38, 0.20, 0.19],
                        [0.54, 0.31, 0.28],
                        [0.72, 0.44, 0.36],
                        [0.89, 0.58, 0.45],
                        [0.80, 0.61, 0.50],
                    ],
                    pick,
                )
            };
            if gap {
                (tone(own, 0.45), 0.0)
            } else {
                // It rises towards its lip, and its lip is worn pale.
                let near_lip = (y / lip) as f32;
                let depth = if slate { 0.35 } else { 1.0 };
                (
                    tone(own, 0.86 + 0.2 * near_lip.powi(4)),
                    (1.0 - depth + depth * near_lip) * beside as f32,
                )
            }
        }
    })
}

/// How a place on a face is seen: its colour under the light, or none where
/// one sees through it. `lit` says how much light a face turned any way
/// gets; what stands back in the pattern gets less, and its slopes turn it
/// to or from the light.
/// Leaves of ivy, each its own dull green, standing out from what they
/// grow on; and moss, soft and low. The greens are the owner's pictures':
/// olive and darker than the stone, never a bright green.
fn grown_over(s: f64, v: f64, moss: bool) -> ([f32; 3], f32) {
    if moss {
        let soft = 0.6 * drifting(s * 5.0, v * 5.0) + 0.4 * drifting(s * 19.0, v * 19.0);
        return (
            of_these(
                &[[0.19, 0.24, 0.16], [0.28, 0.34, 0.22], [0.40, 0.43, 0.22]],
                soft,
            ),
            0.4 + 0.6 * soft,
        );
    }
    let leaf = 0.13;
    let row = (v / leaf).floor() as i64;
    let along = s / leaf + 0.5 * row.rem_euclid(2) as f64 + 0.4 * chance(row, 17) as f64;
    let (x, y) = (
        along - along.floor() - 0.5,
        v / leaf - (v / leaf).floor() - 0.5,
    );
    let round = (1.0 - (x * x + y * y) * 3.4).max(0.0) as f32;
    let own = of_these(
        &[
            [0.10, 0.12, 0.07],
            [0.17, 0.20, 0.11],
            [0.25, 0.28, 0.15],
            [0.33, 0.33, 0.19],
        ],
        chance(row * 5 + 2, along.floor() as i64) * 0.7 + 0.3 * round,
    );
    (own, round.sqrt())
}

fn painted(
    paint: Paint,
    at: DVec3,
    normal: DVec3,
    grown: f32,
    bared: f32,
    mark: Mark,
    lit: &dyn Fn(DVec3) -> [f32; 3],
) -> Option<[f32; 3]> {
    // Where the ancient builders' skin is gone one sees past it; round the
    // wound it is dead and grey, and at its very rim new stone grows.
    let wound = if bared > 0.0 && paint == Paint::Of(Stuff::Skin) {
        let by = tc_worldgen::built::lost(at, f64::from(bared));
        if by > 0.0 {
            return None;
        }
        -by as f32
    } else {
        1.0
    };
    // Across the face and up it, in metres.
    let steep = (1.0 - normal.y * normal.y).sqrt();
    let (across, up) = if normal.y.abs() < 0.95 {
        let across = DVec3::Y.cross(normal).normalize();
        (across, normal.cross(across))
    } else {
        (DVec3::X, DVec3::Z)
    };
    let place = |p: DVec3| {
        if normal.y.abs() < 0.95 {
            (p.dot(across), p.y / steep.max(0.2))
        } else {
            (p.x, p.z)
        }
    };
    let (s, v) = place(at);
    // Metres up the face from where its mark begins.
    let over = (at.y - f64::from(mark.foot)) / steep.max(0.2);
    // Where plants have taken it: ivy climbs from the ground, thinning
    // upward, in great patches with ragged edges; moss lies on what faces
    // up. Not on what one sees through.
    let green = if grown > 0.0 && matches!(paint, Paint::Of(stuff) if stuff != Stuff::Lattice) {
        let up = normal.y > 0.45;
        let patch =
            0.65 * drifting(s * 0.45 + 3.0, v * 0.45) + 0.35 * drifting(s * 2.1, v * 2.1 + 8.0);
        let reach = 3.0 + 16.0 * f64::from(grown);
        let cover = if up {
            0.85 * grown - 0.42 + patch
        } else {
            0.9 * grown - 0.9 * (at.y / reach) as f32 - 0.22 + patch
        };
        (cover > 0.5).then_some(up)
    } else {
        None
    };
    let (own, stands) = match green {
        Some(moss) => grown_over(s, v, moss),
        None => surface(paint, s, v, at.y, mark, over)?,
    };
    let own = if wound < 0.05 {
        let fresh = (1.0 - wound / 0.016).clamp(0.0, 1.0);
        let dead = (1.0 - wound / 0.05) * drifting(s * 9.0, v * 9.0);
        [0, 1, 2].map(|k| {
            let grey = own[k] + ([0.30, 0.29, 0.29][k] - own[k]) * 0.7 * dead;
            grey + ([0.80, 0.73, 0.62][k] - grey) * fresh
        })
    } else {
        own
    };
    // How deep each pattern is cut, in metres.
    let deep = match paint {
        _ if green.is_some() => 0.04,
        Paint::Of(Stuff::Tile | Stuff::Copper) => 0.035,
        Paint::Of(Stuff::Turf) => 0.05,
        Paint::Of(Stuff::Framed) => 0.02,
        Paint::Of(Stuff::Thatch) => 0.06,
        Paint::Of(Stuff::Stone | Stuff::Slate | Stuff::Timber | Stuff::Lattice) => 0.015,
        Paint::Of(Stuff::Brick) => 0.008,
        Paint::Of(Stuff::Plaster) => 0.02,
        Paint::Of(Stuff::Skin) => 0.05,
        Paint::Of(Stuff::Diamond) => 0.05,
        Paint::Of(Stuff::Script | Stuff::Chain) => 0.03,
        Paint::Of(Stuff::Maze) => 0.05,
        Paint::Of(Stuff::Water) => 0.05,
        _ => 0.0,
    };
    let turned = if deep > 0.0 {
        let step = 0.006;
        let beside = |ds: f64, dv: f64| match green {
            Some(moss) => grown_over(s + ds, v + dv, moss).1,
            None => surface(paint, s + ds, v + dv, at.y, mark, over + dv).map_or(0.0, |x| x.1),
        };
        let (by_s, by_v) = (
            (beside(step, 0.0) - stands) as f64 / step * deep,
            (beside(0.0, step) - stands) as f64 / step * deep,
        );
        (normal - across * by_s.clamp(-2.0, 2.0) - up * by_v.clamp(-2.0, 2.0)).normalize()
    } else {
        normal
    };
    // Light does not reach into a joint.
    let reached = 0.55 + 0.45 * stands;
    let light = lit(turned);
    Some([0, 1, 2].map(|k| own[k] * light[k] * reached))
}

/// A standing figure so many metres tall, for scale: legs, trunk and head.
fn figure(at: DVec3, tall: f64, out: &mut Vec<Piece>) {
    let mut shape = Shape::default();
    let block = |shape: &mut Shape, wide: f64, deep: f64, low: f64, high: f64| {
        let b = Building {
            bodies: vec![Body {
                wall: Stuff::Timber,
                roof: Stuff::Timber,
                ..Body::new(Solid::Box { wide, deep }, high - low)
            }],
        };
        shape.faces.extend(b.shape().faces.into_iter().map(|mut f| {
            f.corners = f.corners.map(|c| c + at + DVec3::Y * low);
            f
        }));
    };
    block(&mut shape, 0.26 * tall, 0.14 * tall, 0.0, 0.52 * tall);
    block(
        &mut shape,
        0.30 * tall,
        0.16 * tall,
        0.52 * tall,
        0.86 * tall,
    );
    block(&mut shape, 0.13 * tall, 0.13 * tall, 0.87 * tall, tall);
    out.extend(shape.faces.into_iter().map(|f| Piece {
        corners: f.corners,
        normal: f.normal,
        paint: Paint::Figure,
        dark: 0.0,
        grown: 0.0,
        bared: 0.0,
        mark: Mark::default(),
    }));
}

/// The building as a picture of the given size, four bytes a pixel. `turn`
/// and `tilt` are degrees round it and above the level; `tall` is the
/// height of the figure that stands by it; `fine` draws each pixel from
/// four.
pub fn picture(
    building: &Building,
    turn: f32,
    tilt: f32,
    tall: f64,
    size: (usize, usize),
    fine: bool,
) -> Vec<u8> {
    let shape = building.shape();
    let (low, high) = if shape.faces.is_empty() {
        (DVec3::splat(-1.0), DVec3::splat(1.0))
    } else {
        shape.bounds()
    };
    let mut pieces: Vec<Piece> = shape
        .faces
        .iter()
        .map(|f| Piece {
            corners: f.corners,
            normal: f.normal,
            paint: Paint::Of(f.stuff),
            dark: f.dark,
            grown: f.grown,
            bared: f.bared,
            mark: f.mark,
        })
        .collect();
    // The figure stands before the first way in, a step aside.
    let stand = shape
        .holes
        .first()
        .map_or(DVec3::new(high.x + 1.0, 0.0, high.z + 1.0), |h| {
            let aside = DVec3::Y.cross(h.out);
            let at = h.foot + h.out * 1.3 + aside * (0.5 * h.wide + 0.5);
            // On whatever lies before the door, a terrace or the ground.
            let floor = shape.floor(at.x, at.z, h.foot.y + 0.5).unwrap_or(0.0);
            DVec3::new(at.x, floor.max(0.0), at.z)
        });
    figure(stand, tall, &mut pieces);
    let reach = (high - low).length().max(4.0);
    let middle = DVec3::new(
        0.5 * (low.x + high.x),
        0.45 * high.y,
        0.5 * (low.z + high.z),
    );
    // The ground about it: a round in small pieces, so that only those
    // behind the eye are left out. Further off it is a plain colour.
    let wide = 1.5 * reach;
    let (rings, round) = (10, 36);
    let at = |ring: usize, k: usize| {
        let a = std::f64::consts::TAU * k as f64 / round as f64;
        let r = wide * ring as f64 / rings as f64;
        DVec3::new(middle.x + a.sin() * r, 0.0, middle.z + a.cos() * r)
    };
    for ring in 0..rings {
        for k in 0..round {
            let c = [
                at(ring, k),
                at(ring, k + 1),
                at(ring + 1, k + 1),
                at(ring + 1, k),
            ];
            for corners in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] {
                pieces.push(Piece {
                    corners,
                    normal: DVec3::Y,
                    paint: Paint::Ground,
                    dark: 0.0,
                    grown: 0.0,
                    bared: 0.0,
                    mark: Mark::default(),
                });
            }
        }
    }

    let scale = if fine { 2 } else { 1 };
    let (w, h) = (size.0 * scale, size.1 * scale);
    let (st, ct) = (
        f64::from(turn).to_radians().sin_cos(),
        f64::from(tilt.clamp(-5.0, 85.0)).to_radians().sin_cos(),
    );
    let back = DVec3::new(st.0 * ct.1, ct.0, st.1 * ct.1);
    let half_view = 17.0_f64.to_radians().tan();
    let eye = middle + back * (0.62 * reach / half_view);
    let right = DVec3::Y.cross(back).normalize();
    let up = back.cross(right);
    let focal = 0.5 * h as f64 / half_view;
    // Each corner on the picture, with one over its distance.
    let seen = |p: DVec3| {
        let d = p - eye;
        let depth = -d.dot(back);
        (
            0.5 * w as f64 + focal * d.dot(right) / depth,
            0.5 * h as f64 - focal * d.dot(up) / depth,
            depth,
        )
    };
    let sun = DVec3::new(0.45, 0.78, 0.44).normalize();
    let mut colour = vec![[0.0f32; 3]; w * h];
    let mut nearest = vec![f32::MAX; w * h];
    // Sky above the line where level ground would end, ground below it.
    let ends = 0.5 * h as f64 - focal * (ct.0 / ct.1);
    for (y, line) in colour.chunks_mut(w).enumerate() {
        let t = (y as f64 / ends.max(1.0)).min(1.0) as f32;
        let sky = [0.50 + 0.30 * t, 0.66 + 0.22 * t, 0.86 + 0.08 * t];
        // Far ground pales into the air.
        let near = ((y as f64 - ends) / (0.3 * h as f64)).clamp(0.0, 1.0) as f32;
        let (far, ground) = ([0.60f32, 0.68, 0.62], [0.33f32, 0.38, 0.22]);
        let land = [0, 1, 2].map(|i| far[i] + (ground[i] - far[i]) * near);
        line.fill(if (y as f64) < ends { sky } else { land });
    }
    for piece in &pieces {
        let c = piece.corners.map(seen);
        if c.iter().any(|c| c.2 < 0.2) {
            continue;
        }
        let area = (c[1].0 - c[0].0) * (c[2].1 - c[0].1) - (c[2].0 - c[0].0) * (c[1].1 - c[0].1);
        if area.abs() < 1.0e-9 {
            continue;
        }
        let x0 = c
            .iter()
            .map(|c| c.0)
            .fold(f64::MAX, f64::min)
            .floor()
            .max(0.0) as usize;
        let x1 = (c.iter().map(|c| c.0).fold(f64::MIN, f64::max).ceil() as isize)
            .clamp(0, w as isize) as usize;
        let y0 = c
            .iter()
            .map(|c| c.1)
            .fold(f64::MAX, f64::min)
            .floor()
            .max(0.0) as usize;
        let y1 = (c.iter().map(|c| c.1).fold(f64::MIN, f64::max).ceil() as isize)
            .clamp(0, h as isize) as usize;
        // Lit by the sun and by the sky; a face turned from the eye is
        // seen from behind and lit as its other side.
        let normal = if piece.normal.dot(eye - piece.corners[0]) < 0.0 {
            -piece.normal
        } else {
            piece.normal
        };
        // Warm from the sun, cool from the sky, and a little thrown back
        // by the ground on what is turned from the sun: so what is lit
        // leans to yellow and what is shaded to blue and violet, as in the
        // owner's pictures.
        let light = |n: DVec3| -> [f32; 3] {
            let sunny = n.dot(sun).max(0.0) as f32;
            let sky = (0.62 + 0.38 * n.y) as f32;
            let back = n.dot(DVec3::new(-sun.x, 0.15, -sun.z).normalize()).max(0.0) as f32;
            [
                0.78 * sunny + 0.36 * sky + 0.12 * back,
                0.70 * sunny + 0.39 * sky + 0.10 * back,
                0.56 * sunny + 0.50 * sky + 0.07 * back,
            ]
        };
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let w0 = ((c[1].0 - px) * (c[2].1 - py) - (c[2].0 - px) * (c[1].1 - py)) / area;
                let w1 = ((c[2].0 - px) * (c[0].1 - py) - (c[0].0 - px) * (c[2].1 - py)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                // Shares of the corners as they are in the world, not on
                // the picture.
                let (a, b, d) = (w0 / c[0].2, w1 / c[1].2, w2 / c[2].2);
                let depth = 1.0 / (a + b + d);
                if depth as f32 >= nearest[y * w + x] {
                    continue;
                }
                let at =
                    (piece.corners[0] * a + piece.corners[1] * b + piece.corners[2] * d) * depth;
                let Some(seen) = painted(
                    piece.paint,
                    at,
                    normal,
                    piece.grown,
                    piece.bared,
                    piece.mark,
                    &light,
                ) else {
                    continue;
                };
                nearest[y * w + x] = depth as f32;
                let inside = 1.0 - 0.93 * piece.dark;
                colour[y * w + x] = seen.map(|c| c * inside);
            }
        }
    }
    let mut out = Vec::with_capacity(size.0 * size.1 * 4);
    for y in 0..size.1 {
        for x in 0..size.0 {
            let mut sum = [0.0f32; 3];
            for j in 0..scale {
                for i in 0..scale {
                    let c = colour[(y * scale + j) * w + x * scale + i];
                    sum = [sum[0] + c[0], sum[1] + c[1], sum[2] + c[2]];
                }
            }
            let n = (scale * scale) as f32;
            out.extend(sum.map(|c| ((c / n).clamp(0.0, 1.0) * 255.0) as u8));
            out.push(255);
        }
    }
    out
}

const SIZE: (usize, usize) = (640, 520);

/// Where one stands and what one looks at.
#[derive(Clone, Copy)]
pub struct Look {
    pub eye: DVec3,
    pub at: DVec3,
    /// Degrees from the top of the picture to its foot.
    pub view: f64,
}

/// A picture of a building of the ancient builders with its inside: from
/// within, lit by its own crystals; or from outside, cut open along an
/// upright plane (level way out of the plane, and metres along it), with
/// the mass that was cut in one flat colour.
pub fn within_picture(
    building: &Building,
    within: &Within,
    look: Look,
    cut: Option<(DVec3, f64)>,
    size: (usize, usize),
    fine: bool,
) -> Vec<u8> {
    let (shell, inside, lights) = within.joined_to(building);
    let faces = shell
        .faces
        .iter()
        .map(|f| (f, false))
        .chain(inside.faces.iter().map(|f| (f, true)));
    let scale = if fine { 2 } else { 1 };
    let (w, h) = (size.0 * scale, size.1 * scale);
    let back = (look.eye - look.at).normalize();
    let right = DVec3::Y.cross(back).normalize();
    let up = back.cross(right);
    let focal = 0.5 * h as f64 / (0.5 * look.view).to_radians().tan();
    let sun = DVec3::new(0.45, 0.78, 0.44).normalize();
    let mut colour = vec![[0.0f32; 3]; w * h];
    if cut.is_some() {
        for (y, line) in colour.chunks_mut(w).enumerate() {
            let t = y as f32 / h as f32;
            line.fill([0.62 - 0.30 * t, 0.70 - 0.32 * t, 0.80 - 0.42 * t]);
        }
    }
    let mut nearest = vec![f32::MAX; w * h];
    // The nearest first, so that little is painted only to be hidden.
    let mut faces: Vec<_> = faces
        .filter(|(f, _)| match cut {
            // Looking down on one floor, what lies under it is left out.
            Some((n, far)) if n.y > 0.5 => f.corners.iter().any(|c| c.y > far - 3.8),
            _ => true,
        })
        .collect();
    faces.sort_by_cached_key(|(f, _)| {
        let m = (f.corners[0] + f.corners[1] + f.corners[2]) / 3.0;
        ((m - look.eye).length() * 64.0) as i64
    });
    let near = 0.08;
    // A floor seen from above is there to be read as a plan.
    let above = cut.is_some_and(|(n, _)| n.y > 0.5);
    for (face, own) in faces {
        // Only the lights that reach it.
        let near_it: Vec<&tc_worldgen::within::Light> = if own {
            let m = (face.corners[0] + face.corners[1] + face.corners[2]) / 3.0;
            let r = face.corners.map(|c| (c - m).length());
            let r = r[0].max(r[1]).max(r[2]);
            lights
                .iter()
                .filter(|l| (l.at - m).length() < l.reach + r)
                .collect()
        } else {
            Vec::new()
        };
        // In the eye's frame: to the right, up, and away.
        let c = face.corners.map(|p| {
            let d = p - look.eye;
            DVec3::new(d.dot(right), d.dot(up), -d.dot(back))
        });
        // What reaches behind the eye is cut off just before it.
        let mut ring: Vec<DVec3> = Vec::with_capacity(4);
        for k in 0..3 {
            let (a, b) = (c[k], c[(k + 1) % 3]);
            if a.z >= near {
                ring.push(a);
            }
            if (a.z >= near) != (b.z >= near) {
                ring.push(a.lerp(b, (near - a.z) / (b.z - a.z)));
            }
        }
        let behind = face.normal.dot(look.eye - face.corners[0]) < 0.0;
        // Solid stone seen from inside is what the cut laid open.
        let section = cut.is_some() && behind && face.stuff == Stuff::Skin;
        if behind && own && cut.is_none() && face.stuff == Stuff::Skin {
            continue;
        }
        let normal = if behind { -face.normal } else { face.normal };
        for k in 1..ring.len().saturating_sub(1) {
            let t = [ring[0], ring[k], ring[k + 1]];
            let q = t.map(|p| {
                (
                    0.5 * w as f64 + focal * p.x / p.z,
                    0.5 * h as f64 - focal * p.y / p.z,
                )
            });
            let area =
                (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * (q[1].1 - q[0].1);
            if area.abs() < 1.0e-9 {
                continue;
            }
            let least = |f: fn(&(f64, f64)) -> f64| q.iter().map(f).fold(f64::MAX, f64::min);
            let most = |f: fn(&(f64, f64)) -> f64| q.iter().map(f).fold(f64::MIN, f64::max);
            let (x0, x1) = (
                least(|p| p.0).max(0.0) as usize,
                (most(|p| p.0).ceil().clamp(0.0, w as f64)) as usize,
            );
            let (y0, y1) = (
                least(|p| p.1).max(0.0) as usize,
                (most(|p| p.1).ceil().clamp(0.0, h as f64)) as usize,
            );
            for y in y0..y1 {
                for x in x0..x1 {
                    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                    let w0 = ((q[1].0 - px) * (q[2].1 - py) - (q[2].0 - px) * (q[1].1 - py)) / area;
                    let w1 = ((q[2].0 - px) * (q[0].1 - py) - (q[0].0 - px) * (q[2].1 - py)) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                        continue;
                    }
                    let (a, b, d) = (w0 / t[0].z, w1 / t[1].z, w2 / t[2].z);
                    let depth = 1.0 / (a + b + d);
                    let i = y * w + x;
                    if depth as f32 >= nearest[i] {
                        continue;
                    }
                    let e = (t[0] * a + t[1] * b + t[2] * d) * depth;
                    let at = look.eye + right * e.x + up * e.y - back * e.z;
                    if cut.is_some_and(|(n, far)| n.dot(at) > far) {
                        continue;
                    }
                    let light = |n: DVec3| -> [f32; 3] {
                        if !own {
                            let sunny = n.dot(sun).max(0.0) as f32;
                            let sky = (0.62 + 0.38 * n.y) as f32;
                            return [
                                0.95 * sunny + 0.42 * sky,
                                0.86 * sunny + 0.45 * sky,
                                0.70 * sunny + 0.55 * sky,
                            ];
                        }
                        let least = if above {
                            0.95
                        } else if cut.is_some() {
                            0.34
                        } else {
                            0.21
                        };
                        let over = (0.75 + 0.25 * n.y) as f32;
                        let mut sum = [0.9, 0.95, 1.25].map(|c: f32| c * least * over);
                        for l in &near_it {
                            let to = l.at - at;
                            let far = to.length();
                            if far > l.reach {
                                continue;
                            }
                            // Lamps are not points: light creeps round.
                            let facing = (0.82 * n.dot(to) / far.max(0.05) + 0.18).max(0.0);
                            let left = 1.0 - (far / l.reach).powi(2);
                            let by = (3.4 * facing * left * left / (1.0 + 0.22 * far * far)) as f32;
                            for (s, c) in sum.iter_mut().zip(l.colour) {
                                *s += c * by;
                            }
                        }
                        sum
                    };
                    let mut seen = if section {
                        let grain = 0.94 + 0.12 * drifting(at.x * 3.0 + at.z * 3.0, at.y * 3.0);
                        let stone = if above {
                            [0.74, 0.69, 0.62]
                        } else {
                            [0.115, 0.095, 0.09]
                        };
                        stone.map(|c: f32| c * grain)
                    } else if face.stuff == Stuff::Sight {
                        far_sight(at.x, at.z, face.mark)
                    } else if face.stuff == Stuff::Glow {
                        // Light takes the colour of the lamp it is nearest.
                        let hue = lights
                            .iter()
                            .min_by(|a, b| (a.at - at).length().total_cmp(&(b.at - at).length()))
                            .map_or([1.0; 3], |l| l.colour);
                        let most = hue.iter().copied().fold(0.05, f32::max);
                        hue.map(|c| 0.45 + 1.5 * c / most)
                    } else {
                        let Some(seen) = painted(
                            Paint::Of(face.stuff),
                            at,
                            normal,
                            0.0,
                            0.0,
                            face.mark,
                            &light,
                        ) else {
                            continue;
                        };
                        seen
                    };
                    if !section {
                        let inside = 1.0 - 0.93 * face.dark;
                        seen = seen.map(|c| c * inside);
                        if own && cut.is_none() {
                            // Bright places burn out softly; far ones sink
                            // into the dark.
                            let far = (-(depth as f32) / 45.0).exp();
                            seen = seen.map(|c| 1.0 - (-1.9 * c * far).exp());
                        }
                    }
                    nearest[i] = depth as f32;
                    colour[i] = seen;
                }
            }
        }
    }
    let mut out = Vec::with_capacity(size.0 * size.1 * 4);
    for y in 0..size.1 {
        for x in 0..size.0 {
            let mut sum = [0.0f32; 3];
            for j in 0..scale {
                for i in 0..scale {
                    let c = colour[(y * scale + j) * w + x * scale + i];
                    sum = [
                        sum[0] + c[0].min(1.0),
                        sum[1] + c[1].min(1.0),
                        sum[2] + c[2].min(1.0),
                    ];
                }
            }
            let n = (scale * scale) as f32;
            out.extend(sum.map(|c| ((c / n).clamp(0.0, 1.0) * 255.0) as u8));
            out.push(255);
        }
    }
    out
}

/// Where to stand to see a whole building cut open down its middle.
pub fn cut_open(building: &Building, turn: f64) -> (Look, (DVec3, f64)) {
    let (low, high) = building.shape().bounds();
    let reach = (high - low).length();
    let (s, c) = turn.to_radians().sin_cos();
    let out = DVec3::new(s, 0.0, c);
    let at = DVec3::new(0.0, 0.42 * high.y, 0.0);
    let eye = at + (out + DVec3::Y * 0.12) * 1.12 * reach;
    (
        Look {
            eye,
            at,
            view: 38.0,
        },
        (DVec3::X, 0.0),
    )
}

/// Where to stand to look down on one floor, with all that is over it
/// lifted off.
pub fn lifted(within: &Within, floor: usize) -> (Look, (DVec3, f64)) {
    let level = &within.levels[floor.min(within.levels.len() - 1)];
    let far = |f: fn(&(i32, i32)) -> i32| level.cells.keys().map(|p| f(p).abs()).max().unwrap_or(1);
    let reach = (f64::from(far(|p| p.0).max(far(|p| p.1))) + 1.4) * CELL;
    let cut = level.floor + (0.7 * level.clear).min(2.9);
    let at = DVec3::Y * level.floor;
    (
        Look {
            eye: at + DVec3::new(0.0, 4.0 * reach, 0.35 * reach),
            at,
            view: 30.0,
        },
        (DVec3::Y, cut),
    )
}

/// Everything a picture in the lab hangs on.
type Drawn = (Building, f32, f32, f64, Shown, u64, Wishes);

/// What the lab shows of a building that has an inside.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shown {
    Outside,
    CutOpen,
    /// A floor from above, with what is over it lifted off.
    Floor(usize),
    /// What one sees standing in a room.
    Stood(usize),
}

pub struct BuildLab {
    /// Which side of the building is shown, the seed of its inside, and the
    /// arrangement chosen for each floor (none: by chance).
    showing: Shown,
    inner: u64,
    wishes: Wishes,
    within: Option<Within>,
    /// What the inside at hand was made of.
    made_of: Option<(Building, u64, Wishes)>,
    building: Building,
    /// The body whose parts are shown for changing.
    body: usize,
    turn: f32,
    tilt: f32,
    spins: bool,
    /// Metres: how tall the builders are.
    tall: f64,
    shown: Option<TextureHandle>,
    /// What the picture shown was drawn of.
    drawn: Option<Drawn>,
    /// The building as text, for handing on and taking in.
    text: String,
    /// What of a text taken in could not be read.
    unread: Vec<String>,
    /// The seed of the last building put together by chance.
    seed: u64,
    /// How far the next ruin is come down, from 0 to 1.
    ruin: f32,
    /// The segments chosen: the ways of the ground storey, of each storey
    /// on it, and of the roof.
    ground: Style,
    storeys: Vec<Style>,
    roof: Style,
    /// The segment chosen for each tier of a monolith, and its width.
    tiers: [Option<usize>; 4],
    monolith: f64,
    open: bool,
}

impl Default for BuildLab {
    fn default() -> Self {
        // `TC_BUILD_LAB` opens the window at once, on the ready building of
        // that number.
        let asked: Option<usize> = std::env::var("TC_BUILD_LAB")
            .ok()
            .and_then(|v| v.parse().ok());
        let ready = Building::ready();
        Self {
            showing: Shown::Outside,
            inner: 1,
            wishes: Wishes::default(),
            within: None,
            made_of: None,
            building: ready[asked.unwrap_or(0).min(ready.len() - 1)].1.clone(),
            body: 0,
            turn: 28.0,
            tilt: 14.0,
            spins: false,
            // Human-sized; the owner allows them "a bit larger for grandiosity".
            tall: 1.8,
            shown: None,
            drawn: None,
            text: String::new(),
            unread: Vec::new(),
            seed: 0,
            ruin: 0.5,
            ground: Style::Keep,
            storeys: Vec::new(),
            roof: Style::Keep,
            tiers: [Some(0), Some(1), Some(0), Some(0)],
            monolith: 32.0,
            open: asked.is_some(),
        }
    }
}

fn stuff_choice(ui: &mut egui::Ui, id: &str, label: &str, stuff: &mut Stuff) {
    ComboBox::new(id, label)
        .selected_text(stuff.name())
        .show_ui(ui, |ui| {
            for s in Stuff::ALL {
                ui.selectable_value(stuff, s, s.name());
            }
        });
}

impl BuildLab {
    pub fn show(&mut self, ctx: &egui::Context) {
        egui::Window::new("Building lab")
            .default_open(self.open)
            .default_pos([340.0, 60.0])
            .default_width(980.0)
            .show(ctx, |ui| self.inside(ctx, ui));
    }

    fn inside(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if self.spins {
            self.turn = (self.turn + 0.4) % 360.0;
            ctx.request_repaint();
        }
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(320.0);
                egui::ScrollArea::vertical()
                    .max_height(SIZE.1 as f32 + 40.0)
                    .show(ui, |ui| self.controls(ui));
            });
            ui.vertical(|ui| self.view(ctx, ui));
        });
    }

    fn view(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        let made_of = (self.building.clone(), self.inner, self.wishes.clone());
        if self.made_of.as_ref() != Some(&made_of) {
            let is = self.building.bodies.iter().any(|b| b.wall == Stuff::Skin);
            self.within = is
                .then(|| Within::wished(&self.building, self.inner, &self.wishes))
                .flatten();
            self.made_of = Some(made_of);
        }
        let now = (
            self.building.clone(),
            self.turn,
            self.tilt,
            self.tall,
            self.showing,
            self.inner,
            self.wishes.clone(),
        );
        if self.drawn.as_ref() != Some(&now) || self.shown.is_none() {
            let seen = self.within.as_ref().and_then(|w| {
                let (look, cut) = match self.showing {
                    Shown::Outside => return None,
                    Shown::CutOpen => {
                        let (look, cut) = cut_open(&self.building, f64::from(self.turn));
                        // The half nearer the eye is what is taken away.
                        let side = (look.eye.x - look.at.x).signum();
                        (look, Some((cut.0 * side, cut.1)))
                    }
                    Shown::Floor(l) => {
                        let (look, cut) = lifted(w, l);
                        (look, Some(cut))
                    }
                    Shown::Stood(k) => {
                        let stands = w.stands();
                        let (_, eye, at) = stands.get(k).or(stands.first())?;
                        // Dragging turns the head.
                        let turned =
                            glam::DQuat::from_rotation_y(f64::from(28.0 - self.turn).to_radians());
                        let look = Look {
                            eye: *eye,
                            at: *eye + turned * (*at - *eye),
                            view: 68.0,
                        };
                        (look, None)
                    }
                };
                let fine = !self.spins;
                Some(within_picture(&self.building, w, look, cut, SIZE, fine))
            });
            let pixels = seen.unwrap_or_else(|| {
                picture(
                    &self.building,
                    self.turn,
                    self.tilt,
                    self.tall,
                    SIZE,
                    !self.spins,
                )
            });
            let image = egui::ColorImage::from_rgba_unmultiplied([SIZE.0, SIZE.1], &pixels);
            self.shown =
                Some(ctx.load_texture("building lab", image, egui::TextureOptions::LINEAR));
            self.drawn = Some(now);
        }
        if let Some(shown) = &self.shown {
            let size = egui::vec2(SIZE.0 as f32, SIZE.1 as f32);
            let seen = ui.add(egui::Image::new((shown.id(), size)).sense(Sense::drag()));
            let moved = seen.drag_delta();
            if moved != egui::Vec2::ZERO {
                self.turn = (self.turn - moved.x * 0.5).rem_euclid(360.0);
                self.tilt = (self.tilt + moved.y * 0.3).clamp(-5.0, 85.0);
            }
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.spins, "Turn it by itself");
            ui.label("Drag the picture to turn it.");
        });
        let shape = self.building.shape();
        ui.label(format!(
            "{} bodies, {} faces, {} ways in.",
            self.building.bodies.len(),
            shape.faces.len(),
            shape.holes.len()
        ));
        for fault in self.building.faults() {
            ui.label(RichText::new(fault).color(egui::Color32::from_rgb(230, 90, 70)));
        }
    }

    /// The inside of a monolith: what of it is shown, and how each floor is
    /// divided into rooms.
    fn insides(&mut self, ui: &mut egui::Ui) {
        let Some(within) = &self.within else {
            self.showing = Shown::Outside;
            return;
        };
        ui.separator();
        ui.label(RichText::new("Its inside").strong());
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.showing, Shown::Outside, "from outside");
            ui.selectable_value(&mut self.showing, Shown::CutOpen, "cut open");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("stand in");
            for (k, (name, ..)) in within.stands().into_iter().enumerate() {
                ui.selectable_value(&mut self.showing, Shown::Stood(k), name);
            }
        });
        let mut asked = None;
        let floor_name = |l: usize| match l.checked_sub(within.ground) {
            Some(l) => format!("floor {}", l + 1),
            None => "below".to_string(),
        };
        for (l, level) in within.levels.iter().enumerate() {
            // Which floor from the ground up it is; none below.
            let up = l.checked_sub(within.ground);
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.showing, Shown::Floor(l), floor_name(l));
                let Some(up) = up else {
                    ui.label("a labyrinth, another with every inside");
                    return;
                };
                let mut laid = level.laid;
                let mut touched = false;
                ComboBox::from_id_salt(("arrangement", l))
                    .selected_text(level.laid.plan.name())
                    .show_ui(ui, |ui| {
                        for plan in Plan::ALL {
                            touched |= ui
                                .selectable_value(&mut laid.plan, plan, plan.name())
                                .clicked();
                        }
                    });
                if ui.small_button("turn").clicked() {
                    laid.turned = (laid.turned + 1) % 4;
                    touched = true;
                }
                if ui.small_button("mirror").clicked() {
                    laid.mirrored = !laid.mirrored;
                    touched = true;
                }
                if touched {
                    asked = Some((l, up, Some(laid), None));
                }
            });
            let Some(up) = up else { continue };
            ui.horizontal_wrapped(|ui| {
                for (k, &role) in level.roles.iter().enumerate() {
                    let mut own = role;
                    ComboBox::from_id_salt(("room", l, k))
                        .selected_text(ROLES[role].name)
                        .show_ui(ui, |ui| {
                            for (r, other) in ROLES.iter().enumerate().skip(1) {
                                if ui.selectable_value(&mut own, r, other.name).clicked() {
                                    asked = Some((l, up, None, Some((k, r))));
                                }
                            }
                        });
                }
            });
        }
        if let Some((l, up, laid, role)) = asked {
            if laid.is_some() {
                if self.wishes.laid.len() <= up {
                    self.wishes.laid.resize(up + 1, None);
                }
                self.wishes.laid[up] = laid;
            }
            if let Some((k, r)) = role {
                self.wishes.roles.insert((up, k), r);
            }
            self.showing = Shown::Floor(l);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("under the ground");
            for (is, name) in [
                (None, "by chance"),
                (Some(true), "a labyrinth"),
                (Some(false), "nothing"),
            ] {
                ui.selectable_value(&mut self.wishes.below, is, name);
            }
        });
        if ui.button("Another inside by chance").clicked() {
            self.inner += 1;
            self.wishes = Wishes {
                below: self.wishes.below,
                ..Wishes::default()
            };
        }
        ui.separator();
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Start from").strong());
        for (name, ready) in Building::ready() {
            if ui.button(name).clicked() {
                self.building = ready;
                self.body = 0;
            }
        }
        ui.horizontal(|ui| {
            if ui.button("Put one together by chance").clicked() {
                self.seed += 1;
                self.building = Building::sprung(self.seed);
                self.body = 0;
            }
            ui.label(format!("seed {}", self.seed));
        });
        ui.separator();
        ui.label(RichText::new("Of segments").strong());
        ui.label("A ground storey, storeys that slot in on it, and a roof; each of any way.");
        let pick = |ui: &mut egui::Ui, label: &str, way: &mut Style| {
            egui::ComboBox::from_label(label)
                .selected_text(way.name())
                .show_ui(ui, |ui| {
                    for style in Style::ALL {
                        ui.selectable_value(way, style, style.name());
                    }
                });
        };
        pick(ui, "ground storey", &mut self.ground);
        let mut gone = None;
        for (k, way) in self.storeys.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                pick(ui, &format!("storey {}", k + 1), way);
                if ui.small_button("take out").clicked() {
                    gone = Some(k);
                }
            });
        }
        if let Some(k) = gone {
            self.storeys.remove(k);
        }
        if self.storeys.len() < 6 && ui.button("Slot in another storey").clicked() {
            self.storeys
                .push(self.storeys.last().copied().unwrap_or(self.ground));
        }
        pick(ui, "roof", &mut self.roof);
        if ui.button("Put these together").clicked() {
            self.seed += 1;
            self.building = Building::stacked(self.ground, &self.storeys, self.roof, self.seed);
            self.body = 0;
        }
        ui.separator();
        ui.label("a monolith of the ancient builders, tier by tier:");
        let mut changed = false;
        for (tier, (name, segments)) in Building::TIERS.into_iter().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui.label(name);
                let pick = &mut self.tiers[tier];
                if tier > 0 {
                    changed |= ui.selectable_value(pick, None, "none").clicked();
                }
                for (k, segment) in segments.into_iter().enumerate() {
                    changed |= ui.selectable_value(pick, Some(k), segment).clicked();
                }
            });
        }
        changed |= ui
            .add(Slider::new(&mut self.monolith, 16.0..=60.0).text("across its base, m"))
            .changed();
        if changed {
            self.building = Building::monolith(self.tiers, self.monolith);
            self.body = 0;
        }
        self.insides(ui);
        ui.label("the ancient builders' own pieces:");
        ui.horizontal_wrapped(|ui| {
            for (name, piece) in Building::builders_pieces() {
                if ui.button(name).clicked() {
                    self.building = piece;
                    self.body = 0;
                }
            }
        });
        ui.horizontal(|ui| {
            for (name, by) in [
                ("undamaged", 0.0),
                ("partly bared", 0.5),
                ("bare frame", 1.0),
            ] {
                if ui.button(name).clicked() {
                    self.building = self.building.clone().laid_bare(by);
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add(Slider::new(&mut self.ruin, 0.0..=1.0).text("how far come down"));
            if ui.button("Let it fall to ruin").clicked() {
                self.building = self.building.ruined(self.ruin as f64, self.seed);
                self.body = 0;
            }
        });
        ui.label("or by chance in one way of building; those in a row go well together:");
        for family in Family::ALL {
            ui.horizontal_wrapped(|ui| {
                if ui.button(RichText::new(family.name()).strong()).clicked() {
                    self.seed += 1;
                    self.building = family.sprung(self.seed);
                    self.body = 0;
                }
                for style in family.styles() {
                    if ui
                        .button(style.name())
                        .on_hover_text(style.set().what)
                        .clicked()
                    {
                        self.seed += 1;
                        self.building = Building::sprung_in(style, self.seed);
                        self.body = 0;
                    }
                }
            });
        }
        ui.add(Slider::new(&mut self.tall, 0.8..=3.0).text("the builders' height, m"));
        ui.separator();

        // As text, so that a building can be handed from one to another:
        // the same lines `dev building FILE` draws.
        ui.collapsing("As text", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Write it out").clicked() {
                    self.text = self.building.told();
                    self.unread.clear();
                }
                if ui.button("Copy").clicked() {
                    ui.ctx().copy_text(self.building.told());
                }
                if ui.button("Build from the text").clicked() {
                    match Building::read(&self.text) {
                        Ok(read) => {
                            self.building = read;
                            self.body = 0;
                            self.unread.clear();
                        }
                        Err(wrong) => self.unread = wrong,
                    }
                }
            });
            ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .desired_rows(5)
                    .desired_width(300.0)
                    .font(egui::TextStyle::Monospace),
            );
            for wrong in &self.unread {
                ui.label(RichText::new(wrong).color(egui::Color32::from_rgb(230, 90, 70)));
            }
        });
        ui.separator();

        ui.label(RichText::new("Bodies").strong());
        let count = self.building.bodies.len();
        for (i, b) in self.building.bodies.iter().enumerate() {
            let what = match b.solid {
                Solid::Box { wide, deep } => {
                    format!("{}: box {wide:.1} x {deep:.1}, {:.1} high", i + 1, b.high)
                }
                Solid::Round { wide } => format!("{}: round {wide:.1}, {:.1} high", i + 1, b.high),
                Solid::Sided { wide, sides } => {
                    format!("{}: {sides}-sided {wide:.1}, {:.1} high", i + 1, b.high)
                }
                Solid::Oval { wide, deep } => {
                    format!("{}: oval {wide:.1} x {deep:.1}, {:.1} high", i + 1, b.high)
                }
                Solid::Stadium { wide, deep } => {
                    format!(
                        "{}: round-ended {wide:.1} x {deep:.1}, {:.1} high",
                        i + 1,
                        b.high
                    )
                }
                Solid::Half { wide } => {
                    format!("{}: half round {wide:.1}, {:.1} high", i + 1, b.high)
                }
                Solid::Arc { wide, sweep, .. } => {
                    format!(
                        "{}: wing bent {sweep:.0} degrees of {wide:.1}, {:.1} high",
                        i + 1,
                        b.high
                    )
                }
                Solid::Stepped { wide }
                | Solid::Star { wide }
                | Solid::Lobed { wide, .. }
                | Solid::Soft { wide, .. }
                | Solid::Broached { wide } => {
                    format!(
                        "{}: {} {wide:.1}, {:.1} high",
                        i + 1,
                        b.solid.name(),
                        b.high
                    )
                }
            };
            ui.selectable_value(&mut self.body, i, what);
        }
        ui.horizontal(|ui| {
            if ui.button("Add a box").clicked() {
                self.building.bodies.push(Body::new(
                    Solid::Box {
                        wide: 4.0,
                        deep: 4.0,
                    },
                    3.0,
                ));
                self.body = count;
            }
            if ui.button("Add a round one").clicked() {
                self.building
                    .bodies
                    .push(Body::new(Solid::Round { wide: 4.0 }, 3.0));
                self.body = count;
            }
            if count > 1 && ui.button("Take away").clicked() {
                let gone = self.body.min(count - 1);
                self.building.bodies.remove(gone);
                // Whatever stood on it, or on one after it, is told anew.
                for b in &mut self.building.bodies {
                    b.stands = match b.stands {
                        Stands::On(u) if u == gone => Stands::Ground,
                        Stands::On(u) if u > gone => Stands::On(u - 1),
                        other => other,
                    };
                }
                self.body = 0;
            }
        });
        let count = self.building.bodies.len();
        self.body = self.body.min(count - 1);
        let which = self.body;
        let b = &mut self.building.bodies[which];
        ui.separator();

        ui.label(RichText::new("Its form").strong());
        ui.horizontal_wrapped(|ui| {
            let wide = match b.solid {
                Solid::Box { wide, .. }
                | Solid::Round { wide }
                | Solid::Sided { wide, .. }
                | Solid::Oval { wide, .. }
                | Solid::Stadium { wide, .. }
                | Solid::Half { wide }
                | Solid::Stepped { wide }
                | Solid::Star { wide }
                | Solid::Lobed { wide, .. }
                | Solid::Soft { wide, .. }
                | Solid::Broached { wide }
                | Solid::Arc { wide, .. } => wide,
            };
            let kinds: [(&str, Solid); 12] = [
                ("folded square", Solid::Stepped { wide }),
                ("star", Solid::Star { wide }),
                ("bows", Solid::Lobed { wide, lobes: 6 }),
                ("soft box", Solid::Soft { wide, deep: wide }),
                ("square to eight", Solid::Broached { wide }),
                ("box", Solid::Box { wide, deep: wide }),
                ("round", Solid::Round { wide }),
                ("many-sided", Solid::Sided { wide, sides: 6 }),
                (
                    "oval",
                    Solid::Oval {
                        wide,
                        deep: 0.65 * wide,
                    },
                ),
                (
                    "round-ended",
                    Solid::Stadium {
                        wide,
                        deep: 0.5 * wide,
                    },
                ),
                ("half round", Solid::Half { wide }),
                (
                    "bent wing",
                    Solid::Arc {
                        wide,
                        thick: 0.25 * wide,
                        sweep: 140.0,
                    },
                ),
            ];
            for (name, kind) in kinds {
                let same = std::mem::discriminant(&b.solid) == std::mem::discriminant(&kind);
                if ui.selectable_label(same, name).clicked() && !same {
                    b.solid = kind;
                }
            }
        });
        match &mut b.solid {
            Solid::Box { wide, deep }
            | Solid::Oval { wide, deep }
            | Solid::Soft { wide, deep }
            | Solid::Stadium { wide, deep } => {
                ui.add(Slider::new(wide, 0.8..=40.0).text("wide, m"));
                ui.add(Slider::new(deep, 0.8..=40.0).text("deep, m"));
            }
            Solid::Lobed { wide, lobes } => {
                ui.add(Slider::new(wide, 0.8..=40.0).text("wide, m"));
                ui.add(Slider::new(lobes, 3..=12).text("bows"));
            }
            Solid::Round { wide }
            | Solid::Half { wide }
            | Solid::Stepped { wide }
            | Solid::Star { wide }
            | Solid::Broached { wide } => {
                ui.add(Slider::new(wide, 0.8..=40.0).text("wide, m"));
            }
            Solid::Sided { wide, sides } => {
                ui.add(Slider::new(wide, 0.8..=40.0).text("wide, m"));
                ui.add(Slider::new(sides, 3..=12).text("sides"));
            }
            Solid::Arc { wide, thick, sweep } => {
                ui.add(Slider::new(wide, 4.0..=80.0).text("across its whole round, m"));
                ui.add(Slider::new(thick, 0.8..=20.0).text("thick, m"));
                ui.add(Slider::new(sweep, 20.0..=300.0).text("bent through, degrees"));
            }
        }
        ui.add(Slider::new(&mut b.high, 0.4..=40.0).text("high, m"));
        ComboBox::new("form", "the wall's profile")
            .selected_text(b.form.name())
            .show_ui(ui, |ui| {
                for f in Form::ALL {
                    ui.selectable_value(&mut b.form, f, f.name());
                }
            });
        ui.add(Slider::new(&mut b.lean, 0.0..=0.4).text("narrower at the top"));
        ui.add(Slider::new(&mut b.courses, 0..=8).text("thin rings up it"));
        ui.horizontal(|ui| {
            ui.label("Under its top");
            for g in Gallery::ALL {
                ui.selectable_value(&mut b.gallery, g, g.name());
            }
        });
        ui.add(Slider::new(&mut b.fins, 0..=16).text("buttresses"));
        if b.wall == Stuff::Skin {
            ui.add(Slider::new(&mut b.bared, 0.0..=1.0).text("skin gone, frame bared"));
        }
        ComboBox::new("made", "what it is")
            .selected_text(b.made.name())
            .show_ui(ui, |ui| {
                for m in Made::ALL {
                    ui.selectable_value(&mut b.made, m, m.name());
                }
            });
        ComboBox::new("skirt", "a skirt of roof round it")
            .selected_text(b.skirt.map_or("none", Stuff::name))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut b.skirt, None, "none");
                for s in Stuff::ALL.into_iter().filter(|s| s.sheds_from().is_some()) {
                    ui.selectable_value(&mut b.skirt, Some(s), s.name());
                }
            });
        ui.checkbox(&mut b.columns, "Columns in place of its wall");
        ui.add(Slider::new(&mut b.place[0], -20.0..=20.0).text("to the right, m"));
        ui.add(Slider::new(&mut b.place[1], -20.0..=20.0).text("to the front, m"));
        ui.add(Slider::new(&mut b.turn, 0.0..=360.0).text("turned, degrees"));
        ui.horizontal_wrapped(|ui| {
            ui.label("Stands");
            if ui
                .selectable_label(b.stands == Stands::Ground, "on the ground")
                .clicked()
            {
                b.stands = Stands::Ground;
            }
            if ui
                .selectable_label(matches!(b.stands, Stands::Stilts(_)), "on stilts")
                .clicked()
            {
                b.stands = Stands::Stilts(2.0);
            }
            for under in (0..count).filter(|u| *u != which) {
                if ui
                    .selectable_label(b.stands == Stands::On(under), format!("on {}", under + 1))
                    .clicked()
                {
                    b.stands = Stands::On(under);
                }
            }
        });
        if let Stands::Stilts(high) = &mut b.stands {
            ui.add(Slider::new(high, 0.3..=12.0).text("the stilts' height, m"));
            ui.add(Slider::new(&mut b.deck, 0.0..=4.0).text("floor beyond the wall, m"));
            ui.checkbox(&mut b.rail, "A rail round the floor");
        }
        ui.separator();

        ui.label(RichText::new("Its wall and its top").strong());
        stuff_choice(ui, "wall", "the wall", &mut b.wall);
        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(matches!(b.top, Top::Flat { .. }), "flat")
                .clicked()
            {
                b.top = Top::Flat {
                    wall: 0.0,
                    teeth: false,
                };
            }
            let sloped: [(&str, Top); 4] = [
                ("ridge", Top::Ridge { pitch: 45.0 }),
                ("hip", Top::Hip { pitch: 40.0 }),
                ("one slope", Top::Shed { pitch: 22.0 }),
                ("barrel", Top::Vault),
            ];
            for (name, kind) in sloped {
                let same = std::mem::discriminant(&b.top) == std::mem::discriminant(&kind);
                if ui.selectable_label(same, name).clicked() && !same {
                    b.top = kind;
                }
            }
            for crown in Crown::ALL {
                let now = matches!(b.top, Top::Raised { crown: c, .. } if c == crown);
                if ui.selectable_label(now, crown.name()).clicked() && !now {
                    let pitch = match b.top {
                        Top::Ridge { pitch }
                        | Top::Hip { pitch }
                        | Top::Shed { pitch }
                        | Top::Raised { pitch, .. } => pitch,
                        Top::Flat { .. } | Top::Vault => 55.0,
                    };
                    b.top = Top::Raised { crown, pitch };
                }
            }
        });
        match &mut b.top {
            Top::Flat { wall, teeth } => {
                ui.add(Slider::new(wall, 0.0..=2.5).text("the low wall round it, m"));
                ui.checkbox(teeth, "with teeth");
            }
            Top::Ridge { pitch } | Top::Hip { pitch } | Top::Shed { pitch } => {
                ui.add(Slider::new(pitch, 5.0..=80.0).text("steepness, degrees"));
            }
            Top::Vault => {}
            Top::Raised { crown, pitch } => {
                if crown.pitched() {
                    ui.add(Slider::new(pitch, 5.0..=80.0).text("steepness, degrees"));
                }
                ui.checkbox(&mut b.ribs, "Ribs from its edge to its point");
                ui.add(Slider::new(&mut b.finial, 0.0..=5.0).text("a spike on it, m"));
            }
        }
        stuff_choice(ui, "roof", "the top", &mut b.roof);
        stuff_choice(ui, "frame", "frames, ribs and spike", &mut b.frame);
        ui.separator();

        ui.label(RichText::new("What stands out of it, and what grows on it").strong());
        ui.add(Slider::new(&mut b.plinth, 0.0..=3.0).text("a foot stepping out, m high"));
        ui.add(Slider::new(&mut b.pilasters, 0..=8).text("strips up each side"));
        ui.checkbox(&mut b.braces, "Struts under the eaves and the floor");
        ui.checkbox(&mut b.beams, "Beam ends in a row under the top");
        ui.add(Slider::new(&mut b.growth, 0.0..=1.0).text("overgrown"));
        ui.add(Slider::new(&mut b.broken, 0.0..=1.0).text("broken off (ruin)"));
        ui.separator();

        ui.label(RichText::new("Its openings").strong());
        let sides = b.sides();
        let mut gone = None;
        for (k, o) in b.openings.iter_mut().enumerate() {
            ui.push_id(k, |ui| {
                ui.horizontal(|ui| {
                    for kind in Kind::ALL {
                        ui.selectable_value(&mut o.kind, kind, kind.name());
                    }
                    if ui.small_button("take away").clicked() {
                        gone = Some(k);
                    }
                });
                if sides == 4 {
                    ui.horizontal(|ui| {
                        for (side, name) in
                            ["front", "right", "back", "left"].into_iter().enumerate()
                        {
                            ui.selectable_value(&mut o.side, side, name);
                        }
                    });
                } else {
                    let mut side = o.side.min(sides - 1) + 1;
                    ui.add(Slider::new(&mut side, 1..=sides).text("which side, from the front"));
                    o.side = side - 1;
                }
                ui.add(Slider::new(&mut o.along, 0.0..=1.0).text("where across"));
                ui.add(Slider::new(&mut o.wide, 0.3..=6.0).text("wide, m"));
                ui.add(Slider::new(&mut o.high, 0.3..=8.0).text("high, m"));
                ui.add(Slider::new(&mut o.sill, 0.0..=30.0).text("over the foot, m"));
            });
        }
        if let Some(k) = gone {
            b.openings.remove(k);
        }
        ui.horizontal(|ui| {
            let fresh = |kind, wide, high, sill| Opening {
                kind,
                side: 0,
                along: 0.5,
                wide,
                high,
                sill,
            };
            if ui.button("Add a door").clicked() {
                b.openings.push(fresh(Kind::Door, 1.0, 2.0, 0.0));
            }
            if ui.button("an arch").clicked() {
                b.openings.push(fresh(Kind::Arch, 1.4, 2.4, 0.0));
            }
            if ui.button("a window").clicked() {
                b.openings.push(fresh(Kind::Window, 0.7, 1.0, 1.0));
            }
            if ui.button("a niche").clicked() {
                b.openings.push(fresh(Kind::Niche, 0.9, 1.8, 0.6));
            }
        });
    }
}
