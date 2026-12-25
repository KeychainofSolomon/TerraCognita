//! Fungi that descend from one another, and follow the plants.
//!
//! The same rules as for plants, with other places. A fungus lives on
//! something: bare wet ground, turf, the litter under trees, dead wood, or
//! the trunk of a living tree. All but the first exist only where the
//! plants of the same world have made them, at that time. So fungi cannot
//! run ahead of the plants; and a column as tall as a tree can stand only
//! where no trees are, as on Earth before the first forests.

use super::{Dice, Event, Lineage, Member, RAINS, STEPS, WARMTHS, WIDTHS, capital, root, syllable};
use crate::flora::{Build, Feet, Form, KINDS, Kind, Picture, Stand, Storey, share};
use crate::seed::mix;

/// What a line of fungi has invented.
pub mod invented {
    /// A stalk, which lifts the spores into moving air.
    pub const STALK: u16 = 1;
    /// A cap on the stalk, which keeps the rain off them.
    pub const CAP: u16 = 1 << 1;
    /// Shelves out of wood.
    pub const SHELF: u16 = 1 << 2;
    /// A ball that bursts.
    pub const BALL: u16 = 1 << 3;
    /// Fingers.
    pub const CLUB: u16 = 1 << 4;
    /// Light of its own, which draws what carries spores where no wind does.
    pub const GLOW: u16 = 1 << 5;
    pub const GIANT: u16 = 1 << 6;
    /// Flesh that lasts for years and is laid on in rings, as the great
    /// columns of Earth's first land had. With it a fungus can stand as
    /// tall as a tree, and among trees: it needs their litter, not their
    /// light.
    pub const LASTING: u16 = 1 << 7;
    /// A smell of carrion, and flies that carry the spores off on their feet.
    pub const STENCH: u16 = 1 << 8;
    /// Cups from which a raindrop throws the spores.
    pub const SPLASH: u16 = 1 << 9;
    /// Spines that hang, with the spores on them.
    pub const TEETH: u16 = 1 << 10;
    /// Flesh like jelly, which dries to a skin and swells again.
    pub const JELLY: u16 = 1 << 11;
    /// An alga within: a lichen. It needs no food from below, and so
    /// lives on bare rock and bark, in drought and cold.
    pub const PARTNER: u16 = 1 << 12;

    pub const ALL: [(u16, &str, u16, f32); 13] = [
        (STALK, "a stalk", 0, 0.16),
        (CAP, "a cap", STALK, 0.22),
        (SHELF, "shelves", 0, 0.10),
        (BALL, "a ball that bursts", 0, 0.10),
        (CLUB, "fingers", 0, 0.10),
        (GLOW, "light of its own", CAP, 0.05),
        (GIANT, "great size", 0, 0.05),
        (LASTING, "flesh that lasts", GIANT, 0.10),
        (STENCH, "a smell that draws flies", STALK, 0.08),
        (SPLASH, "cups that rain empties", 0, 0.07),
        (TEETH, "hanging spines", 0, 0.07),
        (JELLY, "flesh like jelly", 0, 0.07),
        (PARTNER, "an alga within", 0, 0.07),
    ];
}

/// What a fungus lives on. Kept in a member's `light`.
pub const ON: [&str; 6] = [
    "bare wet ground",
    "turf",
    "litter",
    "dead wood",
    "living trunks",
    "the roots of living plants",
];
pub(super) const BARE: u8 = 0;
pub(super) const TURF: u8 = 1;
pub(super) const LITTER: u8 = 2;
pub(super) const WOOD: u8 = 3;
pub(super) const TRUNK: u8 = 4;
/// Threads in and about the roots of living plants: the plant gives sugar,
/// the threads bring what they free from the ground. Only the lab of the
/// land has it.
pub(super) const ROOTS: u8 = 5;

/// What grows at roots fruits on the forest floor: in form and colour it
/// is as what lives on litter.
fn floor(on: u8) -> u8 {
    if on == ROOTS { LITTER } else { on }
}

