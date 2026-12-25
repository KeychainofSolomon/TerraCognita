//! Grows the bodies of what lives in the sea from the numbers of its kind.
//!
//! A body is one unit tall, or one unit long if it lies, and stands on the
//! origin; its place scales it. All of it is real surface: corals and
//! shells are solid, and weed is made of ribbons. Over it lies a skin, one of
//! the pictures of `skins.rs`, in metres of the grown body: it goes around a
//! limb a whole number of times, and its figures are smaller on thin limbs,
//! which are young. What rounds off at the top wears it from there outwards.
//!
//! What `many`, `wide` and `thick` of a kind mean:
//!
//! | Form | many | wide | thick |
//! |---|---|---|---|
//! | Kelp | stems | length of a blade | half the width of a stem |
//! | Palm | blades | length of a blade | half the width of the stem |
//! | Blade | blades | width of a blade | how frilled, 0 to 1 |
//! | Grass | ribbons | width of a ribbon | how far they lean apart |
//! | Weed, Branch, Fan | limbs from the foot, or how often it forks | half its spread | half the width of a limb |
//! | Dome | 1, or lumps on it | half its width | how lumpy |
//! | Pillar, Pipes, Whip | how many | half the spread | half the width of one |
//! | Table | knobs on it | half its width | thickness of the plate |
//! | Leafy | plates | half their spread | how upright, 0 to 1 |
//! | Vase | ribs | half its width | thickness of the wall |
//! | Anemone | tentacles | half the width of the crown | half the width of the body |
//! | Disc | ribs or tentacles, 0 for none | half its width | height in the middle |
//! | Pen | pairs of leaves | half the width | half the width of the stem |
//! | Lily | arms | half the width of the crown | half the width of the stalk, 0 for none |
//! | Cucumber | knobs; 1: a sail on its back | half its width | length of the knobs |
//! | SeaPig | pairs of legs | half its width | length of the legs |
//! | Clam | folds of the shell | height against length | how full it is |
//! | Shells | shells | length of one | how rounded |
//! | Urchin | spines | half the body's width | half the width of a spine |
//! | Star | arms | half the width of an arm at its foot | height |
//! | Lumps | lumps | half the width of one | how flat |
//! | Plumes | tubes | half the spread | half the width of one |
//! | Jelly | see `medusa.rs` | | |
//! | Nautilus | tentacles | how much wider each turn is | thickness against width |

use super::dwellers::{Dweller, Form, Glow, kinds};
use super::skins::{Skin, Traits};
use crate::flora::{Corner, Shape};
use crate::seed::mix;
use glam::{Quat, Vec3};
use std::f32::consts::TAU;

/// Shapes made of each kind, one in each of its colours.
pub const VARIANTS: usize = 3;

/// What a corner is made of: the ones of its `part`. The hundreds say which
/// skin it wears and the tens, from 0 to 9, how deep that is. Behind the
/// point a half is added if it gives light; the rest tells one piece from
/// the next.
const HARD: f32 = 0.0;
/// Bends with the water from its foot up.
const WEED: f32 = 1.0;
/// Stirs a little by itself.
const SOFT: f32 = 2.0;
/// A valve: opens and closes about the x axis, which is its hinge. This
/// one lies towards z, the other away from it.
const VALVE: f32 = 3.0;
const OTHER_VALVE: f32 = 5.0;
/// Draws back into the ground when something comes near.
const SHY: f32 = 4.0;
/// The bell of a jellyfish, which beats, and what trails below it.
pub(super) const BELL: f32 = 6.0;
pub(super) const TRAIL: f32 = 7.0;
/// Hard, on something that swims.
pub(super) const AFLOAT: f32 = 8.0;
/// A lip or a jaw of something soft: it stirs with its body, and draws
/// aside as the mouth opens. Where it goes is carried in place of its place
/// on a skin, which it does not wear: see `lip`.
pub(super) const MOUTH: f32 = 9.0;

/// What a corner of a lip or jaw carries: where it goes when its mouth
/// opens wide, in the body's own measure, as two numbers. A mouth on top
/// opens across the body's upright (x and z); a mouth in front opens up and
/// down, or sideways (y and z). Whichever is more is kept, and the second
/// is told from the first by adding 3.
pub(super) fn lip(by: Vec3) -> (f32, f32) {
    let by = by.clamp(Vec3::splat(-0.9), Vec3::splat(0.9));
    if by.y.abs() > by.x.abs() {
        (3.0 + by.y, by.z)
    } else {
        (by.x, by.z)
    }
}

/// Where a corner is while its mouth is `open`, from 0, shut, to 1. The
/// sea's drawing does the same (`sea.wgsl`).
pub fn opened(c: &Corner, open: f32) -> [f32; 3] {
    let [x, y, z] = c.at;
    if (c.part % 10.0).floor() != MOUTH {
        return c.at;
    }
    let [a, b] = c.on_card;
    if a > 1.5 {
        [x, y + (a - 3.0) * open, z + b * open]
    } else {
        [x + a * open, y, z + b * open]
    }
}

/// How far open a mouth is at `clock` seconds: it works a little all the
/// time, and now and then it gapes. A large one slowly. `lot` sets one
/// body's time apart from another's. The sea's drawing does the same.
pub fn gape(clock: f32, metres: f32, lot: f32) -> f32 {
    let n = (260.0 / (1.0 + 0.35 * metres)).floor().max(1.0);
    let t = clock * std::f32::consts::TAU / 4096.0;
    0.2 * (0.5 + 0.5 * (t * n * 4.0 + lot * 50.0).sin())
        + 0.8 * (t * n + lot * 31.0).sin().max(0.0).powi(6)
}

#[derive(Clone, Debug)]
pub struct Body {
    pub full: Shape,
    /// The same outline with far fewer triangles.
    pub simple: Shape,
}

pub(super) struct Dice(u64);

impl Dice {
    pub(super) fn roll(&mut self) -> f32 {
        self.0 = mix(self.0.wrapping_add(0x9e37_79b9_7f4a_7c15));
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }

    pub(super) fn between(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll()
    }
}

pub(super) fn blend(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * t.clamp(0.0, 1.0))
}

/// A direction around the upright, `turn` from 0 to 1.
pub(super) fn around(turn: f32) -> Vec3 {
    let (s, c) = (turn * TAU).sin_cos();
    Vec3::new(c, 0.0, s)
}

/// How a skin lies on a turned surface.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Lay {
    /// From its last row, the top, outwards in all directions.
    Cap,
    /// Around it, as on a pipe.
    Around,
    /// Around it so many times, and once from the last row to the first.
    Rays(f32),
}

pub(super) struct Maker {
    shape: Shape,
    pub(super) dice: Dice,
    skin: Skin,
    traits: Traits,
    glows: bool,
    /// Metres to the unit on a grown body.
    metres: f32,
    /// Where on a plain skin all corners lie.
    pub(super) plain: bool,
}

pub(super) type Inks = ([f32; 3], [f32; 3]);

impl Maker {
    pub(super) fn point(
        &mut self,
        at: Vec3,
        made: f32,
        lit: bool,
        own: f32,
        tint: [f32; 3],
        on_skin: (f32, f32),
    ) -> u16 {
        let glow = if lit && self.glows { 0.5 } else { 0.0 };
        let deep = (self.traits.relief * 9.0).round().clamp(0.0, 9.0);
        self.shape.corners.push(Corner {
            at: at.to_array(),
            part: f32::from(self.skin as u8) * 100.0 + deep * 10.0 + made + glow + own * 0.45,
            on_card: [on_skin.0, on_skin.1],
            tint,
        });
        (self.shape.corners.len() - 1) as u16
    }

