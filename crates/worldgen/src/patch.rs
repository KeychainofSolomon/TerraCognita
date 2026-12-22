//! One square of ground, worked out point by point.

use crate::cube::PatchId;
use crate::terrain::Planet;
use glam::DVec3;

/// Squares along one side of a patch.
pub const PATCH_CELLS: u32 = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfacePoint {
    /// Metres from the patch centre. Under water, this is the sea surface.
    pub offset: [f32; 3],
    /// Direction the ground faces. Under water, this is the sea floor's.
    pub normal: [f32; 3],
    /// Metres above sea level; negative under water.
    pub height: f32,
}

#[derive(Clone, Debug)]
pub struct PatchData {
    pub id: PatchId,
    /// Metres from the planet's centre.
    pub center: DVec3,
    /// Rows of `PATCH_CELLS + 1` points.
    pub points: Vec<SurfacePoint>,
}

impl PatchData {
    pub fn generate(planet: &Planet, id: PatchId) -> Self {
        let center = id.direction(1, 1, 2) * planet.radius;
        let spacing = PatchId::spacing(id.level, PATCH_CELLS) * planet.radius;
        let mut points = Vec::with_capacity(((PATCH_CELLS + 1) * (PATCH_CELLS + 1)) as usize);
        for j in 0..=PATCH_CELLS {
            for i in 0..=PATCH_CELLS {
                let direction = id.direction(i, j, PATCH_CELLS);
                let h = planet.height(direction, spacing);
                points.push(SurfacePoint {
                    offset: (direction * (planet.radius + h.value.max(0.0)) - center)
                        .as_vec3()
                        .to_array(),
                    normal: planet.normal(direction, h).as_vec3().to_array(),
                    height: h.value as f32,
                });
            }
        }
        Self { id, center, points }
    }

    /// Corner numbers of every triangle, the same for all patches.
    pub fn triangles() -> Vec<u16> {
        let row = PATCH_CELLS as u16 + 1;
        let mut out = Vec::with_capacity((PATCH_CELLS * PATCH_CELLS * 6) as usize);
        for j in 0..PATCH_CELLS as u16 {
            for i in 0..PATCH_CELLS as u16 {
                let a = j * row + i;
                out.extend([a, a + 1, a + row + 1, a, a + row + 1, a + row]);
            }
        }
        out
    }
}
