//! Where gates stand, and the frame that holds one.
//!
//! Every world, and every moon that can be walked on, has one place
//! chosen for a gate by the same rule: dry, nearly level ground that
//! is not fresh from the fire. The ground there is made level in a
//! round floor, so the gate stands true and the place can be found.
//!
//! A world is always made with at least two gates that last, and
//! they lead to each other: one on the world, one on its moon.
//!
//! The frame here is a stand-in: a plain stone archway that holds
//! the mouth, to be replaced by the real thing.

use super::Gate;
use crate::field::Field;
use crate::rubble::body::dice;
use crate::seed::{Subsystem, derive};
use glam::DVec3;
use std::f64::consts::TAU;

/// Radius of the level floor a gate stands on, metres.
pub const FLOOR: f64 = 9.0;
/// Metres from the gate's middle within which nothing grows.
pub const CLEAR: f64 = 10.0;
/// Beyond the floor the ground eases back to its own shape over this
/// many metres.
pub const EASES: f64 = 14.0;
/// A place is dry enough this many metres above the sea, clear of
/// tides and waves.
const DRY: f64 = 40.0;
/// And low enough to be free of lasting snow and thin air.
const LOW: f64 = 2_500.0;
/// The ground may rise or fall this much across the floor before it
/// is levelled.
const GENTLE: f64 = 2.0;
/// How many places are tried.
const TRIES: u64 = 3_000;

/// Half as wide as a gate's mouth is as it stands: one walks in with a hand's
/// breadth over the head. The arch round it is two and a half times as wide,
/// so that no light bends outside it.
const MOUTH: f64 = 0.96;
/// A short tunnel: the mouth is a window on the other place.
const THROAT: f64 = 0.5;
/// How far out the bending reaches.
pub(super) const BENDS: f64 = 0.12;

/// The place of a gate on one body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// Where, as a direction from the body's middle.
    pub up: DVec3,
    /// The line through the gate, along the ground: one walks through
    /// along it. North, as near as the ground allows.
    pub through: DVec3,
    /// Height of the level floor, metres, counted as the ground is.
    pub floor: f64,
    /// The gate itself.
    pub gate: Gate,
}

impl Site {
    /// Chooses the place by the one rule. `ground` gives the height
    /// of the body's own ground in a direction; `fresh` says whether
    /// the rock there is fresh from fire or from a fall; `sea` is
    /// true where the body has one.
    pub fn choose(
        seed: u64,
        radius: f64,
        sea: bool,
        ground: impl Fn(DVec3) -> f64,
        fresh: impl Fn(DVec3) -> bool,
    ) -> Self {
        let seed = derive(seed, Subsystem::Gates, 0);
        let mut second_best: Option<(f64, DVec3, f64)> = None;
        for attempt in 0..TRIES {
            // A direction, any on the ball as likely as any other.
            let y = dice(seed, attempt * 2) * 2.0 - 1.0;
            let round = dice(seed, attempt * 2 + 1) * TAU;
            let flat = (1.0 - y * y).max(0.0).sqrt();
            let up = DVec3::new(flat * round.cos(), y, flat * round.sin());
            let (north, east) = bearings(up);
            let here = ground(up);
            let step = FLOOR / radius;
            // Gentle across the floor, and no cliff where the ground
            // eases back to its own: three times as far out, three
            // times the rise allowed.
            let uneven = [north, -north, east, -east]
                .into_iter()
                .map(|way| {
                    let rise =
                        |far: f64| (ground((up + way * step * far).normalize()) - here).abs();
                    rise(1.0).max(rise(3.0) / 3.0)
                })
                .fold(0.0, f64::max);
            let dry = !sea || (DRY..=LOW).contains(&here);
            if dry && uneven <= GENTLE && !fresh(up) {
                return Self::at(up, here);
            }
            // Should no place pass, the gentlest dry one will do: a
            // world is never without its gate.
            let want = uneven + if dry { 0.0 } else { 1.0e6 };
            if second_best.is_none_or(|(best, _, _)| want < best) {
                second_best = Some((want, up, here));
            }
        }
        let (_, up, here) = second_best.expect("places were tried");
        Self::at(up, here.max(if sea { DRY } else { here }))
    }

