mod second;

use super::habits::Habit;
use super::life::{Mood, Sea};
use super::*;
use crate::gravity::Pull;

fn all() -> Vec<(String, Genes)> {
    let wild = Stock::ALL.map(|k| (format!("{k:?}"), k.genes()));
    let mixed = Hybrid::ALL.map(|k| (format!("{k:?}"), k.genes()));
    wild.into_iter().chain(mixed).collect()
}

#[test]
fn they_can_do_what_their_bodies_allow() {
    println!(
        "{:14} {:>8} {:>6} {:>6} {:>6} {:>6} {:>5}",
        "", "kg", "all day", "burst", "leaps", "taxis", "gape"
    );
    for (name, g) in all() {
        let a = Able::of(&g);
        let earth = Pull::EARTH.get() as f32;
        println!(
            "{name:14} {:8.3} {:6.2} {:6.2} {:6.2} {:6.2} {:5.2} glides at {:.1}",
            a.mass,
            a.cruise,
            a.burst,
            a.leaps(earth),
            a.taxis(),
            a.gape,
            a.glides(earth).sqrt()
        );
        assert!(
            a.mass > 0.0 && a.burst > a.cruise && a.cruise > 0.02,
            "{name}"
        );
        assert!(a.burst < 14.0, "{name}: nothing swims that fast");
    }
    let able = |s: Stock| Able::of(&s.genes());
    let flies = |s: Stock, pull: Pull| {
        let a = able(s);
        a.taxis().powi(2) > a.glides(pull.get() as f32)
    };
    assert!(flies(Stock::FlyingFish, Pull::EARTH));
    assert!(!flies(Stock::Cod, Pull::EARTH) && !flies(Stock::Puffer, Pull::EARTH));
    // The tarpon is known for it, the puffer is not.
    assert!(able(Stock::Tarpon).burst > 2.0 * able(Stock::Puffer).burst);
    let mass = able(Stock::Dunkleosteus).mass;
    assert!((700.0..3000.0).contains(&mass), "{mass}");
}

#[test]
fn young_ones_are_whole_and_not_beyond_bounds() {
    let all = all();
    for n in 0..160u64 {
        let pick = |k: u64| &all[(k % all.len() as u64) as usize].1;
        let (a, b) = (pick(n * 7 + 1), pick(n * 5 + n / 24));
        let (mut g, of) = Genes::cross(a, b, n);
        assert!(of.iter().all(|o| (0.0..=1.0).contains(&o.1)));
        // Ten generations of large steps.
        for k in 0..10 {
            g = g.drift(1.0, n * 100 + k);
        }
        assert!((0.03..=9.5).contains(&g.long));
        let able = Able::of(&g);
        assert!(able.mass.is_finite() && able.burst.is_finite() && able.burst > 0.01);
        if n % 8 == 0 {
            let fish = Fish::made(g);
            for m in [
                Motion::REST,
                Motion::swims(&g, &able, able.burst, 1.0, 2.0, 3.0),
            ] {
                assert!(
                    fish.bent(&m)
                        .iter()
                        .all(|p| p.is_finite() && p.length() < 6.0 * g.long)
                );
            }
        }
    }
    // The same two and the same lot make the same young.
    let two = |n| Genes::cross(&all[3].1, &all[11].1, n).0.drift(0.5, n);
    assert_eq!(two(4), two(4));
    assert_ne!(two(4), two(5));
}

fn sea(seed: u64, hour: f32) -> Sea {
    let mut sea = Sea::new(seed);
    sea.hour = hour;
    for (n, (_, g)) in all().into_iter().enumerate() {
        if n != Stock::FightingFish as usize {
            sea.add(g, (g.way.shoals as usize).clamp(1, 14));
        }
    }
    sea
}

#[test]
fn nobody_swims_through_another_or_into_stone() {
    let mut sea = sea(3, 6.5);
    let (mut worst, mut under, mut out) = (0.0f32, f32::MIN, f32::MIN);
    let (mut last, mut most) = (0.0f32, 0.0f32);
    let (mut eaten, mut fled, mut struck) = (0, 0, 0.0f32);
    let mut before: Vec<Mood> = sea.fish.iter().map(|f| f.mood).collect();
    for step in 0..60 * 150 {
        sea.lives(super::life::STEP * 1.001);
        for (n, f) in sea.fish.iter().enumerate() {
            assert!(f.at.is_finite() && f.going.is_finite(), "{n}");
            eaten += u32::from(f.mood == Mood::Gone && before[n] != Mood::Gone);
            fled +=
                u32::from(matches!(f.mood, Mood::Flees(_)) && !matches!(before[n], Mood::Flees(_)));
            before[n] = f.mood;
            struck = struck.max(f.struck);
        }
        if step > 240 && step % 10 == 0 {
            // Two that ran into each other are apart again in a sixth of a
            // second.
            let now = sea.overlap();
            worst = worst.max(now.min(last));
            most = most.max(now);
            last = now;
            // Whoever sits in its hole is in the stone, and that is right.
            let out_of_it = |f: &&super::life::Live| f.there() && f.mood != Mood::Acts(Habit::Dens);
            for f in sea.fish.iter().filter(out_of_it) {
                under = under.max(sea.water.ground(f.at.x, f.at.z) - f.at.y);
                out = out.max(f.at.x.hypot(f.at.z) - sea.water.reach);
            }
        }
    }
    println!(
        "deepest in each other {worst:.3} of a length, for a moment {most:.3}, under ground {under:.2} m, out {out:.2} m; eaten {eaten}, fled {fled}, struck by {struck:.1} m/s"
    );
    assert!(worst < 0.15, "{worst}");
    assert!(under < 0.0 && out < 1.0, "{under} {out}");
    assert!(eaten > 0 && fled > 0);
}

