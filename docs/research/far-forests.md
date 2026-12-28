# Forests and boulders seen from high up

The owner: "terrain defining objects should be able to be seen from much higher
up than they are now", "a boulder or forest should not load it only when i'm
2000m up flying down", "obviously accounting for optimisation AND good looks",
"minimal compromise on detail". Built in 0.47.0, but for the raised ground of point
5: at fourteen kilometres a wood is two dots high.

## How it was

Plants stand on patches up to 64 cells (some 150 m) wide, and are drawn out to
0.8 times the quality times that: roughly half a kilometre. Beyond, the ground is
only coloured as wooded. In a picture near a wood, 40,000 plants took 5,900 calls.

## What others do

- Near trees whole, further ones as pictures of themselves, the whole forest laid
  into the ground beyond that.
- Of many small things a random share is kept, each made larger by what is left
  out, so that together they cover as much as before (Pixar, "stochastic
  simplification of aggregate detail").
- How Star Citizen does it is not published in any detail that could be found.

## The plan

1. **The same trees, fewer of them.** Wider patches (300 m, 600 m, 1.2, 2.4 and
   4.9 km) carry trees too: those whose own lot lies under a share that is
   quartered with each step. A tree of a wide patch is therefore always one that
   stands there on the finer one as well: nothing jumps, trees only come between.
   The lot is asked before the climate, so that the many left out cost nothing.
2. **As much forest as before.** Each stands for those left out: it is drawn wider
   by the root of how many, not higher, for the skyline must stay where it is.
3. **A simple body.** Four crowns of flat faces for a clump, broad or pointed.
   (Planned as two crossed pictures; from above those are two lines.) One call for
   each sort and patch, some hundreds in all. All patches in one call: later, if the
   benchmark asks for it.
4. **They grow in.** A patch slides from the coarser one's shape over a stretch of
   distance (`morph`). Trees that are only on the finer one grow with the same
   number, and those on both shrink to their own width.
5. **Beyond the last,** the ground is raised by the height of the wood on it, and
   coloured as now. So a forest has an edge from any height.
6. **Boulders** by the same rule, from the largest down: one is drawn as long as it
   is wider than a dot or two.

## What it may cost

No more than 2 ms on the development PC from any height, and no more memory than
100 MB. Measured before and after with "Airliner benchmark.bat". If it does not
fit, fewer trees far off, never a nearer end to them.

## How to tell that it is right

- From 1, 3 and 10 km up, the share of the picture that is wood is the same with
  far trees and with near ones only, within a tenth.
- Flying down from 10 km, no tree appears within less than a second, and none
  moves.
- The same trees stand there on every computer.
