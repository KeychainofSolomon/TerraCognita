//! The upright monitor: a great lizard that has come to stand and to use its
//! hands. The head is a lizard's and nothing of a person's: long, level and
//! shut, with an eye on either side, on a neck as thick as itself. A person's
//! are the shoulders, the arms and the grip. It is heavy, stands bent
//! forward over its own weight, and the tail holds the balance. It wears
//! nothing but what the men weave (`robe.rs`).
//!
//! No two are alike. There are two races, and the sexes differ: he has a
//! frill round the neck that he can spread, she is the stronger, more bent,
//! and has a thick ridge of cartilage over the eyes. Within what its race
//! allows each rolls its own tone, build, height, fangs and fin.

use super::crown::Headdress;
use super::figure::Figure;
use super::fit::Fit;
use super::flesh::{Flesh, Layer, Site, Stuff};
use super::motion::{ArmAtRest, Limb, Rig};
use super::robe::{Garb, Weave};
use super::{BONE, Beast, DARK, Dice, Hide, Look, MUD, Part, Rib, SCUTE, Webs, lot, smooth};
use crate::seed::mix;
use glam::Vec3;

/// The colours of one of them.
#[derive(Clone, Copy)]
struct Coat {
    back: Vec3,
    skin: Vec3,
    pale: Vec3,
    /// The throat.
    rust: Vec3,
    /// The spots on fin and frill.
    spots: Vec3,
    iris: Vec3,
}

const UMBER: Coat = Coat {
    back: Vec3::new(0.013, 0.016, 0.012),
    skin: Vec3::new(0.062, 0.062, 0.034),
    pale: Vec3::new(0.255, 0.205, 0.105),
    rust: Vec3::new(0.190, 0.052, 0.020),
    spots: Vec3::new(0.200, 0.078, 0.016),
    iris: Vec3::new(0.900, 0.030, 0.012),
};
const SLATE: Coat = Coat {
    back: Vec3::new(0.012, 0.018, 0.027),
    skin: Vec3::new(0.050, 0.070, 0.092),
    pale: Vec3::new(0.128, 0.172, 0.205),
    rust: Vec3::new(0.062, 0.058, 0.090),
    spots: Vec3::new(0.105, 0.128, 0.118),
    iris: Vec3::new(0.720, 0.440, 0.018),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Race {
    /// Brown and olive, red of eye, thick of limb.
    Umber,
    /// Grey and blue, starved to the ribs, with yellow, sallow eyes.
    Slate,
}

/// What stands on the back. Each is told from the others by its outline
/// alone, from afar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fin {
    /// A saw of great keeled scutes, and no web.
    Scutes,
    /// One high round sail over the whole trunk.
    Sail,
    /// Two blades swept back, as a shark's: one behind the shoulders, one on
    /// the tail.
    Blades,
    /// Long bare spines, parted, with a rag of web at their feet.
    Spines,
    /// Two rows that lean apart, so that it is a V from behind.
    Twin,
    /// A low band without rays that show, waving from nape to tail, as an
    /// eel's.
    Ribbon,
    /// A tall fan on head and nape only, and a bare back.
    Crest,
    /// A bare back, and a broad leaf along the tail, above and below.
    Paddle,
}

impl Fin {
    pub const ALL: [Fin; 8] = [
        Fin::Scutes,
        Fin::Sail,
        Fin::Blades,
        Fin::Spines,
        Fin::Twin,
        Fin::Ribbon,
        Fin::Crest,
        Fin::Paddle,
    ];
}

/// What he shows himself in: the skin of fin and frill, and its spots. A
/// race has three such pairs, and hardly anything between them.
const SHOWS: [[(Vec3, Vec3); 3]; 2] = [
    [
        // Blood with gold, amber with verdigris, verdigris with orange.
        (
            Vec3::new(0.250, 0.016, 0.012),
            Vec3::new(0.420, 0.250, 0.025),
        ),
        (
            Vec3::new(0.310, 0.115, 0.010),
            Vec3::new(0.022, 0.130, 0.110),
        ),
        (
            Vec3::new(0.016, 0.125, 0.092),
            Vec3::new(0.430, 0.120, 0.012),
        ),
    ],
    [
        // Violet with yellow, cobalt with ice, rose with cyan.
        (
            Vec3::new(0.105, 0.028, 0.190),
            Vec3::new(0.400, 0.340, 0.040),
        ),
        (
            Vec3::new(0.012, 0.075, 0.260),
            Vec3::new(0.290, 0.360, 0.380),
        ),
        (
            Vec3::new(0.250, 0.022, 0.085),
            Vec3::new(0.070, 0.270, 0.310),
        ),
    ],
];

/// One of them. What has a sign runs from -1 to 1 about what is common in its
/// race, and the rest from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Upright {
    pub race: Race,
    pub female: bool,
    /// From short, just out of the lip, to past the lower jaw.
    pub fangs: f32,
    pub fin: Fin,
    /// How far he has spread his frill. Hers does not grow.
    pub frill: f32,
    /// How far its eyes are shut.
    pub shut: f32,
    /// Which of its race's colours he shows, from 0 to 1. Hers are the
    /// colours of her back.
    pub show: f32,
    /// Its own, and nobody else's: the figure on fin and frill, their
    /// scallops, and what has been torn out of them.
    pub own: u64,
    /// What it wears: he a whole garb, she a loincloth in its style.
    pub garb: Option<Garb>,
    /// And how that is cut, against the common.
    pub fit: Fit,
    /// And on his head, if that has no hood.
    pub headdress: Headdress,
    /// Darker to lighter, and cooler to warmer.
    pub light: f32,
    pub warm: f32,
    /// Leaner to heavier, by birth.
    pub build: f32,
    /// And what it has made of that.
    pub flesh: Flesh,
    /// Smaller to taller.
    pub tall: f32,
    /// More upright to more bent.
    pub bent: f32,
}

