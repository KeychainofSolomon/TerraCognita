use super::hall::Hall;
use super::life::{Cave, Mood};
use super::pose::{Node, Pose, Waves};
use super::*;
use crate::colony::{Form, MOST};
use crate::gravity::{EARTH, Pull};

/// A colony of so many in a shape on level ground, where the pull is so many
/// times ours; how large one is, and how many times its own weight it bears.
fn shaped(form: Form, many: usize, pull: f64) -> (Vec<Node>, f32, f32) {
    let g = Kin::Concord.genes().crowd(many, Pull(EARTH * pull));
    let p = Pose::formed(&g, 0.0, 0.0, 0.0, &Waves::default(), 0.0, form);
    (p.motes, g.rare.mote * g.long, g.rare.holds)
}

const PULLS: [f64; 4] = [0.165, 0.38, 1.0, 4.0];

/// How far the one that is furthest from its nearest neighbour is from it,
/// in halves of a member; and into how many pieces the shape falls if two hold on
/// that are no further apart than `reach`.
fn hangs(at: &[Node], size: f32, reach: f32) -> (f32, usize) {
    let far = |a: usize, b: usize| at[a].at.distance(at[b].at) / size;
    let mut worst = 0.0f32;
    let mut seen = vec![false; at.len()];
    let mut pieces = 0;
    for a in 0..at.len() {
        let near = (0..at.len()).filter(|b| *b != a).map(|b| far(a, b));
        worst = worst.max(near.fold(f32::MAX, f32::min));
        if !seen[a] {
            pieces += 1;
            let mut open = vec![a];
            seen[a] = true;
            while let Some(k) = open.pop() {
                for (b, seen) in seen.iter_mut().enumerate() {
                    if !*seen && far(k, b) < reach {
                        *seen = true;
                        open.push(b);
                    }
                }
            }
        }
    }
    (worst, pieces)
}

/// Two hold on to each other as long as they are not further apart than one is
/// long, with its jaws and feelers before it and its legs behind.
const HOLDS: f32 = 2.6;

#[test]
fn a_colony_holds_together_in_every_shape() {
    for pull in PULLS {
        let holds = Kin::Concord
            .genes()
            .crowd(480, Pull(EARTH * pull))
            .rare
            .holds;
        println!("at {pull} of our pull one bears {holds:.1} times its weight");
        for form in Form::ALL.into_iter().filter(|f| *f != Form::Apart) {
            let Some(least) = form.least(holds) else {
                println!("  {form:?}: not here");
                continue;
            };
            let mut said = format!("  {form:?}: from {least} on;");
            for many in [least, least * 3 / 2, least * 4, MOST] {
                let many = many.min(MOST);
                let (at, size, _) = shaped(form, many, pull);
                let (worst, pieces) = hangs(&at, size, HOLDS);
                let far = form.reach(many, holds) * size;
                said += &format!(" {many}: {far:.2} m ({worst:.1})");
                assert_eq!(
                    pieces, 1,
                    "{form:?} of {many} at {pull} falls apart, {worst}"
                );
            }
            println!("{said}");
        }
    }
}

/// How much the most burdened of a tower or an arch bears, in weights of one:
/// what lies above it, shared by all that are as high as it is.
fn burden(at: &[Node], size: f32) -> f32 {
    let mut high: Vec<f32> = at.iter().map(|n| n.at.y / size).collect();
    high.sort_by(f32::total_cmp);
    let low = high[0];
    let foot = high.iter().filter(|y| **y < low + 1.45).count();
    (high.len() - foot) as f32 / foot as f32
}

#[test]
fn nobody_bears_more_than_it_can() {
    for pull in PULLS {
        for form in [
            Form::Tower,
            Form::Bridge,
            Form::Stone,
            Form::Ball,
            Form::Strider,
        ] {
            for many in [40, 150, MOST] {
                let (at, size, holds) = shaped(form, many, pull);
                if !form.can(many, holds) {
                    continue;
                }
                let bears = burden(&at, size);
                println!("{form:?} of {many} at {pull}: {bears:.1} of {holds:.1}");
                assert!(
                    bears < holds * 1.05,
                    "{form:?} of {many} at {pull}: {bears} of {holds}"
                );
            }
        }
    }
}