#[test]
fn the_heavy_one_shoves_the_light_one() {
    let mut sea = Sea::new(1);
    sea.water.rocks.clear();
    sea.add(Stock::Dunkleosteus.genes(), 1);
    sea.add(Stock::Cod.genes(), 1);
    let at = Vec3::new(0.0, -6.0, 0.0);
    sea.fish[0].at = at;
    sea.fish[1].at = at + Vec3::new(2.1, 0.0, 0.0);
    sea.fish[0].yaw = 0.0;
    sea.fish[1].yaw = 1.57;
    (sea.fish[0].going, sea.fish[1].going) = (Vec3::X * 4.0, Vec3::ZERO);
    let mut fastest = 0.0f32;
    for _ in 0..30 {
        sea.lives(super::life::STEP * 1.001);
        fastest = fastest.max(sea.fish[1].going.x);
    }
    let left = sea.fish[0].going.x;
    println!("the cod goes off at {fastest:.1} m/s, the other goes on at {left:.1}");
    assert!(fastest > 1.5 && left > 2.0);
}

#[test]
fn the_pull_says_how_far_they_fly() {
    let flight = |pull: f32| {
        let mut sea = Sea::new(1);
        sea.water.rocks.clear();
        sea.water.reach = 200.0;
        sea.water.pull = Pull(f64::from(pull));
        sea.add(Stock::FlyingFish.genes(), 1);
        let mut best = (0.0f32, 0.0f32);
        let mut from = None;
        sea.fish[0].at = Vec3::new(-22.0, -1.0, 0.0);
        sea.fish[0].yaw = 0.0;
        for _ in 0..60 * 15 {
            sea.flush(0, Vec3::new(1.0, 0.55, 0.0));
            sea.lives(super::life::STEP * 1.001);
            let f = &sea.fish[0];
            if pull > 9.0
                && pull < 11.0
                && std::env::var("TRACE").is_ok()
                && (sea.now * 60.0) as i32 % 10 == 0
            {
                println!(
                    "{:.2} y {:.3} v {:.2} {:.2} pitch {:.2} {:?}",
                    sea.now,
                    f.at.y,
                    f.going.x.hypot(f.going.z),
                    f.going.y,
                    f.pitch,
                    f.mood
                );
            }
            if f.at.y > 0.02 {
                let start = *from.get_or_insert(f.at);
                best = (best.0.max(f.at.distance(start)), best.1.max(f.at.y));
            } else {
                from = None;
            }
        }
        best
    };
    let earth = crate::gravity::EARTH as f32;
    let (here, light, heavy) = (flight(earth), flight(earth * 0.38), flight(earth * 3.0));
    println!("far and high: here {here:?}, where it is light {light:?}, heavy {heavy:?}");
    assert!(here.0 > 4.0 && here.0 > heavy.0 && light.1 > heavy.1);
}

#[test]
fn the_puffer_blows_itself_up_and_the_same_sea_is_the_same() {
    let mut sea = Sea::new(5);
    sea.add(Stock::Puffer.genes(), 1);
    sea.poke(0, sea.fish[0].at, Vec3::X * 0.5);
    for _ in 0..70 {
        sea.lives(super::life::STEP * 1.001);
    }
    assert!(sea.held(0).puff > 0.9);
    let run = || {
        let mut s = self::sea(9, 20.0);
        for _ in 0..400 {
            s.lives(0.02);
        }
        s.fish.iter().map(|f| f.at).sum::<Vec3>()
    };
    assert_eq!(run(), run());
}

