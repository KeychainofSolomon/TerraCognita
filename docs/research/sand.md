# Sand: dunes, stripped ground, wind-cut stone

What the research says, and what this world does with it. The code is
`crates/worldgen/src/sands.rs`; it is laid on the ground by
`Planet::made_water_and_sand`. The air itself is in `wind.md`.

## Where sand comes from and goes

- The wind takes up sand where ground is dry, bare and loose, and drops it
  where it slackens. How much it can carry grows with the third power of its
  speed ([The physics of wind-blown sand and dust](https://arxiv.org/pdf/1201.4353)).
- Here that is a **ledger**, kept on cells of some 40 km: every cell takes
  up, passes on or drops, over 100,000 years. Sand comes from dry rivers and
  from soft bare rock. A test holds that what was taken is what was dropped
  and what blew into the sea.
- What was taken from shows it: the fine stuff is gone and a pavement of
  stones is left (deflation;
  [landforms of the wind](https://www.nps.gov/subjects/geology/aeolian-landforms.htm)).

## Which shape: two things decide

How much sand there is, and from how many directions the wind blows in a year
(Wasson and Hyde, *Nature* 304, 1983, page 337).

| | Little sand | Much sand |
|---|---|---|
| **One direction** | single crescents | ridges across the wind |
| **Two directions** | long ridges along the middle of the two | the same, closer |
| **Many directions** | small stars | great stars |

Here the many directions come from the belts of wind, which move north and
south with the seasons.

## The geometry, dune by dune

All of it rests on two angles: dry sand slides when it is steeper than some
33 degrees and stops at some 31. A slip face is that and nothing else, and
always flat.

**Crescents** ([Hersen and others](https://arxiv.org/pdf/cond-mat/0201103)).
With H the height, all in metres:

- wide 8.8 + 8.6 H, long 10.8 + 5.5 H, horns some 9 H;
- none is lower than about 1 m: smaller heaps blow away;
- the edge of the front, seen from above, is a parabola open down the wind
  (Sauermann and others, 2000);
- the back is a power of a cosine
  ([Kroy, Fischer and Obermayer](https://arxiv.org/abs/cond-mat/0501152));
- the horns run ahead because low parts of a dune move faster than high ones;
- one horn is often the longer.

**Ridges across the wind** are crescents that have joined. Same back, same
front; the crest swings, and its low places run ahead.

**Ridges along the wind** ([on their winding](https://arxiv.org/abs/1912.02722)).
The crest is sharp and winds. Each bend has its slip face on the lee side of
that bend, so the steep side changes from left to right and back. They sink
to nothing towards their tips.

**Stars** ([Zhang and others, 2012](https://doi.org/10.1038/ngeo1503)). Long
ridges that grew towards a middle from three or more sides, and piled up
where they meet: a pyramid, its arms sharp and winding, the faces between
them flat and as steep as sand lies. They grow up and do not travel.

**How large.** The smallest dune is as long as the wind needs to fill itself
with sand, some 25 m on Earth and longer in thin air. Great ones grow until
they feel the lid of the lower air
([Andreotti and others, 2009](https://doi.org/10.1038/nature07787)). On the
backs of great ones ride small ones.

## Wind-cut stone

Hulls (yardangs): soft rock cut into long ridges along the wind, blunt in
front and drawn out behind, 3 to 4 times as long as wide. Their height goes
with the root of their width, the way between them with the width
(Pelletier, 2018).

## What it does here

| | |
|---|---|
| Ground steeper than some 25 degrees | holds no sand |
| Small steps in the ground | are buried; what stands higher is rock, swept bare |
| Rivers, lakes, the shore | keep clear of it |
| Between dunes | stones, and hardly a plant |
| Sand that moves | next to nothing takes root |
| Colour | pale where it is young, redder the longer it lay |

## Water under it

Rain that falls on hills sinks in and creeps through the rock, more easily through sandstone than through mud. Under a desert it stands lower the further it has come. Where the wind digs down to it, digging ends, for wet sand does not blow: there is an oasis. The water's height is worked out once over the whole world (`aquifer.rs`), by what flows in and out of each cell.

## Not done

- Dunes do not travel while one plays (some metres a year on Earth).
- Fine dust that settles far off as fertile earth (loess).
- Ridges that fork: here they only run into one another.
- Salt pans where water dries up between dunes.
- Sand carried over the ground in a storm, to be seen and felt.
