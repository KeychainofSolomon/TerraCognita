//! The ancient builders' language, as they cut it in stone.
//!
//! It is made to be found out. There are 64 roots in 8 families of 8. A
//! sign says which root it is in two parts: the **stem**, a curved line
//! with a loop in it, tells the family (all that has to do with water, or
//! with places); the **wedges** at its foot tell which of the family it is,
//! by counting: an upright wedge is one, a slanting one is four. The sound
//! follows the same way: the family gives how a root begins, the count how
//! it ends. So whoever can count to seven and has eight stems can read.
//!
//! The rules of the language:
//!
//! 1. **The wider first.** A word is one to three roots under one bar, each
//!    narrowing the one before: place, of water, deep: a well.
//! 2. **Where, who, what, deed.** A saying runs in that order; any may be
//!    left out but the deed, which comes last.
//! 3. **Things hang from a line, deeds stand on one.** The bar over a word
//!    makes it a thing; the bar under it makes it a deed.
//! 4. **Time is a loop on the deed's bar:** at its beginning the deed is
//!    done, at its end it is to come, without one it is now.
//! 5. **A wedge over a deed:** it is not so.
//! 6. **Numbers** are the same wedges standing alone, large, before what
//!    they count, in eights.
//!
//! Every room's name stands over each door that leads to it, and its saying
//! runs round its walls: that is where to begin.
//!
//! What it owes to cuneiform and to the Tai Viet script stands in
//! `docs/builders-tongue.md`.

use std::sync::OnceLock;

/// The families: what each is about, and how its roots begin.
pub const FAMILIES: [(&str, &str); 8] = [
    ("water", "m"),
    ("earth", "k"),
    ("sky", "s"),
    ("the living", "n"),
    ("the mind", "l"),
    ("making", "t"),
    ("places", "h"),
    ("being", "y"),
];

/// How the roots of a family end, by their count.
const ENDS: [&str; 8] = ["a", "e", "i", "o", "u", "ai", "an", "ong"];

/// What each root means, family by family.
pub const ROOTS: [&str; 64] = [
    "water", "river", "rain", "deep", "cold", "wash", "drink", "still", //
    "stone", "crystal", "metal", "dust", "mountain", "root", "heavy", "skin", //
    "light", "sun", "moon", "star", "fire", "wind", "air", "dark", //
    "person", "body", "seed", "beast", "food", "blood", "child", "hand", //
    "word", "memory", "dream", "name", "see", "count", "song", "unknown", //
    "thing", "make", "hold", "give", "join", "break", "turn", "tool", //
    "place", "door", "under", "over", "within", "far", "gate", "world", //
    "be", "time", "sleep", "wake", "live", "die", "wait", "return",
];

