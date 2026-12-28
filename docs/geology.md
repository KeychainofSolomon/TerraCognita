# Geology

Plan, log and results of the step that makes the land out of what happens to it. Begun on 23 December 2026 on the branch `geology`, after two tries at laying valleys over the land as a texture had failed (see the change log under 0.25.0): valleys are what the land is, and they start from where water goes.

## The order

Changed on the day it was written, after the owner asked: "wouldn't it perhaps make sense for volcanism to enter the frame first, since rivers would else just carve deep into mostly flat terrain?" It would. A river cuts no deeper than its land stands over the sea, and ours mostly does not stand: too much of it lies below 200 m, and nine tenths of what was measured slopes less than 2 degrees. Relief is what was raised less what was carried off, in that order (as in Cordonnier and others, 2016, who make terrain from uplift and the cutting of rivers).

1. **Where water goes.** For the whole planet: which way every piece of land drains, how much water passes, where it stands as lakes. A measuring tool: it runs again whenever the land changes.
2. **Land that stands up.** Volcanism: arcs where one plate dives under another, cones in place of smooth domes, plateaus of lava, volcanoes along rifts. Uplands: the interiors of continents at some hundreds of metres, old ranges worn down, plateaus with edges. Climate follows height, so forests and snow shift.
3. **Valleys and rivers.** The land cut towards the lines of step 1, deeper the higher it stands and the more water passes; rivers and lakes as bodies of water.
4. **Wet and dry from the land.** The lie of the land (`ground::lie_of_the_land`), an invented pattern today, gives way to real wetness. Every pool and marsh moves.
5. **Rock.** Kinds of rock from the plates and from step 2; soil from rock and slope; outcrops, cliffs, boulders. Then the covers that wait for it: bare rock, crystals, salt, glass and snow with thickness.
6. **History through time**, with the slider, on the clock agreed with the astronomical line.

Research behind steps 2b to 6, and the order of the world's history from a molten ball: `docs/research/landforms-and-deep-time.md`.

## Step 2b: volcanism (taken up on 24 December 2026)

By the window of the astronomical line, on the branch `volcanism`. Nothing built yet.

**Research and proposal:** `docs/research/volcanism.md`. It widens this step. The owner asked for more than shapes: what a volcano is inside, a system of pressure that builds and lets go and serves both the world's history and an afternoon's play, eruptions that change the land while playing, lava, ash, gases that move the climate, cooling over the ages, and the rock all this leaves. So 2b becomes eight small steps, V1 to V8 there, of which V2 is 2b as it was written here.

**The order holds:** volcanoes before rivers. **Changed:** eruptions come from a list worked out by formula for each volcano, and the same list writes history and plays. The list is also what the labs of life asked for as "what befalls the land".

**Rock that overhangs, towers, layers:** asked by the owner with fifteen pictures, since "there's no 'curvature' possible in the landscape". A proposal is in `docs/research/stone-that-curls.md`: rock in layers as the one cause, and the ground turned upright where a height map cannot hold the shape, with no models set on top. It reaches into step 5 and is for the owner and the planetary line to place.

**Ground that slides:** asked by the owner, "supported by the map rather than tacked-on". A proposal is in `docs/research/ground-that-slides.md`: slides as the fast end of erosion, resting on two things the map lacks and lava needs as well, the depth of loose cover and a dated list of changes to the ground.

**A wish for step 6 (plates through time):** the owner on 24 December 2026: "it would be cool to be able to see the continents moving during the generation phase". Once the world can be asked for any date, that is a coarse globe drawn at a row of dates while the world is being made. It is not possible before, since today the making reckons the finished world directly and has no earlier states to show.

**Fire meets water:** asked by the owner, who wants it in the game and true to the science. `docs/research/fire-meets-water.md`: how lava builds land into the sea and islands from below, how the ground tears in quakes and over rising melt, when water on melt is quiet and when it bursts, what to leave room for in a later water system, and how biomes follow. It adds no machinery of its own; it slots into the steps of the other three pages.

**Wind:** a volcano's plume showed that the weather's wind knows no height, no ground under it and no gusts. `docs/research/wind.md`: wind by height and roughness, over and around mountains, the breezes of day and night, and whirls from dust devils to storms of fire, as one question that plume, rain, snow, clouds and waves could all ask. It belongs to the weather, which is the astronomical line's.

