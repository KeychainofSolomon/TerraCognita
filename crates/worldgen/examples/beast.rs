//! Draws a beast of `beast.rs` from four sides, and its skin, for judging
//! it: `cargo run --release --example beast -- beast.ppm [horned|upright|kin|fins|own|robed|loins|crowns|walk|attack|sit|sleep|meditate|quilled|leopard|leaper|cragwing|squatter|rollback|rolled|condor|bog|silverleap]
//! [fine]`. Without `fine` it is made of few, large faces.

use glam::{Vec2, Vec3};
use tc_worldgen::beast::acts::{Drive, Kind};
use tc_worldgen::beast::delver::pose::{Pose, Waves};
use tc_worldgen::beast::delver::{Delver, Kin};
use tc_worldgen::beast::fish::{Able, Fish, Genes, Hybrid, Motion, Stock};
use tc_worldgen::beast::{
    Beard, Beast, FaceType, Fin, Flesh, Garb, Headdress, Hide, Human, Layer, Move, Paint, Race,
    Skin, Style, Upright,
};
use tc_worldgen::colony::Form;

const W: usize = 1600;
const H: usize = 1500;
/// Points drawn for each one kept, each way.
const FINE: usize = 2;
const GROUND: Vec3 = Vec3::new(0.0035, 0.0080, 0.0130);
/// What of a beast has to fit into a view.
#[derive(Clone, Copy)]
enum Fits {
    All,
    /// Two and a half metres round the middle, whatever it does.
    Room,
    /// So many metres to every side of the middle.
    Size(f32),
    /// A person, all to one measure.
    Person,
    /// A head, all to one measure.
    Head,

    /// What stands higher than so many metres.
    Above(f32),
    /// The eye that is turned here, and some way around it.
    Eye,
}
/// How a beast is shown.
#[derive(Clone)]
struct Shown {
    beast: Beast,
    skin: Skin,
    /// How far off whoever looks stands, in metres, and what they look at.
    far: f32,
    middle: Vec3,
    /// Turned by, seen from above by, the box it is drawn in, and what of it
    /// has to fit in there.
    views: Vec<(f32, f32, [usize; 4], Fits)>,
}

fn horned(crunched: bool) -> Shown {
    let beast = Beast::horned_monitor(crunched);
    let marks = Beast::horned_marks(1);
    Shown {
        skin: beast.painted(Paint {
            side: 512,
            plates: 0.120,
            face: 2.0,
            marks: Some((&marks, Vec3::new(0.012, 0.009, 0.007))),
        }),
        beast,
        far: 11.0,
        middle: Vec3::new(-0.9, 0.5, 0.0),
        views: vec![
            (0.72, 0.16, [0, 0, 1600, 760], Fits::All),
            (0.0, 0.08, [0, 760, 800, 330], Fits::All),
            (-1.35, 0.12, [800, 760, 400, 330], Fits::All),
            (1.35, 0.10, [1200, 760, 400, 330], Fits::All),
            (0.35, 0.05, [1000, 1110, 560, 380], Fits::Eye),
        ],
    }
}

/// One of the upright ones, in the views asked for.
fn one(kind: Upright, crunched: bool, views: Vec<(f32, f32, [usize; 4], Fits)>) -> Shown {
    let beast = Beast::upright(&kind, crunched);
    Shown {
        skin: beast.painted(Paint {
            // Cloth is a second skin, and needs room of its own.
            side: match (kind.garb, kind.female) {
                (None, _) => 288,
                (_, true) => 384,
                (_, false) => 512,
            },
            plates: 0.050,
            face: 1.0,
            marks: None,
        }),
        beast,
        far: 6.0,
        middle: Vec3::new(-0.2, 1.0, 0.0),
        views,
    }
}

/// Both sexes of both races and their heads, and four as chance made them.
fn kin(crunched: bool) -> Vec<Shown> {
    let of = |race, female, fangs, fin| Upright {
        fangs,
        fin,
        ..Upright::new(race, female)
    };
    let set = [
        of(Race::Umber, false, 1.0, Fin::Scutes),
        of(Race::Umber, true, 0.45, Fin::Sail),
        of(Race::Slate, false, 0.0, Fin::Ribbon),
        of(Race::Slate, true, 1.0, Fin::Spines),
    ];
    let first = set.into_iter().enumerate().map(|(n, kind)| {
        let kind = Upright {
            own: 80 + n as u64,
            ..kind
        };
        let x = 400 * n;
        let views = vec![
            (0.78, -0.06, [x, 0, 400, 520], Fits::All),
            (1.05, 0.02, [x, 500, 400, 430], Fits::Above(1.38)),
        ];
        one(kind, crunched, views)
    });
    let born = [
        (Race::Umber, 11),
        (Race::Umber, 5),
        (Race::Slate, 8),
        (Race::Slate, 1),
    ];
    let second = born.into_iter().enumerate().map(|(n, (race, seed))| {
        let kind = Upright::born(race, seed);
        println!("{kind:?}");
        let views = vec![(0.35, 0.12, [400 * n, 940, 400, 540], Fits::All)];
        one(kind, crunched, views)
    });
    first.chain(second).collect()
}

