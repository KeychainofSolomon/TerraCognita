//! Who answers to what: the living things of the world, and what goes on about them.
//!
//! The owner: "prioritise wiring up of systems presently not yet cohesive", and to
//! use and build tools that "give an oversight". `laws.rs` asks whether a thing
//! answers to physics (the pull of its world, wind, warmth, water). Here those that
//! live are asked whether they take notice: of whoever comes, of each other, of the
//! night, the year, the weather and fire; and whether they are heard. (Whether they
//! are built for the pull of their world is the laws monitor's question.)
//!
//! Nothing here is a claim. A cell is one of five:
//! - **measured** a moment ago: the rule that they live by was asked twice, once as
//!   things are and once with that one matter changed, and the two numbers differ;
//! - **tested**: a test of that name does it with a whole world, which takes too long
//!   to do here. That the test exists is checked;
//! - **excepted**, with the reason;
//! - **owed**: it should, and does not yet;
//! - **not read**: nobody has looked yet. Better said than guessed.

use crate::gravity::Pull;
use crate::tenants::birds::{self, Fowl, Wardrobe};
use crate::tenants::small;

/// What goes on about them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Matter {
    You,
    Others,
    Night,
    Year,
    Warmth,
    Wind,
    Rain,
    Fire,
    Heard,
}

impl Matter {
    pub const ALL: [Self; 9] = [
        Self::You,
        Self::Others,
        Self::Night,
        Self::Year,
        Self::Warmth,
        Self::Wind,
        Self::Rain,
        Self::Fire,
        Self::Heard,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::You => "You",
            Self::Others => "Other animals",
            Self::Night => "Night",
            Self::Year => "Time of year",
            Self::Warmth => "Cold and heat",
            Self::Wind => "Wind",
            Self::Rain => "Rain",
            Self::Fire => "Fire",
            Self::Heard => "Are heard",
        }
    }

    /// What is asked.
    pub fn asks(self) -> &'static str {
        match self {
            Self::You => "Do they take notice of somebody on foot?",
            Self::Others => "Do they take notice of animals that are not of their own sort?",
            Self::Night => "Do they do other things by night than by day?",
            Self::Year => "Does the time of year change what they do?",
            Self::Warmth => "Does it matter to them how cold or hot it is now?",
            Self::Wind => "Does a gale change what they do?",
            Self::Rain => "Does rain that falls now change what they do?",
            Self::Fire => "Do they take notice of a fire that burns near them?",
            Self::Heard => "Does one hear them?",
        }
    }
}