**Found on the way, about step 2a:** a check of the continents as they stand, section 11 of that page. Six flaws; the panes that show on the sea floor at plate edges lie in `plates.rs` and would be mended with this step.

## Step 1: where water goes

`crates/worldgen/src/drainage.rs`. Nothing drawn changes; nothing else uses it yet.

- **Cells.** The patches of one level of the cube: at level 9, 512 a side, 1.57 million, each about 20 km across at the equator of a face.
- **Filling.** From the sea inland, lowest ground first (priority flood, Barnes and others 2014). A cell reached over a rim higher than itself lies in a hollow, and is filled to the level of the rim plus a hair, so that the filled surface always falls towards the sea. Filled ground is a lake.
- **Direction.** Each cell drains to the neighbour, of eight, towards which the filled surface falls most steeply.
- **Amount.** Rain on each cell, from the climate, handed down and added up in the order of falling height.

### To be settled before step 2

- **Rain must be the same on every computer (done in 0.42.0).** `biome::climate` works in single precision with the machine's own `exp`. For painting that was enough. Once rain decides how deep a valley is cut, it decides heights, and heights are held to a checksum.
- **How fine.** 20 km finds the great rivers and lakes. Valleys of 100 m to 10 km need the net carried finer by rule, steered by this one.
- **Dry country.** A hollow in a desert does not fill to its brim. Evaporation will set its level, and what is left dry is a salt pan.

## Salt, fresh and brackish water (planned, in step 3)

The owner on 24 December 2026: "will there be a difference between salt and
freshwater + brackwater during the geology phase?", then "write it down
yes".

Today all water is one thing. The sea, lakes and pools do not know whether
they are salt or fresh.

**What is to be built, with rivers in step 3.** Every body of water gets one
number, how salt it is, worked out once when the world is made. It follows
from what steps 1 and 3 already know and is nowhere set by hand:

| Water | How salt, and why |
|---|---|
| Rivers; lakes with an outlet | Fresh: water passes through, so salt does not gather |
| Lakes in a basin without an outlet | Salt, and more so the more is lost to the air against what flows in. Step 1 already finds which basins are closed |
| Where a river meets the sea | Brackish. How far the mixing reaches follows from the river's water against the tide. Tides here reach some 4 m in open sea, so mouths of rivers are long and well mixed |
| Lagoons and seas that are nearly shut in | Salter than the ocean where it is hot and dry and little flows in; fresher where rivers pour in |
| The ocean | A setting for today. Through history it grows salter as rivers carry salt down (step 6) |

**What reads it.**

- **Rock and soil (step 5):** crusts and flats of salt around lakes that
  shrink. "Salt" is already among the covers that wait for step 5.
- **Plants:** kinds that bear salt (mangrove, salt marsh) apart from those
  that do not (reed, water lily). In the land lab bearing salt is to be
  paid for and inherited, as wading and floating are.
- **The sea's life:** see `docs/life.md`. The ocean line's research has
  land plants descend from green weed by way of fresh water, not from the
  sea shore. So fresh water and sea shore are two different places where
  the labs meet.
- **Ice:** salt water freezes colder.
- **The look:** salt lakes have colours of their own; `liquid.rs` holds
  liquids as one table and is where this belongs.

**Not decided:** how fine. One number for a lake is enough; a river mouth
needs it to change along its length.

## Step 2a: continents that stand up

`plates.rs`, since 23 December 2026. Numbers before and after are in the change log.

- **Pieces.** `TERRANES` sites over the sphere, each with an age. A place belongs to the nearest, found after the place has been bent by noise, so that seams wander. Old pieces lie low (`OLD_GROUND` over the coastal plain), young ones up to `STEP` higher.
- **Seams.** Across a seam the level passes from one piece to the next over 140 km. Along it stands what is left of a range, up to `STUMP` for the youngest seam, by stretches, and marked as a belt of mountains at low strength, so that the terrain gives it ridges.
- **Swells.** `SWELL` over a hot spot under a continent.
- **Shore.** All of it times `inland`, which is nothing up to a crust of 0.20 and one from 0.50.

### What it does not do

Edges. The atlas has a point every 26 km and blends neighbours; a step cannot be narrower than about 100 km there. Escarpments, canyon rims and tablelands have to be made in `terrain.rs`, finer than the atlas, with the seams' places handed down. That belongs to step 3, where valleys are cut and their rims appear.
