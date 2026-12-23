//! Looks: colour and light as a set of numbers, so that art directions can be
//! compared on the same world at the same moment.

/// One art direction for colour and light.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub name: &'static str,
    /// Colour and strength of sunlight and of moonlight.
    pub sun: [f32; 3],
    pub moon: [f32; 3],
    /// Light from the air by day, at the edge of night, and at night.
    pub air_day: [f32; 3],
    pub air_dusk: [f32; 3],
    pub air_night: [f32; 3],
    /// 1: mist as built. More: thicker.
    pub mist: f32,
    /// The final grade. Brightness, contrast and amount of colour: 1 changes nothing.
    pub exposure: f32,
    pub contrast: f32,
    pub saturation: f32,
    /// Raises the darkest tones, like paper showing through.
    pub lift: f32,
    /// Tint of the dark and of the light parts of the picture.
    pub shadows: [f32; 3],
    pub highlights: [f32; 3],
    /// 0: full colour. 1: only the two tints above, carried by tone: a dark
    /// main colour and one accent for what is lit.
    pub mono: f32,
    /// Tones below this become black: large dark shapes.
    pub black: f32,
    /// Brightness from which the accent colour takes over, 0 to 1.
    pub accent_from: f32,
    /// Grain, as of paper or print. 0: none.
    pub grain: f32,
    /// The glow: its strength, and the brightness from which things glow.
    /// White paper in the sun is about 2.
    pub glow: [f32; 2],
    /// 0: the sky darkens with height, as it does in truth. 1: on a mountain
    /// it is as pale as by the sea.
    pub low_sky: f32,
}

/// Only what dazzles glows.
const GLARE: [f32; 2] = [0.16, 1.1];

