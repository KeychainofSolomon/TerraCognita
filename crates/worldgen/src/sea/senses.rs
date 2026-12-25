//! Senses, laid out as the Theravada teaching lays them out. See
//! `docs/research/senses.md`.
//!
//! - There are **six doors**, each with its own kind of object: the eye and
//!   what is visible; the ear and sound; the nose and odour; the tongue and
//!   taste; the body and what can be touched, which is hardness, warmth and
//!   motion or pressure; and the mind, whose objects are those of the other
//!   five, kept and brought back.
//! - Nothing is sensed by a door alone. **Contact** is three things meeting:
//!   a door, an object in its reach, and attention. Attention takes one
//!   object at a time.
//! - With contact comes **feeling**: pleasant, unpleasant, or neither. And
//!   **perception**: the object is known for what it is, or is not.
//! - From feeling comes the urge: towards what is pleasant, away from what
//!   is unpleasant, and neither where an object is not made out.
//!
//! What water does to each door is physics. Light fades with depth; sound
//! carries far; an odour must be brought by the current; taste and touch
//! need the thing itself; motion of the water is felt a few body lengths
//! off. A door costs upkeep whether it is used or not, so a line in the
//! dark gives up its eyes.

/// The six doors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Door {
    Eye = 0,
    Ear = 1,
    Nose = 2,
    Tongue = 3,
    Body = 4,
    Mind = 5,
}

pub const DOORS: [Door; 6] = [
    Door::Eye,
    Door::Ear,
    Door::Nose,
    Door::Tongue,
    Door::Body,
    Door::Mind,
];

/// What a thing is to the one that meets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Food = 0,
    Hunter = 1,
    Kin = 2,
    Other = 3,
}

/// Feeling: one of three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feeling {
    Pleasant,
    Unpleasant,
    Neither,
}

/// What follows from feeling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Urge {
    Towards,
    Away,
    None,
}

/// What a kind inherits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Senses {
    /// How keen each door is, from 0, which is no such door, to 1. The
    /// mind's is how long it keeps an object once the others have lost it.
    pub keen: [f32; 6],
    /// How each kind of thing feels to it, from -1, unpleasant, to 1,
    /// pleasant: food, hunter, kin, other.
    pub feels: [f32; 4],
}

/// Something that can be sensed.
#[derive(Clone, Copy, Debug)]
pub struct Object {
    pub what: What,
    /// Metres away.
    pub far: f32,
    /// How much it shows in daylight, from its size and its colours; and
    /// how much light of its own it gives.
    pub shows: f32,
    pub glows: f32,
    /// How loud; how strong its odour; how much it stirs the water.
    pub sounds: f32,
    pub smells: f32,
    pub stirs: f32,
    /// Whether the water flows from it to the one that senses: an odour
    /// travels only with the water.
    pub upstream: bool,
}

/// The water both are in.
#[derive(Clone, Copy, Debug)]
pub struct Water {
    /// Daylight that is left here, 0 to 1.
    pub light: f32,
    /// Metres one can see through it at best.
    pub clear: f32,
    /// How loud the sea itself is, 0 to 1.
    pub noise: f32,
    /// The length of the one that senses, in metres.
    pub body: f32,
}

/// A meeting of a door, an object and attention.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// Which of the objects.
    pub object: usize,
    pub door: Door,
    /// How strongly, from 0 to 1.
    pub strength: f32,
    /// Whether it is made out for what it is.
    pub known: bool,
    pub feeling: Feeling,
    pub urge: Urge,
}

impl Senses {
    /// A crust on a rock: it feels what touches it and tastes the water.
    pub const FIRST: Senses = Senses {
        keen: [0.0, 0.0, 0.0, 0.3, 0.3, 0.0],
        feels: [0.6, -0.6, 0.0, 0.0],
    };

    /// How strongly a door meets an object, from 0 to 1. Zero is out of
    /// its reach. The eye and the ear take what is far off; the nose,
    /// the tongue and the body take only what has come to them.
    pub fn meets(&self, door: Door, o: &Object, w: &Water) -> f32 {
        let keen = self.keen[door as usize];
        if keen <= 0.0 {
            return 0.0;
        }
        let near = |reach: f32| (1.0 - o.far / reach.max(1e-3)).clamp(0.0, 1.0);
        match door {
            // By the light that is there, or by the thing's own.
            Door::Eye => {
                let lit = (o.shows * w.light).max(o.glows * (1.0 - 0.7 * w.light));
                keen * lit.min(1.0) * near(w.clear * (0.3 + 0.7 * keen))
            }
            // Sound carries far in water, and is drowned by other sound.
            Door::Ear => keen * (o.sounds - w.noise).max(0.0) * near(400.0 * keen),
            // An odour is the thing itself come on the current.
            Door::Nose if o.upstream => keen * o.smells * near(150.0 * keen),
            Door::Nose => keen * o.smells * near(0.5 * w.body),
            Door::Tongue => keen * o.smells.max(0.3) * near(0.3 * w.body),
            // Hardness and warmth at a touch; motion a few lengths away.
            Door::Body => keen * (near(0.3 * w.body)).max(o.stirs * near(w.body * 6.0 * keen)),
            Door::Mind => 0.0,
        }
    }

