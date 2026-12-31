//! Walks: how much the land changes as one goes through it on foot.
//!
//! The yardstick for `docs/research/biome-variety.md`. At places spread over
//! the land of a world a walk of two kilometres is taken, straight on, and
//! every hundred metres all that stands on some forty metres of ground is
//! counted: plants, fungi, crystals, loose rock. Then it is asked how far one
//! stop is from the next, from the one five hundred metres on, and from the
//! walk's other end; how many grounds a walk meets; and how alike two places
//! are that lie in the same kind of country far from each other.
//!
//! "How far" is the share of what stands at two stops that they do not have in
//! common, each kind weighed by the height it stands to, since tall things are
//! what one sees: 0 the same, 1 nothing shared.
//!
//! `cargo run --release -p tc-worldgen --example walks -- [seed] [walks]`
//!
//! The numbers say nothing by themselves: no such count of real land was
//! found to hold them against. They are for before and after.

use glam::DVec3;
use std::collections::{BTreeMap, BTreeSet};
use tc_worldgen::{PatchData, PatchId, Planet, biome, flora};

/// What stands at one stop.
struct Stop {
    /// By kind: how many, and the metres they stand to, all told.
    kinds: BTreeMap<&'static str, (u32, f32)>,
    /// What the ground is called there.
    ground: String,
    /// Running or standing water on it.
    water: bool,
}

impl Stop {
    fn at(planet: &Planet, to: DVec3) -> Self {
        let radius = planet.radius;
        let mut level = 0;
        while flora::cells_across(radius, PatchId::containing(to, level)).is_none_or(|n| n > 16) {
            level += 1;
        }
        let patch = PatchData::generate(planet, PatchId::containing(to, level));
        let mut kinds: BTreeMap<&'static str, (u32, f32)> = BTreeMap::new();
        for plant in patch.plants.iter().filter(|p| !p.far) {
            let kind = &flora::KINDS[usize::from(plant.shape) / flora::VARIANTS];
            let of = kinds.entry(kind.name).or_default();
            of.0 += 1;
            of.1 += plant.height;
        }
        let ground = planet.unwatered(to, 60.0);
        let high = ground.value as f32;
        let made = planet.ground_makeup(to, 60.0);
        let climate = biome::Climate {
            warmth: made[0] - high.max(0.0) * planet.pull().cools() as f32,
            rain: made[1],
            strange: made[2],
            crystal: made[3],
            pocket: made[4],
            kind: made[5],
        };
        let lean = ground.slope.length() / radius;
        let steep = (1.0 - 1.0 / (1.0 + lean * lean).sqrt()) as f32;
        Self {
            kinds,
            ground: biome::name(
                biome::zone(climate.warmth),
                biome::cover(climate, high, steep),
                high,
            ),
            water: patch.points.iter().any(|p| p.river[0] > 0.0),
        }
    }

    /// The share that two stops do not have in common, by height or by number.
    fn far_from(&self, other: &Self, by_height: bool) -> f64 {
        let of = |v: &(u32, f32)| {
            if by_height {
                f64::from(v.1)
            } else {
                f64::from(v.0)
            }
        };
        let all = |s: &Self| s.kinds.values().map(of).sum::<f64>();
        let (a, b) = (all(self), all(other));
        if a + b == 0.0 {
            return 0.0;
        }
        let shared: f64 = (self.kinds.iter())
            .filter_map(|(name, v)| other.kinds.get(name).map(|w| of(v).min(of(w))))
            .sum();
        1.0 - 2.0 * shared / (a + b)
    }

    /// What one would say stands here: the tree of which there is most, what
    /// else there is most of, and whether there is water.
    fn told(&self) -> String {
        let most = |trees: bool| {
            (self.kinds.iter())
                .filter(|k| is_tree(k.0) == trees)
                .max_by(|a, b| a.1.1.total_cmp(&b.1.1))
                .map(|k| *k.0)
        };
        let names: Vec<&str> = [most(true), most(false)].into_iter().flatten().collect();
        format!(
            "{}{}",
            names.join(" over "),
            if self.water { ", by water" } else { "" }
        )
    }
}

fn is_tree(name: &str) -> bool {
    (flora::KINDS.iter())
        .any(|k| k.name == name && matches!(k.on, flora::Stand::Trees | flora::Stand::Shore))
}

fn middle(mut all: Vec<f64>) -> f64 {
    if all.is_empty() {
        return f64::NAN;
    }
    all.sort_by(f64::total_cmp);
    all[all.len() / 2]
}

