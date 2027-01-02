//! Tools for those who build this: finding things in a world, and looking
//! at them. See `docs/dev-tools.md`.
//!
//!   cargo run --release -p terracognita --example dev -- find eruptions
//!   cargo run --release -p terracognita --example dev -- map 3 --hours 12
//!   cargo run --release -p terracognita --example dev -- look 3 --night

use glam::DVec3;
use tc_render::{Asked, BackendChoice, OffscreenTarget, RETRO};
use tc_worldgen::Planet;
use tc_worldgen::flows::Coming;
use terracognita::{camera, config, headless, planet};

const YEAR: f64 = 31_557_600.0;
const USAGE: &str = "\
dev find eruptions [N] [--runny] [--land]   the eruptions to come, soonest first
dev find volcanoes [N]                      the volcanoes, by their number
dev find fires [N] [--places K]             what lit the world's fires: a count by cause over K places (20000), and the N latest
                                            (20) with where, what lit them, how long ago, how far they ran, and whether they burn now
dev buildings [--tall M] [--out FILE.png]   every ready building of the lab, from two sides
dev building FILE|N [--turns A,B,..] [--out FILE.png] [--text]
                                            one building from its text (or ready building N), from four
                                            sides; --text prints its text to start a file from
dev sprung [N] [--seed S] [--out FILE.png]  N buildings put together by chance, from seed S on
dev rocks [--turn DEG] [--out FILE.png]     every loose rock of the world: a row for each kind of rock, its boulders and then its stones
dev styles [--family NAME] [--only STYLE] [--turn DEG] [--ruin 0..1] [--stacked] [--seed S] [--out FILE.png]  the ways of building, a row each, and their sets of parts
dev stacked GROUND [STOREY ...] ROOF [--seed S] [--out FILE.png]  one building of segments, each the name of a way
dev fusion [--out FILE.png]  the shapes of the fusion set, a row for each tier: ground plans, storeys, roofs
dev monoliths [--bared 0..1] [--turn DEG] [--out FILE.png]  the ancient builders' monoliths: four segments for each of four tiers, then whole ones
dev within [--tiers A,B,C,D] [--plans 4,1t1m,-] [--plan | --above] [--wide M] [--seed S] [--out NAME]  the inside of a monolith: cut open, and from where one stands on each floor
dev builders [--close] [--turn DEG] [--out FILE.png]  the ancient builders' own pieces: whole, partly bared, bare frame
dev stuffs [--out NAME]                     every stuff close by, as a wall and as a roof
dev parts [--out NAME]                      every wall profile, crown and opening, each on a plain body
dev map  E [--hours H] [--out FILE.png]     eruption E's lava from above
dev look E [--hours H] [--day|--night] [--stand front,beside,above,vent]
           [--up METRES] [--size WxH] [--out FOLDER]   pictures of eruption E
dev waters [--of fall,lip,shore,lake,creek,cliff,gypsum,quartz,frost,glade,glass] [--number N] [--size WxH] [--out FOLDER]
                                            pictures of a waterfall, a lake and a creek; N takes another one
dev river [--at SHARE,..] [--stand bank,over,high] [--steep] [--size WxH] [--out FOLDER]
                                            pictures of the world's greatest river (--steep: of one where it comes down fast), at
                                            shares of its way from 0, its spring, to 1, the sea