#[test]
fn a_false_fish_comes_nearer_before_it_is_feared() {
    // How near it is when a sardine takes fright.
    let fright = |g: Genes| {
        let mut sea = Sea::new(2);
        sea.water.rocks.clear();
        sea.add(g, 1);
        sea.add(Stock::Sardine.genes(), 1);
        let to = Vec3::new(0.0, -5.0, 0.0);
        for k in 0..400 {
            let far = 9.0 - k as f32 * 0.02;
            sea.fish[1].at = to;
            sea.fish[0].at = to - Vec3::X * far;
            sea.fish[0].going = Vec3::X * 1.2;
            sea.lives(super::life::STEP * 1.001);
            if matches!(sea.fish[1].mood, Mood::Flees(_)) {
                return far;
            }
        }
        0.0
    };
    let g = Hybrid::Falsefin.genes();
    let mut plain = g;
    plain.rare.decoy = 0.0;
    let (false_, plain) = (fright(g), fright(plain));
    println!("feared at {false_:.1} m, and without its false eye at {plain:.1} m");
    assert!(false_ < 0.8 * plain);
}

#[test]
fn each_kills_with_what_it_has() {
    use super::life::Kills;
    let by = |g: Genes| Able::of(&g).kills;
    for (name, g) in all() {
        println!("{name:14} {:?}", by(g));
    }
    assert_eq!(by(Stock::Dunkleosteus.genes()), Kills::Shears);
    assert_eq!(by(Stock::FrilledShark.genes()), Kills::Snags);
    assert_eq!(by(Stock::GiantSquid.genes()), Kills::Grasps);
    assert_eq!(by(Stock::Monkfish.genes()), Kills::Sucks);
    assert_eq!(by(Stock::Tarpon.genes()), Kills::Gulps);
    assert_eq!(by(Stock::Puffer.genes()), Kills::Crushes);
    // Every way that the wild ones have is had by some hybrid, or nearly.
    let mixed: Vec<Kills> = Hybrid::ALL.iter().map(|h| by(h.genes())).collect();
    assert!(Kills::ALL.iter().filter(|k| mixed.contains(k)).count() >= 4);
}

/// Some of one kind and one hungry hunter, until it has had one of them.
/// How long that took, whether it was held, how many got off, and how many
/// halves there were.
fn hunt(hunter: Stock, prey: Stock, many: usize, seed: u64) -> (Option<f32>, f32, u32, usize) {
    let mut sea = Sea::new(seed);
    sea.water.rocks.clear();
    sea.hour = match hunter {
        Stock::Monkfish => 12.0,
        Stock::Dunkleosteus => 19.0,
        _ => 23.0,
    };
    sea.add(hunter.genes(), 1);
    sea.add(prey.genes(), many);
    let mut mid = Vec3::new(0.0, -5.0, 0.0);
    // They stay where they are, though one of them may live elsewhere.
    sea.level = Some(mid.y);
    if hunter == Stock::Monkfish {
        let ground = sea.water.ground(0.0, 0.0);
        sea.fish[0].at = Vec3::new(0.0, ground + 0.1, 0.0);
        mid = Vec3::new(4.0, ground + 1.6, 0.0);
        sea.level = Some(mid.y);
    } else {
        sea.fish[0].at = mid - Vec3::X * 6.0;
    }
    let shift = mid - sea.fish[1].at;
    for f in &mut sea.fish[1..] {
        f.at += shift;
    }
    let (mut held, mut off, mut halves) = (0.0, 0, 0);
    let mut was = vec![Mood::Calm; sea.fish.len()];
    for k in 0..60 * 240 {
        sea.ready(0);
        sea.lives(super::life::STEP * 1.001);
        for (f, was) in sea.fish.iter().zip(&mut was).skip(1) {
            held += if matches!(f.mood, Mood::Held(_)) {
                super::life::STEP
            } else {
                0.0
            };
            off += u32::from(matches!((*was, f.mood), (Mood::Held(_), Mood::Flees(_))));
            *was = f.mood;
        }
        if k % 30 == 0 && std::env::var("TRACE").is_ok() {
            let f = &sea.fish[0];
            let d = sea.other(0).map(|o| sea.fish[o].at.distance(f.at));
            println!(
                "{:.1} {:?} {:?} off {d:?} v {:.2} wind {:.2} jaw {:.2}",
                k as f32 / 60.0,
                f.mood,
                f.stage,
                f.going.length(),
                f.wind,
                sea.held(0).jaw
            );
        }
        halves = halves.max(sea.bits.len());
        if sea.fish[1..].iter().any(|f| f.mood == Mood::Gone) {
            return (Some(k as f32 / 60.0), held, off, halves);
        }
    }
    (None, held, off, halves)
}

