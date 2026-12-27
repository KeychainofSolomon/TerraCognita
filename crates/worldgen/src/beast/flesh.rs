//! What an upright one is made of, from the inside out. At every cut through
//! trunk and limb lies so much frame (bone, and what the ribs hold), so much
//! muscle round it and so much fat over that, as shares of the cut. The skin
//! goes where they put it: a body is as thick as the root of what is in it.
//!
//! From this follow its girths in centimetres and its weight in kilos, and
//! the other way round what must be in it to be of a given girth.

use super::upright::{LEG_PLACES, Race, Upright};
use super::{Beast, Rib, lengths, smooth};
use glam::{Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Where a girth is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Neck,
    Chest,
    Waist,
    /// Over the hips and both thighs, as a tape would lie.
    Hips,
    /// The root of the tail, where they keep fat for bad years.
    Tail,
    Arm,
    Thigh,
}

impl Site {
    pub const ALL: [Site; 7] = [
        Site::Neck,
        Site::Chest,
        Site::Waist,
        Site::Hips,
        Site::Tail,
        Site::Arm,
        Site::Thigh,
    ];
    /// Those along the spine, from the tail up, and at which of its cuts.
    const ALONG: [(f32, Site); 5] = [
        (5.5, Site::Tail),
        (8.0, Site::Hips),
        (10.0, Site::Waist),
        (13.0, Site::Chest),
        (17.0, Site::Neck),
    ];
}

/// How it differs from the common one of its race and sex. All are 0 in that,
/// and -1 and 1 are as far as they go.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flesh {
    pub muscle: f32,
    pub fat: f32,
    /// And at one place alone, by `Site`.
    pub more: [f32; 7],
}

/// The layers of it, each with all that lies within.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Bone,
    Muscle,
    Fat,
}

/// Shares of a cut through the common brown man: they make 1.
#[derive(Clone, Copy, Debug)]
struct Cut {
    frame: f32,
    muscle: f32,
    fat: f32,
}

/// Along the spine, by its cuts.
const CUTS: [(f32, Cut); 8] = [
    (0.0, cut(0.80, 0.18)),
    (5.0, cut(0.48, 0.34)),
    (8.0, cut(0.46, 0.35)),
    (10.0, cut(0.19, 0.56)),
    (13.0, cut(0.48, 0.42)),
    (17.0, cut(0.62, 0.30)),
    (20.0, cut(1.00, 0.00)),
    (30.0, cut(1.00, 0.00)),
];
/// In the thick of a limb. Joints are all frame.
const LIMB: Cut = cut(0.08, 0.74);

const fn cut(frame: f32, muscle: f32) -> Cut {
    Cut {
        frame,
        muscle,
        fat: 1.0 - frame - muscle,
    }
}

/// How much thicker one step of `Flesh::more` makes a place.
const STEP: f32 = 0.22;

/// Kilos in a cubic metre: of the bone and joints of a limb, of a neck, a skull
/// or a tail with all that runs through it, of what the ribs hold (with the
/// air in it), of muscle and of fat.
const HEAVY: [f32; 5] = [1450.0, 1120.0, 960.0, 1060.0, 920.0];

/// How much muscle and fat it has, against the common brown man.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stuff {
    muscle: f32,
    fat: f32,
    female: bool,
    more: [f32; 7],
}

/// What it comes to.
#[derive(Clone, Copy, Debug)]
pub struct Figures {
    /// In centimetres, by `Site`.
    pub girths: [f32; 7],
    /// In kilos: bones and entrails, muscle, fat.
    pub frame: f32,
    pub muscle: f32,
    pub fat: f32,
    /// From the ground to the crown, in centimetres.
    pub tall: f32,
}

impl Figures {
    pub fn weight(&self) -> f32 {
        self.frame + self.muscle + self.fat
    }
}

impl Stuff {
    pub(super) fn of(kind: &Upright) -> Self {
        // The women are the stronger, and the grey ones starve.
        let (muscle, fat) = match (kind.race, kind.female) {
            (Race::Umber, false) => (1.00, 1.00),
            (Race::Umber, true) => (1.65, 1.80),
            (Race::Slate, false) => (0.27, 0.12),
            (Race::Slate, true) => (0.42, 0.28),
        };
        let more = |v: f32, up: f32, down: f32| (v * if v > 0.0 { up } else { down }).exp();
        let Flesh {
            muscle: m,
            fat: f,
            more: own,
        } = kind.flesh;
        Self {
            muscle: muscle * (0.20 * kind.build).exp() * more(m, 0.75, 0.50),
            // Who is starved can still grow fat.
            fat: fat * (0.45 * kind.build).exp() * more(f, 0.45, 0.90) + 3.0 * f.max(0.0),
            female: kind.female,
            more: own,
        }
    }