#[derive(Clone, Copy)]
struct Place {
    warm: f32,
    wet: f32,
    on: u8,
    cell: usize,
}

/// When a colour fits: what it lives on, and how wet.
type Fits = fn(u8, f32) -> bool;

/// Colours of fungi, taken as they are, each with where it is found.
const COLOURS: [(&str, [f32; 3], Fits); 15] = [
    ("brown", [0.20, 0.13, 0.08], |_, _| true),
    ("tan", [0.45, 0.33, 0.20], |_, _| true),
    ("grey", [0.30, 0.30, 0.30], |_, _| true),
    ("white", [0.75, 0.72, 0.65], |on, _| {
        on == TURF || on == LITTER
    }),
    ("rust", [0.50, 0.20, 0.07], |on, _| on >= WOOD),
    ("orange", [0.80, 0.40, 0.06], |on, _| on >= LITTER),
    // A warning, to what would eat it.
    ("red", [0.70, 0.08, 0.06], |on, _| {
        on == LITTER || on == TURF
    }),
    ("violet", [0.35, 0.20, 0.50], |on, wet| {
        on == LITTER && wet > 0.55
    }),
    ("yellow", [0.80, 0.70, 0.15], |on, wet| {
        (on == WOOD || on == TURF) && wet > 0.5
    }),
    // Lichens of bare rock and bark.
    ("grey-green", [0.42, 0.52, 0.44], |on, _| {
        on == BARE || on == TRUNK
    }),
    ("sun-orange", [0.85, 0.45, 0.05], |on, wet| {
        on == BARE && wet < 0.6
    }),
    ("scarlet", [0.80, 0.05, 0.03], |on, wet| {
        on >= LITTER && wet > 0.55
    }),
    ("black", [0.03, 0.03, 0.03], |on, _| on >= WOOD),
    ("blue-green", [0.15, 0.45, 0.40], |on, wet| {
        on == WOOD && wet > 0.55
    }),
    ("ochre", [0.55, 0.42, 0.12], |on, _| {
        on == BARE || on == TURF
    }),
];

/// The forms a line can make on something, with what it has invented.
pub(super) fn forms(has: u16, on: u8) -> Vec<Form> {
    use invented::*;
    let got = |bit: u16| has & bit != 0;
    let on = floor(on);
    // A crust needs nothing.
    let mut can = vec![Form::Ball];
    if on >= WOOD {
        if got(SHELF) {
            can.push(Form::Bracket);
        }
    } else {
        if got(CLUB) {
            can.push(Form::Club);
        }
        if got(GIANT) && on == BARE && (got(CLUB) || got(STALK)) {
            can.push(Form::Column);
        }
        if got(LASTING) && on == LITTER {
            can.extend([Form::Column, Form::Column]);
        }
    }
    if got(CAP) && on != TRUNK {
        can.extend([Form::Dome, Form::Dome]);
    }
    // Flies are found where it is still: under trees, and on turf.
    if got(STENCH) && (on == LITTER || on == TURF) {
        can.extend([Form::Cage, Form::Arms, Form::Veil]);
    }
    if got(SPLASH) && on != TRUNK && on != BARE {
        can.extend([Form::Cup, Form::Cup]);
    }
    if got(TEETH) && on >= WOOD {
        can.extend([Form::Spines, Form::Spines]);
    }
    if got(JELLY) && on >= WOOD {
        can.extend([Form::Jelly, Form::Jelly]);
    }
    if got(PARTNER) && (on == BARE || on == TRUNK) {
        // Crust, shrub and beard.
        can.extend([Form::Ball, Form::Club, Form::Club]);
        if on == TRUNK {
            can.extend([Form::Spines, Form::Spines]);
        }
    }
    can
}

impl Member {
    fn fungus_suits(&self, place: &Place) -> f32 {
        if self.light != place.on {
            return 0.0;
        }
        share(self.kind.warmth, place.warm) * share(self.kind.rain, place.wet)
    }