    /// What is in the mind this moment. Of all objects within reach of any
    /// door, attention takes the one that presses most; if none does, the
    /// mind may still hold the last one (`kept`: that contact, and how many
    /// seconds ago it was). Feeling and urge come with it.
    pub fn contact(
        &self,
        objects: &[Object],
        w: &Water,
        kept: Option<(Contact, f32)>,
    ) -> Option<Contact> {
        let mut best: Option<(usize, Door, f32)> = None;
        for (k, o) in objects.iter().enumerate() {
            for door in DOORS {
                // What matters presses harder than what does not.
                let weight = 0.4 + 0.6 * self.feels[o.what as usize].abs();
                let s = self.meets(door, o, w) * weight;
                if s > best.map_or(0.02, |b| b.2) {
                    best = Some((k, door, s));
                }
            }
        }
        let Some((object, door, strength)) = best else {
            // Nothing at the five doors: what the mind has kept, fading.
            let (was, ago) = kept?;
            let holds = self.keen[Door::Mind as usize] * 20.0;
            let left = was.strength * (1.0 - ago / holds.max(1e-3));
            return (left > 0.02).then_some(Contact {
                door: Door::Mind,
                strength: left,
                ..was
            });
        };
        let o = &objects[object];
        // A faint contact is of something, not yet of anything.
        let known = strength > 0.12 || door == Door::Tongue;
        let tone = if known {
            self.feels[o.what as usize]
        } else {
            0.0
        };
        let feeling = match tone {
            t if t > 0.15 => Feeling::Pleasant,
            t if t < -0.15 => Feeling::Unpleasant,
            _ => Feeling::Neither,
        };
        let urge = match feeling {
            Feeling::Pleasant => Urge::Towards,
            Feeling::Unpleasant => Urge::Away,
            Feeling::Neither => Urge::None,
        };
        Some(Contact {
            object,
            door,
            strength,
            known,
            feeling,
            urge,
        })
    }

    /// No door runs ahead of what stands behind it. `nerve` is how much
    /// the body has of what carries a signal and answers it, from 0 to 1:
    /// its wind. Taste, smell and touch need none: a sponge has them. Light
    /// and dark can be told by bare skin, and so can a stir in the water;
    /// but a picture has to be read, and so has a sound, and to keep
    /// either in mind takes more still. Sharp sight is only for a body
    /// with a head.
    pub fn within(mut self, nerve: f32) -> Senses {
        let n = (nerve / 0.7).clamp(0.0, 1.0);
        let most = [0.15 + 0.85 * n, 0.2 + 0.8 * n, 1.0, 1.0, 1.0, n];
        for (keen, most) in self.keen.iter_mut().zip(most) {
            *keen = keen.min(most);
        }
        self
    }

    /// What the doors cost to keep. An eye is dear, and dearer the keener;
    /// the body's sense comes nearly free with having a skin.
    pub fn cost(&self) -> f32 {
        const DEAR: [f32; 6] = [0.10, 0.05, 0.04, 0.02, 0.01, 0.12];
        self.keen
            .iter()
            .zip(DEAR)
            .map(|(k, d)| d * k * (0.5 + k))
            .sum()
    }
}

