//! What each of the sixty-seven is known to do, or, of the dead, may have done;
//! and what the hybrids have of it.

use crate::beast::fish::habits::Habit::{self, *};
use crate::beast::fish::{Hybrid, Stock};

/// Of a kind made by hand.
pub(super) fn of(which: Stock) -> &'static [(Habit, f32)] {
    match which {
        // Its armour bears the bites of its own kind.
        Stock::Dunkleosteus => &[(Flares, 0.8), (Dives, 0.3), (Gorges, 0.4)],
        // That it flies is in its fins.
        Stock::FlyingFish => &[(Darts, 0.3)],
        Stock::Opah => &[(Dives, 1.0), (Squids, 0.7)],
        // It takes air at the top, and spreads itself before another male.
        Stock::FightingFish => &[(Flares, 1.0), (Breathes, 1.0), (Hovers, 0.5)],
        Stock::Cod => &[(Grubs, 0.8), (Gorges, 0.4)],
        Stock::Salmon => &[(Darts, 0.3), (Dives, 0.3)],
        // It rolls at the top for a gulp of air.
        Stock::Tarpon => &[(Breathes, 0.9), (Hovers, 0.3)],
        Stock::Sardine => &[],
        Stock::Puffer => &[(Hovers, 0.6), (Grubs, 0.5), (Peers, 0.7), (Poisons, 0.7)],
        // Nobody has seen it hunt: it may stand in the water with its mouth
        // open, and strike as a snake does.
        Stock::FrilledShark => &[(Hovers, 0.8), (Springs, 0.9), (Gapes, 0.8), (Squids, 1.0)],
        Stock::Monkfish => &[(Buries, 0.9), (Gorges, 0.8)],
        Stock::GiantSquid => &[(Inks, 1.0), (Peers, 0.3), (Dives, 0.4)],

        // A saw for soft things.
        Stock::Helicoprion => &[(Squids, 1.0), (Dives, 0.6)],
        Stock::Stethacanthus => &[(Flares, 1.0), (Grubs, 0.3)],
        Stock::Xiphactinus => &[(Gorges, 1.0), (Breaches, 0.4)],
        Stock::Tylosaurus => &[
            (Breathes, 1.0),
            (Hovers, 0.4),
            (Breaches, 0.5),
            (Gorges, 0.5),
        ],
        Stock::Ophthalmosaurus => &[(Breathes, 1.0), (Dives, 1.0), (Squids, 1.0)],
        Stock::Elasmosaurus => &[(Breathes, 1.0), (Sneaks, 1.0), (Grubs, 0.4), (Hovers, 0.4)],
        Stock::Endoceras => &[(Hovers, 1.0), (Springs, 0.4)],
        Stock::Anomalocaris => &[(Darts, 1.0), (Peers, 0.3)],
        Stock::Cephalaspis => &[(Grubs, 1.0), (Buries, 0.5)],
        Stock::Tiktaalik => &[(Props, 1.0), (Breathes, 0.7), (Springs, 0.5)],

        Stock::BluefinTuna => &[(Dives, 0.8), (Frenzies, 0.5)],
        Stock::Swordfish => &[(Slashes, 1.0), (Basks, 0.5), (Squids, 0.8), (Dives, 0.5)],
        Stock::GreatWhite => &[(Breaches, 1.0), (Peers, 0.7)],
        Stock::Hammerhead => &[(Rounds, 1.0), (Grubs, 0.8), (Dives, 0.8)],
        Stock::Manta => &[
            (Loops, 1.0),
            (Cleans, 0.8),
            (Gapes, 0.5),
            (Peers, 0.4),
            (Dives, 0.3),
        ],
        Stock::Moray => &[(Dens, 1.0), (Gapes, 1.0), (Springs, 0.6)],
        Stock::Lionfish => &[(Corners, 1.0), (Hovers, 0.8), (Poisons, 0.8), (Flares, 0.3)],
        Stock::Sunfish => &[(Basks, 1.0), (Dives, 1.0), (Cleans, 0.5)],
        Stock::Halibut => &[(Buries, 1.0), (Springs, 0.5)],
        Stock::Clownfish => &[(Guards, 1.0)],
        Stock::MoorishIdol => &[(Grazes, 0.9), (Cleans, 0.2)],
        Stock::Sturgeon => &[(Grubs, 1.0)],
        Stock::Barracuda => &[(Hovers, 1.0), (Peers, 1.0), (Springs, 0.8)],
        Stock::Cowfish => &[(Grubs, 1.0), (Hovers, 0.7), (Poisons, 1.0), (Begs, 0.4)],
        Stock::Oarfish => &[(Hangs, 1.0)],
        Stock::Parrotfish => &[(Grazes, 1.0), (Cocoons, 1.0)],
        Stock::Pike => &[(Hovers, 1.0), (Springs, 1.0)],
        Stock::Wels => &[(Dens, 0.9), (Grubs, 0.5), (Breaches, 0.4)],
        Stock::Koi => &[(Begs, 1.0), (Grubs, 0.9), (Peers, 0.4)],
        Stock::Piranha => &[(Frenzies, 1.0), (Hovers, 0.3)],

        Stock::GreenlandShark => &[(Grubs, 0.4), (Dives, 0.6), (Gorges, 0.6)],
        Stock::ArcticChar => &[(Darts, 0.4), (Hovers, 0.3)],
        Stock::PolarCod => &[(Hovers, 0.7)],
        // It sits on its fins and waits.
        Stock::Icefish => &[(Props, 1.0), (Springs, 0.6)],
        Stock::ColossalSquid => &[(Hovers, 1.0), (Inks, 0.8)],
        Stock::Wolffish => &[(Dens, 1.0), (Grubs, 0.6)],
        Stock::Porbeagle => &[(Peers, 1.0), (Darts, 0.4), (Breaches, 0.4)],
        Stock::Redfish => &[(Hovers, 0.8), (Poisons, 0.4)],
        Stock::Herring => &[],
        Stock::Lumpsucker => &[(Guards, 0.8), (Hovers, 0.5)],
        Stock::Muskellunge => &[(Hovers, 0.9), (Springs, 1.0), (Peers, 0.5)],
        Stock::Garibaldi => &[(Guards, 1.0)],
        Stock::LeopardShark => &[(Grubs, 1.0), (Hovers, 0.2)],
        Stock::WolfEel => &[(Dens, 1.0), (Gapes, 0.6)],
        Stock::HumboldtSquid => &[(Inks, 1.0), (Frenzies, 0.8), (Peers, 0.7)],
        // They gather under whatever floats, and look at it.
        Stock::MahiMahi => &[(Peers, 0.8), (Darts, 0.4)],
        Stock::Sheepshead => &[(Grazes, 1.0)],
        Stock::BlueMarlin => &[(Slashes, 1.0), (Breaches, 0.6)],
        Stock::PeacockFlounder => &[(Buries, 1.0), (Flares, 0.6)],
        Stock::RibbonEel => &[(Dens, 1.0), (Gapes, 1.0)],
        Stock::Angelfish => &[(Grazes, 0.8), (Flares, 0.6), (Cleans, 0.3)],
        Stock::YellowfinTuna => &[(Dives, 0.4), (Breaches, 0.5), (Frenzies, 0.4)],
        // The male draws rings in the sand with its fins.
        Stock::WhiteSpottedPuffer => &[(Grubs, 1.0), (Poisons, 1.0), (Hovers, 0.5)],
        Stock::Mandarin => &[(Flares, 0.8), (Poisons, 0.8), (Grubs, 0.5)],
        Stock::RedtailCatfish => &[(Dens, 0.6), (Grubs, 0.8), (Begs, 0.6)],
    }
}

