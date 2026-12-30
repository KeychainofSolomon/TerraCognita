//! What is there to know about a world's plates, always measured the same way.
//!
//! Three things for whoever watches over it: **maps** of the whole world, by
//! land, plates, age and mountains, and as it was at any time since the one
//! continent; **numbers**, each beside what it is on the Earth; and **shapes
//! that do not look grown**: straight coasts, steps, beads in a row, round
//! blobs, combs. The window in the program (`tectonics_monitor.rs`), the page
//! that `--tectonics` writes and the tests all read this and nothing else.

use crate::coasts::Coasts;
use crate::drift::{Event, Picture, grid::COUNT, grid::Grid, grid::cell_of};
use crate::old_fires::Stage;
use crate::plates::{Meeting, Plates};
use crate::terrain::Planet;
use glam::DVec3;
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// What a map is coloured by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Land,
    Plates,
    Age,
    Ranges,
    Fires,
}

impl View {
    pub const ALL: [View; 5] = [
        View::Land,
        View::Plates,
        View::Age,
        View::Ranges,
        View::Fires,
    ];

    pub fn name(self) -> &'static str {
        match self {
            View::Land => "land and sea floor",
            View::Plates => "plates",
            View::Age => "age of the sea floor",
            View::Ranges => "mountains, young and old",
            View::Fires => "volcanoes",
        }
    }

    pub fn legend(self) -> &'static str {
        match self {
            View::Land => "Green low, brown high, white highest. The darker the sea, the deeper.",
            View::Plates => {
                "One colour for each plate, paler on land. Edges: red one dives, white two \
                 continents meet, blue they part, yellow they slide."
            }
            View::Age => "Red is floor made just now, blue is 150 million years old and more.",
            View::Ranges => {
                "Red ranges are being built, or were not long ago. Violet are old and worn."
            }
            View::Fires => {
                "Red burns or may again. Orange: mountains cut open. White: towers and walls. \
                 Violet: rings of hills. In the sea, green: reefs; blue: drowned."
            }
        }
    }
}

/// One place of a map.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub height: f32,
    pub plate: u8,
    pub meeting: Meeting,
    /// Kilometres to the nearest edge of a plate.
    pub edge: f32,
    /// Centimetres a year that the two plates close in there.
    pub closing: f32,
    /// Million years: the sea floor's age, and since mountains were built.
    pub age: f32,
    pub rest: f32,
    /// Metres that the plates' history piled up.
    pub up: f32,
    pub continent: f32,
}

fn ask(planet: &Planet, plates: &Plates, p: DVec3, spacing: f64) -> Point {
    let here = plates.at(p);
    let (grid, today) = (Grid::get(), &plates.today);
    Point {
        height: planet.unwatered(p, spacing).value as f32,
        plate: here.plate as u8,
        meeting: here.meeting,
        edge: (here.to_boundary / 1000.0) as f32,
        closing: (here.closing * 100.0) as f32,
        age: grid.read(&today.age, p) as f32,
        rest: grid.read(&today.rest, p) as f32,
        up: grid.read(&today.up, p) as f32,
        continent: here.continent as f32,
    }
}

