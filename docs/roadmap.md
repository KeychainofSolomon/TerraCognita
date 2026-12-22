# Roadmap

A phase is finished when it builds, its tests pass, it has been run on the Windows development PC, and its known problems are written down.

| Phase | Result |
|---|---|
| **0. Foundation** *(done)* | A window with a camera, a test scene and measurements |
| **1. Planet** *(in progress)* | A seeded planet, viewable from orbit down to walking on it, streamed in the background. Ends with a style experiment, see [art-direction.md](art-direction.md) |
| **2. Geology** | World atlas: plates, mountains, erosion, rivers, rock types, and the sea floor. See [research](research/geology.md) |
| **3. Climate** | Temperature, rain, soil, biomes, simple weather, ocean temperature and currents |
| **4. Flora** | Procedural plants and forests, on land and under water |
| **5. Observer** | Occlusion, prediction, separate budgets |
| **6. Multi-scale view** | Third-person and regional cameras, full atmosphere, diving |
| **7. Style** | Hatching, stippling, palettes at every scale |

## Later directions

Not scheduled. Written down so that today's choices leave room for them.

- **History.** After the natural world exists, a coarse simulation of settlements, roads, wars and abandonment when a world is created. Ruins then stand somewhere for a reason. Inspired by the way Dwarf Fortress builds a world in layers and then gives it a past; not a copy of that game.
- **Other habitable worlds.** Different stars, gravity, tilt and water, using the same generator. See [research](research/other-worlds.md). The rule for now: Earth's values are settings, never fixed in the code.

## Phase 0 plan

| Step | Work | Finished when |
|---|---|---|
| 1 | Workspace, settings file, logging | A bad settings file gives a readable message, not a crash |
| 2 | Automatic Windows build and tests on every push | A downloadable `.exe` appears on GitHub |
| 3 | Window and graphics start-up, D3D12 or Vulkan | Card name, memory and driver are shown and logged |
| 4 | Position types and camera-relative conversion | Tests hold sub-millimetre accuracy at Earth's radius |
| 5 | Renderer with reversed depth | Test scene draws correctly, including after resizing or minimising |
| 6 | Fly camera, speed from walking to orbital | Smooth control across the whole range |
| 7 | Debug panel | CPU and GPU frame time, frame graph, memory, position |
| 8 | Precision demonstration | One key switches between the naive and correct method at Earth's radius |
| 9 | Benchmark mode | Same camera path on D3D12 and Vulkan, saved to a file |

**Test scene:** simple shapes and a grid placed 6,371 km from the world's origin. It is not a planet.

**Not in Phase 0:** terrain, noise, streaming, the planet.

### Acceptance

| # | Requirement | Result |
|---|---|---|
| 1 | Starts on the Windows PC by double-clicking | Yes |
| 2 | At least 60 frames per second | Yes: 640 with 50,000 blocks, without a limit |
| 3 | No visible shaking at Earth's radius | Automatic test: 0% of pixels change with the correct method, 18.6% with the naive one |
| 4 | All automated tests pass | Yes, on Windows (Direct3D 12) and Linux (Vulkan) |
| 5 | Direct3D 12 and Vulkan compared | Yes, see below |

### Benchmark, 22 December 2026

AMD Radeon RX 9060 XT, 1600 x 900, 50,000 blocks, one run each. Milliseconds; lower is better.

| | Direct3D 12 | Vulkan |
|---|---|---|
| Graphics card, scene, average | 1.236 | 1.242 |
| Whole frame, average | 1.562 | 1.961 |
| Whole frame, median | 1.554 | 1.449 |
| Whole frame, slowest 1% | 1.702 | 3.266 |

**Decision:** Direct3D 12 stays the default. The card works equally fast in both, but frames under Vulkan are less even. Repeat the comparison when there is real terrain to draw.

At 60 frames per second there are 16.7 ms per frame, so this test uses about a tenth of the room available.

## Phase 1 plan

Each step ends with something that runs.

| Step | Work | Finished when | State |
|---|---|---|---|
| 1 | Seeds, hash and noise of our own | Stored checksums match on Windows and Linux | Done |
| 2 | Cube-sphere and patch identities | Neighbours are correct across all 12 cube edges and 8 corners | Done |
| 3 | A whole planet at fixed detail | A globe with continents and sea, seen from orbit | Done |
| 4 | Detail that follows the camera | Fly from orbit to the ground without cracks | Next |
| 5 | Background generation with priorities, cancelling and a memory limit | Fast flight never freezes the picture | Begun: background work and cancelling |
| 6 | Smooth detail changes | No visible popping on a recorded flight | |
| 7 | Round-planet camera and walking on terrain | Walk around the pole without the view flipping | Begun: the camera flies around the planet and over the poles |
| 8 | Sun, haze, sky from orbit, driver reset recovery | Day and night sides visible | Begun: sun, night side and air |
| 9 | Style experiment | Test views in two palettes and one engraving style | |

### Known problems and limits

- The ground has one point every 10 km, so it is only meant to be seen from high up. The camera stops 5 km above it. Step 4 removes both limits.
- Continents and mountains are layered noise, not geology. That is Phase 2.
- Colours follow height and latitude only. That is Phase 3.
- Slopes are drawn steeper from far away, and the air is thicker than on Earth, so that both can be seen from orbit. Both are choices of style.
- If the graphics driver resets, the program logs it but does not recover.

### How it works

- **Cube to sphere.** Six square faces are bent into a ball. A tangent correction keeps squares close to equal in size.
- **Patches.** Each face is one square that can split into four, again and again. A patch is named by face, level and position; that name alone determines its contents.
- **Heights.** Each patch is a 64 x 64 grid of heights, computed in 64-bit on the processor.
- **Borders.** Points on a shared edge are computed from the same position on the ball, so they agree exactly. Where a fine patch meets a coarse one, its extra edge points slide onto the coarse edge.
- **Detail.** A patch splits when its error would be larger than a set number of pixels. Noise finer than a patch can show is left out, so distant mountains are smoothed versions of near ones.
- **Drawing.** Each patch stores positions relative to its own centre. Only the centre is converted relative to the camera each frame.
