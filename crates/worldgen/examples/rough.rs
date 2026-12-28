//! How rough the ground is round the mouths of caves, and who made it so:
//! `rough [how many]`. Prints the roughest places first.

use glam::DVec3;
use tc_worldgen::Planet;
use tc_worldgen::erosion::{Agent, told};

fn main() {
    let many: usize = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(150);
    let planet = Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    planet.rivers();
    let mut seen = std::collections::HashSet::new();
    let mut all = Vec::new();
    for n in 0..400_000u32 {
        // Here and there over the whole world, and not from one pole down.
        let k = (u64::from(n) * 154_321 % 400_000) as u32;
        let high = 1.0 - 2.0 * (f64::from(k) + 0.5) / 400_000.0;
        let (turn, flat) = (f64::from(k) * 2.39996, (1.0 - high * high).sqrt());
        let up = DVec3::new(flat * turn.cos(), high, flat * turn.sin());
        let id = Planet::cave_square(up);
        if !seen.insert(id) {
            continue;
        }
        let Some(cave) = planet.cave_in(id) else {
            continue;
        };
        for (what, at) in [
            ("mouth", (cave.world(DVec3::ZERO)).normalize()),
            (
                "400 m off",
                ((cave.world(DVec3::ZERO)).normalize() + DVec3::Y * 400.0 / planet.radius)
                    .normalize(),
            ),
        ] {
            let (rough, worst) = roughness(&planet, at, 0.6);
            all.push((rough, worst, what, at, cave.cause));
        }
        if all.len() >= many * 2 {
            break;
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!(
        "bend of the ground from point to point, 0.6 m apart: one in ten is worse than the\n// first number, one in a hundred than the second"
    );
    for (rough, worst, what, at, cause) in all.iter().take(14) {
        let c = planet.makeup(*at, 0.6);
        println!(
            "{rough:.3} {worst:.2} m  {what} ({:.5}, {:.5}, {:.5}) {cause:?} {:.0} C, rain {:.2}",
            at.x, at.y, at.z, c[0], c[1]
        );
        for agent in Agent::ALL {
            let part = share(&planet, *at, 0.6, agent);
            if part > 0.02 {
                println!("      {}: {part:.3}", agent.name());
            }
        }
    }
    let middle = all[all.len() / 2];
    println!("middling place: {:.3} {:.2}", middle.0, middle.1);
}

fn grid(at: DVec3, step: f64, radius: f64) -> impl Iterator<Item = [DVec3; 3]> {
    let a = at.any_orthonormal_vector();
    let b = at.cross(a);
    (0..900).map(move |k| {
        let (x, y) = (
            f64::from(k % 30) * 2.7 - 40.0,
            f64::from(k / 30) * 2.7 - 40.0,
        );
        [-step, 0.0, step].map(|s| (at + (a * (x + s) + b * y) / radius).normalize())
    })
}

fn bends(of: impl Iterator<Item = [f64; 3]>) -> (f64, f64) {
    let mut all: Vec<f64> = of.map(|[a, b, c]| (a + c - 2.0 * b).abs()).collect();
    all.sort_by(f64::total_cmp);
    (all[all.len() * 9 / 10], all[all.len() * 99 / 100])
}

fn roughness(planet: &Planet, at: DVec3, step: f64) -> (f64, f64) {
    bends(grid(at, step, planet.radius).map(|p| p.map(|d| planet.height(d, step).value)))
}

fn share(planet: &Planet, at: DVec3, step: f64, agent: Agent) -> f64 {
    bends(grid(at, step, planet.radius).map(|p| p.map(|d| told(planet, d, step).account.of(agent))))
        .0
}