    /// The layers at a cut of the spine, as shares of the common one's.
    fn along(&self, k: f32) -> Cut {
        let n = CUTS.partition_point(|c| c.0 <= k).clamp(1, CUTS.len() - 1);
        let ((a, one), (b, two)) = (CUTS[n - 1], CUTS[n]);
        let t = ((k - a) / (b - a)).clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        // His lies on the belly, hers on hips and tail.
        let (low, belly) = if self.female {
            (1.15, 0.80)
        } else {
            (0.85, 1.15)
        };
        let settles = low + (belly - low) * smooth(8.0, 10.0, k);
        Cut {
            frame: mix(one.frame, two.frame),
            muscle: mix(one.muscle, two.muscle) * self.muscle,
            fat: mix(one.fat, two.fat) * (1.0 + (self.fat - 1.0) * settles).max(0.0),
        }
    }

    /// And in a limb, where the common one is so thick.
    fn within(&self, half: f32) -> Cut {
        let flesh = smooth(0.045, 0.125, half);
        Cut {
            frame: 1.0 - (1.0 - LIMB.frame) * flesh,
            muscle: LIMB.muscle * flesh * self.muscle,
            fat: LIMB.fat * flesh * self.fat,
        }
    }

    /// How much of what is told of single places falls on a cut: at each all
    /// of its own and none of the next.
    fn there(&self, k: f32) -> f32 {
        let at = Site::ALONG;
        let more = |n: usize| self.more[at[n].1 as usize];
        let n = at.partition_point(|a| a.0 <= k);
        let own = match n {
            0 => more(0) * smooth(1.0, 5.5, k),
            5 => more(4) * smooth(20.0, 17.0, k),
            n => {
                let t = smooth(at[n - 1].0, at[n].0, k);
                more(n - 1) * (1.0 - t) + more(n) * t
            }
        };
        1.0 + STEP * own
    }

    /// How thick the spine is at a cut, against the common one: aside, to
    /// the back and to the belly.
    pub(super) fn trunk(&self, k: f32, layer: Layer) -> Vec3 {
        let by = self.along(k).upto(layer).sqrt();
        // A back is bone under skin, and a belly is not.
        let waist = smooth(7.5, 10.0, k) * smooth(13.0, 11.0, k);
        let own = self.there(k);
        Vec3::new(
            by * own,
            (1.0 + 0.45 * (by - 1.0)) * (1.0 + 0.5 * (own - 1.0)),
            by.powf(1.0 + 0.60 * waist) * own,
        )
    }

    /// How thick a limb is that is so thick in the common one. `site` is the
    /// place it is of; none for what no measure reaches.
    pub(super) fn limb(&self, half: f32, site: Option<Site>, layer: Layer) -> f32 {
        let own = site.map_or(0.0, |s| self.more[s as usize]) * smooth(0.045, 0.125, half);
        half * self.within(half).upto(layer).sqrt() * (1.0 + STEP * own)
    }

    /// How much thicker than the common one's a limb is, or the neck: what
    /// its clothes must be cut wider by.
    pub(super) fn room(&self, half: f32, site: Site) -> f32 {
        let now = match site {
            Site::Neck => half * self.trunk(17.0, Layer::Fat).x,
            _ => self.limb(half, Some(site), Layer::Fat),
        };
        (now - half).max(0.0)
    }

    /// How far its ribs show, from 0 to 1: as far as nothing covers them.
    pub(super) fn ribs(&self) -> f32 {
        let c = self.along(13.0);
        smooth(0.62, 0.20, (c.muscle + c.fat) / (1.0 - c.frame))
    }

    /// How much further out than common the shoulders carry the arms.
    pub(super) fn wider(&self) -> f32 {
        0.26 * (self.along(13.0).upto(Layer::Fat).sqrt() - 1.0)
    }

    /// How deep the flesh is that can sway, where the common one is so
    /// thick: its fat, and of its muscle what hangs loose.
    pub(super) fn loose(&self, c: Loose) -> f32 {
        let (half, cut) = match c {
            Loose::Trunk(k, half) => (half * self.trunk(k, Layer::Fat).z, self.along(k)),
            Loose::Limb(half) => (self.limb(half, None, Layer::Fat), self.within(half)),
        };
        let all = cut.upto(Layer::Fat);
        half * (1.0 - ((cut.frame + 0.62 * cut.muscle) / all).sqrt())
    }
}

/// A place whose flesh sways: a cut of the spine or a limb, and how thick
/// that is in the common one.
#[derive(Clone, Copy, Debug)]
pub(super) enum Loose {
    Trunk(f32, f32),
    Limb(f32),
}

impl Cut {
    fn upto(self, layer: Layer) -> f32 {
        match layer {
            Layer::Bone => self.frame,
            Layer::Muscle => self.frame + self.muscle,
            Layer::Fat => self.frame + self.muscle + self.fat,
        }
    }
}