    fn at(up: DVec3, floor: f64) -> Self {
        Self {
            up,
            through: bearings(up).0,
            floor,
            gate: Gate::new(MOUTH, THROAT, BENDS),
        }
    }

    /// The ground with the gate's floor laid into it: level within
    /// `FLOOR` metres of the gate, easing back to the ground's own
    /// shape beyond.
    pub fn level(&self, direction: DVec3, radius: f64, ground: Field) -> Field {
        let near = direction.dot(self.up);
        let reach = (FLOOR + EASES) / radius;
        // The quick way out, for nearly every piece of ground.
        if near < 1.0 - reach * reach {
            return ground;
        }
        let away = (direction - self.up * near).length() * radius;
        if away >= FLOOR + EASES {
            return ground;
        }
        let part = ((away - FLOOR) / EASES).clamp(0.0, 1.0);
        let own = part * part * (3.0 - 2.0 * part);
        Field {
            value: self.floor + (ground.value - self.floor) * own,
            slope: ground.slope * own,
        }
    }

    /// Height of the mouth's middle above the floor, metres: the
    /// mouth and the bent space round it just clear the floor.
    pub fn middle(&self) -> f64 {
        self.gate.mouth + self.gate.bends
    }

    /// How far it is from here along the ground, metres, and the
    /// bearing to walk, in degrees east of north.
    pub fn from(&self, here: DVec3, radius: f64) -> (f64, f64) {
        let here = here.normalize_or_zero();
        let angle = here.dot(self.up).clamp(-1.0, 1.0).acos();
        let (north, east) = bearings(here);
        let toward = self.up - here * here.dot(self.up);
        let bearing = toward.dot(east).atan2(toward.dot(north)).to_degrees();
        (angle * radius, (bearing + 360.0) % 360.0)
    }

    /// The stand-in frame, in the gate's own bearings: east, up,
    /// and along the line through; the floor's middle is nothing.
    pub fn frame(&self) -> Frame {
        Frame::archway(&self.gate)
    }
}

/// North and east along the ground at a place. The world's axis is
/// its Y; at the very poles another line serves.
fn bearings(up: DVec3) -> (DVec3, DVec3) {
    let east = DVec3::Y.cross(up);
    let east = if east.length_squared() < 1e-12 {
        DVec3::X
    } else {
        east.normalize()
    };
    (up.cross(east).normalize(), east)
}

/// Which body a gate stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    /// The world itself.
    World,
    /// One of its moons, by its place in the table.
    Moon(usize),
}

/// One gate of a world, and the one it leads to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    /// Its number, from one.
    pub number: u32,
    pub on: On,
    pub site: Site,
    /// The number of the gate at the other end.
    pub leads_to: u32,
}

/// Every gate a world is made with.
#[derive(Clone, Debug, PartialEq)]
pub struct Gates(pub Vec<Standing>);

impl Gates {
    /// The two that every world has: one on the world, one on its
    /// moon, each leading to the other.
    pub fn of(world: Site, moon: usize, on_moon: Site) -> Self {
        Self(vec![
            Standing {
                number: 1,
                on: On::World,
                site: world,
                leads_to: 2,
            },
            Standing {
                number: 2,
                on: On::Moon(moon),
                site: on_moon,
                leads_to: 1,
            },
        ])
    }

    /// The gate on a body.
    pub fn on(&self, body: On) -> Option<&Standing> {
        self.0.iter().find(|gate| gate.on == body)
    }

    /// The gate a gate leads to.
    pub fn beyond(&self, gate: &Standing) -> Option<&Standing> {
        self.0.iter().find(|other| other.number == gate.leads_to)
    }

    /// A page in plain words.
    pub fn page(&self) -> String {
        let mut page = String::from("The gates this world is made with:\n\n");
        for gate in &self.0 {
            let north = gate.site.up.y.clamp(-1.0, 1.0).asin().to_degrees();
            let east = gate.site.up.x.atan2(gate.site.up.z).to_degrees();
            page.push_str(&format!(
                "  Gate {}, on {}: at {:.2} degrees {}, {:.2} degrees {}.\n    Mouth {:.1} m across. It leads to gate {}.\n",
                gate.number,
                match gate.on {
                    On::World => "the world".to_string(),
                    On::Moon(moon) => format!("moon {}", moon + 1),
                },
                north.abs(),
                if north >= 0.0 { "north" } else { "south" },
                east.abs(),
                if east >= 0.0 { "east" } else { "west" },
                gate.site.gate.mouth * 2.0,
                gate.leads_to
            ));
        }
        page
    }
}