#[test]
// Another machine rounds the last digit otherwise, and then every sea goes its
// own way: so what comes of many is asked, and never of one.
fn hunters_get_what_they_are_after() {
    let run = |a, b, many, times: u64| {
        let all: Vec<_> = (1..=times).map(|n| hunt(a, b, many, n)).collect();
        println!("{a:?} after {b:?}: {all:.1?}");
        all
    };
    let had = |r: &[(Option<f32>, f32, u32, usize)]| r.iter().filter(|r| r.0.is_some()).count();
    let cut = run(Stock::Dunkleosteus, Stock::Salmon, 4, 4);
    assert!(
        had(&cut) >= 3 && cut.iter().any(|r| r.3 == 2),
        "it cuts them in two"
    );
    let shark = run(Stock::FrilledShark, Stock::Sardine, 12, 4);
    assert!(had(&shark) >= 2 && shark.iter().all(|r| r.0.is_none() || r.1 > 1.0));
    // It waits, and one in three gets something within the four minutes.
    let monk = run(Stock::Monkfish, Stock::Sardine, 12, 24);
    assert!(had(&monk) >= 3, "they come to its lure");
    let squid = run(Stock::GiantSquid, Stock::Cod, 4, 4);
    assert!(had(&squid) >= 3 && squid.iter().any(|r| r.1 > 2.0));
    let tarpon = run(Stock::Tarpon, Stock::Sardine, 30, 4);
    assert!(
        had(&tarpon) >= 3 && tarpon.iter().all(|r| r.1 < 2.0),
        "gone at once"
    );
}

/// How much they go all one way (1 is all), how far off their middle they
/// are on the whole, in lengths, and how much they go round it.
fn school(sea: &Sea, breed: usize) -> (f32, f32, f32) {
    let own: Vec<_> = sea
        .fish
        .iter()
        .filter(|f| f.breed == breed && f.swims())
        .collect();
    let many = own.len() as f32;
    let mid = own.iter().map(|f| f.at).sum::<Vec3>() / many;
    let way = |f: &&super::life::Live| f.going.normalize_or_zero();
    let one = own.iter().map(way).sum::<Vec3>().length() / many;
    let far = own.iter().map(|f| f.at.distance(mid)).sum::<f32>() / many;
    let round = own.iter().map(|f| {
        let d = f.at - mid;
        Vec3::new(-d.z, 0.0, d.x).normalize_or_zero().dot(way(f))
    });
    (
        one,
        far / sea.breeds[breed].genes.long,
        round.sum::<f32>() / many,
    )
}

#[test]
fn a_school_streams_mills_balls_and_comes_loose() {
    use super::life::Shape;
    let mut seen = Vec::new();
    for (hour, hunted) in [(12.0, false), (0.5, false), (7.0, true)] {
        let mut sea = Sea::new(4);
        sea.water.rocks.clear();
        sea.hour = hour;
        sea.add(Stock::Sardine.genes(), 45);
        if hunted {
            sea.add(Stock::Salmon.genes(), 3);
        }
        for k in 0..60 * 100 {
            for n in 45..sea.fish.len() {
                sea.ready(n);
            }
            sea.lives(super::life::STEP * 1.001);
            if k > 900 && k % 30 == 0 {
                seen.push((hour, sea.schools[0].shape, school(&sea, 0)));
            }
        }
    }
    let mean = |hour: f32, shape: Shape| {
        let all: Vec<_> = seen
            .iter()
            .filter(|s| s.0 == hour && s.1 == shape)
            .map(|s| s.2)
            .collect();
        let many = all.len().max(1) as f32;
        let sum = all
            .iter()
            .fold((0.0, 0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1, a.2 + b.2));
        let out = (sum.0 / many, sum.1 / many, sum.2 / many);
        println!(
            "{shape:?}, {} times: one way {:.2}, {:.1} lengths off the middle, round {:.2}",
            all.len(),
            out.0,
            out.1,
            out.2
        );
        out
    };
    let stream = mean(12.0, Shape::Stream);
    let mill = mean(12.0, Shape::Mill);
    let ball = mean(7.0, Shape::Ball);
    let loose = mean(0.5, Shape::Loose);
    assert!(stream.0 > 0.75, "they go one way");
    assert!(mill.2.abs() > 0.5 && mill.0 < 0.6, "they go round");
    assert!(ball.1 < 0.9 * stream.1, "they draw together");
    assert!(loose.1 > 1.3 * stream.1, "they come loose");
}

#[test]
fn fright_runs_through_a_school() {
    let mut sea = Sea::new(4);
    sea.water.rocks.clear();
    sea.add(Stock::Sardine.genes(), 40);
    for _ in 0..1200 {
        sea.lives(super::life::STEP * 1.001);
    }
    let calm = |s: &Sea| s.fish.iter().map(|f| f.going.length()).sum::<f32>() / 40.0;
    let before = calm(&sea);
    sea.startle(0);
    let mut most = before;
    for _ in 0..90 {
        sea.lives(super::life::STEP * 1.001);
        most = most.max(calm(&sea));
    }
    println!("one started: they went at {before:.2} m/s, and then at {most:.2}");
    assert!(most > 1.3 * before);
}

