# Architecture

Status: **accepted**. Outcome of the review of specification v0.1. See [roadmap.md](roadmap.md) for what is built.

The specification's central idea stands: the world exists independently of what is being looked at. The changes below are what it takes to make that buildable.

## 1. Changes to the specification

### 1.1 Two-tier world generation (most important)

**Problem.** Section 6.2 says any chunk must be reproducible from its own location. Sections 8 and 9 ask for tectonics, erosion and rivers. These conflict: how much water a river carries depends on all the land upstream, possibly thousands of kilometres away. It cannot be computed from one location.

Computing everything globally at fine detail is not possible either:

| Sample spacing | Samples on an Earth-sized planet | Storage per 4-byte field |
|---|---|---|
| 4 km | 32 million | 0.13 GB |
| 1 km | 510 million | 2 GB |
| 30 m | 567 billion | 2,267 GB |

**Decision.**

1. **World atlas.** Plates, major elevation, main rivers and climate are computed once per world on a coarse global grid (starting point: 4 km) and saved to disk.
2. **Local refinement.** Everything finer is generated on demand from the atlas and the location.

**Rule.** A finer level may read coarser levels. It may never read a neighbour at its own level as "whatever happens to be loaded". Where a local process needs surroundings, such as erosion, it computes a wider margin itself and discards it. This is what makes generation order irrelevant.

**Cost.** Creating a new world has a one-time wait, and valleys finer than the atlas must be fitted to its rivers.

### 1.2 Fixed passes instead of open-ended feedback

Erosion needs rainfall; rainfall needs mountains; mountains are shaped by erosion. The order is fixed: tectonics, base elevation, rough climate, erosion, hydrology, final climate, soil, biomes, flora. No repeat-until-stable loops.

### 1.3 Streaming and observer work moves earlier

The specification puts asynchronous streaming in Phase 1 and in the first prototype, but schedules the system behind it for Phase 5. Phase 1 therefore includes a minimal version: background jobs, priority by size on screen, and cancellation. Phase 5 extends it with occlusion and prediction.

An orbit-to-ground camera also moves from Phase 6 to Phase 1, because the prototype criteria need it.

### 1.4 One relevance measure first

Eleven weighted relevance factors cannot be tuned without evidence. Start with one: how many pixels of error would be visible if this patch were not refined. Further factors are added when a measurement shows the need. States A to D remain as descriptions of the outcome.

### 1.5 The style is tested early

Artistic rendering is Phase 7, but hatching affects lighting, materials and detail transitions. Hatching that is stable while the camera travels from orbit to ground is an unsolved risk for this project. A small experiment is added at the end of Phase 1. See [art-direction.md](art-direction.md).

### 1.6 Missing from the specification

| Missing | Planned for |
|---|---|
| Water surface rendering | Phase 1 (flat sea), Phase 2 (rivers, lakes) |
| Ground height query and walking collision | Phase 1 |
| "Up" and gravity direction on a sphere | Phase 1 |
| Sun position and time of day | Phase 1 (simple), Phase 3 (seasons) |
| Basic atmosphere and haze | Phase 1 (simple), Phase 6 (full) |
| Shadows | Phase 2 |
| Memory limits per system | Phase 1 |
| Recovery when the graphics driver resets | Phase 1 |

See [world-theory.md](world-theory.md) for the full theory of generation and the performance budget.

## 2. Precision

| Situation | Smallest step |
|---|---|
| 32-bit position measured from the planet's centre | 0.5 m |
| 32-bit direction multiplied by planet radius | 0.38 m |
| 64-bit position measured from the planet's centre | about 1 nanometre |

- World positions are 64-bit. The graphics card receives only positions relative to the camera.
- Separate Rust types for planet positions and camera-relative positions, so mixing them is a compile error.
- Direct3D 12 through wgpu has no 64-bit floating-point shaders. **Authoritative terrain height is therefore computed on the CPU.** The GPU may add visual detail that nothing else depends on.

### Depth

Reversed depth in a 32-bit float buffer, near plane 0.1 m:

| Distance | Depth step |
|---|---|
| 10 km | under 1 mm |
| 1,000 km | 7 cm |
| 20,000 km | 1.8 m |

This covers ground to orbit with one projection. A logarithmic depth buffer is not needed.

## 3. Planet surface

- Six cube faces, each a quadtree, 64 x 64 squares per patch.
- Plain cube projection makes the largest cells 5.2 times the area of the smallest. A tangent-corrected projection reduces this to 1.41, so it is used.
- Level 18 patches are about 38 m wide with 0.6 m between points.
- Cracks: edge points of equal levels match exactly; finer patches take their coarser neighbour's shape towards the border; a short curtain below each edge hides what is left while ground is still loading.
- Coarse levels must be smoothed versions of fine levels, not separately sampled noise. Otherwise mountains change shape on approach.

## 4. Determinism

- Randomness is a pure function of world seed, subsystem, level and coordinates.
- Hash, noise and trigonometric functions used in generation are our own or version-pinned. The standard library does not promise identical trigonometric results on every platform. The `noise` library is not used, because an update to it could change every world.
- Tests compare generated output with stored checksums, on one thread and on many.
- Each world records its generator version. Until version 1.0, worlds from older versions may be refused with a clear message, never silently altered.

## 5. Volumetric terrain

Proposed as phase 2B, after geology: caves need rock types and groundwater to have a cause. Limestone dissolved by water gives halls and passages, lava leaves tubes, waves cut sea caves. Volumes are made only where such a cause exists.

Caves and overhangs stay out until the heightfield works. When added, they replace marked areas of the surface; they do not form a second world. Walking and rendering always use the same ground-query interface, so this can be added without changing callers.

## 6. Technology

| Part | Choice | Version checked |
|---|---|---|
| Language | Rust, stable | 1.97 |
| Graphics | wgpu, shaders in WGSL | 30.0.2 |
| Window and input | winit | 0.30.13 |
| Debug panel | egui, egui-wgpu, egui-winit | 0.38.1 |
| Vector maths | glam | 0.34.4 |
| CPU parallelism | rayon | 1.12 |
| Repeatable tangent | libm, exact version | 0.2.16 |
| Configuration | serde, toml | 1.0, 0.9 |
| Logging | tracing | 0.1 |
| Benchmarks | criterion (from Phase 1) | 0.8 |

- **wgpu 30, not 31.** The current debug panel library requires 30. Upgrade when it follows.
- Built and tested automatically on Windows and Linux.
- Direct3D 12 by default, Vulkan by a setting. Measured on the development PC; see the roadmap.
- tokio is not used; there is no networking and background threads cover disk work.

## 7. Repository structure

A crate (a separately compiled module) is added when it has real content.

| Crate | Purpose | Added |
|---|---|---|
| `app` | Window, input, settings, debug panel | Phase 0 |
| `render` | Everything that talks to the graphics card | Phase 0 |
| `coords` | Position types, camera-relative conversion | Phase 0 |
| `worldgen` | Seeds, noise, planet, terrain; later geology and climate as modules | Phase 1 |
| `streaming` | Background jobs, priorities, memory limits | Phase 1 |

`worldgen` never depends on `render`. That enforces the rule that the world exists without being drawn.
