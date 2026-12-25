//! Colour, from what a body is made of. See `docs/research/pigmentation.md`.
//!
//! A body has no colour of its own choosing. It has **stuffs**, each made
//! or taken at a cost and each good for something, and its colour is what
//! those stuffs leave of the light that falls on them:
//!
//! - **dark**: the body's own brown-to-black. It shields from the sun and
//!   toughens what it is laid into.
//! - **warm**: yellow, orange and red. Only what lives by light makes it;
//!   an animal has what it eats, and no more.
//!   Bound to the body's own stuff it turns purple and blue.
//! - **pale**: white and silver, of crystals and lime. It throws light back.
//! - **clear**: flesh that lets light through.
//! - **screen**: vivid stuff a body makes to shade the algae in its flesh.
//! - **The colour of its chemistry.** What a line makes to poison or to
//!   sting has a colour of its own, for no reason and at no cost: the
//!   stronger the chemistry, the more it shows.
//! - For what lives by light: how **dense** its catching stuff is, and which
//!   **kind**: green, brown or red.
//!
//! Being seen is physics too. Water takes red first; clear water keeps blue
//! longest and cloudy water green. A thing is seen by the light it throws
//! back against what lies behind it, and where no light of a colour is
//! left, that colour is black.

/// Red, green and blue.
pub type Bands = [f32; 3];

/// What a kind inherits of colour. Every number slides by small steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pigments {
    pub dark: f32,
    /// How much of the warm stuff it would hold, and where that lies
    /// between yellow, 0, and red, 1.
    pub warm: f32,
    pub ruddy: f32,
    /// How much of the warm stuff is bound to the body's own, which turns
    /// orange to purple and yellow to blue.
    pub bound: f32,
    /// The hue of its chemistry, once around the colours from 0 to 1.
    pub odd: f32,
    pub pale: f32,
    pub clear: f32,
    /// How much it makes of the vivid stuff, and its hue: 0 green, towards
    /// 1 through blue and purple to pink.
    pub screen: f32,
    pub hue: f32,
    /// Of what lives by light: how much catching stuff, and of which kind:
    /// 0 green, 0.5 brown, 1 red.
    pub dense: f32,
    pub kind: f32,
    /// How much more of its vivid stuffs, and how much less of its dark,
    /// the ends of its outgrowths hold than its trunk: from 0, all alike,
    /// to 1.
    pub tips: f32,
}

/// Flesh with nothing in it: the cream of what lives where nothing sees.
/// These are shares of the light thrown back, and living stuff throws back
/// little: what looks pale gives back four parts in ten.
const FLESH: Bands = [0.40, 0.31, 0.25];
const WHITE: Bands = [0.72, 0.71, 0.66];
/// Bare ground of the sea floor.
pub const GROUND: Bands = [0.20, 0.18, 0.15];

fn blend(a: Bands, b: Bands, t: f32) -> Bands {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}

/// What is left of each colour of daylight at a depth, as a share of what
/// there is at the surface. Clear water takes red within metres and keeps
/// blue longest; cloudy water takes blue as well, and green goes deepest.
pub fn daylight(depth: f32, cloud: f32) -> Bands {
    let each = [
        0.35 + 0.29 * cloud,
        0.07 + 0.31 * cloud,
        0.026 + 0.40 * cloud,
    ];
    each.map(|k| libm::expf(-depth * k))
}

/// How much of the sun's burning light reaches a depth. It goes less deep
/// than any colour that is seen.
pub fn burning(depth: f32, cloud: f32) -> f32 {
    libm::expf(-depth * (0.15 + 0.6 * cloud))
}

/// How strongly a stuff shows for how much of it there is. A stuff shows by
/// what it takes of the light, and the first of it takes most: a little
/// colours a body well, and twice as much is not twice as dark.
fn shows(amount: f32) -> f32 {
    (1.0 - libm::expf(-2.5 * amount.clamp(0.0, 1.0))) / (1.0 - libm::expf(-2.5))
}

/// A colour for a place on the circle of hues: strong, not glaring.
fn wheel(at: f32) -> Bands {
    let h = at.rem_euclid(1.0) * 6.0;
    let rise =
        |from: f32| (1.0 - (h - from).abs().min(6.0 - (h - from).abs()) / 2.0).clamp(0.0, 1.0);
    [rise(0.0), rise(2.0), rise(4.0)].map(|v| 0.03 + 0.45 * v)
}