#[test]
fn how_few_can_make_a_shape() {
    let holds = Kin::Concord.genes().rare.holds;
    // The hollow ones shut only while neighbours need not bend too far.
    let bend = |form: Form, many: usize| {
        let (at, _, _) = shaped(form, many, 1.0);
        let ups = |k: usize| at[k].turn * Vec3::Y;
        // Two abreast, so the next one is two on.
        ups(0).angle_between(ups(2))
    };
    for form in [Form::Wheel, Form::Bridge] {
        let least = form.least(holds).expect("here it can be");
        assert!(bend(form, least) < 0.66, "{form:?}: {}", bend(form, least));
        assert!(bend(form, least * 2 / 3) > bend(form, least));
    }
    assert!(Form::of(1, holds).eq([Form::Apart]));
    assert_eq!(Form::of(MOST, holds).count(), Form::ALL.len());
    // Where all is heavier, less can be made, and nothing larger.
    let heavy = holds / 4.0;
    assert!(Form::of(MOST, heavy).count() < Form::ALL.len());
    for form in [Form::Tower, Form::Bridge, Form::Wheel] {
        let far = |h: f32| form.reach(MOST, h);
        assert!(
            far(holds * 6.0) > far(holds) && far(holds) > far(heavy),
            "{form:?}"
        );
    }
}

#[test]
fn a_smaller_colony_is_a_smaller_beast_of_the_same_members() {
    let whole = Kin::Concord.genes();
    let half = whole.crowd(whole.rare.swarm / 4, Pull::EARTH);
    assert!((half.long / whole.long - 0.5).abs() < 0.01);
    let one = |g: &Genes| g.rare.mote * g.long;
    assert!((one(&half) - one(&whole)).abs() < 1e-5);
    assert!(half.takes_up_to() < whole.takes_up_to());
}

#[test]
fn legs_bear_them_and_wings_carry_them() {
    let mut weak = Vec::new();
    for kin in Kin::ALL {
        let g = kin.genes();
        if let Some(m) = g.stands_up(Pull::EARTH) {
            println!(
                "{kin:?}, {:.1} kg: its legs could bear {m:.1} times as much",
                g.mass()
            );
            if m < 1.5 {
                weak.push(kin);
            }
        }
        if let (Some(v), Some(f)) = (g.stays_up(Pull::EARTH), g.beats(Pull::EARTH)) {
            println!(
                "{kin:?}, {:.2} kg: flies from {v:.1} m/s or by {f:.1} beats",
                g.mass()
            );
            // Small ones beat faster than large ones can.
            if f > 6.0 * g.mass().powf(-0.33) {
                weak.push(kin);
            }
        }
    }
    assert!(weak.is_empty(), "{weak:?}");
}

#[test]
fn who_eats_whom() {
    for kin in Kin::ALL {
        let g = kin.genes();
        println!(
            "{kin:?}: {:?}, up to {:.2} kg",
            diet::role(kin),
            g.takes_up_to()
        );
        for c in g.homes.iter().flatten() {
            let (eats, eaten) = diet::web(kin, *c);
            println!("    {c:?}: takes {eats:?}, taken by {eaten:?}");
        }
    }
    assert_eq!(diet::role(Kin::Concord), diet::Role::Opportunist);
}

#[test]
fn all_are_whole() {
    for kin in Kin::ALL {
        let d = Delver::made(kin.genes());
        let faces = d.beast.triangles.len() / 3;
        println!(
            "{kin:?}: {faces} faces, {:.2} m, {:.1} kg",
            d.genes.long,
            d.genes.mass()
        );
        assert!(faces < 21_000, "{kin:?} has {faces}");
        assert!(d.beast.corners.iter().all(|c| c.at.is_finite()));
        assert_eq!(d.beast.corners.len(), d.glows.len(), "{kin:?}");
        assert!(d.genes.homes[0].is_some(), "{kin:?} lives nowhere");
    }
    for country in Country::ALL {
        let lives = |k: &Kin| k.genes().homes.contains(&Some(country));
        assert!(Kin::ALL.iter().any(lives), "nobody lives in {country:?}");
    }
}