/// Words made of the roots, for what every people has a word for. No new
/// sign is needed for any of them, and no new rule: either the wider comes
/// first and is narrowed (a person, over others: a ruler), or a thing comes
/// first and what befalls it last, as in a saying (skin, broken: a wound).
/// There is no word for "and" or "of", nor will there be: the builders are
/// terse, and what stands side by side belongs together.
pub const WORDS: [(&str, &str); 165] = [
    // Kin and company.
    ("mother", "person-live-give"),
    ("father", "person-seed-give"),
    ("sibling", "person-root-join"),
    ("family", "person-join"),
    ("ancestor", "person-root"),
    ("friend", "person-hand-join"),
    ("stranger", "person-door"),
    ("elder", "person-time"),
    ("ruler", "person-over"),
    ("teacher", "person-word-give"),
    // Living together.
    ("city", "place-join"),
    ("home", "place-return"),
    ("market", "place-give-return"),
    ("road", "far-join"),
    ("law", "word-stone"),
    ("oath", "word-hold"),
    ("trade", "give-return"),
    ("war", "hand-break"),
    ("peace", "hand-still"),
    ("justice", "count-still"),
    // The body.
    ("birth", "door-live"),
    ("health", "body-live"),
    ("sickness", "body-break"),
    ("wound", "skin-break"),
    ("heart", "body-blood"),
    ("bone", "body-stone"),
    ("breath", "body-air"),
    ("voice", "body-word"),
    ("hunger", "food-wait"),
    ("old age", "time-heavy"),
    // What is felt.
    ("love", "blood-join"),
    ("hatred", "blood-dark"),
    ("anger", "blood-fire"),
    ("fear", "dark-see"),
    ("hope", "light-wait"),
    ("joy", "light-within"),
    ("grief", "rain-within"),
    ("courage", "fire-within"),
    ("shame", "under-see"),
    ("longing", "far-dream"),
    // What is thought.
    ("wisdom", "memory-deep"),
    ("truth", "word-light"),
    ("lie", "word-dark"),
    ("secret", "word-under"),
    ("question", "word-unknown"),
    ("answer", "word-return"),
    ("story", "word-memory"),
    ("idea", "dream-seed"),
    ("madness", "dream-break"),
    ("beauty", "light-see"),
    // The unseen.
    ("god", "over-unknown"),
    ("soul", "air-within"),
    ("ghost", "person-air"),
    ("demon", "beast-dark"),
    ("prayer", "word-over"),
    ("blessing", "word-live"),
    ("curse", "word-die"),
    ("sacrifice", "blood-give"),
    ("fate", "time-stone"),
    ("afterlife", "world-die"),
    // Land and weather.
    ("sea", "water-world"),
    ("lake", "water-still"),
    ("ice", "water-stone"),
    ("island", "stone-water"),
    ("forest", "seed-join"),
    ("cave", "stone-within"),
    ("desert", "world-dust"),
    ("volcano", "mountain-fire"),
    ("earthquake", "stone-wake"),
    ("storm", "wind-break"),
    // Time.
    ("day", "time-sun"),
    ("night", "time-dark"),
    ("dawn", "sun-wake"),
    ("dusk", "sun-sleep"),
    ("winter", "time-cold"),
    ("summer", "time-fire"),
    ("year", "time-return"),
    ("beginning", "time-root"),
    ("past", "time-memory"),
    ("future", "time-dream"),
    // What lives.
    ("bird", "beast-air"),
    ("fish", "beast-water"),
    ("snake", "beast-root"),
    ("insect", "beast-dust"),
    ("tame beast", "beast-hand"),
    ("egg", "beast-seed"),
    ("flower", "seed-light"),
    ("fruit", "seed-food"),
    ("leaf", "seed-skin"),
    ("mushroom", "seed-dark"),
    // What is made.
    ("bread", "food-fire"),
    ("salt", "stone-food"),
    ("wine", "water-dream"),
    ("cloth", "skin-make"),
    ("ship", "tool-water-over"),
    ("wheel", "tool-turn"),
    ("blade", "tool-break"),
    ("gold", "metal-sun"),
    ("coin", "metal-count"),
    ("medicine", "drink-live"),
    // Those who are sung of.
    ("we", "person-within-join"),
    ("mankind", "person-world"),
    ("guardian", "person-see-hold"),
    ("measurer", "person-count"),
    ("maker", "person-make"),
    // What they hold.
    ("might", "hand-mountain"),
    ("almighty", "hand-world"),
    ("kingdom", "world-hold"),
    ("glory", "name-light"),
    ("work", "hand-make"),
    // The worlds.
    ("heaven", "world-over"),
    ("middle-earth", "world-within"),
    ("earth", "world-stone"),
    ("ground", "stone-under"),
    ("roof", "stone-over"),
    // Mind and duty.
    ("mind", "memory-within"),
    ("thought", "word-within"),
    ("duty", "word-heavy"),
    ("praise", "song-over"),
    ("wonder", "unknown-see"),
    // When and how much.
    ("first", "count-root"),
    ("after", "time-wake"),
    ("eternal", "time-still"),
    ("every", "thing-count"),
    ("holy", "light-still"),
    // From the story round it.
    ("poem", "word-song"),
    ("poet", "person-song"),
    ("harp", "tool-song"),
    ("feast", "food-song"),
    ("stable", "place-beast"),
    // The narrow house.
    ("grave", "place-die"),
    ("house", "place-live"),
    ("wall", "stone-hold"),
    ("key", "tool-door"),
    ("soil", "dust-root"),
    // Who is met there.
    ("worm", "beast-under"),
    ("corpse", "body-die"),
    ("visitor", "person-return"),
    ("farmer", "person-seed"),
    ("soldier", "person-hand-break"),
    // How it is.
    ("loneliness", "within-cold"),
    ("loathing", "blood-cold"),
    ("dimness", "light-sleep"),
    ("silence", "word-still"),
    ("void", "dark-world"),
    // Broken and mended.
    ("ruin", "place-break"),
    ("restoration", "break-join"),
    ("prison", "place-hold"),
    ("flood", "river-break"),
    ("wilderness", "world-unknown"),
    // What drives one on.
    ("virtue", "blood-light"),
    ("goal", "far-wait"),
    ("action", "hand-live"),
    ("tears", "rain-body"),
    ("flame", "fire-live"),
    // The battle.
    ("shot", "fire-far"),
    ("flag", "skin-wind"),
    ("victory", "hand-over"),
    ("fame", "name-world"),
    ("monument", "stone-memory"),
    // What comes after.
    ("spring", "time-seed"),
    ("tomorrow", "sun-return"),
    ("breeze", "wind-child"),
    ("garden", "place-seed"),
    ("bridge", "stone-river-over"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum When {
    Now,
    Done,
    ToCome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Root(u8),
    /// A figure from 0 to 7 of a number in eights.
    Figure(u8),
}

/// One sign of a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sign {
    pub what: What,
    /// None for a thing; when it is, for a deed.
    pub deed: Option<When>,
    pub not: bool,
    /// Whether its word began before it, and goes on after it.
    pub joins: [bool; 2],
}

/// A line of writing, its signs each one wide.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// Where each sign begins, and the sign.
    pub signs: Vec<(f64, Sign)>,
    pub long: f64,
}

