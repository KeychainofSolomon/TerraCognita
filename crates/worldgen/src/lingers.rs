//! What becomes of what falls.
//!
//! Nothing that the weather lays down simply goes. Each kind of stuff has a
//! ledger here: where it is, what takes it away, how fast, and where it
//! goes. The shares of a ledger always sum to one.
//!
//! The first is ash. What was read for it, and what is only reckoned, is in
//! `docs/research/what-lingers.md`. As everywhere, any moment can be asked
//! for without the ones before it.

/// What a place is like, for what lies on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    /// From 0 to 1: how much rain the climate brings in a year (as
    /// `biome::Climate::rain`).
    pub rain: f64,
    /// From 0 to 1: how hard it rains at this moment.
    pub raining: f64,
    /// From 0, level, to 1, steep.
    pub steep: f64,
    /// From 0 to 1: how thickly plants grow here.
    pub growth: f64,
    /// The usual wind along the ground, in m/s.
    pub wind: f64,
}

impl Default for Site {
    /// Middling ground: some rain, a gentle slope, some growth, a breeze.
    fn default() -> Self {
        Self {
            rain: 0.5,
            raining: 0.0,
            steep: 0.2,
            growth: 0.5,
            wind: 5.0,
        }
    }
}

/// The share of fine ash that is still in the air so many days after
/// nothing more is sent up. Grains clump and fall together: without rain a
/// third is left after a day. Rain washes it out: under full rain a third
/// is left after an hour. What leaves the air comes to lie.
pub fn aloft(days: f64, raining: f64) -> f64 {
    let lasts = 1.0 / (1.0 + 23.0 * raining.clamp(0.0, 1.0));
    libm::exp(-days.max(0.0) / lasts)
}

/// What has become of ash that came to lie, as shares that sum to one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lying {
    /// Still on the ground, loose and to be seen.
    pub loose: f64,
    /// Washed off by rain: gone to the streams, and by them to the lowland
    /// and the sea.
    pub washed: f64,
    /// Blown off by wind: gone downwind.
    pub blown: f64,
    /// Grown through by plants and taken into the soil: a layer in the
    /// ground, which stays.
    pub kept: f64,
}

/// What has become of ash so many years after it came to lie on a place.
///
/// Three things take it, and what one has taken the others cannot. Rain
/// washes it off, the more the wetter and the steeper, and mostly at first:
/// fresh ash sheds water, rills are cut at once, and after some six years
/// little more goes. Wind lifts it from dry, bare ground until it has
/// crusted. Plants grow through it and the soil takes it in, and that does
/// not stop: so in the end none is loose, and on bare, dry, level, windless
/// ground it lies for ages.
pub fn lying(years: f64, site: &Site) -> Lying {
    let t = years.max(0.0);
    let (rain, steep, growth) = (
        site.rain.clamp(0.0, 1.0),
        site.steep.clamp(0.0, 1.0),
        site.growth.clamp(0.0, 1.0),
    );
    // How much each has taken by now, were it alone.
    let washed = 0.31 * rain * (0.3 + 0.7 * steep) * 2.0 * (1.0 - libm::exp(-t / 2.0));
    let gusts = (site.wind.max(0.0) / 8.0).min(3.0);
    let blown = 0.3 * (1.0 - rain) * (1.0 - growth) * gusts * gusts * (1.0 - libm::exp(-t));
    let kept = 0.5 * growth * t;
    let all = washed + blown + kept;
    let loose = libm::exp(-all);
    if all <= 0.0 {
        return Lying {
            loose: 1.0,
            washed: 0.0,
            blown: 0.0,
            kept: 0.0,
        };
    }
    let gone = (1.0 - loose) / all;
    Lying {
        loose,
        washed: washed * gone,
        blown: blown * gone,
        kept: kept * gone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nothing goes nowhere: at every age and on every kind of ground the
    /// shares sum to one, and none is below nought.
    #[test]
    fn the_shares_sum_to_one() {
        for years in [0.0, 0.01, 0.5, 3.0, 20.0, 1.0e4] {
            for rain in [0.0, 0.3, 1.0] {
                for steep in [0.0, 1.0] {
                    for growth in [0.0, 0.5, 1.0] {
                        for wind in [0.0, 6.0, 30.0] {
                            let site = Site {
                                rain,
                                raining: 0.0,
                                steep,
                                growth,
                                wind,
                            };
                            let l = lying(years, &site);
                            let sum = l.loose + l.washed + l.blown + l.kept;
                            assert!((sum - 1.0).abs() < 1.0e-12, "{site:?} at {years}: {l:?}");
                            for share in [l.loose, l.washed, l.blown, l.kept] {
                                assert!(share >= 0.0, "{site:?} at {years}: {l:?}");
                            }
                        }
                    }
                }
            }
        }
    }

    /// As it was measured: on wet, steep ground some 45 parts in 100 are
    /// washed off in six years, most of it early, and little after.
    #[test]
    fn rain_washes_most_at_first() {
        let site = Site {
            rain: 1.0,
            raining: 0.0,
            steep: 1.0,
            growth: 0.0,
            wind: 0.0,
        };
        let (one, six, thirty) = (lying(1.0, &site), lying(6.0, &site), lying(30.0, &site));
        assert!((0.40..0.50).contains(&six.washed), "{six:?}");
        assert!(one.washed > 0.4 * six.washed, "{one:?} {six:?}");
        assert!(thirty.washed < six.washed + 0.03, "{thirty:?}");
    }

    /// Each thing takes more where there is more of it; and under plants
    /// all of it is a layer in the end.
    #[test]
    fn each_cause_takes_its_own() {
        let base = Site::default();
        let at = |site: Site| lying(3.0, &site);
        assert!(at(Site { steep: 1.0, ..base }).washed > at(Site { steep: 0.0, ..base }).washed);
        assert!(at(Site { rain: 1.0, ..base }).washed > at(Site { rain: 0.1, ..base }).washed);
        assert!(at(Site { wind: 20.0, ..base }).blown > at(Site { wind: 2.0, ..base }).blown);
        assert!(
            at(Site {
                growth: 0.0,
                ..base
            })
            .blown
                > at(Site {
                    growth: 0.9,
                    ..base
                })
                .blown
        );
        let late = lying(
            60.0,
            &Site {
                growth: 1.0,
                ..base
            },
        );
        assert!(late.loose < 1.0e-6 && late.kept > 0.5, "{late:?}");
        // Bare, dry, level and still: it lies.
        let desert = Site {
            rain: 0.0,
            raining: 0.0,
            steep: 0.0,
            growth: 0.0,
            wind: 0.0,
        };
        assert_eq!(lying(1000.0, &desert).loose, 1.0);
    }

    /// Ash leaves the air in days, and in hours under rain.
    #[test]
    fn ash_leaves_the_air() {
        assert_eq!(aloft(0.0, 0.0), 1.0);
        assert!((0.3..0.4).contains(&aloft(1.0, 0.0)));
        assert!(aloft(5.0, 0.0) < 0.01);
        assert!((0.3..0.4).contains(&aloft(1.0 / 24.0, 1.0)));
        assert!(aloft(0.5, 0.5) < aloft(0.5, 0.0));
    }
}
