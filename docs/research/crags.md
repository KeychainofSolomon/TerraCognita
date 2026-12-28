# Crags: loose rock that is made where it lies

Asked by the owner, 28 December 2026. **Built on the branch `boulders`** the
same night, but for the last two parts (wind that wears, wind as far as the eye
can see). What came of it stands at the end.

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

## What the research says, and what was made of it

| Found | Made of it |
|---|---|
| A tor is what is left where cracks lie far apart: rock with many of them rots faster ([SERC](https://serc.carleton.edu/details/images/18822.html)). Many upright cracks leave small pinnacles close together, few leave great ones alone ([City of Rocks](https://www.nps.gov/places/geological-trail-station-12.htm)) | The distance between cracks decides the shape: 3 to 5 m and thick beds, a tor; the same with hardly a bed, spires |
| Cracks widened by weather cut sandstone into squares, with spires between ([USGS 1327](https://www.nps.gov/parkhistory/online_books/geology/publications/bul/1327/sec8.htm)) | A slot always lies on a crack of its mass |
| A hard cap keeps the soft rock under it, till it is undercut and falls; pillars from man's height to 45 m ([Hoodoo](https://en.wikipedia.org/wiki/Hoodoo_(geology)), [Bryce](https://livescience.com/45844-bryce-canyon-photos.html)) | Pillars of 6 to 15 m, lone ones to 27; the uppermost bed juts out |
| The foot is eaten by damp that soil holds against it, in dry country too; pedestal rocks prove no wind ([Bryan, USGS 760-A](https://pubs.usgs.gov/bul/0760a/report.pdf), [flared slopes](https://en.wikipedia.org/wiki/Flared_slope)). Sand works within the first metre ([Mushroom rock](https://en.wikipedia.org/wiki/Mushroom_rock)) | `erosion::at_the_foot`: damp everywhere but in frozen ground, and sand where it is dry |
| Boulders that hardly balance tip at 0.1 to 0.3 of the pull ([Veeraraghavan 2012](https://www.iitk.ac.in/nicee/wcee/article/WCEE2012_4468.pdf)). 261 of them measured: 1.16 m high, 1.32 wide on average ([Haddad 2010](https://ui.adsabs.harvard.edu/abs/2010AGUFMNH31B1351H)) | A loose stone lies only where it would bear 0.12. No block is more slender than would bear a quarter of the pull and a storm |
| Not every stack was an arch; many are cut off along a crack ([Caruana 2022](https://arxiv.org/pdf/2204.14253)) | Stacks stand in the shallows before a steep coast; two in three have a hole if their roof bears it |
| Rock that bears a load weathers more slowly ([Bruthans 2014](https://www.nature.com/articles/nature.2014.15590)) | Already in `hewn.rs`, which wears these too |

## How it is made

- `worldgen/outcrops.rs`. A square of 48 m may hold two groups. First a plan
  (masses along the country's cracks, what is missing from them, what came
  off), then the rock, in cells of 0.33 m near by and 0.8 m from afar, worn by
  `hewn.rs`, skinned by `walls.rs`, and so drawn as ground.
- **What is missing** is one thing, a crack that opened, with a beginning, an
  end and perhaps a roof: right through it is a slot, two ways a labyrinth, from
  one side an alcove, under a roof a den.
- **What came off is let down until something holds it.** A slab beside a wall
  is tipped until it touches; a block sinks into a slot until both walls hold
  it; a stone on a pile slips aside until its weight is over what it touches,
  or falls and is not there. None is part of what it lies on.
- **The great ones** (`outcrops/tall.rs`): tor, spires, pillars, lone pillar,
  stack, boulder on three stones. About one to a square kilometre of land.
  All of them are there up to the horizon, for as
  long as they are as large as a dot: the low ones to 5 km, the great ones to 30.
  Wide squares are one body each, coarser the farther off (`outcrops/afar.rs`).
- `boulders.rs` keeps its 45 shapes for what is lower than 1.1 m, and strews
  them round what stands. They looked like cut glass because they were painted
  in the ground's own squares of 13 cm at full strength. They have the squares
  that everything has now, and half of the strength.
- **Met as seen:** walker (`solid::footing`), wind and warmth (`solid.rs`),
  beasts (`beast/yard.rs`, `Stones`): they go round it, slip through gaps they
  fit, keep to it when they are shy, do not see through it, and are out of the
  wind behind it. Nobody is born in it.

## Measured on one slow core

A crag 0.02 to 0.21 s near by, 0.003 to 0.023 s from afar, 600 to 15,000 faces.
A great one 0.01 to 0.40 s, up to 28,000 faces. All beside the drawing. Not
measured on a graphics card.

## Weak points

- A crag goes over from coarse to fine at 120 m; it loses some rock then.
- Plants do not grow on them; green on top is painted. No snow lies thicker
  on ledges, and no sand is laid in their lee.
- Beasts go round them as round pieces, and climb none.
- The wind is felt between them in cells of 2 m, and a slot is one.
- Where a great one stands in the sea nothing tells the waves.
- A stone that balances is held by its weight when it is laid, and never moves
  again: neither storm nor blow. Balance Rock on Haida Gwaii came down in a storm
  with gusts over 100 km/h on 26 or 27 December 2026 ([CP](https://ca.news.yahoo.com/balance-rock-beloved-haida-gwaii-000310412.html));
  nobody is said to have seen it, and there were high waves.