E is the number in the first column of `find eruptions`.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |flag: &str| args.iter().any(|a| a == flag);
    let after = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let number = |at: usize, or: usize| args.get(at).and_then(|a| a.parse().ok()).unwrap_or(or);
    let config = config::Config::default();
    // Shared by every run, so that only the first waits for the rivers.
    tc_worldgen::rivers::keep_in(std::env::temp_dir().join("terracognita-rivers"));
    match (
        args.first().map(String::as_str),
        args.get(1).map(String::as_str),
    ) {
        (Some("find"), Some("eruptions")) => {
            find_eruptions(
                &config.world(),
                number(2, 20),
                has("--runny"),
                has("--land"),
            );
        }
        (Some("find"), Some("fires")) => {
            let places = after("--places")
                .and_then(|k| k.parse().ok())
                .unwrap_or(20_000);
            find_fires(&config.world(), number(2, 20), places);
        }
        (Some("buildings"), _) => {
            // Every ready building from two sides, on one sheet.
            let ready = tc_worldgen::built::Building::ready();
            for (row, (name, building)) in ready.iter().enumerate() {
                println!("{}: {name}; faults {:?}", row + 1, building.faults());
            }
            let all: Vec<_> = ready.into_iter().map(|r| r.1).collect();
            sheet(
                &all,
                &[28.0, 215.0],
                &after("--out").unwrap_or_else(|| "buildings.png".into()),
                tall(&after("--tall")),
            );
        }
        (Some("building"), Some(file)) => {
            // One building from its text, from four sides; `--text` prints
            // a ready building's text to start from.
            let ready = tc_worldgen::built::Building::ready();
            let building = match file.parse::<usize>() {
                Ok(n) if n >= 1 && n <= ready.len() => Ok(ready[n - 1].1.clone()),
                _ => std::fs::read_to_string(file)
                    .map_err(|e| vec![format!("{file}: {e}")])
                    .and_then(|text| tc_worldgen::built::Building::read(&text)),
            };
            match building {
                Err(wrong) => wrong.iter().for_each(|w| println!("{w}")),
                Ok(building) if has("--text") => print!("{}", building.told()),
                Ok(building) => {
                    building
                        .faults()
                        .iter()
                        .for_each(|f| println!("fault: {f}"));
                    let out = after("--out").unwrap_or_else(|| "building.png".into());
                    let turns: Vec<f32> = after("--turns")
                        .map(|t| t.split(',').filter_map(|t| t.parse().ok()).collect())
                        .unwrap_or_else(|| vec![28.0, 118.0, 208.0, 298.0]);
                    let rows: Vec<_> = turns.chunks(2).map(|_| building.clone()).collect();
                    sheet_of(&rows, &turns, &out, tall(&after("--tall")));
                }
            }
        }
        (Some("fungi"), _) => {
            // The parents; or, with `--crossed`, children of any two.
            use tc_worldgen::fruit::{Dice, HUES, PARENTS};
            let seed: u64 = after("--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
            let crossed = args.iter().any(|a| a == "--crossed");
            let many = if crossed { 35 } else { PARENTS.len() };
            let mut dice = Dice(seed);
            let all: Vec<_> = (0..many)
                .map(|k| {
                    let any = |dice: &mut Dice, n: usize| (dice.roll() * n as f32) as usize;
                    let own = seed ^ (k as u64) << 8;
                    let hue = HUES[any(&mut dice, HUES.len())].1;
                    if !crossed {
                        return (PARENTS[k].1.settled(), hue, own);
                    }
                    let (a, b) = (any(&mut dice, PARENTS.len()), any(&mut dice, PARENTS.len()));
                    let child = PARENTS[a].1.cross(&PARENTS[b].1, 0.5, &mut Dice(own));
                    println!("{k}: {} x {}", PARENTS[a].0, PARENTS[b].0);
                    (child, hue, own)
                })
                .collect();
            let across = if crossed { 7 } else { 5 };
            let (pixels, size) = terracognita::fungus_lab::sheet(&all, across, 260);
            save(
                &after("--out").unwrap_or_else(|| "fungi.png".into()),
                (size.0 as u32, size.1 as u32),
                &pixels,
            );
        }
        (Some("erosion"), _) => {
            // The monitor's map of a place, in several ways side by side.
            use terracognita::erosion_monitor::{By, Map, SIDE};
            let number =
                |name: &str, or: f64| after(name).and_then(|s| s.parse().ok()).unwrap_or(or);
            let planet = terracognita::config::Config::default().world();
            let (north, east) = (number("--north", 40.0), number("--east", 10.0));
            let (sn, cn) = f64::to_radians(north).sin_cos();
            let (se, ce) = f64::to_radians(east).sin_cos();
            let at = glam::DVec3::new(cn * se, sn, cn * ce);
            let map = Map::of(&planet, at, number("--across", 3000.0));
            let ways = [By::Most, By::All, By::Hard];
            let wide = SIDE * ways.len();
            let mut pixels = vec![255u8; wide * SIDE * 4];
            for (n, by) in ways.into_iter().enumerate() {
                for (k, c) in map.picture(by).into_iter().enumerate() {
                    let at = (k / SIDE * wide + n * SIDE + k % SIDE) * 4;
                    pixels[at..at + 3].copy_from_slice(&c);
                }
            }
            println!("{:?}", map.points[SIDE * SIDE / 2 + SIDE / 2]);
            for agent in tc_worldgen::erosion::Agent::ALL {
                let (taken, laid) = map.sums(agent);
                println!("  {:24} {taken:9.2} m {laid:+9.2} m", agent.name());
            }
            println!("  unaccounted {:.6} m", map.unaccounted());
            save(
                &after("--out").unwrap_or_else(|| "erosion.png".into()),
                (wide as u32, SIDE as u32),
                &pixels,
            );
        }
        (Some("rocks"), _) => {
            let turn = after("--turn").and_then(|s| s.parse().ok()).unwrap_or(25.0);
            let (pixels, size) = terracognita::rock_lab::sheet(turn);
            save(
                &after("--out").unwrap_or_else(|| "rocks.png".into()),
                (size.0 as u32, size.1 as u32),
                &pixels,
            );
        }
        (Some("styles"), _) => {
            // The ways of building, one to a row, four buildings by chance
            // in each; `--family` keeps to the ways that go together.
            use tc_worldgen::built::{Building, Family, Style};
            let family = after("--family");
            let first: u64 = after("--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
            let out = after("--out").unwrap_or_else(|| "styles.png".into());
            let styles: Vec<Style> = match &family {
                Some(name) => Family::ALL
                    .into_iter()
                    .find(|f| f.name() == name)
                    .map(|f| f.styles())
                    .unwrap_or_default(),
                None => Style::ALL.to_vec(),
            };
            // `--only` keeps to one way; `--turn` looks from another side.
            let only = after("--only");
            let styles: Vec<Style> = styles
                .into_iter()
                .filter(|s| only.as_deref().is_none_or(|o| o == s.name()))
                .collect();
            let turn: f32 = after("--turn").and_then(|s| s.parse().ok()).unwrap_or(30.0);
            let stacked = std::env::args().any(|a| a == "--stacked");
            // `--ruin` shows each come down by so much, from 0 to 1.
            let ruin: f64 = after("--ruin").and_then(|s| s.parse().ok()).unwrap_or(0.0);
            if styles.is_empty() {
                let names: Vec<_> = Family::ALL.iter().map(|f| f.name()).collect();
                println!("no such family; there are: {}", names.join(", "));
                return;
            }
            let (w, h, across) = (400usize, 340usize, 4usize);
            let mut all = vec![255u8; across * w * styles.len() * h * 4];
            for (row, style) in styles.iter().enumerate() {
                let set = style.set();
                println!("{} ({}): {}", style.name(), style.family().name(), set.what);
                println!("    outlines {:?}; tops {:?}", set.solids, set.tops);
                println!(
                    "    walls {:?}; roofs {:?}; openings {:?}",
                    set.walls, set.roofs, set.openings
                );
                println!("    {}", set.marks);
                for col in 0..across {
                    let seed = first + col as u64;
                    // `--stacked`: the same way from segments, with no,
                    // one, two and three storeys on its ground storey.
                    let building = if stacked {
                        Building::stacked(*style, &vec![*style; col], *style, first)
                    } else {
                        Building::sprung_in(*style, seed)
                    }
                    .ruined(ruin, seed);
                    let one =
                        terracognita::build_lab::picture(&building, turn, 14.0, 1.8, (w, h), true);
                    for y in 0..h {
                        let to = ((row * h + y) * across * w + col * w) * 4;
                        all[to..to + w * 4].copy_from_slice(&one[y * w * 4..(y + 1) * w * 4]);
                    }
                }
            }
            save(&out, ((across * w) as u32, (styles.len() * h) as u32), &all);
        }
        (Some("stacked"), _) => {
            // One building of segments: `dev stacked GROUND [STOREY ...] ROOF`,
            // each the name of a way of building.
            use tc_worldgen::built::{Building, Style};
            let names: Vec<String> = std::env::args()
                .skip(2)
                .take_while(|a| !a.starts_with("--"))
                .collect();
            let ways: Vec<Style> = names
                .iter()
                .filter_map(|n| Style::ALL.into_iter().find(|s| s.name() == n))
                .collect();
            if ways.len() < 2 || ways.len() != names.len() {
                let all: Vec<_> = Style::ALL.iter().map(|s| s.name()).collect();
                println!(
                    "name a ground storey, any storeys, and a roof, of: {}",
                    all.join(", ")
                );
                return;
            }
            let seed: u64 = after("--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
            let out = after("--out").unwrap_or_else(|| "stacked.png".into());
            let building = Building::stacked(
                ways[0],
                &ways[1..ways.len() - 1],
                ways[ways.len() - 1],
                seed,
            );
            print!("{}", building.told());
            sheet_of(&[building], &[28.0, 208.0], &out, 1.8);
        }
        (Some("builders"), _) => {
            // The ancient builders' own pieces, a row each: undamaged,
            // partly bared twice, and the bare frame.
            use tc_worldgen::built::Building;
            let out = after("--out").unwrap_or_else(|| "builders.png".into());
            let turn: f32 = after("--turn").and_then(|s| s.parse().ok()).unwrap_or(30.0);
            let (w, h) = (400usize, 340usize);
            let mut pieces = Building::builders_pieces();
            if std::env::args().any(|a| a == "--close") {
                // A piece of wall close by, for the look of the stuffs.
                use tc_worldgen::built::{Body, Solid, Stuff};
                let wall = |wide: f64, deep: f64, high: f64| Building {
                    bodies: vec![Body {
                        wall: Stuff::Skin,
                        roof: Stuff::Skin,
                        ..Body::new(Solid::Box { wide, deep }, high)
                    }],
                };
                pieces = vec![
                    ("wall", wall(7.0, 2.0, 5.2)),
                    ("corner", wall(4.0, 4.0, 4.4)),
                ];
            }
            let mut sheet = vec![255u8; 4 * w * pieces.len() * h * 4];
            for (row, (name, piece)) in pieces.iter().enumerate() {
                println!("{name}");
                for (col, by) in [0.0, 0.35, 0.7, 1.0].into_iter().enumerate() {
                    let one = piece.clone().laid_bare(by);
                    let one = terracognita::build_lab::picture(&one, turn, 10.0, 1.9, (w, h), true);
                    for y in 0..h {
                        let to = ((row * h + y) * 4 * w + col * w) * 4;
                        sheet[to..to + w * 4].copy_from_slice(&one[y * w * 4..(y + 1) * w * 4]);
                    }
                }
            }
            save(&out, (4 * w as u32, (pieces.len() * h) as u32), &sheet);
        }
        (Some("monoliths"), _) => {
            // The ancient builders' monoliths: a row for each tier with its
            // four segments, then whole ones; `--bared` takes skin away.
            use tc_worldgen::built::Building;
            let out = after("--out").unwrap_or_else(|| "monoliths.png".into());
            let turn: f32 = after("--turn").and_then(|s| s.parse().ok()).unwrap_or(35.0);
            let bared: f64 = after("--bared").and_then(|s| s.parse().ok()).unwrap_or(0.0);
            let (w, h) = (400usize, 400usize);
            let mut all = Vec::new();
            for (tier, (name, segments)) in Building::TIERS.into_iter().enumerate() {
                println!("{name}: {}", segments.join(", "));
                for k in 0..4 {
                    let mut one = [None; 4];
                    one[tier] = Some(k);
                    all.push(Building::monolith(one, 30.0));
                }
            }
            for picks in [
                [0, 1, 0, 0],
                [1, 2, 1, 1],
                [2, 0, 2, 2],
                [3, 3, 3, 3],
                [2, 1, 3, 1],
                [3, 2, 0, 3],
                [0, 3, 2, 0],
                [1, 0, 0, 2],
            ] {
                all.push(Building::monolith(picks.map(Some), 34.0));
            }
            let rows = all.len() / 4;
            let mut sheet = vec![255u8; 4 * w * rows * h * 4];
            for (i, one) in all.into_iter().enumerate() {
                let one = one.laid_bare(bared);
                let one = terracognita::build_lab::picture(&one, turn, 9.0, 1.9, (w, h), true);
                for y in 0..h {
                    let to = ((i / 4 * h + y) * 4 * w + i % 4 * w) * 4;
                    sheet[to..to + w * 4].copy_from_slice(&one[y * w * 4..(y + 1) * w * 4]);
                }
            }
            save(&out, (4 * w as u32, (rows * h) as u32), &sheet);
        }
        (Some("within"), _) => {
            // Insides of the ancient builders' monoliths: a building cut
            // open, and what one sees standing in it. `--tiers 0,1,0,2`.
            use tc_worldgen::{
                built::Building,
                within::{Laid, Plan, Use, Wishes, Within, rooms::ROLES},
            };
            use terracognita::build_lab::{Look, cut_open, lifted, within_picture};
            let out = after("--out").unwrap_or_else(|| "within".into());
            let wide: f64 = after("--wide").and_then(|s| s.parse().ok()).unwrap_or(44.0);
            let seed: u64 = after("--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
            let mut tiers = [Some(0), Some(0), Some(0), Some(0)];
            if let Some(text) = after("--tiers") {
                for (t, k) in tiers.iter_mut().zip(text.split(',')) {
                    *t = k.parse().ok();
                }
            }
            let b = Building::monolith(tiers, wide);
            // `--plans 4,1t1m,-`: for each floor the number of a plan (1 to
            // 8), turned so many quarters, mirrored; or left to chance.
            let plans: Vec<Option<Laid>> = after("--plans")
                .map(|text| {
                    text.split(',')
                        .map(|t| {
                            let digits = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
                            let plan = *Plan::ALL
                                .get(t[..digits].parse::<usize>().ok()?.checked_sub(1)?)?;
                            let turned = t
                                .split_once('t')
                                .and_then(|(_, q)| q.get(..1)?.parse().ok())
                                .unwrap_or(0);
                            Some(Laid {
                                plan,
                                turned,
                                mirrored: t.ends_with('m'),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            // `--role 5` or `--role dining` makes the largest room of the
            // ground floor so; `--below yes` or `no`.
            let mut wishes = Wishes {
                laid: plans,
                below: after("--below").map(|t| t == "yes"),
                ..Wishes::default()
            };
            if let Some(t) = after("--role") {
                let k = t
                    .parse()
                    .ok()
                    .or(ROLES.iter().position(|r| r.name.contains(&t)));
                wishes.roles.extend(k.map(|k| ((0, 0), k)));
            }
            let Some(w) = Within::wished(&b, seed, &wishes) else {
                println!("no inside");
                return;
            };
            for (l, level) in w.levels.iter().enumerate() {
                println!(
                    "floor {}: {:.1} m up, {} cells, {}, turned {}{}, stair {:?}",
                    l + 1,
                    level.floor,
                    level.cells.len(),
                    level.laid.plan.name(),
                    level.laid.turned,
                    if level.laid.mirrored {
                        ", mirrored"
                    } else {
                        ""
                    },
                    w.flights.get(l).map(|f| f.kind)
                );
            }
            // Each floor from above: rooms by number, stairs `/`, their
            // wells `o`, voids `v`.
            for (l, level) in w.levels.iter().enumerate() {
                println!("  floor {} (front below)", l + 1);
                for (k, &role) in level.roles.iter().enumerate() {
                    println!("    {} {}", k + 1, ROLES[role].name);
                }
                let xs = level.cells.keys().map(|p| p.0);
                let (x0, x1) = (xs.clone().min().unwrap_or(0), xs.max().unwrap_or(0));
                let zs = level.cells.keys().map(|p| p.1);
                let (z0, z1) = (zs.clone().min().unwrap_or(0), zs.max().unwrap_or(0));
                for z in z0..=z1 {
                    let line: String = (x0..=x1)
                        .map(|x| match level.cells.get(&(x, z)) {
                            None => " .".to_string(),
                            Some(Use::Floor(k)) => format!(" {}", k + 1),
                            Some(Use::Run(_)) => " /".to_string(),
                            Some(Use::Well(_)) => " o".to_string(),
                            Some(Use::Void) => " v".to_string(),
                        })
                        .collect();
                    println!("   {line}");
                }
            }
            if std::env::args().any(|a| a == "--plan") {
                return;
            }
            for l in (0..w.levels.len()).filter(|_| after("--only").is_none()) {
                let (look, cut) = lifted(&w, l);
                let one = within_picture(&b, &w, look, Some(cut), (640, 640), true);
                save(&format!("{out}-above-{}.png", l + 1), (640, 640), &one);
            }
            if std::env::args().any(|a| a == "--above") {
                return;
            }
            if after("--only").is_none() {
                let (look, cut) = cut_open(&b, 62.0);
                let one = within_picture(&b, &w, look, Some(cut), (1200, 900), true);
                save(&format!("{out}-cut.png"), (1200, 900), &one);
            }
            let size = (960usize, 540usize);
            for (name, eye, at) in w.stands() {
                let one = within_picture(
                    &b,
                    &w,
                    Look {
                        eye,
                        at,
                        view: 68.0,
                    },
                    None,
                    size,
                    true,
                );
                if after("--only").is_some_and(|t| !name.contains(&t)) {
                    continue;
                }
                let name = name.replace(": ", "-").replace(' ', "-");
                save(
                    &format!("{out}-{name}.png"),
                    (size.0 as u32, size.1 as u32),
                    &one,
                );
            }
        }
        (Some("fusion"), _) => {
            // The fusion set's own shapes: ground plans, storeys and roofs,
            // a row for each tier.
            use tc_worldgen::built::*;
            let out = after("--out").unwrap_or_else(|| "fusion.png".into());
            let with = |solid, high, wall, kind| {
                let mut b = Body {
                    wall,
                    ..Body::new(solid, high)
                };
                let sides: Vec<usize> = (0..b.sides()).filter(|&s| b.bears(s)).collect();
                for side in sides {
                    b.openings.push(Opening {
                        kind,
                        side,
                        along: 0.5,
                        wide: 0.9,
                        high: 2.0,
                        sill: 0.0,
                    });
                }
                b
            };
            let (stone, brick, clay, frame) =
                (Stuff::Stone, Stuff::Brick, Stuff::Plaster, Stuff::Framed);
            let mut all = vec![
                with(Solid::Stepped { wide: 7.0 }, 3.6, stone, Kind::Ogee),
                with(Solid::Star { wide: 8.0 }, 3.6, clay, Kind::Foiled),
                with(
                    Solid::Lobed {
                        wide: 7.5,
                        lobes: 6,
                    },
                    3.6,
                    brick,
                    Kind::Ogee,
                ),
                with(
                    Solid::Soft {
                        wide: 7.0,
                        deep: 6.0,
                    },
                    3.6,
                    clay,
                    Kind::Foiled,
                ),
                with(Solid::Broached { wide: 6.0 }, 4.4, stone, Kind::Ogee),
                with(Solid::Broached { wide: 6.0 }, 4.4, frame, Kind::Foiled),
                with(
                    Solid::Lobed {
                        wide: 6.0,
                        lobes: 8,
                    },
                    3.6,
                    stone,
                    Kind::Foiled,
                ),
                with(Solid::Stepped { wide: 6.0 }, 4.4, frame, Kind::Ogee),
            ];
            all[7].skirt = Some(Stuff::Tile);
            for (solid, crown, roof) in [
                (Solid::Stepped { wide: 6.0 }, Crown::Budded, stone),
                (
                    Solid::Soft {
                        wide: 6.0,
                        deep: 6.0,
                    },
                    Crown::Swept,
                    Stuff::Slate,
                ),
                (
                    Solid::Box {
                        wide: 6.0,
                        deep: 6.0,
                    },
                    Crown::Capped,
                    Stuff::Thatch,
                ),
                (
                    Solid::Lobed {
                        wide: 6.0,
                        lobes: 8,
                    },
                    Crown::Swept,
                    Stuff::Copper,
                ),
            ] {
                all.push(Body {
                    top: Top::Raised { crown, pitch: 50.0 },
                    roof,
                    ..Body::new(solid, 1.2)
                });
            }
            let (w, h) = (400usize, 340usize);
            let mut sheet = vec![255u8; 4 * w * 3 * h * 4];
            for (i, body) in all.into_iter().enumerate() {
                let one = Building { bodies: vec![body] };
                for fault in one.faults() {
                    println!("{fault}");
                }
                let one = terracognita::build_lab::picture(&one, 30.0, 24.0, 1.8, (w, h), true);
                for y in 0..h {
                    let to = ((i / 4 * h + y) * 4 * w + i % 4 * w) * 4;
                    sheet[to..to + w * 4].copy_from_slice(&one[y * w * 4..(y + 1) * w * 4]);
                }
            }
            save(&out, (4 * w as u32, 3 * h as u32), &sheet);
        }
        (Some("sprung"), _) => {
            // Buildings put together by chance, one for each seed from
            // `--seed` on, four to a row.
            let first: u64 = after("--seed").and_then(|s| s.parse().ok()).unwrap_or(1);
            let count = number(1, 12).clamp(1, 48);
            let out = after("--out").unwrap_or_else(|| "sprung.png".into());
            let (w, h, across) = (400usize, 340usize, 4usize);
            let rows = count.div_ceil(across);
            let mut all = vec![255u8; across * w * rows * h * 4];
            for i in 0..count {
                let building = tc_worldgen::built::Building::sprung(first + i as u64);
                let one =
                    terracognita::build_lab::picture(&building, 30.0, 14.0, 1.8, (w, h), true);
                let (row, col) = (i / across, i % across);
                for y in 0..h {
                    let to = ((row * h + y) * across * w + col * w) * 4;
                    all[to..to + w * 4].copy_from_slice(&one[y * w * 4..(y + 1) * w * 4]);
                }
            }
            println!(
                "seeds {first} to {}, left to right, top to bottom",
                first + count as u64 - 1
            );
            save(&out, ((across * w) as u32, (rows * h) as u32), &all);
        }
        (Some("stuffs"), _) => {
            // Every stuff close by: as a wall where walls are made of it,
            // as a roof where roofs are.
            use tc_worldgen::built::{Body, Building, Solid, Stuff, Top};
            let out = after("--out").unwrap_or_else(|| "stuffs".into());
            let walls: Vec<Stuff> = Stuff::ALL.into_iter().filter(|s| s.walls()).collect();
            let wall: Vec<_> = walls
                .iter()
                .map(|&wall| Building {
                    bodies: vec![Body {
                        wall,
                        roof: Stuff::Stone,
                        ..Body::new(
                            Solid::Box {
                                wide: 3.6,
                                deep: 2.4,
                            },
                            2.6,
                        )
                    }],
                })
                .collect();
            println!(
                "walls, top to bottom: {:?}",
                walls.iter().map(|s| s.name()).collect::<Vec<_>>()
            );
            sheet(&wall, &[18.0, 200.0], &format!("{out}-walls.png"), 1.8);
            let roofs = [
                Stuff::Tile,
                Stuff::Slate,
                Stuff::Copper,
                Stuff::Thatch,
                Stuff::Timber,
                Stuff::Turf,
            ];
            let roof: Vec<_> = roofs
                .iter()
                .map(|&roof| Building {
                    bodies: vec![Body {
                        roof,
                        wall: Stuff::Plaster,
                        top: Top::Ridge { pitch: 48.0 },
                        ..Body::new(
                            Solid::Box {
                                wide: 4.4,
                                deep: 3.0,
                            },
                            1.2,
                        )
                    }],
                })
                .collect();
            println!("roofs, top to bottom: {:?}", roofs.map(Stuff::name));
            sheet(&roof, &[10.0, 60.0], &format!("{out}-roofs.png"), 1.8);
        }
        (Some("parts"), _) => {
            // Every wall profile, every crown and every opening, each on a
            // plain body.
            use tc_worldgen::built::{
                Body, Building, Crown, Form, Kind, Opening, Solid, Stuff, Top,
            };
            let out = after("--out").unwrap_or_else(|| "parts".into());
            let one = |b: Body| Building { bodies: vec![b] };
            let door = |kind| Opening {
                kind,
                side: 0,
                along: 0.5,
                wide: 1.4,
                high: 3.0,
                sill: 0.0,
            };
            let forms: Vec<_> = Form::ALL
                .iter()
                .map(|&form| {
                    one(Body {
                        form,
                        openings: vec![door(Kind::Door)],
                        ..Body::new(Solid::Round { wide: 5.0 }, 9.0)
                    })
                })
                .collect();
            println!(
                "wall profiles, top to bottom: {:?}",
                Form::ALL.map(Form::name)
            );
            sheet(&forms, &[25.0], &format!("{out}-walls.png"), 1.8);
            let crowns: Vec<_> = Crown::ALL
                .iter()
                .flat_map(|&crown| {
                    let top = Top::Raised { crown, pitch: 62.0 };
                    [
                        one(Body {
                            top,
                            roof: Stuff::Slate,
                            openings: vec![door(Kind::Door)],
                            ..Body::new(Solid::Round { wide: 5.0 }, 4.0)
                        }),
                        one(Body {
                            top,
                            roof: Stuff::Slate,
                            openings: vec![door(Kind::Door)],
                            ..Body::new(
                                Solid::Box {
                                    wide: 5.0,
                                    deep: 5.0,
                                },
                                4.0,
                            )
                        }),
                    ]
                })
                .collect();
            println!(
                "crowns, top to bottom, on a round body and on a box: {:?}",
                Crown::ALL.map(Crown::name)
            );
            sheet_of(
                &crowns.chunks(2).map(|c| c[0].clone()).collect::<Vec<_>>(),
                &[25.0],
                &format!("{out}-crowns-round.png"),
                1.8,
            );
            sheet_of(
                &crowns.chunks(2).map(|c| c[1].clone()).collect::<Vec<_>>(),
                &[25.0],
                &format!("{out}-crowns-box.png"),
                1.8,
            );
            let kinds: Vec<_> = Kind::ALL
                .iter()
                .map(|&kind| {
                    let mut o = door(kind);
                    if kind == Kind::Window {
                        (o.high, o.sill) = (1.4, 1.0);
                    }
                    one(Body {
                        openings: vec![o],
                        ..Body::new(
                            Solid::Box {
                                wide: 5.0,
                                deep: 4.0,
                            },
                            4.5,
                        )
                    })
                })
                .collect();
            let solids = [
                (
                    "box",
                    Solid::Box {
                        wide: 7.0,
                        deep: 4.5,
                    },
                ),
                ("round", Solid::Round { wide: 6.0 }),
                (
                    "six-sided",
                    Solid::Sided {
                        wide: 6.5,
                        sides: 6,
                    },
                ),
                (
                    "oval",
                    Solid::Oval {
                        wide: 8.0,
                        deep: 5.0,
                    },
                ),
                (
                    "round-ended",
                    Solid::Stadium {
                        wide: 9.0,
                        deep: 4.5,
                    },
                ),
                ("half round", Solid::Half { wide: 8.0 }),
                (
                    "bent wing",
                    Solid::Arc {
                        wide: 16.0,
                        thick: 3.2,
                        sweep: 150.0,
                    },
                ),
            ];
            let outlines: Vec<_> = solids
                .iter()
                .map(|&(_, solid)| {
                    one(Body {
                        top: Top::Flat {
                            wall: 0.6,
                            teeth: false,
                        },
                        plinth: 0.5,
                        openings: vec![Opening {
                            wide: 1.1,
                            high: 2.1,
                            ..door(Kind::Door)
                        }],
                        ..Body::new(solid, 3.4)
                    })
                })
                .collect();
            println!("outlines, top to bottom: {:?}", solids.map(|s| s.0));
            sheet(
                &outlines,
                &[25.0, 150.0],
                &format!("{out}-outlines.png"),
                1.8,
            );
            let tops = [
                ("ridge", Top::Ridge { pitch: 42.0 }),
                ("hip", Top::Hip { pitch: 40.0 }),
                ("one slope", Top::Shed { pitch: 20.0 }),
                ("barrel", Top::Vault),
                (
                    "mansard",
                    Top::Raised {
                        crown: Crown::Mansard,
                        pitch: 0.0,
                    },
                ),
                (
                    "tiered",
                    Top::Raised {
                        crown: Crown::Tiered,
                        pitch: 0.0,
                    },
                ),
            ];
            let roofs: Vec<_> = tops
                .iter()
                .map(|&(_, top)| {
                    one(Body {
                        top,
                        roof: if matches!(top, Top::Vault) {
                            Stuff::Plaster
                        } else {
                            Stuff::Tile
                        },
                        wall: Stuff::Plaster,
                        braces: true,
                        openings: vec![Opening {
                            wide: 1.0,
                            high: 2.0,
                            ..door(Kind::Door)
                        }],
                        ..Body::new(
                            Solid::Box {
                                wide: 7.0,
                                deep: 4.6,
                            },
                            2.8,
                        )
                    })
                })
                .collect();
            println!("tops of a box, top to bottom: {:?}", tops.map(|t| t.0));
            sheet(&roofs, &[25.0, 115.0], &format!("{out}-tops.png"), 1.8);
            println!("openings, top to bottom: {:?}", Kind::ALL.map(Kind::name));
            sheet(&kinds, &[12.0], &format!("{out}-openings.png"), 1.8);
        }
        (Some("find"), Some("volcanoes")) => find_volcanoes(&config.world(), number(2, 20)),
        (Some("map"), Some(_)) => {
            let hours = after("--hours")
                .and_then(|h| h.parse().ok())
                .unwrap_or(10.0);
            let out = after("--out").unwrap_or_else(|| "lava-map.png".into());
            map(&config.world(), number(1, 0), hours, &out);
        }
        (Some("waters"), _) => {
            let size = after("--size")
                .and_then(|s| {
                    let (w, h) = s.split_once('x')?;
                    Some((w.parse().ok()?, h.parse().ok()?))
                })
                .unwrap_or((960, 540));
            waters(
                &config,
                &after("--of").unwrap_or_else(|| "fall,shore,lake,creek".into()),
                after("--number").and_then(|n| n.parse().ok()).unwrap_or(0),
                size,
                &after("--out").unwrap_or_else(|| "waters".into()),
            );
        }
        (Some("river"), _) => {
            let size = after("--size")
                .and_then(|s| {
                    let (w, h) = s.split_once('x')?;
                    Some((w.parse().ok()?, h.parse().ok()?))
                })
                .unwrap_or((960, 540));
            let shares: Vec<f64> = after("--at")
                .unwrap_or_else(|| "0.02,0.3,0.7,0.97".into())
                .split(',')
                .filter_map(|s| s.parse().ok())
                .collect();
            river(
                &config,
                &shares,
                &after("--stand").unwrap_or_else(|| "bank,over".into()),
                has("--steep"),
                size,
                &after("--out").unwrap_or_else(|| "river".into()),
            );
        }
        (Some("look"), Some(_)) => {
            let hours = after("--hours")
                .and_then(|h| h.parse().ok())
                .unwrap_or(10.0);
            let light = if has("--night") {
                Some(false)
            } else if has("--day") {
                Some(true)
            } else {
                None
            };
            let stands = after("--stand").unwrap_or_else(|| "front,beside".into());
            let up = after("--up").and_then(|u| u.parse().ok()).unwrap_or(3.0);
            let size = after("--size")
                .and_then(|s| {
                    let (w, h) = s.split_once('x')?;
                    Some((w.parse().ok()?, h.parse().ok()?))
                })
                .unwrap_or((960, 540));
            let out = after("--out").unwrap_or_else(|| "looks".into());
            look(&config, number(1, 0), hours, light, &stands, up, size, &out);
        }
        _ => println!("{USAGE}"),
    }
}

/// A world to take pictures of, without a window.
fn world_to_see(config: &config::Config) -> (tc_render::Gpu, planet::PlanetWorld) {
    let choice = if cfg!(windows) {
        BackendChoice::Dx12
    } else {
        BackendChoice::Vulkan
    };
    let gpu = headless::open(choice, true).expect("a graphics system to draw with");
    let mut settings = planet::streaming_settings(&config.world(), &config.terrain);
    // (`TC_ROUGH=1`: far land coarser, and the picture there much sooner. For what is
    // looked at from close by.)
    if std::env::var("TC_ROUGH").is_ok() {
        settings.quality *= 0.45;
        settings.workers = 2;
    }
    let mut world = planet::PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        config.world(),
        settings,
        config.heavens(),
        config.sky.size,
        4.0,
    );
    // Through the look the program starts with, or another that is named.
    let style = std::env::var("TC_LOOK").unwrap_or_default();
    let style = RETRO.iter().position(|r| r.name == style).unwrap_or(0);
    world.look = RETRO[style].look;
    world.retro = Some(style);
    world.shading = config.shading();
    world.asked = match std::env::var("TC_WEATHER").as_deref() {
        Ok("snow") => Asked::Snow,
        Ok("rain") => Asked::Rain,
        Ok("storm") => Asked::Thunderstorm,
        Ok("ash") => Asked::Ashfall,
        _ => Asked::Clear,
    };
    world.blown = std::env::var("TC_WIND").ok().and_then(|w| w.parse().ok());
    (gpu, world)
}

/// A country under the ground by a short word.
fn country(word: &str) -> Option<tc_worldgen::countries::Country> {
    use tc_worldgen::countries::Country;
    Some(match word {
        "ruin" => Country::Ruins,
        "ice" => Country::IcePocket,
        "scoured" => Country::FloodZone,
        "sour" => Country::Sour,
        "slime" => Country::Slime,
        "hot" => Country::HotRoom,
        "shore" => Country::LakeShore,
        "wood" => Country::FungusWood,
        "drip" => Country::Dripstone,
        "sky" => Country::Skylight,
        "bare" => Country::Bare,
        _ => return None,
    })
}

/// Pictures of still, small and falling water.
/// The places of `land-…`: two continents pressed together; a range over a
/// trench; ridges of an old range; one of 61 million years; the oldest.
const LANDS: [DVec3; 5] = [
    DVec3::new(0.91814, 0.12620, -0.37562),
    DVec3::new(-0.76061, -0.64612, -0.06320),
    DVec3::new(0.22678, 0.39485, 0.89032),
    DVec3::new(-0.92752, 0.18652, -0.32390),
    DVec3::new(0.50078, -0.86384, -0.05484),
];
/// The place of `vista-…`: a wood, and the top above it.
const VISTA: (DVec3, DVec3) = (
    DVec3::new(-0.745380, 0.649082, 0.151992),
    DVec3::new(-0.746879, 0.647228, 0.152534),
);

fn waters(config: &config::Config, of: &str, number: usize, size: (u32, u32), out: &str) {
    let (gpu, mut world) = world_to_see(config);
    let radius = config.world().radius;
    let planet = world.planet.clone();
    let rivers = planet.rivers().expect("a world with rivers");
    let mild = |d: DVec3| {
        d.y.abs() < 0.8 && planet.climate(d, planet.height(d, 400.0).value as f32).rain > 0.3
    };
    let off = |d: DVec3, way: DVec3, by: f64| (d + way * (by / radius)).normalize();
    std::fs::create_dir_all(out).expect("a folder for the pictures");
    for of in of.split(',') {
        // Where one stands, how high over the ground, and what one looks at.
        // The moment of a fire that is to be seen burning, if one is.
        let mut fire_at: Option<f64> = None;
        let (from, high, to, up) = match of {
            "fall" | "by-fall" => {
                let falls = rivers.falls(&planet, 60.0, |d| {
                    mild(d) && planet.height(d, 400.0).value < 3500.0
                });
                println!("{} falls", falls.len());
                let Some(&(foot, way, fall)) = falls.get(number) else {
                    continue;
                };
                println!("a fall of {fall:.0} m");
                let side = foot.cross(way).normalize();
                // (Or from close by, where its torn water is seen.)
                if of == "by-fall" {
                    let from = off(off(foot, way, 1.1 * fall + 30.0), side, 15.0);
                    (from, 6.0, foot, 0.4 * fall)
                } else {
                    (
                        off(off(foot, way, 2.6 * fall + 90.0), side, 45.0),
                        14.0,
                        foot,
                        0.45 * fall,
                    )
                }
            }
            // What has become of old volcanoes: `-high` from far above.
            "tower" | "tower-high" | "cut" | "ring" | "reef" | "island" => {
                use tc_worldgen::old_fires::Stage;
                let fires = planet.old_fires().expect("a world with plates");
                let stage = match of {
                    "cut" => Stage::Cut,
                    "ring" => Stage::Ring,
                    "reef" => Stage::Atoll,
                    "island" => Stage::Island,
                    _ => Stage::Neck,
                };
                let all: Vec<_> = (fires.all.iter())
                    .filter(|o| {
                        o.stage() == stage
                            && (o.wet
                                || (40.0..1500.0).contains(&o.foot)
                                    && (stage != Stage::Ring || o.age < 55.0)
                                    && mild(o.at))
                    })
                    .collect();
                let Some(old) = all.get(number) else { continue };
                println!("{} of them; this one {old:?}", all.len());
                let side = old.at.cross(DVec3::Y).normalize();
                let (away, high, up) = match of {
                    "tower" => (1300.0, 30.0, 150.0),
                    "tower-high" => (9000.0, 3000.0, 0.0),
                    "cut" => (1.1 * old.reach, 1500.0, 0.3 * old.rise),
                    "ring" => ((0.6 * old.reach).min(11_000.0), 2200.0, 0.0),
                    _ => (30_000.0, 9000.0, 0.0),
                };
                (off(old.at, side, away), high, old.at, up)
            }
            // From the bank close to its foot, and the falls with the most
            // water in the world, from afar and from close by.
            "foot" | "great" | "great-foot" | "great-near" | "great-side" | "great-lip"
            | "great-over" => {
                let least = if of == "foot" {
                    vec![60.0]
                } else {
                    vec![8000.0, 3000.0, 1200.0, 500.0]
                };
                let falls = least.into_iter().find_map(|flow| {
                    let all = rivers.falls(&planet, flow, mild);
                    println!("{} falls of more than {flow} m3/s", all.len());
                    (all.len() > number).then_some(all)
                });
                let Some((foot, way, fall)) = falls.map(|f| f[number]) else {
                    continue;
                };
                let side = foot.cross(way).normalize();
                let wide = planet
                    .ground_and_water(off(foot, way, 30.0), 4.0)
                    .1
                    .map_or(0.0, |w| w.wide);
                println!("a fall of {fall:.0} m, {wide:.0} m wide");
                if of == "great" {
                    let from = off(foot, way, 1.2 * wide + 2.0 * fall);
                    (off(from, side, 0.4 * wide), 30.0, foot, 0.4 * fall)
                } else if of == "great-near" {
                    // From close before it, up its face.
                    (off(foot, way, 45.0), 3.0, foot, 0.55 * fall)
                } else if of == "great-side" {
                    // From beyond its end, along its face: how thick it is
                    // and how far it is thrown.
                    let from = off(off(foot, way, 14.0), side, 0.62 * wide);
                    (from, 0.35 * fall, off(foot, way, 6.0), 0.45 * fall)
                } else if of == "great-lip" {
                    // From over the river above it, down over its edge.
                    (
                        off(foot, way, -230.0),
                        16.0,
                        off(foot, way, -60.0),
                        0.6 * fall,
                    )
                } else if of == "great-over" {
                    // From high before it, down on the whole of it.
                    (off(foot, way, 0.9 * wide), 2.5 * fall, foot, 0.5 * fall)
                } else {
                    let from = off(
                        foot,
                        way,
                        25.0 + if of == "foot" { 1.3 } else { 0.8 } * fall,
                    );
                    (off(from, side, 0.3 * wide), 5.0, foot, 0.30 * fall)
                }
            }
            "lip" => {
                // From the river above a fall, over its edge.
                let falls = rivers.falls(&planet, 60.0, |d| {
                    mild(d) && planet.height(d, 400.0).value < 3500.0
                });
                let Some(&(foot, way, _)) = falls.get(number) else {
                    continue;
                };
                (off(foot, way, -95.0), 9.0, off(foot, way, -45.0), 0.0)
            }
            "shore" | "lake" | "on-ice" | "open-shore" | "open-lake" => {
                let mut lakes: Vec<_> = rivers
                    .lakes()
                    .iter()
                    .filter(|l| (15.0..600.0).contains(&l.area) && mild(l.at) && l.level < 2500.0)
                    // (`open-`: where it does not freeze.)
                    .filter(|l| !of.starts_with("open-") || l.at.y.abs() < 0.35 && l.level < 700.0)
                    .collect();
                lakes.sort_by(|a, b| b.area.total_cmp(&a.area));
                println!("{} lakes", lakes.len());
                let Some(lake) = lakes.get(number + lakes.len() / 3) else {
                    continue;
                };
                println!("{lake:?}");
                // To the nearest shore.
                let (a, b) = (lake.at.any_orthonormal_vector(), lake.at);
                let mut shores: Vec<(f64, DVec3)> = Vec::new();
                for turn in 0..24 {
                    let turn = f64::from(turn) * std::f64::consts::TAU / 24.0;
                    let way = a * turn.cos() + b.cross(a) * turn.sin();
                    let far = (1..1500).map(|k| f64::from(k) * 20.0).find(|far| {
                        planet
                            .ground_and_water(off(lake.at, way, *far), 20.0)
                            .1
                            .is_none_or(|w| w.deep < 0.0)
                    });
                    if let Some(far) = far {
                        shores.push((far, way));
                    }
                }
                shores.sort_by(|a, b| a.0.total_cmp(&b.0));
                let Some(&(far, way)) = shores.get(shores.len() / 2) else {
                    continue;
                };
                if of == "on-ice" {
                    // Out on it, looking back to the shore.
                    let shore = off(lake.at, way, far);
                    (off(lake.at, way, far - 150.0), 1.8, shore, 0.0)
                } else if of.ends_with("shore") {
                    (off(lake.at, way, far + 60.0), 8.0, lake.at, 0.0)
                } else {
                    (off(lake.at, way, far + 1500.0), 2200.0, lake.at, 0.0)
                }
            }
            // On the ice of the sea near a pole, and under it, looking up.
            "sea-ice" | "under-ice" | "sea-ice-night" | "under-ice-night" | "under-ice-dusk"
            | "ice-hole" | "under-hole" => {
                let found = (0..4000u32).find_map(|k| {
                    let a = 2.399_963 * f64::from(k);
                    let y = 0.93 + 0.05 * f64::from(k % 37) / 37.0;
                    let r = (1.0 - y * y).sqrt();
                    // (Where one pole has its night, the other has its day.)
                    let y = if of.ends_with("-night") { -y } else { y };
                    let d = DVec3::new(r * a.sin(), y, r * a.cos()).normalize();
                    let deep = planet.height(d, 40.0).value;
                    ((-60.0..-15.0).contains(&deep) && world.sea_ice(d, deep) > 0.9).then_some(d)
                });
                let Some(d) = found else {
                    println!("no {of}");
                    continue;
                };
                let way = d.any_orthonormal_vector();
                if of.ends_with("-hole") {
                    // The nearest that is some metres wide.
                    let hole = (0..40_000u32).find_map(|k| {
                        let (turn, out) = (f64::from(k) * 2.399_963, f64::from(k).sqrt());
                        let there = off(d, way, out * turn.cos());
                        let there = off(there, d.cross(way), out * turn.sin());
                        (tc_worldgen::frost::gone(there * planet.radius) < -1.6).then_some(there)
                    });
                    let hole = hole.expect("a hole");
                    let (back, high) = if of == "ice-hole" {
                        (8.0, 1.8)
                    } else {
                        (6.0, -9.0)
                    };
                    (off(hole, way, -back), high, hole, 0.0)
                } else if of.starts_with("sea-ice") {
                    (d, 1.8, off(d, way, 12.0), 0.0)
                } else {
                    (d, -7.0, off(d, way, 11.0), 0.0)
                }
            }
            // A warm shore of the sea: along the shallows, or (`sea-out`) out
            // over deep water.
            "sea" | "sea-out" => {
                let height = |d: DVec3| planet.height(d, 40.0).value;
                let mut left = number;
                let found = (0..60_000u32).find_map(|k| {
                    let y = 0.35 - 0.7 * f64::from(k) / 60_000.0;
                    let a = 2.399_963 * f64::from(k * 7919 % 60_000);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    if !(1.5..12.0).contains(&height(d)) {
                        return None;
                    }
                    let (x, z) = (d.any_orthonormal_vector(), d);
                    let way = (0..16).find_map(|t| {
                        let t = f64::from(t) * std::f64::consts::TAU / 16.0;
                        let way = x * t.cos() + z.cross(x) * t.sin();
                        let deep = |far: f64| height(off(d, way, far));
                        ((-9.0..-1.0).contains(&deep(150.0)) && deep(1500.0) < -15.0).then_some(way)
                    })?;
                    if left > 0 {
                        left -= 1;
                        return None;
                    }
                    Some((d, way))
                });
                let Some((d, way)) = found else {
                    println!("no {of}");
                    continue;
                };
                if of == "sea" {
                    (off(d, way, 20.0), 6.0, off(d, way, 90.0), 0.0)
                } else {
                    (off(d, way, 1500.0), 6.0, off(d, way, 1700.0), 0.0)
                }
            }
            "creek" => {
                let Some((at, way)) = rivers.a_creek(&planet, mild) else {
                    continue;
                };
                (off(at, way, 45.0), 14.0, off(at, way, -60.0), 0.0)
            }
            "ice" => {
                // A cold creek in the depth of its winter.
                let cold = |d: DVec3| {
                    let high = planet.height(d, 400.0).value;
                    d.y.abs() < 0.70 && {
                        let c = planet.climate(d, high as f32);
                        c.rain > 0.3 && (-9.0..-2.0).contains(&c.warmth)
                    }
                };
                let Some((at, way)) = rivers.a_creek(&planet, cold) else {
                    println!("no cold creek");
                    continue;
                };
                let year = world.heavens.settings.year;
                let clock = (0..24)
                    .map(|k| world.clock() + year * f64::from(k) / 24.0)
                    .min_by(|a, b| {
                        let of = |t: f64| world.heavens.season_warmth(at, t);
                        of(*a).total_cmp(&of(*b))
                    })
                    .expect("a year has days");
                // (Days are short there: at noon.)
                let noon = (0..48)
                    .map(|k| clock + 1800.0 * f64::from(k))
                    .max_by(|a, b| {
                        let of = |t: f64| world.heavens.at(t).sun.dot(at);
                        of(*a).total_cmp(&of(*b))
                    })
                    .expect("a day has hours");
                world.set_clock(noon);
                (off(at, way, 22.0), 7.0, off(at, way, -12.0), 0.0)
            }
            "cliff" => {
                // Steep, damp and mild; each number is another one.
                let found = (0..400_000u32)
                    .map(|k| {
                        let y = 0.75 - 1.5 * f64::from(k) / 400_000.0;
                        let a = 2.399_963 * f64::from(k);
                        let r = (1.0 - y * y).sqrt();
                        DVec3::new(r * a.sin(), y, r * a.cos())
                    })
                    .filter(|d| {
                        let h = planet.height(*d, 6.0);
                        h.value > 30.0 && h.slope.length() / radius > 1.7 && {
                            let c = planet.climate(*d, h.value as f32);
                            c.rain > 0.6 && c.warmth > 9.0
                        }
                    })
                    .nth(number);
                let Some(at) = found else {
                    continue;
                };
                let slope = planet.height(at, 6.0).slope;
                let out = -(slope - at * at.dot(slope)).normalize();
                (off(at, out, 38.0), 3.0, at, 3.0)
            }
            "dunes" | "crescents" | "longdunes" | "stars" | "hulls" | "stones" | "dunes-high"
            | "crescents-high" | "longdunes-high" | "stars-high" | "hulls-high" => {
                let sands = planet.sands().expect("a world with wind");
                let (form, high) = match of.strip_suffix("-high") {
                    Some(form) => (form, true),
                    None => (of, false),
                };
                let form = match form {
                    "dunes" => "across",
                    "longdunes" => "along",
                    form => form,
                };
                let all = sands.places(form);
                println!("{} places with {form}", all.len());
                let Some(&(at, metres)) = all.get(all.len() / 5 + number * 7) else {
                    continue;
                };
                println!("{metres:.1} m of sand");
                // From the highest place about.
                let (a, b) = (at.any_orthonormal_vector(), at);
                let mut best = (f64::MIN, at);
                for k in 0..900 {
                    let turn = 2.4 * f64::from(k);
                    let way = a * turn.cos() + b.cross(a) * turn.sin();
                    let d = off(at, way, 40.0 * f64::from(k).sqrt());
                    let h = planet.height(d, 4.0).value;
                    if h > best.0 {
                        best = (h, d);
                    }
                }
                let to = off(best.1, a, if high { 1500.0 } else { 400.0 });
                (best.1, if high { 420.0 } else { 3.0 }, to, 0.0)
            }
            "oasis" | "oasis-high" => {
                let sands = planet.sands().expect("a world with wind");
                let mut all = sands.oases(4000);
                println!("{} hollows found", all.len());
                // The larger ones that hold water.
                all.sort_by(|a, b| (b.deep).total_cmp(&a.deep));
                let mut wet = all.iter().filter(|o| {
                    planet
                        .ground_and_water(o.at, 4.0)
                        .1
                        .is_some_and(|w| w.deep > 0.5)
                });
                let Some(own) = wet.nth(number * 9) else {
                    println!("no {of}");
                    continue;
                };
                println!("water {:.0} m down, {:.1} m deep", own.down, own.deep);
                let way = own.at.any_orthonormal_vector();
                let far = if of == "oasis" { 0.0 } else { 520.0 };
                let mut from = off(own.at, way, far);
                if of == "oasis" {
                    // To its shore.
                    for k in 1..200 {
                        from = off(own.at, way, 6.0 * f64::from(k));
                        let water = planet.ground_and_water(from, 2.0).1;
                        if water.is_none_or(|w| w.deep < -1.2) {
                            break;
                        }
                    }
                }
                (from, if of == "oasis" { 1.7 } else { 110.0 }, own.at, 0.0)
            }
            // `forest`, from within; `edge`, from open ground beside one.
            "fairy" => {
                // From some metres off, over the ring.
                let sort = number % 5;
                let found = (0..400_000u32).find_map(|k| {
                    let y = 0.93 - 1.86 * f64::from(k * 31 % 400_000) / 400_000.0;
                    let a = 2.399_963 * f64::from((u64::from(k) * 7919 % 400_000) as u32);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    planet
                        .fairy_rings(d, 400.0)
                        .into_iter()
                        .find(|r| r.sort == tc_worldgen::fairy::Sort::ALL[sort] && r.radius > 1.6)
                });
                let Some(ring) = found else {
                    println!("no ring");
                    continue;
                };
                println!("{ring:?}");
                let foot = ring.middle.normalize();
                let side = foot.any_orthonormal_vector();
                let away = ring.radius + 1.6;
                let from = (foot + side * (away / radius)).normalize();
                (from, 1.5, foot, 0.0)
            }
            "forest" | "edge" | "fungal" => {
                let fungal = of == "fungal";
                let tall = |d: DVec3| -> (usize, usize, Vec<DVec3>) {
                    let id = tc_worldgen::PatchId::containing(d, 17);
                    let patch = tc_worldgen::PatchData::generate(&planet, id);
                    let feet: Vec<DVec3> = patch
                        .plants
                        .iter()
                        .filter(|p| p.height > 0.7)
                        .map(|p| patch.center + glam::Vec3::from(p.offset).as_dvec3())
                        .collect();
                    // Trees; or, where these are asked for, great fungi.
                    let trees = patch
                        .plants
                        .iter()
                        .filter(|p| {
                            if fungal {
                                p.kind().build == tc_worldgen::flora::Build::Cap
                            } else {
                                p.height > 6.0
                            }
                        })
                        .count();
                    let rocks = planet.rocks_near(d, 40.0);
                    (trees, rocks.iter().filter(|r| r.high > 1.4).count(), feet)
                };
                // One of each climate in turn, from cold to hot.
                const WARM: [(f32, f32); 5] = [
                    (-3.0, 5.0),
                    (5.0, 11.0),
                    (11.0, 17.0),
                    (17.0, 23.0),
                    (23.0, 32.0),
                ];
                let (low, high) = WARM[number % 5];
                let mut over = number / 5;
                let found = (0..90_000u32).find_map(|k| {
                    let y = 0.93 - 1.86 * f64::from(k * 31 % 90_000) / 90_000.0;
                    let a = 2.399_963 * f64::from(k * 7919 % 90_000);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    let h = planet.height(d, 200.0);
                    if h.value < 8.0 || h.slope.length() / radius > 0.45 {
                        return None;
                    }
                    let c = planet.climate(d, h.value as f32);
                    if c.rain < 0.42 || !(low..high).contains(&c.warmth) {
                        return None;
                    }
                    let (trees, rocks, feet) = tall(d);
                    if trees < if fungal { 220 } else { 14 } {
                        return None;
                    }
                    let east = d.any_orthonormal_vector();
                    let north = d.cross(east);
                    let to =
                        |far: f64, turn: f64| off(d, east * turn.cos() + north * turn.sin(), far);
                    // The spot, of many, that is freest of leaves and stems.
                    let free = |at: DVec3, feet: &[DVec3]| {
                        let p = at * (radius + planet.height(at, 2.0).value);
                        feet.iter().map(|f| f.distance(p)).fold(9.0, f64::min)
                    };
                    let freest = |mid: DVec3, feet: &[DVec3]| {
                        (0..90)
                            .map(|i| {
                                let turn = 2.4 * f64::from(i);
                                let far = 2.6 * f64::from(i).sqrt();
                                off(mid, east * turn.cos() + north * turn.sin(), far)
                            })
                            .max_by(|a, b| free(*a, feet).total_cmp(&free(*b, feet)))
                            .unwrap_or(mid)
                    };
                    let (from, look) = if of == "fungal" {
                        (freest(d, &feet), off(d, east, 30.0))
                    } else if of == "forest" {
                        if rocks == 0 {
                            return None;
                        }
                        let from = freest(d, &feet);
                        let rock = planet
                            .rocks_near(d, 40.0)
                            .into_iter()
                            .max_by(|a, b| a.high.total_cmp(&b.high))?;
                        (from, rock.foot.normalize())
                    } else {
                        // Out of the wood: where hardly a tree is left.
                        let open = (0..12).find_map(|i| {
                            let turn = f64::from(i) * std::f64::consts::FRAC_PI_6;
                            let at = to(95.0, turn);
                            let there = tall(at);
                            let dry = planet
                                .ground_and_water(at, 4.0)
                                .1
                                .is_none_or(|w| w.deep < -0.5);
                            (there.0 <= 2 && dry && planet.height(at, 30.0).value > 3.0)
                                .then_some((at, there.2))
                        })?;
                        (freest(open.0, &open.1), off(d, east, 30.0))
                    };
                    if over > 0 {
                        over -= 1;
                        return None;
                    }
                    println!(
                        "{trees} trees, {rocks} rocks, {:.0} degrees, rain {:.2}",
                        c.warmth, c.rain
                    );
                    Some((from, look))
                });
                let Some((from, look)) = found else {
                    println!("no {of}");
                    continue;
                };
                // What grows close by, by kind.
                let level = (0..tc_worldgen::PatchId::MAX_LEVEL)
                    .find(|l| {
                        let id = tc_worldgen::PatchId::containing(from, *l);
                        tc_worldgen::flora::cells_across(radius, id)
                            .is_some_and(|c| c <= tc_worldgen::flora::FULL_WITHIN / 2)
                    })
                    .unwrap_or(18);
                let id = tc_worldgen::PatchId::containing(from, level);
                let patch = tc_worldgen::PatchData::generate(&planet, id);
                let mut kinds = std::collections::BTreeMap::new();
                for p in &patch.plants {
                    *kinds.entry(p.kind().name).or_insert(0) += 1;
                }
                println!("on the patch there (level {level}): {kinds:?}");
                {
                    let p = &patch.points[2112];
                    let steep = 0.0;
                    let climate = tc_worldgen::biome::Climate {
                        warmth: p.climate[0],
                        rain: p.climate[1],
                        strange: p.climate[2],
                        crystal: p.climate[3],
                        pocket: p.climate[4],
                        kind: p.climate[5],
                    };
                    let rows = tc_worldgen::ground::amounts(climate, p.height, steep);
                    for (l, a) in tc_worldgen::ground::LAYERS.iter().zip(rows) {
                        if a > 0.01 {
                            println!("  {} {a:.2}", l.name);
                        }
                    }
                }
                (from, 1.7, look, 1.2)
            }
            // Walls with a ledge along them, with one that leads to their top,
            // and with beds that reach out: from before them; `-on`: from the
            // ledge itself.
            "ledge" | "ledge-on" | "climb" | "climb-on" | "nose" | "hole" | "swarm"
            | "sea-holes" => {
                let mut left = number;
                let found = (0..400_000u32).find_map(|k| {
                    let y = 0.8 - 1.6 * f64::from(k) / 400_000.0;
                    let a = 2.399_963 * f64::from(k * 7919 % 400_000);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    let here = planet.height(d, 200.0);
                    if !(5.0..1800.0).contains(&here.value)
                        || here.slope.length() / radius < 0.25
                        || !mild(d)
                    {
                        return None;
                    }
                    let wall = planet.cliffs_near(d, 300.0).into_iter().find(|w| {
                        let (ledge, noses) = planet.ledges(w);
                        w.high > if of == "sea-holes" { 14.0 } else { 24.0 }
                            && match of.trim_end_matches("-on") {
                                "nose" => noses.iter().any(|n| n.juts > 4.0),
                                "hole" => planet
                                    .holes_in(w)
                                    .iter()
                                    .any(|h| h.deep > 7.0 && h.up > 0.25),
                                "sea-holes" => {
                                    let wind = world.weather.belt_wind(w.middle().normalize());
                                    w.shore && planet.swarms(w, wind).len() > 5
                                }
                                "swarm" => {
                                    let wind = world.weather.belt_wind(w.middle().normalize());
                                    planet.swarms(w, wind).len() > 7
                                }
                                "climb" => ledge.is_some_and(|l| l.climbs()),
                                _ => ledge.is_some_and(|l| !l.climbs()),
                            }
                    })?;
                    if left > 0 {
                        left -= 1;
                        return None;
                    }
                    Some(wall)
                });
                let Some(wall) = found else {
                    println!("no {of}");
                    continue;
                };
                println!("{:.0} m high, {:?}", wall.high, planet.ledges(&wall));
                let middle = wall.middle().normalize();
                let deepest = planet
                    .holes_in(&wall)
                    .into_iter()
                    .filter(|h| h.up > 0.25)
                    .max_by(|a, b| a.deep.total_cmp(&b.deep));
                let swarm = || {
                    let wind = world.weather.belt_wind(middle);
                    planet.swarms(&wall, wind).first().copied()
                };
                let seen = match of {
                    "hole" => deepest,
                    "swarm" | "sea-holes" => swarm(),
                    _ => None,
                };
                if let Some(hole) = seen {
                    println!("{hole:?}");
                    // In the air before it, as one sees who flies there.
                    let place = planet.place_of(&wall, &hole);
                    let eye =
                        place + wall.ways[1] * (14.0 + 0.45 * wall.high) + wall.ways[0] * 12.0;
                    let over =
                        |p: DVec3| p.length() - radius - planet.height(p.normalize(), 1.0).value;
                    (
                        eye.normalize(),
                        over(eye) + 2.0,
                        place.normalize(),
                        over(place) + 1.0,
                    )
                } else if of.ends_with("-on") {
                    let way = planet.along_ledge(&wall, 40);
                    let (from, to) = (way[way.len() / 3], way[way.len() / 3 + 9]);
                    let over =
                        |p: DVec3| p.length() - radius - planet.height(p.normalize(), 1.0).value;
                    (
                        from.normalize(),
                        over(from) + 1.7,
                        to.normalize(),
                        over(to) + 1.2,
                    )
                } else {
                    let far = 0.55 * wall.reach() + 1.2 * wall.high;
                    let from = off(middle, wall.ways[1], far);
                    let from = off(from, wall.ways[0], 0.25 * wall.reach());
                    (from, 3.0, middle, 0.35 * wall.high)
                }
            }
            // One place, the same for ever, to judge the country by: from the
            // sky, from the floor of its wood, and from the top above it.
            "vista-sky" | "vista-wood" | "vista-top" => {
                let (wood, top) = VISTA;
                let (wood, top) = (wood.normalize(), top.normalize());
                let way = (top - wood).normalize();
                match of {
                    "vista-sky" => (off(wood, way, -2600.0), 2300.0, wood, 0.0),
                    "vista-wood" => (wood, 1.8, top, 0.35 * planet.height(top, 60.0).value),
                    _ => (top, 45.0, off(top, way, -30_000.0), 0.0),
                }
            }
            // The kinds of country that the plates make, each at a place of its
            // own that stays the same: from the sky, and from the ground.
            "land-sky" | "land" => {
                let Some(at) = LANDS.get(number) else {
                    continue;
                };
                let at = at.normalize();
                let grain = planet.grain(at).expect("a world with plates");
                // (Along the folds, a little aslant.)
                let across = grain.across.slope.normalize_or(at.any_orthonormal_vector());
                let way = (at.cross(across) + across * 0.55).normalize();
                match of {
                    "land-sky" => (off(at, way, -5200.0), 3600.0, off(at, way, 2500.0), 0.0),
                    _ => (at, 2.2, off(at, way, 9000.0), planet.height(at, 60.0).value),
                }
            }
            // Dead wood in the wood of `vista-…`: the place within some hundred
            // metres where most lies, then the next, and so on; seen by one
            // who stands before it.
            "deadwood" => {
                let wood = VISTA.0.normalize();
                let all = planet.dead_wood_near(wood, 260.0);
                let within = |at: DVec3| {
                    all.iter()
                        .filter(|p| p.to.distance(at) * radius < 9.0)
                        .count()
                };
                let mut best: Vec<_> = all.iter().filter(|p| p.long > 6.0).collect();
                best.sort_by_key(|p| std::cmp::Reverse(within(p.to)));
                // (Every sixth: or all would be of one tangle.)
                let Some(piece) = best.get(number * 6) else {
                    continue;
                };
                let at = piece.to;
                let way = at.any_orthonormal_vector();
                let turn = 1.1 * number as f64;
                let way = (way * turn.cos() + at.cross(way) * turn.sin()).normalize();
                println!("{} pieces within 9 m of a {:?}", within(at), piece.dead);
                // (From a little above: ferns stand as high as a trunk lies.)
                (off(at, way, -7.5), 3.2, at, 0.3)
            }
            // The floor of a country, seen by one who stands in it and looks
            // out: moist grassland (0), steppe (1), grass with trees where it
            // is hot (2), tundra (3), the floor of a wet wood (4), of a cold
            // wood (5), hot desert (6). Tens: the next such place.
            "grass" | "grass-high" => {
                use tc_worldgen::flora::Stand;
                let mut left = number / 10;
                let found = (0..20_000u32).find_map(|k| {
                    let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 20_000.0;
                    let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
                    let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
                    let g = planet.height(to, 30.0);
                    if g.value < 20.0 || g.slope.length() / radius > 0.12 {
                        return None;
                    }
                    let c = planet.climate(to, g.value as f32);
                    let amounts = tc_worldgen::ground::amounts(c, g.value as f32, 0.0);
                    let layers = tc_worldgen::ground::LAYERS.iter().zip(&amounts);
                    let wooded: f32 = (layers.clone())
                        .filter(|(l, _)| l.stand == Stand::Trees)
                        .map(|(_, a)| *a)
                        .sum();
                    // (Not on odd ground, which has its own look.)
                    let odd: f32 = layers
                        .filter(|(l, _)| l.cover.is_some() || l.liquid.is_some())
                        .map(|(_, a)| *a)
                        .sum();
                    let (rain, warm) = (c.rain, c.warmth);
                    let fits = odd < 0.05
                        && match number % 10 {
                            0 => {
                                wooded < 0.1
                                    && (0.42..0.6).contains(&rain)
                                    && (4.0..18.0).contains(&warm)
                            }
                            1 => {
                                wooded < 0.1
                                    && (0.24..0.36).contains(&rain)
                                    && (4.0..18.0).contains(&warm)
                            }
                            2 => wooded < 0.35 && (0.28..0.45).contains(&rain) && warm > 21.0,
                            3 => wooded < 0.1 && rain > 0.3 && (-9.0..-2.0).contains(&warm),
                            4 => wooded > 0.7 && rain > 0.6 && warm > 5.0,
                            // (Bare hot ground, for the air that trembles over it.)
                            6 => wooded < 0.02 && rain < 0.12 && warm > 24.0,
                            _ => wooded > 0.7 && warm < 4.0,
                        };
                    if !fits {
                        return None;
                    }
                    if left > 0 {
                        left -= 1;
                        return None;
                    }
                    println!("rain {rain:.2}, {warm:.0} degrees, {wooded:.2} wooded");
                    Some(to)
                });
                let Some(at) = found else {
                    println!("none found");
                    continue;
                };
                let way = at.any_orthonormal_vector();
                if of == "grass-high" {
                    (off(at, way, -260.0), 160.0, at, 0.0)
                } else {
                    (at, 1.7, off(at, way, 60.0), 1.0)
                }
            }
            // A fire that is burning, half way through: seen from beside its
            // head (0 by day, 1 by night), from before it (2, 3), from above
            // (4, 5). Tens: the next fire.
            "fire" => {
                let night = number % 2 == 1;
                const YEAR: f64 = 31_557_600.0;
                // (The fires of the next lifetime, to be on this side of the
                // clock's beginning.)
                planet.set_years(tc_worldgen::burns::LIFETIME);
                let mut seen = std::collections::BTreeSet::new();
                let found = (0..60_000u32)
                    .filter_map(|k| {
                        let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 60_000.0;
                        let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
                        let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
                        if planet.unwatered(to, 400.0).value < 5.0 {
                            return None;
                        }
                        let burn = planet.burns_near(to, 600.0).into_iter().find(|b| {
                            let when = (b.began + 0.5 * b.lasts) * YEAR;
                            let sun = world.heavens.at(when).sun.dot(b.at);
                            b.began > 0.0
                                && b.reach[0] > 250.0
                                && if number % 10 >= 6 {
                                    // (In a wood: there it can climb into the crowns.)
                                    b.hot > 0.45 && planet.climate(b.at, 0.0).rain > 0.55
                                } else {
                                    (0.3..0.6).contains(&b.hot)
                                }
                                && if night { sun < -0.2 } else { sun > 0.35 }
                        })?;
                        seen.insert(burn.at.to_array().map(f64::to_bits))
                            .then_some(burn)
                    })
                    .nth(number / 10);
                let Some(burn) = found else {
                    println!("none found");
                    continue;
                };
                let when = (burn.began + 0.5 * burn.lasts) * YEAR;
                println!(
                    "a fire {:.2} hot that runs {:.0} m before the wind in {:.1} hours, half way through",
                    burn.hot,
                    burn.reach[0],
                    burn.lasts * YEAR / 3600.0
                );
                fire_at = Some(when);
                let before = burn.before();
                let head = off(burn.at, before, 0.5 * f64::from(burn.reach[0]));
                let aside = burn.at.cross(before);
                match if number >= 100 { 9 } else { number % 10 / 2 } {
                    // (From 300 on: under its smoke, 250 m before its head,
                    // looking at the sun through it.)
                    9 if number >= 300 => {
                        let sun = world.heavens.at(when).sun;
                        let stand = off(head, before, 250.0);
                        let high = sun.dot(stand).clamp(0.05, 0.95);
                        let flat = sun.reject_from(stand).normalize_or_zero();
                        (
                            stand,
                            1.7,
                            off(stand, flat, 1000.0),
                            1000.0 * high / (1.0 - high * high).sqrt(),
                        )
                    }
                    // (From 100 on: from well aside of the wind, outside its smoke,
                    // looking at the fire and up its column.)
                    // (From 200 on, from 6 km, over the trees.)
                    9 if number >= 200 => (
                        off(head, aside, 6000.0),
                        80.0,
                        off(head, before, 400.0),
                        600.0,
                    ),
                    9 => (
                        off(head, aside, 450.0),
                        30.0,
                        off(head, before, 150.0),
                        120.0,
                    ),
                    0 => (off(off(head, before, 5.0), aside, 3.0), 1.7, head, 1.2),
                    // (A fire in a wood, from beside it just behind its front: there
                    // the trees are that it climbs.)
                    // (Within what has burnt, some way behind the front, looking
                    // back over it: the trees it climbed and those it only scorched.)
                    4 => (off(head, before, -18.0), 1.8, off(head, before, -45.0), 5.0),
                    3 => (
                        off(off(head, before, -6.0), aside, 22.0),
                        1.8,
                        off(head, before, -14.0),
                        6.0,
                    ),
                    1 => (off(head, before, 45.0), 1.8, head, 3.0),
                    _ => (
                        off(head, before, 160.0),
                        110.0,
                        off(burn.at, before, 0.25 * f64::from(burn.reach[0])),
                        0.0,
                    ),
                }
            }
            // Where fire went through of late, in wooded country: from within
            // (0), at its rim looking along it (1), from above (2), an older
            // one from within (3). Tens: the next burn.
            "burn" => {
                let old = number % 10 == 3;
                let mut seen = std::collections::BTreeSet::new();
                let found = (0..60_000u32)
                    .filter_map(|k| {
                        let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 60_000.0;
                        let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
                        let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
                        let high = planet.unwatered(to, 400.0).value;
                        if high < 5.0 {
                            return None;
                        }
                        let c = planet.climate(to, high as f32);
                        if c.rain < 0.36 {
                            return None;
                        }
                        let burn = planet.burns_near(to, 600.0).into_iter().find(|b| {
                            b.farthest() > 250.0
                                && b.hot > 0.5
                                && if old {
                                    (0.15..0.4).contains(&b.since)
                                } else {
                                    b.since < 0.03
                                }
                        })?;
                        seen.insert(burn.at.to_array().map(f64::to_bits))
                            .then_some(burn)
                    })
                    .nth(number / 10);
                let Some(burn) = found else {
                    println!("none found");
                    continue;
                };
                println!(
                    "a burn {:.2} old, {:.2} hot, that ran {:.0} m before the wind and {:.0} m at most",
                    burn.since,
                    burn.hot,
                    burn.reach[0],
                    burn.farthest()
                );
                let at = burn.at;
                let way = at.any_orthonormal_vector();
                let far = f64::from(burn.reach[0]);
                match number % 10 {
                    1 => {
                        // Out along the first way to where it ends.
                        let towards = (0..40)
                            .map(|k| off(at, way, far * 1.5 * f64::from(k) / 40.0))
                            .rev()
                            .find(|to| planet.burnt(*to).is_some())
                            .unwrap_or(at);
                        (off(towards, way, -25.0), 2.2, off(towards, way, 30.0), 0.5)
                    }
                    2 => {
                        // From its side, over the middle of its run.
                        let before = burn.before();
                        let middle = off(at, before, 0.5 * far);
                        let aside = at.cross(before);
                        (off(middle, aside, -0.8 * far), 0.7 * far, middle, 0.0)
                    }
                    _ => (off(at, way, -30.0), 1.9, off(at, way, 30.0), 1.5),
                }
            }
            // The great bird's lair, the first met on a walk round the high
            // country: from before its mouth (0), from within towards the
            // nest (1), from the nest towards the light (2), from above its
            // shaft (3), down into the nest (4). Tens: the next lair.
            "lair" | "lair-far" => {
                let mut seen = std::collections::BTreeSet::new();
                let found = (0..60_000u32)
                    .filter_map(|k| {
                        let y = 0.95 - 1.9 * (f64::from(k) + 0.5) / 60_000.0;
                        let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
                        let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
                        if planet.unwatered(to, 400.0).value < tc_worldgen::walls::lair::HIGH {
                            return None;
                        }
                        let id = tc_worldgen::PatchId::containing(to, 13);
                        if !seen.insert((id.face as u8, id.x / 3, id.y / 3)) {
                            return None;
                        }
                        (*planet.lair_by(id)).clone()
                    })
                    .nth(number / 10);
                let Some(lair) = found else {
                    println!("none found");
                    continue;
                };
                let wall = planet.wall_in(lair.wall).expect("its wall");
                let hole = lair.hole;
                let mouth = planet.place_of(&wall, &hole);
                let (nest, wide) = planet.lair_nest(&wall).expect("a nest");
                println!(
                    "a lair {:.0} m wide, {:.0} m high, {:.0} m deep in a cliff of {:.0} m, its floor {:.0} m up; a nest {wide:.1} m wide; shaft {:.1} m; cave {:?}",
                    2.0 * hole.half,
                    hole.tall,
                    hole.deep,
                    wall.high,
                    wall.high * hole.up,
                    2.0 * hole.shaft,
                    lair.cave.is_some()
                );
                let out = wall.ways[1];
                let floor = mouth.length() - radius;
                let over = |at: DVec3, high: f64| {
                    let to = at.normalize();
                    (to, high - world.true_height(to))
                };
                let (from, high, to) = match (of, number % 10) {
                    ("lair-far", _) => (mouth + out * 160.0, floor + 20.0, mouth),
                    (_, 0) => (mouth + out * 32.0, floor + 5.0, mouth),
                    (_, 1) => (mouth - out * 1.0, floor + 2.6, nest),
                    // The egg, from over the nest's rim.
                    (_, 4) => (nest + (mouth - nest).normalize() * 2.6, floor + 3.0, nest),
                    (_, 2) => (nest + (mouth - nest) * 0.15, floor + 3.6, mouth),
                    _ => (nest + out * 3.0, nest.length() - radius + wall.high, nest),
                };
                let (from, high) = over(from, high);
                let at = to.normalize();
                (
                    from,
                    high,
                    at,
                    to.length() - radius - world.true_height(at) + 1.0,
                )
            }
            // What beasts built: by number termite spires, termite domes, ant
            // hills, mole hills, nests of reeds, nests of sticks, combs of bees, holes of bees; the
            // first place met on a walk round the world where several stand. With
            // ten more, from as near as one would kneel to look. `TC_HOUR=22` for
            // the hour that they keep, on a warm day, `TC_FRAMES` to see those that live there move.
            "homes" => {
                use tc_worldgen::flora::Home;
                let (wanted, least) = [
                    (Home::Spire, 2),
                    (Home::Dome, 2),
                    (Home::AntHill, 2),
                    (Home::MoleHill, 6),
                    (Home::ReedNest, 1),
                    (Home::StickNest, 1),
                    (Home::Combs, 1),
                    (Home::BeeHole, 1),
                ][number % 10 % 8];
                let close = number >= 10;
                let bees = matches!(wanted, Home::Combs | Home::BeeHole);
                let found = (0..40_000u32).find_map(|k| {
                    let y = 0.92 - 1.84 * (f64::from(k) + 0.5) / 40_000.0;
                    let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
                    let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
                    if planet.unwatered(to, 400.0).value < 5.0 {
                        return None;
                    }
                    if bees {
                        let c = planet.climate(to, 200.0);
                        let hot = wanted == Home::Combs;
                        if c.rain < 0.55
                            || !(9.0..28.0).contains(&c.warmth)
                            || hot != (c.warmth > 20.0)
                        {
                            return None;
                        }
                        let hives = (planet.hive_patches(to, 30.0).into_iter())
                            .flat_map(|p| planet.hives_of(p))
                            .filter(|h| h.home == wanted);
                        let mut hives = hives;
                        return hives.next().map(|h| (h.foot.normalize(), 1, 0.6));
                    }
                    let all = planet.homes_near(to, 70.0);
                    let of: Vec<_> = all.iter().filter(|p| p.home == wanted).collect();
                    let first = *of.first()?;
                    let by = of
                        .iter()
                        .filter(|p| p.to.distance(first.to) * radius < 25.0)
                        .count();
                    (by >= least).then_some((first.to, by, first.tall))
                });
                let Some((at, by, tall)) = found else {
                    println!("none found");
                    continue;
                };
                println!("{by} of {wanted:?} together, the first {tall:.1} m tall");
                let way = at.any_orthonormal_vector();
                if bees {
                    // From before them: whichever side of the tree that is.
                    let hive = (planet.hive_patches(at, 5.0).into_iter())
                        .flat_map(|p| planet.hives_of(p))
                        .min_by(|a, b| {
                            let off =
                                |h: &tc_worldgen::tenants::House| h.foot.normalize().distance(at);
                            off(a).total_cmp(&off(b))
                        })
                        .expect("the same combs");
                    let out = hive.faces().unwrap_or(way);
                    let hangs = hive.foot.length() - radius - planet.height(at, 1.0).value;
                    let back = if close { 1.6 } else { 5.0 };
                    let from = off(at, out, back);
                    let falls = planet.height(from, 1.0).value - planet.height(at, 1.0).value;
                    (from, (hangs + 0.3 - falls).max(0.5), at, hangs + 0.3)
                } else if wanted == Home::StickNest {
                    // From the air before the wall: where the ground is lowest.
                    let nest = planet
                        .homes_near(at, 2.0)
                        .iter()
                        .find(|p| p.home == wanted)
                        .map_or(0.0, |p| p.high);
                    let (from, ground) = (0..12)
                        .map(|k| {
                            let turn = f64::from(k) * std::f64::consts::TAU / 12.0;
                            let to = (way * turn.cos() + at.cross(way) * turn.sin()).normalize();
                            let from = off(at, to, if close { 3.2 } else { 7.0 });
                            (from, planet.height(from, 2.0).value)
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .expect("twelve");
                    (
                        from,
                        nest - ground + 1.6,
                        at,
                        nest - planet.height(at, 2.0).value,
                    )
                } else {
                    let back = if close {
                        0.9 + 0.5 * f64::from(tall)
                    } else if tall > 1.5 {
                        11.0
                    } else {
                        5.5
                    };
                    let high = if close { 0.75 } else { 1.7 };
                    (off(at, way, -back), high, at, if close { 0.1 } else { 0.6 })
                }
            }
            // A pond in wet country near the wood of `vista-…`: the nearest, the
            // next, and so on.
            "pond" => {
                let wood = VISTA.0.normalize();
                let mut all = planet.ponds_near(wood, 6000.0);
                all.sort_by(|a, b| a.at.distance(wood).total_cmp(&b.at.distance(wood)));
                let Some(pond) = all.get(number) else {
                    continue;
                };
                println!(
                    "a pond {:.0} m long, {:.1} m deep",
                    2.0 * pond.long,
                    pond.deep
                );
                let way = pond.at.any_orthonormal_vector();
                (off(pond.at, way, -(pond.long + 14.0)), 2.6, pond.at, 0.0)
            }
            // Where small volcanoes stand most thickly.
            "cones-sky" | "cones" => {
                let all = &planet.cones().all;
                let near = |c: DVec3| {
                    all.iter()
                        .filter(move |o| o.at.distance(c) * radius < 9000.0)
                };
                // (The thickest of all; with a number, the thickest among trees.)
                let wooded = |c: DVec3| {
                    let air = planet.climate(c, planet.height(c, 400.0).value as f32);
                    air.rain > 0.55 && air.warmth > 9.0
                };
                let Some(most) = (all.iter().step_by(5))
                    .filter(|c| c.wide > 700.0 && c.age < 1.0)
                    .filter(|c| number == 0 || wooded(c.at))
                    .max_by_key(|c| near(c.at).count())
                else {
                    continue;
                };
                let at = most.at;
                let way = at.any_orthonormal_vector();
                match of {
                    "cones-sky" => (off(at, way, -6500.0), 2400.0, at, 0.0),
                    _ => (
                        off(at, way, -1500.0),
                        2.2,
                        at,
                        planet.height(at, 60.0).value + 60.0,
                    ),
                }
            }
            // A place for each of some countries, found by what lies there.
            "country" => {
                const COUNTRIES: [&str; 6] = [
                    "Land before trees",
                    "Coal swamp",
                    "Mammoth steppe",
                    "Tar lake",
                    "Fungal forest",
                    "Equatorial savanna",
                ];
                let Some(wanted) = COUNTRIES.get(number) else {
                    continue;
                };
                let found = (0..120_000u32).find_map(|k| {
                    let y = 0.96 - 1.92 * f64::from(k * 7919 % 120_000) / 120_000.0;
                    let a = 2.399_963 * f64::from(k * 7919 % 120_000);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    let wide = planet.unwatered(d, 60.0);
                    if wide.value < 20.0 || wide.slope.length() / radius > 0.06 {
                        return None;
                    }
                    // (In the midst of it, and not at its edge.)
                    let way = d.any_orthonormal_vector();
                    let is = |d: DVec3| {
                        let h = planet.height(d, 30.0).value as f32;
                        let c = planet.climate(d, h);
                        let zone = tc_worldgen::biome::zone(c.warmth);
                        let cover = tc_worldgen::biome::cover(c, h, 0.02);
                        tc_worldgen::biome::name(zone, cover, h) == *wanted
                    };
                    let all = [0.0, 120.0, 300.0].iter().all(|far| is(off(d, way, *far)));
                    all.then_some((d, way))
                });
                let Some((at, way)) = found else { continue };
                (at, 2.6, off(at, way, 300.0), 0.0)
            }
            // Over mountains, five kilometres up.
            "high" => {
                let mut left = number;
                let found = (0..60_000u32).find_map(|k| {
                    let y = 0.7 - 1.4 * f64::from(k) / 60_000.0;
                    let a = 2.399_963 * f64::from(k * 7919 % 60_000);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    let here = planet.height(d, 1500.0);
                    if here.value < 900.0 || here.slope.length() / radius < 0.25 {
                        return None;
                    }
                    if left > 0 {
                        left -= 1;
                        return None;
                    }
                    Some(d)
                });
                let Some(at) = found else { continue };
                let way = at.any_orthonormal_vector();
                (at, 5000.0, off(at, way, 9000.0), 0.0)
            }
            // A steep hillside with what stands out of it.
            "hill" => {
                let mut left = number;
                let found = (0..60_000u32).find_map(|k| {
                    let y = 0.8 - 1.6 * f64::from(k) / 60_000.0;
                    let a = 2.399_963 * f64::from(k * 7919 % 60_000);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    let here = planet.height(d, 200.0);
                    if here.value < 5.0 || here.slope.length() / radius < 0.4 || !mild(d) {
                        return None;
                    }
                    let own = planet.tall_near(d, 300.0);
                    let many = |o: &&std::sync::Arc<tc_worldgen::outcrops::Outcrop>| {
                        format!("{:?}", o.tall) == "Some(Shoulder)"
                    };
                    if own.iter().filter(many).count() < 4 {
                        return None;
                    }
                    if left > 0 {
                        left -= 1;
                        return None;
                    }
                    own.iter()
                        .filter(many)
                        .for_each(|o| println!("{}", o.told()));
                    own.iter()
                        .filter(many)
                        .max_by(|a, b| a.reach().total_cmp(&b.reach()))
                        .cloned()
                });
                let Some(own) = found else {
                    println!("no {of}");
                    continue;
                };
                let at = own.middle().normalize();
                let down = -planet.height(at, 30.0).slope.normalize_or_zero();
                let from = off(at, down, own.reach() + 45.0);
                let from = off(from, at.cross(down), 30.0);
                (from, 12.0, at, 0.5 * own.high())
            }
            // `tall-tor`, `tall-spires`, `tall-pillars`, `tall-lone`,
            // `tall-stack`, `tall-perched`: the great ones.
            tall if tall.starts_with("tall-") => {
                let which = tall.trim_start_matches("tall-");
                let mut left = number;
                let found = (0..60_000u32).find_map(|k| {
                    let y = 0.85 - 1.7 * f64::from(k) / 60_000.0;
                    let a = 2.399_963 * f64::from(k * 7919 % 60_000);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    let h = planet.height(d, 400.0).value;
                    if h < 5.0 && which != "stack" || !(-60.0..4000.0).contains(&h) {
                        return None;
                    }
                    let own = planet.tall_near(d, 400.0).into_iter().find(|o| {
                        o.tall
                            .is_some_and(|t| format!("{t:?}").to_lowercase() == which)
                    })?;
                    let rain = planet.climate(d, h as f32).rain;
                    if left > 0 || rain > 0.4 && which != "stack" {
                        left -= usize::from(left > 0);
                        return None;
                    }
                    Some(own)
                });
                let Some(own) = found else {
                    println!("no {of}");
                    continue;
                };
                println!("{}", own.told());
                let at = own.middle().normalize();
                let way = (0..96)
                    .map(|k| world.heavens.at(world.clock() + f64::from(k) * 900.0).sun)
                    .find(|sun| sun.dot(at) > 0.55)
                    .unwrap_or(at);
                let across = at.cross(way).normalize_or(at.any_orthonormal_vector());
                let way = (way.reject_from(at).normalize_or(across) + 0.6 * across).normalize();
                let high = own.high().max(5.0);
                (off(at, way, own.reach() + 0.9 * high), 1.7, at, 0.45 * high)
            }
            // `crag-granite`, `crag-basalt` and so on: rock that stands out
            // of the ground, from beside it.
            crag if crag.starts_with("crag-") => {
                let from_over = crag.ends_with("-over");
                // (`wet-`: where it is green. Otherwise where no tree hides it.)
                let wet = crag.contains("-wet-");
                let kind = crag
                    .trim_start_matches("crag-")
                    .trim_start_matches("wet-")
                    .trim_end_matches("-over");
                let mut left = number;
                let found = (0..60_000u32).find_map(|k| {
                    let y = 0.85 - 1.7 * f64::from(k) / 60_000.0;
                    let a = 2.399_963 * f64::from(k * 7919 % 60_000);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    if planet.height(d, 400.0).value < 30.0 {
                        return None;
                    }
                    let near = planet.outcrops_near(d, 45.0);
                    let own = near
                        .into_iter()
                        .max_by(|a, b| a.high().total_cmp(&b.high()))?;
                    let h = planet.height(d, 30.0).value;
                    let rain = planet.climate(d, h as f32).rain;
                    if terracognita::rock_lab::name(own.kind()) != kind
                        || own.high() < 3.2
                        || (rain > 0.33) != wet
                        || own.nooks() < 3
                    {
                        return None;
                    }
                    if left > 0 {
                        left -= 1;
                        return None;
                    }
                    Some(own)
                });
                let Some(own) = found else {
                    println!("no {of}");
                    continue;
                };
                println!("{}", own.told());
                let at = own.middle().normalize();
                // From the side that the sun is on, as the clock below has it.
                let way = (0..96)
                    .map(|k| world.heavens.at(world.clock() + f64::from(k) * 900.0).sun)
                    .find(|sun| sun.dot(at) > 0.55)
                    .unwrap_or(at);
                let across = at.cross(way).normalize_or(at.any_orthonormal_vector());
                let way = (way.reject_from(at).normalize_or(across) + 0.6 * across).normalize();
                let (far, high) = if from_over { (14.0, 13.0) } else { (5.0, 1.7) };
                (off(at, way, own.reach() + far), high, at, 1.5)
            }
            // `rocks-granite`, `rocks-sandstone` and so on.
            rock if rock.starts_with("rocks-") => {
                use tc_worldgen::boulders::{BOULDERS, STONES, shapes};
                let kind = rock.trim_start_matches("rocks-");
                let mut left = number;
                let mut looked = (0usize, 0usize, 0usize);
                let found = (0..60_000u32).find_map(|k| {
                    let y = 0.85 - 1.7 * f64::from(k) / 60_000.0;
                    let a = 2.399_963 * f64::from(k * 7919 % 60_000);
                    let r = (1.0 - y * y).sqrt();
                    let d = DVec3::new(r * a.sin(), y, r * a.cos());
                    if planet.height(d, 400.0).value < 30.0 {
                        return None;
                    }
                    let near = planet.rocks_near(d, 45.0);
                    looked.0 += 1;
                    looked.1 += near.len();
                    looked.2 += usize::from(!near.is_empty());
                    let own = near.iter().max_by(|a, b| a.high.total_cmp(&b.high))?;
                    let is = terracognita::rock_lab::name(shapes()[own.shape].rock.kind) == kind;
                    if !is || own.high < 0.9 || own.shape % (BOULDERS + STONES) >= BOULDERS {
                        return None;
                    }
                    if left > 0 {
                        left -= 1;
                        return None;
                    }
                    Some((*own, near.len()))
                });
                println!(
                    "{} places on land: rocks at {}, {:.1} to a place",
                    looked.0,
                    looked.2,
                    looked.1 as f64 / looked.0.max(1) as f64
                );
                let Some((own, others)) = found else {
                    println!("no {of}");
                    continue;
                };
                println!("{:.1} m high, {others} round it", own.high);
                let at = own.foot.normalize();
                let way = at.any_orthonormal_vector();
                (off(at, way, 2.6 * own.high + 4.0), 1.7, at, 0.35 * own.high)
            }
            // The world beneath: `below-shore`, `below-wood`, `below-high`.
            below if below.starts_with("below") => {
                let began = std::time::Instant::now();
                let mut there = planet::PlanetWorld::beneath(
                    &gpu,
                    OffscreenTarget::FORMAT,
                    world.going(&config.terrain),
                );
                let towards = {
                    let y = 0.7 * (f64::from(number as u32) * 0.618_034 + 0.31).fract() - 0.2;
                    let t = f64::from(number as u32) * 2.399_963 + 1.0;
                    let r = (1.0 - y * y).sqrt();
                    DVec3::new(r * t.sin(), y, r * t.cos())
                };
                let mut eye = there.shore_below(towards);
                let up = eye.pos.0.normalize();
                if below.ends_with("wood") {
                    eye.heading = -eye.heading;
                    let to = (eye.pos.0 + eye.heading * 160.0).normalize();
                    let high = there.true_height(to);
                    eye.pos = tc_coords::WorldPos(to * (there.planet.radius + high + 1.7));
                } else if below.ends_with("high") {
                    eye.pos = eye.pos.offset(up * 130.0);
                }
                there.time = 100.0;
                let view = eye.view(up, 70.0);
                let pixels =
                    headless::draw_planet(&gpu, &mut there, &view, size).expect("a picture");
                save(&format!("{out}/{of}-{number}.png"), size, &pixels);
                println!(
                    "  {of} in {:.0} s: {}",
                    began.elapsed().as_secs_f64(),
                    there.biome(eye.pos)
                );
                continue;
            }
            // `cave-lime`, `cave-lime-in`, `cave-lime-hall`, and so on.
            cave if cave.starts_with("cave-") => {
                use planet::InCave;
                // `cave-any-lake~16`: with sixteen times the usual water.
                let (cave, water) = match cave.split_once('~') {
                    Some((cave, water)) => (cave, water.parse().ok()),
                    None => (cave, None),
                };
                world.flood_by_hand = water;
                let mut words = cave.split('-').skip(1);
                let cause = tc_worldgen::caves::Cause::called(words.next().unwrap_or(""));
                let spot = match words.next() {
                    Some("in") => InCave::Passage,
                    Some("hall") => InCave::Hall,
                    Some("wall") => InCave::Writing,
                    Some("grown") => InCave::Grown,
                    Some("lake") => InCave::Lake,
                    Some("fall") => InCave::Fall,
                    // By its country: `ruin`, `sour1`, `slime2`, ...
                    Some(word)
                        if country(word.trim_end_matches(|c: char| c.is_ascii_digit()))
                            .is_some() =>
                    {
                        let bare = word.trim_end_matches(|c: char| c.is_ascii_digit());
                        InCave::Country(
                            country(bare).expect("it was just asked"),
                            word[bare.len()..].parse().unwrap_or(0),
                        )
                    }
                    // `dry3`: the fourth largest of its dry rooms far down.
                    Some(room) if room.starts_with("dry") => {
                        InCave::Dry(room[3..].parse().unwrap_or(0))
                    }
                    _ => InCave::Mouth,
                };
                let began = std::time::Instant::now();
                // (`TC_CAVE=x,y,z` looks from there: the example `delve` tells
                // where the deep ones are.)
                let from = std::env::var("TC_CAVE")
                    .ok()
                    .and_then(|t| {
                        let v: Vec<f64> = t.split(',').filter_map(|x| x.parse().ok()).collect();
                        (v.len() == 3).then(|| glam::DVec3::new(v[0], v[1], v[2]).normalize())
                    })
                    .map_or(world.viewpoints[4].camera.pos, |d| {
                        tc_coords::WorldPos(d * world.planet.radius)
                    });
                let Some((eye, note)) = world.cave_watch(from, cause, number, spot) else {
                    println!("no {of}");
                    continue;
                };
                println!("{note}; found in {:.1} s", began.elapsed().as_secs_f64());
                let up = eye.pos.0.normalize();
                let mut clock = world.clock();
                for hour in 0..24 {
                    let then = clock + f64::from(hour) * 3600.0;
                    if world.heavens.at(then).sun.dot(up) > 0.55 {
                        clock = then;
                        break;
                    }
                }
                world.set_clock(clock);
                world.time = 100.0;
                let view = eye.view(up, 70.0);
                let pixels =
                    headless::draw_planet(&gpu, &mut world, &view, size).expect("a picture");
                println!("  darkness {:.2}", world.darkness(eye.pos));
                save(&format!("{out}/{of}-{number}.png"), size, &pixels);
                println!("  {of} in {:.0} s", began.elapsed().as_secs_f64());
                println!("  {}", world.warmth_note(eye.pos));
                if std::env::var("TC_TIMES").is_ok() {
                    times(&gpu, &mut world, &eye);
                }
                if std::env::var("TC_SOUND").is_ok() {
                    hear(&mut world, &eye, &format!("{out}/{of}-{number}.wav"));
                }
                continue;
            }
            "gypsum" | "quartz" | "frost" | "glade" | "glass" => {
                let row = tc_worldgen::ground::LAYERS
                    .iter()
                    .position(|l| {
                        l.name.starts_with(match of {
                            "gypsum" => "gypsum",
                            "quartz" => "quartz spires, on heights",
                            "frost" => "frost needles",
                            "glade" => "crystal glade",
                            _ => "glass",
                        })
                    })
                    .expect("a mineral ground");
                let most = tc_worldgen::ground::LAYERS[row].most;
                let found = (0..600_000u32)
                    .map(|k| {
                        let y = 0.93 - 1.86 * f64::from(k) / 600_000.0;
                        let a = 2.399_963 * f64::from(k);
                        let r = (1.0 - y * y).sqrt();
                        DVec3::new(r * a.sin(), y, r * a.cos())
                    })
                    .filter(|d| {
                        let h = planet.height(*d, 200.0);
                        let slope = h.slope.length() / radius;
                        if h.value < 5.0 || slope > 0.2 {
                            return false;
                        }
                        let c = planet.climate(*d, h.value as f32);
                        let all = tc_worldgen::ground::amounts(c, h.value as f32, 0.0);
                        // Where it leads.
                        all[row] > 0.85 * most
                            && (row + 1..all.len()).all(|o| {
                                tc_worldgen::ground::LAYERS[o].cover.is_none() || all[o] < 0.2
                            })
                    })
                    .nth(number);
                let Some(at) = found else {
                    println!("no {of}");
                    continue;
                };
                let way = at.any_orthonormal_vector();
                (at, 3.2, off(at, way, 60.0), 1.0)
            }
            other => {
                println!(
                    "no water called {other}: fall, lip, shore, lake, creek, cliff, gypsum, quartz, frost, glade, glass"
                );
                continue;
            }
        };
        let mut clock = world.clock();
        // (Woods by a lower sun, that comes in between the stems.)
        let high_sun = if of == "fungal" {
            // Most of them by night or at dusk, when they shine.
            [0.02, 0.45, -0.16, 0.10, -0.16][number % 5]
        } else if matches!(of, "forest" | "edge") {
            [0.24, 0.34, 0.45, 0.38, 0.55][number % 5]
        } else {
            0.55
        };
        // (Near a pole it never stands so high.)
        let high_sun = if from.y.abs() > 0.9 { 0.30 } else { high_sun };
        for hour in 0..96 {
            let then = clock + f64::from(hour) * 900.0;
            let sun = world.heavens.at(then).sun.dot(from);
            if if of == "fungal" {
                (sun - high_sun).abs() < 0.05
            } else if of.ends_with("-night") {
                sun < -0.15 && world.heavens.at(then).moons[0].center.normalize().dot(from) > 0.1
            } else if of.ends_with("-dusk") {
                (0.02..0.08).contains(&sun)
            } else {
                sun > high_sun
            } {
                clock = then;
                break;
            }
        }
        // (A wall is looked at with the sun on it.)
        if matches!(
            of,
            "ledge"
                | "ledge-on"
                | "climb"
                | "climb-on"
                | "nose"
                | "hole"
                | "swarm"
                | "hill"
                | "high"
                | "lair"
                | "lair-far"
        ) {
            let out = (from - to).reject_from(from).normalize_or_zero();
            let out = if of.ends_with("-on") {
                -planet.height(from, 30.0).slope.normalize_or_zero()
            } else {
                out
            };
            let start = world.clock();
            let lit = |k: &u32| {
                let sun = world.heavens.at(start + f64::from(*k) * 900.0).sun;
                let up = sun.dot(from);
                if (0.3..0.75).contains(&up) {
                    sun.dot(out)
                } else {
                    -9.0
                }
            };
            let best = (0..96u32).max_by(|a, b| lit(a).total_cmp(&lit(b)));
            clock = start + f64::from(best.unwrap_or(0)) * 900.0;
        }
        // (For pictures of a season: noon on the coldest or the warmest day
        // of the year there.)
        if let Ok(season) = std::env::var("TC_SEASON") {
            let heavens = &world.heavens;
            let (year, day) = (heavens.settings.year, heavens.settings.day);
            let days = (year / day) as u32;
            let of = |k: &u32| heavens.season_warmth(from, clock + f64::from(*k) * day);
            let pick = match season.as_str() {
                "winter" => (0..days).min_by(|a, b| of(a).total_cmp(&of(b))),
                _ => (0..days).max_by(|a, b| of(a).total_cmp(&of(b))),
            };
            let k = pick.unwrap_or(0);
            println!("{season}: {:+.1} degrees against the year's mean", of(&k));
            clock += f64::from(k) * day;
            // (Its days are not as long: at that day's noon.)
            let high = |q: &u32| heavens.at(clock + f64::from(*q) * day / 96.0).sun.dot(from);
            let noon = (0..96u32).max_by(|a, b| high(a).total_cmp(&high(b)));
            clock += f64::from(noon.unwrap_or(0)) * day / 96.0;
        }
        world.set_clock(fire_at.unwrap_or(clock));
        let frame = tc_coords::LocalFrame::on_sphere(from, radius);
        let eye = world.true_height(from) + high;
        let towards = to - from;
        let bearing = towards
            .dot(frame.east)
            .atan2(towards.dot(frame.north))
            .to_degrees();
        let pitch = (world.true_height(to) + up - eye)
            .atan2(towards.length() * radius)
            .to_degrees();
        println!("{of}: from {eye:.0} m, looking {pitch:.0} degrees up");
        let eye = camera::Camera::new(&frame, frame.at(0.0, 0.0, eye), bearing, pitch, 1.0);
        let view = eye.view(world.place(eye.pos).up, 66.0);
        world.time = 100.0;
        // What beasts built is shown with those that live in it.
        let mut life = (of == "homes" || of.starts_with("lair")).then(|| {
            let (life, skins) = terracognita::wildlife::Life::new(&world.planet);
            world.dress(&gpu, skins);
            life
        });
        let mut lives = |world: &mut planet::PlanetWorld, from: f64, to: f64| {
            let Some(life) = &mut life else { return };
            let steps = ((to - from) * 5.0).ceil().max(1.0) as u32;
            for n in 1..=steps {
                let at = from + (to - from) * f64::from(n) / f64::from(steps);
                let mut asked = world.asks_beasts(eye.pos, view.forward, at);
                asked.going = DVec3::ZERO;
                if let Ok(hour) = std::env::var("TC_HOUR") {
                    asked.hour = hour.parse().unwrap_or(asked.hour);
                    // (Twenty degrees, whatever the season is.)
                    let up_there = eye.pos.0.normalize();
                    let high = planet.height(up_there, 12.0).value as f32;
                    let mean = f64::from(planet.climate(up_there, high).warmth);
                    (asked.warmer, asked.season) = (20.0 - mean, 8.0);
                }
                // (`TC_YEAR=0.1`: how far the year has come; 0 is the start of spring.)
                if let Ok(year) = std::env::var("TC_YEAR") {
                    asked.year = year.parse().unwrap_or(asked.year);
                }
                // (Nobody is there: it is a picture.)
                asked.high = asked.high.max(6.0);
                let told = life.tells(&asked);
                if n == steps {
                    println!("  {}", told.note);
                    for (kind, all) in &told.herd.many {
                        let ahead = |p: &tc_render::Placed| {
                            p.at.normalize().dot(view.forward.as_vec3()) > 0.85
                        };
                        let near = all.iter().map(|p| p.at.length()).fold(f32::MAX, f32::min);
                        println!(
                            "  of kind {kind}: {}, {} of them ahead, the nearest {near:.2} m off",
                            all.len(),
                            all.iter().filter(|p| ahead(p)).count()
                        );
                    }
                    world.show(told.herd, eye.pos);
                }
            }
        };
        lives(&mut world, 40.0, 100.0);
        let began = std::time::Instant::now();
        let pixels = headless::draw_planet(&gpu, &mut world, &view, size).expect("a picture");
        save(&format!("{out}/{of}-{number}.png"), size, &pixels);
        println!("  {of} in {:.0} s", began.elapsed().as_secs_f64());
        println!("  {}", world.warmth_note(eye.pos));
        // (`TC_FRAMES=24`: so many more, each a twelfth of a second on, to
        // see how what moves does move.)
        let frames = std::env::var("TC_FRAMES").ok().and_then(|n| n.parse().ok());
        for k in 1..=frames.unwrap_or(0u32) {
            world.time = 100.0 + f64::from(k) / 12.0;
            lives(
                &mut world,
                100.0 + f64::from(k - 1) / 12.0,
                100.0 + f64::from(k) / 12.0,
            );
            let pixels = headless::draw_planet(&gpu, &mut world, &view, size).expect("a picture");
            save(&format!("{out}/{of}-{number}-{k:03}.png"), size, &pixels);
        }
        if std::env::var("TC_TIMES").is_ok() {
            times(&gpu, &mut world, &eye);
        }
        // What is heard there, and a file of it.
        if std::env::var("TC_SOUND").is_ok() {
            hear(&mut world, &eye, &format!("{out}/{of}-{number}.wav"));
        }
    }
}

/// What each picture asks of the processor there, once all is loaded: this is
/// what may not grow, since every picture waits for it.
fn times(gpu: &tc_render::Gpu, world: &mut planet::PlanetWorld, eye: &camera::Camera) {
    fn time(what: &str, mut of: impl FnMut()) {
        let mut each: Vec<f64> = (0..200)
            .map(|_| {
                let began = std::time::Instant::now();
                of();
                began.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        each.sort_by(f64::total_cmp);
        println!(
            "    {what:<28} {:>7.3} ms, 99th {:>7.3}, worst {:>7.3}",
            each[100], each[197], each[199]
        );
    }
    let pos = eye.pos;
    let right = eye.heading.cross(pos.0.normalize());
    let mut now = world.time;
    let mut clock = world.clock();
    time("bringing the world on", || {
        now += 1.0 / 60.0;
        clock += 1.0 / 60.0;
        world.set_clock(clock);
        world.time = now;
        world.update(gpu, pos, now);
    });
    time("what the shaders are told", || {
        std::hint::black_box(world.conditions(pos));
    });
    time("which ground is drawn", || {
        std::hint::black_box(world.draw_list());
    });
    time("where one stands", || {
        std::hint::black_box(world.place(pos));
    });
    time("how warm it is", || {
        std::hint::black_box(world.warmth(pos));
    });
    let mut ears = planet::ears::Ears::default();
    time("what is heard", || {
        now += 1.0 / 60.0;
        world.time = now;
        std::hint::black_box(ears.listen(world, pos, right));
    });
}

/// Listens for twelve seconds: what there is in words, and as a sound file.
fn hear(world: &mut planet::PlanetWorld, eye: &camera::Camera, file: &str) {
    use tc_worldgen::sound::{Ensemble, wav};
    let rate = terracognita::speaker::RATE;
    let mut ears = planet::ears::Ears::default();
    let mut ensemble = Ensemble::new(rate);
    let up = eye.pos.0.normalize();
    let right = eye.heading.cross(up).normalize_or_zero();
    // A look round first.
    let began = std::time::Instant::now();
    for _ in 0..120 {
        world.time += 1.0 / 60.0;
        ears.listen(world, eye.pos, right);
    }
    let each = began.elapsed().as_secs_f64() * 1000.0 / 120.0;
    let mut all = vec![[0.0f32; 2]; rate as usize * 12];
    let mut last = Default::default();
    for part in all.chunks_mut(rate as usize / 60) {
        world.time += 1.0 / 60.0;
        let (heard, claps) = ears.listen(world, eye.pos, right);
        for clap in claps {
            println!("  thunder from {:.1} km", clap.far / 1000.0);
            ensemble.clap(clap, heard.air);
        }
        ensemble.fill(part, &heard);
        last = heard;
    }
    println!("  {each:.2} ms in each picture; {last:?}");
    std::fs::write(file, wav(&all, rate)).expect("a sound file");
}

/// Pictures of a river on its way down.
fn river(
    config: &config::Config,
    shares: &[f64],
    stands: &str,
    steep: bool,
    size: (u32, u32),
    out: &str,
) {
    let choice = if cfg!(windows) {
        BackendChoice::Dx12
    } else {
        BackendChoice::Vulkan
    };
    let gpu = headless::open(choice, true).expect("a graphics system to draw with");
    let radius = config.world().radius;
    let settings = planet::streaming_settings(&config.world(), &config.terrain);
    let mut world = planet::PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        config.world(),
        settings,
        config.heavens(),
        config.sky.size,
        4.0,
    );
    world.look = RETRO[0].look;
    world.retro = Some(0);
    world.shading = config.shading();
    world.asked = Asked::Clear;
    let planet = world.planet.clone();
    let rivers = planet.rivers().expect("a world with rivers");
    // Not under ice, and a steep one from among the lesser.
    let mild = |d: DVec3| d.y.abs() < 0.75;
    let (fall, course) = if steep {
        rivers.steepest(60.0, mild)
    } else {
        (DVec3::Y, rivers.greatest(|d, _| mild(d)))
    };
    let mut way = vec![0.0];
    for pair in course.windows(2) {
        way.push(way[way.len() - 1] + pair[0].0.distance(pair[1].0) * radius);
    }
    let whole = way[way.len() - 1];
    println!("{:.0} km from {:.0} m", whole / 1000.0, course[0].1);
    std::fs::create_dir_all(out).expect("a folder for the pictures");
    let fast = course.iter().position(|c| c.0 == fall);
    let shares = match fast {
        Some(k) => vec![way[k] / whole],
        None => shares.to_vec(),
    };
    for share in shares {
        let k = way
            .partition_point(|w| *w < share * whole)
            .clamp(1, course.len() - 2);
        let (at, level, flow) = course[k];
        let along = (course[k + 1].0 - course[k - 1].0).normalize();
        // Noon there, or as near to it as an hour comes.
        let mut clock = world.clock();
        for hour in 0..24 {
            let then = clock + f64::from(hour) * 3600.0;
            if world.heavens.at(then).sun.dot(at) > 0.55 {
                clock = then;
                break;
            }
        }
        world.set_clock(clock);
        let across = at.cross(along).normalize();
        // The very middle, found by its depth: the bends are finer than
        // what the course tells.
        let off = |a: f64, b: f64| (at + (across * a + along * b) / radius).normalize();
        let deep = |d: DVec3| {
            planet
                .ground_and_water(d, 1.0)
                .1
                .map_or(f64::MIN, |w| w.deep)
        };
        let middle = (-700..=700)
            .map(|k| f64::from(k) * 2.0)
            .max_by(|a, b| deep(off(*a, 0.0)).total_cmp(&deep(off(*b, 0.0))))
            .unwrap_or(0.0);
        let mut bank = middle;
        while deep(off(bank, 0.0)) > -1.2 && bank < middle + 4000.0 {
            bank += 1.0;
        }
        let here = planet.ground_and_water(off(middle, 0.0), 1.0).1;
        println!(
            "{share}: {level:.0} m high, {flow:.0} m3/s, {:.0} m to the bank, {:?}",
            bank - middle,
            here.map(|w| (w.deep, w.runs.length(), w.slope))
        );
        let half = bank - middle;
        for stand in stands.split(',') {
            let (from, high, to, pitch) = match stand {
                "bank" => (
                    off(bank + 2.0, 0.0),
                    2.2,
                    off(middle, 40.0 + 3.0 * half),
                    -9.0,
                ),
                "over" => (
                    off(middle + 0.6 * half, -90.0 - 3.0 * half),
                    45.0 + 1.2 * half,
                    off(middle, 200.0),
                    -24.0,
                ),
                "high" => (off(middle, -3500.0), 2600.0, off(middle, 0.0), -33.0),
                other => {
                    println!("no stand called {other}: bank, over, high");
                    continue;
                }
            };
            let frame = tc_coords::LocalFrame::on_sphere(from, radius);
            let towards = to - from;
            let bearing = towards
                .dot(frame.east)
                .atan2(towards.dot(frame.north))
                .to_degrees();
            let ground = world.true_height(from);
            let eye = camera::Camera::new(
                &frame,
                frame.at(0.0, 0.0, ground + high),
                bearing,
                pitch,
                1.0,
            );
            let view = eye.view(world.place(eye.pos).up, 62.0);
            world.time = 100.0;
            let began = std::time::Instant::now();
            let pixels = headless::draw_planet(&gpu, &mut world, &view, size).expect("a picture");
            save(&format!("{out}/{share:.2}-{stand}.png"), size, &pixels);
            println!("  {stand} in {:.0} s", began.elapsed().as_secs_f64());
        }
    }
}

/// The eruptions to come, soonest first. An eruption's number is its place
/// in this list, whatever is left out of what is printed.
fn eruptions(planet: &Planet) -> Vec<Coming> {
    let mut all = planet.flows().map(|f| f.coming.clone()).unwrap_or_default();
    all.sort_by(|a, b| a.when.total_cmp(&b.when));
    all
}

/// Degrees north and east of a direction.
fn place(d: DVec3) -> (f64, f64) {
    (d.y.asin().to_degrees(), d.x.atan2(d.z).to_degrees())
}

fn find_eruptions(planet: &Planet, most: usize, runny: bool, land: bool) {
    println!("   #   in days   north    east   ground m   m3/s  silica  lasts days");
    let mut shown = 0;
    for (i, e) in eruptions(planet).iter().enumerate() {
        let ground = planet.ground(e.vent, 200.0).value;
        if (runny && e.silica >= 54.0) || (land && ground <= 0.0) {
            continue;
        }
        let (north, east) = place(e.vent);
        println!(
            "{i:4} {:9.1} {north:7.2} {east:7.2} {ground:10.0} {:6.1} {:7.1} {:11.1}",
            e.when * 365.25,
            e.rate,
            e.silica,
            e.lasts / 86_400.0
        );
        shown += 1;
        if shown == most {
            break;
        }
    }
}

/// What lit the world's fires: asked at so many places spread evenly over
/// the world, each with the burns that began within a kilometre of it.
fn find_fires(planet: &Planet, most: usize, places: u32) {
    use tc_worldgen::burns::Cause;
    let word = |cause: Cause| match cause {
        Cause::Lightning => "lightning",
        Cause::Heat => "volcano's heat",
        Cause::Rockfall => "falling rock",
        Cause::Seam => "burning seam",
        Cause::Itself => "of itself",
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut all = Vec::new();
    let mut land = 0;
    for k in 0..places {
        let y = 0.96 - 1.92 * (f64::from(k) + 0.5) / f64::from(places);
        let (r, turn) = ((1.0 - y * y).sqrt(), 2.399_963 * f64::from(k));
        let to = DVec3::new(r * turn.cos(), y, r * turn.sin());
        if planet.ground(to, 400.0).value < 2.0 {
            continue;
        }
        land += 1;
        for burn in planet.burns_near(to, 1000.0) {
            if seen.insert(burn.at.to_array().map(f64::to_bits)) {
                all.push(burn);
            }
        }
    }
    println!(
        "{land} places on land asked; {} fires within the lifetime of a tree found.",
        all.len()
    );
    println!("What lit them:");
    for cause in [
        Cause::Lightning,
        Cause::Heat,
        Cause::Rockfall,
        Cause::Seam,
        Cause::Itself,
    ] {
        let of: Vec<_> = all.iter().filter(|b| b.cause == cause).collect();
        let now = of.iter().filter(|b| b.share > 0.0 && b.share < 1.0).count();
        println!(
            "  {:15} {:6}   ({:4.1} in a hundred; {now} burning now)",
            word(cause),
            of.len(),
            100.0 * of.len() as f64 / all.len().max(1) as f64
        );
    }
    all.sort_by(|a, b| b.began.total_cmp(&a.began));
    println!("The latest:");
    println!("   north    east   lit by           years ago   ran m   fierce   now");
    for burn in all.iter().take(most) {
        let (north, east) = place(burn.at);
        println!(
            "{north:8.2} {east:7.2}   {:15} {:10.2} {:7.0} {:8.2}   {}",
            word(burn.cause),
            planet.years() - burn.began,
            burn.farthest(),
            burn.hot,
            if burn.share < 1.0 {
                format!("burning, {:.0} in a hundred of its way", 100.0 * burn.share)
            } else {
                "out".into()
            }
        );
    }
}

fn find_volcanoes(planet: &Planet, most: usize) {
    let Some(volcanoes) = planet.volcanoes() else {
        println!("This world has no volcanoes.");
        return;
    };
    println!("   #   north    east   rises m  hole m  silica  source     next eruption in years");
    let mut shown = 0;
    for (i, m) in volcanoes.mounts.iter().enumerate() {
        let Some(shape) = volcanoes.shape(i) else {
            continue;
        };
        if shown == most {
            break;
        }
        shown += 1;
        let (north, east) = place(m.at);
        let next = m
            .eruption(m.before(0.0))
            .map_or("-".to_string(), |e| format!("{:.2}", e.when));
        println!(
            "{i:4} {north:7.2} {east:7.2} {:9.0} {:7.0} {:7.1}  {:<10} {next}",
            shape.rise,
            shape.hole.0,
            m.silica(),
            format!("{:?}", m.source)
        );
    }
}

/// Steps an eruption's lava to so many hours in and says where it lies:
/// the cell furthest from the vent, the open cell furthest from it, how
/// many cells, how thick at most.
struct Lies {
    front: (f64, f64),
    hot: (f64, f64),
    far: f64,
    cells: usize,
    thick: f64,
}

fn step_to(planet: &Planet, e: &Coming, clock: f64) -> Lies {
    planet.live().watch(e.vent);
    planet.set_years(clock / YEAR);
    let began = std::time::Instant::now();
    while planet.live().advance(planet, 5000) > 0 {}
    let (east, north) = axes(e.vent);
    let at = |x: f64, y: f64| (e.vent + (east * x + north * y) / planet.radius).normalize();
    let mut lies = Lies {
        front: (0.0, 0.0),
        hot: (0.0, 0.0),
        far: 0.0,
        cells: 0,
        thick: 0.0,
    };
    let mut hot_far = 0.0;
    for j in -125..125 {
        for i in -125..125 {
            let (x, y) = (f64::from(i) * 40.0, f64::from(j) * 40.0);
            let Some((lay, state, _)) = planet.live().at(at(x, y), planet.radius) else {
                continue;
            };
            if lay.value > 0.1 {
                lies.cells += 1;
                lies.thick = lies.thick.max(lay.value);
                let d = x.hypot(y);
                if d > lies.far {
                    (lies.far, lies.front) = (d, (x, y));
                }
                if state > 0.8 && d >= hot_far {
                    (hot_far, lies.hot) = (d, (x, y));
                }
            }
        }
    }
    println!(
        "lava: {} cells of 40 m, to {:.0} m from the vent, at most {:.1} m thick, open lava to {hot_far:.0} m; stepped in {:.1} s",
        lies.cells,
        lies.far,
        lies.thick,
        began.elapsed().as_secs_f64()
    );
    lies
}

fn axes(vent: DVec3) -> (DVec3, DVec3) {
    let east = DVec3::Y.cross(vent).normalize();
    (east, vent.cross(east))
}

fn chosen(planet: &Planet, which: usize) -> Option<Coming> {
    let e = eruptions(planet).get(which).cloned();
    match &e {
        Some(e) => println!(
            "eruption {which}: in {:.1} days, {:.1} m3/s for {:.1} days, silica {:.1}, vent at {:.0} m",
            e.when * 365.25,
            e.rate,
            e.lasts / 86_400.0,
            e.silica,
            planet.ground(e.vent, 200.0).value
        ),
        None => println!("No eruption has that number."),
    }
    e
}

fn tall(asked: &Option<String>) -> f64 {
    asked.as_ref().and_then(|t| t.parse().ok()).unwrap_or(1.8)
}

/// Buildings one under the other, each from the same sides, as one picture.
fn sheet(buildings: &[tc_worldgen::built::Building], turns: &[f32], out: &str, tall: f64) {
    sheet_of(buildings, turns, out, tall);
}

fn sheet_of(rows: &[tc_worldgen::built::Building], turns: &[f32], out: &str, tall: f64) {
    let (w, h) = (480usize, 400usize);
    // One building on several rows shows two of its sides on each.
    let same = rows.len() > 1 && rows.windows(2).all(|p| p[0] == p[1]);
    let across = if same { 2 } else { turns.len().max(1) };
    let mut sheet = vec![0u8; across * w * rows.len() * h * 4];
    for (row, building) in rows.iter().enumerate() {
        for col in 0..across {
            let turn = if same {
                turns.get(row * 2 + col)
            } else {
                turns.get(col)
            };
            let Some(&turn) = turn else { continue };
            let one = terracognita::build_lab::picture(building, turn, 14.0, tall, (w, h), true);
            for y in 0..h {
                let to = ((row * h + y) * across * w + col * w) * 4;
                sheet[to..to + w * 4].copy_from_slice(&one[y * w * 4..(y + 1) * w * 4]);
            }
        }
    }
    save(out, ((across * w) as u32, (rows.len() * h) as u32), &sheet);
}

fn save(path: &str, size: (u32, u32), pixels: &[u8]) {
    let file = std::fs::File::create(path).expect("a file to write the picture to");
    let mut encoder = png::Encoder::new(file, size.0, size.1);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut w| w.write_image_data(pixels))
        .expect("the picture written");
    println!("saved {path}");
}

/// The lava from above, north up, as wide as shows all of it. Open lava yellow to
/// orange, skinned lava dark red, set stone black, on grey ground shaded
/// by its height.
fn map(planet: &Planet, which: usize, hours: f64, out: &str) {
    let Some(e) = chosen(planet, which) else {
        return;
    };
    let lies = step_to(planet, &e, e.when * YEAR + hours * 3600.0);
    let (east, north) = axes(e.vent);
    let side = 500u32;
    // As wide as shows all the lava with room round it.
    let across = (2.6 * lies.far).max(1000.0);
    let step = across / f64::from(side);
    println!("the picture is {across:.0} m across, north up, a white mark at the vent");
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    let high = planet.ground(e.vent, 40.0).value;
    for py in 0..side {
        for px in 0..side {
            let x = (f64::from(px) - 250.0) * step;
            let y = (250.0 - f64::from(py)) * step;
            let d = (e.vent + (east * x + north * y) / planet.radius).normalize();
            let shade =
                (0.62 + (planet.ground(d, 40.0).value - high) / (0.2 * across)).clamp(0.4, 0.9);
            let mut rgb = [shade, shade * 0.97, shade * 0.9];
            if let Some((lay, state, _)) = planet.live().at(d, planet.radius)
                && lay.value > 0.05
            {
                let state = f64::from(state);
                rgb = if state > 0.8 {
                    [1.0, 0.45 + 2.0 * (state - 0.8), 0.1]
                } else if state > 0.45 {
                    [0.25 + 1.3 * (state - 0.45), 0.06, 0.03]
                } else {
                    [0.0, 0.0, 0.0]
                };
            }
            if (px.abs_diff(250) < 2 && py.abs_diff(250) < 7)
                || (py.abs_diff(250) < 2 && px.abs_diff(250) < 7)
            {
                rgb = [1.0, 1.0, 1.0];
            }
            pixels.extend(rgb.map(|c| (c.clamp(0.0, 1.0) * 255.0) as u8));
            pixels.push(255);
        }
    }
    save(out, (side, side), &pixels);
}

#[allow(clippy::too_many_arguments)]
fn look(
    config: &config::Config,
    which: usize,
    hours: f64,
    light: Option<bool>,
    stands: &str,
    up: f64,
    size: (u32, u32),
    out: &str,
) {
    let choice = if cfg!(windows) {
        BackendChoice::Dx12
    } else {
        BackendChoice::Vulkan
    };
    let gpu = headless::open(choice, true).expect("a graphics system to draw with");
    let radius = config.world().radius;
    let settings = planet::streaming_settings(&config.world(), &config.terrain);
    let mut world = planet::PlanetWorld::new(
        &gpu,
        OffscreenTarget::FORMAT,
        config.world(),
        settings,
        config.heavens(),
        config.sky.size,
        9.0,
    );
    world.look = RETRO[0].look;
    world.retro = Some(0);
    // For trying the fewer lines of a slower card (see `ease.rs`).
    world.lines = std::env::var("TC_LINES")
        .ok()
        .and_then(|l| l.parse().ok())
        .unwrap_or(1.0);
    world.shading = config.shading();
    world.asked = Asked::Clear;
    let planet = world.planet.clone();
    let Some(e) = chosen(&planet, which) else {
        return;
    };
    // The moment: so many hours in, moved on to day or to night if asked.
    let mut clock = e.when * YEAR + hours * 3600.0;
    if let Some(day) = light {
        while clock < e.when * YEAR + e.lasts {
            let sun = world.heavens.at(clock).sun.dot(e.vent);
            if (day && sun > 0.3) || (!day && sun < -0.25) {
                break;
            }
            clock += 600.0;
        }
    }
    println!(
        "{:.1} hours in, sun {:+.2} (above 0 is day)",
        (clock - e.when * YEAR) / 3600.0,
        world.heavens.at(clock).sun.dot(e.vent)
    );
    world.set_clock(clock);
    let lies = step_to(&planet, &e, clock);
    let (east, north) = axes(e.vent);
    let at = |p: (f64, f64)| (e.vent + (east * p.0 + north * p.1) / radius).normalize();
    let out_by = |p: (f64, f64), by: f64| {
        let d = p.0.hypot(p.1).max(1.0);
        (p.0 + p.0 / d * by, p.1 + p.1 / d * by)
    };
    let d = lies.hot.0.hypot(lies.hot.1).max(1.0);
    let aside = (
        lies.hot.0 - lies.hot.1 / d * 14.0,
        lies.hot.1 + lies.hot.0 / d * 14.0,
    );
    std::fs::create_dir_all(out).expect("a folder for the pictures");
    for stand in stands.split(',') {
        // Where from, how high, towards what, how steeply.
        let (from, high, to, pitch) = match stand {
            "front" => (at(out_by(lies.front, 15.0)), up, e.vent, 0.0),
            "beside" => (at(aside), up, at(lies.hot), -15.0),
            "above" => (
                at(out_by(lies.front, 400.0)),
                300.0,
                at((0.5 * lies.front.0, 0.5 * lies.front.1)),
                -35.0,
            ),
            "vent" => (at(out_by((1.0, 0.0), 120.0)), up, e.vent, 0.0),
            other => {
                println!("no stand called {other}: front, beside, above, vent");
                continue;
            }
        };
        let frame = tc_coords::LocalFrame::on_sphere(from, radius);
        let towards = to - from;
        let bearing = towards
            .dot(frame.east)
            .atan2(towards.dot(frame.north))
            .to_degrees();
        let ground = world.true_height(from);
        let eye = camera::Camera::new(
            &frame,
            frame.at(0.0, 0.0, ground.max(0.0) + high),
            bearing,
            pitch,
            1.0,
        );
        let view = eye.view(world.place(eye.pos).up, 62.0);
        world.time = 100.0;
        let began = std::time::Instant::now();
        let pixels = headless::draw_planet(&gpu, &mut world, &view, size).expect("a picture");
        save(&format!("{out}/{stand}.png"), size, &pixels);
        println!("  drawn in {:.0} s", began.elapsed().as_secs_f64());
    }
}
