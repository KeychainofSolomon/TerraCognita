# Ground in other games, and what we take

Looked up on 23 December 2026, for the step that brought earth.

| Where | What it does |
|---|---|
| Common practice (Unreal's landscape materials, CryEngine's terrain layers, many write-ups) | The ground is several materials in layers. Each has a small height pattern of its own, and where two meet the higher wins: dirt shows first in the gaps and hollows of the grass, and does not fade in evenly |
| Rules by slope (many "automatic" terrain materials) | Grass on level ground; dirt where a moderate slope lets grass not cling; rock where it is steep |
| Star Citizen, planet technology 5 | Maps of geology, soil type, soil depth and nutrients beside temperature and humidity. The same textures and data that colour soil, sand and rock on the ground make the look from orbit |
| Horizon Zero Dawn (van Muijden, GDC 2017) | All vegetation placed from maps of the world while the game runs: the maps that describe the ground also say how thick each plant stands |
| Erosion without simulating it (Rune Skovbo Johansen's erosion filter, 2026; after Clay John and Felix Westin) | A noise that makes branching gullies down the slope of an input height, each point worked out by itself: stripes along the slope in cells that are blended, in octaves, each fed the slope of the one before. For the rolling ground, the step after this |

## What we take

1. **Earth is the ground; green is a thin cover on it.** One number says how closed the cover is.
2. **The cover breaks up by a pattern**, with hard edges, as a height blend does; it does not fade.
3. **Slope thins it.**
4. **One set of colours from orbit to the ground.** Ours already is one function for all distances.
5. **Plants follow the paint**, by the same rule on the processor and in the drawing code.

## Later, with geology

Soil kind from the rock beneath and soil depth from slope and age, as Star Citizen's maps have them. Then rock shows through where soil is thin, and trees need depth to root.
