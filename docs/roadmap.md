# Roadmap

A phase is finished when it builds, its tests pass, it has been run on the Windows development PC, and its known problems are written down.

| Phase | Result |
|---|---|
| **0. Foundation** *(built; awaiting the run on the development PC)* | A window with a camera, a test scene and measurements |
| **1. Planet** | A seeded planet, viewable from orbit down to walking on it, streamed in the background. Ends with a style experiment, see [art-direction.md](art-direction.md) |
| **2. Geology** | World atlas: plates, mountains, erosion, rivers, rock types |
| **3. Climate** | Temperature, rain, soil, biomes, simple weather |
| **4. Flora** | Procedural plants and forests |
| **5. Observer** | Occlusion, prediction, separate budgets |
| **6. Multi-scale view** | Third-person and regional cameras, full atmosphere |
| **7. Style** | Hatching, stippling, palettes at every scale |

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

| # | Requirement | State |
|---|---|---|
| 1 | Starts on the Windows PC by double-clicking | To be confirmed on the PC |
| 2 | At least 60 frames per second in the test scene | To be confirmed on the PC |
| 3 | No visible shaking at Earth's radius | Passed automatically: 0% of pixels change with the correct method, 18.6% with the naive one |
| 4 | All automated tests pass | Passed on Windows (Direct3D 12) and Linux (Vulkan), using software drawing |
| 5 | Direct3D 12 and Vulkan measurements recorded | To be done on the PC |

### Known problems and limits

- If the graphics driver resets, the program logs it but does not recover. Planned for Phase 1.
- The graphics card time covers the scene, not the debug panel.
- The window itself, and Vulkan on Windows, have not yet been tried on Windows. The automatic build draws there without a window.
- The program is not signed, so Windows shows a warning.

## Phase 1 plan

Each step ends with something that runs.

| Step | Work | Finished when |
|---|---|---|
| 1 | Seeds, hash and noise of our own | Stored checksums match on Windows and Linux |
| 2 | Cube-sphere and patch identities | Neighbours are correct across all 12 cube edges and 8 corners |
| 3 | A whole planet at fixed detail | A globe with continents and sea, seen from orbit |
| 4 | Detail that follows the camera | Fly from orbit to the ground without cracks |
| 5 | Background generation with priorities, cancelling and a memory limit | Fast flight never freezes the picture |
| 6 | Smooth detail changes | No visible popping on a recorded flight |
| 7 | Round-planet camera and walking on terrain | Walk around the pole without the view flipping |
| 8 | Sun, haze, sky from orbit, driver reset recovery | Day and night sides visible |
| 9 | Style experiment | Test views in two palettes and one engraving style |

### How it works

- **Cube to sphere.** Six square faces are bent into a ball. A tangent correction keeps squares close to equal in size.
- **Patches.** Each face is one square that can split into four, again and again. A patch is named by face, level and position; that name alone determines its contents.
- **Heights.** Each patch is a 64 x 64 grid of heights, computed in 64-bit on the processor.
- **Borders.** Points on a shared edge are computed from the same position on the ball, so they agree exactly. Where a fine patch meets a coarse one, its extra edge points slide onto the coarse edge.
- **Detail.** A patch splits when its error would be larger than a set number of pixels. Noise finer than a patch can show is left out, so distant mountains are smoothed versions of near ones.
- **Drawing.** Each patch stores positions relative to its own centre. Only the centre is converted relative to the camera each frame.
