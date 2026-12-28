//! The fitting room: puts every garb on bodies as thin, as heavy and as bent
//! as there are, and tells where they poke through it.
//!
//! `cargo run --release --example fitting -- table` prints what it finds;
//! `-- web DIR` writes what the page of the fitting room shows: for each race
//! and garb the body dressed, how it moves when a measure is changed, and its
//! skin.

use glam::Vec3;
use std::io::Write;
use tc_worldgen::beast::{
    Beast, Fin, Fit, Flesh, Garb, Headdress, Hide, Layer, Move, Paint, Part, Race, Site, Skin,
    Upright,
};
use tc_worldgen::gravity::Pull;

const RACES: [Race; 2] = [Race::Umber, Race::Slate];
const PARTS: [Part; 11] = [
    Part::Body,
    Part::Webs,
    Part::Trunk,
    Part::Skirt,
    Part::Sash,
    Part::Mantle,
    Part::Sleeves,
    Part::Breast,
    Part::Hood,
    Part::Veil,
    Part::Crown,
];

fn dressed(race: Race, garb: Garb, female: bool) -> Upright {
    let k = Garb::ALL.iter().position(|g| *g == garb).expect("a garb");
    Upright {
        own: 3 + 7 * k as u64,
        show: 0.5 * (k % 3) as f32,
        fangs: 0.45,
        frill: 0.55,
        garb: Some(garb),
        ..Upright::new(race, female)
    }
}

