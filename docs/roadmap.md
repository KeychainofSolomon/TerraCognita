# Roadmap

A phase is finished when it builds, its tests pass, it has been run on the Windows development PC, and its known problems are written down.

| Phase | Result |
|---|---|
| **0. Foundation** | A window with a camera, a test scene and measurements |
| **1. Planet** | A seeded planet, viewable from orbit down to walking on it, streamed in the background. Ends with a small style experiment |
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

1. Starts on the Windows PC by double-clicking.
2. Holds at least 60 frames per second in the test scene.
3. No visible shaking at Earth's radius with the correct method.
4. All automated tests pass.
5. D3D12 and Vulkan measurements are recorded.
