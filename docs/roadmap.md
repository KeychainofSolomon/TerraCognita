# Roadmap

A phase is finished when it builds, its tests pass, it has been run on the Windows development PC, and its known problems are written down.

| Phase | Result |
|---|---|
| **0. Foundation** *(done)* | A window with a camera, a test scene and measurements |
| **1. Planet** *(in progress)* | A seeded planet, viewable from orbit down to walking on it, streamed in the background. Ends with a style experiment, see [art-direction.md](art-direction.md) |
| **2. Geology** | World atlas: plates, mountains, erosion, rivers, rock types, and the sea floor. See [research](research/geology.md) |
| **2B. Underground** *(proposed, order to be confirmed)* | Cave systems, underground rivers, overhangs and arches, where rock and water give a reason for them |
| **3. Climate** | Temperature, rain, soil, biomes, simple weather, ocean temperature and currents |
| **3B. Natural events** *(proposed)* | Earthquakes from the plates, tsunamis, eruptions, storms, rogue waves |
| **4. Flora** | Procedural plants and forests, on land and under water. See the [flora plan](flora.md) |
| **5. Observer** | Occlusion, prediction, separate budgets |
| **6. Multi-scale view** | Third-person and regional cameras, full atmosphere, diving |
| **7. Style** | Hatching, stippling, palettes at every scale |

## Next

**The planetary line's whole plan, in its order, is in [game-plan.md](game-plan.md).** What follows here is older and is kept for the items not yet taken up there.

Depth, asked for on 23 December 2026. In order of what each adds:
- **Cast shadows**: mountains and ridges throwing shadows across the land. The strongest cue for depth; a share of the frame is set aside for it and unused.
- **The air in layers**: distance in bands, each paler and bluer, not one smooth fade.
- **Depth of field, subtle, following what is looked at**: strongest when the middle of the view is close, none when it is far (a blurred distance over a wide view makes a landscape look like a model). In the telescope: sharp target, soft foreground. Off under the retro looks, whose hard pixels it would turn to mush.
- **Clouds at half size, spread over several frames**: the cure for their cost, and for the dots that few steps leave.


1. **Clouds, further.** They had body from 0.14.0 and are painted sheets now: see `research/soft-look.md`. Still to do: kinds of cloud and rain as further parts of the weather map, the cost spread over several frames if needed, then rain and snow falling, and waves that follow the local wind.
1. **Liquids as bodies** (their table and surface exist since 0.15.0). Every liquid is a liquid: the sea, lakes, swamp water, creeks, acid and tar as one system. A body fills a hollow in the terrain to a level and has a depth. Its kind sets colour, viscosity (tar barely moves, acid ripples like water), bubbling and glow. Hollows that fill are needed first; that is the smallest part of the geology step and is brought forward for this.
2. **Sun glint on the sea from orbit** is a dull tan disc. It should be silver and broken up by wind that differs from place to place.
0. **Seams for the simulated world** (asked on 23 December 2026: "will this cause trouble when we do the simulate-world-from-scratch in the final phase?"). Three things are stand-ins that a simulated history will replace. Each is to stay behind one function with one job, so that only what lies behind it changes: (a) the relief between 100 m and 10 km, a noise today, carved by rivers then; (b) the lie of the land (`ground::lie_of_the_land` and its twin), an invented pattern today, real wetness and drainage then, at which point every pool and marsh moves; (c) the soil (`earth` in `planet.wgsl`), from climate today, from rock and depth then. A simulation gives maps of limited fineness (ours: about 26 km), so fine detail stays by rule, steered by the maps.
3. **Earth, and ground that rolls** (asked for on 23 December 2026, the next step). Two things about what the land is made of. First, soil: the ground itself is to be earth, lying directly under everything that grows, with the green as a thin cover over it that thins where plants do; its kind from rock and climate (black earth, grey forest soil, red earth of the hot wet tropics, loess), its depth from slope. How other games do their ground is to be looked up first. Second, away from mountains the land is nearly flat, because nothing yet carves it between 100 m and 10 km: until rivers do, noise shaped like eroded ground is to stand in. Moss on rocks belongs here too: the rule exists since 0.22.0 (`moss` in `planet.wgsl`).
3. **Geology**, begun: plates since 0.16.0; the terrain stands on them, by way of the atlas, since 0.17.0. Open from that step: cones and craters on volcanoes, belts of more varied width, too much land under 200 m, the stall when the seed is changed, viewpoints for the new worlds. Then (see `research/next-step-geology.md`): plates by formula, then plates through time so that the world keeps a history, then rivers. The history is wanted for its own sake: see "The builders and their cities" in `world-theory.md` for what must be recorded for every place. Odd soil and crystals then follow old city sites, faults and basins.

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

**Repeated on 23 December 2026 with 0.22.0** (land with plants, 1600 x 900): the card takes 31.8 ms under Direct3D 12 and 13.9 ms under Vulkan when driving, and 5.5 against 3.9 ms over the sea. Vulkan's frames were also the more even. **Vulkan is the default since 0.23.1**; Direct3D 12 is the fallback. Why Direct3D 12 falls behind where plants are drawn is not known.