/// Every fin on her, and what he shows himself in.
fn fins(crunched: bool) -> Vec<Shown> {
    let races = [Race::Umber, Race::Slate];
    let hers = Fin::ALL.into_iter().enumerate().map(|(n, fin)| {
        let kind = Upright {
            fin,
            fangs: 0.12 * n as f32,
            own: 40 + n as u64,
            ..Upright::new(races[(n + n / 4) % 2], true)
        };
        let place = [400 * (n % 4), 470 * (n / 4), 400, 470];
        one(kind, crunched, vec![(-0.30, 0.16, place, Fits::All)])
    });
    let his = (0..6).map(|n| {
        let fin = [
            Fin::Sail,
            Fin::Crest,
            Fin::Spines,
            Fin::Twin,
            Fin::Blades,
            Fin::Ribbon,
        ][n];
        let kind = Upright {
            fin,
            show: 0.5 * (n / 2) as f32,
            fangs: 0.2 * n as f32,
            own: 60 + n as u64,
            ..Upright::new(races[n % 2], false)
        };
        let place = [266 * n, 950, 266, 540];
        let views = vec![
            (0.95, 0.05, [place[0], 950, 266, 270], Fits::Above(1.40)),
            (0.0, 0.10, [place[0], 1220, 266, 270], Fits::All),
        ];
        one(kind, crunched, views)
    });
    hers.chain(his).collect()
}

/// The same colours over and over, on him and on her: what tells them apart
/// is their own.
fn own(crunched: bool) -> Vec<Shown> {
    (0..24)
        .map(|n| {
            let female = n >= 12;
            let kind = Upright {
                own: 100 + n as u64,
                fangs: 0.5,
                fin: if female { Fin::Sail } else { Fin::Scutes },
                ..Upright::new([Race::Umber, Race::Slate][n / 6 % 2], female)
            };
            let place = [266 * (n % 6), 375 * (n / 6), 266, 375];
            let (turn, from) = if female { (-0.05, 1.05) } else { (1.25, 1.50) };
            one(kind, crunched, vec![(turn, 0.04, place, Fits::Above(from))])
        })
        .collect()
}

/// The six garbs, whole and from near.
fn robed(crunched: bool, female: bool) -> Vec<Shown> {
    let garbs = Garb::ALL.into_iter().enumerate();
    garbs
        .map(|(n, garb)| {
            let kind = Upright {
                own: 3 + 7 * n as u64,
                show: 0.5 * (n % 3) as f32,
                fangs: 0.45,
                fin: Fin::ALL[if female { [1, 3, 6, 4, 2, 7][n] } else { 1 + n }],
                garb: Some(garb),
                headdress: Headdress::ALL[(2 + 3 * n) % 14],
                ..Upright::new([Race::Umber, Race::Slate][n % 2], female)
            };
            let (x, y) = (533 * (n % 3), 750 * (n / 3));
            let views = vec![
                (0.95, 0.04, [x, y, 330, 460], Fits::All),
                (-0.10, 0.08, [x + 310, y, 223, 230], Fits::All),
                (-2.3, 0.10, [x + 310, y + 230, 223, 230], Fits::All),
                (0.75, 0.02, [x + 10, y + 455, 260, 290], Fits::Above(1.42)),
                (1.45, 0.06, [x + 270, y + 455, 260, 290], Fits::Above(1.42)),
            ];
            one(kind, crunched, views)
        })
        .collect()
}

/// The fourteen headdresses.
fn crowns(crunched: bool) -> Vec<Shown> {
    let all = Headdress::ALL.into_iter().enumerate();
    all.map(|(n, headdress)| {
        let kind = Upright {
            own: 200 + n as u64,
            show: 0.5 * (n % 3) as f32,
            fangs: 0.4,
            garb: Some([Garb::Striped, Garb::Mirrored, Garb::Tiered][n % 3]),
            headdress,
            ..Upright::new([Race::Umber, Race::Slate][n % 2], false)
        };
        let place = [320 * (n % 5), 500 * (n / 5), 320, 500];
        one(kind, crunched, vec![(1.02, 0.04, place, Fits::Above(1.50))])
    })
    .collect()
}

/// Movements, picture by picture: `which` of them, in how many rows.
fn person(kind: Human, views: Vec<(f32, f32, [usize; 4], Fits)>) -> Shown {
    let beast = Beast::human(&kind);
    println!("{:?} {:?}: {:.0} kg", kind.style, kind.flesh, kind.weight());
    Shown {
        skin: beast.painted(Paint {
            side: 512,
            plates: 0.024,
            face: 4.6,
            marks: None,
        }),
        beast,
        far: 6.0,
        middle: Vec3::new(0.0, 0.9, 0.0),
        views,
    }
}

const FRONT: f32 = 1.571;

/// The man and the woman, from all sides.
fn humans() -> Vec<Shown> {
    [false, true]
        .into_iter()
        .enumerate()
        .map(|(row, female)| {
            let y = 750 * row;
            let views = [FRONT, 0.85, 0.0, -FRONT]
                .iter()
                .enumerate()
                .map(|(n, turn)| (*turn, 0.04, [265 * n, y, 265, 750], Fits::All))
                .chain([
                    (1.15, 0.03, [1060, y, 540, 375], Fits::Above(1.40)),
                    (FRONT, 0.0, [1060, y + 375, 270, 375], Fits::Above(1.44)),
                    (0.0, 0.0, [1330, y + 375, 270, 375], Fits::Above(1.44)),
                ])
                .collect();
            person(Human::new(female), views)
        })
        .collect()
}

