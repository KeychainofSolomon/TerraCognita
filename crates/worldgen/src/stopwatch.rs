//! Where the time goes when ground is made.
//!
//! Every part of the work that is worth knowing has a name here and counts
//! its own time, while someone asks for it ([`run`]); otherwise a watch costs
//! next to nothing. Parts lie within parts: a part's time holds that of
//! whatever it calls. The panel, the benchmark and `examples/pace.rs` show it.

use std::cell::Cell;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::time::Instant;

macro_rules! parts {
    ($($name:ident $says:literal $deep:literal,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Part { $($name),* }
        /// Each part's name, and how deep it lies within others.
        const PARTS: &[(&str, usize)] = &[$(($says, $deep)),*];
    };
}

parts! {
    Patch "a whole patch of ground" 0,
    Coarse "the coarser ground beneath it" 1,
    Points "its own points" 1,
    Land "the land itself" 2,
    Plates "plates" 3,
    Shapes "mountains, hills, coasts" 3,
    Crests "crests of ranges" 3,
    Wash "rain, creep and fallen trees" 3,
    Rivers "rivers" 3,
    Rock "layers of rock" 3,
    Volcanoes "volcanoes and flows" 2,
    Sand "blown sand, and what lies under it" 2,
    Makeup "climate and make-up" 1,
    Cliffs "pieces of cliff" 1,
    Plants "plants" 1,
    Stand "where plants stand" 2,
    Loose "loose rocks" 2,
    Wood "woods seen from far off" 1,
    Life "life in the sea" 1,
}

static ON: AtomicBool = AtomicBool::new(false);
static SPENT: [AtomicU64; PARTS.len()] = [const { AtomicU64::new(0) }; PARTS.len()];
static TIMES: [AtomicU64; PARTS.len()] = [const { AtomicU64::new(0) }; PARTS.len()];

thread_local! {
    /// What this thread counted since its patch began: time and times. Only
    /// a finished patch is added to the others'. Were every point to count
    /// in one place, many threads would wait for each other there, and the
    /// watch would measure itself.
    static OWN: [Cell<(u64, u64)>; PARTS.len()] = const { [const { Cell::new((0, 0)) }; PARTS.len()] };
}

/// Counts the time from here until it is let go.
pub struct Watch(Part, Instant);

#[inline]
pub fn watch(part: Part) -> Option<Watch> {
    ON.load(Relaxed).then(|| {
        if part == Part::Patch {
            OWN.with(|own| own.iter().for_each(|c| c.set((0, 0))));
        }
        Watch(part, Instant::now())
    })
}

impl Drop for Watch {
    fn drop(&mut self) {
        let took = self.1.elapsed().as_nanos() as u64;
        OWN.with(|own| {
            let (spent, times) = own[self.0 as usize].get();
            own[self.0 as usize].set((spent + took, times + 1));
            if self.0 == Part::Patch {
                for (k, c) in own.iter().enumerate() {
                    let (spent, times) = c.take();
                    SPENT[k].fetch_add(spent, Relaxed);
                    TIMES[k].fetch_add(times, Relaxed);
                }
            }
        });
    }
}

/// Starts to count, from nought, or stops.
pub fn run(on: bool) {
    if on {
        for (s, t) in SPENT.iter().zip(&TIMES) {
            s.store(0, Relaxed);
            t.store(0, Relaxed);
        }
    }
    ON.store(on, Relaxed);
}

/// What was counted, a line to a part: thousandths of a second for each
/// patch, its share of the whole, and how often it was asked for.
pub fn told() -> String {
    let patches = TIMES[Part::Patch as usize].load(Relaxed).max(1) as f64;
    let whole = SPENT[Part::Patch as usize].load(Relaxed).max(1) as f64;
    let mut out = format!(
        "{:44} {:>9} {:>6} {:>9}\n",
        format!("Making {patches:.0} patches of ground"),
        "ms each",
        "share",
        "asked"
    );
    for (k, (says, deep)) in PARTS.iter().enumerate() {
        let (spent, times) = (SPENT[k].load(Relaxed) as f64, TIMES[k].load(Relaxed) as f64);
        if times > 0.0 {
            out += &format!(
                "{:44} {:9.2} {:5.0}% {:9.0}\n",
                format!("{}{says}", "  ".repeat(*deep)),
                spent / patches / 1.0e6,
                100.0 * spent / whole,
                times / patches
            );
        }
    }
    out
}