/// What a hybrid has besides what it has of the one whose body it has.
pub(crate) fn besides(which: Hybrid) -> &'static [(Habit, f32)] {
    match which {
        Hybrid::Glimmerling => &[(Flares, 0.4)],
        Hybrid::Candlewing => &[(Grubs, 0.4)],
        Hybrid::Thimblemaw => &[(Gapes, 0.7), (Gorges, 0.8), (Grubs, 0.0)],
        Hybrid::Silkpod => &[(Flares, 0.6), (Hovers, 0.4)],
        Hybrid::Mournveil => &[(Flares, 1.0), (Hangs, 0.3)],
        Hybrid::Thornlamp => &[(Poisons, 0.7)],
        Hybrid::Moonray => &[(Breathes, 0.4), (Basks, 0.4)],
        Hybrid::Bristlecod => &[(Flares, 0.6)],
        // It plays a fish that stands still.
        Hybrid::Falsefin => &[(Hovers, 1.0)],
        Hybrid::Helmkraken => &[(Flares, 0.7), (Dives, 0.0)],
        Hybrid::Drownedsaint => &[(Gapes, 0.8), (Hangs, 1.0), (Breathes, 0.0)],
        Hybrid::Ribbonmaw => &[(Breaches, 0.7), (Flares, 0.4)],
        Hybrid::Gravebell => &[(Inks, 0.6), (Hangs, 0.4), (Dives, 0.6)],
        Hybrid::Emberlobe => &[(Guards, 1.0)],
        Hybrid::Fanlit => &[(Corners, 0.8), (Poisons, 0.6)],
        Hybrid::Hornbox => &[(Flares, 0.9)],
        Hybrid::Whorlpike => &[(Squids, 0.8)],
        Hybrid::Veilmanta => &[(Flares, 0.7)],
        Hybrid::Shieldcat => &[(Dens, 0.8), (Buries, 0.0)],
        Hybrid::Oarlure => &[(Gapes, 0.7), (Gorges, 0.6)],
        Hybrid::Lacewalker => &[(Corners, 0.9), (Poisons, 0.8), (Breathes, 0.0)],
        Hybrid::Gallowneck => &[(Gapes, 0.6), (Squids, 0.7)],
        Hybrid::Hammerjaw => &[(Grubs, 0.6), (Rounds, 0.8)],
        Hybrid::Thornlance => &[
            (Slashes, 1.0),
            (Breathes, 0.6),
            (Breaches, 0.6),
            (Grubs, 0.0),
        ],
        Hybrid::Palanquin => &[(Inks, 0.8), (Basks, 1.0)],
        // It hangs under the ice as if it were frozen to it.
        Hybrid::Rimewarden => &[(Hangs, 0.0), (Hovers, 1.0), (Sneaks, 0.8), (Dives, 0.0)],
        Hybrid::Floeveil => &[(Flares, 0.9), (Hovers, 0.5)],
        Hybrid::Brinefox => &[(Darts, 0.9), (Poisons, 0.4)],
        // Upright among the kelp, and it sways with that.
        Hybrid::Kelpwraith => &[(Hangs, 1.0), (Dens, 0.0), (Springs, 1.0)],
        Hybrid::Saddleray => &[(Buries, 0.7), (Grubs, 0.8), (Loops, 0.4)],
        Hybrid::Cinderkraken => &[(Guards, 0.7), (Flares, 0.8)],
        Hybrid::Gildlance => &[(Peers, 0.8), (Darts, 0.5)],
        Hybrid::Convictmaw => &[(Grazes, 0.4)],
        Hybrid::Mazequid => &[(Poisons, 1.0), (Flares, 0.8), (Dives, 0.0)],
        Hybrid::Ringserpent => &[(Flares, 0.6), (Springs, 0.9)],
        Hybrid::RimeLacewalker | Hybrid::KelpWhorlpike => &[(Hovers, 0.6)],
        Hybrid::ReefHammerjaw => &[(Grazes, 0.6)],
        // One of what follows from both, each.
        Hybrid::Choirling => &[(Masses, 1.0)],
        Hybrid::Blightbell => &[(Blights, 1.0), (Inks, 1.0), (Poisons, 0.8), (Guards, 0.0)],
        Hybrid::Hearthshield => &[(Shelters, 1.0), (Grubs, 1.0), (Dens, 0.0)],
        Hybrid::Novaveil => &[(Dazzles, 1.0), (Inks, 0.0)],
        Hybrid::Sunderling => &[(Sheds, 1.0), (Dens, 0.0), (Darts, 0.4)],
        Hybrid::Bellringer => &[(Nets, 1.0), (Slashes, 0.0), (Breaches, 0.4)],
        Hybrid::Hoarmaw => &[(Chills, 1.0), (Hovers, 1.0)],
        Hybrid::Almsfin => &[(Mends, 1.0), (Corners, 0.0), (Poisons, 0.0)],
        Hybrid::Steeplejaw => &[(Feigns, 1.0), (Breathes, 0.0), (Springs, 0.8)],
        Hybrid::Gantlet => &[(Drives, 1.0), (Darts, 0.3), (Grazes, 0.0)],
    }
}
