//! What the rooms of the ancient builders were for.
//!
//! Each kind has a name in their tongue, which stands over every door that
//! leads to it, a saying that runs round its walls, and the things that
//! stand in it: one in its middle, one at the end of its longest view,
//! some along its walls, some in rows. What some of them were for nobody
//! knows.

use super::things::Thing;
use crate::tongue::Line;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug)]
pub struct Role {
    /// What a visitor would call it.
    pub name: &'static str,
    /// Its name, and its saying, as [`Line::told`] reads them.
    pub sign: &'static str,
    pub says: &'static str,
    pub middle: Option<Thing>,
    pub end: Option<Thing>,
    /// Whether what stands at its end stands on steps.
    pub dais: bool,
    /// Along the walls, and on what share of them.
    pub walls: Option<(Thing, f64)>,
    pub rows: Option<Thing>,
    /// How many cells it wants, least and most.
    pub cells: (usize, usize),
    /// Whether a stair down may begin in it, where it is on the ground
    /// floor.
    pub deep: bool,
    /// How often it is met with, against others.
    pub share: f64,
}

const fn role(name: &'static str, sign: &'static str, says: &'static str) -> Role {
    Role {
        name,
        sign,
        says,
        middle: None,
        end: None,
        dais: false,
        walls: None,
        rows: None,
        cells: (2, 99),
        deep: false,
        share: 1.0,
    }
}

/// What runs under the edges of their buildings, outside.
const VOW: &str = "world person stone make!< person die! stone ~die! wait!";

/// The passages under the ground: no room, and not drawn by lot.
pub const PASSAGES: usize = 0;