impl Upright {
    /// The common one of its race and sex.
    pub fn new(race: Race, female: bool) -> Self {
        Self {
            race,
            female,
            fangs: 0.0,
            fin: Fin::Scutes,
            frill: 0.8,
            shut: 0.0,
            show: 0.0,
            own: 1,
            garb: None,
            fit: Fit::default(),
            headdress: Headdress::Rays,
            light: 0.0,
            warm: 0.0,
            build: 0.0,
            flesh: Flesh::default(),
            tall: 0.0,
            bent: 0.0,
        }
    }

    /// One of them, as the seed has it. Most lie near the middle of what
    /// their race allows, and few at its ends.
    pub fn born(race: Race, seed: u64) -> Self {
        let mut dice = Dice(mix(seed ^ 0x0b1e_55ed));
        let female = dice.roll() < 0.5;
        let fin = Fin::ALL[((dice.roll() * 8.0) as usize).min(7)];
        let fangs = dice.roll().powf(1.4);
        let frill = 0.35 + 0.65 * dice.roll();
        let show = dice.roll();
        // Told by numbers of their own, so that nothing else rolls anew.
        let garb = Garb::ALL[(mix(seed ^ 0x0007_1a2a) % 6) as usize];
        let headdress = Headdress::ALL[(mix(seed ^ 0x00c4_0312) % 14) as usize];
        let mut near = || dice.roll() + dice.roll() - 1.0;
        Self {
            race,
            female,
            fangs,
            fin,
            frill,
            shut: 0.0,
            show,
            own: mix(seed ^ 0x5b1d_da00),
            garb: Some(garb),
            fit: Fit::default(),
            headdress,
            light: near(),
            warm: near(),
            build: near(),
            flesh: Flesh::default(),
            tall: near(),
            bent: near(),
        }
    }

    fn coat(&self) -> Coat {
        let (mut coat, far) = match self.race {
            Race::Umber => (UMBER, Vec3::new(0.24, 0.04, -0.20)),
            // The grey ones lean to blue or to green, and hardly to brown.
            Race::Slate => (SLATE, Vec3::new(0.10, 0.08, -0.16)),
        };
        let tone = (Vec3::ONE + far * self.warm) * (1.0 + 0.34 * self.light);
        for ink in [
            &mut coat.back,
            &mut coat.skin,
            &mut coat.pale,
            &mut coat.rust,
            &mut coat.spots,
        ] {
            *ink *= tone;
        }
        // An eye is a little more orange, or a little deeper.
        coat.iris.y *= 1.0 + 0.45 * self.warm;
        coat.iris *= 1.0 + 0.12 * self.light;
        coat
    }

    /// The colours of its webs: at the root, at the edge, and the spots.
    fn web(&self, coat: &Coat) -> [Vec3; 3] {
        if self.female {
            let edge = coat.rust.lerp(coat.back, 0.45);
            return [coat.back * 1.7, edge, coat.spots * 0.75];
        }
        let pairs = SHOWS[usize::from(self.race == Race::Slate)];
        let at = self.show.clamp(0.0, 1.0) * 2.0;
        let k = (at as usize).min(1);
        let t = smooth(0.38, 0.62, at - k as f32);
        let skin = pairs[k].0.lerp(pairs[k + 1].0, t);
        let spots = pairs[k].1.lerp(pairs[k + 1].1, t);
        let tone = 1.0 + 0.25 * self.light;
        // Brightest where it leaves the neck, and dark at its rim. A little
        // of his own dull hide is in all of it.
        let dull = |c: Vec3| c.lerp(coat.skin, 0.22) * tone;
        [dull(skin) * 0.95, dull(skin) * 0.36, dull(spots) * 0.72]
    }

    /// How long a ray is against the others: scalloped, and here and there
    /// one was broken off long ago.
    fn ray(&self, n: usize, salt: u64) -> f32 {
        let own = |k: usize, more: u64| lot(k, (self.own & 0xffff) ^ (salt << 17) ^ (more << 24));
        let wave = 0.05 + 0.11 * own(900, 1);
        let turn = (n as f32 * (0.7 + 1.9 * own(901, 2)) + 6.0 * own(902, 3)).sin();
        let torn = own(n, 4) < 0.10 * own(903, 5) * 2.0;
        (1.0 + wave * turn + 0.10 * (own(n, 6) - 0.5)) * if torn { 0.68 } else { 1.0 }
    }

    /// What he has on, if it is a man.
    fn robed(&self) -> Option<Garb> {
        self.garb.filter(|_| !self.female)
    }

    /// Whether a hood hides frill, fin and the plates of the skull.
    fn hooded(&self) -> bool {
        self.robed().is_some_and(Garb::hooded)
    }

    /// How far down and forward the head hangs: the hunch.
    pub(super) fn hang(&self) -> Vec3 {
        let much = if self.female { 1.0 } else { 0.0 } + 0.30 * self.bent;
        Vec3::new(0.020, -0.150, 0.0) * much
    }