#[test]
fn a_hall_is_shut_and_knows_where_its_rock_is() {
    for country in Country::ALL {
        let hall = Hall::new(country, 3);
        let faces = hall.faces().len() / 3;
        println!("{country:?}: {faces} faces, water at {:.2}", hall.level);
        assert!((8000..240_000).contains(&faces), "{country:?}: {faces}");
        let mut out = 0;
        for k in 0..200 {
            let a = k as f32 * 2.399;
            let y = 1.0 - k as f32 / 100.0;
            let r = (1.0 - y * y).max(0.0).sqrt();
            let way = Vec3::new(r * a.cos(), y, r * a.sin());
            let from = Vec3::new(1.0, 1.6, 0.4);
            match hall.hit(from, way) {
                Some(p) => assert!(hall.off(hall.settled(p)).abs() < 0.12, "{country:?} {p}"),
                None => out += 1,
            }
        }
        let open = if country == Country::Skylight { 30 } else { 2 };
        assert!(out <= open, "{country:?} has {out} holes");
    }
}

#[test]
fn they_live_where_they_can() {
    let mut hunts = 0;
    for country in Country::ALL {
        let mut cave = Cave::new(country, 5);
        let many = cave.bodies.len();
        assert!((1..=50).contains(&many), "{country:?}: {many}");
        let (mut deep, mut seen, mut wet, mut slides) = (0, 0, 0, 0.0f32);
        let mut gone = vec![0.0f32; many];
        for t in 0..3600 {
            let before: Vec<_> = cave.bodies.iter().map(|b| (b.mood, b.mid())).collect();
            cave.step(1.0 / 30.0);
            for (n, b) in cave.bodies.iter().enumerate() {
                assert!(b.mid().is_finite(), "{country:?} {:?}", Kin::ALL[b.kin]);
                if b.mood == Mood::Gone || before[n].0 == Mood::Gone {
                    continue;
                }
                let step = b.mid().distance(before[n].1);
                gone[n] += step;
                if step > 0.35 && t > 60 {
                    println!(
                        "{:?} {:?}>{:?} {step:.2}",
                        Kin::ALL[b.kin],
                        before[n].0,
                        b.mood
                    );
                }
                if t > 60 {
                    slides = slides.max(step * 30.0 / b.genes.way.burst.max(0.5));
                    seen += 1;
                    let d = cave.hall.off(b.mid());
                    if d < -0.02 {
                        deep += 1;
                    }
                    if b.genes.way.goes == Goes::Water && !b.ashore && b.mid().y > cave.hall.level {
                        wet += 1;
                    }
                }
            }
        }
        println!(
            "{country:?}: {many} live, {} caught, {} jammed, {:.2}% in rock, {slides:.1} x burst",
            cave.caught,
            cave.jammed,
            100.0 * deep as f32 / seen as f32
        );
        assert!(
            deep * 100 <= seen,
            "{country:?}: {deep} of {seen} in the rock"
        );
        assert_eq!(wet, 0, "{country:?}: out of the water");
        for (n, b) in cave.bodies.iter().enumerate() {
            let still = matches!(b.genes.way.goes, Goes::Roof) || gone[n] > 0.25 * b.genes.long;
            assert!(
                still,
                "{country:?}: {:?} went {:.2}",
                Kin::ALL[b.kin],
                gone[n]
            );
        }
        hunts += cave.caught;
    }
    assert!(hunts > 10, "{hunts}");
}

#[test]
fn feet_stand_on_rock_and_reach_it() {
    for kin in Kin::ALL {
        let g = kin.genes();
        if matches!(g.way.goes, Goes::Air | Goes::Water) || g.rare.swarm > 0 {
            continue;
        }
        let country = g.homes[0].expect("a home");
        let mut cave = Cave::empty(country, 11);
        let n = cave.comes(Kin::ALL.iter().position(|k| *k == kin).expect("it is one"));
        let (mut worst, mut all, mut off) = (0.0f32, 0, 0);
        for _ in 0..1800 {
            cave.step(1.0 / 30.0);
            if cave.bodies[n].mood == Mood::Leaps {
                continue;
            }
            let held = cave.held(n);
            for (r, c) in cave.bodies[n].legs().zip(held.limbs.iter()) {
                if !r {
                    continue;
                }
                all += 1;
                let d = cave.hall.off(c.at[super::pose::JOINTS - 1]);
                worst = worst.max(d.abs());
                if d > 0.22 * g.long {
                    off += 1;
                }
            }
        }
        println!("{kin:?}: {off} of {all} feet off, at most {worst:.2} m");
        assert!(off * 100 < all.max(1) * 12, "{kin:?}: {off} of {all}");
    }
}

