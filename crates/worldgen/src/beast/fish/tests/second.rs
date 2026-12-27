//! What the children of two hybrids do that neither parent does, and whether
//! it does to others what it is there for.

use super::super::habits::Habit;
use super::super::life::{Mood, STEP, Sea, Shape, Stage, Stuff};
use super::super::{Genes, Hybrid, Stock};
use glam::Vec3;

const NEW: [(Hybrid, Habit); 10] = [
    (Hybrid::Choirling, Habit::Masses),
    (Hybrid::Blightbell, Habit::Blights),
    (Hybrid::Hearthshield, Habit::Shelters),
    (Hybrid::Novaveil, Habit::Dazzles),
    (Hybrid::Sunderling, Habit::Sheds),
    (Hybrid::Bellringer, Habit::Nets),
    (Hybrid::Hoarmaw, Habit::Chills),
    (Hybrid::Almsfin, Habit::Mends),
    (Hybrid::Steeplejaw, Habit::Feigns),
    (Hybrid::Gantlet, Habit::Drives),
];

/// A sea with a hunter that is hungry, and what it is set on.
fn set_on(seed: u64, hunter: Genes, prey: Genes, many: usize) -> Sea {
    let mut sea = Sea::new(seed);
    sea.water.rocks.clear();
    // When it is most awake.
    let hours = hunter.way.hours;
    let drowsy = |h: &f32| hours.drowsy(*h, 0.5);
    let day = [12.0, 0.0, 6.5, 19.0, 15.0, 9.0];
    let best = day
        .into_iter()
        .min_by(|a, b| drowsy(a).total_cmp(&drowsy(b)));
    sea.hour = best.expect("a day has hours");
    sea.add(hunter, 1);
    sea.add(prey, many);
    sea.sets_on();
    sea
}

/// The same without the habit.
fn without(g: Genes, habit: Habit) -> Genes {
    Genes {
        habits: g.habits.and(&[(habit, 0.0)]),
        ..g
    }
}

fn step(sea: &mut Sea) {
    sea.lives(STEP * 1.001);
}

#[test]
fn neither_parent_has_it() {
    for (child, habit) in NEW {
        let [a, b] = child.parents().expect("it has two").map(Hybrid::genes);
        assert!(!a.habits.has(habit) && !b.habits.has(habit), "{child:?}");
        assert!(child.genes().habits.has(habit), "{child:?}");
    }
}

/// In how many of so many hunts one is caught within so long.
fn caught(hunter: Genes, prey: Genes, many: usize, seconds: u32) -> usize {
    let hunts = 12;
    (1..=hunts)
        .filter(|seed| {
            let mut sea = set_on(*seed, hunter, prey, many);
            (0..60 * seconds).any(|_| {
                step(&mut sea);
                let lost =
                    |m: Mood| matches!(m, Mood::Held(_) | Mood::Dying | Mood::Dead | Mood::Gone);
                sea.fish[1..].iter().any(|f| lost(f.mood))
            })
        })
        .count()
}

#[test]
fn a_shoal_looms_and_hunters_leave_it() {
    let g = Hybrid::Choirling.genes();
    let mut sea = Sea::new(4);
    sea.hour = 12.0;
    sea.add(g, 34);
    let mut wide = 0.0f32;
    let mut giant = 0;
    for k in 0..60 * 70 {
        step(&mut sea);
        if sea.schools[0].shape == Shape::Giant {
            giant += 1;
            if giant == 60 * 20 {
                let mid = sea.schools[0].mid;
                let far = sea.fish.iter().map(|f| f.at.distance(mid));
                wide = far.fold(0.0, f32::max);
                println!("after {} s, {wide:.2} m from its middle at most", k / 60);
            }
        }
    }
    assert!(giant > 60 * 20 && wide < 1.3, "{giant} {wide}");
    let hunter = Stock::Barracuda.genes();
    let with = caught(hunter, g, 30, 40);
    let bare = caught(hunter, without(g, Habit::Masses), 30, 40);
    println!("caught out of a shoal in 12 hunts: {with}, and {bare} if they do not mass");
    assert!(with < bare);
}

#[test]
fn poisoned_ink_stops_who_follows() {
    let g = Hybrid::Blightbell.genes();
    let hunter = Stock::GreatWhite.genes();
    let stunned = |g: Genes| {
        let mut all = 0;
        for seed in 1..=8 {
            let mut sea = set_on(seed, hunter, g, 1);
            for _ in 0..60 * 30 {
                step(&mut sea);
                all += u32::from(sea.fish[0].mood == Mood::Stunned);
            }
        }
        all as f32 / 60.0
    };
    let (with, bare) = (stunned(g), stunned(without(g, Habit::Blights)));
    println!("the hunter is out of it for {with:.1} s in 240, without poison {bare:.1}");
    assert!(with > bare + 2.0);
}

