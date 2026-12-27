//! What a face is known by: some twenty measures that each go from one end of
//! what is found in people to the other, and eleven faces that are settings of
//! them. What lies between two faces is a face too.

/// All run from -1 to 1 about what is common in its sex, but those that say
/// otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Features {
    /// How long the face is under the eyes.
    pub long: f32,
    /// Narrow above and wide below, to an egg on its point.
    pub head: f32,
    /// How wide the cheekbones, the jaw and the chin are.
    pub cheek: f32,
    pub jaw: f32,
    pub chin: f32,
    /// How hollow the cheeks are, from 0 to 1, and how full the jowls.
    pub hollow: f32,
    pub jowl: f32,
    /// The nose: its length, from hollow to hooked, and how wide its wings.
    pub nose: f32,
    pub hook: f32,
    pub wings: f32,
    /// The brows: how heavy, and from level to arched.
    pub brow: f32,
    pub arch: f32,
    /// The eyes: how deep, how far apart, how wide open, and how much higher
    /// their outer corners lie.
    pub deep: f32,
    pub apart: f32,
    pub open: f32,
    pub slant: f32,
    /// How full the lips are, and how wide the mouth.
    pub lips: f32,
    pub mouth: f32,
    /// The lines of a life, from 0 to 1.
    pub lines: f32,
    /// Which colour the eyes have: brown, green, grey, blue, from 0 to 1.
    pub iris: f32,
}

/// Eleven faces. There are both men and women of each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaceType {
    Oval,
    Round,
    Square,
    Long,
    Heart,
    Diamond,
    Broad,
    Hawk,
    Fine,
    Gaunt,
    Weathered,
}

impl FaceType {
    pub const ALL: [FaceType; 11] = [
        FaceType::Oval,
        FaceType::Round,
        FaceType::Square,
        FaceType::Long,
        FaceType::Heart,
        FaceType::Diamond,
        FaceType::Broad,
        FaceType::Hawk,
        FaceType::Fine,
        FaceType::Gaunt,
        FaceType::Weathered,
    ];

    pub fn features(self) -> Features {
        let none = Features::default();
        match self {
            FaceType::Oval => Features {
                arch: 0.3,
                lips: 0.3,
                open: 0.2,
                nose: -0.1,
                ..none
            },
            FaceType::Round => Features {
                long: -0.9,
                cheek: 0.7,
                jaw: 0.3,
                chin: 0.6,
                jowl: 0.8,
                nose: -0.6,
                hook: -0.6,
                wings: 0.4,
                brow: -0.3,
                arch: 0.1,
                apart: 0.3,
                open: 0.6,
                lips: 0.5,
                mouth: -0.3,
                ..none
            },
            FaceType::Square => Features {
                jaw: 1.0,
                chin: 1.0,
                cheek: 0.1,
                hook: 0.2,
                brow: 0.7,
                arch: -0.8,
                deep: 0.5,
                open: -0.3,
                lips: -0.3,
                mouth: 0.4,
                ..none
            },
            FaceType::Long => Features {
                long: 1.0,
                cheek: -0.8,
                head: -0.2,
                jaw: -0.3,
                hollow: 0.3,
                nose: 0.8,
                hook: 0.2,
                wings: -0.3,
                arch: 0.2,
                apart: -0.6,
                lips: -0.2,
                mouth: -0.4,
                ..none
            },
            FaceType::Heart => Features {
                head: 0.9,
                cheek: 0.5,
                jaw: -0.9,
                chin: -0.9,
                nose: -0.5,
                hook: -0.4,
                wings: -0.2,
                arch: 0.7,
                open: 0.8,
                slant: 0.3,
                lips: 0.9,
                mouth: -0.1,
                ..none
            },
            FaceType::Diamond => Features {
                head: -0.9,
                cheek: 1.0,
                jaw: -0.5,
                chin: -0.6,
                hollow: 0.7,
                nose: 0.1,
                arch: 1.0,
                deep: 0.2,
                slant: 0.8,
                lips: 0.4,
                ..none
            },
            FaceType::Broad => Features {
                long: -0.3,
                head: 0.4,
                cheek: 0.8,
                jaw: 0.8,
                chin: 0.4,
                nose: -0.2,
                hook: -0.7,
                wings: 1.0,
                brow: 0.1,
                arch: -0.2,
                apart: 0.9,
                lips: 1.0,
                mouth: 0.9,
                ..none
            },
            FaceType::Hawk => Features {
                long: 0.4,
                cheek: -0.2,
                chin: -0.2,
                hollow: 0.5,
                nose: 1.0,
                hook: 1.0,
                wings: -0.4,
                brow: 0.7,
                arch: 0.6,
                deep: 0.8,
                apart: -0.5,
                open: -0.4,
                lips: -0.8,
                lines: 0.15,
                ..none
            },
            FaceType::Fine => Features {
                long: -0.5,
                head: 0.4,
                cheek: -0.2,
                jaw: -1.0,
                chin: -0.7,
                nose: -0.9,
                hook: -0.7,
                wings: -0.8,
                brow: -0.8,
                arch: 0.5,
                open: 1.0,
                slant: 0.9,
                lips: 0.1,
                mouth: -0.8,
                ..none
            },
            FaceType::Gaunt => Features {
                long: 0.5,
                cheek: 0.4,
                jaw: -0.3,
                hollow: 1.0,
                jowl: -0.6,
                nose: 0.4,
                brow: 0.2,
                deep: 1.0,
                lips: -0.7,
                lines: 0.45,
                ..none
            },
            FaceType::Weathered => Features {
                jaw: 0.5,
                chin: 0.4,
                jowl: 0.9,
                nose: 0.5,
                hook: 0.5,
                wings: 0.6,
                brow: 0.8,
                arch: -0.5,
                deep: 0.6,
                open: -0.6,
                slant: -0.9,
                lips: -0.5,
                mouth: 0.3,
                lines: 1.0,
                ..none
            },
        }
    }
}

impl Features {
    /// Every measure, to be gone through.
    fn all(&mut self) -> [&mut f32; 18] {
        [
            &mut self.long,
            &mut self.head,
            &mut self.cheek,
            &mut self.jaw,
            &mut self.chin,
            &mut self.hollow,
            &mut self.jowl,
            &mut self.nose,
            &mut self.hook,
            &mut self.wings,
            &mut self.brow,
            &mut self.arch,
            &mut self.deep,
            &mut self.apart,
            &mut self.open,
            &mut self.slant,
            &mut self.lips,
            &mut self.mouth,
        ]
    }

    /// One like it, but not the same: each measure is moved by as much as
    /// `by` gives, which runs from -1 to 1.
    pub fn like(mut self, mut by: impl FnMut() -> f32) -> Self {
        for v in self.all() {
            *v = (*v * 0.85 + 0.35 * by()).clamp(-1.0, 1.0);
        }
        self.hollow = self.hollow.max(0.0);
        self
    }
}