pub const ROLES: [Role; 47] = [
    role(
        "the passages below",
        "under-door-unknown",
        "under person far turn! door ~see! ~return!>",
    ),
    // ---- what the living need
    Role {
        middle: Some(Thing::Well),
        deep: true,
        ..role("a well", "place-water-deep", "root person water drink!")
    },
    Role {
        walls: Some((Thing::Rack, 0.85)),
        middle: Some(Thing::Reader),
        deep: true,
        share: 1.5,
        ..role(
            "an archive of disks",
            "place-memory-hold",
            "within crystal-word world-memory hold!",
        )
    },
    Role {
        walls: Some((Thing::Bed, 0.8)),
        ..role(
            "sleeping quarters",
            "place-sleep",
            "person dark sleep! star-dream give!",
        )
    },
    Role {
        rows: Some(Thing::Table),
        end: Some(Thing::Replicator),
        cells: (6, 99),
        share: 1.4,
        ..role(
            "a dining hall",
            "place-food-join",
            "person join! crystal-hand dust food make!",
        )
    },
    Role {
        middle: Some(Thing::Pool),
        walls: Some((Thing::Figure, 0.5)),
        cells: (4, 99),
        // There are few, for there are few gates to look out upon.
        share: 0.12,
        ..role(
            "a scrying pool",
            "place-see-far",
            "water-still person far-gate see! gate ~sleep!",
        )
    },
    Role {
        end: Some(Thing::Replicator),
        walls: Some((Thing::Crates, 0.6)),
        ..role(
            "a larder",
            "place-food-make",
            "dust hold! 8 person food make!",
        )
    },
    Role {
        middle: Some(Thing::Cistern),
        walls: Some((Thing::Seat, 0.4)),
        cells: (4, 99),
        deep: true,
        ..role("a bath", "place-body-wash", "person body wash! dust give!")
    },
    Role {
        rows: Some(Thing::Cistern),
        cells: (4, 99),
        deep: true,
        ..role(
            "a cistern",
            "place-water-hold",
            "under rain-water hold! ~die!",
        )
    },
    Role {
        middle: Some(Thing::Couch),
        walls: Some((Thing::Vat, 0.4)),
        ..role(
            "a room of healing",
            "place-body-make",
            "body break!< crystal body join!",
        )
    },
    // ---- work
    Role {
        middle: Some(Thing::Forge),
        walls: Some((Thing::Crates, 0.4)),
        deep: true,
        ..role(
            "a forge",
            "place-fire-make",
            "fire stone metal give! hand tool make!",
        )
    },
    Role {
        rows: Some(Thing::Desk),
        walls: Some((Thing::Rack, 0.4)),
        ..role(
            "a workshop",
            "place-tool",
            "hand thing join! thing break! thing turn!",
        )
    },
    Role {
        rows: Some(Thing::Loom),
        ..role(
            "a room of looms",
            "place-light-join",
            "hand light-root join! skin make!",
        )
    },
    Role {
        rows: Some(Thing::Vat),
        deep: true,
        ..role(
            "where the skin is grown",
            "place-skin-live",
            "water skin-seed wake! stone-skin live!",
        )
    },
    Role {
        rows: Some(Thing::Garden),
        share: 1.3,
        ..role(
            "a crystal garden",
            "place-crystal-seed",
            "dark crystal-seed light drink!",
        )
    },
    Role {
        rows: Some(Thing::Crates),
        deep: true,
        ..role(
            "a store",
            "place-thing-hold",
            "64 thing hold! count! return!>",
        )
    },
    Role {
        walls: Some((Thing::Rack, 0.3)),
        middle: Some(Thing::Table),
        ..role("a guard room", "place-door-see", "person door see! ~sleep!")
    },
    Role {
        walls: Some((Thing::Bars, 0.8)),
        deep: true,
        ..role(
            "cells",
            "place-door-heavy",
            "within person wait! door ~give!",
        )
    },
    // ---- learning
    Role {
        rows: Some(Thing::Desk),
        end: Some(Thing::Stela),
        cells: (4, 99),
        ..role(
            "a school",
            "place-child-word",
            "child word see! word song! memory live!>",
        )
    },
    Role {
        middle: Some(Thing::Orrery),
        cells: (4, 99),
        ..role(
            "a room of stars",
            "place-star-count",
            "far 7 star turn! person star-name hold!",
        )
    },
    Role {
        middle: Some(Thing::Land),
        walls: Some((Thing::Stela, 0.3)),
        ..role(
            "a map room",
            "place-world-see",
            "world mountain river count! gate-place name give!",
        )
    },
    Role {
        walls: Some((Thing::Stela, 0.8)),
        middle: Some(Thing::Altar),
        ..role(
            "written stones",
            "place-word-stone",
            "stone word hold! person die! word ~die!",
        )
    },
    Role {
        middle: Some(Thing::Scales),
        walls: Some((Thing::Crates, 0.4)),
        ..role(
            "a room of weighing",
            "place-heavy-count",
            "heavy light count! give! hold!",
        )
    },
    Role {
        middle: Some(Thing::Clock),
        ..role(
            "the keeping of time",
            "place-time-water",
            "water time count! ~wait!",
        )
    },
    // ---- gatherings and rites
    Role {
        middle: Some(Thing::Ring),
        cells: (4, 99),
        ..role(
            "a council",
            "place-person-word",
            "8 person word give! 1 word make!",
        )
    },
    Role {
        end: Some(Thing::Throne),
        dais: true,
        walls: Some((Thing::Figure, 0.6)),
        cells: (8, 99),
        ..role(
            "a high seat",
            "place-over-person",
            "over 1 person world hold! die! 1 person return!",
        )
    },
    Role {
        end: Some(Thing::Organ),
        middle: Some(Thing::Ring),
        cells: (6, 99),
        ..role(
            "a hall of song",
            "place-crystal-song",
            "wind crystal song! person sleep-dream wake!",
        )
    },
    Role {
        middle: Some(Thing::Gong),
        ..role(
            "a gong",
            "place-metal-word",
            "metal song! person wake! return!",
        )
    },
    Role {
        middle: Some(Thing::Bell),
        deep: true,
        ..role(
            "a bell under stone",
            "place-song-under",
            "root song! mountain see!",
        )
    },
    Role {
        end: Some(Thing::Statue),
        dais: true,
        walls: Some((Thing::Figure, 0.8)),
        cells: (6, 99),
        share: 1.4,
        ..role(
            "a hall of figures",
            "place-name-stone",
            "person die!< stone name hold! wait!",
        )
    },
    Role {
        end: Some(Thing::Shrine),
        dais: true,
        ..role("a shrine", "place-light-give", "light give! light return!>")
    },
    Role {
        middle: Some(Thing::Root),
        deep: true,
        share: 1.2,
        ..role(
            "a crystal root",
            "place-crystal-root",
            "root crystal live! place-skin drink!",
        )
    },
    Role {
        walls: Some((Thing::Tomb, 0.85)),
        deep: true,
        ..role("tombs", "place-sleep-return", "person sleep!< ~die! wake!>")
    },
    Role {
        walls: Some((Thing::Pod, 0.85)),
        deep: true,
        ..role(
            "the standing sleepers",
            "place-wait-wake",
            "512 person wait! star fire die!> wake!>",
        )
    },
    Role {
        rows: Some(Thing::Eggs),
        deep: true,
        share: 0.6,
        ..role(
            "a brood room",
            "place-seed-wake",
            "seed hold! seed-name unknown! wake!>",
        )
    },
    // ---- what nobody can explain
    Role {
        middle: Some(Thing::Sphere),
        share: 0.6,
        ..role(
            "a black sphere",
            "place-dark-hold",
            "dark light drink! light ~return!",
        )
    },
    Role {
        middle: Some(Thing::Knot),
        share: 0.6,
        ..role(
            "a knot",
            "place-within-over",
            "within over be! over within be!",
        )
    },
    Role {
        middle: Some(Thing::Cubes),
        share: 0.6,
        ..role(
            "a thing come apart",
            "place-thing-break",
            "thing break!> thing join!<",
        )
    },
    Role {
        middle: Some(Thing::Hand),
        share: 0.6,
        ..role(
            "a hand",
            "place-hand-under",
            "under hand world hold! world ~break!",
        )
    },
    Role {
        end: Some(Thing::Nowhere),
        cells: (4, 99),
        share: 0.6,
        ..role(
            "a stair to nowhere",
            "place-door-air",
            "over person return!< door ~see!",
        )
    },
    Role {
        end: Some(Thing::Sealed),
        share: 0.7,
        deep: true,
        ..role(
            "a door that does not open",
            "place-door-dark",
            "door ~give! ~name! ~wake!",
        )
    },
    Role {
        middle: Some(Thing::Arch),
        share: 0.5,
        cells: (4, 99),
        ..role(
            "a gate that is not there",
            "place-gate-wait",
            "far gate sleep! person name give! gate wake!>",
        )
    },
    Role {
        walls: Some((Thing::Mirror, 0.7)),
        share: 0.6,
        ..role(
            "dark mirrors",
            "place-see-return",
            "person see! person ~return!",
        )
    },
    Role {
        middle: Some(Thing::Chair),
        cells: (2, 6),
        share: 0.6,
        ..role(
            "one chair",
            "place-person-wait",
            "1 person wait!< ~return!<",
        )
    },
    Role {
        cells: (2, 9),
        share: 0.4,
        ..role("an empty room", "place-still", "wait!")
    },
    Role {
        middle: Some(Thing::Tree),
        cells: (4, 99),
        share: 0.6,
        ..role(
            "a tree of stone",
            "place-stone-live",
            "stone live! light ~drink! seed ~give!",
        )
    },
    Role {
        walls: Some((Thing::Eyes, 0.6)),
        share: 0.5,
        ..role(
            "a room that looks back",
            "place-stone-see",
            "stone person see! stone memory hold!",
        )
    },
];

