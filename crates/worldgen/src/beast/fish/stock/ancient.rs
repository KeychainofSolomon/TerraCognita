//! Ten that died out: from the Cambrian, some 510 million years ago, to the end
//! of the Cretaceous. Their forms were taken from fossils and from what others
//! have made of these; their colours, hours and depths are guesses.

use super::super::super::nature::Hours;
use super::{PLAIN, body, coat, fin, ink, tail};
use crate::beast::fish::{Coat, Eye, Fin, Genes, Jaw, Rare, Way};

/// A spiral of teeth in its lower jaw and nothing in the upper. Only that is
/// known of it; its body is that of its nearest kin.
pub(super) fn helicoprion() -> Genes {
    let mut g = body(
        4.8,
        [
            0.026, 0.038, 0.05, 0.062, 0.076, 0.084, 0.08, 0.068, 0.052, 0.036, 0.024, 0.016,
        ],
        [
            0.016, 0.06, 0.08, 0.086, 0.085, 0.084, 0.08, 0.068, 0.05, 0.034, 0.022, 0.015,
        ],
        [
            0.02, 0.036, 0.049, 0.058, 0.066, 0.07, 0.067, 0.056, 0.041, 0.027, 0.019, 0.014,
        ],
    );
    g.trunk.nose = 0.012;
    g.jaw = Jaw {
        long: 0.125,
        line: -0.22,
        lips: 0.004,
        whorl: 0.064,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.085,
        high: 0.3,
        half: 0.0125,
        iris: ink(120, 150, 170),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.235,
        [1.0, 0.74, 0.42, 0.3, 0.44, 0.78, 0.96],
        0.86,
        (ink(44, 42, 50), ink(74, 72, 84)),
    );
    g.fins[0] = Some(fin(
        0.26,
        0.375,
        0.15,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.45, 1.1],
        (ink(46, 44, 52), ink(92, 88, 98)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.13,
        ..fin(
            0.225,
            0.31,
            0.19,
            [1.0, 0.8, 0.58, 0.38, 0.22],
            [0.55, 1.25],
            (ink(46, 44, 52), ink(92, 88, 98)),
        )
    });
    g.coat = Coat {
        down: 0.1,
        up: -0.35,
        masked: 0.25,
        spots: ink(206, 210, 220),
        spot: 0.0085,
        strewn: 64.0,
        reach: 0.12,
        gloss: 0.5,
        ..coat(
            ink(52, 46, 56),
            ink(120, 122, 138),
            ink(206, 212, 222),
            ink(74, 68, 80),
        )
    };
    g.rare = Rare {
        bill: 0.07,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.8,
        loose: 0.14,
        sinks: 0.012,
        day: [0.0, 200.0],
        night: [0.0, 150.0],
        hunts: 0.8,
        shy: 0.1,
        hours: Hours::Cathemeral,
        ..super::EASY
    };
    g
}

