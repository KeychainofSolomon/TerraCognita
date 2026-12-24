//! The plant lab: draws one world's family tree of plants as a page.
//!
//! `cargo run --release -p tc-worldgen --example plant_lab -- 1 2 3`
//! writes `plant-lab-1.html` and so on into the folder named by
//! `TC_LAB_OUT`, or the temporary folder. `--quiet` leaves the
//! catastrophes out. Every plant is drawn from the shape that the world's
//! own grower makes for it.

use std::fmt::Write as _;
use tc_worldgen::descent::{History, Lineage, Member, fungi, invented};
use tc_worldgen::flora::{Build, LEAF_TEXTURE, Shape, Storey, grow, leaf_texture};

struct Sprite {
    wide: usize,
    high: usize,
    /// As a picture for a page.
    data: String,
}

/// The green a plant's cover has, from where it lives.
fn green(m: &Member) -> [f32; 3] {
    let lush = [0.050, 0.110, 0.028];
    let dry = [0.135, 0.125, 0.045];
    let cold = [0.040, 0.090, 0.052];
    let dryness = ((0.45 - m.lives[1].0) / 0.25).clamp(0.0, 1.0);
    let chill = ((8.0 - m.lives[0].0) / 12.0).clamp(0.0, 1.0);
    let mut c = [0.0; 3];
    for k in 0..3 {
        let base = lush[k] + (cold[k] - lush[k]) * chill;
        c[k] = base + (dry[k] - base) * dryness;
    }
    c
}