/// Bodies between lean, strong and heavy.
fn bodies() -> Vec<Shown> {
    let mut out = Vec::new();
    for row in 0..2 {
        let made = [
            (-1.0, -1.0, 0.6, -0.8),
            (-0.2, -0.4, -1.0, -0.2),
            (0.5, -0.7, 0.3, 0.2),
            (1.0, -0.8, 1.0, 1.0),
            (0.7, 0.8, 0.5, 0.9),
            (-0.4, 1.0, -0.6, 0.2),
        ];
        for (n, (muscle, fat, tall, broad)) in made.into_iter().enumerate() {
            let female = row == 1;
            let kind = Human {
                flesh: Flesh {
                    muscle,
                    fat,
                    ..Flesh::default()
                },
                tall,
                broad,
                skin: [0.05, 0.45, 0.2, 0.7, 0.12, 0.95][(n + 3 * row) % 6],
                hue: [0.55, 0.0, 0.3, 0.05, 0.75, 0.0][(n + 3 * row) % 6],
                style: Style::of(female)[(n + 1) % 6],
                beard: if female {
                    Beard::None
                } else {
                    Beard::ALL[(n + 2) % 6]
                },
                ..Human::new(female)
            };
            let views = vec![(1.15, 0.05, [266 * n, 750 * row, 266, 750], Fits::Person)];
            out.push(person(kind, views));
        }
    }
    out
}

/// Every style, from before and behind; and the beards.
fn hairs() -> Vec<Shown> {
    let mut out = Vec::new();
    for row in 0..2 {
        for (n, style) in Style::of(row == 1).into_iter().take(6).enumerate() {
            let kind = Human {
                style,
                hue: [0.32, 0.8, 0.1, 0.4, 0.6, 0.2][n],
                beard: if row == 1 {
                    Beard::None
                } else {
                    Beard::ALL[[0, 5, 3, 0, 4, 2][n]]
                },
                ..Human::new(row == 1)
            };
            let x = 266 * n;
            let views = vec![
                (1.05, 0.05, [x, 750 * row, 266, 375], Fits::Above(1.33)),
                (
                    -1.0,
                    0.08,
                    [x, 750 * row + 375, 266, 375],
                    Fits::Above(1.33),
                ),
            ];
            out.push(person(kind, views));
        }
    }
    out
}

/// Eleven faces of men and of women, and the common one last.
fn types() -> Vec<Shown> {
    let mut out = Vec::new();
    for row in 0..2 {
        for n in 0..12 {
            let kind = Human {
                style: if row == 1 {
                    Style::Chignon
                } else {
                    Style::Slick
                },
                hue: [0.10, 0.62, 0.30, 0.85, 0.45, 0.02][(5 * n + row) % 6],
                skin: [0.10, 0.22, 0.05, 0.30, 0.16, 0.48][(n + 2 * row) % 6],
                ..Human::new(row == 1)
            };
            let kind = FaceType::ALL.get(n).map_or(kind, |f| kind.faced(*f));
            let kind = Human {
                features: tc_worldgen::beast::Features {
                    iris: [0.05, 0.9, 0.35, 0.65][n % 4],
                    ..kind.features
                },
                ..kind
            };
            let (x, y) = (266 * (n % 6), 375 * (2 * row + n / 6));
            out.push(person(
                kind,
                vec![(1.38, 0.0, [x, y, 266, 375], Fits::Head)],
            ));
        }
    }
    out
}

/// The six newest styles, from before, from beside and from behind.
fn chic() -> Vec<Shown> {
    let faces = [
        FaceType::Diamond,
        FaceType::Hawk,
        FaceType::Square,
        FaceType::Heart,
        FaceType::Oval,
        FaceType::Fine,
    ];
    let mut out = Vec::new();
    for (n, face) in faces.into_iter().enumerate() {
        let female = n > 2;
        let kind = Human {
            style: Style::of(female)[6 + n % 3],
            hue: [0.08, 0.62, 0.25, 0.02, 0.50, 0.78][n],
            skin: [0.20, 0.08, 0.50, 0.12, 0.05, 0.10][n],
            beard: [
                Beard::Stubble,
                Beard::None,
                Beard::Short,
                Beard::None,
                Beard::None,
                Beard::None,
            ][n],
            ..Human::new(female)
        }
        .faced(face);
        let x = 266 * n;
        let views = vec![
            (1.15, 0.04, [x, 0, 266, 500], Fits::Above(1.36)),
            (0.0, 0.04, [x, 500, 266, 500], Fits::Above(1.36)),
            (-1.1, 0.10, [x, 1000, 266, 500], Fits::Above(1.36)),
        ];
        out.push(person(kind, views));
    }
    out
}

/// A dozen as chance made them.
fn faces() -> Vec<Shown> {
    (0..12)
        .map(|n| {
            let kind = Human::born(n as u64 + 40);
            let views = vec![(
                1.15,
                0.03,
                [400 * (n % 4), 500 * (n / 4), 400, 500],
                Fits::Above(1.36),
            )];
            person(kind, views)
        })
        .collect()
}

/// Four of them, from the bones out to the skin.
fn layers() -> Vec<Shown> {
    let mut out = Vec::new();
    for (row, (race, female)) in [
        (Race::Umber, false),
        (Race::Umber, true),
        (Race::Slate, false),
    ]
    .into_iter()
    .enumerate()
    {
        let kind = Upright {
            own: 11,
            fin: if female { Fin::Sail } else { Fin::Ribbon },
            fangs: 0.3,
            frill: 0.45,
            ..Upright::new(race, female)
        };
        for (n, layer) in [
            Some(Layer::Bone),
            Some(Layer::Muscle),
            Some(Layer::Fat),
            None,
        ]
        .into_iter()
        .enumerate()
        {
            let views = vec![(0.70, 0.08, [400 * n, 500 * row, 400, 500], Fits::Room)];
            let mut shown = one(kind, true, views);
            if let Some(layer) = layer {
                shown.beast = Beast::peeled(&kind, layer);
                shown.skin = shown.beast.painted(Paint {
                    side: 512,
                    plates: 0.050,
                    face: 1.0,
                    marks: None,
                });
            }
            shown.middle = Vec3::new(-0.15, 1.0, 0.0);
            out.push(shown);
        }
    }
    out
}

