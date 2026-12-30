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