/// How much of each colour the three kinds of catching stuff take.
fn takes(kind: f32) -> Bands {
    const GREEN: Bands = [0.85, 0.25, 0.90];
    const BROWN: Bands = [0.55, 0.60, 0.95];
    const RED: Bands = [0.25, 0.90, 0.85];
    if kind < 0.5 {
        blend(GREEN, BROWN, kind * 2.0)
    } else {
        blend(BROWN, RED, kind * 2.0 - 1.0)
    }
}

impl Pigments {
    /// The first animal: a little of the body's own dark, and what it eats.
    pub const FIRST: Pigments = Pigments {
        dark: 0.10,
        warm: 0.25,
        ruddy: 0.3,
        bound: 0.0,
        odd: 0.15,
        pale: 0.0,
        clear: 0.0,
        screen: 0.0,
        hue: 0.2,
        dense: 0.0,
        kind: 0.0,
        tips: 0.3,
    };
    /// The first that lives by light: green.
    pub const FIRST_WEED: Pigments = Pigments {
        dark: 0.0,
        warm: 0.10,
        ruddy: 0.0,
        bound: 0.0,
        odd: 0.75,
        pale: 0.0,
        clear: 0.0,
        screen: 0.0,
        hue: 0.2,
        dense: 0.5,
        kind: 0.0,
        tips: 0.3,
    };

    /// A child's: every number a little off its parent's. An animal makes
    /// no catching stuff, and what lives by light none of an animal's.
    pub fn slide(&self, roll: &mut dyn FnMut() -> f32, weed: bool) -> Pigments {
        let mut by = |v: f32, step: f32| (v + (roll() - 0.5) * 2.0 * step).clamp(0.0, 1.0);
        let mut p = *self;
        p.warm = by(p.warm, 0.03);
        p.ruddy = by(p.ruddy, 0.03);
        p.dark = by(p.dark, 0.03);
        p.odd = by(p.odd, 0.03);
        p.tips = by(p.tips, 0.03);
        if weed {
            p.dense = by(p.dense, 0.03).max(0.05);
            p.kind = by(p.kind, 0.025);
        } else {
            p.bound = by(p.bound, 0.03);
            p.pale = by(p.pale, 0.03);
            p.clear = by(p.clear, 0.03);
            p.screen = by(p.screen, 0.03);
            p.hue = by(p.hue, 0.03);
        }
        p
    }

    /// How much of the warm stuff an animal holds: what it would, as far
    /// as its food brings it. `supply` is from 0 to 1.
    pub fn held(&self, supply: f32) -> f32 {
        self.warm.min(supply)
    }

    /// How much of each colour an animal's body throws back. `chemistry`
    /// is how strong what it makes to poison or sting is, from 0 to 1.
    pub fn throws(&self, supply: f32, chemistry: f32) -> Bands {
        let warm = shows(self.held(supply));
        // The warm stuff takes blue, and green the redder it is. Bound, it
        // takes red and green and leaves blue, and of red the more the
        // ruddier it was: purple.
        let free = [
            1.0,
            1.0 - warm * (0.30 + 0.60 * self.ruddy),
            1.0 - 0.92 * warm,
        ];
        let bound = [
            1.0 - warm * (0.80 - 0.45 * self.ruddy),
            1.0 - 0.80 * warm,
            1.0 - 0.15 * warm,
        ];
        let mut c = [0, 1, 2].map(|k| FLESH[k] * (free[k] + (bound[k] - free[k]) * self.bound));
        // Its chemistry shows through.
        c = blend(c, wheel(self.odd), 0.9 * shows(chemistry));
        // The vivid stuff lies over it.
        if self.screen > 0.0 {
            let h = self.hue;
            let vivid = if h < 0.5 {
                blend([0.05, 0.50, 0.26], [0.12, 0.18, 0.56], h * 2.0)
            } else {
                blend([0.12, 0.18, 0.56], [0.56, 0.12, 0.36], h * 2.0 - 1.0)
            };
            c = blend(c, vivid, 0.9 * shows(self.screen));
        }
        // Dark takes of all, of blue a little more.
        let d = shows(self.dark);
        c = [
            c[0] * (1.0 - 0.90 * d),
            c[1] * (1.0 - 0.93 * d),
            c[2] * (1.0 - 0.95 * d),
        ];
        // Crystals lie on top and throw back whatever comes.
        blend(c, WHITE, self.pale)
    }

