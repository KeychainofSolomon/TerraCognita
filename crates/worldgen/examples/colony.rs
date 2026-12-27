//! A bench for colonies (`tc_worldgen::colony`): say what one member is and how
//! many there are, and it tells what they can be, how large, how much the
//! lowest bear, and what it costs to move them.
//!
//! ```text
//! cargo run --release --example colony -- [--half 0.018] [--strong 30]
//!     [--many 480] [--pull 9.81] [--shape tower --out tower.csv]
//! ```
//!
//! `half` is half of how long one is, in metres; `strong`, how many times its
//! own weight one would walk with at the size of a beetle; `pull` is in m/s².
//! With `shape` and `out` it writes where every member belongs, a line each:
//! x, y, z, and the turn as a quaternion.

use std::time::Instant;
use tc_worldgen::colony::{Colony, Form, Level, Member, Node, Walker};
use tc_worldgen::gravity::{EARTH, Pull};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let told = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        args.get(at + 1).cloned()
    };
    let number = |name: &str, or: f64| match told(name) {
        Some(t) => t
            .parse()
            .unwrap_or_else(|_| panic!("{name}: {t} is no number")),
        None => or,
    };
    let one = Member {
        strong: number("--strong", 30.0) as f32,
        ..Member::beetle(number("--half", 0.018) as f32)
    };
    let many = (number("--many", 480.0) as usize).max(1);
    let holds = one.holds(Pull(number("--pull", EARTH)));
    let places = |form: Form, time: f32| -> Vec<Node> {
        let walker = Walker::new(many, one.half, holds, 0.3 * time, 1.0);
        walker.places(form, many, one.half, holds, time, 0.3 * time)
    };
    println!(
        "One is {:.1} cm long, weighs {:.1} g and bears {holds:.1} times that. {many} weigh {:.2} kg.\n",
        200.0 * one.half,
        1000.0 * one.mass(),
        many as f32 * one.mass(),
    );
    println!(
        "{:<9}{:>7}{:>11}{:>13}{:>12}",
        "shape", "from", "reaches", "lowest bear", "a step"
    );
    for form in Form::ALL {
        let name = format!("{form:?}");
        let Some(least) = form.least(holds) else {
            println!("{name:<9}{:>7}  its members are too weak here", "-");
            continue;
        };
        if least > many {
            println!("{name:<9}{least:>7}  too few");
            continue;
        }
        let mut colony = Colony::default();
        let start = Instant::now();
        for k in 0..60 {
            let to = places(form, k as f32 / 60.0);
            colony.goes(|n| to[n], many, 1.0, (&Level, one.half), 1.0 / 60.0);
        }
        let cost = start.elapsed().as_secs_f64() * 1e6 / 60.0;
        let far = match form {
            Form::Apart => "-".into(),
            _ => format!("{:.2} m", form.reach(many, holds) * one.half),
        };
        let low = places(form, 0.0);
        let foot = low.iter().map(|n| n.at.y).fold(f32::MAX, f32::min) + 1.45 * one.half;
        let bear = low.iter().filter(|n| n.at.y < foot).count();
        let over = (many - bear) as f32 / bear as f32;
        println!("{name:<9}{least:>7}{far:>11}{over:>13.1}{cost:>9.0} µs");
    }
    if let (Some(shape), Some(out)) = (told("--shape"), told("--out")) {
        let form = Form::ALL
            .into_iter()
            .find(|f| format!("{f:?}").eq_ignore_ascii_case(&shape))
            .unwrap_or_else(|| panic!("there is no shape {shape}"));
        let lines: String = places(form, 0.0)
            .iter()
            .map(|n| {
                let ([x, y, z], [a, b, c, d]) = (n.at.to_array(), n.turn.to_array());
                format!("{x:.5},{y:.5},{z:.5},{a:.5},{b:.5},{c:.5},{d:.5}\n")
            })
            .collect();
        std::fs::write(&out, lines).expect("the file can be written");
        println!("\nWrote {many} places to {out}.");
    }
}