    pub(super) fn describe_fungus(&self) -> String {
        let k = &self.kind;
        let what = match k.form {
            Form::Ball if k.crown.1 < 0.4 => "crust",
            Form::Ball => "ball",
            Form::Club => "fingers",
            Form::Bracket => "shelves",
            Form::Column => "column",
            Form::Cup => "cups",
            Form::Star => "star with a ball",
            Form::Cage => "lattice cage",
            Form::Arms => "arms like a starfish",
            Form::Veil => "cap with a veil of lace",
            Form::Spines => "hanging spines",
            Form::Jelly => "jelly",
            _ if k.crown.1 < 0.0 => "funnel on a stalk",
            _ => "cap on a stalk",
        };
        let tall = if k.tallest >= 1.0 {
            format!("{:.1} m", k.tallest)
        } else {
            format!("{:.0} cm", k.tallest * 100.0)
        };
        let glow = if self.glows { ", glows at night" } else { "" };
        let lichen =
            if self.has & invented::PARTNER != 0 && (self.light == BARE || self.light == TRUNK) {
                "lichen: "
            } else {
                ""
            };
        let stinks = matches!(k.form, Form::Cage | Form::Arms | Form::Veil);
        let reek = if stinks { ", stinks" } else { "" };
        format!(
            "{lichen}{} {what}{glow}{reek}, on {}, {tall}",
            self.sport, ON[self.light as usize]
        )
    }
}