    /// The stuffs as the ends of its outgrowths hold them: more of what is
    /// vivid, less of the dark. Arms, plumes, mantles and the rims of
    /// bells are where a body's colour gathers.
    pub fn at_tips(&self) -> Pigments {
        let more = |v: f32, by: f32| v + self.tips * by * (1.0 - v);
        Pigments {
            dark: self.dark * (1.0 - 0.8 * self.tips),
            warm: more(self.warm, 0.6),
            screen: if self.screen > 0.0 {
                more(self.screen, 0.5)
            } else {
                0.0
            },
            dense: self.dense * (1.0 - 0.4 * self.tips),
            ..*self
        }
    }

    /// How much more strongly its chemistry shows at its tips.
    pub fn tips_show(&self, chemistry: f32) -> f32 {
        (chemistry * (1.0 + 2.0 * self.tips)).min(1.0)
    }

    /// How clear it truly is: hard stuff is not.
    pub fn see_through(&self, hard: f32) -> f32 {
        self.clear * (1.0 - hard)
    }

    /// How much of each colour something that lives by light throws back:
    /// what its catching stuff does not take, tinged by its chemistry.
    pub fn throws_as_weed(&self, chemistry: f32) -> Bands {
        let takes = takes(self.kind);
        // Even the colour it takes least of, it takes most of: a weed is
        // dark.
        let mut c = [0, 1, 2].map(|k| 0.24 * libm::expf(-2.6 * self.dense * takes[k]));
        c[2] *= 1.0 - 0.6 * self.warm;
        // Its catching stuff is most of what a weed is: the rest only
        // tinges it.
        c = blend(c, wheel(self.odd).map(|v| 0.6 * v), 0.35 * shows(chemistry));
        let d = self.dark;
        [
            c[0] * (1.0 - 0.9 * d),
            c[1] * (1.0 - 0.9 * d),
            c[2] * (1.0 - 0.9 * d),
        ]
    }

    /// How much of the light that is there its catching stuff takes, against
    /// what the first green takes of white light: 1 is as good as that.
    pub fn catches(&self, light: Bands) -> f32 {
        let of = |p: &Pigments, light: Bands| {
            let takes = takes(p.kind);
            let all: f32 = light.iter().sum::<f32>().max(1e-9);
            (0..3)
                .map(|k| light[k] / all * (1.0 - libm::expf(-2.6 * p.dense * takes[k])))
                .sum::<f32>()
        };
        of(self, light) / of(&Self::FIRST_WEED, [1.0; 3])
    }

    /// How much of the sun's burning it keeps from what lies under its
    /// skin, from 0 to 1.
    pub fn shields(&self, supply: f32, hard: f32) -> f32 {
        let through = (1.0 - 0.9 * self.dark * (1.0 - self.see_through(hard)))
            * (1.0 - 0.8 * self.screen)
            * (1.0 - 0.3 * self.held(supply))
            // Crystals throw the light about more than they stop it.
            * (1.0 - 0.3 * self.pale);
        1.0 - through
    }

    /// How much light it lets through to algae that live in its flesh.
    pub fn lets_in(&self) -> f32 {
        (1.0 - 0.8 * self.dark) * (1.0 - 0.5 * self.pale) * (1.0 - 0.2 * self.screen)
    }

    /// What all of it costs to make and keep. The vivid stuff is dear: it
    /// is a good part of all that such a body makes.
    pub fn cost(&self, supply: f32, weed: bool) -> f32 {
        if weed {
            0.05 * self.dense + 0.015 * self.warm + 0.03 * self.dark
        } else {
            0.03 * self.dark
                + 0.012 * self.held(supply)
                + 0.03 * self.pale
                + 0.05 * self.clear
                + 0.05 * self.screen
        }
    }