/// Round a cut that is as far across each way.
fn round(a: f32, b: f32) -> f32 {
    let h = ((a - b) / (a + b)).powi(2);
    PI * (a + b) * (1.0 + 3.0 * h / (10.0 + (4.0 - 3.0 * h).sqrt()))
}

/// The length of a tape drawn tight round some places.
fn tape(mut p: Vec<Vec2>) -> f32 {
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let half = |it: &mut dyn Iterator<Item = Vec2>| {
        let mut on: Vec<Vec2> = Vec::new();
        for q in it {
            while let [.., a, b] = on[..] {
                if (b - a).perp_dot(q - a) > 0.0 {
                    break;
                }
                on.pop();
            }
            on.push(q);
        }
        on.windows(2).map(|w| w[0].distance(w[1])).sum::<f32>()
    };
    half(&mut p.iter().copied()) + half(&mut p.iter().rev().copied())
}

impl Upright {
    /// Its girths and its weight.
    pub fn figures(&self) -> Figures {
        let stuff = Stuff::of(self);
        let spine = self.spine();
        let tall = 1.0 + 0.075 * self.tall;
        let trunk = |k: f32| {
            let n = (k as usize).min(spine.len() - 2);
            let (a, b, t) = (&spine[n], &spine[n + 1], k - n as f32);
            let mix = |a: f32, b: f32| a + (b - a) * t;
            Vec2::new(mix(a.3, b.3), 0.5 * (mix(a.4, b.4) + mix(a.5, b.5)))
        };
        let thigh = stuff.limb(LEG_PLACES[3].3, Some(Site::Thigh), Layer::Fat);
        // Round the hips go the thighs with it.
        let hips = {
            let half = trunk(8.0);
            let leg = stuff.limb(LEG_PLACES[2].3, Some(Site::Hips), Layer::Fat);
            let ring = (0..48).map(|n| Vec2::from_angle(n as f32 / 48.0 * TAU));
            let all = ring.flat_map(|r| {
                let z = Vec2::X * LEG_PLACES[2].2;
                // The thighs stand a little before the middle.
                let at = z + Vec2::Y * 0.09;
                [r * half, r * leg + at, r * leg + at - 2.0 * z]
            });
            tape(all.collect())
        };
        let girths = Site::ALL.map(|site| {
            let long = match site {
                Site::Hips => hips,
                Site::Arm => TAU * stuff.limb(ARM, Some(site), Layer::Fat),
                Site::Thigh => TAU * thigh,
                _ => {
                    let at = Site::ALONG.iter().find(|a| a.1 == site).expect("a cut");
                    let half = trunk(at.0);
                    round(half.x, half.y)
                }
            };
            100.0 * tall * long
        });
        // Every stretch is as heavy as what is in it.
        let mut kilos = [0.0f32; 3];
        let mut stretch = |cut: Cut, area: f32, long: f32, frame: f32| {
            let all = cut.upto(Layer::Fat);
            let volume = area * long / all * tall.powi(3);
            kilos[0] += volume * cut.frame * frame;
            kilos[1] += volume * cut.muscle * HEAVY[3];
            kilos[2] += volume * cut.fat * HEAVY[4];
        };
        let way = lengths(&spine);
        for k in 1..spine.len() {
            let mid = trunk(k as f32 - 0.5);
            let hollow = smooth(7.0, 9.0, k as f32) * smooth(18.0, 16.0, k as f32);
            let frame = HEAVY[1] + (HEAVY[2] - HEAVY[1]) * hollow;
            stretch(
                stuff.along(k as f32 - 0.5),
                PI * mid.x * mid.y,
                way[k] - way[k - 1],
                frame,
            );
        }
        let mut limb = |places: &[(Vec3, f32)], site: Site| {
            for w in places.windows(2) {
                let half = 0.5 * (w[0].1 + w[1].1);
                let thick = stuff.limb(half, Some(site), Layer::Fat);
                let long = w[0].0.distance(w[1].0);
                for _ in 0..2 {
                    stretch(stuff.within(half), PI * thick * thick, long, HEAVY[0]);
                }
            }
        };
        // What of a limb lies in the trunk is counted there.
        limb(
            &LEG_PLACES[3..].iter().map(place).collect::<Vec<_>>(),
            Site::Thigh,
        );
        limb(&ARM_LONG.map(|(y, h)| (Vec3::Y * y, h)), Site::Arm);
        let top = spine.iter().map(|r| r.1 + r.4).fold(0.0, f32::max);
        Figures {
            girths,
            frame: kilos[0],
            muscle: kilos[1],
            fat: kilos[2],
            tall: 100.0 * tall * top,
        }
    }

