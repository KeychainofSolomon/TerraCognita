//! What is painted on the skin of a body below the chin: collarbones, the
//! edges of the great muscles, ribs, the furrow of the back, knees, knuckles
//! and nails. The clay has it all in the large; paint makes it seen, the more
//! the less fat lies over it. Places are in the measure of the common man.

use super::smooth;
use super::visage::{self, spot};
use glam::{Vec2, Vec3};

/// What part of it a place is on, as it is told in the marks: where on that,
/// in metres, and which.
pub(super) const TRUNK: f32 = 0.0;
/// A limb: how far along, and how far round from before.
pub(super) const ARM: f32 = 10.0;
pub(super) const LEG: f32 = 20.0;
pub(super) const FINGER: f32 = 30.0;

/// A body has fewer dots than a face: what is drawn there is broader.
fn stroke(at: Vec2, a: (f32, f32), b: (f32, f32), half: f32) -> f32 {
    visage::stroke(at, a, b, half * 1.45)
}

/// How the body of one of them is painted.
#[derive(Clone, Copy, Debug)]
pub(super) struct Anatomy {
    pub female: bool,
    /// How far muscle shows, and ribs, from 0 to 1.
    pub shown: f32,
    pub thin: f32,
}

impl Anatomy {
    /// How much lighter or darker a place is, and how much redder.
    pub(super) fn of(&self, on: Vec3) -> (f32, f32) {
        // The trunk is told by its own place, and that is never so far aside.
        if on.z > 25.0 {
            // A nail, and red knuckles.
            let nail = smooth(0.80, 0.86, on.x) * smooth(0.16, 0.10, on.y.abs());
            let joint = smooth(0.10, 0.0, (on.x - 0.42).abs());
            return (0.30 * nail - 0.10 * joint, 0.45 * joint + 0.25 * on.x);
        }
        if on.z > 15.0 {
            return self.leg(Vec2::new(on.y, on.x));
        }
        if on.z > 5.0 {
            return self.arm(Vec2::new(on.y, on.x));
        }
        let at = Vec2::new(on.z.abs(), on.y);
        if on.x > -0.01 {
            self.front(at)
        } else {
            self.back(at)
        }
    }

    fn front(&self, at: Vec2) -> (f32, f32) {
        let much = 0.35 + 0.65 * self.shown;
        let mut light = 0.0;
        // Collarbones, with a hollow over each, and the pit between them.
        light += 0.16 * stroke(at, (0.022, 1.452), (0.128, 1.468), 0.010);
        light -= 0.20 * stroke(at, (0.034, 1.474), (0.110, 1.486), 0.013);
        light -= 0.22 * spot(at, (0.0, 1.470), (0.016, 0.018));
        if self.female {
            light -= 0.18 * stroke(at, (0.0, 1.37), (0.0, 1.27), 0.014);
            return (light, 0.05);
        }
        // The breast: lit above, and a shadow under its edge.
        light += 0.10 * much * spot(at, (0.075, 1.375), (0.060, 0.040));
        let edge = stroke(at, (0.016, 1.296), (0.078, 1.292), 0.013).max(stroke(
            at,
            (0.078, 1.292),
            (0.138, 1.345),
            0.013,
        ));
        light -= 0.34 * much * edge;
        light -= 0.24 * much * stroke(at, (0.0, 1.42), (0.0, 1.29), 0.012);
        // Down the belly: the line in the middle, those across it, and those
        // beside it, and the edge of the ribs.
        light -= 0.22 * much * stroke(at, (0.0, 1.27), (0.0, 1.05), 0.010);
        for (y, sag) in [(1.232, 0.004), (1.178, 0.002), (1.122, 0.0)] {
            light -= 0.22 * self.shown * stroke(at, (0.006, y), (0.050, y + sag), 0.010);
        }
        for y in [1.258, 1.205, 1.150, 1.095] {
            light += 0.08 * self.shown * spot(at, (0.030, y), (0.024, 0.022));
        }
        light -= 0.20 * much * stroke(at, (0.060, 1.235), (0.064, 1.060), 0.013);
        light -= 0.18 * much * stroke(at, (0.018, 1.268), (0.105, 1.165), 0.014);
        // And from the hip inward.
        light -= 0.26 * much * stroke(at, (0.118, 1.055), (0.060, 0.985), 0.014);
        // Ribs, of one who does not eat.
        let row = (at.y - 0.42 * at.x) / 0.030;
        let rib = 0.5 + 0.5 * (row * std::f32::consts::TAU).sin();
        let there = smooth(1.13, 1.18, at.y) * smooth(1.35, 1.29, at.y) * smooth(0.05, 0.08, at.x);
        light += (0.30 * rib - 0.20) * there * self.thin;
        let nipple = spot(at, (0.086, 1.320), (0.014, 0.012));
        let navel = spot(at, (0.0, 1.052), (0.010, 0.015));
        light -= 0.26 * nipple + 0.55 * navel;
        (light, 0.9 * nipple + 0.10)
    }

