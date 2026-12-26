# Research: ground that slides. Rockfalls, landslides, mudflows

Looked up and thought through on 24 December 2026, by the window that has volcanism (branch `volcanism`). Nothing here is built. The safety numbers were reckoned; every cost is an estimate from what was measured for lava.

**Asked by the owner:** "i want a system for things like land/mudslides in place, supported by the map rather than tacked-on nonsense". Then: "the terrain would have to change when stones come rolling! in a way this is part of the upcoming erosion system isn't it". And: "would this cause significant lag you think?"

## The answer in short

1. **Yes, it is erosion.** A slide is erosion's fast end: what rivers do in a million years, a slope does in a minute. So it should not be its own system. It is one more user of two things the other pages already ask for.
2. **The map supports it once it holds two things it does not hold today:** how deep the **loose cover** lies on the rock (soil, rubble, ash, snow), and a **list of changes** to the ground with dates (the "sheets" of `volcanism.md`: height added or taken, and when). A slide then is: cover taken here, laid down there, written in the list. Nothing is set on top; the ground itself is different afterwards, for the walker, the plants, the water and the shadows.
3. **Where and when follows from one comparison**, the one engineers use: what holds a slope (friction, stickiness, roots) against what pulls it (its weight downhill), with water in the ground weakening the hold. Rain, thaw, quakes, a river cutting the foot, ash falling, plants dying: each changes one term.
4. **Lag: I expect none while playing, but it is not measured.** The moving part is the same grid reckoning as lava, which took 0.15 ms a step on a side thread. The cost that counts is remaking the patches of ground that changed, 12 to 16 ms each, also on side threads, which the engine already does all the time as the walker moves.

## 1. What others did

| Who | How | For us |
|---|---|---|
| Most games | A slide is a scripted scene: an animation, rocks as objects, the ground unchanged | The tacked-on way |
| From Dust (2011) | The whole map is layers that are reckoned all the time: "sand, water, lava and vegetation are constantly evolving", at 30 pictures a second on consoles of its day | Proof that ground as moving layers works in play. But on one small fixed map; we have a planet, so we reckon only where something moves |
| Research on layered height maps (2008) | Ground as a stack of layers per point, so that mud can move "over a harder subsoil" | The data shape proposed here |
| Research, 2024 | Columns of rock, sand and water: rock "collapses if unstable", sand slips beyond the angle a heap holds | The same rule, with overhangs |

So nobody known to me does it on a whole planet with causes; the parts are all proven.

## 2. The kinds, and what each is in the engine

| Kind | What moves | Speed | In the engine |
|---|---|---|---|
| **Rockfall** | Single blocks off a cliff | Seconds | Loose stones (`stone-that-curls.md`, section 6); rubble heap grows below |
| **Rock slide, rock avalanche** | A slab of the rock itself, along a weak layer that dips out of the slope | A minute; runs kilometres | Needs rock in layers. A large change to the ground; rare, a world's event |
| **Soil slide** | The cover, a metre or two, on a steep slope after rain | Seconds to minutes | The common case |
| **Mudflow, debris flow** | The same, so wet it flows; follows valleys, runs far, spreads a fan at the mouth | Fast | Flowing stuff on the grid |
| **Creep, earthflow** | The cover, slowly | Centimetres to metres a year | No reckoning in play: bent trunks, tilted stones, lobes in the ground |
| **Mudflow from a volcano** | Ash with rain or melted ice | Fast; tens of kilometres | Already asked for in `volcanism.md`; this is its engine |
| **A volcano's flank failing** | A share of the mountain | A minute | The largest sheet there is |
| **Snow avalanche** | Lying snow | Fast | The same comparison with snow as cover; needs lying snow, which the weather does not keep yet |

## 3. Where: the comparison

For a layer of cover of depth z on a slope of angle a:

safety = [ stickiness + (weight − water's lift) × cos²a × tan(friction angle) ] / [ weight × sin a × cos a ]

Under 1 it slides. Weight is density × the world's pull × z. Stickiness is the soil's own plus what roots add.

**Reckoned** for 1.5 m of soil (friction angle 33°, the world's pull as Earth's):

| Slope | Bare, dry | Bare, soaked | Rooted (5 kPa), dry | Rooted, half soaked | Rooted, soaked | Forest (15 kPa), soaked |
|---|---|---|---|---|---|---|
| 25° | 1.39 | 0.63 | 1.88 | 1.50 | 1.12 | 2.08 |
| 30° | 1.12 | 0.51 | 1.55 | 1.25 | 0.94 | 1.79 |
| 35° | 0.93 | 0.42 | 1.32 | 1.07 | 0.82 | 1.60 |
| 40° | 0.77 | 0.35 | 1.15 | 0.94 | 0.73 | 1.48 |

Read: bare soil cannot lie at 35° at all; grass holds it there until it is soaked; a forest holds it even soaked. That is the real pattern, and it comes out of the sum.

**Two more things fall out of it:**

- **Depth.** At 35°, rooted and soaked: 0.5 m of cover is safe (1.60), 1 m is at the edge (1.01), 2 m goes (0.72). So cover that thickens by weathering slides when it is deep enough. That is a cycle with its own period, like a volcano's chamber.
- **The world's pull.** The same slope, soaked: a moon with a sixth of the pull 2.84, a world with a third 1.47, Earth 0.82, a heavy world 0.62. Stickiness does not care about weight, friction does. **Light worlds hold steeper, deeper slopes; heavy worlds are scraped bare.** This belongs to the gravity job of the astronomical line.

**How far it runs:** drop divided by reach. For slides under a million m3 that is about 0.4 to 0.7; for the greatest, of cubic kilometres, under 0.1; the greatest known, on Mars, about 0.02. So the larger, the farther, and the engine needs no special case for the monsters.

## 4. When: what changes a term

| Trigger | Term | From | Found |
|---|---|---|---|
| **Rain** | Water's lift | The weather map | The longer it rains, the less intensity is needed, over spans from ten minutes to a month. A check for the model: it must give such a curve itself |
| **Thaw** | The same | Seasons, warmth | |
| **A quake** | A sideways pull added | The list of quakes (asked for in `volcanism.md`) | The area with slides grows from nothing at magnitude 4 to 500,000 km2 at 9.2; one of magnitude 6.7 loosed slides over 10,000 km2, out to 70 km |
| **The foot cut away** | Slope | Rivers, surf | |
| **Ash, snow, lava on top** | Weight, depth | Eruptions, weather | |
| **Plants dying** | Roots | The plant line; fire, a dying season, ash | After a forest fire root strength halves, is lowest about 4 years on, and needs 10 to 22 years to come back. So the slides come years after the fire |
| **A walker, a falling stone** | A push | Play | |

## 5. Three kinds of time

As in the hierarchy of `volcanism.md`:

- **The world's making.** No slide is reckoned. The comparison gives the land its look: how deep cover can lie on each slope, bare rock above a certain steepness, rubble at the foot of every cliff, fans at valley mouths, scars.
- **History, any date.** A list of slides by formula from the seed, as for eruptions: each with place, size and date, more of them where it is steep, wet, shaken. A scar ten years old is bare, one of a hundred has young trees. The plant line can ask "since when is this ground open".
- **Play.** Near the walker, wetness of the ground is followed with the weather. Where the comparison falls under 1, a slide starts: the cover there becomes moving stuff on a grid on a side thread; when it rests, a sheet is written and the patches remade.

## 6. That nothing goes off by itself

The owner's demand for volcanoes holds here too.

1. **Never without a cause in the list above**, and the cause is real: it rained that long, the ground shook that hard.
2. **Signs before:** cracks at the top, small falls, leaning trees, muddy springs, sound.
3. **Arriving somewhere never sets one off.** Wetness on arrival comes from the weather's past by formula, and a slope that the formula says went last week has already gone: the walker finds the scar.
4. **A budget:** so many square metres of grid moving at once; beyond it, far slides are resolved in one step from the reach rule of section 3.
5. **Tests:** a world left alone in fair weather for a year of play moves nothing; the same rain gives the same slide on every PC; what leaves the scar equals what lies in the heap.

## 7. Cost, estimated

| Part | From | Estimate |
|---|---|---|
| The comparison per point of ground | A dozen sums | Lost in the 12 to 16 ms a patch takes |
| Wetness near the walker | One number per coarse cell, stepped with the weather | Microseconds |
| A slide moving | Lava trial: 512 × 512 cells, 0.15 ms a step at a gentle rate, 2.1 ms at a furious one; a side thread | The same order |
| The ground afterwards | Patches remade: 12 to 16 ms each on a side thread | A soil slide touches a handful; a rock avalanche hundreds, spread over seconds |
| Memory | Cover depth: one more number per point. Sheets: as for lava | Megabytes |

**What could lag:** a great slide close by, remaking hundreds of patches while the walker watches. The answer is the one for lava: finest ground first where the walker looks, the rest in the following seconds. To be measured on the owner's PC before it is believed.

## 8. What the engine lacks for it

1. **Cover depth** on the map. Today the ground is one surface with no notion of what it is made of.
2. **The list of changes** (sheets). Proposed for lava, not built. **Nothing in the engine changes ground after it was made.** The plates have directions and speeds that shaped the world when it was generated; they do not move the map during play, and at centimetres a year they never would in a way one could watch. So moving land is not there yet. But the principle is easy for us for another reason: the ground is a formula, and a list of dated changes laid over a formula costs little.
3. **Wetness of the ground.** The weather knows where it rains, not how much has soaked in.
4. **The list of quakes.**
5. **Rock**, for the great slides. Soil slides and mudflows do not need it.

Items 1 and 2 are also what lava, ash, rivers' deposits and lying snow need. That is the reason to build them once and first.

## 9. Order

| # | Step | Proves |
|---|---|---|
| S1 | Cover depth and the comparison in the making of ground: bare steeps, rubble, fans | The look, with nothing moving |
| S2 | Sheets (shared with volcanism V-steps) | Ground can change and stay changed |
| S3 | Wetness from the weather; one soil slide by hand; measured on the owner's PC | Lag, yes or no |
| S4 | Slides by rule; signs; the five tests | The system |
| S5 | Mudflows in valleys; the volcano's mudflow | Far reach |
| S6 | The dated list for history; scars and their age for the plant line | The past |
| S7 | With rock: slabs, rock avalanches, flank failure | The great ones |

## 9a. Asked by the owner on 25 December 2026: any ground that is unstable

"overhangs that are right on the edge, if stood upon could snap off and turn into a falling object"; "terrain in general really that's unstable"; "use science to determine that for the terrain following the systems we presently have. take account of weather in the equation, wind included".

So one rule for all ground: what holds it against what drives it. Section 3 has it for cover on a slope. To it belong an overhang (a beam that breaks when the pull at its root passes the stone's strength: 3 x weight x length squared / thickness, as used for overhangs on Earth and on a comet), a standing slab (topples by wind, quake or its own lean) and a heap at rest. Someone standing on a lip is a load at its end: nothing to a roof ten metres thick, and enough for a thin lip that is nearly gone. What breaks off becomes a loose stone (`stone-that-curls.md`, section 6). **Built the same day: the rule itself (`crates/worldgen/src/steady.rs`), fed by slope, rock, pull, plants, wet ground, snow, ash and wind.** Falling waits for loose stones (R5), overhangs for R3.

What the building taught: water seeps off through steep soil, so it stands lower there by the sine of the slope; without that nearly every steep place gives way in rain. A walker of 80 kg takes 0.3 parts in a hundred from a roof ten metres thick and nearly half of what holds a lip that is twenty centimetres thick and juts eighty. A gale takes less from a wooded slope than a soaking does.

Read for it: a weak overhang's strength against its size and the pull, https://arxiv.org/abs/1509.02707 ; roots added to the soil's own stickiness, https://link.springer.com/article/10.1186/s40703-015-0012-5 ; weight of plants and wind on them, https://link.springer.com/article/10.1007/s10346-024-02300-1 ; hard blocks jutting over soft rock, https://nhess.copernicus.org/articles/23/3425/2023/ . The strengths in the code are general knowledge, not read there.

## Sources

- The comparison. https://pdx.pressbooks.pub/earthsurface/?p=27 ; https://wiki.ubc.ca/Course:GEOBrefGuide/Geomorphology/factor_of_safety
- Rain needed against how long it rains. https://link.springer.com/doi/10.1007/s10346-007-0112-1
- Reach against size. https://esurf.copernicus.org/articles/9/665/2021/esurf-9-665-2021.pdf ; https://esurf.copernicus.org/articles/12/219/2024/
- Quakes. https://www.usgs.gov/publications/landslides-caused-earthquakes ; https://pubs.usgs.gov/of/1995/ofr-95-0213/DISTRIB.HTML
- Roots after fire. https://www.usgs.gov/publications/influence-postfire-root-strength-decay-shallow-landslide-susceptibility-western-oregon ; how much roots hold. https://people.wou.edu/~taylors/g473/refs/schmidt_etal_2001.pdf
- From Dust. https://history.siggraph.org/learning/developing-the-interactive-dynamic-natural-world-of-from-dust-by-bel-and-vimont/ ; https://www.engadget.com/2010-08-17-how-project-dusts-world-building-world-was-built.html
- Layered ground in research. https://www.cs.purdue.edu/cgvlab/www/resources/papers/Stava-2008-Interactive_Terrain_Modeling_Using_Hydraulic_Erosion.pdf ; https://diglib.eg.org/bitstream/handle/10.2312/vmv20241211/vmv20241211.pdf