/// A shape of flat faces: the stand-in frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Frame {
    /// Corners: east, up, along the line through; metres.
    pub corners: Vec<[f32; 3]>,
    /// The stone's colour at each corner.
    pub colours: Vec<[f32; 3]>,
    /// Three corners to a face.
    pub triangles: Vec<u32>,
}

/// How many stones the arch is turned from. An odd number, so that
/// one sits at the crown.
const STONES: u32 = 9;

impl Frame {
    /// A doorway of plain stone, standing across the line through:
    /// two posts on wider feet, a round arch of nine stones turned
    /// over them with a prouder one at the crown, and a sill let
    /// into the floor. The mouth and the bent space round it hang
    /// inside the opening and touch nothing; the way under the arch
    /// is clear.
    pub fn archway(gate: &Gate) -> Self {
        let mut frame = Self::default();
        // The mouth and its bent space: nothing comes inside this.
        let reach = gate.mouth + gate.bends;
        let middle = reach;
        // Clear of it by a hand's breadth all round.
        let inside = reach + 0.10;
        let stone = gate.mouth * 0.40;
        let deep = gate.mouth * 0.50;
        for side in [-1.0, 1.0] {
            let x = side * (inside + stone * 0.5);
            // A post, from below the floor to where the arch springs.
            frame.block(
                DVec3::new(x, (middle - 0.3) * 0.5, 0.0),
                DVec3::new(stone, middle + 0.3, deep),
                0.50 + 0.02 * side as f32,
            );
            // Its foot.
            frame.block(
                DVec3::new(x, 0.15, 0.0),
                DVec3::new(stone * 1.35, 0.30, deep * 1.3),
                0.44,
            );
            // The stone the arch springs from.
            frame.block(
                DVec3::new(x, middle, 0.0),
                DVec3::new(stone * 1.2, 0.22, deep * 1.15),
                0.56,
            );
        }
        // The arch: wedges of stone round half a turn.
        let part = std::f64::consts::PI / STONES as f64;
        for number in 0..STONES {
            let crown = number == STONES / 2;
            let (near, far) = if crown {
                (inside, inside + stone * 1.25)
            } else {
                (inside, inside + stone)
            };
            let depth = if crown { deep * 1.15 } else { deep };
            let (from, to) = (part * number as f64, part * (number + 1) as f64);
            let at = |turn: f64, out: f64, z: f64| {
                DVec3::new(out * turn.cos(), middle + out * turn.sin(), z)
            };
            let half = depth * 0.5;
            frame.stone(
                [
                    at(from, near, -half),
                    at(from, far, -half),
                    at(to, far, -half),
                    at(to, near, -half),
                    at(from, near, half),
                    at(from, far, half),
                    at(to, far, half),
                    at(to, near, half),
                ],
                if crown {
                    0.58
                } else {
                    0.47 + 0.05 * (number % 2) as f32
                },
            );
        }
        // The sill, level with the floor.
        frame.block(
            DVec3::new(0.0, -0.15, 0.0),
            DVec3::new((inside + stone * 1.35) * 2.0, 0.30, deep * 1.3),
            0.40,
        );
        frame
    }

    /// A plain block with its middle at `middle`.
    fn block(&mut self, middle: DVec3, size: DVec3, shade: f32) {
        let corner = |x: f64, y: f64, z: f64| middle + DVec3::new(x, y, z) * size * 0.5;
        self.stone(
            [
                corner(-1.0, -1.0, -1.0),
                corner(1.0, -1.0, -1.0),
                corner(1.0, 1.0, -1.0),
                corner(-1.0, 1.0, -1.0),
                corner(-1.0, -1.0, 1.0),
                corner(1.0, -1.0, 1.0),
                corner(1.0, 1.0, 1.0),
                corner(-1.0, 1.0, 1.0),
            ],
            shade,
        );
    }

