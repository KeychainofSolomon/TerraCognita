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
///
/// It sinks as all does that falls through air: by the root of the pull.
pub fn aloft(days: f64, raining: f64, pull: crate::gravity::Pull) -> f64 {
    let lasts = 1.0 / (pull.falls(1.0) + 23.0 * raining.clamp(0.0, 1.0));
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

/// The past moments at which the weather is asked what fell: how many
/// hours ago, and how many hours each stands for. Close together for the
/// last hours, ever wider back to a month.
pub const PAST: [(f64, f64); 16] = [
    (0.25, 0.5),
    (0.75, 0.5),
    (1.5, 1.0),
    (2.5, 1.0),
    (4.0, 2.0),
    (6.0, 2.0),
    (9.0, 4.0),
    (13.0, 4.0),
    (20.0, 10.0),
    (30.0, 10.0),
    (48.0, 26.0),
    (72.0, 22.0),
    (120.0, 74.0),
    (200.0, 86.0),
    (330.0, 174.0),
    (550.0, 266.0),
];

/// The map of what has fallen holds four answers to one question: of all
/// that fell, how much would be left now if it went (dried, melted) in so
/// many hours? These are the four. For a place's own number of hours the
/// drawing code reads between them. `LASTS` in falling.wgsl.
pub const LASTS: [f64; 4] = [1.5, 6.0, 30.0, 300.0];

/// How much one past moment counts in each of the map's four answers: the
/// hours it stands for, less what would have gone since, as a share of how
/// long such a thing lasts. Rain without end gives about one in each.
pub fn past_share(ago: f64, stands_for: f64) -> [f64; 4] {
    LASTS.map(|lasts| stands_for * libm::exp(-ago / lasts) / lasts)
}

/// Hours of hard fall that are left at one place of all that fell on it, if
/// it goes in `lasts` hours. `fell` is how hard it fell at each of the past
/// moments, from 0 to 1. The map of what has fallen gives the same for the
/// whole world at once.
pub fn left(fell: &[f64; PAST.len()], lasts: f64) -> f64 {
    PAST.iter()
        .zip(fell)
        .map(|(&(ago, stands_for), fell)| stands_for * libm::exp(-ago / lasts) * fell)
        .sum()
}

/// In how many hours soil has drained to a third of what it held, and how
/// many hours of hard rain fill it. The top dries in hours; what has sunk in
/// takes days to leave, and that is what slopes slide on.
pub const DRAINS: f64 = 100.0;
pub const FILLS: f64 = 14.0;

/// How full of water soil is, from 0 to 1, after the rain of the past moments.
pub fn soaked(fell: &[f64; PAST.len()]) -> f64 {
    1.0 - libm::exp(-left(fell, DRAINS) / FILLS)
}

/// How many times as much water as on most days runs through a cave, after
/// the rain of the past moments: `fell` as above.
///
/// It takes its time to get there. In Covadura more than 150 mm in two hours
/// came through five to six hours later. After that it goes down again over
/// a day or so. Frozen, nothing runs; and what winter has laid up comes all
/// at once in spring: `air` is that of the season, `winter` the coldest of
/// the year, and `rising` tells whether the days grow warmer.
pub fn underground(fell: &[f64; PAST.len()], air: f64, winter: f64, rising: bool) -> f64 {
    /// Hours from the rain to the height of the flood.
    const LATE: f64 = 5.5;
    /// How many times as much runs in rain without end.
    const MOST: f64 = 70.0;
    let comes: f64 = PAST
        .iter()
        .zip(fell)
        .map(|(&(ago, stands_for), fell)| {
            stands_for * ago / (LATE * LATE) * libm::exp(-ago / LATE) * fell
        })
        .sum();
    let runs = ((air + 1.0) / 2.0).clamp(0.0, 1.0);
    let laid_up = ((-1.0 - winter) / 8.0).clamp(0.0, 1.0);
    let thaws = if rising {
        libm::exp(-((air - 3.5) / 2.5).powi(2))
    } else {
        0.0
    };
    0.3 + 0.7 * runs + MOST * comes * runs + 30.0 * laid_up * thaws
}

/// The numbers of `dries_in`: hours to dry at ten degrees in still air
/// under cloud; the degrees that halve it; the wind in m/s that halves it;
/// the share that full sun takes off. The drawing code has the same
/// (`DRIES` in falling.wgsl).
pub const DRIES: [f64; 4] = [12.0, 10.0, 4.0, 0.6];
/// The numbers of `melts_in`: hours to melt at one degree; hours that snow
/// lies in frost. `MELTS` in falling.wgsl.
pub const MELTS: [f64; 2] = [48.0, 960.0];
/// How far wind heaps snow, from 0, as it fell, to 1: swept off what stands
/// out and laid behind it. It lifts loose snow from some five metres a second
/// on, and in a storm none lies as it fell. `heaps` in falling.wgsl.
pub fn heaps(wind: f64) -> f64 {
    let t = ((wind - 4.0) / 9.0).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Hours of hard rain that wet the ground through, and hours of hard snow
/// that cover it. `SOAKS` in falling.wgsl.
pub const SOAKS: [f64; 2] = [0.5, 3.0];

/// In how many hours wet ground has dried to a third: sooner the warmer
/// (air holds about twice the vapour for every ten degrees), the windier
/// and the sunnier (`sun` from 0, night or overcast, to 1). In frost it
/// does not dry: it is ice.
pub fn dries_in(warmth: f64, wind: f64, sun: f64) -> f64 {
    if warmth <= 0.0 {
        return MELTS[1];
    }
    DRIES[0] * libm::pow(2.0, -(warmth - DRIES[1]) / DRIES[1]) / (1.0 + wind.max(0.0) / DRIES[2])
        * (1.0 - DRIES[3] * sun.clamp(0.0, 1.0))
}

/// In how many hours lying snow has shrunk to a third: the warmer the
/// sooner; in frost it lies for weeks, and only wind and dry air take it.
pub fn melts_in(warmth: f64) -> f64 {
    if warmth <= 0.0 {
        MELTS[1]
    } else {
        (MELTS[0] / warmth).min(MELTS[1])
    }
}

/// What has become of rain that fell, as shares that sum to one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wet {
    /// Still on the ground: wet earth, puddles.
    pub lying: f64,
    /// Dried: gone into the air, from where it can fall again.
    pub dried: f64,
    /// Soaked in: in the ground, for plants and springs.
    pub soaked: f64,
    /// Run off: gone to the streams.
    pub ran_off: f64,
}

/// What has become of rain so many hours after it fell on a place, at a
/// warmth in degrees and under a sun from 0 to 1. Three things take it and
/// compete: the air dries it; the ground takes it in, the more the less
/// steep it is and the more grows; and it runs off, the more the steeper,
/// and mostly at once.
pub fn wet(hours: f64, site: &Site, warmth: f64, sun: f64) -> Wet {
    let t = hours.max(0.0);
    let steep = site.steep.clamp(0.0, 1.0);
    let dried = t / dries_in(warmth, site.wind, sun);
    let soaked = if warmth <= 0.0 {
        0.0
    } else {
        t / 6.0 * (1.0 - 0.7 * steep) * (0.5 + 0.5 * site.growth.clamp(0.0, 1.0))
    };
    let ran_off = (0.2 + 1.3 * steep) * (1.0 - libm::exp(-t / 0.5));
    let all = dried + soaked + ran_off;
    let lying = libm::exp(-all);
    if all <= 0.0 {
        return Wet {
            lying: 1.0,
            dried: 0.0,
            soaked: 0.0,
            ran_off: 0.0,
        };
    }
    let gone = (1.0 - lying) / all;
    Wet {
        lying,
        dried: dried * gone,
        soaked: soaked * gone,
        ran_off: ran_off * gone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shower wets the top and not the soil; three days of hard rain fill
    /// it, and a week later most of that has left.
    #[test]
    fn soil_fills_and_drains_in_days() {
        let rain = |from: f64, to: f64| PAST.map(|(ago, _)| f64::from(ago >= from && ago <= to));
        let shower = rain(0.0, 1.0);
        assert!(left(&shower, 6.0) > SOAKS[0] && soaked(&shower) < 0.1);
        let (now, since) = (soaked(&rain(0.0, 72.0)), soaked(&rain(240.0, 340.0)));
        assert!(now > 0.9 && since < 0.6 * now, "{now} {since}");
    }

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
        assert_eq!(aloft(0.0, 0.0, crate::gravity::Pull::EARTH), 1.0);
        assert!((0.3..0.4).contains(&aloft(1.0, 0.0, crate::gravity::Pull::EARTH)));
        assert!(aloft(5.0, 0.0, crate::gravity::Pull::EARTH) < 0.01);
        assert!((0.3..0.4).contains(&aloft(1.0 / 24.0, 1.0, crate::gravity::Pull::EARTH)));
        assert!(
            aloft(0.5, 0.5, crate::gravity::Pull::EARTH)
                < aloft(0.5, 0.0, crate::gravity::Pull::EARTH)
        );
    }

    /// Wet ground dries in hours where it is warm, windy and sunny, and in
    /// days where it is cold, still and clouded; in frost not at all.
    #[test]
    fn wet_dries_for_a_cause() {
        assert_eq!(dries_in(10.0, 0.0, 0.0), 12.0);
        assert!((0.4..3.0).contains(&dries_in(25.0, 6.0, 1.0)));
        assert!(dries_in(3.0, 0.5, 0.0) > 15.0);
        assert!(dries_in(20.0, 0.0, 0.0) < dries_in(10.0, 0.0, 0.0));
        assert!(dries_in(10.0, 8.0, 0.0) < dries_in(10.0, 0.0, 0.0));
        assert!(dries_in(10.0, 0.0, 1.0) < dries_in(10.0, 0.0, 0.0));
        assert!(dries_in(-5.0, 10.0, 1.0) > 24.0 * 30.0);
    }

    /// Snow outlasts a month of frost and is gone in a day of thaw.
    #[test]
    fn snow_lies_till_it_thaws() {
        assert!(libm::exp(-30.0 * 24.0 / melts_in(-5.0)) > 0.45);
        assert!(libm::exp(-24.0 / melts_in(8.0)) < 0.03);
        assert!(melts_in(1.0) > melts_in(5.0));
    }

    /// Of rain that fell, nothing goes nowhere; steep ground sheds it and
    /// level, grown ground takes it in.
    #[test]
    fn rain_goes_somewhere() {
        for hours in [0.0, 0.2, 3.0, 40.0, 1000.0] {
            for steep in [0.0, 0.5, 1.0] {
                for warmth in [-10.0, 4.0, 25.0] {
                    let site = Site {
                        steep,
                        ..Site::default()
                    };
                    let w = wet(hours, &site, warmth, 0.5);
                    let sum = w.lying + w.dried + w.soaked + w.ran_off;
                    assert!((sum - 1.0).abs() < 1.0e-12, "{w:?}");
                    assert!(
                        w.lying >= 0.0 && w.dried >= 0.0 && w.soaked >= 0.0 && w.ran_off >= 0.0
                    );
                }
            }
        }
        let on = |steep: f64| {
            wet(
                48.0,
                &Site {
                    steep,
                    ..Site::default()
                },
                12.0,
                0.3,
            )
        };
        assert!(on(1.0).ran_off > 2.0 * on(0.0).ran_off);
        assert!(on(0.0).soaked > on(1.0).soaked);
        assert!(on(0.3).lying < 0.01);
    }

    /// The drawing code has the same numbers as this page.
    #[test]
    fn the_drawing_code_has_the_same_numbers() {
        let drawn = std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../render/src/falling.wgsl"
        ))
        .unwrap();
        let four = |name: &str, n: &[f64]| {
            let all: Vec<String> = n.iter().map(|x| format!("{x:?}")).collect();
            let line = format!("const {name} = vec{}f({});", n.len(), all.join(", "));
            assert!(drawn.contains(&line), "falling.wgsl lacks: {line}");
        };
        four("DRIES", &DRIES);
        four("MELTS", &MELTS);
        four("SOAKS", &SOAKS);
        four("LASTS", &LASTS);
        // The past moments join up without gap or overlap, back to a month.
        let mut edge = 0.0;
        for (ago, stands_for) in PAST {
            assert!((ago - 0.5 * stands_for - edge).abs() < 1.0e-9, "{ago}");
            edge = ago + 0.5 * stands_for;
        }
        assert!(edge > 24.0 * 28.0);
        // Rain without end: about one in each answer.
        for k in 0..4 {
            let all: f64 = PAST.iter().map(|&(ago, w)| past_share(ago, w)[k]).sum();
            assert!((0.85..1.1).contains(&all), "{k}: {all}");
        }
        // A shower three hours ago: mostly gone where it goes in an hour and
        // a half, mostly there where it goes in thirty.
        let shower = past_share(2.5, 1.0);
        assert!(
            shower[0] * LASTS[0] < 0.25 && shower[2] * LASTS[2] > 0.9,
            "{shower:?}"
        );
    }

    #[test]
    fn a_cave_floods_hours_after_the_rain_and_at_the_thaw() {
        // Two hours of hard rain, so many hours ago.
        let after = |hours: f64| {
            let fell = std::array::from_fn(|k| {
                let ago = PAST[k].0;
                f64::from(u8::from((hours..hours + 2.0).contains(&ago)))
            });
            underground(&fell, 12.0, 6.0, false)
        };
        assert!(after(5.0) > 2.0 * after(0.0).min(after(47.0)));
        assert!(after(40.0) < 3.0, "{}", after(40.0));
        let dry = [0.0; PAST.len()];
        // Winter holds it, spring lets it go, autumn has none to let go.
        assert!(underground(&dry, -9.0, -12.0, false) < 0.5);
        assert!(underground(&dry, 3.0, -12.0, true) > 20.0);
        assert!(underground(&dry, 3.0, -12.0, false) < 1.1);
        assert!(underground(&dry, 3.0, 2.0, true) < 1.1);
    }
}