/// Between two words, as a share of a sign.
const GAP: f64 = 0.45;

fn root(name: &str) -> Option<u8> {
    ROOTS.iter().position(|r| *r == name).map(|k| k as u8)
}

impl Line {
    /// Reads a line told in plain words: words apart by spaces, the roots
    /// of a word joined by `-`, a number in ordinary figures. A deed ends
    /// in `!`, `!<` if done, `!>` if to come, and begins with `~` if it is
    /// not so.
    pub fn told(text: &str) -> Result<Line, String> {
        let mut signs = Vec::new();
        let mut x = 0.0;
        for word in text.split_whitespace() {
            let said = word;
            let not = word.starts_with('~');
            let word = word.trim_start_matches('~');
            let (word, deed) = if let Some(w) = word.strip_suffix("!<") {
                (w, Some(When::Done))
            } else if let Some(w) = word.strip_suffix("!>") {
                (w, Some(When::ToCome))
            } else if let Some(w) = word.strip_suffix('!') {
                (w, Some(When::Now))
            } else {
                (word, None)
            };
            let parts: Vec<What> = if let Ok(n) = word.parse::<u32>() {
                format!("{n:o}")
                    .bytes()
                    .map(|b| What::Figure(b - b'0'))
                    .collect()
            } else {
                word.split('-')
                    .map(|r| {
                        root(r)
                            .map(What::Root)
                            .ok_or_else(|| format!("no root `{r}`"))
                    })
                    .collect::<Result<_, _>>()?
            };
            let many = parts.len();
            if not && deed.is_none() {
                return Err(format!("`{said}`: only a deed can be not so"));
            }
            for (k, part) in parts.iter().enumerate() {
                if matches!(part, What::Root(_)) && parts[..k].contains(part) {
                    return Err(format!("`{said}` has a root twice"));
                }
            }
            if many > 3 && matches!(parts[0], What::Root(_)) {
                return Err(format!("`{word}` has more than three roots"));
            }
            for (k, what) in parts.into_iter().enumerate() {
                let sign = Sign {
                    what,
                    deed,
                    not: not && k == 0,
                    joins: [k > 0, k + 1 < many],
                };
                signs.push((x, sign));
                x += 1.0;
            }
            x += GAP;
        }
        Ok(Line {
            signs,
            long: (x - GAP).max(0.0),
        })
    }

