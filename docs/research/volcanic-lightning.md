# Research: lightning in a volcano's column, and how it would join the lightning there is

Looked up on 25 December 2026 by the planetary line, for the volcanism line. Nothing here is built. † was read today in a source listed at the end; ‡ is from general knowledge, not checked today; "reckoned" is worked out here.

**Asked by the owner:** "look into adding volcanic lightning for the volcanic branch ok?"

**What exists.** Lightning of storms is in `main` since 0.38.0 (`falling.wgsl` below the line "Lightning"; `docs/research/lightning.md`). The volcanism branch draws a column with its bow, its cap and its ash, from four values handed to the drawing code (`g.vent`, `g.vent_wind`, `g.vent_high`, `g.vent_more`), and its own plan names "Lightning in the column: the bolts that storms have" as owed (V6).

## The answer in short

1. **A column makes electricity in two ways, at two heights**†. Low down, ash charges itself: rock breaking apart and grains rubbing†. High up, if the column reaches freezing air, it charges as a thunderstorm does, by ice†. The first needs no ice and no height†; the second gives the great storms†.
2. **So there are three things to see, in this order of time**†: a glitter of tiny sparks at the vent in the first seconds; then, seconds later, bolts of some hundred metres to a few kilometres in and beside the lower column; then, minutes later and only if the column stands 8 to 10 km or more, bolts tens of kilometres long all through it.
3. **The third kind is ordinary lightning.** The rule already in the engine (a cloud flashes by how much of the zone between 0 and 40 below lies inside it) gives it, with the column's height in place of a cloud's top.
4. **It can outdo any storm.** The greatest measured: more than 2,600 flashes a minute†, about 192,000 in eleven hours†, in rings up to 280 km across that spread with the cap†.

## 1. The three kinds

| | Sparks at the vent | Lightning near the vent | Lightning of the column |
|---|---|---|---|
| **Where** | In the jet just above the vent, where the stuff is thrown, not yet floating† | In the lower column and beside it† | All through the column and its cap† |
| **When** | From the first instant, lasting seconds† | Several seconds after the start† | Minutes after the start† |
| **How long each** | A few metres†; thousands to tens of thousands a second† | 30 m†, some hundred metres†, to several kilometres† | Tens of kilometres† |
| **What makes the charge** | Rock breaking, grains rubbing; no ice† | The same, with more charge parted† | Ice, as in a storm† |
| **What it needs** | A sudden, fast jet rich in ash: above 55 m/s in the plumes measured† | Much stuff coming out each second, more than speed† | A column 8 to 10 km high or more†; reaching above freezing, or water in it† |
| **Seen as** | A flicker and glitter at the foot of the column; no single bolt to pick out | Short jagged bolts, many, some to the crater's rim and the cone | The bolts of a storm, most of them inside the column, some to the ground |

The first two do not need each other: lightning has been seen with no sparks at the vent, and the reverse†. Small columns under 3 km make both†. A steam plume with little ash makes neither‡.

**Why sparks can jump so low down:** the shock of the blast thins the air for a moment, and thin air breaks down under a weaker field†.

**Water.** An eruption through the sea or through ice carries far more water up, makes far more ice, and so far more lightning: the greatest ever measured was one such†.

## 2. Numbers

- The greatest: a column at least 58 km high†; over 2,600 flashes a minute at its peak†; about 192,000 flashes†; lightning at 20 to 30 km height, where the air is too thin for a storm's†; rings of lightning up to 280 km across, spreading with the cap†, the first of them riding a wave that went outward at over 80 m/s†.
- A bolt in a column steps and branches as a storm's does†.
- Colour: the light is the same white (`lightning.md`, section 6). Through ash it reaches the eye reddened and dimmed, or not at all‡.

## 3. How it would join what is there

The aim is that a column's lightning is the same lightning: one kind of flash, one way of drawing a bolt, one flash of light on the land, with the column as one more thing that can make it.