    /// Wears another skin from now on, and returns the one before.
    pub(super) fn wear(&mut self, skin: Skin, traits: Traits) -> (Skin, Traits) {
        let before = (self.skin, self.traits);
        (self.skin, self.traits) = (skin, traits);
        before
    }

    /// Units of the body that one picture covers, around and along; 0 if it
    /// is fitted.
    pub(super) fn covers(&self) -> (f32, f32) {
        let (a, b) = self.skin.covers();
        let by = self.traits.scale / self.metres;
        (a * by, b * by)
    }

    pub(super) fn quad(&mut self, a: u16, b: u16, c: u16, d: u16) {
        self.shape.triangles.extend([a, b, c, a, c, d]);
    }

    /// Joins two rings of corners, or a ring and a point. The first corner
    /// of a ring stands twice, where the skin begins and ends.
    pub(super) fn join(&mut self, last: &[u16], ring: &[u16]) {
        for n in 0..last.len().max(ring.len()) - 1 {
            if last.len() == 1 {
                self.shape.triangles.extend([last[0], ring[n + 1], ring[n]]);
            } else if ring.len() == 1 {
                self.shape.triangles.extend([last[n], last[n + 1], ring[0]]);
            } else {
                self.quad(last[n], last[n + 1], ring[n + 1], ring[n]);
            }
        }
    }