/// Draws a shape from the side, as tall as `high` pixels.
fn draw(m: &Member, shape: &Shape, leaves: &[u8], high: usize) -> Sprite {
    let n = LEAF_TEXTURE as usize;
    let xs = shape.corners.iter().map(|c| c.at[0]);
    let ys = shape.corners.iter().map(|c| c.at[1]);
    let (left, right) = (
        xs.clone().fold(f32::MAX, f32::min),
        xs.fold(f32::MIN, f32::max),
    );
    let (low, top) = (
        ys.clone().fold(f32::MAX, f32::min).min(0.0),
        ys.fold(f32::MIN, f32::max),
    );
    let scale = high as f32 / (top - low).max(1.0e-3);
    let wide = (((right - left) * scale).ceil() as usize + 2).clamp(4, high * 8);
    let scale = scale.min((wide - 2) as f32 / (right - left).max(1.0e-3));
    let high = (((top - low) * scale).ceil() as usize + 2).max(4);
    let mut colour = vec![[0.0f32; 4]; wide * high];
    let mut depth = vec![f32::MIN; wide * high];
    let green = green(m);
    let light = glam::Vec3::new(0.45, 0.75, 0.48).normalize();
    for t in shape.triangles.chunks_exact(3) {
        let c = [0, 1, 2].map(|k| shape.corners[t[k] as usize]);
        let p = c.map(|c| {
            [
                (c.at[0] - left) * scale + 1.0,
                (top - c.at[1]) * scale + 1.0,
                c.at[2],
            ]
        });
        let part = c[0].part;
        if part >= 7.0 {
            continue;
        }
        let v = c.map(|c| glam::Vec3::from(c.at));
        let facing = (v[1] - v[0]).cross(v[2] - v[0]).normalize_or_zero();
        let lit = 0.55 + 0.6 * facing.dot(light).abs();
        let area =
            (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[2][0] - p[0][0]) * (p[1][1] - p[0][1]);
        if area.abs() < 1.0e-6 {
            continue;
        }
        let (x0, x1) = (
            p.iter()
                .map(|q| q[0])
                .fold(f32::MAX, f32::min)
                .floor()
                .max(0.0) as usize,
            (p.iter().map(|q| q[0]).fold(f32::MIN, f32::max).ceil() as usize).min(wide - 1),
        );
        let (y0, y1) = (
            p.iter()
                .map(|q| q[1])
                .fold(f32::MAX, f32::min)
                .floor()
                .max(0.0) as usize,
            (p.iter().map(|q| q[1]).fold(f32::MIN, f32::max).ceil() as usize).min(high - 1),
        );
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let w0 = ((p[1][0] - px) * (p[2][1] - py) - (p[2][0] - px) * (p[1][1] - py)) / area;
                let w1 = ((p[2][0] - px) * (p[0][1] - py) - (p[0][0] - px) * (p[2][1] - py)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let z = w0 * p[0][2] + w1 * p[1][2] + w2 * p[2][2];
                let at = y * wide + x;
                if z <= depth[at] {
                    continue;
                }
                let tint =
                    [0, 1, 2].map(|k| w0 * c[0].tint[k] + w1 * c[1].tint[k] + w2 * c[2].tint[k]);
                let rgb = if part < 3.0 {
                    // Wood, or a solid mass.
                    let own = if tint[0] < 0.0 {
                        [0.09, 0.07, 0.05]
                    } else {
                        tint
                    };
                    if m.glows && part >= 1.0 {
                        // Its own light, as it shows in the dark.
                        [0.25 + own[0] * 0.3, 0.85, 0.45 + own[2] * 0.3]
                    } else {
                        own.map(|c| c * lit)
                    }
                } else {
                    let u = w0 * c[0].on_card[0] + w1 * c[1].on_card[0] + w2 * c[2].on_card[0];
                    let v = w0 * c[0].on_card[1] + w1 * c[1].on_card[1] + w2 * c[2].on_card[1];
                    let (tx, ty) = (
                        ((u * n as f32) as usize).min(n - 1),
                        ((v * n as f32) as usize).min(n - 1),
                    );
                    let texel = &leaves[(ty * n + tx) * 4..][..4];
                    if texel[3] < 110 {
                        continue;
                    }
                    let shade = 0.45 + 0.85 * f32::from(texel[0]) / 255.0;
                    // Higher leaves get more of the light.
                    let height = 0.7 + 0.45 * (1.0 - py / high as f32);
                    if let Some(pale) = m.pale {
                        // No green: the colour it has instead.
                        pale.map(|c| c * 0.5 * shade)
                    } else if part < 5.0 {
                        [0, 1, 2].map(|k| green[k] * tint[k] * shade * height * 1.25)
                    } else {
                        tint.map(|c| c * 0.55 * shade)
                    }
                };
                depth[at] = z;
                colour[at] = [rgb[0], rgb[1], rgb[2], 1.0];
            }
        }
    }
    // To the screen's numbers, in few steps of colour: the crunch.
    let mut bytes = Vec::with_capacity(wide * high * 4);
    for c in &colour {
        for part in c.iter().take(3) {
            let seen = part.clamp(0.0, 1.0).powf(1.0 / 2.2);
            bytes.push(((seen * 14.0).round() / 14.0 * 255.0) as u8);
        }
        bytes.push((c[3] * 255.0) as u8);
    }
    let mut file = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut file, wide as u32, high as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("a picture's header");
        writer.write_image_data(&bytes).expect("a picture");
    }
    Sprite {
        wide,
        high,
        data: format!("data:image/png;base64,{}", base64(&file)),
    }
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for three in bytes.chunks(3) {
        let n = u32::from(three[0]) << 16
            | u32::from(*three.get(1).unwrap_or(&0)) << 8
            | u32::from(*three.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= three.len() {
                out.push(LETTERS[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Pixels a kind's picture is tall when it is made.
fn made_tall(m: &Member) -> usize {
    if m.fungus {
        return (30.0 + 26.0 * (m.kind.tallest * 100.0).log10().max(0.0)) as usize;
    }
    match m.kind.storey {
        Storey::Giant => 170,
        Storey::Canopy => 130,
        Storey::Under => 100,
        Storey::Brush => 70,
        Storey::Herb if m.kind.build == Build::Mound => 18,
        Storey::Herb => 44,
    }
}

fn family(name: &str) -> &str {
    name.split('-').next().unwrap_or(name)
}

/// Kinds side by side, each band of sizes to its own scale.
fn lineup(page: &mut String, tree: &Lineage, sprites: &[Sprite], who: &[usize]) {
    // The name of a band, kinds up to this many metres, and the pixels its tallest gets.
    let bands: [(&str, f32, f32); 4] = if tree.members[0].fungus {
        [
            ("Crusts and the smallest", 0.06, 40.0),
            ("Up to the ankle", 0.3, 110.0),
            ("Up to the knee and the hip", 1.6, 200.0),
            ("Taller than a person", 1000.0, 300.0),
        ]
    } else {
        [
            ("Mats and carpets", 0.3, 70.0),
            ("Herbs", 2.5, 170.0),
            ("Bushes, canes and small trees", 16.0, 230.0),
            ("Trees", 1000.0, 330.0),
        ]
    };
    let mut from = 0.0;
    for (name, upto, pixels) in bands {
        let mut here: Vec<usize> = who
            .iter()
            .copied()
            .filter(|i| {
                let t = tree.members[*i].kind.tallest;
                t > from && t <= upto
            })
            .collect();
        from = upto;
        if here.is_empty() {
            continue;
        }
        here.sort_by(|a, b| {
            let (x, y) = (&tree.members[*a], &tree.members[*b]);
            family(&x.name)
                .cmp(family(&y.name))
                .then(x.kind.tallest.total_cmp(&y.kind.tallest))
        });
        let tallest = here
            .iter()
            .map(|i| tree.members[*i].kind.tallest)
            .fold(0.0, f32::max);
        let per_metre = pixels / tallest;
        let bar = if tallest > 20.0 {
            10.0
        } else if tallest > 3.0 {
            1.0
        } else if tallest > 0.5 {
            0.5
        } else {
            0.1
        };
        let _ = write!(
            page,
            "<h3>{name} <span class=n>{} kinds</span></h3><div class=row><div class=bar style='height:{:.0}px'><span>{}</span></div>",
            here.len(),
            bar * per_metre,
            if bar >= 1.0 {
                format!("{bar:.0} m")
            } else {
                format!("{:.0} cm", bar * 100.0)
            },
        );
        for i in here {
            let (m, s) = (&tree.members[i], &sprites[i]);
            let high = (m.kind.tallest * per_metre).max(10.0);
            let wide = high * s.wide as f32 / s.high as f32;
            let _ = write!(
                page,
                "<figure{}><img src='{}' style='height:{high:.0}px;width:{wide:.0}px'><figcaption><b>{}</b><br>{}</figcaption></figure>",
                if m.glows { " class=glow" } else { "" },
                s.data,
                m.name,
                m.describe()
            );
        }
        page.push_str("</div>");
    }
}

fn colour_of(storey: Storey) -> &'static str {
    match storey {
        Storey::Herb => "#9a8f5a",
        Storey::Brush => "#b0763c",
        Storey::Under => "#6f9a4a",
        Storey::Canopy => "#3f8a5c",
        Storey::Giant => "#3a7f93",
    }
}

/// A list of inventions and when each was made, and the family tree.
fn descent(
    page: &mut String,
    tree: &Lineage,
    sprites: &[Sprite],
    table: &[(u16, &str, u16, f32)],
    of: &str,
) {
    let today = tree.alive(0.0);
    let _ = write!(page, "<h2>Inventions of the {of}</h2><ul>");
    for (bit, name, _, _) in table {
        let by: Vec<&Member> = tree.members.iter().filter(|m| m.gained == *bit).collect();
        match by.first() {
            Some(first) => {
                let have = today
                    .iter()
                    .filter(|i| tree.members[**i].has & bit != 0)
                    .count();
                let _ = write!(
                    page,
                    "<li><b>{name}</b>: first by {} {:.0} million years ago; invented {} time{}; {have} of today's kinds have it</li>",
                    first.name,
                    first.since,
                    by.len(),
                    if by.len() == 1 { "" } else { "s" }
                );
            }
            None => {
                let _ = write!(page, "<li><b>{name}</b>: never invented on this world</li>");
            }
        }
    }
    page.push_str("</ul>");
    family_tree(page, tree, sprites, table, of);
}

fn page(
    seed: u64,
    tree: &Lineage,
    sprites: &[Sprite],
    moulds: &Lineage,
    mould_sprites: &[Sprite],
    quiet: bool,
) -> String {
    let today = tree.alive(0.0);
    let mut page = String::new();
    let _ = write!(
        page,
        "<!doctype html><meta charset=utf-8><title>Plant lab, world {seed}</title><style>
body{{background:#17140f;color:#d9cfb8;font:14px/1.4 Georgia,serif;margin:24px;max-width:1500px}}
h1{{font-size:26px;margin:0 0 4px}}h2{{margin:34px 0 4px;border-bottom:1px solid #4a4030;padding-bottom:4px}}
h3{{margin:18px 0 6px;font-size:15px;color:#b9ab86}}.n{{color:#8a7f66;font-weight:normal}}
p{{max-width:900px;color:#b5aa90}}
.row{{display:flex;flex-wrap:wrap;align-items:flex-end;gap:14px 16px;background:#211c15;padding:14px;border-radius:6px}}
figure{{margin:0;display:flex;flex-direction:column;align-items:center;justify-content:flex-end}}
img,image{{image-rendering:pixelated}}
figcaption{{font-size:11px;text-align:center;max-width:120px;color:#a89c80;margin-top:4px}}figcaption b{{color:#e6dcc2}}
.bar{{width:5px;background:#d9cfb8;position:relative;margin-right:26px}}.bar span{{position:absolute;left:9px;bottom:0;font-size:11px;white-space:nowrap}}
.glow img{{filter:drop-shadow(0 0 4px #7dffb4) drop-shadow(0 0 11px #2fd184)}}
ul{{columns:2;max-width:1000px}}svg text{{font:11px Georgia,serif;fill:#cfc4a8}}
</style><h1>Plant lab: world {seed}</h1>"
    );
    let _ = write!(
        page,
        "<p>{} kinds have lived on this world since plants reached the land {} million years ago; {} live today. Every kind descends from one mat on wet ground, <b>{}</b>. Kinds whose names begin alike share an invention. {}</p>",
        tree.members.len(),
        tree.history.begins,
        today.len(),
        tree.members[0].name,
        if quiet {
            "This run has no catastrophes."
        } else {
            ""
        }
    );

    page.push_str("<h2>Today</h2>");
    lineup(&mut page, tree, sprites, &today);
    for event in &tree.history.events {
        let before = tree.alive(event.at + 1.0);
        let after = tree.alive(event.at - 1.0);
        let _ = write!(
            page,
            "<h2>Just before {}, {} million years ago</h2><p>{} kinds lived; {} came through.</p>",
            event.name,
            event.at,
            before.len(),
            after.len()
        );
        lineup(&mut page, tree, sprites, &before);
    }

    let fungi_today = moulds.alive(0.0);
    let glowing = fungi_today
        .iter()
        .filter(|i| moulds.members[**i].glows)
        .count();
    let _ = write!(
        page,
        "<h2>Fungi today</h2><p>{} kinds of fungus have lived here; {} live today, {} of them giving light at night. All descend from one crust on wet ground, <b>{}</b>. They follow the plants: wood, litter and trunks exist only where this world has trees.</p>",
        moulds.members.len(),
        fungi_today.len(),
        glowing,
        moulds.members[0].name
    );
    lineup(&mut page, moulds, mould_sprites, &fungi_today);
    descent(&mut page, tree, sprites, &invented::ALL, "plants");
    descent(
        &mut page,
        moulds,
        mould_sprites,
        &fungi::invented::ALL,
        "fungi",
    );
    page
}

fn family_tree(
    page: &mut String,
    tree: &Lineage,
    sprites: &[Sprite],
    table: &[(u16, &str, u16, f32)],
    of: &str,
) {
    // The tree: one row a kind, in the order of descent.
    let mut children = vec![Vec::new(); tree.members.len()];
    for (i, m) in tree.members.iter().enumerate() {
        if let Some(p) = m.parent {
            children[p].push(i);
        }
    }
    let mut order = Vec::new();
    let mut stack = vec![0usize];
    while let Some(i) = stack.pop() {
        order.push(i);
        stack.extend(children[i].iter().rev());
    }
    let mut row = vec![0usize; tree.members.len()];
    for (r, i) in order.iter().enumerate() {
        row[*i] = r;
    }
    let (left, width, pitch) = (20.0, 900.0, 24.0);
    let x = |at: f64| left + (tree.history.begins - at) / tree.history.begins * width;
    let y = |r: usize| 40.0 + r as f64 * pitch;
    let tall = y(order.len()) + 10.0;
    let _ = write!(
        page,
        "<h2>The family tree of the {of}</h2><p>Left is long ago, right is today. A line is a kind, for as long as it lived; a cross marks where it died out. Colours: <span style='color:{}'>herbs</span>, <span style='color:{}'>bushes</span>, <span style='color:{}'>small trees</span>, <span style='color:{}'>trees</span>, <span style='color:{}'>giants</span>.</p><svg width=1480 height={tall:.0}>",
        colour_of(Storey::Herb),
        colour_of(Storey::Brush),
        colour_of(Storey::Under),
        colour_of(Storey::Canopy),
        colour_of(Storey::Giant)
    );
    let mut at = tree.history.begins;
    while at >= 0.0 {
        let _ = write!(
            page,
            "<line x1={0:.0} x2={0:.0} y1=24 y2={tall:.0} stroke=#2c261c /><text x={0:.0} y=18 text-anchor=middle>{at:.0}</text>",
            x(at)
        );
        at -= 60.0;
    }
    for event in &tree.history.events {
        let _ = write!(
            page,
            "<rect x={:.0} y=24 width=5 height={:.0} fill=#a33a2a opacity=.55 /><text x={:.0} y=34 fill=#d0604c>{}</text>",
            x(event.at) - 2.0,
            tall - 24.0,
            x(event.at) + 6.0,
            event.name
        );
    }
    for (i, m) in tree.members.iter().enumerate() {
        let (x0, x1, yy) = (x(m.since), x(m.until.unwrap_or(0.0)), y(row[i]));
        let colour = colour_of(m.kind.storey);
        if let Some(p) = m.parent {
            let _ = write!(
                page,
                "<line x1={x0:.1} x2={x0:.1} y1={:.1} y2={yy:.1} stroke=#5a4f3a />",
                y(row[p])
            );
        }
        let _ = write!(
            page,
            "<line x1={x0:.1} x2={x1:.1} y1={yy:.1} y2={yy:.1} stroke={colour} stroke-width={} />",
            if m.until.is_none() { 4 } else { 2 }
        );
        if m.gained != 0 {
            let _ = write!(page, "<circle cx={x0:.1} cy={yy:.1} r=4 fill=#e8d27a />");
        }
        let s = &sprites[i];
        let high = 20.0;
        let wide = (high * s.wide as f64 / s.high as f64).min(60.0);
        let label_at = if m.until.is_some() {
            let _ = write!(
                page,
                "<text x={:.1} y={:.1} fill=#a0503c>&#10013;</text>",
                x1 - 3.0,
                yy + 4.0
            );
            x1 + 10.0
        } else {
            x1 + 8.0
        };
        let _ = write!(
            page,
            "<image href='{}' x={label_at:.1} y={:.1} width={wide:.1} height={high} preserveAspectRatio=none />",
            s.data,
            yy - high + 6.0
        );
        let invented = if m.gained != 0 {
            let name = table.iter().find(|t| t.0 == m.gained).map_or("", |t| t.1);
            format!(" — invents {name}")
        } else {
            String::new()
        };
        let _ = write!(
            page,
            "<text x={:.1} y={:.1} opacity={}>{}: {}{invented}</text>",
            label_at + wide + 5.0,
            yy + 4.0,
            if m.until.is_none() { 1.0 } else { 0.55 },
            m.name,
            m.describe()
        );
    }
    page.push_str("</svg>");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let quiet = args.iter().any(|a| a == "--quiet");
    let seeds: Vec<u64> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let out = std::env::var_os("TC_LAB_OUT")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let leaves = leaf_texture().remove(0);
    for seed in if seeds.is_empty() { vec![1] } else { seeds } {
        let mut history = History::usual();
        if quiet {
            history.events.clear();
        }
        let tree = Lineage::new(seed, history);
        let sprites: Vec<Sprite> = tree
            .members
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let shape = grow(&m.kind, 1000 + i as u64, 1).full;
                draw(m, &shape, &leaves, made_tall(m))
            })
            .collect();
        let today = tree.alive(0.0);
        let mut count = std::collections::BTreeMap::new();
        for i in &today {
            let m = &tree.members[*i];
            *count
                .entry(m.describe().split(',').next().unwrap_or("").to_string())
                .or_insert(0) += 1;
        }
        println!(
            "world {seed}: {} kinds in all, {} today: {count:?}",
            tree.members.len(),
            today.len()
        );
        let name = format!("plant-lab-{seed}{}.html", if quiet { "-quiet" } else { "" });
        let path = out.join(name);
        let moulds = Lineage::fungi(seed, &tree);
        let mould_sprites: Vec<Sprite> = moulds
            .members
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let shape = grow(&m.kind, 5000 + i as u64, 1).full;
                draw(m, &shape, &leaves, made_tall(m))
            })
            .collect();
        let mut fungal = std::collections::BTreeMap::new();
        for i in moulds.alive(0.0) {
            let m = &moulds.members[i];
            let what = m.describe();
            let what = what.split(',').next().unwrap_or("");
            let form = what.split_once(' ').map_or(what, |w| w.1).to_string();
            *fungal.entry(form).or_insert(0) += 1;
        }
        println!("  fungi: {} in all, today {fungal:?}", moulds.members.len());
        let text = page(seed, &tree, &sprites, &moulds, &mould_sprites, quiet);
        std::fs::write(&path, text).expect("a page");
        println!("  written to {}", path.display());
    }
}
