//! The ancient builders' mathematics, and how it is written.
//!
//! It says what ours says with fewer rules:
//!
//! 1. **What you have, then what you do.** Quantities hang from a bar and
//!    deeds stand on one, as in their speech. A deed takes what stands
//!    just before it. So there are no brackets and no order of working to
//!    learn.
//! 2. **One ladder.** To join is the first rung; to join again and again
//!    is the second (our times); to do that again and again is the third
//!    (our power). The sign is one, two or three wedges on a bar.
//! 3. **Everything can be undone,** and the undoing is the same sign with
//!    its wedges the other way up: minus, divided by. The third rung has
//!    two things to ask for, so it has two undoings, told apart by a loop
//!    on the left (what was repeated: our root) or on the right (how
//!    often: our logarithm).
//! 4. **The corner measures turning.** A square corner is 1, a whole turn
//!    is 4. No pi is needed to speak of an angle. The bow, the length of
//!    a quarter round over its radius, is the one number of the circle.
//! 5. **The corner also joins lengths:** two sides give the way across
//!    (what we do with squares and a root), and it too can be undone.
//! 6. **A grain and a heap.** A small loop over a quantity is a grain of
//!    it, as small as one likes; to heap grains is to undo that. This is
//!    all their calculus.
//!
//! Numbers go in eights. A line of reckoning runs between double lines.

use crate::tongue::{Line, Sign, Stroke, What};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Join,
    Take,
    /// How far the first goes past the second; nothing if it does not.
    Past,
    Times,
    Share,
    Power,
    /// What was repeated?
    Root,
    /// How often?
    Often,
    Corner,
    Uncorner,
    /// From how steep (rise over run) to how far turned, in corners.
    Tilt,
    Untilt,
    /// How high a turned rod of length one reaches.
    Height,
    Unheight,
    Heap,
    /// Is the same as.
    Level,
}