    /// How an arm of it hangs, on one side: forward from heavy shoulders, one
    /// lower, one with its hand let fall before the belly. And where on the
    /// way between elbow and wrist it is thickest.
    pub(super) fn arm_at(&self, s: f32, wider: f32) -> (ArmAtRest, Vec3) {
        // The arms hang from the shoulders, wherever those are.
        let hump = if self.female { -0.035 } else { 0.0 };
        let at = |x: f32, y: f32, z: f32| Vec3::new(x + hump, y, (z + wider) * s);
        let way = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
        let (elbow, fore, wrist, along, palm) = if s < 0.0 {
            (
                at(0.055, 1.215, 0.520),
                at(0.200, 1.120, 0.485),
                at(0.385, 1.045, 0.330),
                way(0.30, -0.90, -0.42).normalize(),
                way(-0.80, -0.30, -0.60),
            )
        } else {
            (
                at(0.030, 1.215, 0.490),
                at(0.115, 1.085, 0.500),
                at(0.265, 0.900, 0.455),
                way(0.34, -0.94, -0.04).normalize(),
                way(-0.30, -0.10, -0.95),
            )
        };
        let rest = ArmAtRest {
            shoulder: at(0.165, 1.630, 0.352),
            elbow,
            wrist,
            along,
            palm: (palm - along * palm.dot(along)).normalize(),
        };
        (rest, fore)
    }

    /// The places of that arm, and how thick it is there.
    pub(super) fn arm_places(&self, s: f32, wider: f32) -> [(Vec3, f32); 12] {
        let hump = if self.female { -0.035 } else { 0.0 };
        let at = |x: f32, y: f32, z: f32| Vec3::new(x + hump, y, (z + wider) * s);
        let (rest, fore) = self.arm_at(s, wider);
        let (shoulder, elbow, wrist) = (rest.shoulder, rest.elbow, rest.wrist);
        [
            (at(0.215, 1.755, 0.170), 0.040),
            (at(0.205, 1.745, 0.230), 0.100),
            (at(0.190, 1.715, 0.300), 0.138),
            (shoulder, 0.144),
            (shoulder.lerp(elbow, 0.30), 0.112),
            (shoulder.lerp(elbow, 0.60), 0.092),
            (shoulder.lerp(elbow, 0.88), 0.072),
            (elbow, 0.074),
            (elbow.lerp(fore, 0.60), 0.086),
            (fore, 0.082),
            (fore.lerp(wrist, 0.60), 0.060),
            (wrist, 0.047),
        ]
    }

    /// Its spine: `SPINE`, with the back it has.
    pub(super) fn spine(&self) -> [Rib; 31] {
        let stuff = Stuff::of(self);
        let hunch = if self.female { 1.0 } else { 0.0 } + 0.30 * self.bent;
        let hang = self.hang();
        let mut spine = SPINE;
        for (k, r) in spine.iter_mut().enumerate() {
            let k = k as f32;
            let head = smooth(12.0, 19.0, k);
            // The hump, over the shoulders.
            let hump = smooth(9.5, 13.5, k) * smooth(18.0, 14.5, k);
            r.0 += hang.x * head - 0.060 * hump * hunch;
            r.1 += hang.y * head + 0.018 * hump * hunch;
            let thick = stuff.trunk(k, Layer::Fat);
            r.3 *= thick.x;
            r.4 *= thick.y * (1.0 + 0.30 * hump * hunch);
            r.5 *= thick.z;
        }
        spine
    }
}

/// One line from the tip of the tail over the ground, up through the hips
/// and the bent back, and forward again into neck and snout.
pub(super) const SPINE: [Rib; 31] = [
    (-2.050, 0.026, 0.0, 0.008, 0.008, 0.008, 0.0),
    (-1.820, 0.042, 0.0, 0.036, 0.040, 0.034, 0.0),
    (-1.520, 0.064, 0.0, 0.056, 0.064, 0.054, 0.0),
    (-1.220, 0.108, 0.0, 0.077, 0.090, 0.076, 0.0),
    (-0.940, 0.215, 0.0, 0.100, 0.115, 0.098, 0.0),
    (-0.700, 0.390, 0.0, 0.126, 0.138, 0.122, 0.0),
    (-0.500, 0.590, 0.0, 0.156, 0.156, 0.142, 0.0),
    (-0.340, 0.785, 0.0, 0.192, 0.170, 0.160, 0.0),
    (-0.220, 0.950, 0.0, 0.228, 0.172, 0.178, 0.0),
    (-0.125, 1.095, 0.0, 0.226, 0.156, 0.186, 0.0),
    (-0.055, 1.225, 0.0, 0.206, 0.146, 0.186, 0.0),
    (0.005, 1.350, 0.0, 0.228, 0.166, 0.194, 0.0),
    (0.065, 1.470, 0.0, 0.284, 0.200, 0.212, 0.0),
    (0.132, 1.585, 0.0, 0.336, 0.226, 0.220, 0.0),
    (0.212, 1.690, 0.0, 0.350, 0.216, 0.216, 0.0),
    (0.300, 1.772, 0.0, 0.320, 0.204, 0.214, 0.000),
    (0.390, 1.832, 0.0, 0.262, 0.182, 0.208, 0.000),
    (0.478, 1.874, 0.0, 0.216, 0.160, 0.200, 0.000),
    (0.560, 1.902, 0.0, 0.190, 0.144, 0.188, 0.100),
    (0.630, 1.916, 0.0, 0.184, 0.134, 0.156, 0.300),
    (0.700, 1.920, 0.0, 0.196, 0.124, 0.098, 0.600),
    (0.775, 1.916, 0.0, 0.186, 0.120, 0.050, 0.900),
    (0.850, 1.908, 0.0, 0.154, 0.114, 0.042, 1.000),
    (0.925, 1.896, 0.0, 0.128, 0.098, 0.040, 1.000),
    (1.000, 1.882, 0.0, 0.114, 0.085, 0.040, 0.900),
    (1.075, 1.868, 0.0, 0.108, 0.080, 0.040, 0.800),
    (1.140, 1.856, 0.0, 0.100, 0.073, 0.040, 0.700),
    (1.190, 1.846, 0.0, 0.078, 0.056, 0.036, 0.500),
    (1.215, 1.841, 0.0, 0.044, 0.032, 0.026, 0.200),
    (1.216, 1.841, 0.0, 0.022, 0.016, 0.013, 0.000),
    (1.218, 1.841, 0.0, 0.006, 0.004, 0.004, 0.000),
];
/// A leg: how far forward, how high and how far aside each of its places
/// lies, and how thick it is there. It is that of a thing that walks on its
/// toes: thigh forward, shank back, foot forward again.
pub(super) const LEG_PLACES: [(f32, f32, f32, f32); 13] = [
    (-0.170, 1.075, 0.120, 0.030),
    (-0.155, 1.030, 0.145, 0.110),
    (-0.110, 0.950, 0.172, 0.156),
    (-0.040, 0.850, 0.195, 0.162),
    (0.080, 0.725, 0.222, 0.128),
    (0.145, 0.640, 0.232, 0.098),
    (0.105, 0.560, 0.234, 0.096),
    (0.015, 0.460, 0.236, 0.084),
    (-0.095, 0.345, 0.238, 0.056),
    (-0.135, 0.285, 0.240, 0.058),
    (-0.090, 0.190, 0.244, 0.050),
    (-0.010, 0.085, 0.250, 0.064),
    (0.040, 0.055, 0.254, 0.058),
];
/// How much of the step each takes by which one foot leads.
const STEPS: [f32; 13] = [
    0.0, 0.0, 0.0, 0.2, 0.5, 0.7, 0.8, 0.9, 1.0, 1.0, 1.0, 1.0, 1.0,
];
/// Of what the places of a leg are: its root lies under the tape of the hips.
pub(super) fn of_leg(n: usize) -> Site {
    if n < 3 { Site::Hips } else { Site::Thigh }
}

