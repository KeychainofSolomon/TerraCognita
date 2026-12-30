//! The cells on which the drift is stepped: six faces of a cube, each cut
//! into squares of nearly one size, some 57 km wide on a world like Earth.

use glam::DVec3;
use std::sync::OnceLock;

/// Cells along one side of a face.
pub const SIDE: usize = 176;
pub const COUNT: usize = 6 * SIDE * SIDE;
/// A face with a row of its neighbours' cells round it.
const WIDE: usize = SIDE + 2;

pub struct Grid {
    /// The middle of each cell, as a direction.
    pub at: Vec<DVec3>,
    /// The four cells beside each.
    pub beside: Vec<[u32; 4]>,
    /// The share of the globe that each covers.
    pub share: Vec<f64>,
    /// Which cell lies at each square of each widened face.
    framed: Vec<u32>,
}

/// From flat (-1 to 1) to evened out (0 to 1), and back. Beyond a face's edge
/// it goes on.
fn even(flat: f64) -> f64 {
    if flat >= 0.0 {
        0.5 * (1.0 + 3.0 * flat).sqrt()
    } else {
        1.0 - 0.5 * (1.0 - 3.0 * flat).sqrt()
    }
}

fn flat(even: f64) -> f64 {
    if even >= 0.5 {
        (4.0 * even * even - 1.0) / 3.0
    } else {
        (1.0 - 4.0 * (1.0 - even) * (1.0 - even)) / 3.0
    }
}

/// The face, and where on it, in cells.
fn place(p: DVec3) -> (usize, f64, f64) {
    let (x, y, z) = (p.x.abs(), p.y.abs(), p.z.abs());
    let (face, u, v) = if x >= y && x >= z {
        (usize::from(p.x < 0.0), p.y / x, p.z / x)
    } else if y >= z {
        (2 + usize::from(p.y < 0.0), p.x / y, p.z / y)
    } else {
        (4 + usize::from(p.z < 0.0), p.x / z, p.y / z)
    };
    let wide = SIDE as f64;
    (face, even(u) * wide, even(v) * wide)
}

fn direction(face: usize, x: f64, y: f64) -> DVec3 {
    let (u, v) = (flat(x / SIDE as f64), flat(y / SIDE as f64));
    let out = if face & 1 == 1 { -1.0 } else { 1.0 };
    let p = match face / 2 {
        0 => DVec3::new(out, u, v),
        1 => DVec3::new(u, out, v),
        _ => DVec3::new(u, v, out),
    };
    crate::cube::unit(p)
}

pub fn cell_of(p: DVec3) -> usize {
    let (face, x, y) = place(p);
    let step = |t: f64| (t as usize).min(SIDE - 1);
    (face * SIDE + step(y)) * SIDE + step(x)
}