/// What more and less muscle and fat make of the same ones.
fn shapes(crunched: bool) -> Vec<Shown> {
    let mut out = Vec::new();
    for (row, (race, female)) in [
        (Race::Umber, false),
        (Race::Umber, true),
        (Race::Slate, true),
    ]
    .into_iter()
    .enumerate()
    {
        for (n, (muscle, fat)) in [(-1.0, -1.0), (0.0, 0.0), (1.0, -1.0), (0.0, 1.0)]
            .into_iter()
            .enumerate()
        {
            let kind = Upright {
                own: 11,
                frill: 0.45,
                fin: if female { Fin::Twin } else { Fin::Ribbon },
                flesh: Flesh {
                    muscle,
                    fat,
                    ..Flesh::default()
                },
                ..Upright::new(race, female)
            };
            let f = kind.figures();
            println!(
                "{race:?} {female} {muscle} {fat}: {:.0} kg, {:.0?}",
                f.weight(),
                f.girths
            );
            let views = vec![(0.80, 0.08, [400 * n, 500 * row, 400, 500], Fits::Room)];
            let mut shown = one(kind, crunched, views);
            shown.middle = Vec3::new(-0.15, 1.0, 0.0);
            out.push(shown);
        }
    }
    out
}

fn moves(crunched: bool, which: &str) -> Vec<Shown> {
    let him = |garb, race| Upright {
        own: 24,
        show: 0.5,
        fangs: 0.45,
        frill: 0.45,
        fin: Fin::Ribbon,
        garb,
        ..Upright::new(race, false)
    };
    let her = |garb, race| Upright {
        own: 11,
        fangs: 0.4,
        fin: Fin::Sail,
        garb,
        ..Upright::new(race, true)
    };
    let bodies = [
        him(None, Race::Umber),
        him(Some(Garb::Striped), Race::Umber),
        her(Some(Garb::Pieced), Race::Slate),
        him(Some(Garb::Stitched), Race::Slate),
    ];
    let what = match which {
        "attack" => Move::Attack,
        "sit" => Move::Sit,
        "sleep" => Move::Sleep,
        "meditate" => Move::Meditate,
        _ => Move::Walk,
    };
    let turn = if what == Move::Walk { 0.25 } else { 0.70 };
    let mut out = Vec::new();
    for (row, kind) in bodies.into_iter().enumerate() {
        let (long, from) = what.time(kind.female);
        let common = one(kind, crunched, Vec::new());
        for n in 0..6 {
            let t = if from > 0.0 {
                [0.30, 0.55, 0.80, 1.0, 1.0, 1.0][n] * from
            } else {
                n as f32 / 6.0 * long
            };
            let turn = if from > 0.0 {
                [turn, turn, turn, turn, 1.45, -0.6][n]
            } else {
                turn
            };
            let mut shown = common.clone();
            shown.beast = kind.moving(what, t, crunched);
            shown.middle = Vec3::new(0.05, 1.0, 0.0);
            let above = if n == 5 && from > 0.0 { 1.35 } else { 0.10 };
            shown.views = vec![(turn, above, [266 * n, 375 * row, 266, 375], Fits::Room)];
            out.push(shown);
        }
    }
    out
}

fn upright(crunched: bool) -> Shown {
    let beast = Beast::upright(&Upright::new(Race::Umber, false), crunched);
    Shown {
        skin: beast.painted(Paint {
            side: 288,
            plates: 0.050,
            face: 1.0,
            marks: None,
        }),
        beast,
        far: 6.0,
        middle: Vec3::new(-0.2, 1.0, 0.0),
        views: vec![
            (0.78, -0.10, [0, 0, 940, 1100], Fits::All),
            (0.55, -0.02, [940, 0, 660, 560], Fits::Above(1.62)),
            (0.0, 0.04, [940, 600, 660, 500], Fits::All),
            (-2.2, 0.12, [940, 1110, 660, 380], Fits::All),
            (0.35, 0.02, [400, 1110, 540, 380], Fits::Eye),
        ],
    }
}

fn quilled(crunched: bool) -> Shown {
    let beast = Beast::quilled_hound(crunched);
    let marks = Beast::quilled_marks(3);
    Shown {
        skin: beast.painted(Paint {
            side: 320,
            plates: 0.050,
            face: 2.0,
            marks: Some((&marks, Vec3::new(0.016, 0.010, 0.007))),
        }),
        beast,
        far: 7.0,
        middle: Vec3::new(-0.3, 0.6, 0.0),
        views: vec![
            (0.62, 0.10, [0, 0, 1600, 760], Fits::All),
            (0.0, 0.05, [0, 760, 800, 340], Fits::All),
            (-1.25, 0.12, [800, 760, 400, 340], Fits::All),
            (1.30, 0.06, [1200, 760, 400, 340], Fits::All),
            (0.35, 0.05, [1000, 1110, 560, 380], Fits::Eye),
        ],
    }
}