#[test]
fn a_moth_that_clicks_is_caught_less() {
    let run = |clicks: bool| {
        let mut caught = 0;
        for seed in 0..6 {
            let mut cave = Cave::empty(Country::FungusWood, seed);
            let at = |k: Kin| Kin::ALL.iter().position(|o| *o == k).expect("it is one");
            for _ in 0..5 {
                cave.comes(at(Kin::Knellwing));
                let n = cave.comes(at(Kin::Hushwing));
                if !clicks {
                    cave.bodies[n].genes.way.quirk = Quirk::Taps;
                }
            }
            for _ in 0..3000 {
                cave.step(1.0 / 30.0);
            }
            caught += cave.caught;
        }
        caught
    };
    let (with, without) = (run(true), run(false));
    println!("clicking {with}, silent {without}");
    assert!(with * 3 < without * 2, "{with} against {without}");
}

#[test]
fn a_colony_lures_and_is_like_the_rock() {
    let mut cave = Cave::empty(Country::FungusWood, 2);
    let k = Kin::ALL
        .iter()
        .position(|k| *k == Kin::Concord)
        .expect("it is one");
    let n = cave.comes(k);
    cave.counts(n, 200);
    let mut forms = std::collections::HashSet::new();
    let (mut lured, mut split, mut like) = (0, 0, 0.0f32);
    for _ in 0..30_000 {
        cave.step(1.0 / 30.0);
        let b = &cave.bodies[n];
        forms.insert(format!("{:?}", b.form));
        assert!(b.form.can(b.genes.rare.swarm, b.genes.rare.holds));
        split += u32::from(b.other.is_some());
        if b.mood == Mood::Lures {
            lured += 1;
            like = like.max(b.cloak);
        }
    }
    println!(
        "{forms:?}; lured {lured}, split {split}, {} caught, {} of them",
        cave.caught, cave.bodies[n].genes.rare.swarm
    );
    assert!(forms.len() >= 7, "{forms:?}");
    assert!(lured > 0 && split > 0 && like > 0.9 && cave.caught > 0);
    assert!(cave.bodies[n].genes.rare.swarm > 200);
}

