//! What people strike with, from the bare hand to the bow: things that can be
//! made of wood, stone and sinew. A weapon is a length, a weight, where that
//! weight is, and what its end does; everything else about it follows.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Arm {
    /// Fists, or claws where one has them.
    Bare,
    Knife,
    Club,
    Axe,
    Spear,
    /// Thrown; and it stabs, if it must.
    Javelin,
    Sling,
    Bow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Blunt,
    Edge,
    Point,
}

/// The measures of a weapon.
#[derive(Clone, Copy, Debug)]
pub struct Make {
    pub name: &'static str,
    /// Metres from the hand to its end, and from the hand back.
    pub long: f64,
    pub behind: f64,
    /// Kilograms of the handle, evenly along it, and of the head, at its end.
    pub haft: f64,
    pub head: f64,
    /// What its side does, and its end.
    pub side: End,
    pub end: End,
    /// Metres of its end that do it: struck with the handle it does little.
    pub bites: f64,
    pub hands: u8,
    /// How much of a swing it can hand on: a thin shaft bends and springs back.
    pub stiff: f64,
    /// What it throws, if it does: kilograms, and joules that a grown human
    /// puts in; the bow and the sling keep them better than an arm does.
    pub throws: Option<(f64, f64)>,
}

impl Arm {
    pub const ALL: [Self; 8] = [
        Self::Bare,
        Self::Knife,
        Self::Club,
        Self::Axe,
        Self::Spear,
        Self::Javelin,
        Self::Sling,
        Self::Bow,
    ];

    pub fn make(self) -> Make {
        let of = |name, long, behind, haft, head, side, end, bites, hands| Make {
            name,
            long,
            behind,
            haft,
            head,
            side,
            end,
            bites,
            hands,
            stiff: 1.0,
            throws: None,
        };
        use End::{Blunt, Edge, Point};
        match self {
            Self::Bare => of("bare hands", 0.10, 0.0, 0.0, 0.0, Blunt, Blunt, 0.10, 1),
            Self::Knife => of("stone knife", 0.17, 0.10, 0.06, 0.14, Edge, Point, 0.14, 1),
            Self::Club => of("club", 0.62, 0.10, 0.45, 0.75, Blunt, Blunt, 0.25, 1),
            Self::Axe => of("stone axe", 0.58, 0.10, 0.35, 0.95, Edge, Blunt, 0.12, 1),
            Self::Spear => Make {
                stiff: 0.45,
                ..of("spear", 1.30, 0.80, 1.10, 0.16, Blunt, Point, 0.22, 2)
            },
            // A wooden spear of 0.76 to 0.80 kg left trained hands at 16 m/s
            // on aimed throws (Milks and others, 2019): some 108 J.
            Self::Javelin => Make {
                throws: Some((0.78, 104.0)),
                stiff: 0.40,
                ..of("javelin", 0.95, 1.05, 0.70, 0.08, Blunt, Point, 0.18, 1)
            },
            // The next two are common figures, not looked up.
            Self::Sling => Make {
                throws: Some((0.07, 34.0)),
                stiff: 0.25,
                ..of("sling", 0.10, 0.0, 0.05, 0.0, Blunt, Blunt, 0.05, 1)
            },
            Self::Bow => Make {
                throws: Some((0.035, 32.0)),
                stiff: 0.35,
                ..of("bow", 0.15, 0.0, 0.60, 0.0, Blunt, Blunt, 0.10, 2)
            },
        }
    }
}

impl Make {
    pub fn mass(&self) -> f64 {
        self.haft + self.head
    }

    /// How hard it is to swing round a shoulder that is `arm` metres from the
    /// hand: kilograms times metres squared.
    pub fn swings(&self, arm: f64) -> f64 {
        let (near, far) = (arm - self.behind, arm + self.long);
        let whole = self.long + self.behind;
        let haft = self.haft * (far.powi(3) - near.powi(3)) / (3.0 * whole);
        haft + self.head * far * far
    }
}