    /// One stone with six flat sides: four corners of its back face
    /// in order round it, then the four of its front face likewise.
    fn stone(&mut self, corners: [DVec3; 8], shade: f32) {
        let first = self.corners.len() as u32;
        for at in corners {
            self.corners.push([at.x as f32, at.y as f32, at.z as f32]);
            // Stone: grey, a little warm.
            self.colours.push([shade, shade * 0.97, shade * 0.90]);
        }
        const SIDES: [[u32; 4]; 6] = [
            [0, 3, 2, 1],
            [4, 5, 6, 7],
            [0, 1, 5, 4],
            [1, 2, 6, 5],
            [2, 3, 7, 6],
            [3, 0, 4, 7],
        ];
        for side in SIDES {
            let [p, q, r, s] = side.map(|corner| first + corner);
            self.triangles.extend_from_slice(&[p, q, r, p, r, s]);
        }
    }

    /// The shape as a plain .obj file, which most 3D programs open.
    /// Each corner carries its colour, as the rocks' files do.
    pub fn as_obj(&self) -> String {
        let mut file =
            String::from("# A stand-in frame for a gate: a stone archway. Metres; up is Y.\n");
        for (corner, colour) in self.corners.iter().zip(&self.colours) {
            file.push_str(&format!(
                "v {:.4} {:.4} {:.4} {:.3} {:.3} {:.3}\n",
                corner[0], corner[1], corner[2], colour[0], colour[1], colour[2]
            ));
        }
        for face in self.triangles.chunks_exact(3) {
            file.push_str(&format!(
                "f {} {} {}\n",
                face[0] + 1,
                face[1] + 1,
                face[2] + 1
            ));
        }
        file
    }
}

#[cfg(test)]
mod tests {
    use super::super::PERSON;
    use super::*;

    /// A made-up ball: rolling ground, a third of it under the sea.
    fn rolling(direction: DVec3) -> f64 {
        900.0 * (direction.x * 3.0).sin() * (direction.z * 2.0 + direction.y).cos() + 150.0
    }

    #[test]
    fn a_place_is_always_found_and_always_the_same() {
        let one = Site::choose(7, 6.0e6, true, rolling, |_| false);
        let again = Site::choose(7, 6.0e6, true, rolling, |_| false);
        assert_eq!(one, again);
        assert!((DRY..=LOW).contains(&one.floor), "{}", one.floor);
        assert!((one.up.length() - 1.0).abs() < 1e-9);
        // Another world, another place.
        assert_ne!(one.up, Site::choose(8, 6.0e6, true, rolling, |_| false).up);
        // Even a world that is all sea and all fire has its gate.
        let drowned = Site::choose(7, 6.0e6, true, |_| -500.0, |_| true);
        assert!(drowned.floor >= DRY);
        // And a ball with no sea takes any gentle ground.
        let dry = Site::choose(7, 1.0e6, false, |_| -300.0, |_| false);
        assert_eq!(dry.floor, -300.0);
    }

    #[test]
    fn fresh_rock_is_passed_over() {
        let anywhere = Site::choose(3, 6.0e6, true, |_| 100.0, |_| false);
        let not_there = Site::choose(3, 6.0e6, true, |_| 100.0, |up| up.dot(anywhere.up) > 0.99);
        assert!(not_there.up.dot(anywhere.up) <= 0.99);
    }

    #[test]
    fn the_floor_is_level_and_the_ground_beyond_is_its_own() {
        let radius = 6.0e6;
        let site = Site::choose(7, radius, true, rolling, |_| false);
        let (north, east) = bearings(site.up);
        let at = |metres: f64, way: DVec3| (site.up + way * (metres / radius)).normalize();
        let own = |direction: DVec3| Field {
            value: rolling(direction) + 30.0,
            slope: DVec3::X,
        };
        for way in [north, east, -north, (north + east).normalize()] {
            // On the floor: level, whatever the ground was.
            for metres in [0.0, 4.0, FLOOR - 0.1] {
                let made = site.level(at(metres, way), radius, own(at(metres, way)));
                assert_eq!(made.value, site.floor);
                assert_eq!(made.slope, DVec3::ZERO);
            }
            // Well beyond: untouched.
            let far = at(FLOOR + EASES + 1.0, way);
            assert_eq!(site.level(far, radius, own(far)), own(far));
            // Between: between.
            let part = at(FLOOR + EASES * 0.5, way);
            let made = site.level(part, radius, own(part)).value;
            let (low, high) = (
                site.floor.min(own(part).value),
                site.floor.max(own(part).value),
            );
            assert!((low..=high).contains(&made));
        }
        // The far side of the ball is untouched too.
        assert_eq!(site.level(-site.up, radius, own(-site.up)), own(-site.up));
    }