#[test]
fn fewer_of_the_small_are_eaten_by_a_shield() {
    let lost = |m: Mood| matches!(m, Mood::Held(_) | Mood::Dying | Mood::Dead | Mood::Gone);
    // How many are eaten in so many minutes, and how many of them under it.
    let eaten = |roof: Genes, hunter: Stock| {
        let (mut all, mut under) = (0, 0);
        for seed in 1..=60 {
            let mut sea = set_on(seed, hunter.genes(), Stock::Herring.genes(), 8);
            sea.add(roof, 1);
            let last = sea.fish.len() - 1;
            let mid = sea.fish[1..last].iter().map(|f| f.at).sum::<Vec3>() / 8.0;
            sea.fish[last].at = mid + Vec3::new(1.5, 0.2, 1.0);
            let mut was = vec![false; last];
            for _ in 0..60 * 60 {
                step(&mut sea);
                let at = sea.fish[last].at;
                for (f, was) in sea.fish[1..last].iter().zip(&mut was) {
                    let now = lost(f.mood);
                    if now && !*was {
                        all += 1;
                        under += u32::from(f.at.distance(at) < 1.0 && f.at.y < at.y);
                    }
                    *was = now;
                }
            }
        }
        (all, under)
    };
    let g = Hybrid::Hearthshield.genes();
    let (mut with, mut bare, mut below) = (0, 0, 0);
    for hunter in [Stock::Cod, Stock::Salmon, Stock::Barracuda] {
        let (some, under) = eaten(g, hunter);
        with += some;
        below += under;
        bare += eaten(without(g, Habit::Shelters), hunter).0;
    }
    println!(
        "by a shield {with} are eaten, {below} of them under it; by one that does not care, {bare}"
    );
    assert!((with as f32) < 0.85 * bare as f32 && below * 10 <= with);
}

#[test]
fn a_flash_and_it_is_gone() {
    let g = Hybrid::Novaveil.genes();
    let hunter = Stock::GreatWhite.genes();
    let mut flashed = 0;
    for seed in 1..=8 {
        let mut sea = set_on(seed, hunter, g, 1);
        let mut seen = false;
        for _ in 0..60 * 30 {
            step(&mut sea);
            seen |= sea.flash(1) > 0.5 && sea.fish[0].mood == Mood::Stunned;
        }
        flashed += u32::from(seen);
    }
    let with = caught(hunter, g, 1, 40);
    let bare = caught(hunter, without(g, Habit::Dazzles), 1, 40);
    println!("dazzled in {flashed} of 8; caught {with} of 12 times, and {bare} without light");
    assert!(flashed >= 4 && with < bare);
}

#[test]
fn it_leaves_its_tail_and_that_grows_again() {
    let g = Hybrid::Sunderling.genes();
    let mut left = 0;
    for seed in 1..=8 {
        let mut sea = set_on(seed, Stock::GreatWhite.genes(), g, 1);
        for _ in 0..60 * 60 {
            step(&mut sea);
            if let Some(cut) = sea.stub(1) {
                left += 1;
                assert!(cut < 0.7 && sea.bits.len() == 1 && sea.fish[1].swims());
                // Nobody hunts it now: it has all the time it needs.
                sea.fish[0].mood = Mood::Gone;
                let held = sea.held(1);
                assert!(held.part == 1 && (held.cut - cut).abs() < 1e-4);
                let mut last = cut;
                for _ in 0..60 * 85 {
                    sea.fish[0].mood = Mood::Dead;
                    step(&mut sea);
                    let now = sea.stub(1).unwrap_or(1.0);
                    assert!(now >= last - 1e-4);
                    last = now;
                }
                assert_eq!(sea.held(1).part, 0);
                break;
            }
        }
    }
    println!("it left its tail behind in {left} of 8 hunts");
    assert!(left >= 4);
}

#[test]
fn bubbles_shut_a_shoal_in() {
    let g = Hybrid::Bellringer.genes();
    let (mut rings, mut most) = (0, 0);
    let mut wide = |g: Genes| {
        let mut all = Vec::new();
        for seed in 1..=6 {
            let mut sea = set_on(seed, g, Stock::Herring.genes(), 14);
            for _ in 0..60 * 30 {
                step(&mut sea);
                let net = sea.puffs.iter().filter(|p| p.what == Stuff::Net).count();
                if net > 20 {
                    let mid = sea.schools[1].mid;
                    let far = sea.fish[1..].iter().filter(|f| f.swims());
                    let far = far.map(|f| f.at.distance(mid));
                    all.push(far.fold(0.0, f32::max));
                }
                most = most.max(net);
            }
            rings += u32::from(!all.is_empty());
        }
        all
    };
    let with = wide(g);
    let mean = with.iter().sum::<f32>() / with.len().max(1) as f32;
    println!("a net in {rings} of 6 hunts, of {most} bubbles; the shoal is {mean:.2} m wide in it");
    assert!(rings >= 4 && most > 25);
}

