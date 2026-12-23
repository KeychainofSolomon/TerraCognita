# The soft look: low fidelity, after the adventure games of 2005

The owner, 23 December 2026: "I think I'd like to go a low-fidelity route", with four pictures of Shadow of the Colossus, "ps2ish"; and to learn from Junkrunner 64, but "closer to ps2 than junk runner's n64". The pictures sent are from the 2018 remake; the original of 2005 is plainer, softer and more washed out.

**Decided the same day: this is the main look.** The program starts with it. The others stay as options. The benchmark flies its journey in it.

## How it was done then

**Shadow of the Colossus** (PlayStation 2, 2005), from an interview with its makers:

- *A sky too bright for the eye, faked.* The far scenery is masked by its depth, shrunk to 64 x 64, blended with the frame before, and laid back over the picture as a glow. So the sky spills over dark edges, and leaves a trail when the view turns.
- *Light that settles.* Stepping out of the dark, everything is white for a moment.
- *No fog.* They drew further instead.
- *Three grades of land.* Near: fine blocks of 100 m. Middle and far: coarse blocks of 600 m. Beyond: a picture, drawn from a model with a thirtieth to a hundredth of the triangles.
- *Soft shadows*: hard ones, blurred, cast by much simpler stand-ins.
- It ran at 15 to 60 frames a second, and hid that with motion blur.

**Junkrunner 64** (Nintendo 64, 2025): draws the world twice, first all that is far, a hundred times smaller, then all that is near; tiles in several grades of detail; loads while one moves. The two passes solve a lack of depth precision that we do not have. The idea underneath does help us: **far land may be far cheaper than near land.**

## What we take

| | | State |
|---|---|---|
| 1 | A picture of 448 lines, enlarged softly, without pixel edges | Built: "Soft, 2005" |
| 2 | A pale, bright sky that spills over dark edges | Built: the look "Bleached vale", with a glow of its own |
| 3 | Eyes that settle | Built earlier |
| 4 | A trail of light when the view turns | Planned |
| 5 | Far land much coarser, or as a backdrop drawn anew only now and then | Planned |
| 6 | Soft, blurred shadows from simple shapes | Planned: `shadows-and-dusk.md`; softness now suits us, so it may cost less |
| 7 | Smooth, blurred ground instead of squares | For the planetary line |
| 8 | Cliffs, trees and grass with few triangles and strong outlines | For the planetary line |

**Cost.** 448 lines are a quarter of the pixels of the benchmark's window, and a ninth of 2560 x 1369. The number of triangles stays the same; step 5 is for those. Measured only once the owner runs the benchmark.

## Asked of the planetary line

The owner asked for places like the Grand Canyon, and for waterfalls and cliffs like those in the pictures. With so few pixels, **shapes must carry the picture**, so these are proposed ahead of finer ground detail:

1. **Rivers and valleys** (step D of `next-step-geology.md`).
2. **Rock in layers, hard and soft.** Hard layers stand as walls, soft ones wear back as slopes: that makes the steps of a canyon, and cliffs. Not spelled out in any plan so far.
3. **Waterfalls** where a river crosses hard rock.
4. **Overhangs and arches** as pieces of rock set on the cliffs, since heights alone cannot fold over themselves.
5. **Soft, blurred ground** instead of squares; simple trees and grass with clear outlines.

Measured on seed 1 in 0.17.0, among 14,887 spots of land: the height differs by 55 m within 3 km at a typical spot, and by 1,230 m or more at one spot in a hundred. The greatest found: 4,000 m, on a mountain 10,650 m high, at (0.6726, 0.6196, 0.4047). Steepest slope over 10 m: 68 degrees. So there are great mountains, but no walls.

**Weak:** the ground still shows its squares; no clouds stood in the pictures taken, though this look wants a clouded sky; bushes are flat discs.

## Sources

- Zenji Nishikawa, on the graphics of "Wanda and the Colossus", with its makers, 2005: https://game.watch.impress.co.jp/docs/20051207/3dwa.htm
- On Junkrunner 64: https://www.tomshardware.com/video-games/retro-gaming/dev-showcases-seamless-massive-world-with-zero-loading-screens-on-n64-hardware-30-year-old-nintendo-retro-console-coaxed-into-draw-distances-matching-the-scale-of-skyrim