    /// A tube through a row of places, each with half its width there. A
    /// width of nothing closes it to a point. The colour runs from one to
    /// the other along it.
    pub(super) fn tube(&mut self, places: &[(Vec3, f32)], sides: usize, made: f32, ink: Inks) {
        let own = self.dice.roll();
        let mut side = Vec3::X;
        let mut last: Vec<u16> = Vec::new();
        let end = (places.len() - 1) as f32;
        // How often the skin goes around, and how far it runs along.
        let thickest = places.iter().map(|p| p.1).fold(0.0, f32::max);
        let cover = self.covers();
        let times = if cover.0 > 0.0 {
            (TAU * thickest / cover.0).round().max(1.0)
        } else {
            1.0
        };
        let small = if cover.0 > 0.0 {
            (TAU * thickest / times / cover.0).clamp(0.08, 1.0)
        } else {
            1.0
        };
        let start = own * 7.0;
        let mut far = 0.0;
        for (k, (at, thick)) in places.iter().enumerate() {
            let before = places[k.saturating_sub(1)].0;
            let after = places[(k + 1).min(places.len() - 1)].0;
            let along = (after - before).normalize_or(Vec3::Y);
            side = (side - along * side.dot(along)).normalize_or(along.any_orthonormal_vector());
            let t = k as f32 / end;
            far += at.distance(before);
            let v = if made == TRAIL {
                t * 4.0
            } else if cover.1 > 0.0 {
                start + far / (cover.1 * small)
            } else {
                t
            };
            let tint = blend(ink.0, ink.1, t);
            let lit = t > 0.7;
            let ring: Vec<u16> = if *thick <= 0.0 {
                vec![self.point(*at, made, lit, own, tint, (0.5 * times, v))]
            } else {
                (0..=sides)
                    .map(|n| {
                        let round = n as f32 / sides as f32;
                        let turn = Quat::from_axis_angle(along, TAU * round);
                        let there = *at + turn * side * *thick;
                        self.point(there, made, lit, own, tint, (round * times, v))
                    })
                    .collect()
            };
            if !last.is_empty() {
                self.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// A ribbon through a row of places, each with half its width there. Its
    /// skin runs from rim to rim.
    pub(super) fn ribbon(&mut self, places: &[(Vec3, f32)], across: Vec3, made: f32, ink: Inks) {
        let own = self.dice.roll();
        let end = (places.len() - 1) as f32;
        let long = self.covers().1;
        let mut far = 0.0;
        let mut last: Option<(u16, u16)> = None;
        for (k, (at, half)) in places.iter().enumerate() {
            let t = k as f32 / end;
            far += at.distance(places[k.saturating_sub(1)].0);
            let v = if made == TRAIL {
                t * 4.0
            } else if long > 0.0 {
                own + far / long
            } else {
                t
            };
            let tint = blend(ink.0, ink.1, t);
            let lit = t > 0.7;
            let a = self.point(*at - across * *half, made, lit, own, tint, (0.0, v));
            let b = self.point(*at + across * *half, made, lit, own, tint, (1.0, v));
            if let Some((c, d)) = last {
                self.quad(c, d, b, a);
            }
            last = Some((a, b));
        }
    }

    /// A surface turned about the upright: rows of (half-width, height),
    /// with a rule that moves every corner in or out.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn turned(
        &mut self,
        rows: &[(f32, f32)],
        sides: usize,
        made: f32,
        middle: Vec3,
        lay: Lay,
        ink: Inks,
        bump: impl Fn(f32, f32) -> f32,
    ) {
        let own = self.dice.roll();
        let end = (rows.len() - 1) as f32;
        // The way along the surface, from the last row down to each.
        let mut from_top = vec![0.0; rows.len()];
        for k in (0..rows.len() - 1).rev() {
            let (a, b) = (rows[k], rows[k + 1]);
            from_top[k] = from_top[k + 1] + (a.0 - b.0).hypot(a.1 - b.1);
        }
        let whole = from_top[0].max(1.0e-3);
        let widest = rows.iter().map(|r| r.0).fold(0.0, f32::max);
        let cover = self.covers();
        let times = match lay {
            Lay::Rays(n) => n,
            _ if cover.0 > 0.0 => (TAU * widest / cover.0).round().max(1.0),
            _ => 1.0,
        };
        let shift = (own * 5.0, own * 11.0);
        let mut last: Vec<u16> = Vec::new();
        for (k, (wide, high)) in rows.iter().enumerate() {
            let t = k as f32 / end;
            let tint = blend(ink.0, ink.1, t);
            let ring: Vec<u16> = (0..=sides)
                .map(|n| {
                    let turn = n as f32 / sides as f32;
                    let by = bump(turn % 1.0, t);
                    let out = around(turn);
                    let at = middle + out * *wide * by + Vec3::Y * *high;
                    let on_skin = match lay {
                        Lay::Cap => (
                            shift.0 + out.x * from_top[k] / cover.0.max(1.0e-3),
                            shift.1 + out.z * from_top[k] / cover.1.max(1.0e-3),
                        ),
                        Lay::Around => (
                            turn * times,
                            if cover.1 > 0.0 {
                                shift.1 - from_top[k] / cover.1
                            } else {
                                1.0 - from_top[k] / whole
                            },
                        ),
                        Lay::Rays(_) => (turn * times, from_top[k] / whole),
                    };
                    self.point(at, made, t > 0.7, own, tint, on_skin)
                })
                .collect();
            if !last.is_empty() {
                self.join(&last, &ring);
            }
            last = ring;
        }
    }

    /// A spike: a cone of three sides.
    fn spike(&mut self, foot: Vec3, tip: Vec3, thick: f32, made: f32, ink: Inks) {
        self.tube(&[(foot, thick), (tip, 0.0)], 3, made, ink);
    }
}

/// Pieces of a branching body. `flat` presses it into one plane.
struct Forking {
    levels: u32,
    children: usize,
    /// How far a branch turns from its parent, in radians.
    turn: f32,
    /// Length of a branch against its parent.
    shorter: f32,
    flat: f32,
    /// Bends back towards the light.
    rises: f32,
    made: f32,
    sides: usize,
}

#[allow(clippy::too_many_arguments)]
fn fork(
    m: &mut Maker,
    how: &Forking,
    from: Vec3,
    along: Vec3,
    length: f32,
    thick: f32,
    level: u32,
    ink: Inks,
) {
    let bent = (along + Vec3::Y * how.rises * m.dice.roll()).normalize_or(Vec3::Y);
    let half = from + along * length * 0.5;
    let end = half + bent * length * 0.5;
    let last = level + 1 >= how.levels;
    let t = level as f32 / how.levels as f32;
    let colours = (
        blend(ink.0, ink.1, t * t * 0.6),
        if last {
            ink.1
        } else {
            blend(ink.0, ink.1, (t + 0.15) * t * 0.6)
        },
    );
    let ends = thick * if last { 0.45 } else { 0.8 };
    let bend = [(from, thick), (half, thick * 0.92), (end, ends)];
    let straight = [(from, thick), (end, ends)];
    // Twigs are too short to show that they bend.
    let places: &[(Vec3, f32)] = if last { &straight } else { &bend };
    m.tube(places, how.sides, how.made, colours);
    if last {
        return;
    }
    let plane = Vec3::Z;
    let start = m.dice.roll();
    for k in 0..how.children {
        let out = around((k as f32 + start) / how.children as f32 + m.dice.between(-0.08, 0.08));
        let side = (out - bent * out.dot(bent)).normalize_or(Vec3::X);
        let mut towards = bent * how.turn.cos() + side * how.turn.sin();
        towards -= plane * towards.dot(plane) * how.flat;
        if how.flat > 0.8 {
            // In a plane there are two sides only.
            let across = bent.cross(plane).normalize_or(Vec3::X);
            let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
            let by = how.turn * m.dice.between(0.45, 1.0) * sign;
            towards = bent * by.cos() + across * by.sin();
        }
        let from = from.lerp(
            end,
            if k == 0 {
                1.0
            } else {
                m.dice.between(0.55, 1.0)
            },
        );
        let length = length * how.shorter * m.dice.between(0.75, 1.15);
        fork(
            m,
            how,
            from,
            towards.normalize_or(Vec3::Y),
            length,
            ends,
            level + 1,
            ink,
        );
    }
}

fn shape_of(d: &Dweller, seed: u64, variant: usize, plain: bool) -> Shape {
    let mut m = Maker {
        shape: Shape::default(),
        dice: Dice(mix(seed ^ (variant as u64) << 40)),
        skin: d.skin,
        traits: d.traits,
        glows: d.glow != Glow::None,
        // Most stand at about four fifths of the tallest.
        metres: d.tallest * 0.8,
        plain,
    };
    let body = d.colours[variant % VARIANTS];
    let ink = (body, d.tip);
    let dark: [f32; 3] = body.map(|c| c * 0.45);
    let many = usize::from(d.many);
    // What its blades, tentacles and plumes wear.
    let frill = (d.frill, d.frill_traits);
    let bare = (Skin::Plain, Skin::Plain.usual());
    // Fewer pieces from afar, and wider ones, so that it covers as much.
    let few = |n: usize, least: usize| if plain { (n / 3).max(least.min(n)) } else { n };
    let widen = if plain { 1.7 } else { 1.0 };
    let sides = if plain { 3 } else { 5 };
    // A body with a frame of its own is grown from that, whatever its form
    // is called.
    if let Some(frame) = &d.frame {
        let swims = d.size == super::dwellers::Size::Swims;
        let weed = d.way == super::dwellers::Way::Light;
        super::frame::grow(&mut m, frame, d, body, swims, weed);
        return m.shape;
    }
    match d.form {
        Form::Kelp => {
            let stems = few(many, 2);
            for k in 0..stems {
                let turn = (k as f32 + m.dice.roll() * 0.6) / stems as f32;
                let out = around(turn);
                let lean = m.dice.between(0.02, 0.06);
                let phase = m.dice.roll() * TAU;
                // It rises to the surface and then trails along it.
                let at = |t: f32| {
                    let up = t.min(0.97);
                    let trail = (t - 0.97).max(0.0) * 1.0;
                    out * (lean * up + trail)
                        + Vec3::Y * up
                        + around(phase + up * 0.7) * 0.012 * (up * 9.0).sin()
                };
                let steps = if plain { 5 } else { 9 };
                let places: Vec<(Vec3, f32)> = (0..=steps)
                    .map(|i| {
                        let t = 1.12 * i as f32 / steps as f32;
                        (at(t), d.thick * widen * (1.0 - 0.5 * t))
                    })
                    .collect();
                m.tube(&places, 3, WEED, (blend(body, dark, 0.4), body));
                let stem = m.wear(frill.0, frill.1);
                let blades = if plain { 9 } else { 26 };
                for i in 0..blades {
                    let t = 0.06 + 1.04 * (i as f32 + m.dice.roll() * 0.5) / blades as f32;
                    let foot = at(t);
                    let side = around(phase + i as f32 * 0.39);
                    let long = d.wide * m.dice.between(0.75, 1.25) * if plain { 1.3 } else { 1.0 };
                    let droop = if t > 0.95 { -0.05 } else { 0.35 };
                    let across = (side.cross(Vec3::Y) + Vec3::Y * m.dice.between(-0.5, 0.5))
                        .normalize_or(Vec3::X);
                    let wide = long * 0.19 * widen;
                    m.ribbon(
                        &[
                            (foot, wide * 0.25),
                            (foot + side * long * 0.45 + Vec3::Y * long * 0.12, wide),
                            (foot + side * long - Vec3::Y * long * droop, wide * 0.15),
                        ],
                        across,
                        WEED,
                        (body, d.tip),
                    );
                }
                m.wear(stem.0, stem.1);
            }
        }
        Form::Palm => {
            let top = if d.wide > 0.3 {
                1.0 - d.wide * 0.35
            } else {
                1.0 - d.wide * 0.5
            };
            let lean = around(m.dice.roll()) * m.dice.between(0.02, 0.09);
            let at = |t: f32| lean * t * t + Vec3::Y * top * t;
            let made = if d.is_animal() { SOFT } else { WEED };
            m.tube(
                &[
                    (Vec3::ZERO, d.thick * 1.6 * widen),
                    (at(0.4), d.thick * widen),
                    (at(0.85), d.thick * 0.9 * widen),
                    (at(1.0), d.thick * 1.8 * widen),
                ],
                if plain { 3 } else { 4 },
                WEED,
                (dark, body),
            );
            m.wear(frill.0, frill.1);
            let blades = few(many, 5);
            for k in 0..blades {
                let side = around((k as f32 + m.dice.roll() * 0.7) / blades as f32);
                let long = d.wide * m.dice.between(0.75, 1.1);
                let up = m.dice.between(0.1, 0.65);
                let across = side.cross(Vec3::Y);
                let half = long * if made == SOFT { 0.09 } else { 0.10 } * widen;
                let foot = at(1.0);
                m.ribbon(
                    &[
                        (foot, half * 0.3),
                        (foot + (side * 0.35 + Vec3::Y * up * 0.45) * long, half),
                        (foot + (side * 0.75 + Vec3::Y * up * 0.40) * long, half),
                        (
                            foot + (side * 1.0 - Vec3::Y * (0.5 - up)) * long,
                            half * 0.2,
                        ),
                    ],
                    across,
                    made,
                    (body, d.tip),
                );
            }
        }
        Form::Blade => {
            for k in 0..few(many, 2) {
                let side = around((k as f32 + m.dice.roll()) / many as f32);
                let long = m.dice.between(0.65, 1.0);
                let lean = m.dice.between(0.12, 0.5);
                let across = side.cross(Vec3::Y);
                let steps = if plain { 3 } else { 6 };
                let places: Vec<(Vec3, f32)> = (0..=steps)
                    .map(|i| {
                        let t = i as f32 / steps as f32;
                        let wave = (t * 11.0 + k as f32).sin() * d.thick * d.wide * 0.35;
                        let half = d.wide * 0.5 * widen.sqrt() * (t * 2.9 + 0.22).sin().max(0.08);
                        (
                            (Vec3::Y * (t - 0.22 * lean * t * t) + side * lean * t * t) * long
                                + side * wave * t,
                            half,
                        )
                    })
                    .collect();
                m.ribbon(&places, across, WEED, (body, d.tip));
            }
        }
        Form::Grass => {
            for k in 0..few(many, 3) {
                let side = around((k as f32 + m.dice.roll()) / many as f32);
                let foot = side * m.dice.between(0.02, 0.22);
                let long = m.dice.between(0.6, 1.0);
                let across = around(m.dice.roll());
                let half = d.wide * widen * 1.4;
                m.ribbon(
                    &[
                        (foot, half * 0.8),
                        (foot + (Vec3::Y * 0.55 + side * d.thick * 0.3) * long, half),
                        (foot + (Vec3::Y + side * d.thick) * long, half * 0.35),
                    ],
                    across,
                    WEED,
                    (body, d.tip),
                );
            }
        }
        Form::Weed => {
            let how = Forking {
                levels: if plain { 2 } else { 3 },
                children: if plain { 2 } else { 3 },
                turn: 0.65,
                shorter: 0.62,
                flat: 0.0,
                rises: 0.6,
                made: WEED,
                sides: 3,
            };
            for k in 0..few(many, 3) {
                let side = around((k as f32 + m.dice.roll() * 0.8) / many as f32);
                let up = (Vec3::Y + side * d.wide * m.dice.between(0.4, 1.3)).normalize();
                let thick = d.thick * 0.55 * widen;
                fork(&mut m, &how, Vec3::ZERO, up, 0.45, thick, 0, ink);
            }
        }
        Form::Branch => {
            let how = Forking {
                levels: if plain { 2 } else { 3 },
                children: if d.many <= 3 { 3 } else { 2 },
                turn: 0.70,
                shorter: 0.72,
                flat: 0.0,
                rises: 0.9,
                made: HARD,
                sides: if plain { 3 } else { 4 },
            };
            for k in 0..few(many, 3) {
                let side = around((k as f32 + m.dice.roll() * 0.7) / few(many, 3) as f32);
                let out = d.wide * m.dice.between(0.5, 1.5) * 1.3;
                let up = (Vec3::Y + side * out).normalize();
                fork(
                    &mut m,
                    &how,
                    side * d.thick,
                    up,
                    0.42,
                    d.thick * widen,
                    0,
                    ink,
                );
            }
        }
        Form::Fan => {
            let how = Forking {
                levels: if plain { 3 } else { 5 },
                children: 2,
                turn: 0.62,
                shorter: 0.78,
                flat: 1.0,
                rises: 0.25,
                made: SOFT,
                sides: 3,
            };
            for k in 0..few(many, 2) {
                let lean = (k as f32 - 0.5 * (many as f32 - 1.0)) * 0.5 * d.wide / 0.6;
                let up = (Vec3::Y + Vec3::X * lean).normalize();
                fork(&mut m, &how, Vec3::ZERO, up, 0.28, d.thick * widen, 0, ink);
            }
        }
        Form::Dome => {
            let (rows, sides) = if plain { (3, 7) } else { (6, 13) };
            let phase = m.dice.roll() * TAU;
            let lumpy = d.thick;
            let rows: Vec<(f32, f32)> = (0..=rows)
                .map(|k| {
                    let t = k as f32 / rows as f32 * 1.45;
                    (d.wide * (t + 0.12).cos().max(0.02), t.sin() / 1.45f32.sin())
                })
                .collect();
            let lumps = many as f32;
            m.turned(
                &rows,
                sides,
                HARD,
                Vec3::Y * -0.03,
                Lay::Cap,
                ink,
                |turn, t| {
                    1.0 + lumpy * (turn * TAU * lumps + phase + t * 5.0).sin() * (1.0 - t)
                        + 0.05 * (turn * TAU * 2.0 + phase).sin()
                },
            );
        }
        Form::Pillar => {
            for k in 0..few(many, 4) {
                let side = around((k as f32 + m.dice.roll() * 0.8) / few(many, 4) as f32);
                let out = d.wide * m.dice.between(0.15, 1.0);
                let tall = if k == 0 {
                    1.0
                } else {
                    m.dice.between(0.45, 0.95)
                };
                let foot = side * out * 0.55;
                let top = side * out + Vec3::Y * tall;
                let thick = d.thick * m.dice.between(0.85, 1.2) * widen.sqrt();
                m.tube(
                    &[
                        (foot, thick * 1.1),
                        (foot.lerp(top, 0.55), thick),
                        (foot.lerp(top, 0.93), thick * 0.95),
                        (top, thick * 0.35),
                    ],
                    sides,
                    HARD,
                    ink,
                );
            }
        }
        Form::Table => {
            let around_it = if plain { 8 } else { 14 };
            let phase = m.dice.roll() * TAU;
            let plate = 1.0 - d.thick;
            let leather = d.wide < 0.8;
            m.turned(
                &[
                    (d.wide * 0.20, -0.05),
                    (d.wide * 0.16, plate * 0.55),
                    (d.wide * 0.55, plate * 0.88),
                    (d.wide, plate),
                    (d.wide * 0.97, plate + d.thick * 0.7),
                    (d.wide * 0.45, plate + d.thick * 0.55),
                    (0.01, plate + d.thick * 0.50),
                ],
                around_it,
                HARD,
                Vec3::ZERO,
                Lay::Cap,
                (dark, body),
                |turn, t| {
                    let fold = if leather { 0.16 } else { 0.07 };
                    1.0 + fold * t * (turn * TAU * if leather { 5.0 } else { 3.0 } + phase).sin()
                },
            );
            // Twigs that stand up from it.
            m.wear(bare.0, bare.1);
            for k in 0..if plain { 0 } else { many * 2 } {
                let out = around(k as f32 * 0.381_966)
                    * d.wide
                    * 0.88
                    * ((k as f32 + 0.5) / (many * 2) as f32).sqrt();
                let foot = out + Vec3::Y * (plate + d.thick * 0.45);
                let tip = foot + (Vec3::Y + out * 0.25).normalize() * d.thick * 0.75;
                let thick = d.wide * if leather { 0.020 } else { 0.030 };
                m.spike(foot, tip, thick, HARD, (body, d.tip));
            }
        }
        Form::Leafy => {
            let plates = few(many, 4);
            for k in 0..plates {
                let turn = (k as f32 * 0.381_966 + m.dice.roll() * 0.1).fract();
                let side = around(turn);
                let across = side.cross(Vec3::Y);
                let up = d.thick * m.dice.between(0.55, 1.1);
                let long = m.dice.between(0.6, 1.0);
                let made = if d.is_animal() { HARD } else { WEED };
                let own = m.dice.roll();
                // A fan of a plate, its rim frilled.
                let arcs = if plain { 3 } else { 6 };
                let foot = side * 0.04 * d.wide + Vec3::Y * 0.12 * (k as f32 / plates as f32);
                let mut rows: Vec<Vec<u16>> = Vec::new();
                for r in 0..3 {
                    let far = [0.05, 0.6, 1.0][r];
                    let tint = blend(body, d.tip, [0.0, 0.1, 1.0][r]);
                    let row = (0..=arcs)
                        .map(|i| {
                            let a = (i as f32 / arcs as f32 - 0.5) * 2.1;
                            let frill = if r == 2 {
                                (a * 6.0 + own * 9.0).sin() * 0.07
                            } else {
                                0.0
                            };
                            let out = side * a.cos() * d.wide + across * a.sin() * d.wide;
                            let high = (up + frill + 0.12 * a.cos()) * far;
                            let at = foot
                                + (out * (1.0 - 0.45 * up) + Vec3::Y * high)
                                    * far.sqrt()
                                    * far.sqrt()
                                    * long
                                    * 1.0;
                            let across =
                                i as f32 / arcs as f32 * if d.is_animal() { 2.0 } else { 1.0 };
                            let on_skin = if m.skin.covers().0 > 0.0 {
                                let c = m.covers();
                                (a * far * d.wide / c.0, far * d.wide.max(up) / c.1)
                            } else {
                                (across, far)
                            };
                            m.point(at, made, false, own, tint, on_skin)
                        })
                        .collect();
                    rows.push(row);
                }
                for r in 0..2 {
                    for i in 0..arcs {
                        let (a, b, c, e) = (
                            rows[r][i],
                            rows[r][i + 1],
                            rows[r + 1][i + 1],
                            rows[r + 1][i],
                        );
                        m.quad(a, b, c, e);
                    }
                }
            }
        }
        Form::Whip => {
            // Many of them stand on a bar, as the strings of a harp.
            let harp = many > 8;
            if harp {
                m.tube(
                    &[
                        (Vec3::X * -d.wide, d.thick),
                        (Vec3::Y * 0.10, d.thick * 1.6),
                        (Vec3::X * d.wide, d.thick),
                    ],
                    3,
                    HARD,
                    (body, body),
                );
            }
            let rods = few(many, 3);
            for k in 0..rods {
                let along = (k as f32 + 0.5) / rods as f32 * 2.0 - 1.0;
                let side = around(m.dice.roll());
                let (foot, top) = if harp {
                    let foot = Vec3::X * along * d.wide + Vec3::Y * 0.10 * (1.0 - along.abs());
                    (foot, foot + Vec3::Y * (0.9 - 0.25 * along.abs()))
                } else {
                    let tall = m.dice.between(0.7, 1.0);
                    (
                        side * 0.02,
                        side * d.wide * m.dice.between(0.3, 1.0) + Vec3::Y * tall,
                    )
                };
                let curl = around(m.dice.roll()) * if harp { 0.0 } else { 0.16 };
                if plain {
                    let ends = [(foot, d.thick * widen), (top, d.thick * widen)];
                    m.tube(&ends, 3, HARD, ink);
                    continue;
                }
                m.tube(
                    &[
                        (foot, d.thick * widen),
                        (foot.lerp(top, 0.35) + curl, d.thick * widen),
                        (foot.lerp(top, 0.70) - curl * 0.7, d.thick * 0.9 * widen),
                        (top, d.thick * if harp { 2.2 } else { 0.6 } * widen),
                    ],
                    3,
                    if harp { HARD } else { SOFT },
                    ink,
                );
            }
        }
        Form::Pipes => {
            for k in 0..few(many, 4) {
                let side = around(k as f32 * 0.381_966);
                let out = d.wide * ((k as f32 + 0.3) / many as f32).sqrt();
                let tall = if k == 0 {
                    1.0
                } else {
                    m.dice.between(0.5, 0.98)
                };
                let foot = side * out * 0.6;
                let top = side * out + Vec3::Y * tall;
                let thick = d.thick * m.dice.between(0.85, 1.15) * widen.sqrt();
                m.tube(
                    &[
                        (foot, thick * 0.75),
                        (foot.lerp(top, 0.5), thick),
                        (top, thick * 1.08),
                        (top - Vec3::Y * 0.01, thick * 0.72),
                        (foot.lerp(top, 0.70), thick * 0.55),
                    ],
                    if plain {
                        3
                    } else if many > 8 {
                        4
                    } else {
                        6
                    },
                    HARD,
                    (body, dark),
                );
            }
        }
        Form::Vase => {
            let around_it = if plain { 8 } else { 16 };
            let ribs = many as f32;
            let phase = m.dice.roll() * TAU;
            let inner = d.wide - d.thick;
            m.turned(
                &[
                    (d.wide * 0.55, -0.04),
                    (d.wide * 0.86, 0.22),
                    (d.wide, 0.58),
                    (d.wide * 0.90, 0.95),
                    (d.wide * 0.84, 1.0),
                    (inner * 0.80, 0.97),
                    (inner * 0.72, 0.62),
                    (0.01, 0.45),
                ],
                around_it,
                HARD,
                Vec3::ZERO,
                Lay::Around,
                (body, dark),
                |turn, t| {
                    1.0 + 0.09 * (1.0 - t) * (turn * TAU * ribs + phase).sin()
                        + 0.05 * (turn * TAU + phase).sin()
                },
            );
        }
        Form::Anemone => {
            let column = if d.wide > 0.6 && d.thick > 0.3 {
                0.45
            } else {
                0.72
            };
            m.turned(
                &[
                    (d.thick * 1.15, -0.03),
                    (d.thick * 0.85, column * 0.5),
                    (d.thick * 1.05, column),
                    (0.01, column * 0.97),
                ],
                if plain { 5 } else { 8 },
                HARD,
                Vec3::ZERO,
                Lay::Around,
                (dark, body),
                |_, _| 1.0,
            );
            m.wear(bare.0, bare.1);
            let arms = if plain { many / 6 } else { many };
            for k in 0..arms {
                let ring = if k % 3 == 0 { 0.55 } else { 0.95 };
                let side = around(k as f32 * 0.381_966 + m.dice.roll() * 0.03);
                let foot = side * d.thick * ring + Vec3::Y * column * 0.98;
                let out = d.wide * m.dice.between(0.75, 1.05) * (0.45 + 0.55 * ring);
                let tip = side * out.max(d.thick * ring) + Vec3::Y * m.dice.between(0.82, 1.0);
                let bend = foot.lerp(tip, 0.55) + Vec3::Y * 0.09;
                let thick = 0.018 * widen * (1.0 + d.thick);
                m.tube(
                    &[(foot, thick), (bend, thick * 0.8), (tip, thick * 0.35)],
                    3,
                    SOFT,
                    ink,
                );
            }
        }
        Form::Disc => {
            let around_it = if plain { 7 } else { 14 };
            let live = d.is_animal() && many > 0;
            // Plates and petals run from its middle to its rim.
            let fitted = d.skin.covers().0 == 0.0;
            let rays = if d.skin == Skin::Plates { 7.0 } else { 1.0 };
            m.turned(
                &[
                    (d.wide * 0.92, -0.02),
                    (d.wide, d.thick * 0.30),
                    (d.wide * 0.70, d.thick * 0.85),
                    (0.01, d.thick * if live { 0.80 } else { 1.0 }),
                ],
                around_it,
                HARD,
                Vec3::ZERO,
                if fitted { Lay::Rays(rays) } else { Lay::Cap },
                ink,
                |_, _| 1.0,
            );
            m.wear(bare.0, bare.1);
            for k in 0..if live { few(many, 6) } else { 0 } {
                let out = around(k as f32 * 0.381_966)
                    * d.wide
                    * 0.85
                    * ((k as f32 + 0.6) / many as f32).sqrt();
                let foot = out + Vec3::Y * d.thick * 0.7;
                m.spike(
                    foot,
                    foot + (Vec3::Y + out * 0.6) * d.wide * 0.32,
                    d.wide * 0.05 * widen,
                    SOFT,
                    ink,
                );
            }
        }
        Form::Pen => {
            let bow = around(m.dice.roll()) * 0.10;
            let at = |t: f32| Vec3::Y * t + bow * t * t;
            let steps = if plain { 3 } else { 5 };
            let stem: Vec<(Vec3, f32)> = (0..=steps)
                .map(|i| {
                    let t = i as f32 / steps as f32;
                    (at(t), d.thick * widen * (1.25 - t))
                })
                .collect();
            m.tube(&stem, 3, SOFT, (body, body));
            m.wear(frill.0, frill.1);
            let pairs = few(many, 5);
            for k in 0..pairs {
                let t = 0.28 + 0.70 * (k as f32 + 0.5) / pairs as f32;
                let long = d.wide * (0.35 + 0.65 * ((t - 0.28) * 4.0).sin().abs());
                for sign in [-1.0, 1.0] {
                    let side = Vec3::X * sign;
                    let foot = at(t);
                    let half = 0.42 / pairs as f32;
                    m.ribbon(
                        &[
                            (foot, half * 0.6),
                            (foot + side * long * 0.6 + Vec3::Y * long * 0.25, half),
                            (foot + side * long + Vec3::Y * long * 0.75, half * 0.4),
                        ],
                        (Vec3::Y * 0.8 + Vec3::Z * 0.6).normalize(),
                        SOFT,
                        ink,
                    );
                }
            }
        }
        Form::Lily => {
            let stalked = d.thick > 0.0;
            let heart = if stalked { 1.0 - d.wide } else { 0.12 };
            let bow = around(m.dice.roll()) * if stalked { 0.10 } else { 0.0 };
            if stalked {
                m.tube(
                    &[
                        (Vec3::ZERO, d.thick * widen),
                        (Vec3::Y * heart * 0.5 + bow, d.thick * widen),
                        (Vec3::Y * heart, d.thick * 2.2 * widen),
                    ],
                    3,
                    SOFT,
                    (body, body),
                );
            }
            m.wear(frill.0, frill.1);
            let arms = few(many, 6);
            for k in 0..arms {
                let side = around((k as f32 + m.dice.roll() * 0.5) / arms as f32);
                let foot = Vec3::Y * heart;
                let long = d.wide * m.dice.between(0.85, 1.1);
                let up = m.dice.between(0.6, 1.0);
                let half = long * 0.15 * widen.sqrt();
                m.ribbon(
                    &[
                        (foot, half * 0.4),
                        (foot + (side * 0.55 + Vec3::Y * 0.30 * up) * long, half),
                        (
                            foot + (side * 0.95 + Vec3::Y * 0.75 * up) * long,
                            half * 0.9,
                        ),
                        (
                            foot + (side * 0.80 + Vec3::Y * 1.05 * up) * long,
                            half * 0.3,
                        ),
                    ],
                    side.cross(Vec3::Y),
                    SOFT,
                    ink,
                );
            }
        }
        Form::Cucumber | Form::SeaPig => {
            let pig = d.form == Form::SeaPig;
            let steps = if plain { 4 } else { 8 };
            let lift = if pig { d.wide * 1.45 } else { d.wide * 0.85 };
            let sway = m.dice.between(-0.08, 0.08);
            let spine = |t: f32| Vec3::new(t - 0.5, lift, sway * (t * TAU).sin());
            let girth = |t: f32| d.wide * (t * 3.0 + 0.07).sin().max(0.10).sqrt();
            let places: Vec<(Vec3, f32)> = (0..=steps)
                .map(|i| {
                    let t = i as f32 / steps as f32;
                    (spine(t), if i == 0 || i == steps { 0.0 } else { girth(t) })
                })
                .collect();
            m.tube(&places, if plain { 5 } else { 8 }, HARD, (body, body));
            m.wear(bare.0, bare.1);
            if d.many == 1 {
                // A sail on its back.
                let side = Vec3::X;
                m.ribbon(
                    &[
                        (spine(0.12) + Vec3::Y * d.wide * 0.6, 0.06),
                        (spine(0.05) + Vec3::Y * d.thick * 0.35, 0.05),
                        (spine(-0.02) + Vec3::Y * d.thick * 0.62, 0.02),
                    ],
                    side,
                    SOFT,
                    ink,
                );
            }
            let feet = if pig { few(many, 2) } else { 0 };
            for k in 0..feet {
                let t = 0.14 + 0.72 * (k as f32 + 0.5) / feet as f32;
                for sign in [-1.0, 1.0] {
                    let hip = spine(t) + Vec3::new(0.0, -d.wide * 0.55, sign * d.wide * 0.55);
                    let foot = Vec3::new(hip.x, -0.01, hip.z * 1.5);
                    m.tube(&[(hip, 0.050), (foot, 0.035)], 3, HARD, (body, d.tip));
                }
            }
            if pig {
                for (t, long) in [(0.18, 0.55), (0.72, 0.42)] {
                    for sign in [-1.0, 1.0] {
                        let foot = spine(t) + Vec3::new(0.0, d.wide * 0.7, sign * d.wide * 0.4);
                        let tip = foot + Vec3::new(-0.15, long, sign * 0.22) * d.thick * 1.6;
                        m.spike(foot, tip, 0.035, SOFT, ink);
                    }
                }
            } else {
                for k in 0..if d.many > 1 { few(many, 6) } else { 0 } {
                    let t = 0.08 + 0.84 * m.dice.roll();
                    let up = m.dice.between(-0.05, 1.05) * std::f32::consts::PI;
                    let out = Vec3::new(0.0, up.sin(), up.cos());
                    let foot = spine(t) + out * girth(t) * 0.9;
                    let long = d.wide * d.thick * m.dice.between(0.5, 1.0);
                    let _ = k;
                    m.spike(foot, foot + out * long, d.wide * 0.20, HARD, ink);
                }
            }
            // The tentacles it feeds with, around its mouth.
            for k in 0..if plain { 0 } else { 7 } {
                let out = around(k as f32 / 7.0);
                let out = Vec3::new(0.35, out.x * 0.9, out.z);
                let foot = spine(1.0) - Vec3::X * 0.03 + Vec3::Y * -d.wide * 0.35;
                m.spike(foot, foot + out * d.wide * 0.55, 0.018, SOFT, ink);
            }
        }
        Form::Clam => {
            // The hinge is the x axis; at rest both valves stand upright.
            let (around_it, rows) = if plain { (5, 2) } else { (11, 4) };
            for sign in [-1.0_f32, 1.0] {
                let own = m.dice.roll();
                let valve = if sign > 0.0 { VALVE } else { OTHER_VALVE };
                let mut grid: Vec<Vec<u16>> = Vec::new();
                for r in 0..=rows {
                    let far = r as f32 / rows as f32;
                    let row = (0..=around_it)
                        .map(|i| {
                            let a = std::f32::consts::PI * i as f32 / around_it as f32;
                            let fold = if many > 0 {
                                (a * many as f32).sin().abs()
                            } else {
                                0.0
                            };
                            let reach = far * (1.0 + 0.10 * fold * far);
                            let full = d.thick * d.wide * 0.42;
                            let bulge = full * (1.0 - far * far) * a.sin().max(0.0).powf(0.4)
                                + 0.05 * fold * far * d.thick;
                            let at = Vec3::new(
                                -a.cos() * 0.5 * reach,
                                a.sin() * d.wide * reach,
                                sign * bulge * if r == 0 { 0.25 } else { 1.0 },
                            );
                            let tint = blend(dark, body, 0.3 + far);
                            m.point(
                                at,
                                valve,
                                false,
                                own,
                                tint,
                                (i as f32 / around_it as f32, far),
                            )
                        })
                        .collect();
                    grid.push(row);
                }
                for r in 0..rows {
                    for i in 0..around_it {
                        let (a, b, c, e) = (
                            grid[r][i],
                            grid[r][i + 1],
                            grid[r + 1][i + 1],
                            grid[r + 1][i],
                        );
                        m.quad(a, b, c, e);
                    }
                }
                // Its flesh: a frill inside the rim.
                let shell = m.wear(frill.0, frill.1);
                let mut last: Option<(u16, u16)> = None;
                for i in 0..=around_it {
                    let a = std::f32::consts::PI * (0.06 + 0.88 * i as f32 / around_it as f32);
                    let wave = (a * many.max(4) as f32 * 2.0).sin() * 0.03;
                    let rim = Vec3::new(-a.cos() * 0.47, a.sin() * d.wide * 0.93, 0.0);
                    let inner = Vec3::new(-a.cos() * 0.26, a.sin() * d.wide * 0.52, 0.0);
                    let p = m.point(
                        rim - Vec3::Z * sign * (0.02 + wave),
                        valve,
                        true,
                        own,
                        d.tip,
                        (i as f32 / around_it as f32 * 3.0, 0.0),
                    );
                    let q = m.point(
                        inner - Vec3::Z * sign * 0.05,
                        valve,
                        false,
                        own,
                        blend(d.tip, dark, 0.5),
                        (i as f32 / around_it as f32 * 3.0, 0.6),
                    );
                    if let Some((e, f)) = last {
                        m.quad(e, f, q, p);
                    }
                    last = Some((p, q));
                }
                m.wear(shell.0, shell.1);
            }
        }
        Form::Shells => {
            for k in 0..few(many, 5) {
                let out = around(k as f32 * 0.381_966) * 0.42 * (k as f32 / many as f32).sqrt();
                let up =
                    (Vec3::Y * m.dice.between(0.6, 1.2) + around(m.dice.roll()) * 0.7).normalize();
                let side = around(m.dice.roll());
                let side = (side - up * side.dot(up)).normalize_or(Vec3::X);
                let long = d.wide * m.dice.between(0.75, 1.2) * widen.sqrt();
                let full = up.cross(side) * long * 0.22 * d.thick;
                let half = side * long * 0.26;
                let foot = out + Vec3::Y * 0.02;
                let own = m.dice.roll();
                let a = m.point(foot, HARD, false, own, body, (0.5, 0.0));
                let b = m.point(
                    foot + up * long * 0.6 + half,
                    HARD,
                    false,
                    own,
                    body,
                    (1.0, 0.6),
                );
                let c = m.point(foot + up * long, HARD, false, own, d.tip, (0.5, 1.0));
                let e = m.point(
                    foot + up * long * 0.6 - half,
                    HARD,
                    false,
                    own,
                    body,
                    (0.0, 0.6),
                );
                for bulge in [full, -full] {
                    let mid = m.point(
                        foot + up * long * 0.55 + bulge,
                        HARD,
                        false,
                        own,
                        body,
                        (0.5, 0.55),
                    );
                    m.shape
                        .triangles
                        .extend([a, b, mid, b, c, mid, c, e, mid, e, a, mid]);
                }
            }
        }
        Form::Urchin => {
            let fitted = d.skin.covers().0 == 0.0;
            let middle = if d.wide < 0.25 {
                d.wide * 1.1 + 0.05
            } else {
                d.wide * 0.75
            };
            let rows: Vec<(f32, f32)> = (0..=4)
                .map(|k| {
                    let a = (k as f32 / 4.0 - 0.5) * std::f32::consts::PI;
                    (d.wide * a.cos().max(0.02), middle + d.wide * 0.75 * a.sin())
                })
                .collect();
            m.turned(
                &rows,
                if plain { 5 } else { 8 },
                HARD,
                Vec3::ZERO,
                if fitted { Lay::Rays(1.0) } else { Lay::Cap },
                (body, body),
                |_, _| 1.0,
            );
            m.wear(bare.0, bare.1);
            let spines = few(many, 12);
            for k in 0..spines {
                // Evenly over the ball, all but its foot.
                let y = 1.0 - 1.45 * (k as f32 + 0.5) / spines as f32;
                let out =
                    around(k as f32 * 0.381_966) * (1.0 - y * y).max(0.0).sqrt() + Vec3::Y * y;
                let long = (1.0 - middle).min(0.62) * m.dice.between(0.75, 1.0);
                let foot = Vec3::Y * middle + out * d.wide * 0.8;
                m.spike(foot, foot + out * long, d.thick * widen, SOFT, ink);
            }
        }
        Form::Star => {
            let thin = d.wide < 0.1;
            let turn = m.dice.roll();
            let arms = if plain && many > 6 { many / 2 } else { many };
            for k in 0..arms {
                let side = around(turn + k as f32 / arms as f32);
                let across = side.cross(Vec3::Y);
                let own = m.dice.roll();
                let steps = if plain {
                    1
                } else if thin {
                    5
                } else {
                    2
                };
                let curl = m.dice.between(-1.0, 1.0) * if thin { 0.16 } else { 0.03 };
                let cover = m.covers().0.max(1.0e-3);
                let on = |m: &mut Maker, at: Vec3, tint: [f32; 3]| {
                    let on_skin = ((at.x + at.y * 0.7) / cover, (at.z + at.y * 0.7) / cover);
                    m.point(at, HARD, false, own, tint, on_skin)
                };
                let mut last: Option<[u16; 3]> = None;
                for i in 0..=steps {
                    let t = i as f32 / steps as f32;
                    let mid = side * 0.5 * t + across * curl * (t * 5.0).sin() * t;
                    let half = d.wide * 0.5 * (1.0 - 0.86 * t);
                    let high = d.thick * (1.0 - 0.75 * t) + 0.01;
                    let tint = blend(body, d.tip, t * 0.7);
                    let row = [
                        on(&mut m, mid - across * half - Vec3::Y * 0.01, tint),
                        on(&mut m, mid + Vec3::Y * high, blend(tint, d.tip, 0.3)),
                        on(&mut m, mid + across * half - Vec3::Y * 0.01, tint),
                    ];
                    if let Some(l) = last {
                        m.quad(l[0], l[1], row[1], row[0]);
                        m.quad(l[1], l[2], row[2], row[1]);
                    }
                    last = Some(row);
                }
            }
            if many > 6 || thin {
                m.turned(
                    &[(0.13, -0.01), (0.11, d.thick), (0.01, d.thick * 1.25)],
                    if plain { 5 } else { 8 },
                    HARD,
                    Vec3::ZERO,
                    Lay::Cap,
                    (body, d.tip),
                    |_, _| 1.0,
                );
            }
        }
        Form::Lumps => {
            for k in 0..few(many, 4) {
                let out = around(k as f32 * 0.381_966) * 0.46 * (k as f32 / many as f32).sqrt();
                let r = d.wide * m.dice.between(0.6, 1.15) * widen.sqrt();
                let flat = if d.thick > 0.95 { 1.0 } else { d.thick };
                let high = r * flat;
                let phase = m.dice.roll() * TAU;
                m.turned(
                    &[
                        (r * 0.8, -0.02),
                        (r, high * 0.8),
                        (r * 0.62, high * 1.6),
                        (0.01, high * 1.95),
                    ],
                    if plain { 4 } else { 6 },
                    HARD,
                    out,
                    Lay::Cap,
                    ink,
                    |turn, _| 1.0 + 0.16 * (turn * TAU * 2.0 + phase).sin(),
                );
            }
        }
        Form::Plumes => {
            for k in 0..few(many, 4) {
                let side = around(k as f32 * 0.381_966);
                let out = d.wide * ((k as f32 + 0.2) / many as f32).sqrt();
                let tall = if k == 0 {
                    0.84
                } else {
                    m.dice.between(0.42, 0.82)
                };
                let foot = side * out * 0.35;
                let top = side * out + Vec3::Y * tall;
                let bend = foot.lerp(top, 0.5) + around(m.dice.roll()) * d.wide * 0.12;
                let thick = d.thick * widen.sqrt();
                m.tube(
                    &[(foot, thick), (bend, thick), (top, thick * 1.15)],
                    if plain { 3 } else { 5 },
                    HARD,
                    (blend(body, dark, 0.4), body),
                );
                let tube = m.wear(frill.0, frill.1);
                // The plume: a bunch of feathers, or a ring of petals.
                let short = d.thick > 0.06;
                let petals = if plain {
                    3
                } else if short {
                    7
                } else {
                    5
                };
                let long = if short {
                    d.thick * 1.3
                } else {
                    (0.16f32).max(d.thick * 6.0).min(0.26)
                };
                let half = if short { long * 0.26 } else { long * 0.27 } * widen;
                let up = (top - bend).normalize_or(Vec3::Y);
                for n in 0..petals {
                    let side = around(n as f32 / petals as f32);
                    let side = (side - up * side.dot(up)).normalize_or(Vec3::X);
                    let open = if short { 0.75 } else { 0.32 };
                    m.ribbon(
                        &[
                            (top + side * thick * 0.6, half * 0.6),
                            (top + (up * 0.55 + side * open) * long, half),
                            (top + (up * 1.0 + side * open * 0.9) * long, half * 0.3),
                        ],
                        side.cross(up),
                        SHY,
                        (blend(body, d.tip, 0.8), d.tip),
                    );
                }
                m.wear(tube.0, tube.1);
            }
        }
        Form::Jelly => {
            let medusa = d.medusa.unwrap_or(super::medusa::MEDUSA);
            super::medusa::grow(&mut m, &medusa, d, body);
        }
        Form::Nautilus => {
            // Every turn is `wide` times the one before: the shell keeps its
            // shape while it grows, as it must, for it can only add to its
            // mouth.
            let turns = 2.3f32;
            let steps = if plain { 11 } else { 30 };
            let grow = |a: f32| 0.5 * d.wide.powf(a - turns);
            let middle = Vec3::new(0.0, 0.52, 0.0);
            // The mouth looks forward and a little up.
            let place = |a: f32| {
                let turn = (a - turns) * TAU - 0.35;
                Vec3::new(turn.cos(), -turn.sin(), 0.0)
            };
            let own = m.dice.roll();
            let around_it = if plain { 6 } else { 10 };
            let mut last: Vec<u16> = Vec::new();
            for k in 0..=steps {
                let a = turns * (k as f32 / steps as f32).powf(0.8);
                let outer = grow(a);
                let inner = grow(a - 1.0) * 0.96;
                let heart = (outer + inner) * 0.5;
                let half = (outer - inner) * 0.5;
                let out = place(a);
                let ring: Vec<u16> = (0..=around_it)
                    .map(|n| {
                        let round = n as f32 / around_it as f32;
                        let (s, c) = (round * TAU).sin_cos();
                        let at =
                            middle + out * (heart + half * c) + Vec3::Z * half * s * d.thick * 1.6;
                        // Bands from the back down its sides, none on the
                        // front of the last turn: it is pale where it is seen
                        // from below and dark where it is seen from above.
                        let newest = (a - (turns - 0.32)) / 0.32;
                        let band = (a * 17.0 + 0.9 * s.abs()).sin() > -0.15;
                        let tint = if band && c > -0.55 && newest < 0.35 {
                            d.tip
                        } else {
                            body
                        };
                        m.point(at, AFLOAT, false, own, tint, (round, a * 1.5))
                    })
                    .collect();
                if !last.is_empty() {
                    m.join(&last, &ring);
                }
                last = ring;
            }
            // Its hood, eyes and arms.
            m.wear(frill.0, frill.1);
            let mouth = middle + place(turns) * grow(turns) * 0.64;
            let ahead = Vec3::new(0.92, 0.30, 0.0).normalize();
            let flesh = blend(d.tip, body, 0.35);
            m.tube(
                &[
                    (mouth - ahead * 0.12, 0.17),
                    (mouth + ahead * 0.03, 0.15),
                    (mouth + ahead * 0.10 + Vec3::Y * 0.05, 0.05),
                ],
                if plain { 4 } else { 7 },
                AFLOAT,
                (flesh, d.tip),
            );
            m.wear(bare.0, bare.1);
            for sign in [-1.0f32, 1.0] {
                let eye = mouth + ahead * 0.02 + Vec3::new(0.0, 0.0, sign * 0.14);
                m.tube(
                    &[(eye, 0.045), (eye + Vec3::Z * sign * 0.03, 0.02)],
                    if plain { 3 } else { 6 },
                    AFLOAT,
                    ([0.02, 0.015, 0.01], [0.02, 0.015, 0.01]),
                );
            }
            for k in 0..few(many, 5) {
                let side = around(k as f32 * 0.381_966) * 0.10;
                let foot = mouth + ahead * 0.06 + Vec3::new(0.0, side.x, side.z);
                let tip = foot
                    + ahead * m.dice.between(0.14, 0.26)
                    + Vec3::new(0.0, side.x * 1.6 - 0.05, side.z * 1.6);
                m.spike(foot, tip, 0.012 * widen, AFLOAT, (flesh, body));
            }
        }
    }
    let _ = m.plain;
    m.shape
}

/// Grows one variant of a kind. The same numbers give the same body.
pub fn grow(d: &Dweller, seed: u64, variant: usize) -> Body {
    Body {
        full: shape_of(d, seed, variant, false),
        simple: shape_of(d, seed, variant, true),
    }
}

/// Every variant of every kind, in the order of [`kinds`].
pub fn all() -> Vec<Body> {
    kinds()
        .iter()
        .enumerate()
        .flat_map(|(row, d)| (0..VARIANTS).map(move |v| grow(d, row as u64 + 1, v)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sea::dwellers::Size;

    #[test]
    fn every_kind_is_grown_whole_and_within_budget() {
        let all = all();
        let mut wrong = Vec::new();
        assert_eq!(all.len(), kinds().len() * VARIANTS);
        for (k, b) in all.iter().enumerate() {
            let d = &kinds()[k / VARIANTS];
            let (full, simple) = (b.full.triangles.len() / 3, b.simple.triangles.len() / 3);
            if k % VARIANTS == 0 {
                println!("{}: {full} triangles in full, {simple} simplified", d.name);
            }
            let (most, least) = match d.size {
                Size::Large => (900, 260),
                Size::Middle => (720, 220),
                Size::Small => (700, 140),
                Size::Swims => (1700, 260),
            };
            if full > most {
                wrong.push(format!("{}: {full}", d.name));
            }
            if simple > least || simple >= full {
                wrong.push(format!("{}: {simple} simplified", d.name));
            }
            for s in [&b.full, &b.simple] {
                assert!(
                    s.triangles
                        .iter()
                        .all(|i| usize::from(*i) < s.corners.len())
                );
                let mut top = 0.0f32;
                let mut out = 0.0f32;
                for c in &s.corners {
                    let at = Vec3::from(c.at);
                    assert!(at.is_finite(), "{}", d.name);
                    assert!((0.0..3000.0).contains(&c.part), "{}", d.name);
                    assert!(c.on_card.iter().all(|v| v.is_finite() && v.abs() < 900.0));
                    assert!(at.y > -0.35, "{}: {}", d.name, at.y);
                    top = top.max(at.y);
                    out = out.max(Vec3::new(at.x, 0.0, at.z).length());
                }
                let size = top.max(2.0 * out);
                if !(top < 1.7 && out < 1.8 && size > 0.45) {
                    wrong.push(format!("{}: {top} high, {out} out", d.name));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
        let again = super::all();
        assert_eq!(all[5].full.triangles, again[5].full.triangles);
        assert_eq!(all[5].full.corners[7].at, again[5].full.corners[7].at);
    }
}