/// Its skin, as it is painted for the pen.
fn coat(kind: Kind, beast: &Beast) -> Skin {
    let marks = Beast::rosettes(5);
    let (side, plates, face) = match kind {
        Kind::BurrowLeopard | Kind::CrocLeaper | Kind::Cragwing => (384, 0.044, 1.8),
        Kind::CliffSquatter => (256, 0.048, 1.0),
        Kind::Rollback => (256, 0.042, 1.0),
        Kind::Condor => (256, 0.050, 1.0),
        Kind::BogHorse => (512, 0.070, 1.0),
        Kind::Silverleap => (512, 0.060, 1.0),
        Kind::LizardMan | Kind::LizardWoman => (384, 0.050, 1.0),
        Kind::Man | Kind::Woman => (512, 0.024, 4.6),
    };
    let common = Paint {
        side,
        plates,
        face,
        marks: None,
    };
    beast.painted(match kind {
        Kind::BurrowLeopard => Paint {
            marks: Some((&marks, Vec3::new(0.013, 0.009, 0.008))),
            ..common
        },
        _ => common,
    })
}

/// Writes the skins of the pen: what is painted, and where each face has it.
fn write_skins(dir: &str) {
    for kind in Kind::ALL {
        let skin = coat(kind, &kind.made(true));
        let mut out = format!("P6 {0} {0} 255\n", skin.side).into_bytes();
        for dot in &skin.dots {
            let v = (*dot * 2.36).clamp(Vec3::ZERO, Vec3::ONE);
            out.extend(v.to_array().map(|v| (v.powf(1.0 / 2.2) * 255.0) as u8));
        }
        let name = format!("{dir}/{kind:?}").to_lowercase();
        std::fs::write(format!("{name}.ppm"), out).expect("it can be written");
        let on: Vec<u8> = skin
            .at
            .iter()
            .flatten()
            .flat_map(|q| q.to_array())
            .flat_map(|v| ((v / skin.side as f32 * 65535.0) as u16).to_le_bytes())
            .collect();
        std::fs::write(format!("{name}.bin"), on).expect("it can be written");
    }
}

/// All fish side by side, or one of them, held in ways that show what moves.
fn fish(which: Option<Genes>, all: &[Genes]) -> Vec<Shown> {
    let shown = |fish: &Fish, skin: &Skin, m: &Motion, view| {
        let mut beast = fish.beast.clone();
        let at = fish.bent(m);
        for (c, p) in beast.corners.iter_mut().zip(at) {
            c.at = p / fish.genes.long;
        }
        Shown {
            skin: skin.clone(),
            beast,
            far: 6.0,
            middle: Vec3::ZERO,
            views: vec![view],
        }
    };
    let Some(which) = which else {
        let (w, h) = (W / 4, H / 4);
        return all
            .iter()
            .enumerate()
            .map(|(n, s)| {
                let fish = Fish::made(*s);
                let place = [n % 4 * w, n / 4 * h, w, h];
                shown(
                    &fish,
                    &fish.painted(256),
                    &Motion::REST,
                    (0.35, 0.10, place, Fits::All),
                )
            })
            .collect();
    };
    let fish = Fish::made(which);
    let skin = fish.painted(256);
    let able = Able::of(&fish.genes);
    let (w, h) = (W / 2, H / 4);
    let swims = |hard: f32, curve: f32, phase: f32| {
        Motion::swims(&fish.genes, &able, hard * able.burst, curve, phase, phase)
    };
    let held = [
        (Motion::REST, 0.0, 0.0),
        (Motion::REST, 0.9, 0.15),
        (swims(0.3, 0.0, 1.0), 0.5, 0.6),
        (swims(1.0, 0.0, 2.6), 0.5, 0.6),
        (swims(0.4, 1.3, 4.0), 0.3, 1.1),
        (
            Motion {
                jaw: 1.0,
                shot: 1.0,
                ..swims(0.6, 0.0, 0.5)
            },
            1.0,
            0.1,
        ),
        (
            Motion {
                puff: 1.0,
                blows: 1.0,
                jaw: 0.3,
                ..swims(0.1, 0.0, 0.5)
            },
            0.8,
            0.2,
        ),
        (Motion::REST, 1.45, 0.05),
    ];
    let place = |n: usize| [n % 2 * w, n / 2 * h, w, h];
    held.iter()
        .enumerate()
        .map(|(n, (m, turn, above))| shown(&fish, &skin, m, (*turn, *above, place(n), Fits::All)))
        .collect()
}