#[test]
fn it_goes_numb_near_the_ice() {
    let speed = |g: Genes, prey: Stock| {
        let mut sea = Sea::new(2);
        sea.water.rocks.clear();
        sea.hour = 12.0;
        sea.add(without(g, Habit::Hovers), 1);
        sea.add(prey.genes(), 1);
        let mut all = 0.0;
        for _ in 0..60 * 20 {
            let at = sea.fish[1].at;
            // It is always beside it.
            sea.fish[0].at = at + Vec3::new(0.0, 0.0, 1.8);
            sea.fish[0].mood = Mood::Calm;
            step(&mut sea);
            all += sea.fish[1].going.length();
        }
        all / 1200.0
    };
    let g = Hybrid::Hoarmaw.genes();
    let bare = without(g, Habit::Chills);
    let tuna = speed(g, Stock::BluefinTuna) / speed(bare, Stock::BluefinTuna);
    let own = speed(g, Stock::GreenlandShark) / speed(bare, Stock::GreenlandShark);
    println!("beside it a tunny goes at {tuna:.2} of its pace, a shark of the ice at {own:.2}");
    assert!(tuna < 0.75 && own > 0.9);
}

#[test]
fn who_is_hurt_is_mended_and_it_is_spared() {
    let harm = |nurse: bool| {
        let mut sea = Sea::new(6);
        sea.hour = 12.0;
        sea.add(Stock::Cod.genes(), 1);
        if nurse {
            sea.add(Hybrid::Almsfin.genes(), 3);
            for k in 1..4 {
                sea.fish[k].at = sea.fish[0].at + Vec3::new(2.0, 0.3 * k as f32, 1.0);
            }
        }
        sea.fish[0].harm = 0.6;
        for _ in 0..60 * 25 {
            step(&mut sea);
        }
        sea.fish[0].harm
    };
    let (with, bare) = (harm(true), harm(false));
    println!("after 25 s its wound is {with:.2} of a death, and by itself {bare:.2}");
    assert!(with < 0.5 * bare);
    assert_eq!(
        caught(Stock::Barracuda.genes(), Hybrid::Almsfin.genes(), 3, 30),
        0
    );
}

#[test]
fn weed_that_bites() {
    let lives = |g: Genes| {
        let (mut stood, mut near, mut had) = (0, 0, 0);
        for seed in 1..=6 {
            let mut sea = Sea::new(seed);
            sea.hour = 12.0;
            sea.add(g, 1);
            sea.add(Stock::Herring.genes(), 14);
            let mid = sea.fish[0].at;
            for (k, f) in sea.fish[1..].iter_mut().enumerate() {
                f.at.x = mid.x + 4.0 + 0.25 * (k % 4) as f32;
                f.at.z = mid.z + 0.3 * (k / 4) as f32;
            }
            let mut holds = false;
            for _ in 0..60 * 120 {
                step(&mut sea);
                let f = &sea.fish[0];
                let feigns = f.mood == Mood::Acts(Habit::Feigns);
                stood += u32::from(feigns && f.nose().y > 0.9);
                let by = |o: &&super::super::life::Live| o.at.distance(f.at) < 2.5;
                near += sea.fish[1..].iter().filter(by).count();
                let now = sea.fish.iter().any(|o| o.mood == Mood::Held(0));
                had += u32::from(now && !holds);
                holds = now;
            }
        }
        (stood / 60, near as f32 / (6.0 * 7200.0), had)
    };
    let g = Hybrid::Steeplejaw.genes();
    let ((stood, near, had), (_, off, bare)) = (lives(g), lives(without(g, Habit::Feigns)));
    println!(
        "it stood for {stood} s of 720; {near:.2} are within reach of it and it had {had}; else {off:.2} and {bare}"
    );
    assert!(stood > 90 && near > 1.5 * off && had > bare + 2);
}

#[test]
fn one_drives_and_the_others_wait() {
    let sides = |g: Genes| {
        let (mut across, mut all) = (0, 0);
        for seed in 1..=6 {
            let mut sea = Sea::new(seed);
            sea.water.rocks.clear();
            sea.hour = 12.0;
            sea.add(g, 4);
            sea.add(Stock::Herring.genes(), 16);
            let mid = sea.fish[4..].iter().map(|f| f.at).sum::<Vec3>() / 16.0;
            for k in 0..4 {
                sea.fish[k].at = mid + Vec3::new(4.0, 0.0, 0.7 * k as f32);
            }
            let mut was = [Stage::Stalks; 4];
            for _ in 0..60 * 60 {
                step(&mut sea);
                let mid = sea.schools[1].mid;
                let to = |k: usize| (sea.fish[k].at - mid).normalize_or(Vec3::X);
                let hunts = |k: usize| matches!(sea.fish[k].mood, Mood::Hunts(_));
                for (k, was) in was.iter_mut().enumerate() {
                    let now = sea.fish[k].stage;
                    if hunts(k) && now == Stage::Strikes && *was != Stage::Strikes {
                        all += 1;
                        let far = |o: &usize| *o != k && hunts(*o) && to(*o).dot(to(k)) < -0.3;
                        across += u32::from((0..4).any(|o| far(&o)));
                    }
                    *was = now;
                }
            }
        }
        (across as f32 / all.max(1) as f32, all)
    };
    let g = Hybrid::Gantlet.genes();
    let ((with, n), (bare, m)) = (sides(g), sides(without(g, Habit::Drives)));
    println!("of {n} strikes {with:.2} came with one behind them, else {bare:.2} of {m}");
    assert!(n > 20 && with > 1.5 * bare && with > 0.4);
}
