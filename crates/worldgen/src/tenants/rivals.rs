//! Who chases whom off the ground about a lair.
//!
//! The owner's rules: "one should chase the other off where that happens, when they
//! encounter each other. likewise the female roc will chase off the male outside of
//! courting season. and she only tolerates 1 male she's bonded to".
//!
//! - **Her own male** is always the same one. In the courting season (`Nest::courts`)
//!   he keeps the ground about her lair, and drives off every other male.
//! - **Others come** now and then, by day, at any time of the year; and out of season
//!   so does he. Then she drives him off as she does them, if no egg holds her.
//! - **Neighbours:** where the grounds of two males lie over each other and they meet,
//!   the one that is nearer to his own lair chases, and the other flees, until he is
//!   nearer to his. Then each lets the other be for a while.
//!
//! - **Smaller birds** keep down while a great bird is in the air within 450 m of
//!   their nest: they sit low, look at it, and do not go out.
//!
//! Nobody is hurt: it ends when the one that flees is off the ground. How they fly,
//! by the planet's pull, is in `patrol.rs`.

use super::birds::{Fowl, Nest, OVERHEAD};
use super::patrol::{GROUND, Track};
use super::{Now, lot};
use glam::DVec3;

/// Metres from which one that keeps a ground sees a stranger, and a neighbour over
/// the edge; and from which the other makes off.
const SEES: f64 = 1900.0;
const BORDER: f64 = 900.0;
pub(super) const SHIES: f64 = 520.0;
/// Seconds that a chase lasts at most, and that there is peace after it.
const LASTS: f64 = 260.0;
const PEACE: f64 = 240.0;
/// Seconds for each of which it is settled whether somebody comes; how often one
/// does; and how long he stays if nobody minds him.
const SPELL: f64 = 1500.0;
const COMES: f64 = 0.55;
pub(super) const STAYS: f64 = 800.0;
/// Metres from her lair to which she goes after one.
const HERS: f64 = 3000.0;