    /// Which of the rules for a whole saying it breaks. What is wrong within
    /// one word is refused when it is read.
    pub fn faults(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.signs.last().is_none_or(|s| s.1.deed.is_none()) {
            out.push("a saying ends in a deed");
        }
        for (k, (_, sign)) in self.signs.iter().enumerate() {
            let next = self.signs.get(k + 1).map(|s| s.1);
            if matches!(sign.what, What::Figure(_))
                && !sign.joins[1]
                && next.is_none_or(|n| n.deed.is_some() || matches!(n.what, What::Figure(_)))
            {
                out.push("a number stands before what it counts");
            }
        }
        out
    }

    /// How it is said.
    pub fn spoken(&self) -> String {
        let mut out = String::new();
        for (_, sign) in &self.signs {
            if !sign.joins[0] && !out.is_empty() {
                out.push(' ');
            }
            if sign.not {
                out.push_str("wo-");
            }
            match sign.what {
                What::Root(r) => {
                    out.push_str(FAMILIES[usize::from(r / 8)].1);
                    out.push_str(ENDS[usize::from(r % 8)]);
                }
                What::Figure(n) => {
                    out.push('w');
                    out.push_str(ENDS[usize::from(n)]);
                }
            }
            if !sign.joins[1] {
                out.push_str(match sign.deed {
                    Some(When::Done) => "-wa",
                    Some(When::ToCome) => "-we",
                    _ => "",
                });
            }
        }
        out
    }

    /// How deep it is cut at a place, from 0 to 1; a sign is one wide and
    /// one high, and its bars run just outside.
    pub fn cut(&self, x: f64, y: f64) -> f32 {
        let k = self.signs.partition_point(|s| s.0 <= x + 0.2);
        self.signs[k.saturating_sub(2)..(k + 1).min(self.signs.len())]
            .iter()
            .map(|(at, sign)| sign.cut(x - at, y))
            .fold(0.0, f32::max)
    }
}

/// One stroke of a sign.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stroke {
    /// A line of one width.
    Line([f64; 2], [f64; 2]),
    /// A loop: its middle and its radius.
    Loop([f64; 2], f64),
    /// A wedge: its broad head, its point, and half how broad it is.
    Wedge([f64; 2], [f64; 2], f64),
}

/// Half the width of a line.
pub const THIN: f64 = 0.032;