#[test]
fn what_dies_goes_limp_and_rises_or_sinks() {
    // The cod has air in it, the monkfish has none.
    for (kind, rises) in [
        (Stock::Cod, true),
        (Stock::FrilledShark, false),
        (Stock::GiantSquid, false),
    ] {
        let mut sea = Sea::new(2);
        sea.water.rocks.clear();
        sea.add(kind.genes(), 1);
        sea.fish[0].at = Vec3::new(0.0, -5.0, 0.0);
        sea.dies(0);
        let mut heights = Vec::new();
        for k in 0..60 * 22 {
            sea.lives(super::life::STEP * 1.001);
            if k % 240 == 0 {
                heights.push(sea.fish[0].at.y);
            }
        }
        let f = &sea.fish[0];
        let over = f.roll.rem_euclid(std::f32::consts::TAU);
        println!("{kind:?}: {heights:.1?}, rolled over by {over:.1}");
        assert_eq!(f.mood, Mood::Dead);
        assert!((1.0..5.3).contains(&over));
        assert!(
            if rises { f.at.y > -4.5 } else { f.at.y < -5.3 },
            "{}",
            f.at.y
        );
        assert!(sea.held(0).limp > 0.99);
        for _ in 0..60 * 145 {
            sea.lives(super::life::STEP * 1.001);
        }
        assert!(!matches!(sea.fish[0].mood, Mood::Dying | Mood::Dead));
    }
}

#[test]
fn what_a_squid_has_does_not_slip() {
    let mut sea = Sea::new(3);
    sea.water.rocks.clear();
    sea.hour = 23.0;
    sea.add(Stock::GiantSquid.genes(), 1);
    sea.add(Stock::Cod.genes(), 3);
    let squid = Fish::made(Stock::GiantSquid.genes());
    let mid = sea.fish[1].at;
    sea.level = Some(mid.y);
    sea.fish[0].at = mid - Vec3::X * 7.0;
    let half = 0.5 * Able::of(&Stock::Cod.genes()).thick;
    let (mut held, mut most, mut jumps) = (0, 0.0f32, 0.0f32);
    let mut was = None;
    for _ in 0..60 * 90 {
        sea.ready(0);
        sea.lives(super::life::STEP * 1.001);
        let Some(k) = (1..4).find(|k| sea.fish[*k].mood == Mood::Held(0)) else {
            was = None;
            continue;
        };
        held += 1;
        // Seen from the squid, it goes on in one line and never jumps.
        let s = &sea.fish[0];
        let at = s.turn().inverse() * (sea.fish[k].at - s.at);
        jumps = jumps.max(was.map_or(0.0, |w: Vec3| w.distance(at)));
        was = Some(at);
        // And there is always some of the squid on its skin.
        let bent = squid.bent(&sea.held(0));
        let near = |p: &Vec3| (s.at + s.turn() * *p).distance(sea.fish[k].at);
        let near = bent.iter().map(near).fold(f32::MAX, f32::min);
        if sea.fish[k].taken < 0.05 {
            most = most.max(near - half);
        }
    }
    println!("held for {held} steps, never further off than {most:.2} m, {jumps:.2} m in a step");
    assert!(held > 100 && most < 0.12 && jumps < 0.25);
}

#[test]
fn each_keeps_to_its_own_depths() {
    use super::DEPTHS;
    let mut all = all();
    all.remove(Stock::FightingFish as usize);
    // Not all at once: in such a crowd nobody is where it likes to be.
    for (hour, all) in [12.0, 0.5]
        .into_iter()
        .flat_map(|h| all.chunks(22).map(move |c| (h, c)))
    {
        let mut seen = vec![Vec::new(); all.len()];
        // Four seas: in any one a pair may have settled in the wrong place.
        for seed in 5..9 {
            let mut sea = Sea::new(seed);
            sea.hour = hour;
            for (_, g) in all {
                sea.add(*g, 2);
            }
            for k in 0..60 * 120 {
                sea.lives(super::life::STEP * 1.001);
                for f in sea.fish.iter().filter(|_| k > 1800 && k % 60 == 0) {
                    if matches!(f.mood, Mood::Calm | Mood::Drowsy | Mood::Waits) {
                        seen[f.breed].push(-f.at.y * DEPTHS);
                    }
                }
            }
        }
        for ((name, g), mut seen) in all.iter().zip(seen) {
            seen.sort_by(f32::total_cmp);
            let band = g.way.band(hour).map(|d| d * DEPTHS);
            let within = seen
                .iter()
                .filter(|d| **d > band[0] - 25.0 && **d < band[1] + 25.0);
            let share = within.count() as f32 / seen.len().max(1) as f32;
            println!(
                "{hour:4} {:20} {band:4.0?} seen {:4.0?} within {share:.2}",
                name,
                [0.1, 0.5, 0.9].map(|q| seen.get((q * seen.len() as f32) as usize))
            );
            // Those that dive, or come up for air, are on their way there and
            // back for much of their time.
            let roams = [Habit::Dives, Habit::Breathes]
                .iter()
                .any(|h| g.habits.has(*h));
            let least = if roams { 0.2 } else { 0.4 };
            assert!(share > least || seen.len() < 80, "{name}");
        }
    }
}