/// A child's senses. A door that is there slides; a door that is not there
/// opens seldom, and only a crack: a patch of skin that tells light from
/// dark comes long before an eye.
pub fn child(p: &Senses, roll: &mut dyn FnMut() -> f32) -> Senses {
    let mut c = *p;
    for (k, keen) in c.keen.iter_mut().enumerate() {
        if *keen > 0.0 {
            *keen = (*keen + (roll() - 0.5) * 0.08).clamp(0.0, 1.0);
        } else if roll() < 0.01
            && (k != Door::Mind as usize || p.keen.iter().filter(|v| **v > 0.0).count() >= 3)
        {
            // A mind to keep objects in needs doors to get them by.
            *keen = 0.04;
        }
    }
    for f in &mut c.feels {
        *f = (*f + (roll() - 0.5) * 0.10).clamp(-1.0, 1.0);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::mix;

    const KEEN: Senses = Senses {
        keen: [0.8, 0.6, 0.7, 0.5, 0.6, 0.5],
        feels: [0.9, -0.9, 0.3, 0.0],
    };
    const DAY: Water = Water {
        light: 0.8,
        clear: 30.0,
        noise: 0.1,
        body: 0.5,
    };
    const DEEP: Water = Water { light: 0.0, ..DAY };

    fn thing(what: What, far: f32) -> Object {
        Object {
            what,
            far,
            shows: 0.8,
            glows: 0.0,
            sounds: 0.0,
            smells: 0.5,
            stirs: 0.3,
            upstream: false,
        }
    }

    /// Each door takes its own object in its own way.
    #[test]
    fn every_door_has_its_reach() {
        let food = thing(What::Food, 10.0);
        // Seen by day, not in the dark, unless it gives light itself.
        assert!(KEEN.meets(Door::Eye, &food, &DAY) > 0.2);
        assert_eq!(KEEN.meets(Door::Eye, &food, &DEEP), 0.0);
        assert!(KEEN.meets(Door::Eye, &Object { glows: 0.8, ..food }, &DEEP) > 0.2);
        // Smelt only with the current, however near otherwise.
        assert_eq!(KEEN.meets(Door::Nose, &food, &DEEP), 0.0);
        assert!(
            KEEN.meets(
                Door::Nose,
                &Object {
                    upstream: true,
                    ..food
                },
                &DEEP
            ) > 0.2
        );
        // Tasted and touched only at the thing itself; its stirring a little way off.
        assert_eq!(KEEN.meets(Door::Tongue, &food, &DAY), 0.0);
        assert!(KEEN.meets(Door::Tongue, &thing(What::Food, 0.05), &DAY) > 0.1);
        assert_eq!(KEEN.meets(Door::Body, &food, &DAY), 0.0);
        assert!(KEEN.meets(Door::Body, &thing(What::Food, 1.0), &DAY) > 0.05);
        // Heard from far, unless the sea is louder.
        let loud = Object {
            sounds: 0.9,
            far: 150.0,
            ..food
        };
        assert!(KEEN.meets(Door::Ear, &loud, &DEEP) > 0.1);
        assert_eq!(
            KEEN.meets(
                Door::Ear,
                &loud,
                &Water {
                    noise: 0.95,
                    ..DEEP
                }
            ),
            0.0
        );
        // No door, no contact.
        let blind = Senses {
            keen: [0.0; 6],
            ..KEEN
        };
        assert_eq!(blind.contact(&[thing(What::Food, 0.0)], &DAY, None), None);
    }

    /// One object at a time; feeling with it; the urge from the feeling;
    /// and the mind keeps what the doors have lost, for a while.
    #[test]
    fn contact_feeling_urge_and_what_the_mind_keeps() {
        let scene = [
            thing(What::Food, 6.0),
            thing(What::Hunter, 4.0),
            thing(What::Other, 1.0),
        ];
        let c = KEEN.contact(&scene, &DAY, None).expect("something is met");
        assert_eq!(
            (c.object, c.feeling, c.urge),
            (1, Feeling::Unpleasant, Urge::Away)
        );
        // Alone with food: towards it.
        let c = KEEN.contact(&scene[..1], &DAY, None).expect("food is met");
        assert_eq!(
            (c.door, c.feeling, c.urge),
            (Door::Eye, Feeling::Pleasant, Urge::Towards)
        );
        // Something barely sensed is not known, and moves nothing.
        let faint = KEEN
            .contact(&[thing(What::Hunter, 24.0)], &DAY, None)
            .expect("something");
        assert!(!faint.known && faint.urge == Urge::None, "{faint:?}");
        // It hides: the mind still has it, and then no longer.
        let hunter = KEEN.contact(&scene[1..2], &DAY, None).expect("the hunter");
        let after = |s: f32| KEEN.contact(&[], &DAY, Some((hunter, s)));
        assert_eq!(
            after(3.0).map(|c| (c.door, c.urge)),
            Some((Door::Mind, Urge::Away))
        );
        assert_eq!(after(60.0), None);
        let mindless = Senses {
            keen: [0.8, 0.6, 0.7, 0.5, 0.6, 0.0],
            ..KEEN
        };
        assert_eq!(mindless.contact(&[], &DAY, Some((hunter, 1.0))), None);
    }

    /// Where there is no light, lines give up their eyes; where there is,
    /// they keep them. Nothing but cost and use decides it.
    #[test]
    fn eyes_are_lost_in_the_dark() {
        let mut state = 5u64;
        let mut roll = move || {
            state = mix(state.wrapping_add(0x9e37_79b9_7f4a_7c15));
            (state >> 40) as f32 / (1u64 << 24) as f32
        };
        let worth = |s: &Senses, w: &Water| {
            // How well it finds food and notices a hunter, at some distances.
            let mut got = 0.0;
            for far in [0.2, 2.0, 8.0, 20.0] {
                for (what, upstream) in [(What::Food, true), (What::Hunter, false)] {
                    let o = Object {
                        upstream,
                        sounds: 0.3,
                        ..thing(what, far)
                    };
                    got += s
                        .contact(&[o], w, None)
                        .map_or(0.0, |c| if c.known { 1.0 } else { 0.2 });
                }
            }
            got / 8.0 - s.cost()
        };
        let mut ends = Vec::new();
        for water in [DAY, DEEP] {
            let mut s = KEEN;
            for _ in 0..3000 {
                let c = child(&s, &mut roll);
                if worth(&c, &water) >= worth(&s, &water) {
                    s = c;
                }
            }
            println!(
                "light {}: eye {:.2}, ear {:.2}, nose {:.2}, body {:.2}",
                water.light, s.keen[0], s.keen[1], s.keen[2], s.keen[4]
            );
            ends.push(s);
        }
        assert!(ends[0].keen[0] > 0.3, "eyes kept by day");
        assert!(ends[1].keen[0] < 0.05, "eyes lost in the dark");
        assert!(ends[1].keen[2] > 0.3 || ends[1].keen[1] > 0.3 || ends[1].keen[4] > 0.3);
    }
}