At 60 frames per second there are 16.7 ms per frame, so this test uses about a tenth of the room available.

## Phase 1 plan

Each step ends with something that runs.

| Step | Work | Finished when | State |
|---|---|---|---|
| 1 | Seeds, hash and noise of our own | Stored checksums match on Windows and Linux | Done |
| 2 | Cube-sphere and patch identities | Neighbours are correct across all 12 cube edges and 8 corners | Done |
| 3 | A whole planet at fixed detail | A globe with continents and sea, seen from orbit | Done |
| 4 | Detail that follows the camera | Fly from orbit to the ground without cracks | Done |
| 5 | Background generation with priorities, cancelling and a memory limit | Fast flight never freezes the picture | Done |
| 6 | Smooth detail changes | No visible popping on a recorded flight | Built; to be judged by eye on the PC |
| 7 | Round-planet camera and walking on terrain | Walk around the pole without the view flipping | Done |
| 8 | Sun, haze, sky from orbit, driver reset recovery | Day and night sides visible | Sun, sky, mist done. Driver recovery open |
| 8b | Time, the broken moon, tides | A day can be watched; the waterline moves; eclipses can be found | Done in 0.5.0 |
| 9 | Style experiment | Test views in two palettes and one engraving style | Colour and light: four looks to compare, in 0.6.0. Hatching was tried in 0.7.0 and rejected. 0.8.0: a retro look in four attempts (small picture, few colours, dither), to be judged |

### Requirement: detail must keep up

At 130 km/h near the ground, detail must always be ready before it can be seen. Every later phase has to pass this again.

First result, on the build machine with **one** worker (the PC has more), 10 seconds each:

| Travelling | Detail ready in time |
|---|---|
| Galloping horse, 50 km/h | Always |
| Car, 130 km/h | Always |
| Race car, 300 km/h | Always |
| Airliner, 900 km/h at 11 km | Always |
| Low jet, 1,000 km/h at 100 m | No: late in 95% of frames. The ground stays coarser for a moment; the picture does not stop |

On the development PC (11 workers, 22 December 2026) **all five** were always in time, the low jet included: 330 patches per second, and planning a frame never took more than 3.6 ms.

The benchmark in the program repeats this, and also measures a journey over the planet: landing from 3,000 km, driving, and flying low.

### Drawing the planet, measured

Development PC, version 0.3.1, 22 December 2026, average and slowest 1% in milliseconds. The budget for ground is 3.0 ms.

| Direct3D 12, 2560 x 1369 | Graphics card | Whole frame | Late detail |
|---|---|---|---|
| Landing from 3,000 km | 0.93 / 1.58 | 1.13 / 1.76 | none |
| Car, 130 km/h | 1.30 / 1.37 | 1.47 / 1.79 | none |
| Low jet, 1,000 km/h | 1.53 / 1.59 | 1.74 / 2.53 | none |

Graphics memory 1.5 GB of the 4 GB allowed; program memory 0.24 GB of 4 GB. The Vulkan run had a smaller window and cannot be compared; it was less even all the same (slowest 1% up to 3.7 ms).

### Checked automatically

- From 3 m to 300 km up, looking down shows no pixel without ground.
- A patch that has taken its parent's shape lies on it to within 1 cm.
- Drawn patches cover the ground exactly once.
- The generated world is identical on Windows and Linux.
- On Windows, a real window is resized, switched to full screen, reopened and used by script. Added after version 0.3.0 crashed when its window changed.

### Known problems and limits

- Jumping straight from orbit to the ground takes some seconds to become sharp. Flying down gives the engine more time.
- The ground has shape but no surface: no texture, stones or plants. It looks like smooth clay up close.
- Large shapes come from plates since 0.17.0; crests and hills are still layered noise. No valleys carved by rivers yet.
- Colours follow height, slope and latitude only. That is Phase 3.
- The sea has waves, surf and foam, but it is still solid: one walks on the water and floats with the waves. No diving, splashes or currents.
- One wind for the whole world, set by hand, until there is weather.
- No shadows yet. Sun and moon stand still; see the change log for day, moon and tides.
- If the graphics driver resets, the program logs it but does not recover.
- Needs a processor with AVX2 (about 2013 or later for Intel, 2015 for AMD).

### How it works

- **Cube to sphere.** Six square faces are bent into a ball. A tangent correction keeps squares close to equal in size.
- **Patches.** Each face is one square that can split into four, again and again. A patch is named by face, level and position; that name alone determines its contents.
- **Heights.** Each patch is a 64 x 64 grid of heights, computed in 64-bit on the processor.
- **Borders.** Points on a shared edge are computed from the same position on the ball, so they agree exactly. Where a fine patch meets a coarse one, its extra edge points slide onto the coarse edge.
- **Detail.** A patch splits when its error would be larger than a set number of pixels. Noise finer than a patch can show is left out, so distant mountains are smoothed versions of near ones.
- **Drawing.** Each patch stores positions relative to its own centre. Only the centre is converted relative to the camera each frame.