/// A squid that has killed a cod and begun to eat it, and others far off.
fn at_table(seed: u64) -> Sea {
    let mut sea = Sea::new(seed);
    sea.water.rocks.clear();
    sea.hour = 23.0;
    sea.level = Some(-5.0);
    sea.add(Stock::GiantSquid.genes(), 1);
    sea.add(Stock::Cod.genes(), 1);
    sea.fish[1].at = Vec3::new(0.0, -5.0, 0.0);
    sea.fish[0].at = Vec3::new(-6.0, -5.0, 0.0);
    for _ in 0..60 * 200 {
        sea.ready(0);
        sea.lives(super::life::STEP * 1.001);
        if sea.fish[1].mood == Mood::Held(0) && sea.fish[1].taken > 0.3 {
            return sea;
        }
    }
    panic!("it never got it");
}

#[test]
fn only_who_is_left_in_peace_eats_it_all() {
    let mut goes_on = at_table(3);
    for _ in 0..60 * 20 {
        goes_on.lives(super::life::STEP * 1.001);
    }
    assert_eq!(goes_on.fish[1].mood, Mood::Gone, "nobody came");
    let mut sea = at_table(3);
    let on = sea.fish[0].at;
    let hard = Vec3::Z * 3.0 * sea.breeds[0].able.mass;
    sea.poke(0, on, hard);
    sea.lives(super::life::STEP * 3.0);
    let left = &sea.fish[1];
    assert_eq!(left.mood, Mood::Dead, "it lets go of it");
    assert!((0.25..0.6).contains(&left.taken), "{}", left.taken);
    // The squid is gone, and others find what it left.
    sea.hour = 12.0;
    sea.add(Stock::Salmon.genes(), 4);
    let at = sea.fish[1].at;
    sea.fish[0].at = at - Vec3::X * 25.0;
    for (n, f) in sea.fish.iter_mut().enumerate().skip(2) {
        f.at = at + Vec3::new(3.0, 0.3, n as f32 - 3.0);
    }
    let mut when = None;
    for k in 0..60 * 120 {
        for n in 2..6 {
            sea.ready(n);
        }
        sea.lives(super::life::STEP * 1.001);
        if when.is_none() && sea.fish[1].mood == Mood::Gone {
            when = Some(k as f32 / 60.0);
        }
    }
    println!("eaten by salmon after {when:?} s");
    assert!(
        when.is_some(),
        "{:?} {}",
        sea.fish[1].mood,
        sea.fish[1].taken
    );
}

#[test]
fn the_strong_eat_first_and_equals_have_it_out() {
    let run = |first: Stock, second: Stock, many: usize| {
        let mut sea = Sea::new(6);
        sea.water.rocks.clear();
        sea.hour = 7.0;
        sea.level = Some(-5.0);
        sea.add(Stock::Opah.genes(), 1);
        sea.fish[0].at = Vec3::new(0.0, -5.0, 0.0);
        sea.dies(0);
        for _ in 0..60 * 9 {
            sea.lives(super::life::STEP * 1.001);
        }
        let a = sea.add(first.genes(), 1);
        sea.add(second.genes(), many);
        for (n, f) in sea.fish.iter_mut().enumerate().skip(1) {
            let side = if f.breed == a { 1.0 } else { -1.0 };
            f.at = Vec3::new(4.0 * side, -4.5, 0.4 * n as f32);
        }
        let (mut strong, mut weak, mut rows) = (0, 0, 0);
        let mut was = vec![false; sea.fish.len()];
        for _ in 0..60 * 60 {
            for n in 1..sea.fish.len() {
                sea.ready(n);
            }
            sea.lives(super::life::STEP * 1.001);
            if sea.fish[0].mood != Mood::Dead {
                continue;
            }
            let dead = sea.fish[0].at;
            for (n, f) in sea.fish.iter().enumerate().skip(1) {
                let at_it = f.at.distance(dead) < 0.75 * sea.breeds[f.breed].genes.long + 0.4;
                let at_it = u32::from(at_it && f.mood == Mood::Feeds);
                *(if f.breed == a { &mut strong } else { &mut weak }) += at_it;
                let row = matches!(f.mood, Mood::Rivals(_));
                rows += u32::from(row && !was[n]);
                was[n] = row;
            }
        }
        println!("{first:?} and {second:?}: at it {strong} and {weak} steps, {rows} quarrels");
        (strong, weak, rows)
    };
    let (strong, weak, _) = run(Stock::Tarpon, Stock::Cod, 1);
    assert!(strong > 2 * weak, "the weaker waits");
    assert!(run(Stock::Salmon, Stock::Cod, 1).2 > 0, "two alike");
}

