# Crags: loose rock that is made where it lies

Asked by the owner, 28 December 2026. **A plan; nothing of it is built.**

In the owner's words: "the boulders feel a bit rough texture wise. they could
use refinement to bring them in line with the rest of the world"; "increase
them up to 5m meters high, and maybe 20 meters wide in either direction max
rather than having prebakeds, make them so they generate in a modular fashion,
determined by the biome they arrive in, and preexisting conditions"; "variable
from small boulders to this. you may have to adjust some of the circles to
account for that. but the idea is to naturally create very craggy landscapes";
"rock-nook type formations too. and whatever the ones are where it's a ravine
type thing or canyon (but within parameters of the boulder shapes i set)";
"collission should be kept in mind for this between boulders"; "have the
boulders take on qualities of the surrounding terrain, climate, etc".

This goes on from `loose-rock.md` and `stone-that-curls.md` and takes their
code (`hewn.rs`, `boulders.rs`, `walls.rs`); it is no system of its own.

## Rules

1. **Size:** from a stone to 5 m high and 20 m wide either way. Few great,
   many small. (Before: 7 m high, 14 wide.)
2. **Made on the spot**, out of the ground's own rock, along its own cracks.
   Only what is under about half a metre is a shared shape.
3. **Its footprint is its own outline**, not a circle.
4. **None stands in another.** They touch, lean and rest, by their true shapes.
   What would not balance lies on the ground (`steady.rs`).
5. **What is seen is what is met**, by the walker, beasts, wind and shade.
   Beasts see no rock yet.
6. **It takes from its place:** rock, layers and cracks; rain, frost, sand on
   the wind; slope; soil or sand against its foot; plants in its cracks; snow;
   waves, rivers, ash. Painted as the ground is.

## What should come of it, without being drawn by hand

| Shape | Cause |
|---|---|
| Slot, and a labyrinth of them | Cracks worn wide, by one set or two |
| Alcove | A soft bed at the foot, or salt and sand |
| Den | The gap under blocks that lean or fell |
| Jammed boulder | A block that fell into a slot and is held by both walls |
| Ledges on a thin foot; rounded stacks; splinters; a notch | Desert sandstone; wet granite; frost; the shore |

A long ravine is many crags whose slots meet, since all follow the same cracks.
Most slots that go through should be a metre wide or more.

## Known already

- The 45 shapes of now look like cut glass near by: the paint that the ground
  has does not show on them, though the drawing code asks for it. Cause not
  found yet.
- A piece of cliff takes 1 to 5 s to make on two slow cores. Crags must come
  beside the drawing, nearest first, and be measured before they are let in.

## The step after: wind between them wears them

The owner: "it'll be fun to see how our erosion system alters things too ...
since wind will funnel between boulders now".

`airs.rs` already squeezes wind through gaps among whatever is solid, in a box
of 80 m with cells of 2 m. Nothing is worn by it: `hewn.rs` and `erosion.rs`
take the country's usual wind. To do: ask the same reckoning once, for the
usual wind and in finer cells (a slot is 1 m), when a group of crags is made;
wear slots and corners by it, lay sand and snow in the lee, scour before.
Rain that runs off a great rock cuts beside it. All by the laws of
`erosion.rs`, noted there; once, not while one plays.

## Wind as far as the eye can see

The owner: "just make it as far as the eye can see". Not one box, but rings
that grow coarser: 80 m in steps of 2, 320 in 8, 1.3 km in 32, 5 km in 128,
20 km in 512, each with the cells of today's box. Measured on one slow core:
the box of 80 m takes 35 ms, one of 160 m with the same steps 160 ms, beside
the drawing. Each ring takes its wind at the edge from the next one out.
Not built.
