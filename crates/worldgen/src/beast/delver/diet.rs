//! Who eats whom. Nothing here is a list of names: it follows from how large
//! they are, where they go, and by what they notice.

use super::{Country, Genes, Goes, Kin, Quirk};

/// Square metres of skin on a body of one kilogram. By Meeh's rule most animals
/// have about a tenth; and as much more as the root of the cube of their mass,
/// squared.
const SKIN: f32 = 0.10;

/// What one is in its cave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// It takes others, and nobody takes it.
    Apex,
    /// It takes others, and is taken.
    Hunter,
    /// It takes what comes to it, dead or alive, or grows there.
    Opportunist,
    /// It eats what does not run.
    Grazer,
}

impl Genes {
    /// The heaviest prey it can manage, in kilograms.
    pub fn takes_up_to(&self) -> f32 {
        if self.rare.swarm == 0 {
            // One mouth, or two arms: what is not much more than half of it.
            return if self.way.hunts > 0.0 {
                0.6 * self.mass()
            } else {
                0.0
            };
        }
        // Many have no mouth to fit it into. They have to hold it while it
        // pulls with three times its weight; and to cover half its skin, or
        // it shakes them off.
        let size = self.rare.mote * self.long;
        let all = self.rare.swarm as f32;
        let holds = all * self.member().mass() * self.rare.holds / 3.0;
        let covers = (all * 1.52 * size * size / 0.5 / SKIN).powf(1.5);
        holds.min(covers)
    }

    /// Whether it can get at another at all, by where both go.
    pub fn meets(&self, o: &Genes) -> bool {
        let to = o.way.goes;
        if self.way.quirk == Quirk::Ambushes || self.rare.swarm > 0 {
            // Whoever leaps, or has a light out, gets what flies as well.
            return matches!(to, Goes::Floor | Goes::Rock | Goes::Air);
        }
        match self.way.goes {
            Goes::Water => to == Goes::Water,
            Goes::Air => to == Goes::Air,
            Goes::Roof => false,
            Goes::Floor | Goes::Rock => matches!(to, Goes::Floor | Goes::Rock),
        }
    }

    pub fn takes(&self, o: &Genes) -> bool {
        // A colony is no prey: whoever bites it has bitten one of it.
        let whole = o.rare.swarm == 0;
        let mass = o.mass();
        whole && self.meets(o) && mass < self.takes_up_to() && mass > 0.0015 * self.mass()
    }

    pub fn picks(&self) -> bool {
        // What lies about, besides what lives.
        matches!(self.way.quirk, Quirk::Scatters | Quirk::Headless)
    }
}

/// Whom one takes in a country, and who takes it there.
pub fn web(kin: Kin, country: Country) -> (Vec<Kin>, Vec<Kin>) {
    let g = kin.genes();
    let there = |k: &Kin| *k != kin && k.genes().homes.contains(&Some(country));
    let all = || Kin::ALL.into_iter().filter(there);
    (
        all().filter(|k| g.takes(&k.genes())).collect(),
        all().filter(|k| k.genes().takes(&g)).collect(),
    )
}

pub fn role(kin: Kin) -> Role {
    let g = kin.genes();
    let homes = || g.homes.iter().flatten();
    let eats = homes().any(|c| !web(kin, *c).0.is_empty());
    let eaten = homes().any(|c| !web(kin, *c).1.is_empty());
    match (eats || g.way.hunts > 0.0, eaten) {
        (true, _) if g.picks() => Role::Opportunist,
        (true, false) => Role::Apex,
        (true, true) => Role::Hunter,
        _ if g.rare.swarm > 0 => Role::Opportunist,
        _ => Role::Grazer,
    }
}