#[test]
fn a_bite_is_as_strong_as_it_is_reckoned_to_be() {
    for (name, g) in all() {
        let a = Able::of(&g);
        println!(
            "{name:20} {:9.3} kg bites {:8.1} N, holds {:7.0} N",
            a.mass, a.bite, a.holds
        );
    }
    let at = |s: Stock, long: f32| Able::of(&Genes { long, ..s.genes() }).bite;
    let large = at(Stock::Dunkleosteus, 4.1);
    assert!((5000.0..7500.0).contains(&large), "{large}");
    // A burrfish of 180 g: 380 N. This one is a cousin.
    let puffer = Able::of(&Stock::Puffer.genes());
    let of_one = puffer.bite / puffer.mass.powf(2.0 / 3.0);
    assert!((600.0..1500.0).contains(&of_one), "{of_one}");
}

/// One for one: how that ends, after how long, and how many bites or holds
/// it took. 1: the first has won, 2: the other, 0: neither within the time.
fn clash(a: Stock, b: Stock, seed: u64) -> (u8, f32, [f32; 2]) {
    let mut sea = Sea::new(seed);
    sea.water.rocks.clear();
    sea.hour = 20.0;
    sea.level = Some(-5.0);
    sea.add(a.genes(), 1);
    sea.add(b.genes(), 1);
    sea.fish[0].at = Vec3::new(20.0, -5.0, 0.0);
    sea.fish[1].at = Vec3::new(27.0, -5.0, 2.0);
    let (mut worst, mut was) = ([0.0f32; 2], [0.0f32; 2]);
    for k in 0..60 * 240 {
        for n in 0..2 {
            if sea.fish[n].harm < 0.4 {
                sea.ready(n);
            }
        }
        sea.lives(super::life::STEP * 1.001);
        let secs = k as f32 / 60.0;
        if k % 60 == 0 && std::env::var("TRACE").is_ok() {
            for f in &sea.fish {
                print!(
                    "{secs:.0} {:?} {:?} {:.0} harm {:.2} v {:.1} | ",
                    f.mood,
                    f.stage,
                    f.at,
                    f.harm,
                    f.going.length()
                );
            }
            println!();
        }
        for (n, w) in worst.iter_mut().enumerate() {
            let f = &sea.fish[n];
            assert!(f.at.is_finite());
            assert!(f.harm - was[n] < 0.95, "at one blow");
            (*w, was[n]) = (w.max(f.harm), f.harm);
            if matches!(f.mood, Mood::Dying | Mood::Dead | Mood::Gone) {
                return (2 - n as u8, secs, worst);
            }
        }
    }
    (0, 240.0, worst)
}

#[test]
fn two_that_are_a_match_do_not_end_at_one_bite() {
    let run = |a: Stock, b: Stock| {
        let all: Vec<_> = (1..13).map(|n| clash(a, b, n)).collect();
        println!("{a:?} and {b:?}: {all:.1?}");
        all
    };
    let all = run(Stock::Dunkleosteus, Stock::GiantSquid);
    let won = |n: u8| all.iter().filter(|r| r.0 == n).count();
    println!(
        "won by {} and {}, and {} went apart",
        won(1),
        won(2),
        won(0)
    );
    assert!(won(1) >= 3 && won(2) >= 2);
    run(Stock::Dunkleosteus, Stock::FrilledShark);
    run(Stock::Tarpon, Stock::GiantSquid);
}

/// How suddenly those that are in no haste begin or end a turn, in radians
/// for each second twice: the middle one, and the worst in a hundred.
fn jerks() -> [f32; 2] {
    let mut all = Vec::new();
    for (seed, hour) in [(3, 12.0), (4, 12.0), (5, 19.5), (6, 19.5)] {
        let mut sea = sea(seed, hour);
        let mut was = vec![None; sea.fish.len()];
        for k in 0..60 * 60 {
            sea.lives(super::life::STEP * 1.001);
            for (f, was) in sea.fish.iter().zip(&mut was) {
                // What is shorter than a foot may flit.
                let large = sea.breeds[f.breed].genes.long > 0.3;
                let calm = large && matches!(f.mood, Mood::Calm | Mood::Feeds);
                if let (Some(before), true) = (*was, calm && k > 300) {
                    let sudden: f32 = f.turning - before;
                    all.push(sudden.abs() / super::life::STEP);
                }
                *was = calm.then_some(f.turning);
            }
        }
    }
    all.sort_by(f32::total_cmp);
    [0.5, 0.99].map(|q| all[(q * all.len() as f32) as usize])
}

#[test]
fn they_turn_without_a_jerk() {
    let [middle, worst] = jerks();
    println!("turns begin and end at {middle:.2} rad/s², one in a hundred at {worst:.1}");
    // From 11 to 16 in fourteen pairs of seas.
    assert!(worst < 18.0);
}