/// Every deed: how it is told in a text, and in plain words.
pub const DEEDS: [(Deed, &str, &str); 16] = [
    (Deed::Join, "+", "join"),
    (Deed::Take, "-", "unjoin"),
    (Deed::Past, "past", "reach past"),
    (Deed::Times, "*", "join by times"),
    (Deed::Share, "/", "share out"),
    (Deed::Power, "^", "grow by times"),
    (Deed::Root, "root", "what grew?"),
    (Deed::Often, "log", "how often?"),
    (Deed::Corner, "corner", "across a corner"),
    (Deed::Uncorner, "uncorner", "back from across"),
    (Deed::Tilt, "tilt", "slope to turn"),
    (Deed::Untilt, "untilt", "turn to slope"),
    (Deed::Height, "height", "turn to height"),
    (Deed::Unheight, "unheight", "height to turn"),
    (Deed::Heap, "heap", "heap the grains"),
    (Deed::Level, "=", "is level with"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Number(u32),
    /// A quantity: its name here, and whether a grain of it is meant.
    Thing(String, bool),
    Do(Deed),
}

/// The quantities there are signs for, and the root of the tongue each is
/// written with.
pub const THINGS: [(&str, &str); 14] = [
    ("time", "time"),
    ("lived", "live"),
    ("way", "within"),
    ("throat", "door"),
    ("bend", "heavy"),
    ("slope", "mountain"),
    ("least", "root"),
    ("width", "gate"),
    ("turn", "turn"),
    ("bow", "moon"),
    ("girth", "sun"),
    ("reach", "far"),
    ("a", "thing"),
    ("b", "hand"),
];

/// The length of a quarter round over its radius.
pub const BOW: f64 = std::f64::consts::FRAC_PI_2;

/// The gate, whole: how steep, how wide, and what a traveller lives.
pub const GATE: [&str; 3] = [
    "way throat past bend / = slope",
    "least slope tilt d.way * heap + = width",
    "d.time d.way bow width * d.turn * corner uncorner = d.lived",
];

/// What a child learns first; every line is true and shows a rule.
pub const SCHOOL: [&str; 10] = [
    "1 1 + = 2",
    "7 1 + = 8",
    "2 2 2 + + = 3 2 *",
    "2 2 2 * * = 2 3 ^",
    "8 3 - = 5",
    "6 3 / = 2",
    "8 3 root = 2",
    "8 2 log = 3",
    "3 4 corner = 5",
    "5 4 uncorner = 3",
];

type Known = BTreeMap<String, f64>;

/// Reads a line: parts by spaces, `d.` before a grain.
pub fn told(text: &str) -> Result<Vec<Item>, String> {
    text.split_whitespace()
        .map(|w| {
            if let Some(d) = DEEDS.iter().find(|d| d.1 == w) {
                return Ok(Item::Do(d.0));
            }
            if let Ok(n) = w.parse() {
                return Ok(Item::Number(n));
            }
            let (name, grain) = w.strip_prefix("d.").map_or((w, false), |n| (n, true));
            if THINGS.iter().any(|t| t.0 == name) {
                Ok(Item::Thing(name.into(), grain))
            } else {
                Err(format!("no sign for `{w}`"))
            }
        })
        .collect()
}

/// What stands on either side of the level sign.
pub fn sides(line: &[Item]) -> Option<(&[Item], &[Item])> {
    let k = line.iter().position(|i| *i == Item::Do(Deed::Level))?;
    Some((&line[..k], &line[k + 1..]))
}

/// Where in a line the last whole reckoning before its end begins: the
/// part a deed that takes one thing takes.
fn begins(line: &[Item]) -> Option<usize> {
    let mut need = 1;
    for (k, item) in line.iter().enumerate().rev() {
        need += match item {
            Item::Number(_) | Item::Thing(..) => -1,
            Item::Do(Deed::Tilt | Deed::Untilt | Deed::Height | Deed::Unheight | Deed::Heap) => 0,
            Item::Do(_) => 1,
        };
        if need == 0 {
            return Some(k);
        }
    }
    None
}

/// Works a line out as it is written: one thing after another, holding
/// what is not used yet. `laws` are other lines that say what a quantity
/// is where it is not known.
pub fn worked(line: &[Item], known: &Known, laws: &[Vec<Item>]) -> Result<f64, String> {
    let mut held: Vec<f64> = Vec::new();
    for (k, item) in line.iter().enumerate() {
        let deed = match item {
            Item::Number(n) => {
                held.push(f64::from(*n));
                continue;
            }
            Item::Thing(name, grain) => {
                // What a grain amounts to is seen when it is heaped.
                let later = *grain && line[k..].contains(&Item::Do(Deed::Heap));
                let got = quantity(name, *grain, known, laws);
                held.push(if later { got.unwrap_or(1.0) } else { got? });
                continue;
            }
            Item::Do(deed) => *deed,
        };
        let mut next = || {
            held.pop()
                .ok_or_else(|| format!("{deed:?} has nothing to take"))
        };
        let b = next()?;
        let got = match deed {
            Deed::Tilt => b.atan() / BOW,
            Deed::Untilt => (b * BOW).tan(),
            Deed::Height => (b * BOW).sin(),
            Deed::Unheight => b.asin() / BOW,
            Deed::Heap => {
                let part = &line[begins(&line[..k]).ok_or("nothing to heap")?..k];
                heaped(part, known, laws)?
            }
            _ => {
                let a = next()?;
                match deed {
                    Deed::Join => a + b,
                    Deed::Take => a - b,
                    Deed::Past => (a.abs() - b).max(0.0),
                    Deed::Times => a * b,
                    Deed::Share => a / b,
                    Deed::Power => a.powf(b),
                    Deed::Root => a.powf(1.0 / b),
                    Deed::Often => a.ln() / b.ln(),
                    Deed::Corner => (a * a + b * b).sqrt(),
                    Deed::Uncorner => (a * a - b * b).sqrt(),
                    _ => return Err(format!("{deed:?} stands inside a line")),
                }
            }
        };
        held.push(got);
    }
    match held[..] {
        [one] => Ok(one),
        _ => Err(format!("{} things are left over", held.len())),
    }
}

fn quantity(name: &str, grain: bool, known: &Known, laws: &[Vec<Item>]) -> Result<f64, String> {
    let key = if grain {
        format!("d.{name}")
    } else {
        name.to_string()
    };
    if let Some(v) = known.get(&key) {
        return Ok(*v);
    }
    if key == "bow" {
        return Ok(BOW);
    }
    let own = Item::Thing(name.into(), grain);
    laws.iter()
        .filter_map(|l| sides(l))
        .find(|(_, is)| *is == [own.clone()])
        .ok_or_else(|| format!("`{key}` is not known"))
        .and_then(|(how, _)| worked(how, known, laws))
}

/// Heaps grains from nothing up to where the quantity they are grains of
/// stands.
fn heaped(part: &[Item], known: &Known, laws: &[Vec<Item>]) -> Result<f64, String> {
    let of = part.iter().find_map(|i| match i {
        Item::Thing(name, true) => Some(name.clone()),
        _ => None,
    });
    let of = of.ok_or("there is no grain in the heap")?;
    let end = quantity(&of, false, known, laws)?;
    let many = 4000;
    let step = end / f64::from(many);
    let mut now = known.clone();
    now.insert(format!("d.{of}"), step);
    let mut sum = 0.0;
    for k in 0..many {
        now.insert(of.clone(), step * (f64::from(k) + 0.5));
        sum += worked(part, &now, laws)?;
    }
    Ok(sum)
}

/// Wedges side by side on a bar, their points down, or up when undone.
fn rung(many: usize, undone: bool) -> Vec<Stroke> {
    let pace = 0.24;
    let mut out: Vec<Stroke> = (0..many)
        .map(|k| {
            let x = 0.5 + pace * (k as f64 - 0.5 * (many as f64 - 1.0));
            let (a, b) = ([x, 0.74], [x, 0.16]);
            if undone {
                Stroke::Wedge(b, a, 0.075)
            } else {
                Stroke::Wedge(a, b, 0.075)
            }
        })
        .collect();
    out.push(Stroke::Line([0.06, -0.06], [0.94, -0.06]));
    out
}

impl Deed {
    /// Its sign, in a square one wide.
    pub fn strokes(self) -> Vec<Stroke> {
        let floor = Stroke::Line([0.06, -0.06], [0.94, -0.06]);
        let line = |a, b| Stroke::Line(a, b);
        let with = |mut s: Vec<Stroke>, more: Stroke| {
            s.push(more);
            s
        };
        match self {
            Deed::Join => rung(1, false),
            Deed::Take => rung(1, true),
            Deed::Past => with(rung(1, true), Stroke::Loop([0.78, 0.45], 0.1)),
            Deed::Times => rung(2, false),
            Deed::Share => rung(2, true),
            Deed::Power => rung(3, false),
            Deed::Root => with(rung(3, true), Stroke::Loop([0.06, 0.62], 0.09)),
            Deed::Often => with(rung(3, true), Stroke::Loop([0.94, 0.62], 0.09)),
            // Two sides that meet, and the way across them.
            Deed::Corner => vec![
                line([0.2, 0.8], [0.2, 0.16]),
                line([0.2, 0.16], [0.84, 0.16]),
                Stroke::Wedge([0.3, 0.84], [0.88, 0.26], 0.07),
                floor,
            ],
            Deed::Uncorner => vec![
                line([0.8, 0.16], [0.8, 0.8]),
                line([0.8, 0.8], [0.16, 0.8]),
                Stroke::Wedge([0.7, 0.12], [0.12, 0.7], 0.07),
                floor,
            ],
            // A rod leaning out from a loop.
            Deed::Tilt => vec![
                Stroke::Loop([0.2, 0.22], 0.1),
                line([0.3, 0.2], [0.88, 0.2]),
                line([0.27, 0.29], [0.76, 0.8]),
                floor,
            ],
            Deed::Untilt => vec![
                Stroke::Loop([0.8, 0.74], 0.1),
                line([0.7, 0.76], [0.12, 0.76]),
                line([0.73, 0.67], [0.24, 0.16]),
                floor,
            ],
            Deed::Height => vec![
                Stroke::Loop([0.2, 0.22], 0.1),
                line([0.27, 0.29], [0.76, 0.8]),
                Stroke::Wedge([0.76, 0.76], [0.76, 0.12], 0.07),
                floor,
            ],
            Deed::Unheight => vec![
                Stroke::Loop([0.8, 0.74], 0.1),
                line([0.73, 0.67], [0.24, 0.16]),
                Stroke::Wedge([0.24, 0.2], [0.24, 0.84], 0.07),
                floor,
            ],
            Deed::Heap => vec![
                Stroke::Loop([0.24, 0.2], 0.09),
                Stroke::Loop([0.5, 0.2], 0.09),
                Stroke::Loop([0.76, 0.2], 0.09),
                Stroke::Loop([0.37, 0.44], 0.09),
                Stroke::Loop([0.63, 0.44], 0.09),
                Stroke::Loop([0.5, 0.68], 0.09),
                floor,
            ],
            Deed::Level => vec![
                line([0.14, 0.56], [0.86, 0.56]),
                line([0.14, 0.34], [0.86, 0.34]),
            ],
        }
    }
}

/// The strokes of each sign of a line, and where each begins.
pub fn written(line: &[Item]) -> Vec<(f64, Vec<Stroke>)> {
    let mut out = Vec::new();
    let mut x = 0.0;
    for item in line {
        match item {
            Item::Do(deed) => {
                out.push((x, deed.strokes()));
                x += 1.18;
            }
            Item::Number(n) => {
                for b in format!("{n:o}").bytes() {
                    let sign = Sign {
                        what: What::Figure(b - b'0'),
                        deed: None,
                        not: false,
                        joins: [false; 2],
                    };
                    out.push((x, sign.strokes()));
                    x += 0.8;
                }
                x += 0.38;
            }
            Item::Thing(name, grain) => {
                let root = THINGS.iter().find(|t| t.0 == name).map_or("thing", |t| t.1);
                let sign = Line::told(root).map(|l| l.signs[0].1);
                let mut strokes = sign.map(|s| s.strokes()).unwrap_or_default();
                if *grain {
                    strokes.push(Stroke::Loop([0.5, 1.16], 0.07));
                }
                out.push((x, strokes));
                x += 1.18;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(lines: &[&str]) -> Vec<Vec<Item>> {
        lines.iter().map(|l| told(l).unwrap()).collect()
    }

    #[test]
    fn what_a_child_learns_is_true() {
        for line in SCHOOL {
            let read = told(line).unwrap();
            let (a, b) = sides(&read).unwrap();
            let (a, b) = [a, b]
                .map(|s| worked(s, &Known::new(), &[]).unwrap())
                .into();
            assert!((a - b).abs() < 1.0e-9, "{line}: {a} and {b}");
        }
    }

    #[test]
    fn whatever_is_done_can_be_undone() {
        let known = Known::from([("a".to_string(), 0.37), ("b".to_string(), 0.62)]);
        for (line, was) in [
            ("a b + b -", 0.37),
            ("a b * b /", 0.37),
            ("a b ^ b root", 0.37),
            ("a b ^ a log", 0.62),
            ("a b corner b uncorner", 0.37),
            ("a tilt untilt", 0.37),
            ("a height unheight", 0.37),
        ] {
            let got = worked(&told(line).unwrap(), &known, &[]).unwrap();
            assert!((got - was).abs() < 1.0e-12, "{line}: {got}");
        }
    }

    /// Our own formula for how wide the gate is.
    fn ours(way: f64, throat: f64, mass: f64, least: f64) -> f64 {
        if way.abs() <= throat {
            return least;
        }
        let x = 2.0 * (way.abs() - throat) / (std::f64::consts::PI * mass);
        least + mass * (x * x.atan() - 0.5 * (1.0 + x * x).ln())
    }

    #[test]
    fn their_gate_is_our_gate() {
        let laws = read(&GATE);
        let (throat, mass, least) = (0.8, 0.45, 1.6);
        let mut most: f64 = 0.0;
        for k in 0..=40 {
            let way = 0.25 * f64::from(k);
            let known: Known = [
                ("way", way),
                ("throat", throat),
                // They measure how a gate bends by a length of its own.
                ("bend", BOW * mass),
                ("least", least),
            ]
            .map(|(n, v)| (n.to_string(), v))
            .into();
            let theirs = quantity("width", false, &known, &laws).unwrap();
            let ours = ours(way, throat, mass, least);
            most = most.max((theirs - ours).abs() / ours);
        }
        println!("width: at most {most:.1e} apart");
        assert!(most < 1.0e-5, "{most}");
    }

    #[test]
    fn a_traveller_lives_as_long_by_their_rule_as_by_ours() {
        let laws = read(&GATE);
        let mut most: f64 = 0.0;
        for k in 0..200 {
            let r = |s: f64| (f64::from(k) * s).sin().abs();
            let (width, theta) = (0.5 + 3.0 * r(1.3), 0.4 + 2.2 * r(2.1));
            let small = 1.0e-4;
            let (dl, dtheta, dphi) = (small * r(3.7), small * r(4.9), small * r(5.3));
            let dt = small * (8.0 + 3.0 * r(0.7));
            // Theirs is the plain angle between two ways of looking; ours
            // is told by two angles, and a sine.
            let to = |t: f64, p: f64| [t.sin() * p.cos(), t.sin() * p.sin(), t.cos()];
            let (a, b) = (to(theta, 0.3), to(theta + dtheta, 0.3 + dphi));
            let apart = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt();
            let turn = 2.0 * (0.5 * apart).asin() / BOW;
            let known: Known = [
                ("d.time", dt),
                ("d.way", dl),
                ("d.turn", turn),
                ("width", width),
            ]
            .map(|(n, v)| (n.to_string(), v))
            .into();
            let theirs = quantity("lived", true, &known, &laws).unwrap();
            let ds2 = -dt * dt
                + dl * dl
                + width * width * (dtheta * dtheta + (theta.sin() * dphi).powi(2));
            most = most.max((theirs - (-ds2).sqrt()).abs() / theirs);
        }
        println!("lived: at most {most:.1e} apart");
        assert!(most < 1.0e-4, "{most}");
    }

    #[test]
    fn no_two_signs_are_alike() {
        for (i, a) in DEEDS.iter().enumerate() {
            for b in &DEEDS[..i] {
                assert_ne!(a.0.strokes(), b.0.strokes());
            }
        }
    }
}