pub const LOOKS: [Look; 9] = [
    Look {
        name: "As built",
        sun: [2.05, 1.78, 1.42],
        moon: [0.085, 0.110, 0.150],
        air_day: [0.16, 0.30, 0.34],
        air_dusk: [0.42, 0.13, 0.09],
        air_night: [0.006, 0.009, 0.018],
        mist: 1.0,
        exposure: 1.0,
        contrast: 1.0,
        saturation: 1.0,
        lift: 0.0,
        shadows: [1.0, 1.0, 1.0],
        highlights: [1.0, 1.0, 1.0],
        mono: 0.0,
        black: 0.0,
        accent_from: 0.0,
        grain: 0.0,
        glow: GLARE,
        low_sky: 0.0,
    },
    // Cool, pale and soft; the moon does much of the lighting.
    Look {
        name: "Moonlit watercolour",
        sun: [1.75, 1.72, 1.60],
        moon: [0.16, 0.24, 0.37],
        air_day: [0.24, 0.36, 0.40],
        air_dusk: [0.34, 0.20, 0.24],
        air_night: [0.010, 0.018, 0.034],
        mist: 1.6,
        exposure: 1.05,
        contrast: 0.82,
        saturation: 0.80,
        lift: 0.004,
        shadows: [0.80, 0.98, 1.12],
        highlights: [1.04, 1.02, 0.96],
        mono: 0.0,
        black: 0.0,
        accent_from: 0.0,
        grain: 0.0,
        glow: GLARE,
        low_sky: 0.0,
    },
    // Nearly one colour: tone carries the picture, as in a print.
    Look {
        name: "Sepia engraving",
        sun: [1.90, 1.75, 1.50],
        moon: [0.12, 0.12, 0.12],
        air_day: [0.26, 0.26, 0.24],
        air_dusk: [0.34, 0.20, 0.10],
        air_night: [0.010, 0.009, 0.008],
        mist: 1.2,
        exposure: 1.0,
        contrast: 1.28,
        saturation: 0.12,
        lift: 0.0,
        shadows: [0.95, 0.80, 0.62],
        highlights: [1.10, 1.00, 0.82],
        mono: 0.85,
        black: 0.004,
        accent_from: 0.0,
        grain: 0.10,
        glow: GLARE,
        low_sky: 0.0,
    },
    // Deep shadows and few, rich colours; warm light against cool shade.
    Look {
        name: "Dark fantasy oil",
        sun: [2.30, 1.75, 1.15],
        moon: [0.06, 0.10, 0.17],
        air_day: [0.10, 0.24, 0.30],
        air_dusk: [0.62, 0.14, 0.06],
        air_night: [0.004, 0.007, 0.016],
        mist: 0.8,
        exposure: 0.95,
        contrast: 1.22,
        saturation: 1.25,
        lift: 0.0,
        shadows: [0.78, 0.95, 1.10],
        highlights: [1.10, 1.00, 0.86],
        mono: 0.0,
        black: 0.0,
        accent_from: 0.0,
        grain: 0.0,
        glow: GLARE,
        low_sky: 0.0,
    },
    // The three below follow one rule from the reference board: black is the
    // largest area, one dark colour fills the shade, and a single opposing
    // accent is kept for what is lit.
    Look {
        name: "Violet and ember",
        sun: [2.20, 1.60, 1.20],
        moon: [0.10, 0.09, 0.20],
        air_day: [0.20, 0.16, 0.34],
        air_dusk: [0.60, 0.20, 0.10],
        air_night: [0.010, 0.006, 0.022],
        mist: 1.0,
        exposure: 0.85,
        contrast: 1.35,
        saturation: 0.5,
        lift: 0.0,
        shadows: [0.62, 0.42, 1.10],
        highlights: [1.45, 0.78, 0.48],
        mono: 0.80,
        black: 0.012,
        accent_from: 0.30,
        grain: 0.10,
        glow: GLARE,
        low_sky: 0.0,
    },
    Look {
        name: "Black forest, amber light",
        sun: [2.10, 1.60, 0.95],
        moon: [0.20, 0.14, 0.05],
        air_day: [0.13, 0.19, 0.16],
        air_dusk: [0.40, 0.22, 0.06],
        air_night: [0.008, 0.013, 0.011],
        mist: 1.8,
        exposure: 0.75,
        contrast: 1.25,
        saturation: 0.45,
        lift: 0.0,
        shadows: [0.78, 1.00, 0.90],
        highlights: [1.50, 1.00, 0.42],
        mono: 0.70,
        black: 0.010,
        accent_from: 0.42,
        grain: 0.16,
        glow: GLARE,
        low_sky: 0.0,
    },
    Look {
        name: "Teal glade, gold light",
        sun: [1.90, 1.80, 1.30],
        moon: [0.08, 0.22, 0.26],
        air_day: [0.10, 0.36, 0.40],
        air_dusk: [0.30, 0.26, 0.16],
        air_night: [0.006, 0.028, 0.038],
        mist: 1.5,
        exposure: 1.0,
        contrast: 1.08,
        saturation: 1.15,
        lift: 0.002,
        shadows: [0.55, 1.00, 1.12],
        highlights: [1.25, 1.12, 0.62],
        mono: 0.45,
        black: 0.004,
        accent_from: 0.45,
        grain: 0.05,
        glow: GLARE,
        low_sky: 0.0,
    },
    // One strong cast of colour over everything, rich and sunlit, with deep
    // shade and a bright, hazy sky. Made for the retro look.
    Look {
        name: "Sunken isle",
        sun: [2.60, 2.25, 1.35],
        moon: [0.07, 0.13, 0.11],
        air_day: [0.42, 0.50, 0.30],
        air_dusk: [0.55, 0.30, 0.10],
        air_night: [0.006, 0.014, 0.012],
        mist: 1.3,
        exposure: 1.1,
        contrast: 1.22,
        saturation: 1.15,
        lift: 0.0,
        shadows: [0.72, 1.00, 0.70],
        highlights: [1.12, 1.08, 0.80],
        mono: 0.12,
        black: 0.006,
        accent_from: 0.35,
        grain: 0.0,
        glow: GLARE,
        low_sky: 0.0,
    },
    // A wide, quiet land under a pale sky. Little colour, thick air, and a sky
    // so bright that it spills over the dark edges of whatever stands before
    // it. After the light of adventure games of 2005, made for the soft look.
    Look {
        name: "Bleached vale",
        sun: [2.70, 2.55, 1.95],
        moon: [0.08, 0.12, 0.13],
        air_day: [0.66, 0.74, 0.50],
        air_dusk: [0.45, 0.30, 0.16],
        air_night: [0.007, 0.012, 0.014],
        mist: 2.2,
        exposure: 1.12,
        contrast: 1.10,
        saturation: 0.72,
        lift: 0.006,
        shadows: [0.80, 1.02, 0.90],
        highlights: [1.02, 1.04, 0.94],
        mono: 0.10,
        black: 0.0,
        accent_from: 0.35,
        grain: 0.0,
        glow: [0.20, 0.42],
        low_sky: 0.8,
    },
];