/// A saying by its number: 0 is the vow outside, the rest are the rooms'.
pub fn saying(which: u16) -> &'static Line {
    static KNOWN: OnceLock<Vec<Line>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        std::iter::once(VOW)
            .chain(ROLES.iter().map(|r| r.says))
            .map(|t| Line::told(t).unwrap_or_else(|e| panic!("{t}: {e}")))
            .collect()
    });
    &known[usize::from(which).min(known.len() - 1)]
}

/// The name of a kind of room.
pub fn sign(role: usize) -> &'static Line {
    static KNOWN: OnceLock<Vec<Line>> = OnceLock::new();
    let known = KNOWN.get_or_init(|| {
        ROLES
            .iter()
            .map(|r| Line::told(r.sign).unwrap_or_else(|e| panic!("{}: {e}", r.sign)))
            .collect()
    });
    &known[role.min(known.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_room_has_a_name_and_a_saying_of_its_own() {
        let names: BTreeSet<String> = (0..ROLES.len()).map(|k| sign(k).spoken()).collect();
        assert_eq!(names.len(), ROLES.len());
        for (k, r) in ROLES.iter().enumerate() {
            assert!((1..=3).contains(&sign(k).signs.len()), "{}", r.name);
            let line = saying(k as u16 + 1);
            let last = line.signs.last().unwrap().1;
            assert!(last.deed.is_some(), "{} ends in no deed", r.name);
        }
        let all: f64 = ROLES[1..].iter().map(|r| r.share).sum();
        let pool = ROLES.iter().find(|r| r.name == "a scrying pool").unwrap();
        assert!(pool.share / all < 0.005, "scrying pools are rare");
    }
}
