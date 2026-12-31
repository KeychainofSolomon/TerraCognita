# Tectonics: the plates, their history and the tool that watches them

Built on 30 December 2026 on the branch `boulders`, at the owner's word. Files of the
planetary line were changed for it: `plates.rs`, `terrain.rs`, `tests/world.rs`; and
`window.rs`, `panel.rs`, `main.rs`, `build.yml` by a few lines each.

## What happens when a world is made

1. **One continent**, 256 million years ago: as large as all continents together, its
   edge wandering, welded together from old pieces (`plates.rs`, terranes). Round it one
   ocean of five to seven plates. (`docs/astronomy.md`: the moon breaks at that time.)
2. **128 steps of 2 million years** (`drift.rs`), on cells some 57 km wide. In each:
   - every plate is pulled by the floor that dives at its edges, the harder the older
     that floor is; drawn towards trenches that dive under it; pushed off ridges; held up
     where continents meet; held back by its size, continents more;
   - gaps fill with new floor; where two plates lie on one place the heavier goes down:
     floor under continent, old floor under young;
   - over what goes down volcanoes pile up a range or a row of islands, and in time new
     continent; where continents meet, a broad range;
   - continents tear at their times, along the seams of the old pieces, about a point off
     one end, as a zip; some rifts give up; now and then a strip of land stays behind in
     the new sea; plates that have pressed on each other long enough become one;
   - high mountains wear down fast, their stumps slowly; the rims of continents sink;
     small seas with land all round fill up; hot spots leave volcanoes on what slides over.
3. **Today is read off** by formula (`Plates::at`): distance to edges, how two plates meet,
   the floor's age and so its depth, ranges by height and by how long they have rested,
   shelves wide where the edge has sunk in peace and narrow where ranges rise. Every rock
   knows where it lay in the one continent, so old seams and the bends of coasts that were
   torn apart still match across the sea.

It is stepped once and kept (`rivers` folder beside the program, files `.drift`), as the
rules allow for what cannot be had by formula. The same seed gives the same history.

## Old volcanoes (`old_fires.rs`)

Every volcano that a hot spot left, and those along coasts under which floor once dived.
How fast each part wears is one law in `erosion.rs` (`outlasts`); rain and rivers cut what
is left like all ground.

| Million years out | On land | In the sea |
|---|---|---|
| under 6 | a mountain, its crater open to one side | an island being planed off |
| 6 to 30 | a tower, the plug of its throat, and walls of rock that ran out from it | in warm water a reef round it, then a ring with a lagoon |
| 30 to 140 | a ring of hills round a knot of granite | drowned, with a flat top |

## Folds, high plateaus, sheets of lava (30 December 2026, later)

**Folds.** Where a plate piles rock on another, the way of the push is written into that rock
and goes with it. So are the pushes that joined the pieces of the first continent. A push
another way, more than 25 million years after the last, starts new folds and keeps the
old ones beside them. In the end one number is worked out for the whole world: it grows by
one kilometre for each that one goes the way of the push, as nearly as can be
(`drift/grain.rs`). Its lines run along the folds, so waves in it are folds that bend with
their range (`folds.rs`): some 12 km apart, those of an older push 19.

**Plateaus.** Rock piled over 4 km is warm and soft below, flows out under the land behind and
lifts it. High land that lies level for hundreds of kilometres has fewer peaks.

**Sheets of lava.** A fire from the greatest depth begins with a flood. Its oldest mark on land
is where the sheets lie; some older ones are strewn over the first continent.

**What the atlas now holds** beside the plates' heights: all this, the rain with its shadows,
how much the ground shakes, and why the soil is odd. It is 23 numbers to a square of 26 km,
about 80 MB. Ground close by is read from a grid sixteen times as fine, which is worked out
square by square where somebody stands (`Atlas::near`).

## The tool

- **In the program:** the panel, "Tectonics monitor". A map of the whole world with you on
  it, by land, plates, age of the floor, mountains young and old, volcanoes; closer maps
  about you; a slider back to the one continent; what the plates do under your feet or the
  mouse; and, at a press, this world measured against the Earth.
- **As a page:** double-click `Tectonics of this world.bat`, or `--tectonics`. It writes the folder `tectonics`:
  the page, all maps, and `all-runs.csv`, one line for each run, so that a change of the
  engine shows as numbers that moved.
- **For who builds:** `cargo run --release -p tc-worldgen --example tectonics -- 7 out`,
  with `<north> <east> <km>` behind it for the land about one place.

All three read `crates/worldgen/src/tectonics.rs` and nothing else.