/// What they cost: run by hand, in release.
#[test]
#[ignore = "a measurement"]
fn what_a_sea_costs() {
    let mut sea = sea(3, 6.5);
    let fish: Vec<Fish> = sea.breeds.iter().map(|b| Fish::made(b.genes)).collect();
    let many = 240;
    let start = std::time::Instant::now();
    for _ in 0..many {
        sea.lives(super::life::STEP * 1.001);
    }
    let lives = start.elapsed().as_secs_f32() / many as f32 * 1e3;
    let start = std::time::Instant::now();
    let mut sum = 0.0;
    for _ in 0..20 {
        for (n, f) in sea.fish.iter().enumerate() {
            sum += fish[f.breed].bent(&sea.held(n))[0].x;
        }
    }
    let shapes = start.elapsed().as_secs_f32() / 20.0 * 1e3;
    println!(
        "{} fish: a step {lives:.2} ms, their shapes {shapes:.2} ms ({sum:.0})",
        sea.fish.len()
    );
}

/// Which of its habits a kind is seen at, by itself with a few of its own, in
/// so many seconds from an hour on, with somebody looking.
fn seen_at(g: Genes, hour: f32, seconds: u32) -> Vec<(Habit, f32)> {
    let mut sea = Sea::new(9);
    sea.hour = hour;
    sea.add(g, (g.way.shoals as usize).clamp(2, 5));
    let mut seen: Vec<(Habit, f32)> = Vec::new();
    for k in 0..60 * seconds {
        let f = &sea.fish[0];
        let top = Vec3::new(f.at.x, f.at.y.min(-0.5), f.at.z);
        sea.eye = Some(top + Vec3::X * (2.0 + 1.5 * g.long));
        sea.lives(super::life::STEP * 1.001);
        for f in &sea.fish {
            assert!(f.at.is_finite() && f.going.length() < 30.0, "{f:?}");
            if let Mood::Acts(h) = f.mood
                && !seen.iter().any(|s| s.0 == h)
            {
                seen.push((h, k as f32 / 60.0));
            }
        }
    }
    seen
}

#[test]
fn each_has_its_own_habits() {
    // Those that belong to a hunt, or go on all the time, are not acts.
    let peace = |h: &Habit| (*h as usize) < Habit::Slashes as usize && *h != Habit::Gapes;
    let (mut asked, mut done) = (0, 0);
    for (name, g) in all() {
        let own: Vec<Habit> = Habit::ALL
            .into_iter()
            .filter(|h| peace(h) && g.habits.has(*h))
            .collect();
        let mut seen = seen_at(g, 11.0, 240);
        let later = [6.5, 23.5].map(|h| seen_at(g, h, 200));
        for s in later.into_iter().flatten() {
            if !seen.iter().any(|t: &(Habit, f32)| t.0 == s.0) {
                seen.push(s);
            }
        }
        let not: Vec<_> = own
            .iter()
            .filter(|h| !seen.iter().any(|s| s.0 == **h))
            .collect();
        asked += own.len();
        done += own.len() - not.len();
        println!("{name:16} {seen:.0?} not seen {not:?}");
        assert!(seen.iter().all(|s| g.habits.has(s.0)), "{name}");
    }
    println!("{done} of {asked}");
    assert!(done as f32 > 0.85 * asked as f32);
}

#[test]
fn each_climate_has_its_own() {
    let lives = |g: &Genes, z: Zone| g.way.lives_under(z.top()) > 0.35;
    let (mut alone, mut nowhere) = (0, Vec::new());
    for zone in Zone::ALL {
        let there: Vec<_> = all().into_iter().filter(|k| lives(&k.1, zone)).collect();
        let names: Vec<_> = there.iter().map(|k| k.0.as_str()).collect();
        println!(
            "{zone:?} at {} degrees, {}: {}\n",
            zone.top(),
            names.len(),
            names.join(" ")
        );
        assert!(there.len() >= 12, "{zone:?}");
    }
    for (name, g) in all() {
        let many = Zone::ALL.iter().filter(|z| lives(&g, **z)).count();
        alone += usize::from(many == 1);
        if many == 0 {
            nowhere.push(name);
        }
    }
    println!("{alone} live in one climate only");
    assert!(nowhere.is_empty(), "{nowhere:?}");
    // The deep is alike everywhere; the ice and the reef are not.
    let own = |s: Stock| Zone::ALL.map(|z| lives(&s.genes(), z));
    assert!(own(Stock::GiantSquid).iter().filter(|z| **z).count() >= 4);
    assert_eq!(own(Stock::PolarCod), [true, false, false, false, false]);
    assert!(own(Stock::Clownfish)[4] && !own(Stock::Clownfish)[2]);
}