/// The eight stems: a loop, and the line that runs from it.
fn stem(family: usize) -> (Vec<Vec<[f64; 2]>>, [f64; 3]) {
    match family {
        0 => (
            vec![vec![
                [0.26, 0.62],
                [0.34, 0.76],
                [0.46, 0.76],
                [0.56, 0.50],
                [0.70, 0.46],
                [0.84, 0.62],
                [0.84, 0.92],
            ]],
            [0.17, 0.55, 0.10],
        ),
        1 => (
            vec![
                vec![[0.24, 0.53], [0.24, 0.90], [0.72, 0.90], [0.72, 0.34]],
                vec![[0.56, 0.34], [0.90, 0.34]],
            ],
            [0.24, 0.42, 0.10],
        ),
        2 => (
            vec![vec![
                [0.12, 0.34],
                [0.12, 0.68],
                [0.30, 0.90],
                [0.70, 0.90],
                [0.88, 0.68],
                [0.88, 0.34],
            ]],
            [0.50, 0.55, 0.12],
        ),
        3 => (
            vec![vec![
                [0.26, 0.71],
                [0.26, 0.48],
                [0.40, 0.34],
                [0.62, 0.34],
                [0.78, 0.48],
                [0.78, 0.92],
            ]],
            [0.26, 0.82, 0.10],
        ),
        4 => (
            vec![vec![
                [0.58, 0.60],
                [0.62, 0.74],
                [0.48, 0.84],
                [0.28, 0.76],
                [0.22, 0.54],
                [0.36, 0.36],
                [0.62, 0.34],
                [0.84, 0.50],
                [0.86, 0.92],
            ]],
            [0.50, 0.58, 0.08],
        ),
        5 => (
            vec![vec![[0.25, 0.50], [0.62, 0.90], [0.80, 0.90], [0.80, 0.34]]],
            [0.18, 0.42, 0.10],
        ),
        6 => (
            vec![
                vec![[0.16, 0.34], [0.16, 0.92]],
                vec![[0.84, 0.34], [0.84, 0.92]],
                vec![[0.16, 0.63], [0.39, 0.63]],
                vec![[0.61, 0.63], [0.84, 0.63]],
            ],
            [0.50, 0.63, 0.11],
        ),
        _ => (
            vec![vec![[0.66, 0.46], [0.76, 0.34], [0.92, 0.34]]],
            [0.46, 0.64, 0.27],
        ),
    }
}

/// The wedges of a count from 0 to 7, one line of them: how many fours,
/// how many ones.
fn wedges(count: u8, low: f64, high: f64, out: &mut Vec<Stroke>) {
    let (fours, ones) = (count / 4, count % 4);
    let many = f64::from(fours + ones);
    let tall = high - low;
    let pace = 0.19 + 0.12 * (tall - 0.2).max(0.0);
    let mut x = 0.5 - 0.5 * pace * (many - 1.0);
    if count == 0 {
        return;
    }
    for k in 0..fours + ones {
        if k < fours {
            let (a, b) = ([x - 0.07, high], [x + 0.09, low]);
            out.push(Stroke::Wedge(a, b, 0.05 + 0.10 * tall));
        } else {
            out.push(Stroke::Wedge([x, high], [x, low], 0.03 + 0.08 * tall));
        }
        x += pace;
    }
}

impl Sign {
    /// Its strokes, in a square one wide; the bars lie just outside it.
    pub fn strokes(&self) -> Vec<Stroke> {
        let mut out = Vec::new();
        match self.what {
            What::Root(r) => {
                let (lines, [x, y, wide]) = stem(usize::from(r / 8));
                for line in lines {
                    out.extend(line.windows(2).map(|p| Stroke::Line(p[0], p[1])));
                }
                out.push(Stroke::Loop([x, y], wide));
                wedges(r % 8, 0.02, 0.22, &mut out);
            }
            What::Figure(0) => out.push(Stroke::Loop([0.5, 0.5], 0.14)),
            What::Figure(n) => wedges(n, 0.12, 0.82, &mut out),
        }
        let (a, b) = (
            if self.joins[0] { -0.01 } else { 0.06 },
            if self.joins[1] { 1.01 } else { 0.94 },
        );
        match (self.what, self.deed) {
            (What::Figure(_), None) => {}
            (_, None) => out.push(Stroke::Line([a, 1.03], [b, 1.03])),
            (_, Some(when)) => {
                out.push(Stroke::Line([a, -0.09], [b, -0.09]));
                if when == When::Done && !self.joins[0] {
                    out.push(Stroke::Loop([0.05, 0.02], 0.075));
                }
                if when == When::ToCome && !self.joins[1] {
                    out.push(Stroke::Loop([0.95, 0.02], 0.075));
                }
            }
        }
        if self.not {
            out.push(Stroke::Wedge([0.34, 1.12], [0.64, 1.0], 0.075));
        }
        out
    }