/// A leg of it, on one side (-1 or 1), and how far that foot leads.
pub(super) fn leg_at(s: f32) -> ([(Vec3, f32); 13], f32) {
    let step = 0.10 * s;
    let place = |n: usize| {
        let (x, y, z, half) = LEG_PLACES[n];
        (Vec3::new(x + STEPS[n] * step, y, z * s), half)
    };
    (std::array::from_fn(place), step)
}

/// Where the neck begins, and the skull.
const NECK: usize = 16;
pub(super) const SKULL: usize = 20;

impl Beast {
    /// A limb through its places, in plates.
    pub(super) fn plated(
        &mut self,
        places: &[(Vec3, f32)],
        sides: usize,
        fine: f32,
        ink: (Vec3, Vec3),
    ) {
        let from = self.corners.len();
        // Few sides, but every place: the muscle is in the places.
        let crunched = std::mem::take(&mut self.crunched);
        let sides = if crunched { sides * 2 / 3 } else { sides };
        self.tube(places, sides, Hide::Cracks, ink);
        self.crunched = crunched;
        for c in &mut self.corners[from..] {
            c.on_hide = c.on_hide.map(|v| v * fine);
        }
    }

    /// A hand: broad in the palm, with four fingers and a thumb, thick at the
    /// knuckles. `along` is where the fingers point, `across` goes from the
    /// little finger to the first, `palm` is where it faces.
    fn grip(&mut self, wrist: Vec3, along: Vec3, across: Vec3, palm: Vec3, curl: f32, coat: &Coat) {
        let skin = coat.skin;
        let knuckles = wrist + along * 0.120;
        self.plated(
            &[
                (wrist - along * 0.02, 0.046),
                (wrist + along * 0.055, 0.062),
                (knuckles, 0.056),
            ],
            9,
            5.0,
            (skin * 0.95, skin * 0.80),
        );
        let mut finger = |root: Vec3, way: Vec3, long: f32, half: f32| {
            let one = root + way * long * 0.46;
            let bent = (way + palm * curl).normalize();
            let two = one + bent * long * 0.34;
            let more = (bent + palm * curl).normalize();
            let three = two + more * long * 0.20;
            self.plated(
                &[
                    (root, half * 0.95),
                    (root.lerp(one, 0.55), half * 0.86),
                    (one, half * 1.10),
                    (two, half * 0.92),
                    (three, half * 0.70),
                ],
                6,
                6.0,
                (skin * 0.80, coat.back * 1.5),
            );
            self.claw(three, more, palm, half * 0.72, 0.075);
        };
        for n in 0..4 {
            let f = n as f32 / 3.0 - 0.5;
            let long = 0.225 - 0.055 * (f - 0.12).abs();
            let way = (along + across * f * 0.42).normalize();
            finger(
                knuckles - along * 0.030 + across * f * 0.094,
                way,
                long,
                0.0215,
            );
        }
        let way = (along * 0.70 + across * 0.75 + palm * 0.35).normalize();
        finger(wrist + along * 0.035 + across * 0.048, way, 0.130, 0.0235);
    }