/// Asks many places at once, on all hands.
fn ask_all(
    planet: &Planet,
    plates: &Plates,
    n: usize,
    at: &(dyn Fn(usize) -> DVec3 + Sync),
    spacing: f64,
) -> Vec<Point> {
    let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
    let all: Vec<usize> = (0..n).collect();
    std::thread::scope(|scope| {
        let jobs: Vec<_> = all
            .chunks(n.div_ceil(hands).max(1))
            .map(|part| {
                scope.spawn(move || {
                    (part.iter())
                        .map(|k| ask(planet, plates, at(*k), spacing))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        (jobs.into_iter())
            .flat_map(|job| job.join().expect("a map is made"))
            .collect()
    })
}

/// The whole world on a sheet: north up, twice as wide as high.
pub struct Map {
    pub wide: usize,
    pub points: Vec<Point>,
    /// Kilometres from one point to the next (at the equator, on a sheet of
    /// the whole world).
    step: f64,
    dots: Vec<(usize, [u8; 3], bool)>,
}

/// The direction of a point of a sheet, from 0 to 1 across and down.
pub fn direction(across: f64, down: f64) -> DVec3 {
    let (a, b) = (2.0 * PI * across, PI * (0.5 - down));
    let r = libm::cos(b);
    DVec3::new(r * libm::cos(a), libm::sin(b), -r * libm::sin(a))
}

/// Where a direction lies on a sheet, from 0 to 1 across and down.
pub fn on_sheet(p: DVec3) -> (f64, f64) {
    let a = libm::atan2(-p.z, p.x) / (2.0 * PI);
    (
        a.rem_euclid(1.0),
        0.5 - libm::asin(p.y.clamp(-1.0, 1.0)) / PI,
    )
}

type Rgb = [f32; 3];

fn ramp(t: f32, stops: &[(f32, Rgb)]) -> Rgb {
    let next = stops.iter().position(|s| t < s.0).unwrap_or(stops.len());
    if next == 0 {
        return stops[0].1;
    }
    let Some(b) = stops.get(next) else {
        return stops[stops.len() - 1].1;
    };
    let a = stops[next - 1];
    let k = (t - a.0) / (b.0 - a.0);
    std::array::from_fn(|c| a.1[c] + (b.1[c] - a.1[c]) * k)
}

fn of_height(h: f32) -> Rgb {
    ramp(
        h,
        &[
            (-9000.0, [12.0, 12.0, 34.0]),
            (-5600.0, [26.0, 38.0, 80.0]),
            (-3200.0, [44.0, 74.0, 122.0]),
            (-250.0, [88.0, 146.0, 172.0]),
            (-1.0, [132.0, 186.0, 194.0]),
            (0.0, [98.0, 128.0, 74.0]),
            (350.0, [140.0, 150.0, 88.0]),
            (900.0, [176.0, 154.0, 98.0]),
            (1700.0, [150.0, 112.0, 78.0]),
            (2800.0, [124.0, 92.0, 78.0]),
            (4200.0, [214.0, 210.0, 206.0]),
            (6000.0, [250.0, 250.0, 250.0]),
        ],
    )
}

fn of_plate(k: u8, continent: f32) -> Rgb {
    let t = f32::from(k) * 0.381_966 * std::f32::consts::TAU;
    let own = [t.cos(), (t - 2.1).cos(), (t + 2.1).cos()].map(|c| 118.0 + 58.0 * c);
    own.map(|c| c + (205.0 - c) * 0.42 * continent)
}

fn of_age(age: f32) -> Rgb {
    ramp(
        age,
        &[
            (0.0, [238.0, 84.0, 48.0]),
            (20.0, [244.0, 172.0, 82.0]),
            (55.0, [120.0, 176.0, 132.0]),
            (100.0, [52.0, 108.0, 148.0]),
            (150.0, [36.0, 44.0, 104.0]),
        ],
    )
}

fn of_range(up: f32, rest: f32) -> Rgb {
    let young = ramp(
        rest,
        &[
            (0.0, [236.0, 72.0, 50.0]),
            (40.0, [224.0, 150.0, 80.0]),
            (110.0, [150.0, 118.0, 150.0]),
            (250.0, [104.0, 84.0, 150.0]),
        ],
    );
    let much = ((up - 150.0) / 1500.0).clamp(0.0, 1.0).sqrt();
    std::array::from_fn(|c| 74.0 + (young[c] - 74.0) * much)
}

fn of_meeting(m: Meeting) -> Option<Rgb> {
    match m {
        Meeting::None => None,
        Meeting::Collision => Some([250.0, 250.0, 250.0]),
        Meeting::Diving | Meeting::Overriding => Some([226.0, 48.0, 40.0]),
        Meeting::Parting => Some([70.0, 130.0, 240.0]),
        Meeting::Sliding => Some([236.0, 206.0, 70.0]),
    }
}

pub fn of_stage(stage: Stage) -> [u8; 3] {
    match stage {
        Stage::Cut => [246, 150, 50],
        Stage::Neck => [250, 246, 236],
        Stage::Ring => [176, 120, 230],
        Stage::Island => [250, 214, 110],
        Stage::Atoll => [90, 230, 150],
        Stage::Tablemount | Stage::Seamount => [80, 140, 230],
    }
}

fn dots(planet: &Planet, place: &dyn Fn(DVec3) -> Option<usize>) -> Vec<(usize, [u8; 3], bool)> {
    let old = (planet.old_fires().map_or(&[][..], |o| &o.all).iter())
        .filter_map(|o| Some((place(o.at)?, of_stage(o.stage()), o.rise > 2500.0)));
    let young = (planet.volcanoes().map_or(&[][..], |v| &v.mounts).iter())
        .filter_map(|m| Some((place(m.at)?, [255, 60, 40], true)));
    old.chain(young).collect()
}

impl Map {
    pub fn of(planet: &Planet, wide: usize) -> Option<Self> {
        let plates = planet.plates()?;
        let tall = wide / 2;
        let at = |k: usize| {
            direction(
                ((k % wide) as f64 + 0.5) / wide as f64,
                ((k / wide) as f64 + 0.5) / tall as f64,
            )
        };
        let spacing = 2.0 * PI * planet.radius / wide as f64;
        let points = ask_all(planet, plates, wide * tall, &at, spacing);
        let place = |p: DVec3| {
            let (x, y) = on_sheet(p);
            let step = |t: f64, n: usize| ((t * n as f64) as usize).min(n - 1);
            step(y, tall) * wide + step(x, wide)
        };
        Some(Self {
            wide,
            points,
            step: spacing / 1000.0,
            dots: dots(planet, &|p| Some(place(p))),
        })
    }

    /// The land about a place, as seen from above, north up: `across` metres
    /// wide and as high.
    pub fn about(planet: &Planet, middle: DVec3, across: f64, side: usize) -> Option<Self> {
        let plates = planet.plates()?;
        let north = (DVec3::Y - middle * middle.y).normalize_or(DVec3::X);
        let east = north.cross(middle);
        let step = across / side as f64 / planet.radius;
        let at = |k: usize| {
            let (x, y) = ((k % side) as f64 + 0.5, (k / side) as f64 + 0.5);
            let half = 0.5 * side as f64;
            crate::cube::unit(middle + east * ((x - half) * step) + north * ((half - y) * step))
        };
        let spacing = across / side as f64;
        let points = ask_all(planet, plates, side * side, &at, spacing);
        let place = |p: DVec3| {
            let half = 0.5 * side as f64;
            let x = half + (p - middle).dot(east) / step;
            let y = half - (p - middle).dot(north) / step;
            let inside = |t: f64| (0.0..side as f64).contains(&t);
            (p.dot(middle) > 0.0 && inside(x) && inside(y)).then(|| y as usize * side + x as usize)
        };
        Some(Self {
            wide: side,
            points,
            step: spacing / 1000.0,
            dots: dots(planet, &place),
        })
    }

    pub fn tall(&self) -> usize {
        self.points.len() / self.wide
    }

    pub fn picture(&self, view: View) -> Vec<[u8; 3]> {
        let (wide, tall) = (self.wide, self.tall());
        let mut out: Vec<[u8; 3]> = (0..wide * tall)
            .map(|k| {
                let (x, y) = (k % wide, k / wide);
                let h = |x: usize, y: usize| self.points[y * wide + x % wide].height;
                let rise = (h(x + 1, y) - h(x + wide - 1, y))
                    + (h(x, (y + 1).min(tall - 1)) - h(x, y.saturating_sub(1)));
                let shade = (1.0 - rise * 0.008 / self.step as f32).clamp(0.45, 1.45);
                let p = &self.points[k];
                let line = f64::from(p.edge) < 0.6 * self.step;
                let base = match view {
                    View::Land => of_height(p.height),
                    View::Plates => match of_meeting(p.meeting).filter(|_| line) {
                        Some(c) => return c.map(|c| c as u8),
                        None => of_plate(p.plate, p.continent),
                    },
                    View::Age if p.continent > 0.5 => [96.0, 92.0, 88.0],
                    View::Age => of_age(p.age),
                    View::Ranges if p.height < 0.0 && p.up < 400.0 => [30.0, 40.0, 58.0],
                    View::Ranges => of_range(p.up, p.rest),
                    View::Fires if p.height < 0.0 => [28.0, 38.0, 58.0],
                    View::Fires => [66.0, 66.0, 62.0],
                };
                base.map(|c| (c * shade).clamp(0.0, 255.0) as u8)
            })
            .collect();
        if view == View::Fires {
            for (k, colour, large) in &self.dots {
                out[*k] = *colour;
                if *large {
                    for beside in [k + 1, k + wide] {
                        if let Some(c) = out.get_mut(beside) {
                            *c = *colour;
                        }
                    }
                }
            }
        }
        out
    }
}

/// The world as it was: land by its mountains, sea floor by its age, and the
/// edges of the plates.
pub fn picture_of(then: &Picture, wide: usize) -> Vec<[u8; 3]> {
    let tall = wide / 2;
    let cells: Vec<usize> = (0..wide * tall)
        .map(|k| {
            cell_of(direction(
                ((k % wide) as f64 + 0.5) / wide as f64,
                ((k / wide) as f64 + 0.5) / tall as f64,
            ))
        })
        .collect();
    (0..wide * tall)
        .map(|k| {
            let c = cells[k];
            let beside = [
                k + 1 - if k % wide == wide - 1 { wide } else { 0 },
                (k + wide).min(wide * tall - 1),
            ];
            if beside
                .iter()
                .any(|o| then.plate[cells[*o]] != then.plate[c])
            {
                return [206, 60, 44];
            }
            let up = then.up[c];
            let own = if then.land[c] {
                of_height(300.0 + 0.9 * up)
            } else if up > 2600.0 {
                [210.0, 190.0, 110.0]
            } else {
                of_height(-2900.0 - 260.0 * then.age[c].clamp(0.0, 120.0).sqrt())
            };
            own.map(|c| c as u8)
        })
        .collect()
}

/// How much longer a coast is by a ruler of 1 km than by one of 16, in per
/// cent. On the Earth (Richardson, and Mandelbrot after him) that is 143 for
/// Australia, which passes for middling, 200 for the west of Britain, one of the
/// most ragged, and 106 for South Africa, one of the smoothest.
fn of_coasts(coasts: &Coasts) -> Vec<Line> {
    let line = |what, share: f64, earth, range| {
        Some(Line {
            what,
            unit: "%",
            is: 100.0 * coasts.at_share(share)?.grows,
            earth,
            range,
        })
    };
    [
        line(
            "Length of a smooth coast, seen closer",
            0.1,
            106.0,
            (100.0, 130.0),
        ),
        line("Length of a middling coast", 0.5, 143.0, (125.0, 175.0)),
        line("Length of a ragged coast", 0.9, 200.0, (155.0, 300.0)),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Nine coasts from near by, 600 km across each, from the smoothest to the most
/// ragged: how wide the sheet is, and the sheet. For on a map of a whole world
/// one dot is 25 km, and what is wrong with a shore does not show.
pub fn sheet_of_coasts(planet: &Planet, coasts: &Coasts) -> Option<(usize, Vec<[u8; 3]>)> {
    const SIDE: usize = 360;
    let mut sheet = vec![[0; 3]; 9 * SIDE * SIDE];
    for k in 0..9 {
        let at = coasts.at_share(k as f64 / 8.0)?.at;
        let one = Map::about(planet, at, 600.0e3, SIDE)?.picture(View::Land);
        for (y, row) in one.chunks(SIDE).enumerate() {
            let from = (k / 3 * SIDE + y) * 3 * SIDE + k % 3 * SIDE;
            sheet[from..from + SIDE - 2].copy_from_slice(&row[..SIDE - 2]);
        }
    }
    Some((3 * SIDE, sheet))
}

/// The bare shape of the land in the round: a stretch `across` metres wide, seen
/// from the south, from as high over its middle as it is asked for (in degrees),
/// at its true height. No plants, no mist, no clouds: so that a shape can be
/// judged by itself, in seconds. As many dots high as half of `wide`.
pub fn in_the_round(
    planet: &Planet,
    middle: DVec3,
    across: f64,
    from: f64,
    wide: usize,
) -> Vec<[u8; 3]> {
    let north = (DVec3::Y - middle * middle.y).normalize_or(DVec3::X);
    let east = north.cross(middle);
    let side = wide;
    let step = across / side as f64;
    let ground = |x: f64, y: f64| {
        let p = middle + (east * x + north * y) / planet.radius;
        planet.height(p.normalize(), step).value as f32
    };
    let hands = std::thread::available_parallelism().map_or(2, |n| n.get());
    let rows: Vec<usize> = (0..=side).collect();
    let net: Vec<Vec<f32>> = std::thread::scope(|scope| {
        let ground = &ground;
        let jobs: Vec<_> = rows
            .chunks(rows.len().div_ceil(hands))
            .map(|part| {
                scope.spawn(move || {
                    let row = |y: &usize| {
                        let at = |k: usize| (k as f64 / side as f64 - 0.5) * across;
                        (0..=side).map(|x| ground(at(x), at(*y))).collect()
                    };
                    part.iter().map(row).collect::<Vec<Vec<f32>>>()
                })
            })
            .collect();
        (jobs.into_iter())
            .flat_map(|j| j.join().expect("rows are made"))
            .collect()
    });
    let read = |x: f64, y: f64| -> Option<(f32, [u8; 3])> {
        let (u, v) = (x / step + 0.5 * side as f64, y / step + 0.5 * side as f64);
        if !(0.0..(side - 1) as f64).contains(&u) || !(0.0..(side - 1) as f64).contains(&v) {
            return None;
        }
        let (i, j) = (u as usize, v as usize);
        let (a, b) = ((u - i as f64) as f32, (v - j as f64) as f32);
        let mix = |p: f32, q: f32, t: f32| p + (q - p) * t;
        let h = mix(
            mix(net[j][i], net[j][i + 1], a),
            mix(net[j + 1][i], net[j + 1][i + 1], a),
            b,
        );
        // Lit from the north-west, as every map with hills on it.
        let (dx, dy) = (net[j][i + 1] - net[j][i], net[j + 1][i] - net[j][i]);
        let facing = glam::Vec3::new(-dx, -dy, step as f32).normalize();
        let light = facing.dot(glam::Vec3::new(-0.62, 0.42, 0.66).normalize());
        let steep = ((1.0 - facing.z) * 7.0).clamp(0.0, 1.0);
        let base = of_height(h);
        let rock = [118.0, 104.0, 92.0];
        let lit = if h > 0.0 {
            0.28 + 1.05 * light.max(0.0)
        } else {
            1.0
        };
        let dot = std::array::from_fn(|c| {
            ((base[c] + (rock[c] - base[c]) * steep) * lit).clamp(0.0, 255.0) as u8
        });
        Some((h.max(0.0), dot))
    };
    let tall = wide / 2;
    let mut out = vec![[16, 14, 20]; wide * tall];
    // From nearest to farthest, each column filled upwards from what stands
    // before it.
    let (s, c) = from.to_radians().sin_cos();
    let away = 1.15 * across;
    let eye = (
        -away * c,
        away * s + f64::from(read(0.0, 0.0).map_or(0.0, |r| r.0)),
    );
    let lens = 1.35 * wide as f64;
    for column in 0..wide {
        let lean = (column as f64 + 0.5 - 0.5 * wide as f64) / lens;
        let mut filled = 0usize;
        let mut far = 0.35 * across;
        while far < 2.2 * across && filled < tall {
            // Along the ground: `far` metres in front of the eye.
            if let Some((h, dot)) = read(lean * far, eye.0 + far) {
                let down = eye.1 - f64::from(h);
                // Turned by how steeply it looks down.
                let (deep, up) = (far * c + down * s, far * s - down * c);
                let y = 0.5 * tall as f64 + up / deep * lens;
                let top = (y.max(0.0) as usize).min(tall);
                for y in filled..top {
                    out[(tall - 1 - y) * wide + column] = dot;
                }
                filled = filled.max(top);
            }
            far += (0.35 * step).max(far * 0.0006);
        }
    }
    out
}

/// A number, and between what it lies on a world like the Earth.
#[derive(Clone, Debug)]
pub struct Line {
    pub what: &'static str,
    pub unit: &'static str,
    pub is: f64,
    /// What the Earth has, as far as that is known.
    pub earth: f64,
    /// Below the first or above the second it is worth a look.
    pub range: (f64, f64),
}

impl Line {
    pub fn fits(&self) -> bool {
        (self.range.0..=self.range.1).contains(&self.is)
    }
}

/// A shape that does not look grown.
#[derive(Clone, Debug)]
pub struct Fault {
    pub what: &'static str,
    pub why: &'static str,
    /// How much of it there is, and how much may be.
    pub is: f64,
    pub most: f64,
    pub unit: &'static str,
    /// Where the worst is.
    pub at: Option<DVec3>,
}

impl Fault {
    pub fn fine(&self) -> bool {
        self.is <= self.most
    }
}

pub struct Report {
    pub lines: Vec<Line>,
    pub faults: Vec<Fault>,
    /// The old volcanoes by what has become of them.
    pub fires: BTreeMap<Stage, usize>,
    /// Stretches of coast, from the smoothest to the most ragged.
    pub coasts: Coasts,
}

const EARTH_AREA: f64 = 510.1;

impl Report {
    pub fn of(planet: &Planet) -> Option<Self> {
        let plates = planet.plates()?;
        let grid = Grid::get();
        let spacing = planet.radius * 0.5 * PI / crate::drift::grid::SIDE as f64;
        // (With hills in it that are smaller than the net: lace shows.)
        let points = ask_all(planet, plates, COUNT, &|c| grid.at[c], 0.35 * spacing);
        let mut fires: BTreeMap<Stage, usize> = BTreeMap::new();
        for old in planet.old_fires().map_or(&[][..], |o| &o.all) {
            *fires.entry(old.stage()).or_default() += 1;
        }
        let coasts = Coasts::of(planet, 60);
        let mut lines = lines(planet, plates, grid, &points, spacing);
        lines.extend(of_coasts(&coasts));
        let mut faults = faults(planet, grid, &points, spacing);
        faults.push(Fault {
            what: "Coasts as if drawn with a pen",
            why: "Some coasts are smooth, but few. Seen from far all of them look so.",
            is: 100.0 * coasts.bare(),
            most: 25.0,
            unit: "% of them",
            at: coasts.at_share(0.0).map(|s| s.at),
        });
        Some(Self {
            lines,
            faults,
            coasts,
            fires,
        })
    }

    pub fn line(&self, what: &str) -> Option<&Line> {
        self.lines.iter().find(|l| l.what == what)
    }

    /// All of it as plain text.
    pub fn text(&self) -> String {
        let mut out =
            String::from("What                                       Here     Earth   Expected\n");
        for l in &self.lines {
            let mark = if l.fits() { ' ' } else { '!' };
            out += &format!(
                "{mark} {:38} {:8.1} {:8.1}   {} to {} {}\n",
                l.what, l.is, l.earth, l.range.0, l.range.1, l.unit
            );
        }
        out += "\nShapes that do not look grown\n";
        for f in &self.faults {
            let mark = if f.fine() { ' ' } else { '!' };
            out += &format!(
                "{mark} {:38} {:8.2}   at most {} {}{}\n",
                f.what,
                f.is,
                f.most,
                f.unit,
                f.at.map_or(String::new(), |p| format!("; worst at {}", place(p)))
            );
        }
        out += "\nOld volcanoes: ";
        for (stage, n) in &self.fires {
            out += &format!("{n} {}; ", stage.name());
        }
        out + "\n"
    }
}

/// The separate lands of a world: for each cell its number, and the share of
/// the globe that each covers.
fn lands(grid: &Grid, land: &[bool]) -> (Vec<usize>, Vec<f64>) {
    let mut which = vec![usize::MAX; COUNT];
    let mut sizes = Vec::new();
    for start in 0..COUNT {
        if !land[start] || which[start] != usize::MAX {
            continue;
        }
        let k = sizes.len();
        let (mut line, mut size) = (vec![start], 0.0);
        which[start] = k;
        while let Some(c) = line.pop() {
            size += grid.share[c];
            for o in grid.beside[c] {
                let o = o as usize;
                if land[o] && which[o] == usize::MAX {
                    which[o] = k;
                    line.push(o);
                }
            }
        }
        sizes.push(size);
    }
    (which, sizes)
}

fn lines(
    planet: &Planet,
    plates: &Plates,
    grid: &Grid,
    points: &[Point],
    spacing: f64,
) -> Vec<Line> {
    let sum = |of: &dyn Fn(usize) -> f64| (0..COUNT).map(|c| of(c) * grid.share[c]).sum::<f64>();
    let is = |b: bool| f64::from(u8::from(b));
    let h = |c: usize| f64::from(points[c].height);
    let land = sum(&|c| is(h(c) > 0.0));
    let of_land = |k: f64| 100.0 * sum(&|c| is(h(c) > k)) / land;
    let dry: Vec<bool> = (0..COUNT).map(|c| h(c) > 0.0).collect();
    let (_, mut sizes) = lands(grid, &dry);
    sizes.sort_by(|a, b| b.total_cmp(a));
    let floor = |c: usize| points[c].continent < 0.3;
    let floors = sum(&|c| is(floor(c)));
    // How far one can be from any land.
    let far = grid.from_edge(|c| dry[c], 1.2);
    let lonely = far.iter().fold(0.0f32, |a, d| a.max(-d));
    // Along the edges of plates, as the history drew them: the sides between
    // cells of two plates. (A slanting line crosses four thirds as many sides
    // as it is long.)
    let edge = |of: &dyn Fn(&Point) -> bool| {
        let own = &plates.today.plate;
        let sides: usize = (0..COUNT)
            .filter(|c| of(&points[*c]))
            .map(|c| {
                (grid.beside[c].iter())
                    .filter(|o| own[**o as usize] != own[c])
                    .count()
            })
            .sum();
        0.5 * 0.785 * sides as f64 * spacing / 1.0e6
    };
    let speed = |p: DVec3, k: usize| plates.motion(k, p).length() * 100.0;
    let pace = |on_land: bool| {
        let of = |c: usize| (points[c].continent > 0.5) == on_land;
        sum(&|c| is(of(c)) * speed(grid.at[c], points[c].plate as usize)) / sum(&|c| is(of(c)))
    };
    let mut share = vec![0.0; plates.plates.len()];
    for c in 0..COUNT {
        share[points[c].plate as usize] += grid.share[c];
    }
    let peak = (0..COUNT).map(h).fold(f64::MIN, f64::max);
    let line = |what, unit, is: f64, earth, range| Line {
        what,
        unit,
        is,
        earth,
        range,
    };
    vec![
        line("Land", "% of the globe", 100.0 * land, 29.2, (23.0, 35.0)),
        line(
            "Largest land",
            "% of the globe",
            100.0 * sizes.first().unwrap_or(&0.0),
            15.6,
            (6.0, 24.0),
        ),
        line(
            "Lands over 1% of the globe",
            "",
            sizes.iter().filter(|s| **s > 0.01).count() as f64,
            4.0,
            (3.0, 9.0),
        ),
        line(
            "Islands over 30,000 km2",
            "",
            sizes
                .iter()
                .filter(|s| (3.0e4 / 5.1e8..0.01).contains(*s))
                .count() as f64,
            40.0,
            (10.0, 90.0),
        ),
        line(
            "Mean height of land",
            "m",
            sum(&|c| h(c).max(0.0)) / land,
            840.0,
            (560.0, 1050.0),
        ),
        line(
            "Land over 500 m",
            "% of the land",
            of_land(500.0),
            48.0,
            (32.0, 64.0),
        ),
        line(
            "Land over 1500 m",
            "% of the land",
            of_land(1500.0),
            15.0,
            (7.0, 22.0),
        ),
        line(
            "Highest ground on this coarse net",
            "m",
            peak,
            6500.0,
            (4000.0, 8500.0),
        ),
        line(
            "Mean depth of the sea",
            "m",
            -sum(&|c| h(c).min(0.0)) / (1.0 - land),
            3700.0,
            (3300.0, 4500.0),
        ),
        line(
            "Shallow sea, less than 200 m",
            "% of the globe",
            100.0 * sum(&|c| is((-200.0..0.0).contains(&h(c)))),
            5.5,
            (3.0, 12.0),
        ),
        line(
            "Farthest one can be from land",
            "km",
            f64::from(lonely) * planet.radius / 1000.0,
            2690.0,
            (1700.0, 5000.0),
        ),
        line("Plates", "", plates.plates.len() as f64, 15.0, (8.0, 20.0)),
        line(
            "Largest plate",
            "% of the globe",
            100.0 * share.iter().copied().fold(0.0, f64::max),
            20.0,
            (10.0, 34.0),
        ),
        line(
            "Speed of the sea floor",
            "cm a year",
            pace(false),
            5.5,
            (3.0, 8.0),
        ),
        line(
            "Speed of the continents",
            "cm a year",
            pace(true),
            2.6,
            (1.0, 5.0),
        ),
        line(
            // (With the cross faults between them, which these cells are too
            // wide to tell from them: 67 and 48 on the Earth.)
            "Edges that part, and their faults",
            "1000 km",
            edge(&|p| p.meeting == Meeting::Parting),
            115.0,
            (70.0, 150.0),
        ),
        line(
            "Edges where one dives",
            "1000 km",
            edge(&|p| matches!(p.meeting, Meeting::Diving | Meeting::Overriding)),
            69.0,
            (35.0, 110.0),
        ),
        line(
            "Edges where continents meet",
            "1000 km",
            edge(&|p| p.meeting == Meeting::Collision),
            23.0,
            (0.5, 40.0),
        ),
        line(
            "Mean age of the sea floor",
            "million years",
            sum(&|c| is(floor(c)) * f64::from(points[c].age)) / floors,
            64.0,
            (40.0, 95.0),
        ),
    ]
}

/// Whether the cells of a line near a cell lie as straight as if ruled:
/// kilometres off the best straight line, at the root of the mean square.
fn bent(grid: &Grid, line: &[bool], c: usize, reach: f64) -> Option<f64> {
    // Along the line only, not to another one near by.
    let (mut seen, mut next) = (vec![c], vec![c]);
    while let Some(k) = next.pop() {
        for a in grid.beside[k] {
            for b in std::iter::once(a).chain(grid.beside[a as usize]) {
                let b = b as usize;
                if line[b] && !seen.contains(&b) && grid.at[b].distance(grid.at[c]) < reach {
                    seen.push(b);
                    next.push(b);
                }
            }
        }
    }
    let p = grid.at[c];
    let e = crate::cube::unit(p.cross(if p.y.abs() < 0.8 { DVec3::Y } else { DVec3::X }));
    let n = p.cross(e);
    let at: Vec<(f64, f64)> = (seen.iter())
        .map(|k| {
            let d = grid.at[*k] - p;
            (d.dot(e), d.dot(n))
        })
        .collect();
    let many = at.len() as f64;
    let (mx, my) = at
        .iter()
        .fold((0.0, 0.0), |s, a| (s.0 + a.0 / many, s.1 + a.1 / many));
    let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
    for (x, y) in at {
        let (x, y) = (x - mx, y - my);
        xx += x * x / many;
        xy += x * y / many;
        yy += y * y / many;
    }
    let (half, root) = (
        0.5 * (xx + yy),
        (0.25 * (xx - yy) * (xx - yy) + xy * xy).sqrt(),
    );
    // Only where the line runs on to both sides.
    ((half + root).sqrt() > 0.45 * reach).then(|| (half - root).max(0.0).sqrt())
}

fn faults(planet: &Planet, grid: &Grid, points: &[Point], spacing: f64) -> Vec<Fault> {
    let r = planet.radius / 1000.0;
    let h = |c: usize| f64::from(points[c].height);
    let dry: Vec<bool> = (0..COUNT).map(|c| h(c) > 0.0).collect();
    let beside = |c: usize| grid.beside[c].map(|o| o as usize);
    // Ruled lines: the share of a line's places round which it is as good
    // as straight for a thousand kilometres.
    let ruled = |line: &[bool], what, why, most| {
        let (mut all, mut straight, mut worst) = (0.0, 0.0, (f64::MAX, None));
        for c in (0..COUNT).filter(|c| line[*c]).step_by(3) {
            let Some(off) = bent(grid, line, c, 500.0 / r) else {
                continue;
            };
            all += 1.0;
            let off = off * r;
            if off < 0.36 * spacing / 1000.0 {
                straight += 1.0;
            }
            if off < worst.0 {
                worst = (off, Some(grid.at[c]));
            }
        }
        Fault {
            what,
            why,
            is: 100.0 * straight / f64::max(all, 1.0),
            most,
            unit: "% of them",
            at: worst.1,
        }
    };
    let coast: Vec<bool> = (0..COUNT)
        .map(|c| dry[c] && beside(c).iter().any(|o| !dry[*o]))
        .collect();
    let edges: Vec<bool> = (0..COUNT)
        .map(|c| beside(c).iter().any(|o| points[*o].plate < points[c].plate))
        .collect();

    // Cliffs hundreds of metres high and hundreds of kilometres long, where
    // neither a trench nor a range nor a volcano is near.
    let quiet = |c: usize| {
        let p = &points[c];
        p.up < 500.0 && !(p.edge < 260.0 && p.meeting != Meeting::None)
    };
    let step = |on_land: bool, least: f64| {
        let (mut n, mut all, mut worst) = (0.0, 0.0, (0.0, None));
        for c in 0..COUNT {
            let fits = |k: usize| {
                if on_land {
                    points[k].continent > 0.99 && h(k) > 0.0
                } else {
                    points[k].continent < 0.01
                }
            };
            // Shores and the feet of ranges wander from where the plates drew
            // them (`coasts.rs`): so what is judged lies two cells from both.
            let clear = |k: usize| quiet(k) && fits(k);
            if !clear(c)
                || !(beside(c).iter()).all(|o| clear(*o) && beside(*o).iter().all(|o| clear(*o)))
            {
                continue;
            }
            all += 1.0;
            for o in beside(c) {
                if !quiet(o) || !fits(o) {
                    continue;
                }
                let by = (h(c) - h(o)).abs();
                let old = planet.old_fires().is_some_and(|f| {
                    f.near(grid.at[c]).any(|v| {
                        v.at.distance(grid.at[c]) * planet.radius < v.reach + 2.0 * spacing
                    })
                });
                if by > least && !old {
                    n += 1.0;
                    if by > worst.0 {
                        worst = (by, Some(grid.at[c]));
                    }
                    break;
                }
            }
        }
        (1000.0 * n / f64::max(all, 1.0), worst.1)
    };
    let (on_land, land_at) = step(true, 900.0);
    let (in_sea, sea_at) = step(false, 1300.0);

    // Land and sea by turns, cell by cell: a comb.
    let mut comb = (0.0, None);
    let mut specks = 0.0;
    for c in 0..COUNT {
        for way in [0usize, 2] {
            let mut run = 0;
            let mut at = c;
            for _ in 0..6 {
                let next = beside(at)[way];
                if dry[next] == dry[at] {
                    break;
                }
                run += 1;
                at = next;
            }
            if run >= 5 {
                comb.0 += 1.0;
                comb.1 = Some(grid.at[c]);
            }
        }
        if !dry[c] && beside(c).iter().all(|o| dry[*o]) {
            specks += 1.0;
        }
    }

    // Deep water that no strait leads to.
    let deep: Vec<bool> = (0..COUNT).map(|c| h(c) < -900.0).collect();
    let (which_deep, wide) = lands(grid, &deep);
    let main = (wide.iter().enumerate())
        .max_by(|a, b| a.1.total_cmp(b.1))
        .map_or(0, |(k, _)| k);
    let mut holes = (0.0, None);
    for (k, share) in wide.iter().enumerate() {
        // (From the size of Spain; smaller ones are lakes.)
        if k == main || *share < 0.0010 {
            continue;
        }
        let own: Vec<usize> = (0..COUNT).filter(|c| which_deep[*c] == k).collect();
        // Within a continent, not a corner of the sea behind some ridge.
        let rim = own.iter().flat_map(|c| beside(*c)).filter(|o| !deep[*o]);
        let (mut all, mut of_land) = (0.0, 0.0);
        for o in rim {
            all += 1.0;
            of_land += f64::from(points[o].continent);
        }
        if of_land > 0.8 * all {
            holes.0 += 1.0;
            holes.1 = Some(grid.at[own[own.len() / 2]]);
        }
    }

    // Lands as round as a coin.
    let (which, sizes) = lands(grid, &dry);
    let mut shores = vec![0.0; sizes.len()];
    let mut middles = vec![DVec3::ZERO; sizes.len()];
    for c in 0..COUNT {
        if dry[c] {
            let open = beside(c).iter().filter(|o| !dry[**o]).count() as f64;
            // (A slanting line crosses four thirds as many sides as it is long.)
            shores[which[c]] += open * spacing / 1000.0 * 0.785;
            middles[which[c]] += grid.at[c];
        }
    }
    let mut round = (0.0, None);
    for (k, size) in sizes.iter().enumerate() {
        let area = size * EARTH_AREA * 1.0e6;
        if area > 3.0e5 && 4.0 * PI * area / (shores[k] * shores[k]) > 0.80 {
            round.0 += 1.0;
            round.1 = Some(crate::cube::unit(middles[k]));
        }
    }

    // Volcanoes in a row, as evenly as beads on a string.
    let mut even = (0.0, None);
    if let Some(plates) = planet.plates() {
        for spot in 0..plates.hot_spots.len() {
            let chain: Vec<DVec3> = (plates.today.left.iter())
                .filter(|l| l.spot == spot)
                .map(|l| l.at)
                .collect();
            let gaps: Vec<f64> = chain.windows(2).map(|w| w[0].distance(w[1])).collect();
            if gaps.len() < 6 {
                continue;
            }
            let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
            let off = gaps.iter().map(|g| (g - mean) * (g - mean)).sum::<f64>() / gaps.len() as f64;
            if off.sqrt() / mean < 0.25 {
                even.0 += 1.0;
                even.1 = Some(chain[0]);
            }
        }
    }
    let fault = |what, why, is, most, unit, at| Fault {
        what,
        why,
        is,
        most,
        unit,
        at,
    };
    vec![
        ruled(
            &coast,
            "Coasts as straight as a ruler",
            "A coast follows faults, but bays and river mouths break it up.",
            9.0,
        ),
        ruled(
            &edges,
            "Edges of plates as straight as a ruler",
            "They bend round poles and are set off by cross faults.",
            16.0,
        ),
        fault(
            "Steps in quiet land",
            "Nothing lifts one side of a plain by 900 m and not the other. (The front of a range is one.)",
            on_land,
            2.0,
            "in 1000 places",
            land_at,
        ),
        fault(
            "Steps in quiet sea floor",
            "Away from trenches the floor sinks slowly. (Beside old cross faults a step is real.)",
            in_sea,
            4.0,
            "in 1000 places",
            sea_at,
        ),
        fault(
            "Combs of land and sea",
            "Land and water by turns, square by square: the grid shows.",
            comb.0,
            30.0,
            "places",
            comb.1,
        ),
        fault(
            "Shores like lace",
            "How long all shores are against the size of the lands.",
            shores.iter().sum::<f64>() / (sizes.iter().sum::<f64>() * EARTH_AREA * 1.0e6).sqrt(),
            42.0,
            "times the root of their area",
            None,
        ),
        fault(
            "Deep holes within continents",
            "A sea far below the shelves with land all round fills up in time. Few are left at once.",
            holes.0,
            3.0,
            "seas",
            holes.1,
        ),
        fault(
            "Lone holes in the land",
            "One square of sea with land all round. (Some are the heads of bays.)",
            specks,
            110.0,
            "holes",
            None,
        ),
        fault(
            "Lands as round as a coin",
            "What plates tear and press is never round.",
            round.0,
            1.0,
            "lands",
            round.1,
        ),
        fault(
            "Volcanoes in even rows",
            "Fires rest and flare: gaps in a chain differ.",
            even.0,
            0.0,
            "chains",
            even.1,
        ),
    ]
}

/// A place in degrees, as on a map: north and south of the equator, and east
/// or west of the middle of the sheet.
pub fn place(p: DVec3) -> String {
    let (x, y) = on_sheet(p);
    let (east, north) = (360.0 * x - 180.0, 90.0 - 180.0 * y);
    format!(
        "{:.0} {}, {:.0} {}",
        north.abs(),
        if north < 0.0 { "south" } else { "north" },
        east.abs(),
        if east < 0.0 { "west" } else { "east" }
    )
}

/// An event of the history in plain words.
pub fn tell(event: Event) -> &'static str {
    match event {
        Event::Tears => "A continent tears in two",
        Event::SeaTears => "A plate of sea floor breaks",
        Event::Meets => "Two continents collide",
        Event::Welds => "Two plates become one",
        Event::LeavesPiece => "A strip of land stays behind in a widening sea",
        Event::GivesUp => "A rift gives up",
    }
}

/// What the plates say of one place, in plain words.
pub fn here(planet: &Planet, up: DVec3) -> Vec<(&'static str, String)> {
    let Some(plates) = planet.plates() else {
        return vec![("Plates", "This body has none".into())];
    };
    let place = plates.at(up);
    let today = &plates.today;
    let grid = Grid::get();
    let north = (DVec3::Y - up * up.y).normalize_or(DVec3::X);
    let east = north.cross(up);
    let way = |v: DVec3| {
        const NAMES: [&str; 8] = [
            "north",
            "north-east",
            "east",
            "south-east",
            "south",
            "south-west",
            "west",
            "north-west",
        ];
        let a = libm::atan2(v.dot(east), v.dot(north)).rem_euclid(2.0 * PI);
        NAMES[(a / (PI / 4.0) + 0.5) as usize % 8]
    };
    let meets = match place.meeting {
        Meeting::None => "nothing: too far away",
        Meeting::Collision => "two continents press on each other",
        Meeting::Diving => "this plate dives under the other",
        Meeting::Overriding => "the other plate dives under this one",
        Meeting::Parting => "the two part",
        Meeting::Sliding => "the two slide past each other",
    };
    let up_here = grid.read(&today.up, up);
    let mut out = vec![
        (
            "Plate",
            format!("number {} of {}", place.plate + 1, plates.plates.len()),
        ),
        (
            "It moves",
            format!(
                "{:.1} cm a year, to the {}",
                place.motion.length() * 100.0,
                way(place.motion)
            ),
        ),
        (
            "Nearest edge",
            format!(
                "{:.0} km, with plate {}",
                place.to_boundary / 1000.0,
                place.other + 1
            ),
        ),
        ("There", meets.into()),
    ];
    if place.meeting != Meeting::None {
        let parts = place.closing < 0.0;
        out.push((
            if parts {
                "They part by"
            } else {
                "They close by"
            },
            format!("{:.1} cm a year", place.closing.abs() * 100.0),
        ));
    }
    if place.continent < 0.5 {
        out.push((
            "Sea floor made",
            format!("{:.0} million years ago", grid.read(&today.age, up)),
        ));
    } else {
        // (Where the rock lay when all land was one.)
        let home = plates.home(up);
        let from = home.distance(up) * planet.radius / 1000.0;
        out.push((
            "Since the one continent",
            format!("this land has moved {from:.0} km"),
        ));
    }
    if up_here > 150.0 {
        out.push((
            "Mountains",
            format!(
                "{up_here:.0} m piled up, last built {:.0} million years ago",
                grid.read(&today.rest, up)
            ),
        ));
    }
    if let Some(old) = planet.old_fires().and_then(|o| {
        o.near(up)
            .min_by(|a, b| a.at.distance(up).total_cmp(&b.at.distance(up)))
    }) {
        out.push((
            "Nearest old volcano",
            format!(
                "{:.0} km, out for {:.0} million years, now one of the {}",
                old.at.distance(up) * planet.radius / 1000.0,
                old.age,
                old.stage().name()
            ),
        ));
    }
    out
}