    /// How deep it is cut at a place of its square, from 0 to 1.
    pub fn cut(&self, x: f64, y: f64) -> f32 {
        if !(-0.05..=1.05).contains(&x) || !(-0.16..=1.22).contains(&y) {
            return 0.0;
        }
        // Worked out once for every sign there is.
        type Known = Vec<OnceLock<Vec<Stroke>>>;
        static KNOWN: OnceLock<Known> = OnceLock::new();
        let known = KNOWN.get_or_init(|| (0..72 * 32).map(|_| OnceLock::new()).collect());
        let what = match self.what {
            What::Root(r) => usize::from(r),
            What::Figure(n) => 64 + usize::from(n),
        };
        let deed = match self.deed {
            None => 0,
            Some(When::Now) => 1,
            Some(When::Done) => 2,
            Some(When::ToCome) => 3,
        };
        let which = deed
            + 4 * usize::from(self.joins[0])
            + 8 * usize::from(self.joins[1])
            + 16 * usize::from(self.not);
        let strokes = known[what * 32 + which].get_or_init(|| self.strokes());
        let near = strokes
            .iter()
            .map(|s| s.away(x, y))
            .fold(f64::MAX, f64::min);
        (1.0 - (near / 0.03).clamp(0.0, 1.0)) as f32
    }
}

impl Stroke {
    /// How far a place is from it; none, inside it.
    pub fn away(&self, x: f64, y: f64) -> f64 {
        let along = |a: [f64; 2], b: [f64; 2]| {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = ((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy).max(1.0e-9);
            let t = t.clamp(0.0, 1.0);
            ((x - a[0] - t * dx).hypot(y - a[1] - t * dy), t)
        };
        match *self {
            Stroke::Line(a, b) => (along(a, b).0 - THIN).max(0.0),
            Stroke::Loop(m, r) => (((x - m[0]).hypot(y - m[1]) - r).abs() - THIN).max(0.0),
            Stroke::Wedge(a, b, broad) => {
                let (d, t) = along(a, b);
                (d - broad * (1.0 - t)).max(0.0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_roots_sound_or_look_alike() {
        let line = |r: &str| Line::told(r).unwrap();
        for (i, a) in ROOTS.iter().enumerate() {
            for b in &ROOTS[..i] {
                let (p, q) = (line(a), line(b));
                assert_ne!(p.spoken(), q.spoken());
                let mut apart = 0.0;
                for k in 0..40 * 40 {
                    let (x, y) = (f64::from(k % 40) / 39.0, f64::from(k / 40) / 39.0);
                    apart += (p.cut(x, y) - q.cut(x, y)).abs();
                }
                // Parts in a hundred of the square.
                assert!(apart / 16.0 > 1.2, "{a} and {b}: {}", apart / 16.0);
            }
        }
    }

    #[test]
    fn no_two_words_are_said_alike() {
        let mut said: Vec<String> = ROOTS
            .iter()
            .copied()
            .chain(WORDS.iter().map(|w| w.1))
            .map(|w| Line::told(w).unwrap().spoken())
            .collect();
        said.sort();
        said.dedup();
        assert_eq!(said.len(), ROOTS.len() + WORDS.len());
    }

    #[test]
    fn a_saying_keeps_its_rules() {
        let line = Line::told("place-water-deep person water drink!<").unwrap();
        assert_eq!(line.spoken(), "hamamo na ma man-wa");
        assert_eq!(line.signs.len(), 6);
        assert_eq!(line.signs[5].1.deed, Some(When::Done));
        assert!(Line::told("place-water-deep-cold").is_err());
        assert!(Line::told("elephant").is_err());
        assert!(Line::told("~person").is_err());
        assert!(Line::told("far-far").is_err());
        let faults = |t: &str| Line::told(t).unwrap().faults().len();
        assert_eq!(faults("root person water drink!"), 0);
        assert_eq!(faults("8 person word give!"), 0);
        assert_eq!(faults("person water"), 1);
        assert_eq!(faults("person 8 give!"), 1);
        // Ten is one eight and two.
        assert_eq!(Line::told("10 stone").unwrap().spoken(), "wewi ka");
    }
}