    #[test]
    fn the_way_to_a_gate_is_told_rightly() {
        let radius = 1.0e6;
        let site = Site::at(DVec3::Z, 0.0);
        // From a little south of it, the gate lies north.
        let (far, bearing) = site.from(DVec3::new(0.0, -0.01, 1.0), radius);
        assert!((far - 10_000.0).abs() < 10.0, "{far}");
        assert!(!(1.0..=359.0).contains(&bearing), "{bearing}");
        // From a little west of it, east.
        let west = -bearings(DVec3::Z).1;
        let (_, bearing) = site.from(DVec3::Z + west * 0.01, radius);
        assert!((bearing - 90.0).abs() < 1.0, "{bearing}");
        // Standing on it, no distance.
        assert!(site.from(DVec3::Z, radius).0 < 1e-3);
    }

    #[test]
    fn a_world_has_two_gates_that_lead_to_each_other() {
        let world = Site::choose(7, 6.0e6, true, rolling, |_| false);
        let moon = Site::choose(7, 1.0e6, false, rolling, |_| false);
        let gates = Gates::of(world, 2, moon);
        assert_eq!(gates.0.len(), 2);
        let here = gates.on(On::World).expect("one on the world");
        let there = gates.beyond(here).expect("it leads somewhere");
        assert_eq!(there.on, On::Moon(2));
        assert_eq!(gates.beyond(there), Some(here));
        assert!(gates.page().contains("moon 3"));
    }

    #[test]
    fn no_gate_is_wider_than_two_people_are_tall() {
        for site in [
            Site::at(DVec3::Y, 0.0),
            Site::choose(1, 6.0e6, true, rolling, |_| false),
        ] {
            assert!(site.gate.mouth * 2.0 <= PERSON * super::super::GREATEST);
        }
        // Asked for a greater one, the rule gives the greatest allowed.
        assert_eq!(Gate::new(50.0, 1.0, 1.0).mouth, PERSON);
    }

    #[test]
    fn the_stand_in_frame_holds_the_mouth_and_leaves_the_way_clear() {
        let site = Site::at(DVec3::Y, 0.0);
        let frame = site.frame();
        assert!(!frame.corners.is_empty());
        assert_eq!(frame.corners.len(), frame.colours.len());
        assert_eq!(frame.triangles.len() % 3, 0);
        assert!(
            frame
                .triangles
                .iter()
                .all(|&c| (c as usize) < frame.corners.len())
        );
        let middle = DVec3::new(0.0, site.middle(), 0.0);
        let reach = site.gate.mouth + site.gate.bends;
        for corner in &frame.corners {
            let at = DVec3::new(corner[0] as f64, corner[1] as f64, corner[2] as f64);
            // Nothing of it is inside the mouth or its bent space.
            assert!((at - middle).length() >= reach - 1e-3, "{at:?}");
            // And nothing stands in the walker's way along the line
            // through: a lane a person wide and tall, the length of
            // the floor.
            let in_lane =
                at.x.abs() < 0.5 && at.y > 0.05 && at.y < PERSON && at.z.abs() < FLOOR - 0.5;
            assert!(!in_lane, "{at:?}");
        }
        // It is a doorway: stone on both sides of the way and over it,
        // and it stands taller than the mouth.
        let has = |test: &dyn Fn(&[f32; 3]) -> bool| frame.corners.iter().any(test);
        assert!(has(&|c| c[0] > reach as f32 && c[1] < 1.0));
        assert!(has(&|c| c[0] < -(reach as f32) && c[1] < 1.0));
        assert!(has(
            &|c| c[0].abs() < 0.5 && c[1] > (site.middle() + reach) as f32
        ));
        assert!(frame.as_obj().starts_with("# A stand-in frame"));
    }
}