    fn back(&self, at: Vec2) -> (f32, f32) {
        let much = 0.35 + 0.65 * self.shown;
        let mut light = -0.26 * much * stroke(at, (0.0, 1.46), (0.0, 1.00), 0.016);
        // The two cords beside it, and the shoulder blades.
        light += 0.10 * much * stroke(at, (0.032, 1.25), (0.030, 1.03), 0.022);
        light -= 0.24 * much * stroke(at, (0.052, 1.430), (0.066, 1.300), 0.014);
        light -= 0.24 * much * stroke(at, (0.066, 1.300), (0.120, 1.325), 0.014);
        light += 0.10 * much * spot(at, (0.092, 1.375), (0.040, 0.045));
        light -= 0.16 * much * stroke(at, (0.120, 1.290), (0.060, 1.100), 0.018);
        light -= 0.20 * spot(at, (0.036, 1.002), (0.012, 0.014));
        (light, 0.08)
    }

    /// `at` is how far round, in turns from before, and how far along: 0 at
    /// the shoulder, 1 at the elbow, 2 at the wrist.
    fn arm(&self, at: Vec2) -> (f32, f32) {
        let much = 0.30 + 0.70 * self.shown;
        let at = Vec2::new(at.x.abs(), at.y);
        let mut light = 0.0;
        // Under the cap of the shoulder, and between bender and stretcher.
        light -= 0.24 * much * stroke(at, (0.0, 0.30), (0.25, 0.42), 0.09);
        light -= 0.24 * much * stroke(at, (0.25, 0.42), (0.24, 0.90), 0.07);
        light += 0.12 * much * spot(at, (0.0, 0.58), (0.16, 0.24));
        // The crook, and the point of the elbow.
        light -= 0.24 * spot(at, (0.0, 1.0), (0.17, 0.06));
        let elbow = spot(at, (0.5, 1.0), (0.17, 0.12));
        light -= 0.20 * much * stroke(at, (0.12, 1.08), (0.20, 1.60), 0.06);
        light -= 0.10 * smooth(1.8, 2.0, at.y);
        (light - 0.14 * elbow, 0.7 * elbow + 0.08)
    }

    /// The same of a leg: hip, knee, ankle.
    fn leg(&self, at: Vec2) -> (f32, f32) {
        let much = 0.30 + 0.70 * self.shown;
        let at = Vec2::new(at.x.abs(), at.y);
        let mut light = 0.0;
        // Round the knee: its cap, and the shadow about it.
        let cap = spot(at, (0.0, 1.0), (0.13, 0.070));
        light += 0.14 * cap;
        light -= 0.24 * stroke(at, (0.15, 0.90), (0.16, 1.06), 0.06);
        light -= 0.22 * stroke(at, (0.0, 1.10), (0.13, 1.08), 0.05);
        light -= 0.24 * spot(at, (0.5, 1.0), (0.18, 0.08));
        // The shin, and the lower edge of the calf.
        light += 0.13 * stroke(at, (0.03, 1.16), (0.02, 1.85), 0.06);
        light -= 0.24 * much * stroke(at, (0.5, 1.52), (0.32, 1.44), 0.07);
        light -= 0.18 * much * stroke(at, (0.5, 1.10), (0.5, 1.45), 0.05);
        light -= 0.20 * spot(at, (0.36, 1.92), (0.10, 0.10));
        (light, 0.65 * cap + 0.06)
    }
}
