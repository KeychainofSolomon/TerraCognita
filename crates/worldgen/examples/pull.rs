//! What gravity says. Prints every rule of `tc_worldgen::gravity` for a pull:
//!
//!     cargo run --release -p tc-worldgen --example pull            (Earth, Mars, our moon, a heavy world)
//!     cargo run --release -p tc-worldgen --example pull -- 3.72    (one pull, in m/s²)
//!
//! For whoever builds a system that depends on gravity: see what the rules
//! give on a light and on a heavy world before taking them, and what your
//! own rule gives once it is added to `Pull::told`.

use tc_worldgen::gravity::{EARTH, Pull};

fn main() {
    let asked: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let worlds: Vec<(String, f64)> = if asked.is_empty() {
        vec![
            ("Earth".into(), EARTH),
            ("Mars".into(), 3.72),
            ("our moon".into(), 1.62),
            ("twice Earth".into(), 2.0 * EARTH),
        ]
    } else {
        asked.iter().map(|g| (format!("{g} m/s²"), *g)).collect()
    };
    let rows: Vec<Vec<(&str, f64, &str)>> = worlds.iter().map(|w| Pull(w.1).told()).collect();
    print!("{:<40}", "");
    for (name, _) in &worlds {
        print!("{name:>14}");
    }
    println!();
    for (i, (what, _, measure)) in rows[0].iter().enumerate() {
        print!("{what:<40}");
        for row in &rows {
            print!("{:>14.3}", row[i].1);
        }
        println!("  {measure}");
    }
}
