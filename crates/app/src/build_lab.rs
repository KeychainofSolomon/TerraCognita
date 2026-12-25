//! The building lab: a window in which one building is put together from
//! bodies, parts and stuff, and turned about.
//!
//! The kit is `tc_worldgen::built`. This is only the window. It draws with
//! the processor into a picture, so that what a test draws to a file is
//! what is seen here. Nothing here touches the world.

use egui::{ComboBox, RichText, Sense, Slider, TextureHandle};
use glam::DVec3;
use tc_worldgen::built::{
    Body, Building, Crown, Family, Form, Gallery, Kind, Made, Opening, Shape, Solid, Stands, Stuff,
    Style, Top,
};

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

/// The ancient builders' stone: dark, in great plates grown together, worn
/// pale and rusty at their edges. Some plates carry a labyrinth in relief,
/// some upright flutes; most are plain.
fn dark_stone(s: f64, v: f64, high: f64) -> ([f32; 3], f32) {
    let (long, tall) = (2.6, 2.1);
    let row = (v / tall).floor();
    let along = s / long + 0.37 * (row as i64).rem_euclid(3) as f64;
    let (x, y) = (along - along.floor(), v / tall - row);
    let plate = chance(along.floor() as i64 * 5 + 3, row as i64 * 7 + 1);
    // Metres from the nearest edge of the plate; the edges waver.
    let waver = 0.05 * f64::from(drifting(s * 1.7, v * 1.7) - 0.5);
    let from_edge = ((0.5 - (x - 0.5).abs()) * long).min((0.5 - (y - 0.5).abs()) * tall) + waver;
    let mut stands = ((from_edge / 0.09).clamp(0.0, 1.0) as f32).sqrt();
    let panel = from_edge > 0.3;
    if panel && plate > 0.78 {
        // A labyrinth: in each small square two quarter rounds, turned one
        // way or the other, join up with their neighbours' into walls.
        let size = 0.27;
        let (i, j) = ((s / size).floor(), (v / size).floor());
        let (mut a, b) = (s / size - i, v / size - j);
        if chance(i as i64 * 3 + 11, j as i64 * 13 + 5) > 0.5 {
            a = 1.0 - a;
        }
        let near = (a.hypot(b) - 0.5)
            .abs()
            .min((1.0 - a).hypot(1.0 - b) - 0.5)
            .abs();
        stands *= 1.0 - 0.75 * (1.0 - ((near - 0.13) / 0.08).clamp(0.0, 1.0) as f32);
    } else if panel && plate < 0.16 {
        let flute = (s / 0.34).rem_euclid(1.0) - 0.5;
        stands *= 0.35 + 0.65 * ((flute.abs() - 0.1) / 0.12).clamp(0.0, 1.0) as f32;
    }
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
    (
        toward(rgb, [0.14, 0.145, 0.13], 0.4 * damp),
        stands * (0.85 + 0.15 * grain),
    )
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
fn surface(paint: Paint, s: f64, v: f64, high: f64) -> Option<([f32; 3], f32)> {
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
        Paint::Of(Stuff::Skin) => dark_stone(s, v, high),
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
                let (rgb, stands) = surface(Paint::Of(Stuff::Brick), s, v, high)?;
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
                let (rgb, stands) = surface(Paint::Of(Stuff::Plaster), s, v, high)?;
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
        None => surface(paint, s, v, at.y)?,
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
        _ => 0.0,
    };
    let turned = if deep > 0.0 {
        let step = 0.006;
        let beside = |ds: f64, dv: f64| match green {
            Some(moss) => grown_over(s + ds, v + dv, moss).1,
            None => surface(paint, s + ds, v + dv, at.y).map_or(0.0, |x| x.1),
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
        })
        .collect();
    // The figure stands before the first way in, a step aside.
    let stand = shape
        .holes
        .first()
        .map_or(DVec3::new(high.x + 1.0, 0.0, high.z + 1.0), |h| {
            let aside = DVec3::Y.cross(h.out);
            let at = h.foot + h.out * 1.3 + aside * (0.5 * h.wide + 0.5);
            DVec3::new(at.x, 0.0, at.z)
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
                let Some(seen) = painted(piece.paint, at, normal, piece.grown, piece.bared, &light)
                else {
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

pub struct BuildLab {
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
    drawn: Option<(Building, f32, f32, f64)>,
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
        let now = (self.building.clone(), self.turn, self.tilt, self.tall);
        if self.drawn.as_ref() != Some(&now) || self.shown.is_none() {
            let pixels = picture(
                &self.building,
                self.turn,
                self.tilt,
                self.tall,
                SIZE,
                !self.spins,
            );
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
