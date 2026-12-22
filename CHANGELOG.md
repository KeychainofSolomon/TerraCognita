# Change log

A point of reference for every version. **A change is written here before it is built:** what is wrong or wanted, what will change, and how to tell that it worked. Results are added afterwards. Newest first.

## 0.4.0: sea, waves and the polar night

**Planned**

| # | Problem or wish | Change | Done when |
|---|---|---|---|
| 1 | Sea ice is a perfect, softly glowing circle, because it depends on latitude alone | Ragged edge that reaches further in shallow water, so that ice clings to coasts. A stand-in until climate decides (phase 3) | No circle can be recognised from orbit |
| 2 | Snow at night is a flat, bright shape: the base light is the same everywhere and shows no relief | Less base light, and faint moonlight from one direction. A moon in the sky | Mountains can be made out at night |
| 3 | The sea is a flat, still plate | Real wave shapes: dozens of waves added together, each moving at the speed that physics gives its length. Wind decides their size. Sharp crests, foam in strong wind, sunlight and moonlight glittering | Calm sea and storm are both recognisable at a glance |
| 4 | The sea stops dead at the coast | Waves shrink as the water gets shallow and roll onto the beach as lines of foam | Visible from a new viewpoint on a beach, key 6 |
| 5 | Waves must not depend on where the camera is | The same place and moment always have the same wave, and the processor can calculate it too. One stands and floats on the waves | Test: two cameras far apart agree on the height of a wave |
| 6 | Costs unknown | The benchmark gains a stretch over a stormy sea | Budget: 1.0 ms for water |

**Not changed:** the shape of the planet, seeds, daylight on land.

**Limits, on purpose:** wind is one setting for the whole world until weather exists (phase 3). No diving, splashes or currents. Waves do not bend around islands.

### Later: rogue waves and tsunamis

These need two different things, and the design leaves room for both.

- **Rogue waves** need nothing extra in principle: they happen when many waves peak in the same spot at once. Adding real waves together produces them by itself, rarely. To place one on purpose, the waves are timed to meet at a chosen spot and moment.
- **Tsunamis** are not large wind waves. They are very long and low at sea, as fast as an airliner (speed = square root of gravity times depth, about 200 m/s over 4 km of water), and only grow when the sea floor rises. They need our sea floor and an event that starts them. Plan: a coarse simulation of the ocean surface, run only while such an event lasts, added on top of the normal waves. Flooding of land belongs to the same step.
- Earthquakes have no phase yet. Proposed: after climate (phase 3), as **3B, natural events**: earthquakes from the plates, tsunamis, volcanic eruptions, storms.

**Seen, left for phase 2:** long parallel inlets that look stretched, probably from the bending of coastlines.

## 0.3.2: benchmark fixes

**Planned**

| # | Problem | Change | Done when |
|---|---|---|---|
| 1 | After the flights, the window stays frozen for a long time | Take the invisible travel test out of the benchmark; the visible flights already measure late detail. It remains available as `--speed-test` | The window returns right after the last flight |
| 2 | Direct3D 12 ran at 2560 x 1369, Vulkan at 1600 x 900, so they cannot be compared | Hold every run at 1600 x 900. A run whose window changes size starts over, at most five times; after that the report carries a warning | A run that is resized midway starts over and reports 1600 x 900 |
| 3 | One frame during the landing took 156 ms, at an unknown moment | Record when the longest frame of each part happened | The report shows the moment |

**Not changed:** the planet, seeds, controls, graphics, settings file.

**Result**

- 1: the benchmark ends after the last flight, and the main window continues.
- 2: a run resized to 1900 x 1200 midway started over and reported 1600 x 900.
- 3: the report shows the second at which the longest frame of each part happened.

**Also recorded, without any change to the program:** flat pictures for distant objects wait until phase 4 (see docs/flora.md); caves proposed as phase 2B (see docs/roadmap.md).

**Open:** the cause of the 156 ms frame. The window changing size at that moment is suspected, not shown.

## 0.3.1: crash on Windows

- **Problem:** the program stopped when its window was reopened after the benchmark. Windows refuses to resize the drawing area while part of the last picture is still held.
- **Changed:** the drawing area only changes between frames, with retries. The window stays open during a benchmark. The benchmark became a journey over the planet. Every build now has to pass a scripted test with a real window on Windows.

## 0.3.0: landing

- Ground detail follows the camera and is dropped behind it. Walking. Daytime sky and mist. Sharper mountains. Generator version 2: every seed gives a different world than before.

## 0.2.0: first planet

- Seeds, noise, cube-sphere, continents, seas, ice caps, night side. Generator version 1.

## 0.1.0: foundation

- Window, camera, test scene, precision demonstration, benchmark, automatic builds.