    /// Its colour in a word or two, as it looks in white light.
    pub fn name(&self, supply: f32, chemistry: f32, weed: bool) -> &'static str {
        let odd = || match self.odd {
            h if h < 0.08 => "scarlet",
            h if h < 0.25 => "yellow",
            h if h < 0.42 => "green",
            h if h < 0.58 => "teal",
            h if h < 0.75 => "blue",
            h if h < 0.92 => "violet",
            _ => "scarlet",
        };
        if weed && chemistry > 0.6 {
            return odd();
        }
        if weed {
            return match (self.kind, self.dense) {
                (k, d) if k < 0.3 && d < 0.35 => "pale green",
                (k, _) if k < 0.3 => "green",
                (k, d) if k < 0.7 && d > 0.6 => "dark brown",
                (k, _) if k < 0.7 => "olive brown",
                (_, d) if d > 0.6 => "dark red",
                _ => "red",
            };
        }
        let (warm, dark) = (shows(self.held(supply)), shows(self.dark));
        if self.clear > 0.6 {
            "clear"
        } else if self.pale > 0.6 {
            "white"
        } else if self.screen > 0.4 {
            match self.hue {
                h if h < 0.25 => "vivid green",
                h if h < 0.6 => "vivid blue",
                h if h < 0.85 => "purple",
                _ => "pink",
            }
        } else if dark > 0.85 {
            "black"
        } else if shows(chemistry) > 0.5 {
            odd()
        } else if warm > 0.45 && self.bound > 0.5 {
            if self.ruddy > 0.5 { "purple" } else { "blue" }
        } else if warm > 0.45 && self.ruddy > 0.55 {
            if dark > 0.6 { "dark red" } else { "red" }
        } else if warm > 0.45 {
            if dark > 0.6 { "brown" } else { "orange" }
        } else if dark > 0.6 {
            "dark"
        } else if warm < 0.3 && dark < 0.3 {
            "cream"
        } else {
            "dun"
        }
    }
}