#[test]
fn the_same_cave_lives_the_same_way() {
    let run = || {
        let mut c = Cave::new(Country::FungusWood, 9);
        (0..600).for_each(|_| c.step(1.0 / 30.0));
        c.bodies
            .iter()
            .map(|b| b.mid().to_array())
            .collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn the_light_of_a_roof_has_no_edge() {
    let hall = Hall::new(Country::LakeShore, 4);
    // Down from the roof to the lake it grows less, and nowhere jumps.
    let at = |y: f32| hall.starlit(Vec3::new(-6.0, y, 0.0)).0;
    let mut last = at(0.5);
    for k in 1..90 {
        let y = 0.5 + 0.05 * k as f32;
        let now = at(y);
        assert!(
            now > 0.0 && (now / last - 1.0).abs() < 0.35,
            "{last} to {now} at {y}"
        );
        last = now;
    }
}

/// Those that go home walk there over the rock, and into it: none of them
/// through the air, and in the end none is left outside.
#[test]
fn a_colony_goes_home_into_its_holes() {
    let mut cave = Cave::empty(Country::FungusWood, 1);
    let kin = Kin::ALL.iter().position(|k| *k == Kin::Concord);
    let n = cave.comes(kin.expect("it is one"));
    cave.counts(n, 300);
    let nest = cave.hall.nest.as_ref().expect("a wood has porous rock");
    let (home, up) = (nest.at, nest.up);
    let size = cave.bodies[n].genes.rare.mote * cave.bodies[n].genes.long;
    // As if it had come to rest right by it.
    for p in &mut cave.bodies[n].spine {
        *p = home + up * 0.2;
    }
    cave.bodies[n].goes_home(home, 60.0);
    let mut worst = 0.0f32;
    for k in 0..30 * 30 {
        cave.step(1.0 / 30.0);
        if k > 60 {
            let off = |m: &Node| cave.hall.off(m.at);
            let all: Vec<f32> = cave.colony(n).at.iter().map(off).collect();
            worst = worst.max(all.iter().copied().fold(0.0, f32::max));
        }
    }
    let out = cave.colony(n).at.iter();
    let out = out.filter(|m| cave.hall.off(m.at) > 0.0).count();
    println!(
        "farthest off the rock {worst:.3} m, {out} left outside, {:?}",
        cave.bodies[n].mood
    );
    assert!(worst < 3.0 * size, "{worst}");
    assert!(out < 12, "{out}");
}

/// What a grazer bears is what grows where it lives, and no two bear the same.
#[test]
fn a_garden_is_of_its_cave() {
    let cave = Cave::new(Country::FungusWood, 3);
    let sorts = mushroom::of(Country::FungusWood, 3);
    let bears: Vec<_> = cave
        .bodies
        .iter()
        .filter(|b| !b.garden.is_empty())
        .collect();
    assert!(bears.len() >= 3);
    for b in &bears {
        assert!(b.garden.iter().all(|m| sorts.contains(&m.sort)));
    }
    assert!(
        bears
            .windows(2)
            .all(|w| w[0].garden[0].along != w[1].garden[0].along)
    );
    let bad = (0..400).filter(|s| mushroom::poisonous(0, *s)).count();
    println!("poisonous in {bad} of 400 worlds");
    assert!((60..140).contains(&bad));
}

/// What stands on a back stays there as it is, until somebody eats it.
#[test]
fn a_mushroom_goes_only_when_it_is_eaten() {
    let of = |cave: &Cave| -> Vec<std::collections::HashMap<u64, (f32, f32)>> {
        let bodies = cave.bodies.iter();
        let all = bodies.map(|b| b.garden.iter().map(|m| (m.own, (m.size, m.along))));
        all.map(Iterator::collect).collect()
    };
    let (mut eaten, mut new) = (0, 0);
    for seed in 3..6 {
        let mut cave = Cave::new(Country::FungusWood, seed);
        let mut was = of(&cave);
        for _ in 0..300 * 30 {
            cave.step(1.0 / 30.0);
            let now = of(&cave);
            for (a, b) in was.iter().zip(&now) {
                for (own, (size, along)) in a {
                    match b.get(own) {
                        Some(m) => assert!(m.1 == *along && (m.0 - size).abs() < 0.02),
                        None => {
                            assert!(*size < 0.08, "it went at {size}");
                            eaten += 1;
                        }
                    }
                }
                new += b.keys().filter(|k| !a.contains_key(k)).count();
            }
            was = now;
        }
    }
    println!("in five minutes of three caves {eaten} were eaten off a back and {new} took root");
    assert!(eaten > 0 && new > 0);
}

/// A leg whose foot passes below its root does not turn over.
#[test]
fn no_leg_turns_over() {
    let g = Kin::Hoarhusk.genes();
    let l = *g.limbs().next().expect("it has legs").1;
    let mut last: Option<Vec3> = None;
    for k in 0..=60 {
        let z = 0.3 - 0.01 * k as f32;
        let c = pose::leg(
            Vec3::Y * 0.4,
            Vec3::new(0.02, 0.0, z),
            Vec3::Z,
            Vec3::Y,
            &l,
            0.6,
        );
        let knee = (c.at[3] - c.at[0].lerp(c.at[6], 0.5)).normalize_or(Vec3::Y);
        if let Some(was) = last {
            assert!(was.dot(knee) > 0.9, "{k}: {was} {knee}");
        }
        last = Some(knee);
    }
}

/// While they live together no part of one is deep in another, nor a limb in
/// its own trunk.
#[test]
fn no_part_goes_through_another() {
    let mut worst = 0.0f32;
    for country in [Country::FungusWood, Country::HotRoom, Country::IcePocket] {
        let mut cave = Cave::new(country, 2);
        let mut who = (Kin::Trivet, Kin::Trivet);
        let (mut own, mut others, mut trunks, mut all) = (0, 0, 0.0f32, 0);
        for k in 0..60 * 30 {
            cave.step(1.0 / 30.0);
            if k % 15 != 0 || k < 300 {
                continue;
            }
            let live = |n: &usize| {
                let b = &cave.bodies[*n];
                b.mood != Mood::Gone && b.genes.rare.swarm == 0
            };
            let here: Vec<usize> = (0..cave.bodies.len()).filter(live).collect();
            for &n in &here {
                let (g, pose) = (cave.bodies[n].genes, cave.held(n));
                for (r, c) in cave.bodies[n].roots.iter().zip(&pose.limbs) {
                    let l = g.limbs[r.sort].as_ref().expect("a root is of a limb");
                    if !matches!(l.sort, Sort::Walk | Sort::Grasp | Sort::Whip) {
                        continue;
                    }
                    all += 1;
                    let inside = |g: &Genes, spine: &[Node; CUTS]| {
                        c.at[2..]
                            .iter()
                            .any(|p| touch::clears(g, spine, *p, 0.0).is_some())
                    };
                    own += usize::from(inside(&g, &pose.spine));
                    others += here
                        .iter()
                        .filter(|o| **o != n)
                        .filter(|o| inside(&cave.bodies[**o].genes, &cave.bodies[**o].nodes()))
                        .count();
                }
                let a = touch::balls(&g, &pose.spine);
                for &o in here.iter().filter(|o| **o > n) {
                    let o = &cave.bodies[o];
                    if o.whom.is_some() || cave.bodies[n].whom.is_some() {
                        continue;
                    }
                    for (p, r) in a {
                        for (q, s) in touch::balls(&o.genes, &o.nodes()) {
                            let deep = (r + s - p.distance(q)) / (r + s);
                            if deep > trunks {
                                who = (Kin::ALL[cave.bodies[n].kin], Kin::ALL[o.kin]);
                                trunks = deep;
                            }
                        }
                    }
                }
            }
        }
        println!(
            "{country:?}: of {all} limbs {own} in their own trunk, {others} in another's; trunks {trunks:.2} deep, {who:?}"
        );
        assert!(
            own * 200 < all && others * 100 < all,
            "{own} {others} of {all}"
        );
        worst = worst.max(trunks);
    }
    assert!(worst < 0.5, "{worst}");
}

/// On uneven rock, from any shape into any other: whoever is not on the rock
/// has others under or beside it that hold it.
#[test]
fn nobody_hovers() {
    let mut cave = Cave::empty(Country::FungusWood, 1);
    let kin = Kin::ALL.iter().position(|k| *k == Kin::Concord);
    let n = cave.comes(kin.expect("it is one"));
    cave.counts(n, 400);
    let size = cave.bodies[n].genes.rare.mote * cave.bodies[n].genes.long;
    let forms = [
        Form::Tower,
        Form::Carpet,
        Form::Bridge,
        Form::Serpent,
        Form::Strider,
        Form::Ball,
        Form::Ring,
        Form::Wheel,
        Form::Stone,
        Form::Apart,
        Form::Tower,
    ];
    for form in forms {
        let (mut hover, mut worst, mut seen) = (0, 0, 0);
        for k in 0..10 * 30 {
            let b = &mut cave.bodies[n];
            b.form = form;
            b.other = None;
            b.left = 9.0;
            b.mood = if form.stays() {
                Mood::Rests
            } else {
                Mood::Roams
            };
            cave.step(1.0 / 30.0);
            if k % 10 != 0 {
                continue;
            }
            let all = &cave.colony(n).at;
            let high = all.iter().filter(|m| cave.hall.off(m.at) > 2.0 * size);
            let alone = high.filter(|m| {
                let near = all.iter().filter(|o| o.at.distance(m.at) < 3.2 * size);
                near.count() < 2
            });
            let alone = alone.count();
            hover += alone;
            worst = worst.max(alone);
            seen += all.len();
        }
        println!("{form:?}: {hover} of {seen} hovered, {worst} at once at most");
        assert!(hover * 100 < seen, "{form:?}");
    }
}

/// A newt lies on rocks that stand in the water by themselves, comes out onto
/// them, and goes back in.
#[test]
fn hollowmeres_lie_on_lonely_rocks() {
    let kin = Kin::ALL.iter().position(|k| *k == Kin::Hollowmere).unwrap();
    let (mut lay, mut back, mut fled) = (0, 0, 0);
    for seed in 1..5 {
        let mut cave = Cave::empty(Country::LakeShore, seed);
        let isles = cave.hall.isles();
        println!("{} places on lonely rocks", isles.len());
        assert!(!isles.is_empty(), "seed {seed} has no rock to lie on");
        let all: Vec<usize> = (0..4).map(|_| cave.comes(kin)).collect();
        let mut was = [false; 4];
        for t in 0..30 * 240 {
            cave.step(1.0 / 30.0);
            for (k, n) in all.iter().enumerate() {
                let b = &cave.bodies[*n];
                let high = b.mid().y - cave.hall.level;
                if b.ashore && b.speed < 0.02 && high > 0.02 {
                    lay += 1;
                    was[k] = true;
                    let near = isles
                        .iter()
                        .map(|p| p.distance(b.mid()))
                        .fold(f32::MAX, f32::min);
                    fled += usize::from(near > 1.4);
                }
                if was[k] && !b.ashore && high < -0.2 {
                    was[k] = false;
                    back += 1;
                }
                assert!(
                    b.ashore || high < 0.08,
                    "it swims in the air: {high} at {t}"
                );
            }
        }
    }
    println!("lay {lay} moments, went back {back} times, {fled} elsewhere");
    assert!(lay > 3000 && back > 3 && fled * 20 < lay);
}

/// Whoever leaps looks where it leaps, and comes down near what it aimed at.
#[test]
fn skylurks_leap_where_they_look() {
    let kin = |k: Kin| Kin::ALL.iter().position(|o| *o == k).unwrap();
    let (mut leaps, mut worst, mut caught) = (0, 0.0f32, 0);
    for seed in 1..7 {
        let mut cave = Cave::empty(Country::Skylight, seed);
        let own: Vec<usize> = (0..3).map(|_| cave.comes(kin(Kin::Skylurk))).collect();
        for _ in 0..4 {
            cave.comes(kin(Kin::Hoarhusk));
            cave.comes(kin(Kin::Weftwarden));
        }
        let mut was = [false; 3];
        for _ in 0..30 * 150 {
            cave.step(1.0 / 30.0);
            for (k, n) in own.iter().enumerate() {
                let b = &cave.bodies[*n];
                let leaps_now = b.mood == Mood::Leaps;
                if leaps_now && !was[k] {
                    leaps += 1;
                    let way = b.spine[0] - b.spine[CUTS - 1];
                    let flown = b.leaps_to();
                    let off = way.with_y(0.0).angle_between(flown.with_y(0.0));
                    worst = worst.max(off);
                }
                was[k] = leaps_now;
            }
        }
        caught += cave.caught;
    }
    println!(
        "{leaps} leaps, at most {:.0} degrees off its nose, {caught} caught",
        worst.to_degrees()
    );
    assert!(leaps > 5 && worst < 0.45);
}

/// No leg goes through the body it bears, through another leg or into the
/// rock, while they walk about.
#[test]
fn legs_go_through_nothing() {
    let mut bad = Vec::new();
    for (kin, sort) in Kin::ALL.iter().enumerate() {
        let g = sort.genes();
        if g.rare.swarm > 0 || !g.limbs().any(|(_, l)| l.sort == Sort::Walk) {
            continue;
        }
        let (mut seen, mut own, mut rock, mut cross) = (0, 0, 0, 0);
        for (k, home) in g.homes.iter().flatten().enumerate() {
            let mut cave = Cave::empty(*home, 3 + k as u64);
            let all: Vec<usize> = (0..3).map(|_| cave.comes(kin)).collect();
            for t in 0..30 * 24 {
                cave.step(1.0 / 30.0);
                if t % 240 == 100 {
                    // Something frightens them: then they run.
                    let at = cave.bodies[all[0]].mid();
                    cave.knock(at + Vec3::X);
                }
                if t % 12 != 0 || t < 60 {
                    continue;
                }
                for n in &all {
                    if matches!(cave.bodies[*n].mood, Mood::Gone | Mood::Leaps) {
                        continue;
                    }
                    let p = cave.held(*n);
                    let legs: Vec<_> = (cave.bodies[*n].roots.iter().zip(&p.limbs))
                        .filter(|(r, _)| g.limbs[r.sort].is_some_and(|l| l.sort == Sort::Walk))
                        .map(|(r, c)| (g.limbs[r.sort].unwrap(), c.at))
                        .collect();
                    for (i, (l, at)) in legs.iter().enumerate() {
                        let thick = |t: f32| mix(l.thick[0], l.thick[1], t / 6.0) * g.long;
                        // Along the leg, from below its hip.
                        for s in 6..=22 {
                            let t = s as f32 * 0.25;
                            let j = (t as usize).min(5);
                            let q = at[j].lerp(at[j + 1], t - j as f32);
                            seen += 1;
                            own += usize::from(
                                touch::clears(&g, &p.spine, q, 0.7 * thick(t)).is_some()
                                    && t >= 2.0,
                            );
                            rock += usize::from(t < 5.4 && cave.hall.off(q) < 0.4 * thick(t));
                            let hits = legs[i + 1..].iter().any(|(_, o)| {
                                (6..=22).any(|z| {
                                    let z = z as f32 * 0.25;
                                    let j = (z as usize).min(5);
                                    let w = o[j].lerp(o[j + 1], z - j as f32);
                                    w.distance(q) < 0.7 * thick(t)
                                })
                            });
                            cross += usize::from(hits);
                        }
                    }
                }
            }
        }
        let part = |n: usize| 100.0 * n as f32 / seen.max(1) as f32;
        println!(
            "{sort:?}: {:.2}% in its body, {:.2}% in rock, {:.2}% in other legs",
            part(own),
            part(rock),
            part(cross)
        );
        if part(own) > 0.3 || part(rock) > 1.0 || part(cross) > 1.0 {
            bad.push(*sort);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// Nobody goes through anybody: bodies are tubes, and lie beside each other.
#[test]
fn nobody_goes_through_anybody() {
    let (mut near, mut through, mut worst) = (0, 0, 0.0f32);
    for (n, country) in Country::ALL.iter().enumerate() {
        let mut cave = Cave::new(*country, 20 + n as u64);
        if *country == Country::LakeShore {
            let k = Kin::ALL.iter().position(|k| *k == Kin::Hollowmere).unwrap();
            for _ in 0..4 {
                cave.comes(k);
            }
        }
        for t in 0..30 * 90 {
            cave.step(1.0 / 30.0);
            if t < 90 || t % 9 != 0 {
                continue;
            }
            let all: Vec<_> = (cave.bodies.iter().enumerate())
                .filter(|(_, b)| b.mood != Mood::Gone && b.genes.rare.swarm == 0)
                .map(|(k, b)| (k, b.whom, touch::balls(&b.genes, &b.nodes())))
                .collect();
            for (i, (a, x, p)) in all.iter().enumerate() {
                for (b, y, q) in &all[i + 1..] {
                    if p[2].0.distance(q[2].0) > 4.0 || *x == Some(*b) || *y == Some(*a) {
                        continue;
                    }
                    near += 1;
                    if let Some((push, ..)) = touch::press(p, q, [true; 2], None) {
                        let room = p
                            .iter()
                            .chain(q)
                            .skip(1)
                            .map(|b| b.1)
                            .fold(f32::MAX, |m, r| if r > 0.0 { m.min(r) } else { m });
                        let deep = push.length();
                        if deep > 0.5 * room.max(0.02) + 0.02 {
                            through += 1;
                            worst = worst.max(deep);
                        }
                    }
                }
            }
        }
    }
    let part = 100.0 * through as f32 / near.max(1) as f32;
    println!("of {near} that were near, {part:.2}% went into one another, {worst:.2} m at worst");
    assert!(part < 0.5, "{part}");
}