/// The bodies that are hardest to dress.
fn bodies(common: Upright) -> [(&'static str, Upright); 8] {
    let made = |muscle, fat| Upright {
        flesh: Flesh {
            muscle,
            fat,
            ..Flesh::default()
        },
        ..common
    };
    [
        ("starved", made(-1.0, -1.0)),
        ("brawny", made(1.0, -0.4)),
        ("fat", made(0.0, 1.0)),
        ("common", common),
        (
            "lean",
            Upright {
                build: -1.0,
                ..common
            },
        ),
        (
            "heavy",
            Upright {
                build: 1.0,
                ..common
            },
        ),
        (
            "bent",
            Upright {
                bent: 1.0,
                ..common
            },
        ),
        (
            "straight",
            Upright {
                bent: -1.0,
                ..common
            },
        ),
    ]
}

fn table() {
    println!("skin that pokes through, in square centimetres, and the deepest in millimetres");
    for race in RACES {
        for (garb, female) in Garb::ALL.into_iter().flat_map(|g| [(g, false), (g, true)]) {
            let who = if female { "her" } else { "him" };
            print!(
                "{:<6} {who} {:<10}",
                format!("{race:?}"),
                format!("{garb:?}")
            );
            for (name, kind) in bodies(dressed(race, garb, female)) {
                let pokes = Beast::upright(&kind, true).pokes();
                let skin: f32 = pokes.iter().map(|p| p.skin).sum();
                let deep = pokes.iter().map(|p| p.deep).fold(0.0, f32::max);
                print!("  {name} {:>4.0} ({:>2.0})", skin * 1e4, deep * 1e3);
            }
            println!();
            let pokes = Beast::upright(&dressed(race, garb, female), true).pokes();
            for part in PARTS {
                let of = || pokes.iter().filter(|p| p.through == part);
                let skin: f32 = of().map(|p| p.skin).sum();
                if skin * 1e4 > 1.0 {
                    let mid = of().map(|p| p.at * p.skin).sum::<Vec3>() / skin;
                    println!("         {part:?}: {:.0} about {mid:.2}", skin * 1e4);
                }
            }
        }
    }
}

/// The measures the page can change, each by how much for a whole step.
fn measures(common: Upright) -> Vec<(&'static str, Upright)> {
    let cut = |fit: Fit| Upright { fit, ..common };
    let none = Fit::default();
    let made = |muscle, fat| Upright {
        flesh: Flesh {
            muscle,
            fat,
            ..Flesh::default()
        },
        ..common
    };
    let mut all = vec![
        (
            "build",
            Upright {
                build: 1.0,
                ..common
            },
        ),
        (
            "bent",
            Upright {
                bent: 1.0,
                ..common
            },
        ),
        (
            "slack",
            cut(Fit {
                slack: 0.05,
                ..none
            }),
        ),
        ("hem", cut(Fit { hem: 0.2, ..none })),
        (
            "sleeve",
            cut(Fit {
                sleeve: 0.05,
                ..none
            }),
        ),
        ("hood", cut(Fit { hood: 0.05, ..none })),
        // And two that moving needs.
        (
            "frill",
            Upright {
                frill: 1.0,
                ..common
            },
        ),
        (
            "shut",
            Upright {
                shut: 1.0,
                ..common
            },
        ),
        ("stronger", made(1.0, 0.0)),
        ("weaker", made(-1.0, 0.0)),
        ("fatter", made(0.0, 1.0)),
        ("thinner", made(0.0, -1.0)),
    ];
    // And each girth by itself.
    for site in Site::ALL {
        let mut kind = common;
        kind.flesh.more[site as usize] = 1.0;
        all.push(("girth", kind));
    }
    all
}

fn write_ppm(file: &std::path::Path, skin: &Skin) {
    let mut out = format!("P6 {0} {0} 255\n", skin.side).into_bytes();
    for dot in &skin.dots {
        let v = (*dot * 2.36).clamp(Vec3::ZERO, Vec3::ONE);
        out.extend(v.to_array().map(|v| (v.powf(1.0 / 2.2) * 255.0) as u8));
    }
    std::fs::write(file, out).expect("the skin can be written");
}

/// Writes a beast as places (in tenths of a millimetre), where on its skin
/// they lie, and what part each triangle is of. Every triangle has corners of
/// its own.
fn write_shape(
    dir: &std::path::Path,
    name: &str,
    kind: Upright,
    only: Option<Part>,
    under: Option<Layer>,
    side: usize,
) {
    let make = |kind: &Upright| match under {
        Some(layer) => Beast::peeled(kind, layer),
        None => Beast::upright(kind, true),
    };
    let common = make(&kind);
    let faces: Vec<usize> = (0..common.triangles.len() / 3)
        .filter(|n| only.is_none_or(|p| common.part(*n) == p))
        .collect();
    let mut shown = common.clone();
    if only.is_some() {
        shown.triangles = faces
            .iter()
            .flat_map(|n| common.triangles[n * 3..n * 3 + 3].to_vec())
            .collect();
    }
    let skin = shown.painted(Paint {
        clean: 0.0,
        mixes: false,
        side,
        plates: 0.050,
        face: 1.0,
        marks: None,
    });
    write_ppm(&dir.join(format!("{name}.ppm")), &skin);
    let mut bytes: Vec<u8> = Vec::new();
    let mut shapes = vec![common.clone()];
    shapes.extend(measures(kind).iter().map(|(_, k)| make(k)));
    for (n, shape) in shapes.iter().enumerate() {
        let (is, was) = (shape.corners.len(), common.corners.len());
        assert_eq!(is, was, "{name}: measure {n}");
        for face in &faces {
            for k in 0..3 {
                let at = |b: &Beast| b.corners[common.triangles[face * 3 + k] as usize].at;
                let to = if n == 0 {
                    at(shape)
                } else {
                    at(shape) - at(&common)
                };
                for v in to.to_array() {
                    bytes.extend(((v * 1e4).round() as i16).to_le_bytes());
                }
            }
        }
    }
    for (n, face) in faces.iter().enumerate() {
        for q in skin.at[if only.is_some() { n } else { *face }] {
            for v in q.to_array() {
                bytes.extend(((v / side as f32 * 65535.0) as u16).to_le_bytes());
            }
        }
    }
    let outward = common.outward();
    for face in &faces {
        let part = common.part(*face);
        let k = PARTS.iter().position(|p| *p == part).expect("a part") as u8;
        let hide = common.corners[common.triangles[face * 3] as usize].hide;
        let metal = part != Part::Body && hide != Hide::Cloth;
        bytes.push(k + if outward[*face] { 0 } else { 128 } + if metal { 64 } else { 0 });
    }
    // On which bones it hangs, and how much it falls.
    let rig = common.rig.as_ref().expect("bones");
    for face in &faces {
        for k in 0..3 {
            let n = common.triangles[face * 3 + k] as usize;
            let (on, much) = rig.hangs[n];
            bytes.extend(on);
            bytes.extend(much.map(|w| (w * 255.0).round() as u8));
            bytes.push((rig.falls[n] * 255.0).round() as u8);
        }
    }
    std::fs::write(dir.join(format!("{name}.bin")), bytes).expect("the shape can be written");
    println!("{name} {}", faces.len());
}

/// Its girths and its weight, and what each measure adds to them for a whole
/// step; and where its flesh sways.
fn figures(kind: Upright) -> String {
    let row = |k: &Upright| {
        let f = k.figures();
        let mut row = f.girths.to_vec();
        row.extend([f.frame, f.muscle, f.fat, f.tall]);
        row
    };
    let write = |v: &[f32]| {
        let v: Vec<String> = v.iter().map(|v| format!("{v:.2}")).collect();
        format!("[{}]", v.join(","))
    };
    let common = row(&kind);
    let more: Vec<String> = measures(kind)
        .iter()
        .map(|(_, k)| {
            let more: Vec<f32> = row(k).iter().zip(&common).map(|(a, b)| a - b).collect();
            write(&more)
        })
        .collect();
    let beast = Beast::upright(&kind, true);
    let softs: Vec<String> = beast.rig.as_ref().expect("bones").softs[..]
        .iter()
        .map(|s| {
            let [x, y, z] = s.at.to_array();
            format!(
                "[{},{},{},{x:.4},{y:.4},{z:.4},{:.4}]",
                s.bone, s.with[0], s.with[1], s.reach
            )
        })
        .collect();
    format!(
        "\"figures\":{},\"more\":[{}],\"softs\":[{}]",
        write(&common),
        more.join(","),
        softs.join(",")
    )
}

/// How they move: for each race and sex the bones at rest and every movement
/// frame by frame, as places and turns, with frill and lids at the end.
fn write_moves(dir: &std::path::Path) {
    const RATE: f32 = 24.0;
    let list = |v: &[Vec3]| {
        let v: Vec<String> = v
            .iter()
            .map(|v| format!("{:.4},{:.4},{:.4}", v.x, v.y, v.z))
            .collect();
        v.join(",")
    };
    for race in RACES {
        for female in [false, true] {
            let kind = Upright::new(race, female);
            let beast = Beast::upright(&kind, true);
            let rig = beast.rig.as_ref().expect("bones");
            let who = if female { "her" } else { "him" };
            let flesh: Vec<String> = rig
                .flesh
                .iter()
                .map(|(k, a, b)| format!("[{k},{a:.4},{b:.4}]"))
                .collect();
            let still = rig.moved(Move::Walk, female, 0.0).0;
            let rods: Vec<String> = rig
                .rods(&still)
                .iter()
                .map(|r| format!("[{},{:.4},{:.4}]", r.bone, r.thick.0, r.thick.1))
                .collect();
            let mut text = format!(
                "{{{},\"from\":[{}],\"to\":[{}],\"flesh\":[{}],\"rods\":[{}],\"moves\":{{",
                figures(kind),
                list(&rig.from),
                list(&rig.to),
                flesh.join(","),
                rods.join(",")
            );
            for (n, what) in Move::ALL.into_iter().enumerate() {
                let (long, from) = what.time(female);
                let many = (long * RATE).round() as usize;
                let first = (from * RATE).round() as usize;
                let mut frames = Vec::new();
                for f in 0..many {
                    let (bones, frill, shut) =
                        rig.moved(what, female, f as f32 / many as f32 * long);
                    for b in bones {
                        for v in b.at.to_array().into_iter().chain(b.turn.to_array()) {
                            frames.push(format!("{v:.4}"));
                        }
                    }
                    frames.push(format!("{frill:.3}"));
                    frames.push(format!("{shut:.3}"));
                }
                // How far the soft places are off, on a thin, a common and a
                // fat one.
                let sways: Vec<String> = [-1.0f32, 0.0, 1.0]
                    .iter()
                    .map(|fat| {
                        let mut kind = kind;
                        kind.flesh.fat = *fat;
                        let beast = Beast::upright(&kind, true);
                        let rig = beast.rig.as_ref().expect("bones");
                        let of = |f: usize| {
                            let t = f as f32 / many as f32 * long;
                            list(&rig.sways(what, female, t, Pull::EARTH))
                        };
                        let all: Vec<String> = (0..many).map(of).collect();
                        format!("[{}]", all.join(","))
                    })
                    .collect();
                let comma = if n > 0 { "," } else { "" };
                text += &format!(
                    "{comma}\"{}\":{{\"long\":{long},\"many\":{many},\"first\":{first},\"sways\":[{}],\"frames\":[{}]}}",
                    format!("{what:?}").to_lowercase(),
                    sways.join(","),
                    frames.join(",")
                );
            }
            text += "}}";
            let name = format!("{race:?}-{who}-moves.json").to_lowercase();
            std::fs::write(dir.join(name), text).expect("the moves can be written");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["web", dir] => {
            let dir = std::path::Path::new(dir);
            std::fs::create_dir_all(dir).expect("the folder can be made");
            write_moves(dir);
            for race in RACES {
                for garb in Garb::ALL {
                    let name = format!("{race:?}-{garb:?}").to_lowercase();
                    write_shape(dir, &name, dressed(race, garb, false), None, None, 512);
                    let her = Upright {
                        fin: Fin::Sail,
                        ..dressed(race, garb, true)
                    };
                    write_shape(dir, &format!("{name}-her"), her, None, None, 384);
                }
                for female in [false, true] {
                    let kind = Upright {
                        fangs: 0.45,
                        ..Upright::new(race, female)
                    };
                    let who = if female { "her" } else { "him" };
                    for layer in [Layer::Bone, Layer::Muscle, Layer::Fat] {
                        let name = format!("{race:?}-{who}-{layer:?}").to_lowercase();
                        write_shape(dir, &name, kind, None, Some(layer), 384);
                    }
                }
                for headdress in Headdress::ALL {
                    let kind = Upright {
                        headdress,
                        own: 200,
                        ..dressed(race, Garb::Striped, false)
                    };
                    let name = format!("{race:?}-crown-{headdress:?}").to_lowercase();
                    write_shape(dir, &name, kind, Some(Part::Crown), None, 160);
                }
            }
        }
        _ => table(),
    }
    std::io::stdout().flush().expect("it can be read");
}
