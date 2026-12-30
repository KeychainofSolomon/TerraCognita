# One land: which system knows what, and what still has to be wired

Asked by the owner on 30 December 2026: "capture everything that i had you
build in regards to the systems we have, against what you have now", and
"we can do even better wiring the systems together".

Read from the code on that day (branch `boulders`, not yet saved work
included). "Knows" means that the code asks for it, not that it looks right.

## Measured

About 1,050 places spread over the land of world 1.

| | Morning | With the new relief |
|---|---|---|
| Places with a cave within 4 km | 829 of 1,045 (79%) | 860 of 1,047 (82%) |
| Caves found there | 4,385 | 4,395 |
| Squares of 1.2 km that hold a cliff with an inside | 140 (13.4%) | 185 (17.7%) |

So caves and cliffs have come along by themselves: they are looked for in the
ground that is there. Not looked at yet: whether each sits well in it.

## What is there

| System | Where | Follows the new land? |
|---|---|---|
| Cliffs, overhangs, ribs, arches, sea caves | `walls`, `hewn` | Yes: height, layers, folds |
| Ledges, shoulders, holes and swarms of hollows (porous rock) | `walls/ledges` | Yes, by kind of rock, salt and damp |
| Crags with gaps, alcoves, dens | `outcrops` | Yes, but cracks run by chance |
| Loose rock, balancing stones | `boulders`, `steady` | Yes |
| Upright cracks in slopes | `joints` | Steepness yes, direction no |
| Bands of rock, layers, folds | `rock` | Strength of folding yes, direction no |
| Caves and their openings, water in them, what stands in them | `caves`, `delve`, `aquifer`, `cavewater`, `hollows` | Yes: rock, rain, warmth, height, valley floor |
| World beneath | `beneath` | On its own, as meant |
| Rivers, lakes, waterfalls | `drainage`, `rivers`, `falling_water` | Yes, rain shadow included |
| Ravines, tablelands, lone hills | `erosion` | New; wrong on old ranges |
| Coasts | `coasts` | New |
| Volcanoes, lava, lava tubes, old volcanoes, fields of small ones | `volcano`, `flows`, `old_fires`, `cones` | Yes |
| Rifts | `rifts` | Yes |
| Sand, dunes, oases | `sands`, `oases` | Yes: rivers, ground water, wind |
| Frost, soil, plants, plants on cliffs | `frost`, `soil`, `flora`, `crags` | Yes, but with rain that no range has stopped |
| Mist | `weather` | New; the same rain |

## What is not wired

Most of it is four facts that the plates know and nobody passes on.

1. **Which way the land was pushed.** Folds in the rock are waves without a
   direction, only stronger in a range. The cracks run along three fixed
   directions of the whole world. A crag's cracks go by lot. One direction,
   asked of the plates, for all of them: ridges, folds, bands, cracks, gullies,
   and by the layers also cliffs and caves.
2. **How old the land is.** A cliff's wear is a lot between 40 and 100, the
   same beside a young range as in an ancient one. One age, for ravines,
   tablelands, cliffs, crags, boulders and soil.
3. **Rain behind a range.** Rivers reckon with it (`drainage::windward`);
   plants, soil, sand, caves, erosion and mist ask `biome::climate`, which does
   not. One rain for all.
4. **Where the ground shakes.** Quakes belong to volcanoes only. Along plate
   edges more rock should have fallen: screes, tumbled crags, slides.

## Checklist

- [x] One question to the plates: which way pushed, how hard, how long ago,
      how often. Once per world, in the kept map.
- [x] Ridges and folds along it; a second push crosses the first
- [x] Bands, cracks, gullies and crags along it
- [x] Age into ravines, tablelands, cliffs, crags, loose rock, soil
- [x] Sharper young ranges; long ridges for old ones; no tablelands there
- [x] High plateaus behind collisions
- [x] Lava plateaus
- [x] Fields of many small volcanoes (`cones.rs`)
- [x] One rain for all, with its shadow
- [x] Quakes along plate edges: more fallen rock
- [ ] Openings, alcoves, ledges and porous rock looked at in the new gorges
      and on the new coasts, sky and ground
- [ ] `congruence.rs` asks each pair above, so that it cannot come apart again
- [ ] No slower than this morning, with nothing left out

The insides of caves belong to another window. Here only what they are told
(age, rain, folds) changes; that window is to be told of it.