#[derive(Clone, Debug)]
pub enum State {
    /// A number of theirs as things are, and with the matter changed.
    Measured(f64, f64),
    /// The name of a test that does it with a whole world.
    Tested(&'static str),
    Except(&'static str),
    Owes(&'static str),
    Unread,
}

impl State {
    /// Whether they answer.
    pub fn holds(&self) -> bool {
        match self {
            Self::Measured(a, b) => {
                a.is_finite() && b.is_finite() && (a - b).abs() > 0.005 * a.abs().max(b.abs())
            }
            Self::Tested(_) | Self::Except(_) => true,
            Self::Owes(_) | Self::Unread => false,
        }
    }

    /// In a word, and at length.
    pub fn told(&self) -> (&'static str, String) {
        match self {
            Self::Measured(a, b) if self.holds() => (
                "yes",
                format!("Measured just now: it changes what they do ({a:.2} becomes {b:.2})."),
            ),
            Self::Measured(a, b) => (
                "BROKEN",
                format!("Measured just now, and it makes no difference ({a:.2} and {b:.2})."),
            ),
            Self::Tested(test) => (
                "yes",
                format!("Checked in a whole world by the test `{test}`."),
            ),
            Self::Except(why) => ("no need", (*why).to_string()),
            Self::Owes(what) => ("NOT YET", (*what).to_string()),
            Self::Unread => ("?", "Nobody has looked into this yet.".to_string()),
        }
    }
}

/// Some that live, and how they stand to each matter.
#[derive(Clone, Debug)]
pub struct Row {
    pub who: &'static str,
    /// Where they are made.
    pub made: &'static str,
    pub cells: [State; 9],
}

/// Everything, measured now.
pub fn report() -> Vec<Row> {
    use State::{Except, Measured, Owes, Tested, Unread};
    let as_one = |b: bool| if b { 1.0 } else { 0.0 };
    // A mild noon without wind or rain, and that with one thing changed.
    let (warm, noon, night, still, gale, dry, pours) = (18.0, 12.0, 1.0, 2.0, 25.0, 0.0, 12.0);
    let mut wear = Wardrobe::new(Pull::EARTH);
    let mut out = |of: Fowl, hour: f64, wind: f64, rain: f64| {
        as_one(birds::goes_out(of, wear.cruises(of), hour, wind, rain))
    };
    let song = Fowl::ALL[0];
    let burns = "a fire near them changes nothing: they neither flee nor go under";
    vec![
        Row {
            who: "Beasts at large",
            made: "beast/wild.rs, beast/ways.rs",
            cells: [
                Tested("a_day_in_the_pen"),
                Owes("they know the other beasts and you; no bird, and no great bird over them"),
                Tested("a_day_in_the_pen"),
                Owes("they feel the season's warmth and move on; no young, no gathering"),
                Tested("it_goes_where_it_is_better"),
                Tested("a_day_in_the_pen"),
                Owes("they know how wet their country is, not whether it rains now"),
                Owes(burns),
                Owes("no call, no step, no breath"),
            ],
        },
        Row {
            who: "Birds at their nests",
            made: "tenants/birds.rs",
            cells: [
                Tested("birds_go_out_and_come_home"),
                Tested("birds_keep_down_under_a_great_bird"),
                Measured(out(song, noon, still, dry), out(song, night, still, dry)),
                Owes("they nest the whole year: no young, no leaving for the winter"),
                Owes("they fly the same in frost and in heat"),
                Measured(out(song, noon, still, dry), out(song, noon, gale, dry)),
                Measured(out(song, noon, still, dry), out(song, noon, still, pours)),
                Owes(burns),
                Tested("birds_call_at_their_nests"),
            ],
        },
        Row {
            who: "The great bird",
            made: "tenants/birds.rs, tenants/patrol.rs, tenants/rivals.rs",
            cells: [
                Tested("the_roc_lives_alone_in_its_lair"),
                Tested("she_drives_males_off_out_of_season"),
                Measured(
                    out(Fowl::Roc, noon, still, dry),
                    out(Fowl::Roc, night, still, dry),
                ),
                Tested("the_roc_lays_once_a_year"),
                Owes("it flies the same in frost and in heat"),
                Measured(
                    out(Fowl::Roc, noon, still, dry),
                    out(Fowl::Roc, noon, gale, dry),
                ),
                Measured(
                    out(Fowl::Roc, noon, still, dry),
                    out(Fowl::Roc, noon, still, 40.0),
                ),
                Owes(burns),
                Owes("its cry is heard at the lair; a chase is silent"),
            ],
        },
        Row {
            who: "Ants",
            made: "tenants/small.rs",
            cells: [
                Owes("they walk on as if nobody stood on their road"),
                Owes("nothing eats them, nothing disturbs the hill"),
                Measured(
                    small::ants_out(warm, noon, dry),
                    small::ants_out(warm, night, dry),
                ),
                Tested("small_ones_live_in_their_homes"),
                Measured(
                    small::ants_out(warm, noon, dry),
                    small::ants_out(1.0, noon, dry),
                ),
                Except("too small and too near the ground for the wind to matter"),
                Measured(
                    small::ants_out(warm, noon, dry),
                    small::ants_out(warm, noon, pours),
                ),
                Owes(burns),
                Except("too small to be heard"),
            ],
        },
        Row {
            who: "Termites",
            made: "tenants/small.rs",
            cells: [
                Owes("they walk on as if nobody stood on their road"),
                Owes("nothing eats them, nothing disturbs the mound"),
                Measured(
                    small::termites_out(24.0, noon, dry),
                    small::termites_out(24.0, night, dry),
                ),
                Tested("small_ones_live_in_their_homes"),
                Measured(
                    small::termites_out(24.0, night, dry),
                    small::termites_out(6.0, night, dry),
                ),
                Except("too small and too near the ground for the wind to matter"),
                Measured(
                    small::termites_out(24.0, night, dry),
                    small::termites_out(24.0, night, 30.0),
                ),
                Owes(burns),
                Except("too small to be heard"),
            ],
        },
        Row {
            who: "Bees",
            made: "tenants/small.rs",
            cells: [
                Owes("they do not mind who stands under the comb"),
                Owes("nothing robs the comb"),
                Measured(
                    small::bees_fly(warm, noon, still, dry),
                    small::bees_fly(warm, night, still, dry),
                ),
                Tested("bees_are_about_their_combs"),
                Measured(
                    small::bees_fly(warm, noon, still, dry),
                    small::bees_fly(5.0, noon, still, dry),
                ),
                Measured(
                    small::bees_fly(warm, noon, still, dry),
                    small::bees_fly(warm, noon, gale, dry),
                ),
                Measured(
                    small::bees_fly(warm, noon, still, dry),
                    small::bees_fly(warm, noon, still, pours),
                ),
                Owes(burns),
                Owes("a comb does not hum"),
            ],
        },
        Row {
            who: "The mole",
            made: "tenants/small.rs",
            cells: [
                Tested("a_mole_feels_a_step"),
                Owes("it feels your step, and no beast's"),
                Except("under the ground it is always night"),
                Unread,
                Unread,
                Except("under the ground"),
                Owes("it does not come up when rain fills its runs"),
                Except("under the ground a fire passes over it"),
                Except("it makes no sound that carries"),
            ],
        },
        Row {
            who: "Those of the caves",
            made: "beast/delver.rs, app: dens.rs",
            cells: [
                Tested("an_alarm_runs_and_all_go_dark"),
                Tested("who_eats_whom"),
                Except("in the dark it is always night"),
                Except("the deep has no year"),
                Unread,
                Except("no wind reaches them"),
                Except("rain reaches them as a flood only: see the cave monitor"),
                Except("nothing burns under the ground"),
                Unread,
            ],
        },
        Row {
            who: "Life in the sea",
            made: "beast/fish.rs",
            cells: [
                Owes("it lives in the areas benchmark only: it is not in the running world"),
                Unread,
                Unread,
                Unread,
                Unread,
                Unread,
                Unread,
                Except("nothing burns in the sea"),
                Unread,
            ],
        },
    ]
}

/// How many answer, are excepted, are owed, and have not been read.
pub fn counts(rows: &[Row]) -> [usize; 4] {
    let mut n = [0; 4];
    for cell in rows.iter().flat_map(|r| &r.cells) {
        n[match cell {
            State::Measured(..) if cell.holds() => 0,
            State::Tested(_) => 0,
            State::Except(_) => 1,
            State::Unread => 3,
            _ => 2,
        }] += 1;
    }
    n
}

/// Where most is missing: each matter that somebody does not answer to yet, with
/// how many do not, the most first.
pub fn gaps(rows: &[Row]) -> Vec<(Matter, usize)> {
    let mut all: Vec<(Matter, usize)> = (Matter::ALL.iter().enumerate())
        .map(|(k, m)| (*m, rows.iter().filter(|r| !r.cells[k].holds()).count()))
        .filter(|(_, n)| *n > 0)
        .collect();
    all.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    all
}

/// The same in a line.
pub fn gaps_told(rows: &[Row]) -> String {
    let all: Vec<String> = (gaps(rows).iter())
        .map(|(m, n)| format!("{} ({n})", m.name().to_lowercase()))
        .collect();
    format!("Most is missing or unread under: {}.", all.join(", "))
}

/// The whole of it as a page to read in a browser.
pub fn page(rows: &[Row]) -> String {
    let [yes, lets, owed, unread] = counts(rows);
    let mut p = String::from(
        "<!doctype html><meta charset=\"utf-8\"><title>Who answers to what</title>\n<style>\
body{font:15px/1.45 sans-serif;background:#16181b;color:#d8d8d8;margin:2em}\
table{border-collapse:collapse}td,th{border:1px solid #333;padding:6px 10px;text-align:left;vertical-align:top}\
th{background:#1f2226}td{min-width:8.5em}small{color:#8a8a8a;display:block;max-width:17em}\
.yes{color:#78cd78}.no{color:#f06054;font-weight:bold}.let{color:#969696}.unread{color:#d8b24a}\
</style>\n<h1>Who answers to what</h1>\n",
    );
    p.push_str(&format!(
        "<p>The living things of this world, and what goes on about them. \
<span class=\"yes\">{yes} answer</span>, <span class=\"let\">{lets} need not</span>, \
<span class=\"no\">{owed} do not yet</span>, <span class=\"unread\">{unread} nobody has looked into</span>.</p>\n\
<p>Green was measured while this page was written, or is held by a test that is named. \
Red is what is still to be wired. Nothing on this page is taken on trust.</p>\n"
    ));
    p.push_str(&format!(
        "<p>{}</p>\n<table>\n<tr><th></th>",
        gaps_told(rows)
    ));
    for m in Matter::ALL {
        p.push_str(&format!("<th>{}<small>{}</small></th>", m.name(), m.asks()));
    }
    p.push_str("</tr>\n");
    for row in rows {
        p.push_str(&format!(
            "<tr><th>{}<small>{}</small></th>",
            row.who, row.made
        ));
        for cell in &row.cells {
            let class = match cell {
                State::Except(_) => "let",
                State::Unread => "unread",
                _ if cell.holds() => "yes",
                _ => "no",
            };
            let (word, more) = cell.told();
            p.push_str(&format!(
                "<td><span class=\"{class}\">{word}</span><small>{}</small></td>",
                more.replace('`', "")
            ));
        }
        p.push_str("</tr>\n");
    }
    p.push_str("</table>\n");
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every test that is named exists; what was measured makes a difference; and
    /// what is owed is told, so that it is seen when it grows.
    #[test]
    fn nothing_is_taken_on_trust() {
        let rows = report();
        let mut pages = String::new();
        let mut folders = vec![
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src"),
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/src"),
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/tests"),
        ];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).expect("a folder").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    folders.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    pages.push_str(&std::fs::read_to_string(path).expect("a page"));
                }
            }
        }
        for row in &rows {
            for (matter, cell) in Matter::ALL.iter().zip(&row.cells) {
                match cell {
                    State::Tested(test) => assert!(
                        pages.contains(&format!("fn {test}()")),
                        "{}, {}: there is no test `{test}`",
                        row.who,
                        matter.name()
                    ),
                    State::Measured(..) => assert!(
                        cell.holds(),
                        "{}, {}: {}",
                        row.who,
                        matter.name(),
                        cell.told().1
                    ),
                    State::Owes(what) => println!("  {}, {}: {what}", row.who, matter.name()),
                    _ => {}
                }
            }
        }
        let [yes, lets, owed, unread] = counts(&rows);
        println!("{yes} answer, {lets} need not, {owed} owed, {unread} not read");
        // (It may only shrink: whoever wires one in lowers this.)
        assert!(owed <= 24, "{owed} owed");
        assert!(page(&rows).contains("</table>"));
    }
}