/// One of them in the air, seen by another.
#[derive(Clone, Debug)]
pub(super) struct Foe {
    pub track: Track,
    /// The lair from whose ground one of the two is driven.
    pub lair: DVec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Prey {
    Guest,
    /// The male of another lair.
    Of(u64),
}

/// What goes on over the ground of a lair.
#[derive(Clone, Debug)]
pub(super) struct Chase {
    prey: Prey,
    /// Whether she does it, or her male.
    pub hers: bool,
    since: f64,
}

/// Whether somebody comes in this spell, which spell it is, and whether he would be
/// her own male.
pub(super) fn comes(id: u64, now: &Now) -> Option<(i64, bool)> {
    let n = (now.at / SPELL + lot(id, 0x6e57)).floor() as i64;
    let of = |k: u64| lot(id ^ k << 40, n as u64);
    (of(1) < COMES).then(|| (n, of(2) < 0.5))
}

impl Nest {
    /// Settles for a moment who chases whom among these; before they `live` it.
    pub fn meet(nests: &mut [Self], now: &Now) {
        let t = now.at;
        // Smaller ones see a great bird in the air over them.
        let aloft: Vec<DVec3> = nests.iter().flat_map(|n| n.rocs_aloft(t)).collect();
        for nest in nests.iter_mut().filter(|n| n.of != Fowl::Roc) {
            nest.hawk = (aloft.iter().copied())
                .map(|at| (at.distance(nest.foot), at))
                .filter(|(off, _)| *off < OVERHEAD)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, at)| at);
        }
        let males: Vec<(usize, u64, Track)> = (nests.iter().enumerate())
            // (Too far off, they are not lived through.)
            .filter(|(_, n)| n.of == Fowl::Roc && (0.0..5.0).contains(&(t - n.lived)))
            .filter_map(|(k, n)| Some((k, n.id, n.patrol.as_ref()?.track(n.foot))))
            .collect();
        for nest in nests.iter_mut().filter(|n| n.of == Fowl::Roc) {
            (nest.after, nest.from) = (None, None);
            if let Some(guest) = &mut nest.guest {
                guest.from = None;
            }
        }
        // (A male has one to do with at a time.)
        let mut busy: Vec<u64> = (nests.iter())
            .filter_map(|n| n.chase.as_ref().map(|c| (n.id, c)))
            .flat_map(|(id, c)| {
                let other = match c.prey {
                    Prey::Of(id) => Some(id),
                    Prey::Guest => None,
                };
                [(!c.hers).then_some(id), other]
            })
            .flatten()
            .collect();
        for k in 0..nests.len() {
            if nests[k].of != Fowl::Roc {
                continue;
            }
            let (id, lair) = (nests[k].id, nests[k].foot);
            let own = males.iter().find(|m| m.0 == k).map(|m| &m.2);
            let of = |nest: &Self, prey: Prey| match prey {
                Prey::Guest => nest.guest.as_ref().map(|g| g.flies.track(lair)),
                Prey::Of(id) => males.iter().find(|m| m.1 == id).map(|m| m.2.clone()),
            };
            // One that is over, and one that begins.
            if let Some(chase) = nests[k].chase.clone() {
                let off = of(&nests[k], chase.prey).map(|t_| t_.at(t));
                let home = match chase.prey {
                    Prey::Of(id) => males.iter().find(|m| m.1 == id).map(|m| nests[m.0].foot),
                    Prey::Guest => None,
                };
                let far = if chase.hers { HERS } else { GROUND };
                let over = off.is_none_or(|at| {
                    at.distance(lair) > far
                        || home.is_some_and(|h| at.distance(h) < 0.7 * at.distance(lair))
                }) || t - chase.since > LASTS
                    || (!chase.hers && own.is_none())
                    || (chase.hers && !nests[k].hunts(now));
                if over {
                    let nest = &mut nests[k];
                    (nest.chase, nest.peace) = (None, t + PEACE);
                    match chase.prey {
                        // He has understood.
                        Prey::Guest => {
                            if let Some(guest) = &mut nest.guest {
                                guest.until = t;
                            }
                        }
                        Prey::Of(other) => {
                            if let Some(other) = nests.iter_mut().find(|n| n.id == other) {
                                other.peace = t + PEACE;
                            }
                        }
                    }
                }
            } else if t >= nests[k].peace {
                let nest = &nests[k];
                let him = own.filter(|_| !busy.contains(&id)).map(|o| o.at(t));
                let hers = nest.hunts(now);
                let mut met: Option<(f64, Chase)> = None;
                let guest = (of(nest, Prey::Guest), Prey::Guest, None);
                let others = males
                    .iter()
                    .filter(|m| m.0 != k && !busy.contains(&m.1) && t >= nests[m.0].peace)
                    .map(|m| (Some(m.2.clone()), Prey::Of(m.1), Some(nests[m.0].foot)));
                for (track, prey, home) in std::iter::once(guest).chain(others) {
                    let Some(at) = track.map(|track| track.at(t)) else {
                        continue;
                    };
                    let off = at.distance(lair);
                    // (On his own ground a neighbour is none to be chased.)
                    if off > 0.9 * GROUND || home.is_some_and(|h| at.distance(h) < off) {
                        continue;
                    }
                    let sees = if prey == Prey::Guest { SEES } else { BORDER };
                    let him = him.map(|o| o.distance(at)).filter(|d| *d < sees);
                    let her = Some(off).filter(|d| hers && *d < SEES);
                    let chase = |hers| Chase {
                        prey,
                        hers,
                        since: t,
                    };
                    let one = match (him, her) {
                        (Some(a), Some(b)) => Some((a.min(b), chase(b < a))),
                        (Some(a), None) => Some((a, chase(false))),
                        (None, Some(b)) => Some((b, chase(true))),
                        _ => None,
                    };
                    if let Some(one) = one {
                        if met.as_ref().is_none_or(|m| one.0 < m.0) {
                            met = Some(one);
                        }
                    }
                }
                if let Some((_, chase)) = met {
                    if !chase.hers {
                        busy.push(id);
                    }
                    if let Prey::Of(other) = chase.prey {
                        busy.push(other);
                    }
                    nests[k].chase = Some(chase);
                }
            }
            // Each is told of the other.
            let Some(chase) = nests[k].chase.clone() else {
                continue;
            };
            let Some(prey) = of(&nests[k], chase.prey) else {
                continue;
            };
            let hunter = if chase.hers {
                nests[k].her_track(t)
            } else {
                own.cloned()
            };
            let shies = (hunter.as_ref()).is_some_and(|h| h.at(t).distance(prey.at(t)) < SHIES);
            nests[k].after = Some(Foe { track: prey, lair });
            // (He flies on until he sees what comes; and then does not stop.)
            let flees = hunter.map(|track| Foe { track, lair });
            match chase.prey {
                Prey::Guest => {
                    if let Some(guest) = &mut nests[k].guest {
                        guest.shied |= shies;
                        guest.from = flees.filter(|_| guest.shied);
                    }
                }
                Prey::Of(other) => {
                    if let Some(other) = nests.iter_mut().find(|n| n.id == other) {
                        other.from = flees;
                    }
                }
            }
        }
    }
}