fn main() {
    let mut given = std::env::args().skip(1);
    let seed: u64 = given.next().and_then(|a| a.parse().ok()).unwrap_or(1);
    let walks: usize = given.next().and_then(|a| a.parse().ok()).unwrap_or(36);
    tc_worldgen::rivers::keep_in(std::env::temp_dir().join("terracognita-rivers"));
    let planet = Planet::new(seed, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    planet.rivers();
    let radius = planet.radius;

    // Places spread evenly over the globe; those on land are walked.
    let mut land = Vec::new();
    for k in 0..4000u32 {
        let y = 1.0 - 2.0 * (f64::from(k) + 0.5) / 4000.0;
        let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
        let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
        if planet.unwatered(to, 400.0).value > 5.0 {
            land.push((k, to));
        }
    }
    let every = (land.len() / walks).max(1);
    const STOPS: usize = 21;
    const STEP: f64 = 100.0;

    let (mut next, mut half, mut whole) = (Vec::new(), Vec::new(), Vec::new());
    let mut by_number = Vec::new();
    let (mut grounds, mut tellings, mut wet, mut kinds_met) = (0, 0, 0, 0);
    let mut of_a_country: BTreeMap<String, Vec<Stop>> = BTreeMap::new();
    // Of each kind: on how many walks it is what there is most of at some stop,
    // and the metres it stands to on all walks together.
    let mut leads: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut bulk: BTreeMap<&'static str, f64> = BTreeMap::new();
    let mut walked = 0;
    for (k, from) in land.iter().step_by(every).take(walks) {
        let (e, n) = from.any_orthonormal_pair();
        let turn = 2.399_963 * f64::from(*k);
        let way = e * turn.cos() + n * turn.sin();
        let stops: Vec<Stop> = (0..STOPS)
            .map(|i| {
                let to = (*from + way * (i as f64 * STEP / radius)).normalize();
                Stop::at(&planet, to)
            })
            .collect();
        walked += 1;
        let apart = |lag: usize, by_height: bool| -> Vec<f64> {
            (0..STOPS - lag)
                .map(|i| stops[i].far_from(&stops[i + lag], by_height))
                .collect()
        };
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
        let (a, b, c) = (
            mean(&apart(1, true)),
            mean(&apart(5, true)),
            mean(&apart(20, true)),
        );
        next.push(a);
        half.push(b);
        whole.push(c);
        by_number.push(mean(&apart(1, false)));
        let names: BTreeSet<&str> = stops.iter().map(|s| s.ground.as_str()).collect();
        let told: BTreeSet<String> = stops.iter().map(Stop::told).collect();
        let met: BTreeSet<&str> = stops.iter().flat_map(|s| s.kinds.keys().copied()).collect();
        let mut led: BTreeSet<&'static str> = BTreeSet::new();
        for stop in &stops {
            if let Some(k) = (stop.kinds.iter()).max_by(|a, b| a.1.1.total_cmp(&b.1.1)) {
                led.insert(*k.0);
            }
            for (name, v) in &stop.kinds {
                *bulk.entry(*name).or_default() += f64::from(v.1);
            }
        }
        for name in led {
            *leads.entry(name).or_default() += 1;
        }
        grounds += names.len();
        tellings += told.len();
        kinds_met += met.len();
        wet += stops.iter().filter(|s| s.water).count();
        println!(
            "{:<28} next {a:.2}, 500 m {b:.2}, end {c:.2}; {} grounds, {} tellings, {} kinds: {}",
            stops[0].ground,
            names.len(),
            told.len(),
            met.len(),
            told.iter().take(4).cloned().collect::<Vec<_>>().join(" | ")
        );
        for (i, stop) in stops.into_iter().enumerate() {
            // (Two of each walk, far enough apart not to be one spot.)
            if i == 0 || i == 20 {
                of_a_country
                    .entry(stop.ground.clone())
                    .or_default()
                    .push(stop);
            }
        }
    }

    // Two places of one kind of country, on different walks.
    let mut alike = Vec::new();
    for stops in of_a_country.values() {
        for i in 0..stops.len() {
            for j in i + 2..stops.len() {
                alike.push(stops[i].far_from(&stops[j], true));
            }
        }
    }
    let per = |n: usize| n as f64 / walked as f64;
    let mut leading: Vec<_> = leads.into_iter().collect();
    leading.sort_by_key(|l| std::cmp::Reverse(l.1));
    let mut heavy: Vec<_> = bulk.into_iter().collect();
    heavy.sort_by(|a, b| b.1.total_cmp(&a.1));
    let all: f64 = heavy.iter().map(|h| h.1).sum();
    let (mut sum, mut few) = (0.0, 0);
    for h in &heavy {
        if sum < 0.8 * all {
            sum += h.1;
            few += 1;
        }
    }
    println!();
    println!("World {seed}: {walked} walks of 2 km, a stop every 100 m.");
    println!(
        "How far one stop is from another (0 the same, 1 nothing shared), at a middling walk:"
    );
    println!(
        "  from the next, 100 m on: {:.2} (by number alone {:.2})",
        middle(next.clone()),
        middle(by_number)
    );
    println!("  from the one 500 m on:   {:.2}", middle(half));
    println!("  from the walk's end:     {:.2}", middle(whole));
    println!(
        "  from a place of the same kind of country elsewhere: {:.2} ({} pairs)",
        middle(alike.clone()),
        alike.len()
    );
    println!(
        "Of {} kinds met, {few} make up four fifths of all that stands. What there is most of at some stop, on how many walks:",
        heavy.len()
    );
    println!(
        "  {}",
        (leading.iter().take(12))
            .map(|l| format!("{} {}", l.0, l.1))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let dull = next.iter().filter(|v| **v < 0.15).count();
    println!("Walks on which the next stop is all but the same (under 0.15): {dull} of {walked}");
    println!(
        "On a walk: {:.1} grounds by name, {:.1} tellings (the two tallest kinds, and water), {:.1} kinds; {:.1} of 21 stops by water",
        per(grounds),
        per(tellings),
        per(kinds_met),
        per(wet)
    );
}