/// A board set with teeth on its back, and more of them on its brow. What for,
/// nobody knows; only the males have it.
pub(super) fn stethacanthus() -> Genes {
    let mut g = body(
        1.15,
        [
            0.022, 0.05, 0.068, 0.08, 0.09, 0.095, 0.09, 0.078, 0.06, 0.042, 0.028, 0.02,
        ],
        [
            0.026, 0.052, 0.07, 0.082, 0.09, 0.092, 0.088, 0.076, 0.058, 0.04, 0.026, 0.018,
        ],
        [
            0.024, 0.046, 0.06, 0.07, 0.076, 0.078, 0.073, 0.061, 0.046, 0.031, 0.021, 0.015,
        ],
    );
    g.jaw = Jaw {
        long: 0.085,
        line: -0.3,
        teeth: 0.01,
        many: 13.0,
        front: 0.3,
        lips: 0.006,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.062,
        high: 0.33,
        half: 0.015,
        iris: ink(216, 120, 40),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.3,
        [1.0, 0.7, 0.38, 0.26, 0.36, 0.66, 0.92],
        1.02,
        (ink(70, 48, 64), ink(150, 120, 96)),
    );
    g.fins[1] = Some(fin(
        0.7,
        0.8,
        0.12,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.45, 1.05],
        (ink(64, 44, 60), ink(120, 92, 96)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.12,
        ..fin(
            0.235,
            0.32,
            0.23,
            [1.0, 0.86, 0.62, 0.42, 0.28],
            [0.5, 1.25],
            (ink(64, 44, 60), ink(120, 92, 96)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.66,
            0.72,
            0.09,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.6, 1.25],
            (ink(64, 44, 60), ink(120, 92, 96)),
        )
    });
    g.coat = Coat {
        down: 0.15,
        up: -0.3,
        masked: 0.35,
        spots: ink(84, 58, 62),
        spot: 0.016,
        strewn: 44.0,
        reach: 0.1,
        gloss: 0.3,
        ..coat(
            ink(104, 82, 96),
            ink(150, 128, 140),
            ink(226, 198, 204),
            ink(116, 84, 88),
        )
    };
    g.rare = Rare {
        anvil: 0.105,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.9,
        loose: 0.2,
        sinks: 0.012,
        shoals: 3.0,
        day: [5.0, 90.0],
        night: [2.0, 60.0],
        floor: 0.5,
        hunts: 0.7,
        shy: 0.3,
        hours: Hours::Crepuscular,
        ..super::EASY
    };
    g
}