impl Grid {
    /// The same for every world: made once.
    pub fn get() -> &'static Self {
        static GRID: OnceLock<Grid> = OnceLock::new();
        GRID.get_or_init(Self::new)
    }

    fn new() -> Self {
        let middle = |c: usize| (c % SIDE, c / SIDE % SIDE, c / (SIDE * SIDE));
        let at: Vec<DVec3> = (0..COUNT)
            .map(|c| {
                let (i, j, face) = middle(c);
                direction(face, i as f64 + 0.5, j as f64 + 0.5)
            })
            .collect();
        let mut framed = vec![0u32; 6 * WIDE * WIDE];
        for face in 0..6 {
            for j in 0..WIDE {
                for i in 0..WIDE {
                    let p = direction(face, i as f64 - 0.5, j as f64 - 0.5);
                    framed[(face * WIDE + j) * WIDE + i] = cell_of(p) as u32;
                }
            }
        }
        let beside = (0..COUNT)
            .map(|c| {
                let (i, j, face) = middle(c);
                let k = (face * WIDE + j + 1) * WIDE + i + 1;
                [
                    framed[k - 1],
                    framed[k + 1],
                    framed[k - WIDE],
                    framed[k + WIDE],
                ]
            })
            .collect();
        let mut share: Vec<f64> = (0..COUNT)
            .map(|c| {
                let (i, j, face) = middle(c);
                let corner = |a: usize, b: usize| direction(face, (i + a) as f64, (j + b) as f64);
                (corner(1, 1) - corner(0, 0))
                    .cross(corner(0, 1) - corner(1, 0))
                    .length()
            })
            .collect();
        let whole: f64 = share.iter().sum();
        share.iter_mut().for_each(|s| *s /= whole);
        Self {
            at,
            beside,
            share,
            framed,
        }
    }

    /// The four cells whose middles lie round a place, and how much each
    /// counts there.
    pub fn around(&self, p: DVec3) -> [(usize, f64); 4] {
        let (face, x, y) = place(p);
        let (x, y) = (x + 0.5, y + 0.5);
        let step = |t: f64| (t as usize).min(SIDE);
        let (i, j) = (step(x), step(y));
        let (a, b) = (x - i as f64, y - j as f64);
        let k = (face * WIDE + j) * WIDE + i;
        let cell = |k: usize| self.framed[k] as usize;
        [
            (cell(k), (1.0 - a) * (1.0 - b)),
            (cell(k + 1), a * (1.0 - b)),
            (cell(k + WIDE), (1.0 - a) * b),
            (cell(k + WIDE + 1), a * b),
        ]
    }

    /// Reads numbers kept by cell, smoothly between them.
    pub fn read(&self, numbers: &[f32], p: DVec3) -> f64 {
        self.around(p)
            .iter()
            .map(|(c, share)| f64::from(numbers[*c]) * share)
            .sum()
    }

    /// Evens numbers out among neighbours.
    pub fn even_out(&self, numbers: &mut Vec<f32>, times: usize) {
        let mut next = vec![0.0f32; COUNT];
        for _ in 0..times {
            for (c, new) in next.iter_mut().enumerate() {
                let round: f32 = self.beside[c].iter().map(|o| numbers[*o as usize]).sum();
                *new = 0.2 * (numbers[c] + round);
            }
            std::mem::swap(numbers, &mut next);
        }
    }

    /// Planet radii from each cell to the edge of a set of cells: above zero
    /// inside it, below zero outside, and never more than `most`.
    pub fn from_edge(&self, inside: impl Fn(usize) -> bool, most: f64) -> Vec<f32> {
        let mut far = vec![most; COUNT];
        let mut edge = vec![DVec3::ZERO; COUNT];
        let mut line = std::collections::VecDeque::new();
        for c in 0..COUNT {
            for o in self.beside[c] {
                let o = o as usize;
                if inside(c) != inside(o) {
                    let middle = crate::cube::unit(self.at[c] + self.at[o]);
                    let d = self.at[c].distance(middle);
                    if d < far[c] {
                        far[c] = d;
                        edge[c] = middle;
                    }
                }
            }
            if far[c] < most {
                line.push_back(c);
            }
        }
        while let Some(c) = line.pop_front() {
            for o in self.beside[c] {
                let o = o as usize;
                let d = self.at[o].distance(edge[c]);
                if d + 1.0e-9 < far[o] {
                    far[o] = d;
                    edge[o] = edge[c];
                    line.push_back(o);
                }
            }
        }
        (0..COUNT)
            .map(|c| if inside(c) { far[c] } else { -far[c] } as f32)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_has_its_cell_and_neighbours_agree() {
        let g = Grid::get();
        for (c, p) in g.at.iter().enumerate() {
            assert_eq!(cell_of(*p), c);
            for o in g.beside[c] {
                assert!(g.beside[o as usize].contains(&(c as u32)), "{c} {o}");
                assert!(p.distance(g.at[o as usize]) < 2.2 / SIDE as f64);
            }
        }
        let whole: f64 = g.share.iter().sum();
        assert!((whole - 1.0).abs() < 1e-9);
    }

    #[test]
    fn reading_between_cells_is_smooth_over_the_edges_of_faces() {
        let g = Grid::get();
        let numbers: Vec<f32> =
            g.at.iter()
                .map(|p| (p.x + 2.0 * p.y - p.z) as f32)
                .collect();
        for i in 0..20_000 {
            let y = 1.0 - (f64::from(i) + 0.5) / 10_000.0;
            let r = (1.0 - y * y).sqrt();
            let a = 2.399_963 * f64::from(i);
            let p = DVec3::new(r * a.cos(), y, r * a.sin());
            let is = p.x + 2.0 * p.y - p.z;
            assert!((g.read(&numbers, p) - is).abs() < 0.004, "{p}");
        }
    }

    #[test]
    fn the_way_to_an_edge_is_measured_truly() {
        let g = Grid::get();
        // A cap round the north pole.
        let far = g.from_edge(|c| g.at[c].y > 0.5, 0.4);
        for (p, d) in g.at.iter().zip(&far) {
            let is = (p.y.clamp(-1.0, 1.0).asin() - 0.5f64.asin()).clamp(-0.4, 0.4);
            assert!((f64::from(*d) - is).abs() < 0.02, "{p} {d} {is}");
        }
    }
}