/// All that live in caves, or one of them from eight sides.
fn delvers(which: Option<Kin>) -> Vec<Shown> {
    let shown = |d: &Delver, skin: &Skin, p: &Pose, view| {
        let mut beast = d.beast.clone();
        let mut skin = skin.clone();
        for (c, at) in beast.corners.iter_mut().zip(d.bent(p)) {
            c.at = at / d.genes.long;
        }
        if d.genes.rare.swarm > 0 {
            // One body, as often as there are of them.
            let one = beast.clone();
            let on = skin.at.clone();
            (beast.corners, beast.triangles, skin.at) = Default::default();
            for m in &p.motes {
                let from = beast.corners.len() as u32;
                beast.corners.extend(one.corners.iter().map(|c| {
                    let mut c = *c;
                    c.at = m.at / d.genes.long + m.turn * c.at;
                    c
                }));
                let t = one.triangles.iter().map(|t| t + from);
                beast.triangles.extend(t);
                skin.at.extend(&on);
            }
        }
        let ends = beast.corners.iter().fold((Vec3::MAX, Vec3::MIN), |a, c| {
            (a.0.min(c.at), a.1.max(c.at))
        });
        Shown {
            skin,
            beast,
            far: 9.0,
            middle: (ends.0 + ends.1) * 0.5,
            views: vec![view],
        }
    };
    let waves = |t: f32, strikes: f32| Waves {
        time: t,
        beat: t * 2.0,
        hard: 1.0,
        strikes,
        folds: 0.0,
        ..Waves::default()
    };
    let Some(kin) = which else {
        let (w, h) = (W / 4, H / 5);
        return (0..Kin::ALL.len())
            .map(|n| {
                let d = Delver::made(Kin::ALL[n].genes());
                let place = [n % 4 * w, n / 4 * h, w, h];
                let pose = Pose::shown(&d.genes, 0.3, 0.6, 0.2, &waves(0.7, 0.0), 0.2);
                shown(&d, &d.painted(256), &pose, (0.6, 0.35, place, Fits::All))
            })
            .collect();
    };
    let d = Delver::made(kin.genes());
    let skin = d.painted(256);
    let (w, h) = (W / 2, H / 4);
    let long = d.genes.long;
    [
        (0.0, 0.0, 0.0, 0.0, 0.0),
        (1.2, 0.25, 0.0, 0.0, 0.0),
        (0.6, 0.55, 0.4, 0.8, 0.0),
        (0.3, 0.1, 0.9, 0.0, 1.0),
        (0.0, 1.35, 0.6, 0.6, 0.0),
        (-2.4, 0.3, 0.2, 0.0, 0.0),
        (0.9, 0.15, 0.5, 0.0, 1.0),
        (0.5, -0.5, 0.7, -0.6, 0.0),
    ]
    .iter()
    .enumerate()
    .map(|(n, (turn, above, gone, curve, wide))| {
        let going = if *gone > 0.0 { 1.0 } else { 0.0 };
        let more = std::env::args().any(|a| a == "more");
        let form = match d.genes.rare.swarm {
            0 => Form::Strider,
            _ => Form::ALL[(n + if more { 2 } else { 0 }).min(9)],
        };
        let held = waves(*gone, *wide);
        let pose = Pose::formed(&d.genes, gone * long, going, *curve, &held, *wide, form);
        let place = [n % 2 * w, n / 2 * h, w, h];
        shown(&d, &skin, &pose, (*turn, *above, place, Fits::All))
    })
    .collect()
}

/// Each act of a kind in six moments, a row for each.
fn strips(kind: Kind, from: usize) -> Vec<Shown> {
    let beast = kind.made(true);
    let skin = coat(kind, &beast);
    let frame = beast.frame.clone().expect("bones");
    let size = beast
        .corners
        .iter()
        .map(|c| c.at.y.max(0.62 * c.at.x.abs()))
        .fold(0.0, f32::max);
    let mut out = Vec::new();
    for (row, act) in kind.acts().iter().skip(from).take(5).enumerate() {
        let going = frame
            .brawn
            .going(tc_worldgen::gravity::Pull::EARTH.get() as f32);
        let (long, _) = kind.time(&going, *act);
        for n in 0..6 {
            let t = long * (n as f32 + 0.5) / 6.0;
            let (bones, shut) = kind.moved(&frame, &going, *act, t, Drive::AHEAD);
            let mut beast = beast.clone();
            let at = frame.bent(&beast.corners, &bones, shut);
            for (c, at) in beast.corners.iter_mut().zip(at) {
                c.at = at;
            }
            out.push(Shown {
                beast,
                skin: skin.clone(),
                far: 9.0,
                middle: Vec3::new(-0.05 * size, 0.55 * size, 0.0),
                views: vec![(
                    if n == 5 { 1.2 } else { 0.30 },
                    0.06,
                    [n * W / 6, row * H / 5, W / 6, H / 5],
                    Fits::Size(0.72 * size),
                )],
            });
        }
    }
    out
}

fn leopard(crunched: bool) -> Shown {
    let marks = Beast::rosettes(5);
    let paint = Paint {
        side: 384,
        plates: 0.040,
        face: 2.0,
        marks: Some((&marks, Vec3::new(0.013, 0.009, 0.008))),
    };
    alone(Beast::burrow_leopard(crunched), paint, 0.42)
}

fn leaper(crunched: bool) -> Shown {
    let paint = Paint {
        side: 384,
        plates: 0.048,
        face: 1.6,
        marks: None,
    };
    alone(Beast::croc_leaper(crunched), paint, 1.0)
}

fn cragwing(crunched: bool) -> Shown {
    let paint = Paint {
        side: 384,
        plates: 0.040,
        face: 1.8,
        marks: None,
    };
    alone(Beast::cragwing(crunched), paint, 0.8)
}

/// One beast from all sides, and its eye.
fn alone(beast: Beast, paint: Paint, high: f32) -> Shown {
    Shown {
        skin: beast.painted(paint),
        beast,
        far: 7.0,
        middle: Vec3::new(-0.2, high, 0.0),
        views: vec![
            (0.62, 0.10, [0, 0, 1600, 760], Fits::All),
            (0.0, 0.05, [0, 760, 640, 340], Fits::All),
            (-1.00, 0.16, [640, 760, 480, 340], Fits::All),
            (1.35, 0.06, [1120, 760, 480, 340], Fits::All),
            (0.35, 0.05, [1000, 1110, 560, 380], Fits::Eye),
        ],
    }
}