/// A tarpon grown to a monster, with an underjaw like a bulldog. One was found
/// with a fish of two metres inside it.
pub(super) fn xiphactinus() -> Genes {
    let mut g = body(
        4.1,
        [
            0.026, 0.056, 0.076, 0.088, 0.098, 0.102, 0.098, 0.086, 0.066, 0.044, 0.028, 0.02,
        ],
        [
            0.034, 0.066, 0.088, 0.1, 0.108, 0.11, 0.104, 0.088, 0.064, 0.042, 0.026, 0.018,
        ],
        [
            0.02, 0.036, 0.046, 0.053, 0.058, 0.06, 0.057, 0.049, 0.037, 0.025, 0.016, 0.011,
        ],
    );
    g.jaw = Jaw {
        long: 0.11,
        line: 0.34,
        teeth: 0.017,
        many: 14.0,
        front: 1.3,
        lips: 0.004,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.08,
        high: 0.33,
        half: 0.015,
        iris: ink(210, 180, 90),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.225,
        [1.0, 0.72, 0.42, 0.26, 0.42, 0.74, 1.0],
        0.8,
        (ink(50, 56, 70), ink(96, 104, 120)),
    );
    g.fins[0] = Some(fin(
        0.735,
        0.785,
        0.1,
        [1.0, 0.8, 0.6, 0.42, 0.3],
        [0.35, 0.85],
        (ink(52, 58, 72), ink(110, 118, 132)),
    ));
    g.fins[3] = Some(fin(
        0.745,
        0.83,
        0.125,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.35, 1.0],
        (ink(52, 58, 72), ink(110, 118, 132)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.1,
        ..fin(
            0.205,
            0.25,
            0.2,
            [1.0, 0.86, 0.64, 0.4, 0.22],
            [0.75, 1.35],
            (ink(52, 58, 72), ink(110, 118, 132)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.05,
        ..fin(
            0.555,
            0.59,
            0.08,
            [1.0, 0.72, 0.5, 0.34, 0.24],
            [0.55, 1.15],
            (ink(52, 58, 72), ink(110, 118, 132)),
        )
    });
    g.coat = Coat {
        down: 0.25,
        up: -0.35,
        masked: 0.45,
        scales: 0.016,
        gloss: 0.9,
        ..coat(
            ink(48, 58, 78),
            ink(136, 148, 160),
            ink(222, 226, 224),
            ink(92, 96, 104),
        )
    };
    g.way = Way {
        waves: 0.75,
        loose: 0.12,
        day: [0.0, 120.0],
        night: [0.0, 100.0],
        hunts: 1.0,
        shy: 0.05,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// No fish but a lizard, that went back into the sea. It takes with its long
/// jaws whatever is there, and swims with its tail.
pub(super) fn tylosaurus() -> Genes {
    let mut g = body(
        7.6,
        [
            0.01, 0.022, 0.032, 0.04, 0.048, 0.056, 0.06, 0.054, 0.04, 0.03, 0.023, 0.017,
        ],
        [
            0.012, 0.024, 0.034, 0.042, 0.05, 0.058, 0.06, 0.053, 0.038, 0.027, 0.02, 0.015,
        ],
        [
            0.014, 0.026, 0.036, 0.042, 0.046, 0.052, 0.054, 0.047, 0.032, 0.021, 0.014, 0.01,
        ],
    );
    g.jaw = Jaw {
        long: 0.135,
        line: -0.04,
        teeth: 0.007,
        many: 24.0,
        front: 0.2,
        lips: 0.002,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.098,
        high: 0.33,
        half: 0.0068,
        iris: ink(200, 170, 60),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.17,
        [0.62, 0.46, 0.26, 0.2, 0.34, 0.72, 1.0],
        0.7,
        (ink(48, 56, 56), ink(92, 100, 84)),
    );
    g.fins[5] = Some(Fin {
        high: 0.1,
        ..fin(
            0.225,
            0.275,
            0.115,
            [0.8, 1.0, 0.96, 0.8, 0.55],
            [0.65, 1.15],
            (ink(44, 52, 54), ink(78, 88, 84)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.09,
        ..fin(
            0.51,
            0.55,
            0.09,
            [0.8, 1.0, 0.96, 0.8, 0.55],
            [0.7, 1.2],
            (ink(44, 52, 54), ink(78, 88, 84)),
        )
    });
    g.coat = Coat {
        down: 0.1,
        up: -0.4,
        masked: 0.3,
        scales: 0.006,
        spots: ink(52, 58, 54),
        spot: 0.0085,
        strewn: 70.0,
        reach: -0.2,
        gloss: 0.35,
        ..coat(
            ink(62, 72, 72),
            ink(116, 126, 116),
            ink(206, 206, 172),
            ink(74, 82, 78),
        )
    };
    g.way = Way {
        waves: 1.05,
        loose: 0.2,
        day: [0.0, 150.0],
        night: [0.0, 120.0],
        hunts: 1.0,
        shy: 0.0,
        hours: Hours::Cathemeral,
        ..super::EASY
    };
    g
}

/// The largest eyes for its size that anything ever had: 23 centimetres across
/// on four metres. It is a lizard too, in the shape of a tunny.
pub(super) fn ophthalmosaurus() -> Genes {
    let mut g = body(
        3.3,
        [
            0.005, 0.01, 0.016, 0.05, 0.094, 0.12, 0.124, 0.108, 0.079, 0.05, 0.028, 0.016,
        ],
        [
            0.006, 0.011, 0.018, 0.048, 0.09, 0.116, 0.122, 0.106, 0.077, 0.048, 0.027, 0.016,
        ],
        [
            0.006, 0.01, 0.014, 0.044, 0.082, 0.104, 0.107, 0.091, 0.063, 0.038, 0.021, 0.013,
        ],
    );
    g.jaw = Jaw {
        long: 0.135,
        line: -0.1,
        lips: 0.0025,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.15,
        high: 0.295,
        half: 0.033,
        iris: ink(150, 120, 70),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.23,
        [1.0, 0.66, 0.34, 0.2, 0.34, 0.64, 0.94],
        1.02,
        (ink(28, 32, 40), ink(58, 64, 76)),
    );
    g.fins[0] = Some(fin(
        0.47,
        0.575,
        0.11,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.45, 1.0],
        (ink(30, 34, 42), ink(62, 68, 80)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.14,
        ..fin(
            0.27,
            0.35,
            0.18,
            [0.85, 1.0, 0.96, 0.78, 0.5],
            [0.55, 1.15],
            (ink(30, 34, 42), ink(62, 68, 80)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.1,
        ..fin(
            0.735,
            0.765,
            0.065,
            [0.85, 1.0, 0.9, 0.7, 0.5],
            [0.7, 1.2],
            (ink(30, 34, 42), ink(62, 68, 80)),
        )
    });
    g.coat = Coat {
        down: 0.05,
        up: -0.35,
        masked: 0.4,
        gloss: 0.7,
        ..coat(
            ink(38, 42, 54),
            ink(82, 90, 106),
            ink(206, 208, 210),
            ink(44, 48, 60),
        )
    };
    g.way = Way {
        waves: 0.6,
        loose: 0.07,
        shoals: 3.0,
        day: [150.0, 600.0],
        night: [20.0, 200.0],
        hunts: 0.9,
        shy: 0.2,
        hours: Hours::Cathemeral,
        ..super::EASY
    };
    g
}

/// Seven metres of neck with 72 bones in it, that hardly bent; behind it a
/// body that flies through the water on four wings.
pub(super) fn elasmosaurus() -> Genes {
    let mut g = body(
        8.2,
        [
            0.006, 0.013, 0.0165, 0.0145, 0.015, 0.017, 0.0225, 0.036, 0.06, 0.071, 0.05, 0.015,
        ],
        [
            0.006, 0.013, 0.016, 0.014, 0.015, 0.018, 0.025, 0.042, 0.066, 0.076, 0.052, 0.015,
        ],
        [
            0.007, 0.014, 0.0165, 0.0125, 0.0125, 0.015, 0.0215, 0.042, 0.074, 0.086, 0.055, 0.013,
        ],
    );
    g.jaw = Jaw {
        long: 0.046,
        line: 0.0,
        teeth: 0.0066,
        many: 12.0,
        front: 0.4,
        lips: 0.001,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.034,
        high: 0.345,
        half: 0.004,
        iris: ink(220, 180, 50),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.085,
        [0.6, 0.8, 1.0, 1.0, 1.0, 0.8, 0.6],
        0.26,
        (ink(64, 68, 66), ink(96, 98, 88)),
    );
    g.fins[5] = Some(Fin {
        high: 0.17,
        ..fin(
            0.64,
            0.7,
            0.175,
            [0.7, 1.0, 0.98, 0.8, 0.5],
            [0.35, 1.0],
            (ink(70, 74, 72), ink(110, 112, 96)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.17,
        ..fin(
            0.85,
            0.895,
            0.16,
            [0.7, 1.0, 0.98, 0.8, 0.5],
            [0.45, 1.1],
            (ink(70, 74, 72), ink(110, 112, 96)),
        )
    });
    g.coat = Coat {
        down: 0.15,
        up: -0.35,
        masked: 0.4,
        line: ink(196, 178, 70),
        lined: 0.8,
        gloss: 0.4,
        ..coat(
            ink(74, 80, 80),
            ink(120, 124, 108),
            ink(214, 208, 166),
            ink(92, 92, 66),
        )
    };
    g.way = Way {
        waves: 0.35,
        loose: 0.03,
        flaps: 0.92,
        day: [0.0, 150.0],
        night: [0.0, 120.0],
        hunts: 0.7,
        shy: 0.2,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// Something like a squid in a shell like a lance, over five metres long. It
/// lay in wait at the bottom, and swam as squids do, hind end first.
pub(super) fn endoceras() -> Genes {
    let mut g = body(
        4.4,
        [
            0.034, 0.046, 0.052, 0.053, 0.051, 0.047, 0.041, 0.034, 0.026, 0.018, 0.01, 0.003,
        ],
        [
            0.034, 0.046, 0.052, 0.053, 0.051, 0.047, 0.041, 0.034, 0.026, 0.018, 0.01, 0.003,
        ],
        [
            0.034, 0.045, 0.05, 0.052, 0.05, 0.046, 0.04, 0.033, 0.025, 0.017, 0.01, 0.003,
        ],
    );
    g.jaw = Jaw { ..PLAIN };
    g.eye = Eye {
        at: 0.085,
        high: 0.285,
        half: 0.0155,
        iris: ink(226, 196, 96),
        stalk: 0.0,
        both: 0.0,
    };
    g.coat = Coat {
        down: 0.3,
        up: -0.5,
        masked: 0.75,
        spots: ink(92, 44, 24),
        spot: 0.004,
        gloss: 0.45,
        ..coat(
            ink(150, 84, 42),
            ink(206, 164, 112),
            ink(226, 206, 170),
            ink(132, 70, 48),
        )
    };
    g.rare = Rare {
        arms: 0.17,
        shell: 1.0,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.6,
        loose: 0.0,
        jets: 0.62,
        sinks: 0.008,
        day: [60.0, 300.0],
        night: [40.0, 220.0],
        floor: 0.4,
        hunts: 0.8,
        shy: 0.1,
        hours: Hours::Cathemeral,
        ..super::EASY
    };
    g
}

/// The terror of the first seas, and hardly longer than a forearm. It rows with
/// eleven pairs of lobes and rolls its prey in with two spined limbs.
pub(super) fn anomalocaris() -> Genes {
    let mut g = body(
        0.38,
        [
            0.034, 0.054, 0.062, 0.064, 0.063, 0.06, 0.054, 0.046, 0.037, 0.028, 0.02, 0.013,
        ],
        [
            0.03, 0.046, 0.054, 0.056, 0.055, 0.052, 0.047, 0.04, 0.032, 0.024, 0.017, 0.012,
        ],
        [
            0.04, 0.066, 0.082, 0.092, 0.098, 0.098, 0.09, 0.076, 0.058, 0.042, 0.028, 0.016,
        ],
    );
    g.jaw = Jaw {
        long: 0.045,
        line: -0.7,
        lips: 0.004,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.06,
        high: 0.33,
        half: 0.03,
        iris: ink(214, 176, 70),
        stalk: 0.045,
        both: 0.0,
    };
    g.tail = tail(
        0.23,
        [1.0, 0.42, 0.96, 0.36, 0.9, 0.4, 0.94],
        0.92,
        (ink(150, 58, 40), ink(224, 140, 84)),
    );
    g.tail.fringe = 0.05;
    g.coat = Coat {
        down: 0.35,
        up: -0.55,
        masked: 0.6,
        gloss: 0.55,
        ..coat(
            ink(136, 48, 36),
            ink(196, 92, 58),
            ink(226, 160, 112),
            ink(104, 36, 40),
        )
    };
    g.rare = Rare {
        lobes: 0.2,
        claws: 0.34,
        ..Rare::default()
    };
    g.way = Way {
        waves: 0.5,
        loose: 0.06,
        flaps: 0.95,
        shoals: 2.0,
        day: [2.0, 90.0],
        night: [2.0, 60.0],
        hunts: 0.8,
        shy: 0.35,
        hours: Hours::Diurnal,
        ..super::EASY
    };
    g
}

/// No jaws, but a shield in the shape of a hoof, with eyes on top. It sifts the
/// mud.
pub(super) fn cephalaspis() -> Genes {
    let mut g = body(
        0.25,
        [
            0.018, 0.044, 0.066, 0.08, 0.078, 0.066, 0.056, 0.046, 0.036, 0.027, 0.019, 0.012,
        ],
        [
            0.01, 0.018, 0.024, 0.03, 0.036, 0.042, 0.04, 0.034, 0.027, 0.02, 0.014, 0.009,
        ],
        [
            0.06, 0.118, 0.158, 0.186, 0.18, 0.082, 0.066, 0.052, 0.039, 0.028, 0.019, 0.01,
        ],
    );
    g.jaw = Jaw {
        long: 0.032,
        line: -0.7,
        lips: 0.004,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.085,
        high: 0.445,
        half: 0.0095,
        iris: ink(236, 232, 214),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.215,
        [1.0, 0.8, 0.55, 0.34, 0.26, 0.3, 0.34],
        0.66,
        (ink(88, 56, 80), ink(146, 104, 120)),
    );
    g.fins[1] = Some(fin(
        0.68,
        0.77,
        0.07,
        [1.0, 0.72, 0.5, 0.34, 0.24],
        [0.55, 1.05],
        (ink(92, 60, 84), ink(150, 108, 126)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.21,
        ..fin(
            0.275,
            0.32,
            0.12,
            [0.7, 0.92, 1.0, 0.96, 0.7],
            [0.75, 1.3],
            (ink(92, 60, 84), ink(150, 108, 126)),
        )
    });
    g.coat = Coat {
        down: 0.2,
        up: -0.5,
        masked: 0.95,
        scales: 0.026,
        gloss: 0.35,
        ..coat(
            ink(74, 90, 106),
            ink(128, 84, 116),
            ink(196, 160, 176),
            ink(70, 90, 108),
        )
    };
    g.rare = Rare {
        armour: 0.262,
        horns: -0.135,
        ..Rare::default()
    };
    g.way = Way {
        waves: 1.0,
        loose: 0.22,
        sinks: 0.02,
        shoals: 3.0,
        day: [2.0, 40.0],
        night: [2.0, 40.0],
        floor: 0.85,
        hunts: 0.05,
        shy: 0.6,
        hours: Hours::Crepuscular,
        ..super::EASY
    };
    g
}

/// A fish with a neck, and wrists in its fins. It could do press-ups.
pub(super) fn tiktaalik() -> Genes {
    let mut g = body(
        1.75,
        [
            0.012, 0.028, 0.038, 0.045, 0.05, 0.057, 0.06, 0.056, 0.046, 0.034, 0.022, 0.013,
        ],
        [
            0.013, 0.028, 0.038, 0.046, 0.054, 0.06, 0.06, 0.054, 0.043, 0.031, 0.02, 0.012,
        ],
        [
            0.034, 0.06, 0.078, 0.09, 0.074, 0.08, 0.08, 0.07, 0.053, 0.036, 0.022, 0.01,
        ],
    );
    g.jaw = Jaw {
        long: 0.15,
        line: -0.05,
        teeth: 0.007,
        many: 20.0,
        front: 0.3,
        lips: 0.003,
        ..PLAIN
    };
    g.eye = Eye {
        at: 0.12,
        high: 0.44,
        half: 0.011,
        iris: ink(196, 160, 60),
        stalk: 0.0,
        both: 0.0,
    };
    g.tail = tail(
        0.17,
        [0.7, 0.88, 1.0, 1.0, 1.0, 0.86, 0.62],
        0.5,
        (ink(62, 62, 38), ink(112, 104, 64)),
    );
    g.fins[0] = Some(fin(
        0.78,
        0.88,
        0.05,
        [0.6, 1.0, 1.0, 0.8, 0.6],
        [0.7, 1.1],
        (ink(70, 70, 40), ink(120, 112, 66)),
    ));
    g.fins[5] = Some(Fin {
        high: 0.17,
        stands: 0.25,
        ..fin(
            0.265,
            0.32,
            0.165,
            [0.62, 0.86, 1.0, 0.96, 0.74],
            [0.7, 1.25],
            (ink(70, 70, 40), ink(120, 112, 66)),
        )
    });
    g.fins[6] = Some(Fin {
        high: 0.14,
        stands: 0.25,
        ..fin(
            0.62,
            0.665,
            0.12,
            [0.62, 0.86, 1.0, 0.96, 0.74],
            [0.7, 1.25],
            (ink(70, 70, 40), ink(120, 112, 66)),
        )
    });
    g.coat = Coat {
        down: 0.15,
        up: -0.45,
        masked: 0.4,
        scales: 0.018,
        spots: ink(48, 50, 28),
        spot: 0.013,
        strewn: 46.0,
        reach: -0.1,
        gloss: 0.3,
        ..coat(
            ink(72, 76, 44),
            ink(112, 106, 62),
            ink(196, 184, 134),
            ink(84, 80, 46),
        )
    };
    g.way = Way {
        waves: 1.0,
        loose: 0.24,
        sinks: 0.012,
        day: [0.0, 25.0],
        night: [0.0, 25.0],
        floor: 0.75,
        hunts: 0.8,
        shy: 0.2,
        hours: Hours::Crepuscular,
        ..super::EASY
    };
    g
}