    fn muzzle(&mut self, kind: &Upright, coat: &Coat) {
        let rows = [
            (0.600, 1.840, 0.150, 0.120),
            (0.690, 1.858, 0.184, 0.142),
            (0.770, 1.868, 0.178, 0.124),
            (0.850, 1.868, 0.146, 0.098),
            (0.935, 1.858, 0.120, 0.076),
            (1.030, 1.840, 0.105, 0.064),
            (1.110, 1.822, 0.096, 0.056),
            (1.170, 1.810, 0.072, 0.040),
            (1.196, 1.806, 0.024, 0.014),
        ];
        self.limb_is(Limb::Jaw);
        self.shut_jaw(&rows, Hide::Cracks, (coat.skin * 1.55, coat.pale * 1.25));
        // What is seen in it when it opens: a floor, a tongue and a few teeth.
        let gum = Vec3::new(0.110, 0.022, 0.020);
        let mut last: Option<[u32; 3]> = None;
        for (x, y, wide, _) in rows {
            let row = [-0.90f32, 0.0, 0.90].map(|z| {
                let low = if z == 0.0 { 0.016 } else { 0.006 };
                self.bare(
                    Vec3::new(x, y - low, z * wide),
                    gum * (1.0 - 0.85 * z.abs()) * smooth(1.19, 1.08, x),
                )
            });
            if let Some(l) = last {
                self.join(&l, &row);
            }
            last = Some(row);
        }
        self.limb(
            &[
                (Vec3::new(0.700, 1.842, 0.0), 0.030),
                (Vec3::new(0.860, 1.856, 0.0), 0.030),
                (Vec3::new(1.000, 1.838, 0.0), 0.022),
                (Vec3::new(1.110, 1.812, 0.0), 0.0),
            ],
            6,
            Hide::Bare,
            (gum * 1.1, gum * 1.9),
            None,
        );
        for (x, y, z) in [
            (1.130, 1.816, 0.052),
            (1.060, 1.828, 0.078),
            (0.960, 1.846, 0.094),
        ] {
            for s in [-1.0f32, 1.0] {
                self.fang(Vec3::new(x, y - 0.004, z * s), -0.030);
            }
        }
        self.limb_is(Limb::Head);
        for s in [-1.0f32, 1.0] {
            // The line of the mouth, long, and turned up behind.
            let lip: Vec<(Vec3, f32)> = [
                (1.214, 1.816, 0.006, 0.007),
                (1.165, 1.815, 0.09, 0.0095),
                (1.045, 1.834, 0.11, 0.0095),
                (0.935, 1.856, 0.123, 0.0095),
                (0.85, 1.867, 0.15, 0.0095),
                (0.775, 1.872, 0.182, 0.009),
                (0.695, 1.892, 0.196, 0.002),
            ]
            .map(|(x, y, z, half)| (Vec3::new(x, y, z * s), half))
            .to_vec();
            self.lips(&lip);
            // A few teeth that no lip covers. The foremost grow into fangs,
            // which pass outside the lower jaw and curve back below it.
            for (n, (x, y, z, long)) in [
                (1.120, 1.824, 0.098, 0.036),
                (0.970, 1.851, 0.119, 0.024),
                (0.880, 1.865, 0.140, 0.040),
            ]
            .into_iter()
            .enumerate()
            {
                let grown = [0.150, 0.022, 0.062][n] * kind.fangs;
                if grown < 0.012 {
                    self.fang(Vec3::new(x, y, z * s), long);
                    continue;
                }
                let long = long + grown;
                let half = 0.0095 + 0.050 * long;
                let root = Vec3::new(x, y + 0.012, s * (z + 0.55 * half));
                self.limb(
                    &[
                        (root, half),
                        (root + Vec3::new(0.10, -0.55, 0.05 * s) * long, half * 0.72),
                        (root + Vec3::new(-0.06, -1.10, 0.02 * s) * long, 0.0),
                    ],
                    6,
                    Hide::Bare,
                    (BONE * 0.70, BONE * 1.15),
                    None,
                );
            }
            // The eye under a hard brow.
            let mid = Vec3::new(0.868, 1.943, s * 0.119);
            let look = Look {
                iris: coat.iris,
                wide: if kind.race == Race::Slate { 0.66 } else { 0.80 },
                sallow: if kind.race == Race::Slate { 1.0 } else { 0.0 },
                lids: coat.back * 1.5,
            };
            self.sunk_eye(mid, 0.031, s, kind.shut, look);
            // Hers is a ridge of cartilage that juts out over it.
            let heavy = if kind.female { 1.0 } else { 0.0 };
            let ridge = |x: f32, y: f32, z: f32, half: f32, more: f32| {
                let out = more * heavy;
                let at = Vec3::new(x + 0.6 * out, y + 0.55 * out, s * (z + 0.8 * out));
                (at, half + 0.95 * out)
            };
            self.tube(
                &[
                    ridge(0.962, 1.958, 0.090, 0.009, 0.010),
                    ridge(0.896, 1.984, 0.112, 0.020, 0.018),
                    ridge(0.815, 2.002, 0.138, 0.021, 0.021),
                    ridge(0.670, 2.012, 0.168, 0.0, 0.0),
                ],
                5 + 4 * usize::from(kind.female),
                Hide::Horn,
                (coat.skin, coat.back * 1.8),
            );
            let nose = Vec3::new(1.150, 1.886, s * 0.086);
            self.tube(
                &[
                    (nose, 0.012),
                    (nose + Vec3::new(0.0, 0.0, s * 0.012), 0.008),
                ],
                5,
                Hide::Bare,
                (DARK * 0.8, DARK * 0.2),
            );
            // The ear: a hole behind the jaw.
            let ear = Vec3::new(0.655, 1.930, s * 0.168);
            self.tube(
                &[(ear, 0.024), (ear + Vec3::Z * s * 0.026, 0.017)],
                6,
                Hide::Bare,
                (DARK * 0.6, DARK * 0.2),
            );
            // Plates that end the skull, laid over each other and swept back.
            // A hood lies on them.
            if kind.hooded() {
                continue;
            }
            for (x, y, z, long, lift, half) in [
                (0.690, 2.010, 0.110, 0.140, 0.026, 0.034),
                (0.665, 1.972, 0.160, 0.160, 0.006, 0.036),
                (0.650, 1.895, 0.176, 0.140, -0.024, 0.034),
                (0.560, 1.990, 0.125, 0.130, 0.020, 0.034),
                (0.530, 1.930, 0.172, 0.130, -0.006, 0.034),
            ] {
                let root = Vec3::new(x, y, z * s);
                let tip = root + Vec3::new(-long, lift, s * 0.050);
                self.tube(
                    &[(root, half), (root.lerp(tip, 0.5), half * 0.75), (tip, 0.0)],
                    5,
                    Hide::Horn,
                    (coat.skin * 0.9, coat.back * 1.6),
                );
            }
        }
    }