    /// The same one with some of its girths as told, in centimetres. What is
    /// not told stays as it was, but for what lies under the same tape.
    pub fn measured(mut self, told: &[(Site, f32)]) -> Self {
        // One may lie in another's tape, so it goes round a few times.
        for _ in 0..12 {
            for (site, long) in told {
                let k = *site as usize;
                let now = self.figures().girths[k];
                let mut off = self;
                off.flesh.more[k] += 0.01;
                let by = (off.figures().girths[k] - now) / 0.01;
                self.flesh.more[k] += ((long - now) / by.max(1.0)).clamp(-1.0, 1.0);
                self.flesh.more[k] = self.flesh.more[k].clamp(-3.0, 4.0);
            }
        }
        self
    }
}

fn place((x, y, z, half): &(f32, f32, f32, f32)) -> (Vec3, f32) {
    (Vec3::new(*x, *y, *z), *half)
}

/// The thick of the upper arm, and an arm laid out: how far down, how thick.
const ARM: f32 = 0.112;
const ARM_LONG: [(f32, f32); 9] = [
    (0.00, 0.144),
    (0.14, 0.112),
    (0.27, 0.092),
    (0.40, 0.072),
    (0.45, 0.074),
    (0.55, 0.086),
    (0.62, 0.082),
    (0.74, 0.060),
    (0.95, 0.040),
];

/// The spine of one layer of it.
pub(super) fn layered(spine: &[Rib], stuff: &Stuff, layer: Layer) -> Vec<Rib> {
    let of = |(k, r): (usize, &Rib)| {
        let by = stuff.trunk(k as f32, layer) / stuff.trunk(k as f32, Layer::Fat);
        (r.0, r.1, r.2, r.3 * by.x, r.4 * by.y, r.5 * by.z, r.6)
    };
    spine.iter().enumerate().map(of).collect()
}

impl Beast {
    /// The places of a limb with the flesh it has, up to a layer.
    pub(super) fn fleshed(
        stuff: &Stuff,
        places: &[(Vec3, f32)],
        layer: Layer,
        site: impl Fn(usize) -> Site,
    ) -> Vec<(Vec3, f32)> {
        let of =
            |(n, (at, half)): (usize, &(Vec3, f32))| (*at, stuff.limb(*half, Some(site(n)), layer));
        places.iter().enumerate().map(of).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> [Upright; 4] {
        [
            (Race::Umber, false),
            (Race::Umber, true),
            (Race::Slate, false),
            (Race::Slate, true),
        ]
        .map(|(race, female)| Upright::new(race, female))
    }

    /// Each layer lies within the next, however much there is of it.
    #[test]
    fn layers_lie_in_each_other() {
        for kind in all() {
            for (muscle, fat) in [(0.0, 0.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let flesh = Flesh {
                    muscle,
                    fat,
                    ..Flesh::default()
                };
                let stuff = Stuff::of(&Upright { flesh, ..kind });
                for k in 0..31 {
                    let at = |l| stuff.trunk(k as f32, l);
                    assert!(at(Layer::Bone).cmple(at(Layer::Muscle)).all());
                    assert!(at(Layer::Muscle).cmple(at(Layer::Fat)).all());
                }
            }
        }
    }

    /// Asked for a girth it has that girth, and the others that were told.
    #[test]
    fn a_girth_can_be_asked_for() {
        for kind in all() {
            let was = kind.figures().girths;
            let waist = Site::Waist as usize;
            let hips = Site::Hips as usize;
            let told = [
                (Site::Waist, was[waist] * 1.12),
                (Site::Hips, was[hips] * 1.05),
            ];
            let now = kind.measured(&told).figures().girths;
            for (site, long) in told {
                assert!((now[site as usize] - long).abs() < 0.2, "{site:?}: {now:?}");
            }
            for site in [Site::Neck, Site::Arm, Site::Thigh, Site::Chest] {
                let k = site as usize;
                assert!((now[k] - was[k]).abs() < 0.5, "{site:?}");
            }
        }
    }

    /// More of anything weighs more, and the women more than the men.
    #[test]
    fn it_weighs_what_is_in_it() {
        for kind in all() {
            let f = kind.figures();
            println!(
                "{:?} {}: {f:.1?} = {:.0}",
                kind.race,
                kind.female,
                f.weight()
            );
            for flesh in [
                Flesh {
                    muscle: 1.0,
                    ..Flesh::default()
                },
                Flesh {
                    fat: 1.0,
                    ..Flesh::default()
                },
            ] {
                assert!(Upright { flesh, ..kind }.figures().weight() > f.weight() + 5.0);
            }
        }
        let [him, her, thin, wiry] = all().map(|k| k.figures().weight());
        assert!(her > him && him > wiry && wiry > thin);
    }
}
