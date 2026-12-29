//! A walk across a place, point by point: height, what each agent of wear did,
//! and how the beds lie. `across X Y Z [STEP] [HOW MANY]`
use glam::DVec3;
use tc_worldgen::Planet;
use tc_worldgen::erosion::{Agent, told};
fn main() {
    let v: Vec<f64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let at = DVec3::new(v[0], v[1], v[2]).normalize();
    let (step, many) = (
        v.get(3).copied().unwrap_or(0.6),
        v.get(4).copied().unwrap_or(40.0) as i32,
    );
    let planet = Planet::new(1, 6_371_000.0, 0.0, tc_worldgen::gravity::EARTH);
    planet.rivers();
    let a = at.any_orthonormal_vector();
    for k in 0..many {
        let d = (at + a * (f64::from(k - many / 2) * step / planet.radius)).normalize();
        let t = told(&planet, d, step);
        let b = planet.beds(d, step);
        println!(
            "{:>7.1} m: height {:>9.2} before {:>9.2} layers {:>7.2} rivers {:>6.2} fold {:>9.2} cryst {:.2} slope {:.2} cut {:.2}",
            f64::from(k) * step,
            t.height,
            t.account.before,
            t.account.of(Agent::Layers),
            t.account.of(Agent::Rivers),
            b.fold,
            b.crystalline,
            t.slope,
            planet.cut_back(d, step).value
        );
    }
}