    /// The fin on its back. Hers is the great one.
    fn fin(&mut self, kind: &Upright, coat: &Coat, spine: &[Rib]) {
        let grown = if kind.female { 1.0 } else { 0.46 };
        let bump = |a: f32, m: f32, b: f32, k: f32| smooth(a, m, k) * smooth(b, m, k);
        let ink = kind.web(coat);
        let rows = std::cell::Cell::new(0);
        // Between which cuts, on how many rays, how long they are, how far
        // they lean back, how deep the web hangs between them, how far off
        // the middle it stands, and how far it waves.
        type Row<'a> = (
            (f32, f32),
            usize,
            &'a dyn Fn(f32) -> f32,
            f32,
            f32,
            f32,
            f32,
        );
        let mut row = |((from, to), many, high, lean, sag, off, wave): Row| {
            rows.set(rows.get() + 1);
            let rays: Vec<(Vec3, Vec3)> = (0..=many)
                .map(|n| {
                    let cut = from + (to - from) * n as f32 / many as f32;
                    let up = (1.0 - off * off).abs().sqrt();
                    // Below the middle, if it is told to stand under.
                    let to = if off.abs() > 1.0 {
                        (0.0, -1.0)
                    } else {
                        (off, up)
                    };
                    let (at, along, out) = Self::on(spine, cut, to);
                    let own = kind.ray(n, rows.get());
                    let side = if n % 2 == 0 { wave } else { -wave };
                    let way = out - along * lean + Vec3::Z * side;
                    let long = high(cut) * grown * own;
                    (at - out * 0.012, at + way.normalize() * long)
                })
                .collect();
            self.web(&rays, sag, Vec3::Z * 0.012, (ink[0], ink[1]), false);
            rays
        };
        // Under a hood and a cloak it is laid flat, but not on the tail.
        let fin = match kind.fin {
            Fin::Paddle => Fin::Paddle,
            _ if kind.hooded() => return self.keel(spine, 2..9, 0.06, coat.back * 1.5),
            fin => fin,
        };
        match fin {
            Fin::Scutes => {
                let tint = if kind.female {
                    coat.back * 1.5
                } else {
                    ink[0] * 0.6
                };
                let from = self.corners.len();
                self.keel(spine, 2..SKULL, 0.12 + 0.13 * grown, tint);
                // There is no web to draw on: whole scutes wear the figure.
                let figure = Figure::new(kind.own);
                let of = kind.web(coat)[2];
                let worn = &mut self.corners[from..];
                let many = worn.len().div_ceil(SCUTE);
                for (n, scute) in worn.chunks_mut(SCUTE).enumerate() {
                    let at = (n as f32 + 0.5) / many as f32 * 2.0 - 1.0;
                    let much = figure.at(at, 0.55, false);
                    for c in scute {
                        c.tint = c.tint.lerp(of * 1.2, 0.9 * much.x) * (1.0 - 0.75 * much.y);
                    }
                }
            }
            Fin::Sail => {
                let high = |k: f32| 0.03 + 0.50 * bump(4.5, 12.0, 18.5, k).powf(0.7);
                row(((5.0, 18.0), 13, &high, 0.10, 0.07, 0.0, 0.0));
            }
            Fin::Blades => {
                // The foremost rays are the longest, and lean the most.
                let blade = |from: f32, to: f32, k: f32| ((k - from) / (to - from)).clamp(0.0, 1.0);
                let high = |k: f32| 0.02 + 0.50 * blade(10.6, 15.4, k).powf(1.5);
                row(((10.6, 15.4), 5, &high, 1.25, 0.10, 0.0, 0.0));
                let high = |k: f32| 0.02 + 0.36 * blade(3.4, 6.6, k).powf(1.5);
                row(((3.4, 6.6), 4, &high, 1.25, 0.10, 0.0, 0.0));
            }
            Fin::Spines => {
                let high = |k: f32| 0.10 + 0.52 * bump(1.0, 13.5, 21.0, k);
                for (root, tip) in row(((5.0, 18.5), 9, &high, 0.45, 0.80, 0.0, 0.10)) {
                    let way = tip - root;
                    let bone = if kind.female { BONE * 0.8 } else { ink[2] };
                    let long = way.length() * 1.10;
                    let ink = (coat.back * 1.6, bone);
                    self.quill(root, way.normalize(), long, 0.018, Hide::Horn, ink);
                }
            }
            Fin::Twin => {
                let high = |k: f32| 0.03 + 0.33 * bump(4.0, 13.5, 19.5, k);
                for off in [-0.62, 0.62] {
                    row(((6.0, 18.0), 9, &high, 0.55, 0.20, off, 0.0));
                }
            }
            Fin::Ribbon => {
                let high = |k: f32| 0.13 * smooth(0.0, 2.0, k) * smooth(20.0, 18.0, k) + 0.02;
                row(((0.6, 19.5), 24, &high, 0.35, -0.04, 0.0, 0.55));
            }
            Fin::Crest => {
                let high = |k: f32| 0.05 + 0.60 * bump(13.8, 18.2, 22.6, k).powf(0.6);
                row(((14.6, 21.6), 8, &high, 0.85, 0.24, 0.0, 0.0));
            }
            Fin::Paddle => {
                let high = |k: f32| 0.02 + 0.34 * bump(0.2, 3.0, 8.6, k).powf(0.7);
                row(((0.6, 8.2), 8, &high, 0.60, 0.05, 0.0, 0.0));
                // Below it is as deep as the ground lets it.
                let high = |k: f32| 0.01 + 0.20 * bump(2.6, 5.2, 7.8, k);
                row(((2.8, 7.6), 5, &high, 0.60, 0.05, 2.0, 0.0));
            }
        }
        if kind.fin != Fin::Scutes {
            self.keel(spine, 2..SKULL, 0.035, coat.back * 1.5);
        }
    }

    /// His frill: skin on long rays from behind the jaws, open above, where
    /// the crest of the head runs through. Shut it lies back along the neck.
    fn frill(&mut self, kind: &Upright, coat: &Coat, spine: &[Rib]) {
        let own = |k| lot(k, (kind.own & 0xffff) ^ (9 << 24));
        // Always one in the middle, under the chin.
        let many = 11 + 2 * (own(1) * 3.99) as usize;
        let open = 0.42 + 1.02 * kind.frill;
        let rays: Vec<(Vec3, Vec3)> = (0..many)
            .map(|n| {
                let f = n as f32 / (many - 1) as f32;
                // From one side of the nape down under the throat.
                let turn = 1.02 - f * (std::f32::consts::PI + 2.04);
                let (up, aside) = turn.sin_cos();
                let (at, along, out) = Self::on(spine, 18.9, (aside, up));
                // Longest to the sides, shortest under the chin.
                let long = 0.345 + 0.085 * aside.abs() - 0.035 * (-up).max(0.0);
                let long = long * kind.ray(n, 40);
                // Pleated: every other ray stands further forward.
                let open = open + if n % 2 == 0 { 0.10 } else { -0.10 };
                let (s, c) = open.sin_cos();
                (at - out * 0.030, at + (out * s - along * c) * long)
            })
            .collect();
        let sag = 0.02 + 0.20 * own(2);
        let slack = -Self::rib(spine, 18).1 * 0.030;
        let ink = kind.web(coat);
        self.web(&rays, sag, slack, (ink[0], ink[1]), true);
        // Its edge is a comb of small points, one on each ray and one on the
        // skin between.
        for pair in rays.windows(2) {
            for between in [false, true] {
                let (root, tip) = if between {
                    let root = (pair[0].0 + pair[1].0) * 0.5;
                    let tip = (pair[0].1 + pair[1].1) * 0.5;
                    (root, tip.lerp(root, sag) + slack)
                } else {
                    pair[0]
                };
                let way = (tip - root).normalize();
                let ink = (ink[0] * 0.6, coat.pale);
                self.quill(tip - way * 0.012, way, 0.036, 0.010, Hide::Horn, ink);
            }
        }
    }

    /// Ribs that show through the skin of a starved one.
    fn ribs(&mut self, coat: &Coat, spine: &[Rib], much: f32) {
        for s in [-1.0f32, 1.0] {
            for n in 0..5 {
                let cut = 10.7 + 0.62 * n as f32;
                let places: Vec<(Vec3, f32)> = [1.00f32, 0.60, 0.20, -0.15, -0.50]
                    .iter()
                    .enumerate()
                    .map(|(k, turn)| {
                        let (up, aside) = turn.sin_cos();
                        // They run down and forward.
                        let cut = cut + 0.45 * (k as f32 - 1.5) * 0.35;
                        let (at, _, out) = Self::on(spine, cut, (aside * s, up));
                        let end = if k == 0 || k == 4 { 0.20 } else { 1.0 };
                        (
                            at - out * (0.012 + 0.012 * (1.0 - end)),
                            0.0260 * much * end,
                        )
                    })
                    .collect();
                let ink = (coat.skin * 1.1, coat.skin.lerp(coat.pale, 0.55));
                self.limb(&places, 6, Hide::Cracks, ink, None);
            }
        }
    }

    /// Hangs it on the bones it moves with, and makes it taller or smaller,
    /// from the ground up.
    pub(super) fn rigged(mut self, mut rig: Rig, tall: f32) -> Self {
        let mut limbs = self.limbs.iter().peekable();
        let mut limb = Limb::Trunk;
        for (n, c) in self.corners.iter().enumerate() {
            while let Some((_, next)) = limbs.next_if(|(from, _)| *from <= n) {
                limb = *next;
            }
            rig.hang_on(limb, c.at);
        }
        for c in &mut self.corners {
            c.at *= tall;
        }
        self.rig = Some(rig.scaled(tall));
        self
    }

    /// An upright monitor, in metres, standing on the ground, its head
    /// towards x.
    pub fn upright(kind: &Upright, crunched: bool) -> Self {
        let coat = &kind.coat();
        let spine = &kind.spine();
        let stuff = &Stuff::of(kind);
        let mut b = Self {
            crunched,
            ..Self::default()
        };
        let sides = if crunched { (8, 4) } else { (14, 6) };
        // Back and flanks in plates, the belly in bands.
        b.limb_is(Limb::Trunk);
        b.mantle(spine, (0.16, 0.84), sides.0, |k, s| {
            let top = smooth(-0.2, 0.85, s);
            let base = coat.skin.lerp(coat.back, top);
            // The skull is worn paler than the rest, the throat rusty; the
            // tail and the back have dark saddles.
            if k >= SKULL {
                let ridge = smooth(0.60, 0.80, s) * smooth(0.98, 0.85, s);
                let under = 1.0 - ((s - 0.34).abs() / 0.28).min(1.0);
                let tint = base.lerp(coat.pale, 0.55 + 0.55 * ridge) * (1.0 - 0.60 * under);
                return (Hide::Cracks, tint, 0.0);
            }
            let saddle = if k % 3 == 0 { 0.45 } else { 1.0 };
            let neck = smooth(NECK as f32 - 2.0, SKULL as f32, k as f32);
            let tint = base.lerp(coat.rust, 0.45 * neck * (1.0 - top));
            (Hide::Cracks, tint * (1.0 - (1.0 - saddle) * top), 0.0)
        });
        let belly = |k: usize, s: f32| {
            if k > SKULL {
                // The roof of the mouth, dark towards the lips.
                let red = Vec3::new(0.085, 0.018, 0.017);
                let deep = smooth(-0.72, -0.96, s) * smooth(28.0, 25.0, k as f32);
                return (Hide::Bare, (DARK * 0.6).lerp(red, deep), 0.0);
            }
            let shade = if (10..13).contains(&k) { 0.62 } else { 0.92 };
            let neck = smooth(NECK as f32 - 2.0, SKULL as f32, k as f32);
            let tint = coat.skin.lerp(coat.pale, smooth(-0.45, -0.9, s));
            (Hide::Bands, tint.lerp(coat.rust, 0.35 * neck) * shade, 0.0)
        };
        b.mantle(spine, (-0.16, 0.16), sides.1, belly);
        let from = b.corners.len();
        b.muzzle(kind, coat);
        for c in &mut b.corners[from..] {
            c.at += kind.hang();
        }
        b.webs = Some(Webs {
            own: kind.own,
            spots: kind.web(coat)[2],
        });
        b.begin(Part::Webs);
        b.fin(kind, coat, spine);
        if !kind.female && !kind.hooded() {
            b.frill(kind, coat, spine);
        }
        b.begin(Part::Body);
        let weave = kind.garb.map(|garb| Weave::new(garb, kind.own));
        b.weave = weave;
        // Under a robe no rib is seen.
        // The grey ones have them however fat they grow, if only under it.
        let ribs = stuff.ribs();
        if (ribs > 0.3 || kind.race == Race::Slate) && kind.robed().is_none() {
            b.ribs(coat, spine, ribs.max(0.02));
        }
        let wider = stuff.wider();
        if let (Some(garb), Some(weave)) = (kind.robed(), &weave) {
            b.robe(kind, garb, weave, spine, wider);
            b.begin(Part::Body);
        }
        if let (Some(garb), Some(weave), true) = (kind.garb, &weave, kind.female) {
            // The thicker the thighs, the wider it is cut.
            let thigh = stuff.limb(0.156, Some(Site::Hips), Layer::Fat) / 0.156;
            b.loincloth(kind, garb, weave, spine, (thigh - 1.0) / 0.30);
            b.begin(Part::Body);
        }
        let mut arms = [None; 2];
        for s in [-1.0f32, 1.0] {
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z * s);
            let side = usize::from(s > 0.0);
            b.limb_is(Limb::Leg(side));
            let (leg, step) = leg_at(s);
            b.plated(
                &Self::fleshed(stuff, &leg, Layer::Fat, of_leg),
                9,
                2.8,
                (coat.skin, coat.skin * 0.72),
            );
            b.limb_is(Limb::Foot(side));
            for (turn, long) in [
                (-0.50f32, 0.175f32),
                (0.0, 0.215),
                (0.50, 0.185),
                (2.75, 0.080),
            ] {
                let turn = turn * s + 0.10 * s;
                let out = Vec3::new(turn.cos(), 0.0, turn.sin());
                let root = at(0.010 + step, 0.050, 0.252) + out * 0.030;
                let mid = root + out * long * 0.55 + Vec3::Y * 0.012;
                let end = root + out * long - Vec3::Y * 0.012;
                b.plated(
                    &[(root, 0.040), (mid, 0.040), (end, 0.028)],
                    7,
                    4.0,
                    (coat.skin * 0.75, coat.back * 1.7),
                );
                b.claw(end, out, Vec3::NEG_Y, 0.025, 0.085);
            }
            b.limb_is(Limb::Arm(side));
            let (arm, fore) = kind.arm_at(s, wider);
            let (shoulder, elbow, wrist) = (arm.shoulder, arm.elbow, arm.wrist);
            let places = kind.arm_places(s, wider);
            let from = b.corners.len();
            b.plated(
                &Self::fleshed(stuff, &places, Layer::Fat, |_| Site::Arm),
                15,
                3.4,
                (coat.skin, coat.skin * 1.30),
            );
            // Dark behind and above, as the back is, and paler before and
            // within, by degrees.
            let bones = [places[1].0, shoulder, elbow, fore, wrist];
            for c in &mut b.corners[from..] {
                let near = bones
                    .windows(2)
                    .map(|w| {
                        let t = (c.at - w[0]).dot(w[1] - w[0]) / (w[1] - w[0]).length_squared();
                        c.at - w[0].lerp(w[1], t.clamp(0.0, 1.0))
                    })
                    .min_by(|a, b| a.length().total_cmp(&b.length()))
                    .expect("a bone");
                let out = near.normalize_or(Vec3::Y);
                let behind = smooth(-0.35, 0.95, -0.85 * out.x + 0.45 * out.y + 0.15 * out.z * s);
                let high = 0.70 + 0.30 * smooth(1.0, 1.45, c.at.y);
                c.tint = c.tint.lerp(coat.back, 0.94 * behind * high);
            }
            if let (Some(garb), Some(weave)) = (kind.robed(), &weave) {
                b.sleeve(kind, garb, weave, [shoulder, elbow, fore, wrist]);
                b.begin(Part::Body);
            }
            b.limb_is(Limb::Hand(side));
            // The one that is lifted is a little more shut.
            let curl = if s < 0.0 { 0.50 } else { 0.34 };
            let across = arm.palm.cross(arm.along) * s;
            b.grip(wrist, arm.along, across, arm.palm, curl, coat);
            arms[side] = Some(arm);
        }
        for c in &mut b.corners {
            if c.hide != Hide::Bare {
                c.tint = c.tint.lerp(MUD * 0.8, 0.55 * smooth(0.28, 0.0, c.at.y));
            }
        }
        let arms = arms.map(|arm| arm.expect("two arms"));
        let rig = Rig::new(kind, spine, arms);
        b.rigged(rig, 1.0 + 0.075 * kind.tall).trimmed()
    }
}