| # | What | Where | Whose |
|---|---|---|---|
| 1 | **A flash may run between any two points**, not only straight down from a cloud. Today a `Strike` has a foot and an up, and its path climbs to `bolt_top()`. It needs a head as well as a foot; a storm's flash sets the head above the foot, as now | `falling.wgsl`: `Strike`, `bolt_path` | Planetary: it is the lightning's own code, and can be made in `main` before the join so that nothing clashes |
| 2 | **Where the column is, at a height**: one function giving the middle of the bow and its width there. The drawing of the smoke reckons this inside its loop; lifted out, both the smoke and the lightning read it | `falling.wgsl`: `smoke` | Volcanism |
| 3 | **A column's flashes**, by the same dice and the same timing as a storm's, from the four values already handed over. For each of some places up the column: a chance that goes with how much it smokes and how much is ash; a head and a foot some way apart inside the column, by the kind (below); to the ground only for a share, the foot then on the cone | new `vent_strike`, beside `strike` | Volcanism, with the rules below |
| 4 | **The three kinds by rule, not by switch**: | | |
| | Sparks: only while an eruption is young (seconds) and its jet fast. Not bolts: a flicker of light at the column's foot, as the glow of the vent is drawn | by the glow | Volcanism |
| | Near the vent: flashes whose length goes with the column's width there, from tens of metres to a few kilometres; their number with what comes out each second | `vent_strike` | |
| | Of the column: `ice_zone`, with the column's height for the cloud's top, decides whether and how often; lengths to tens of kilometres; in the cap, along it | `ice_zone` | |
| 5 | **Hidden by the ash.** A bolt inside the column is seen through what smoke lies before it: its light times what the smoke lets through. So most are a glow in the column and few a clear line, as in truth | `vs_bolt` with the smoke's hiding | Volcanism |
| 6 | **The flash on the land** counts the column's flashes with the storm's | `vs_flash`: its loop | Either |
| 7 | **The world's pull**: the freezing height and the top of the weather come from `gravity.wgsl` already; nothing here may write a height of its own | | The guard test |

**What the eruption must tell that it may not tell yet:** how long ago it began (for the sparks and for "minutes after the start"), how fast the jet is, and whether it comes through water or ice. The rest is in `g.vent_more` (how much, how high, how much ash) and `g.vent_high.w` (the cap).

**Not for now:** the rings in the cap of the greatest eruptions (they need the cap as a thing that spreads in time); lightning far above the weather's top; ash made to stick or melt by the bolts.

## 4. What could go wrong

- 108 bolts are drawn for storms today. A great column wants many more flashes than that at once (2,600 a minute is 43 a second). They cannot all be bolts: beyond some number the truth is a column that flickers all over, which is light and not lines. The count that can be afforded is to be measured on the owner's card.
- A column near a storm: both make flashes in the same air. They should add, not double: one loop.
- Nothing of this has been seen. The numbers for the sparks' speed threshold come from one small volcano's plumes under 3 km†; how they hold for great eruptions was not found.

## Sources

- Cimarelli and others, "Volcanic electrification: recent advances and future perspectives", Bulletin of Volcanology (2022): https://link.springer.com/article/10.1007/s00445-022-01591-3 ; https://pmc.ncbi.nlm.nih.gov/articles/PMC9338009
- Méndez Harper and others, on charging without ice and the two kinds near the vent (2021): https://arxiv.org/abs/2105.14400 ; https://ar5iv.labs.arxiv.org/html/2105.14400
- Behnke and others, on the sparks at the vent being metres long (2018): https://par.nsf.gov/servlets/purl/10072473
- Smith and others, 97 plumes of one volcano: speed for sparks, volume for lightning (2021): https://www.usgs.gov/publications/impulsive-volcanic-plumes-generate-volcanic-lightning-and-vent-discharges-a
- Field campaigns at one volcano, the order in time and the sizes: https://digitalcommons.usf.edu/geo_facpub/1632 ; https://digitalcommons.usf.edu/geo_facpub/1633 ; stepping bolts on fast film: https://www.livescience.com/54514-why-volcanic-lightning-research-has-erupted-in-japan.html
- Van Eaton and others, "Lightning rings and gravity waves" (2023): https://pubs.usgs.gov/publication/70245422 ; https://www.usgs.gov/news/science-snippet/tongas-hunga-eruption-produced-most-intense-lightning-ever-recorded ; https://discover.lanl.gov/news/0620-tongan-volcano ; https://doaj.org/article/30c791f4073644d6815d951dc133e1e2
- In general: https://en.wikipedia.org/wiki/Volcanic_lightning