/// Gives a fungus its body.
pub(super) fn shape(child: &mut Member, parent: &Member, form: Form, dice: &mut Dice) {
    use invented::*;
    let same = parent.kind.form == form;
    let old = parent.kind;
    let giant = child.has & GIANT != 0;
    let lasting = child.has & LASTING != 0;
    let on = floor(child.light);
    let k = &mut child.kind;
    k.form = form;
    let keep = |was: f32, low: f32, high: f32, by: f32, dice: &mut Dice| {
        if same {
            (was * dice.near_one(by)).clamp(low, high)
        } else {
            dice.between(low, high)
        }
    };
    match form {
        Form::Ball => {
            // Flat without the invention: a crust.
            let round = child.has & BALL != 0 && dice.roll() < 0.8;
            if round && dice.roll() < 0.3 {
                // The skin splits and folds back: an earthstar.
                k.form = Form::Star;
                k.tallest = dice.between(0.03, 0.12);
                k.crown = (dice.between(0.7, 1.1), 1.0, 0.0);
            } else if round {
                k.tallest = keep(old.tallest, 0.03, if giant { 1.2 } else { 0.4 }, 0.3, dice);
                k.crown = (
                    keep(old.crown.0, 0.45, 0.7, 0.15, dice),
                    dice.between(0.8, 1.2),
                    0.0,
                );
            } else {
                k.tallest = dice.between(0.01, 0.03);
                k.crown = (dice.between(3.0, 6.0), 0.3, 0.0);
            }
            k.stems = 1;
        }
        Form::Club => {
            k.tallest = keep(old.tallest, 0.03, if giant { 1.5 } else { 0.3 }, 0.3, dice);
            k.crown = (keep(old.crown.0, 0.15, 0.6, 0.2, dice), 0.0, 0.0);
            k.slender = keep(old.slender, 8.0, 30.0, 0.2, dice);
            k.stems = dice.one_of(&[1, 3, 4, 5, 7]);
        }
        Form::Cup => {
            k.tallest = keep(old.tallest, 0.01, 0.12, 0.3, dice);
            k.crown = (keep(old.crown.0, 0.5, 1.4, 0.2, dice), 0.0, 0.0);
            k.slender = 8.0;
            k.stems = 1;
        }
        Form::Cage => {
            k.tallest = keep(old.tallest, 0.06, if giant { 1.5 } else { 0.25 }, 0.3, dice);
            k.crown = (dice.between(0.38, 0.55), 0.0, 0.0);
            k.slender = keep(old.slender, 9.0, 16.0, 0.2, dice);
            k.stems = 1;
        }
        Form::Arms => {
            k.tallest = keep(old.tallest, 0.05, if giant { 1.5 } else { 0.25 }, 0.3, dice);
            k.crown = (dice.between(0.6, 1.1), 0.0, 0.0);
            k.slender = keep(old.slender, 7.0, 14.0, 0.2, dice);
            k.stems = dice.one_of(&[4, 5, 6, 7]);
        }
        Form::Veil => {
            k.tallest = keep(old.tallest, 0.1, if giant { 3.0 } else { 0.35 }, 0.3, dice);
            k.crown = (dice.between(0.3, 0.5), dice.between(0.12, 0.2), 0.8);
            k.slender = keep(old.slender, 7.0, 14.0, 0.2, dice);
            k.stems = 1;
        }
        Form::Spines => {
            k.tallest = keep(old.tallest, 0.08, if giant { 2.0 } else { 0.6 }, 0.3, dice);
            k.crown = (dice.between(0.3, 0.7), 0.0, 0.0);
            k.slender = keep(old.slender, 14.0, 30.0, 0.2, dice);
            k.stems = 1;
        }
        Form::Jelly => {
            k.tallest = keep(old.tallest, 0.02, 0.15, 0.3, dice);
            k.crown = (dice.between(0.8, 1.6), 0.0, 0.0);
            k.stems = dice.one_of(&[2, 3, 4, 5]);
        }
        Form::Bracket => {
            // One shelf alone would be drawn as tall as the whole stack.
            k.stems = dice.one_of(&[2, 3, 4, 5]);
            k.tallest = keep(old.tallest, 0.2, if giant { 2.5 } else { 1.2 }, 0.3, dice);
            k.crown = (keep(old.crown.0, 0.2, 0.7, 0.2, dice), 0.0, 0.0);
        }
        Form::Column => {
            // How tall depends on what it is made of. Soft flesh carries
            // about what Earth's did; flesh that lasts carries a tree's height.
            let high = if lasting { 32.0 } else { 9.0 };
            k.tallest = keep(old.tallest, 2.0, high, 0.3, dice);
            k.slender = keep(
                old.slender,
                5.0,
                if lasting { 22.0 } else { 14.0 },
                0.2,
                dice,
            );
            k.stems = 1;
        }
        _ => {
            // The great ones stand where it is wet and still: under trees.
            let high = match (giant && on == LITTER, lasting) {
                (true, true) => 30.0,
                (true, false) => 10.0,
                _ => 0.35,
            };
            k.tallest = keep(old.tallest, 0.03, high, 0.35, dice);
            let funnel = if same {
                old.crown.1 < 0.0
            } else {
                dice.roll() < 0.25
            };
            let rise = dice.between(0.08, 0.5) * if funnel { -1.0 } else { 1.0 };
            k.crown = (
                keep(old.crown.0, 0.18, 0.75, 0.25, dice),
                rise,
                dice.between(0.5, 0.85),
            );
            k.slender = keep(old.slender, 6.0, 26.0, 0.25, dice);
            k.stems = if dice.roll() < 0.3 {
                dice.one_of(&[2, 3, 5])
            } else {
                1
            };
        }
    }
    k.storey = if k.tallest > 5.0 {
        Storey::Under
    } else if k.tallest > 1.0 {
        Storey::Brush
    } else {
        Storey::Herb
    };
    // Colour: the parent's while it fits, else one that does.
    let wet = child.lives[1].0;
    let fits = COLOURS.iter().any(|c| c.0 == child.sport && (c.2)(on, wet));
    if !fits || dice.roll() < 0.2 {
        let can: Vec<(&'static str, [f32; 3])> = COLOURS
            .iter()
            .filter(|c| (c.2)(on, wet))
            .map(|c| (c.0, c.1))
            .collect();
        (child.sport, k.foliage) = dice.one_of(&can);
    } else {
        k.foliage = old
            .foliage
            .map(|c| (c * dice.near_one(0.1)).clamp(0.02, 0.9));
    }
    k.bark = if dice.roll() < 0.5 {
        [0.60, 0.56, 0.48]
    } else {
        k.foliage.map(|c| c * 0.7 + 0.1)
    };
    // Light is worth making where it is wet, warm and still, on what rots.
    child.glows = child.has & GLOW != 0
        && on >= LITTER
        && on != TRUNK
        && wet > 0.55
        && child.lives[0].0 > 10.0;
}

impl Lineage {
    /// The fungi of a world, which follow its plants.
    pub fn fungi(seed: u64, plants: &Lineage) -> Self {
        let mut dice = Dice(mix(seed ^ 0xf0_0d5e_ed00));
        let history = plants.history.clone();
        let mut places = Vec::new();
        for (w, warm) in WARMTHS.iter().enumerate() {
            for (r, wet) in RAINS.iter().enumerate() {
                for on in 0..5u8 {
                    places.push(Place {
                        warm: *warm,
                        wet: *wet,
                        on,
                        cell: w * RAINS.len() + r,
                    });
                }
            }
        }
        let mut founder = Member {
            kind: Kind {
                name: "",
                on: Stand::Caps,
                storey: Storey::Herb,
                build: Build::Cap,
                form: Form::Ball,
                tallest: 0.015,
                crown: (4.0, 0.3, 0.0),
                foliage: [0.30, 0.30, 0.30],
                bark: [0.30, 0.30, 0.30],
                leaf: Picture::Twiggy,
                bloom: ([0.0; 3], 0.0),
                stems: 1,
                stilts: false,
                bare: false,
                climbs: false,
                feet: Feet::Dry,
                hang: 0.0,
                ..KINDS[0]
            },
            name: capital(&syllable(&mut dice, true)),
            parent: None,
            since: history.begins,
            until: None,
            has: 0,
            gained: 0,
            generation: 0,
            vigour: 1.0,
            spread: 0.2,
            lives: [(14.0, 10.0), (0.8, 0.2), (0.5, 0.48)],
            light: BARE,
            sport: "grey",
            rind: "",
            fungus: true,
            glows: false,
            pale: None,
            odd: "",
        };
        settle(&mut founder);
        let mut tree = Self {
            members: vec![founder],
            history,
        };
        let mut at = tree.history.begins;
        while at > 0.0 {
            let next = (at - tree.history.step).max(0.0);
            for event in tree.history.events.clone() {
                if event.at <= at && event.at > next {
                    tree.fungi_struck(&event, &mut dice);
                }
            }
            let cover = plants.cover(next);
            tree.fungi_spread(&places, &cover, next, &mut dice);
            tree.fungi_thinned(&places, &cover, next, &mut dice);
            at = next;
        }
        tree
    }

    /// For every climate: whether trees stand there, and herbs in the open.
    fn cover(&self, at: f64) -> Vec<(bool, bool)> {
        let alive = self.alive(at);
        let mut cover = Vec::new();
        for warm in WARMTHS {
            for wet in RAINS {
                let lives = |i: &&usize| {
                    let k = &self.members[**i].kind;
                    share(k.warmth, warm) * share(k.rain, wet) >= 0.3
                };
                let trees = alive.iter().filter(lives).any(|i| {
                    matches!(
                        self.members[*i].kind.storey,
                        Storey::Under | Storey::Canopy | Storey::Giant
                    )
                });
                let herbs = alive.iter().filter(lives).any(|i| {
                    let m = &self.members[*i];
                    m.kind.storey == Storey::Herb && m.light != 1 && m.kind.tallest > 0.08
                });
                cover.push((trees, herbs));
            }
        }
        cover
    }

    fn fungi_held(&self, places: &[Place], cover: &[(bool, bool)]) -> Vec<Option<Option<usize>>> {
        let living: Vec<usize> = (0..self.members.len())
            .filter(|i| self.members[*i].until.is_none())
            .collect();
        places
            .iter()
            .map(|place| {
                let (trees, herbs) = cover[place.cell];
                let there = match place.on {
                    BARE => true,
                    TURF => herbs,
                    _ => trees,
                };
                if !there {
                    return None;
                }
                let mut best: Option<(usize, f32)> = None;
                for i in &living {
                    let m = &self.members[*i];
                    // A column needs the sky to itself.
                    if m.kind.form == Form::Column && trees && m.has & invented::LASTING == 0 {
                        continue;
                    }
                    // Bare ground that is not wet feeds nothing: only what
                    // carries an alga lives there.
                    let fed = m.has & invented::PARTNER != 0;
                    if place.on == BARE && place.wet < 0.5 && !fed {
                        continue;
                    }
                    let suits = m.fungus_suits(place);
                    if suits >= 0.3 {
                        let breadth = (m.lives[0].1 / 9.0 + m.lives[1].1 / 0.16) * 0.5;
                        let strength = suits * m.vigour / breadth.sqrt();
                        if best.is_none_or(|b| strength > b.1) {
                            best = Some((*i, strength));
                        }
                    }
                }
                Some(best.map(|b| b.0))
            })
            .collect()
    }

    fn fungi_spread(&mut self, places: &[Place], cover: &[(bool, bool)], at: f64, dice: &mut Dice) {
        use invented::ALL;
        let mut born = 0;
        for attempt in 0..7 {
            if born >= 2 {
                break;
            }
            let held = self.fungi_held(places, cover);
            let wanted: Vec<usize> = (0..places.len())
                .filter(|p| match &held[*p] {
                    None => false,
                    Some(who) => attempt >= 5 || who.is_none(),
                })
                .collect();
            if wanted.is_empty() {
                continue;
            }
            let place = places[dice.one_of(&wanted)];
            let near: Vec<(usize, f32)> = (0..self.members.len())
                .filter(|i| self.members[*i].until.is_none())
                .filter_map(|i| {
                    let m = &self.members[i];
                    let away = ((place.warm - m.lives[0].0).abs() - m.lives[0].1 * 0.7).max(0.0)
                        / STEPS[0]
                        + ((place.wet - m.lives[1].0).abs() - m.lives[1].1 * 0.7).max(0.0)
                            / STEPS[1]
                        + if m.light == place.on { 0.0 } else { 1.0 };
                    (away <= 2.4).then(|| (i, libm::expf(-1.4 * away)))
                })
                .collect();
            let total: f32 = near.iter().map(|n| n.1).sum();
            if total <= 0.0 {
                continue;
            }
            let mut lot = dice.roll() * total;
            let mut parent = near[0].0;
            for (i, weight) in &near {
                parent = *i;
                lot -= weight;
                if lot <= 0.0 {
                    break;
                }
            }
            let from = self.members[parent].clone();
            let mut child = from.clone();
            child.parent = Some(parent);
            child.since = at;
            child.generation += 1;
            child.gained = 0;
            for (bit, _, needs, chance) in ALL {
                if child.has & bit == 0 && child.has & needs == needs && dice.roll() < chance {
                    child.has |= bit;
                    child.gained = bit;
                    break;
                }
            }
            child.light = place.on;
            let towards = [place.warm, place.wet];
            for k in 0..2 {
                child.lives[k].0 += (towards[k] - child.lives[k].0) * dice.between(0.55, 1.0);
                child.lives[k].1 =
                    (child.lives[k].1 * dice.near_one(0.25)).clamp(WIDTHS[k].0, WIDTHS[k].1);
            }
            let can = forms(child.has, place.on);
            let form = if can.contains(&from.kind.form) && dice.roll() < 0.6 {
                from.kind.form
            } else {
                dice.one_of(&can)
            };
            shape(&mut child, &from, form, dice);
            child.vigour =
                (from.vigour * dice.near_one(0.18) * if child.gained != 0 { 1.12 } else { 1.0 })
                    .clamp(0.5, 2.5);
            settle(&mut child);
            let family = if child.gained != 0 {
                capital(&syllable(dice, false))
            } else {
                root(&from.name).to_string()
            };
            child.name = format!("{family}-{}", syllable(dice, true));
            let column_in_wood = child.kind.form == Form::Column
                && cover[place.cell].0
                && child.has & invented::LASTING == 0;
            let unfed = place.on == BARE && place.wet < 0.5 && child.has & invented::PARTNER == 0;
            if child.fungus_suits(&place) >= 0.3 && !column_in_wood && !unfed {
                self.members.push(child);
                born += 1;
            }
        }
    }

    fn fungi_thinned(
        &mut self,
        places: &[Place],
        cover: &[(bool, bool)],
        at: f64,
        dice: &mut Dice,
    ) {
        let held = self.fungi_held(places, cover);
        let mut holds = vec![0u32; self.members.len()];
        for i in held.iter().flatten().flatten() {
            holds[*i] += 1;
        }
        let mut living: Vec<usize> = (0..self.members.len())
            .filter(|i| self.members[*i].until.is_none())
            .collect();
        let mut left = living.len();
        for i in &living {
            if holds[*i] == 0 && left > 1 && dice.roll() < 0.6 {
                self.members[*i].until = Some(at);
                left -= 1;
            }
        }
        living.retain(|i| self.members[*i].until.is_none());
        living.sort_by_key(|i| (holds[*i], *i));
        for i in living.iter().take(left.saturating_sub(40)) {
            self.members[*i].until = Some(at);
        }
    }

    /// A catastrophe is easier on fungi: what it kills, they eat.
    fn fungi_struck(&mut self, event: &Event, dice: &mut Dice) {
        let living: Vec<usize> = (0..self.members.len())
            .filter(|i| self.members[*i].until.is_none())
            .collect();
        for i in living.into_iter().skip(2) {
            let large = if self.members[i].kind.tallest > 1.0 {
                0.5
            } else {
                0.0
            };
            if dice.roll() < event.severity * (0.25 + large) {
                self.members[i].until = Some(event.at);
            }
        }
    }
}

pub(super) fn settle(m: &mut Member) {
    m.kind.warmth = super::span(m.lives[0]);
    m.kind.rain = super::span(m.lives[1]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::descent::History;
    use crate::flora::grow;

    #[test]
    fn fungi_follow_the_plants_and_can_be_grown() {
        for seed in 1..=4 {
            let plants = Lineage::new(seed, History::usual());
            let fungi = Lineage::fungi(seed, &plants);
            let again = Lineage::fungi(seed, &plants);
            assert_eq!(fungi.members.len(), again.members.len());
            // When the first tree stood.
            let first_tree = plants
                .members
                .iter()
                .filter(|m| {
                    matches!(
                        m.kind.storey,
                        Storey::Under | Storey::Canopy | Storey::Giant
                    )
                })
                .map(|m| m.since)
                .fold(-1.0, f64::max);
            println!(
                "seed {seed}: {} fungi in all, {} today; first tree {first_tree} million years ago",
                fungi.members.len(),
                fungi.alive(0.0).len()
            );
            for (i, m) in fungi.members.iter().enumerate() {
                assert!(m.fungus && m.kind.build == Build::Cap);
                if let Some(p) = m.parent {
                    assert!(p < i && fungi.members[p].since >= m.since);
                }
                // Nothing lives on wood, litter or trunks before there are trees.
                if m.light >= LITTER {
                    assert!(m.since <= first_tree, "{}: {}", m.name, m.since);
                }
                if m.kind.form == Form::Spines {
                    assert!(m.light >= WOOD);
                }
                // Shelves grow out of wood only.
                if m.kind.form == Form::Bracket {
                    assert!(m.light >= WOOD);
                }
                // Light of its own: only on what rots, where it is wet.
                if m.glows {
                    assert!(m.light == LITTER || m.light == WOOD);
                }
                let v = grow(&m.kind, 5000 + i as u64, 1);
                let triangles = v.full.triangles.len() / 3;
                assert!(triangles > 0 && triangles <= 600, "{}: {triangles}", m.name);
                assert!(m.kind.tallest <= 32.0);
                assert!(
                    v.full
                        .corners
                        .iter()
                        .all(|c| c.at.iter().all(|x| x.is_finite()))
                );
            }
        }
    }
}