/// The beasts of the other line, by the names they are drawn by: how large
/// the skin of each is, how fine, and how high its middle.
fn joined(crunched: bool) -> Vec<(&'static str, Beast, usize, f32, f32)> {
    vec![
        ("squatter", Beast::cliff_squatter(crunched), 256, 0.048, 0.2),
        ("rolled", Beast::rollback(crunched, true), 256, 0.042, 0.3),
        (
            "rollback",
            Beast::rollback(crunched, false),
            256,
            0.042,
            0.25,
        ),
        ("condor", Beast::condor(crunched), 256, 0.050, 0.7),
        ("bog", Beast::bog_horse(crunched), 512, 0.070, 1.0),
        ("silverleap", Beast::silverleap(crunched), 512, 0.060, 0.9),
    ]
}

fn main() {
    let file = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "beast.ppm".into());
    let asked = |what: &str| std::env::args().skip(2).any(|a| a == what);
    if asked("skins") {
        return write_skins(&file);
    }
    let crunched = !asked("fine");
    let herd = if asked("kin") {
        kin(crunched)
    } else if asked("loins") {
        robed(crunched, true)
    } else if asked("robed") {
        robed(crunched, false)
    } else if let Some(which) = ["walk", "attack", "sit", "sleep", "meditate"]
        .iter()
        .find(|w| asked(w))
    {
        moves(crunched, which)
    } else if asked("humans") {
        humans()
    } else if asked("bodies") {
        bodies()
    } else if asked("hairs") {
        hairs()
    } else if asked("types") {
        types()
    } else if asked("chic") {
        chic()
    } else if asked("faces") {
        faces()
    } else if asked("layers") {
        layers()
    } else if asked("shapes") {
        shapes(crunched)
    } else if asked("crowns") {
        crowns(crunched)
    } else if asked("own") {
        own(crunched)
    } else if asked("fins") {
        fins(crunched)
    } else if asked("upright") {
        vec![upright(crunched)]
    } else if let Some(kind) = Kind::ALL
        .into_iter()
        .find(|k| asked(&format!("{k:?}-acts").to_lowercase()))
    {
        strips(kind, if asked("more") { 5 } else { 0 })
    } else if asked("cave") {
        delvers(
            Kin::ALL
                .into_iter()
                .find(|k| asked(&format!("{k:?}").to_lowercase())),
        )
    } else if asked("fish") {
        let hybrids = asked("hybrids");
        let kin = Hybrid::ALL.map(|k| (format!("{k:?}"), k.genes())).to_vec();
        let wild = Stock::ALL.map(|k| (format!("{k:?}"), k.genes())).to_vec();
        let named = wild.iter().chain(&kin);
        let one = named.clone().find(|k| asked(&k.0.to_lowercase()));
        let all: Vec<Genes> = if asked("young") {
            // Of any two, and of their young.
            (0..12u64)
                .map(|n| {
                    let pick = |k: u64| named.clone().nth(k as usize % 24).expect("24").1;
                    let (a, b) = (pick(n * 7 + 3), pick(n * 11 + 14));
                    Genes::cross(&a, &b, n).0.drift(0.5, n)
                })
                .collect()
        } else {
            // A sheet holds sixteen.
            let shown = if hybrids { &kin } else { &wild };
            let page = 16 * (1..9).find(|n| asked(&format!("sheet{n}"))).unwrap_or(0);
            shown.iter().skip(page).take(16).map(|k| k.1).collect()
        };
        fish(one.map(|k| k.1), &all)
    } else if asked("leopard") {
        vec![leopard(crunched)]
    } else if asked("leaper") {
        vec![leaper(crunched)]
    } else if asked("cragwing") {
        vec![cragwing(crunched)]
    } else if asked("quilled") {
        vec![quilled(crunched)]
    } else if let Some((_, beast, side, plates, high)) =
        joined(crunched).into_iter().find(|b| asked(b.0))
    {
        let paint = Paint {
            side,
            plates,
            face: 1.0,
            marks: None,
        };
        vec![alone(beast, paint, high)]
    } else {
        vec![horned(crunched)]
    };
    let (w, h) = (W * FINE, H * FINE);
    let mut all = vec![GROUND; w * h];
    let mut depth = vec![f32::MIN; w * h];
    let light = Vec3::new(-0.35, 0.80, 0.50).normalize();
    for (shown, &(turn, above, place, fits)) in herd
        .iter()
        .flat_map(|s| s.views.iter().map(move |v| (s, v)))
    {
        let (beast, skin) = (&shown.beast, &shown.skin);
        let [x0, y0, bw, bh] = place.map(|v| (v * FINE) as f32);
        let (ts, tc) = turn.sin_cos();
        let (s, c) = above.sin_cos();
        let see = |p: Vec3| {
            let p = Vec3::new(p.x * tc - p.z * ts, p.y, p.x * ts + p.z * tc);
            Vec3::new(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
        };
        // Turned about its own middle.
        let stood = |p: Vec3| see(p - shown.middle);
        // A little nearer is a little larger.
        let seen: Vec<Vec3> = beast
            .corners
            .iter()
            .map(|k| {
                let p = stood(k.at);
                let near = shown.far / (shown.far - p.z);
                Vec3::new(p.x * near, p.y * near, p.z)
            })
            .collect();
        let framed = || {
            let kept = beast.corners.iter().zip(&seen);
            kept.filter(|(k, _)| match fits {
                Fits::All | Fits::Room | Fits::Size(_) | Fits::Person | Fits::Head => true,
                Fits::Above(from) => k.at.y > from,
                Fits::Eye => k.hide == Hide::Eye && k.at.z > 0.0,
            })
            .map(|(_, p)| *p)
        };
        let mut low = framed().fold(Vec3::MAX, |a, b| a.min(b));
        let mut high = framed().fold(Vec3::MIN, |a, b| a.max(b));
        if matches!(fits, Fits::Room) {
            (low, high) = (Vec3::splat(-1.25), Vec3::splat(1.25));
        }
        if let Fits::Size(size) = fits {
            (low, high) = (Vec3::splat(-size), Vec3::splat(size));
        }
        if matches!(fits, Fits::Head) {
            let top = seen.iter().map(|p| p.y).fold(f32::MIN, f32::max);
            (low, high) = (Vec3::new(-0.13, top - 0.34, 0.0), Vec3::new(0.13, top, 0.0));
        }
        if matches!(fits, Fits::Person) {
            (low, high) = (Vec3::new(-0.36, -1.0, 0.0), Vec3::new(0.36, 1.0, 0.0));
        }
        let size = (high - low).truncate();
        let scale = ((bw - 60.0) / size.x).min((bh - 50.0) / size.y);
        let scale = scale * if matches!(fits, Fits::Eye) { 0.62 } else { 1.0 };
        let middle = (low + high) * 0.5;
        // Over the skin of people the light runs on from face to face.
        let mut looks = vec![Vec3::ZERO; beast.corners.len()];
        for t in beast.triangles.chunks_exact(3) {
            let at = |k: usize| beast.corners[t[k] as usize].at;
            let n = (at(1) - at(0)).cross(at(2) - at(0));
            for k in t {
                looks[*k as usize] += n;
            }
        }
        for (face, t) in beast.triangles.chunks_exact(3).enumerate() {
            let k = [0, 1, 2].map(|i| beast.corners[t[i] as usize]);
            let p = [0, 1, 2].map(|i| {
                let q = (seen[t[i] as usize] - middle) * scale;
                Vec3::new(x0 + bw * 0.5 + q.x, y0 + bh * 0.5 - q.y, q.z)
            });
            // Every face is lit as one flat piece.
            let n = (k[1].at - k[0].at)
                .cross(k[2].at - k[0].at)
                .normalize_or_zero();
            // Turned to whoever looks.
            let to_eye = Vec3::Z * shown.far - stood(k[0].at);
            let turned = if see(n).dot(to_eye) < 0.0 { -1.0 } else { 1.0 };
            let n = n * turned;
            let soft = matches!(k[0].hide, Hide::Skin | Hide::Face);
            let sun = n.dot(light).max(0.0);
            // Softly: most of its light is in the paint.
            let lit = 0.46 + 0.14 * n.y + 0.72 * sun;
            let lits = [0, 1, 2].map(|i| {
                let n = (looks[t[i] as usize] * turned).normalize_or_zero();
                0.46 + 0.14 * n.y + 0.72 * n.dot(light).max(0.0)
            });
            let area = (p[1] - p[0]).truncate().perp_dot((p[2] - p[0]).truncate());
            if area.abs() < 1e-6 {
                continue;
            }
            let min = p[0].min(p[1]).min(p[2]);
            let max = p[0].max(p[1]).max(p[2]);
            for y in min.y.max(y0) as usize..=(max.y.max(0.0) as usize).min((y0 + bh) as usize - 1)
            {
                for x in
                    min.x.max(x0) as usize..=(max.x.max(0.0) as usize).min((x0 + bw) as usize - 1)
                {
                    let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let a = (p[1].truncate() - at).perp_dot(p[2].truncate() - at) / area;
                    let b = (p[2].truncate() - at).perp_dot(p[0].truncate() - at) / area;
                    let c = 1.0 - a - b;
                    if a < 0.0 || b < 0.0 || c < 0.0 {
                        continue;
                    }
                    let z = p[0].z * a + p[1].z * b + p[2].z * c;
                    if z <= depth[y * w + x] {
                        continue;
                    }
                    depth[y * w + x] = z;
                    // The dot it falls on, and no other.
                    let q = skin.at[face];
                    let q = (q[0] * a + q[1] * b + q[2] * c).as_uvec2();
                    let q = q.min(glam::UVec2::splat(skin.side as u32 - 1));
                    let ink = skin.dots[q.y as usize * skin.side + q.x as usize];
                    let lit = if soft {
                        lits[0] * a + lits[1] * b + lits[2] * c
                    } else {
                        lit
                    };
                    all[y * w + x] = ink * lit * 2.36;
                }
            }
        }
    }
    // The skin itself, laid flat, if there is but one.
    if let [Shown { skin, .. }] = &herd[..] {
        let (left, top, wide) = (30 * FINE, 1130 * FINE, 340 * FINE);
        for (x, y) in (0..wide).flat_map(|y| (0..wide).map(move |x| (x, y))) {
            let (i, j) = (x * skin.side / wide, y * skin.side / wide);
            all[(top + y) * w + left + x] = skin.dots[j * skin.side + i] * 1.6;
        }
    }
    let mut out = format!("P6 {W} {H} 255\n").into_bytes();
    for y in 0..H {
        for x in 0..W {
            let mut sum = Vec3::ZERO;
            for k in 0..FINE * FINE {
                let v = all[(y * FINE + k / FINE) * w + x * FINE + k % FINE];
                sum += v.clamp(Vec3::ZERO, Vec3::ONE);
            }
            let v = sum / (FINE * FINE) as f32;
            out.extend(v.to_array().map(|v| (v.powf(1.0 / 2.2) * 255.0) as u8));
        }
    }
    std::fs::write(&file, out).expect("the picture can be written");
    for shown in &herd {
        println!("{} triangles in {file}", shown.beast.triangles.len() / 3);
    }
}