/// How well something is seen, from 0, not at all, to 1.
///
/// `throws` is what it throws back of each colour and `clear` how much of it
/// lets light through; `daylight` is what is left of the day at its depth,
/// `lamps` the light that hunters of the dark carry, which is blue;
/// `behind` is what lies behind it: the ground it sits on, or `None` for
/// open water, which glows with the daylight and sends no lamp's light
/// back.
pub fn seen(throws: Bands, clear: f32, daylight: Bands, lamps: f32, behind: Option<Bands>) -> f32 {
    let lamp = [0.0, 0.15 * lamps, lamps];
    let lit = [0, 1, 2].map(|k| daylight[k] + lamp[k]);
    let back = match behind {
        Some(ground) => [0, 1, 2].map(|k| ground[k] * lit[k]),
        None => daylight.map(|l| 0.5 * l),
    };
    let own = [0, 1, 2].map(|k| throws[k] * lit[k] * (1.0 - clear) + back[k] * clear);
    let apart: f32 = (0..3).map(|k| (own[k] - back[k]).abs()).sum();
    let both: f32 = (0..3).map(|k| own[k] + back[k]).sum();
    // An eye sets itself to the light there is, down to a floor: in the
    // dark nothing is seen at all.
    let enough = both / (both + 0.004);
    (apart / (both + 1e-6)).min(1.0) * enough
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Pigments = Pigments {
        dark: 0.2,
        warm: 0.9,
        ruddy: 0.9,
        ..Pigments::FIRST
    };
    const BLACK: Pigments = Pigments {
        dark: 0.95,
        ..Pigments::FIRST
    };
    const CREAM: Pigments = Pigments {
        dark: 0.0,
        warm: 0.0,
        ..Pigments::FIRST
    };
    const WHITE_ONE: Pigments = Pigments {
        pale: 0.9,
        ..Pigments::FIRST
    };

    /// The pattern the sea shows by depth, as physics and not as a rule.
    #[test]
    fn what_hides_changes_with_depth() {
        let on_ground = |p: &Pigments, depth: f32, lamps: f32| {
            seen(
                p.throws(1.0, 0.0),
                0.0,
                daylight(depth, 0.1),
                lamps,
                Some(GROUND),
            )
        };
        let afloat = |p: &Pigments, clear: f32, depth: f32, lamps: f32| {
            seen(p.throws(1.0, 0.0), clear, daylight(depth, 0.1), lamps, None)
        };
        // In the shallows, on the ground, what is dun like the ground
        // hides, and red and cream are plain to see.
        let dun = Pigments {
            dark: 0.25,
            warm: 0.0,
            ..Pigments::FIRST
        };
        let (dun_up, red_up, cream_up) = (
            on_ground(&dun, 3.0, 0.0),
            on_ground(&RED, 3.0, 0.0),
            on_ground(&CREAM, 3.0, 0.0),
        );
        println!("on the ground at 3 m: dun {dun_up:.2}, red {red_up:.2}, cream {cream_up:.2}");
        assert!(dun_up < 0.5 * red_up && dun_up < 0.5 * cream_up);
        // Deep down, where hunters carry blue lamps, red is as good as
        // black; and on pale ground neither hides better than cream.
        let (red_down, black_down, cream_down) = (
            on_ground(&RED, 800.0, 0.02),
            on_ground(&BLACK, 800.0, 0.02),
            on_ground(&CREAM, 800.0, 0.02),
        );
        println!(
            "on the ground at 800 m: red {red_down:.2}, black {black_down:.2}, cream {cream_down:.2}"
        );
        assert!((red_down - black_down).abs() < 0.1);
        assert!(cream_down <= red_down);
        // In open water of the deep, red and black hide and white does not.
        let (red, black, white) = (
            afloat(&RED, 0.0, 800.0, 0.02),
            afloat(&BLACK, 0.0, 800.0, 0.02),
            afloat(&WHITE_ONE, 0.0, 800.0, 0.02),
        );
        println!("afloat at 800 m: red {red:.2}, black {black:.2}, white {white:.2}");
        assert!(red < white && black < white);
        // In lit open water it is the other way about: what is clear or
        // pale hides, and black stands out.
        let (clear, pale, black) = (
            afloat(&CREAM, 0.9, 30.0, 0.0),
            afloat(&WHITE_ONE, 0.0, 30.0, 0.0),
            afloat(&BLACK, 0.0, 30.0, 0.0),
        );
        println!("afloat at 30 m: clear {clear:.2}, white {pale:.2}, black {black:.2}");
        assert!(clear < pale && pale < black);
        // Where there is no light and no lamp, nothing is seen.
        assert!(on_ground(&WHITE_ONE, 3000.0, 0.0) < 0.01);
    }

    #[test]
    fn catching_light_follows_the_water() {
        let weed = |kind: f32, dense: f32| Pigments {
            kind,
            dense,
            ..Pigments::FIRST_WEED
        };
        let (green, brown, red) = (weed(0.0, 0.5), weed(0.5, 0.5), weed(1.0, 0.5));
        // At the surface all colours are there, and green does as well as any.
        let top = [1.0; 3];
        assert!((green.catches(top) - 1.0).abs() < 1e-5);
        // Deep in clear water only blue and some green are left: there the
        // green kind is no longer the best.
        let deep = daylight(40.0, 0.05);
        println!(
            "at 40 m in clear water: green {:.2}, brown {:.2}, red {:.2}",
            green.catches(deep),
            brown.catches(deep),
            red.catches(deep)
        );
        assert!(red.catches(deep) > 0.9 * green.catches(deep));
        // In cloudy water, where green goes deepest, red and brown do
        // better than green.
        let murky = daylight(10.0, 0.9);
        println!(
            "at 10 m in cloudy water: green {:.2}, brown {:.2}, red {:.2}",
            green.catches(murky),
            brown.catches(murky),
            red.catches(murky)
        );
        assert!(red.catches(murky) > green.catches(murky));
        assert!(brown.catches(murky) > green.catches(murky));
        // More of the stuff takes more, anywhere: so in dim water it pays
        // and in bright water it is only a cost.
        assert!(weed(0.0, 0.9).catches(top) > green.catches(top));
        // And what takes more throws back less: it is darker.
        let sum = |c: Bands| c.iter().sum::<f32>();
        assert!(sum(weed(0.0, 0.9).throws_as_weed(0.0)) < sum(green.throws_as_weed(0.0)));
    }

    #[test]
    fn an_animal_is_only_as_warm_coloured_as_its_food() {
        let fed = RED.throws(1.0, 0.0);
        let unfed = RED.throws(0.1, 0.0);
        // Fed, it is red: far more red than blue. Unfed, nearly flesh.
        assert!(fed[0] > 4.0 * fed[2]);
        assert!(unfed[2] > 2.0 * fed[2]);
        assert_eq!(RED.name(1.0, 0.0, false), "red");
        assert_ne!(RED.name(0.1, 0.0, false), "red");
    }
}