It also looks for **shapes that do not look grown**, and says where the worst is: coasts
and plate edges as straight as a ruler, steps in quiet land and sea floor, combs, lace,
lone holes, deep seas shut in by land, lands as round as a coin, volcanoes in even rows.


## What was measured

Worlds 1, 7 and 3, by the tool itself:

| | 1 | 7 | 3 | Earth |
|---|---|---|---|---|
| Land, in 100 of the globe | 34.8 | 34.1 | 33.1 | 29.2 |
| Largest land | 18.7 | 11.8 | 17.2 | 15.6 |
| Lands over 1 in 100 | 4 | 6 | 5 | 4 |
| Islands over 30,000 km2 | 11 | 20 | 15 | 40 |
| Mean height of the land, m | 779 | 803 | 689 | 840 |
| Shallow sea, in 100 of the globe | 3.2 | 3.6 | 4.3 | 5.5 |
| Plates | 17 | 15 | 13 | 15 |
| Speed of the sea floor, cm a year | 4.8 | 4.0 | 3.6 | 5.5 |
| Mean age of the floor, million years | 66 | 69 | 93 | 64 |
| Edges that part, with cross faults, 1000 km | 145 | 110 | 106 | 115 |
| Edges where one dives, 1000 km | 105 | 98 | 96 | 69 |
| Edges where continents meet, 1000 km | 7.6 | 13 | 5.7 | 23 |

What counts as "may be so" in the tool is a judgement, set by us round the Earth's value.
Three limits were widened after looking at what they pointed to: cross faults are counted
with ridges, the front of a range is a real step, and ten large islands are enough.

## Weak points

- Cells are 57 km wide. A narrow sea, a small plate or a bend in an edge below that is not in
  the history; noise and formulas fill it in.
- The strengths of the forces are tuned until speeds and lengths are near the Earth's. Which
  way things go follows from them; how strong each is, is an estimate.
- Large islands are too few, land is some 4 in 100 of the globe too much, and continents
  meet less than on the Earth.
- Ranges stand mostly along coasts, over trenches. So few rivers are older than their ranges:
  4 to 7 cells of gorge on the worlds tried.
- The sea stands at one height through all of history, and ice does not press land down.
- A world without moving plates (as Mars) keeps one lid; other ways are not built.

- Folds are all of two widths, and stand upright: none leans over, and no sheet of rock has been
  pushed over another, as in the Alps.
- Fields of small volcanoes (`cones.rs`) are laid by the plates alone. So about a quarter of the
  cones stand in country of ice, because land that is fed from below is mostly high ranges
  (13 in 100 of all land is ice, 29 in 100 of land fed from below): there they are mounds under
  the ice, and the table mountains that fire makes under ice are not built. Rivers are laid
  before the cones are seen, so a valley may cut through one. None erupts: they are land.
- Between a coarse mesh and a fine one the bays of a steep coast may lie some metres to tens of
  metres apart in height (one place in a hundred over 14 m), as the finer grid takes over.

Seen on the way, older than this work and not mended:

- `caves::tests::a_lump_far_from_any_wall_is_all_one` fails on the new world: in a cave of
  gypsum halls a lump of cells whose middle lies 6.8 m within the rock has a cell of air
  beside it (at 293.2, -201.2, -87.0 in the cave's own measure). The insides of caves belong
  to another line of work; it is to be told. Not known: whether the new land brought a cave
  to light that always had this, or changed one.

- `mountains_throw_shadows_as_long_as_geometry_says` (the app's `tests/shadows.rs`) fails by a
  little: with a low sun (sine 0.12) 26 of 359 places are drawn lit where plain geometry puts
  them in shade, 7 in 100 where 6 are allowed. All of them lie between 5,900 and 9,700 m, and
  the pictures show whole shadows of the right length. Not known: which change brought it
  over the line, nor whether the drawn shadow or the test's own walk is the nearer to the truth.
  To be looked at in the second pass.
- `one_walks_on_cliffs_and_under_them` was pointed at a cliff that no longer stands, and is now
  tried on one of the three that `walls/ledges.rs` is tried on.

- Among redwoods and sequoias a tenth of the far crowns have no tree near by.
- On steep streams 37 of 1368 places have water more than 12 m over both banks.

## Not checked

- The build for Windows, a real graphics card, and how any of it looks in motion.
- The monitor was tried in the game on a slow machine without a graphics card: maps, slider and
  numbers work; its button that measures against the Earth was tried on the page only.
- Gravity other than the Earth's: only that ranges and old volcanoes stand higher or lower by it.
