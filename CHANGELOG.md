# Change log

A point of reference for every version. **A change is written here before it is built:** what is wrong or wanted, what will change, and how to tell that it worked. Results are added afterwards. Newest first.

## Next: polar night

**Planned, not built yet.** Seen from above the south pole in winter, in version 0.3.1.

| # | Problem | Change | Done when |
|---|---|---|---|
| 1 | Sea ice is a perfect, softly glowing circle, because it depends on latitude alone | Ragged edge that reaches further in shallow water, so that ice clings to coasts and leaves open water. A stand-in until climate decides (phase 3) | No circle can be recognised from orbit |
| 2 | Snow at night is a flat, bright shape: the base light is the same everywhere and shows no relief | Less base light, and faint moonlight from one direction | Mountains can be made out at night; night land is clearly darker than land at dusk |

**Not changed:** the shape of the planet, seeds, daylight, speed (at most 0.1 ms more per frame).

**Seen, left for phase 2:** long parallel inlets that look stretched. Probably the bending of coastlines pulling too hard in places. Plates and rivers replace these shapes.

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