impl Look {
    /// The tint this look gives the sky, compared with the first look, whose
    /// sky has its natural colour.
    pub(crate) fn air_tint(&self) -> glam::Vec3 {
        (glam::Vec3::from(self.air_day) / glam::Vec3::from(LOOKS[0].air_day)).powf(0.8)
    }

    /// The numbers as the drawing code reads them.
    pub(crate) fn packed(&self) -> [glam::Vec4; 8] {
        let v = |c: [f32; 3], w: f32| glam::Vec4::new(c[0], c[1], c[2], w);
        [
            v(self.sun, self.mist),
            v(self.moon, self.grain),
            v(self.air_day, self.black),
            v(self.air_dusk, self.accent_from),
            v(self.air_night, self.low_sky),
            glam::Vec4::new(self.exposure, self.contrast, self.saturation, self.lift),
            v(self.shadows, self.mono),
            v(self.highlights, 0.0),
        ]
    }
}

/// One way of making the retro look: how small the first picture is, and how
/// its colours are reduced in the second step.
#[derive(Clone, Copy, Debug)]
pub struct RetroStyle {
    pub name: &'static str,
    /// Height of the small picture, in lines.
    pub lines: u32,
    /// 0: few steps per colour channel. 1: two colours. 2: sixteen chosen colours.
    /// 3: as 0, but enlarged softly, without pixel edges, as on an old television.
    pub way: u32,
    /// Steps per colour channel, for way 0.
    pub steps: f32,
    /// The two colours of way 1, as shown on screen; strength of its lines;
    /// and the brightness that becomes half dots.
    pub ink: [f32; 3],
    pub paper: [f32; 3],
    pub lines_strength: f32,
    pub middle: f32,
    /// The look that belongs to it: one of `LOOKS`.
    pub look: usize,
}

pub const RETRO: [RetroStyle; 5] = [
    RetroStyle {
        name: "Soft, 2005",
        lines: 448,
        way: 3,
        steps: 48.0,
        ink: [0.0; 3],
        paper: [1.0; 3],
        lines_strength: 0.0,
        middle: 0.5,
        look: 8,
    },
    RetroStyle {
        name: "Crunch",
        lines: 360,
        way: 0,
        steps: 20.0,
        ink: [0.0; 3],
        paper: [1.0; 3],
        lines_strength: 0.0,
        middle: 0.5,
        look: 7,
    },
    RetroStyle {
        name: "One bit",
        lines: 360,
        way: 1,
        steps: 2.0,
        ink: [0.06, 0.07, 0.09],
        paper: [0.84, 0.88, 0.74],
        lines_strength: 1.0,
        middle: 0.30,
        look: 0,
    },
    RetroStyle {
        name: "1999",
        lines: 480,
        way: 0,
        steps: 16.0,
        ink: [0.0; 3],
        paper: [1.0; 3],
        lines_strength: 0.0,
        middle: 0.5,
        look: 3,
    },
    RetroStyle {
        name: "Sixteen colours",
        lines: 300,
        way: 2,
        steps: 2.0,
        ink: [0.0; 3],
        paper: [1.0; 3],
        lines_strength: 0.0,
        middle: 0.5,
        look: 7,
    },
];

/// The sixteen colours of the last style, as shown on screen: black, greens,
/// sea colours, earths, two greens of hazy air, and night blue.
pub const SIXTEEN: [[f32; 3]; 16] = [
    [0.04, 0.04, 0.05],
    [0.07, 0.14, 0.10],
    [0.18, 0.28, 0.14],
    [0.33, 0.45, 0.18],
    [0.62, 0.68, 0.28],
    [0.90, 0.86, 0.66],
    [0.42, 0.50, 0.32],
    [0.05, 0.20, 0.22],
    [0.10, 0.42, 0.40],
    [0.30, 0.68, 0.56],
    [0.66, 0.88, 0.78],
    [0.24, 0.16, 0.10],
    [0.55, 0.40, 0.18],
    [0.78, 0.64, 0.38],
    [0.58, 0.66, 0.44],
    [0.08, 0.09, 0.20],
];
