# Shadows, shade and dusk

Reading for the next steps of the light, 23 December 2026. Of this, only the dusk is built. Figures marked "own estimate" are not from a source.

## Shadows over a whole planet

| Way | What it gives | Why or why not |
|---|---|---|
| **Shadow maps** (the scene drawn again as the sun sees it) | Sharp shadows of anything, near by | The ground has to be drawn several times more. Poor for a mountain 80 km away. Right for trees and rocks, once there are any |
| **Stored horizons** (each point knows how high the land stands around it, in every direction) | Soft shadows at any distance, for any sun, and sky light too | Proven on a whole planet (Mars) in 2025: under 1 ms on the fastest cards, 4 to 10 ms on a small notebook card. But 21 bytes a point, and working the horizons out took some 150 hours of computing for a map of 800 m a point. Our ground is made while one flies, so this does not fit |
| **Walking towards the sun** (from each point, look at the land's height in steps towards the sun) | Soft shadows from land at any distance | Needs heights around the viewer on the graphics card. Coarser heights serve further away, so few steps are enough |

**Proposed: walk towards the sun, over height maps that the graphics card makes itself.** The ground patches that are loaded anyway are drawn once from straight above, as heights, into six square maps around the viewer. Each map covers four times the width of the one before, from 2 km to some 2,000 km. About 6 MB. They are renewed only when the viewer has moved or new ground has arrived.

For each pixel, some 16 steps towards the sun, each longer than the last, each reading the map that suits its distance. The narrowest gap between the ray and the land gives the soft edge. *Own estimate: 0.5 to 1 ms on the development PC, within the 2.0 allowed.*

Why it suits us: nothing is worked out in advance; it cannot disagree with the ground, because it is the ground; valleys lie in shade at evening from peaks far outside the picture; and the same maps later serve light from the sky.

**How to tell that it works:** a mountain of known height throws a shadow as long as geometry says, for three heights of the sun. No shadow moves when only the camera moves. Shadow maps for trees and rocks wait for flora.

## Shade in hollows

Ground truth ambient occlusion darkens creases and hollows from the depth of the picture. Measured by others: 0.5 ms on a PlayStation 4 and 0.56 ms on an RTX 2060, both at 1920 x 1080. At half size it should fit the 1.0 ms for step 4 even at 2560 x 1440. It needs the depth of the scene to be kept, which is thrown away today.

## Why our dusk is grey

At sunset, about two thirds of the blue overhead comes from **ozone**, and only a third from ordinary scattering (Hulburt 1953, confirmed in 2023). Ozone swallows yellow, orange and red.

`air.rs` mixed the ozone evenly with the rest of the air. In truth it is a layer some 15 to 35 km up. After sunset the last light passes along just that layer, a very long way, and loses its orange there. With ours spread thin and low, too little was lost, and the sky turned grey.

**Done:** ozone has its own layer. The total stayed the same, so noon hardly changed. With the sun 4 degrees down, blue overhead is now about twice red. This was only half of the matter: the eye also opened too little in the dark. See `astronomy.md`.

## Sources

- Fritsch and others, "Fast Planetary Shadows using Fourier-Compressed Horizon Maps", 2025: https://elib.dlr.de/216096/1/hpg20251171.pdf
- Snyder and Nowrouzezahrai, "Fast Soft Self-Shadowing on Dynamic Height Fields", 2008: https://www.microsoft.com/en-us/research/?p=344873
- Chajdas and others, "High-Quality Shadows for Streaming Terrain Rendering", 2015: https://cs.cit.tum.de/cg/research/publications/2015/high-quality-shadows-for-streaming-terrain-rendering
- Jimenez and others, "Practical Realtime Strategies for Accurate Indirect Occlusion", 2016: https://www.iryoku.com/downloads/Practical-Realtime-Strategies-for-Accurate-Indirect-Occlusion.pdf
- XeGTAO, measurements: https://github.com/GameTechDev/XeGTAO
- Lange and others, on ozone and the blue of the sky, 2023: https://acp.copernicus.org/articles/23/14829/2023/
