# Research: lava as a liquid that cools as it moves

Looked up on 25 December 2026 by the volcanism line. Nothing here is built.

**How to read it.** † was read today in a source listed at the end; ‡ is from general knowledge and was not checked today.

**Asked by the owner**, having seen the first lava run and asked "is it a liquid rn?" (it is not): "well the idea is, the liquid lava physics would cause it to then 'cool' in its motion. if that makes sense. it would look really organic i think, and go with the idea of lava folding. look into how lava actually does all of these things." With six photographs: ropy lava with a smooth toe breaking out beside it; a field of ropes bowed like drapery; a hole in a roof of lava with fire under it and drips frozen on its lip; a hillside at night with fountains feeding braided rivers that fan out below; a front of torn slabs over orange melt; a tongue of smooth lava creeping out from under its own skin.

## The answer in short

1. **The idea is right, and it is how the forms are really made.** Lava does not flow and then cool. It cools while it flows, from its surface, and what it looks like afterwards is a record of how fast it skinned over against how fast it moved†.
2. **One number tells which form comes about**†: the time the surface needs to freeze, against the time the flow needs to move its own depth. Skin slow, flow fast: a river between banks, no skin on its middle. Faster skin: the skin forms and is pushed into folds, the ropes. Faster still: the skin holds in plates that are torn apart along seams where new lava wells up. Fastest: the lava cannot run at all, and advances only by bursting out of its own skin in toes. All six photographs are this one ladder.
3. **Cooling changes what the liquid is.** As it loses heat, crystals grow in it; it stiffens by hundreds of times, and past a point it gains a strength that must be overcome before it moves at all†. Rough clinker is what a stiffened flow makes of its own skin when it is still being torn†.
4. **A stalled front is not the end.** Lava keeps coming behind it, lifts the frozen roof, and breaks out somewhere else†. That is the toe beside the ropes, and it is how a flow field widens.
5. **It can be reckoned cheaply enough to run in a game**: on a grid of cells, each holding how much lava stands there and how hot it is. Volcano watchers do this faster than the lava itself moves†.

## 1. What makes the skin, and how fast

- Lava loses heat mostly by glowing: from its surface, to the sky†‡. A surface at eleven hundred degrees is a few hundred degrees cooler within seconds and dark within minutes‡. The inside hardly notices: rock carries heat badly.
- The skin thickens with the square root of time (`volcanism.md`, section 8: metres = 0.0779 × √hours, measured).
- In an open river on Hawaii the lava cooled by 12 to 14 degrees over its first two kilometres, running at one to two metres a second: 22 to 50 degrees an hour, as much as a well-stirred surface loses by glowing†. Stirring matters: a river that keeps tearing its skin cools all through; lava under an unbroken roof barely cools (a degree a kilometre: `fire-that-flows.md`).
- Rain, wind and the air's own stirring take more†; a frothy lava skins faster than a dense one, and how well the air carries heat away matters a great deal†.

## 2. What cooling does to the liquid

- **It stiffens, by orders of magnitude.** Measured on one active flow from its vent outward: more than a hundredfold, with falling heat, growing crystals and lost gas†. In the laboratory a Hawaiian melt, cooled a little below where crystals start, stiffened so fast that it left the instrument's range past a hundred thousand Pa·s†.
- **It gains a strength.** With enough crystals (about a third of it‡) it no longer flows under a small push at all†. From then on it has the thickness-on-a-slope of `fire-made-ground.md`, section 1.
- **Smooth turns rough where both hold at once:** stiff enough to have a strength, and sheared fast enough to keep tearing the skin. In the river above this came at 1.9 km from the vent, the inside at 1137 degrees with 15 parts in a hundred of crystals, the surface at 1100 with 45; it began at the river's edges, where the skin was always being broken†. Rough never turns smooth again (`fire-that-flows.md`).

## 3. The ladder of forms

Found with wax poured under cold water, which skins as lava does, and since applied to lava on Earth, the sea floor and other worlds†. The number is

    Ψ = (time for the surface to freeze) / (time for the flow to move its own depth)

| Ψ, from great to small | The skin | The form | In the owner's pictures |
|---|---|---|---|
| **Great**: it runs far faster than it skins | Forms only at the edges, where the flow is slow | **Banks**: a river of open lava between walls of its own frozen edge† | The braided rivers at night |
| | Forms on the middle too, and is carried along and pushed together where the river slows | **Folds** across the flow, evenly spaced, bowed downstream†: ropes | The drapery of ropes |
| | Strong enough to hold, in plates | **Plates torn apart at seams**, where the flow pulls its skin in two and new lava wells up in the gap, with plates sliding past each other† | The front of torn slabs over orange melt |
| **Small**: it skins far faster than it runs | Closes over everything at once | **Toes**: it cannot run; it swells a bulb, the bulb's skin bursts, a new bulb grows† | The smooth toe; the tongue creeping from under its skin |

The steps of the ladder go with a faster feed, slower cooling and less strength, from bottom to top†. Slope counts too: steep ground carries heat along faster and breaks the skin more, so the same lava stands a step higher on the ladder there†. This is the same rule as "ribbons when fed fast, sheets when fed slowly" (`flows.rs`), seen from inside.

Folds have a second reading for stiff flows (`fire-that-flows.md`, "Lava folds over itself").

## 4. What happens behind a front that has stopped

The front freezes; lava still arrives. It lifts the whole frozen roof (the swelling of `fire-made-ground.md`, section 1) and then breaks out, at the front or the side, and the break-out becomes a new arm†. On gentle ground lava advances almost only this way.

Under a roof that holds, the lava drains on downhill and leaves a pipe; where the roof falls in, a hole with fire under it, and on its lip the drips of lava that splashed and froze: the owner's third picture. In the cell reckoning the roof is the part of the lava that is too stiff to shear, and a pipe forms where that part grows thick while lava still moves beneath it†.

## 5. How it is reckoned

Those who watch volcanoes use a grid of cells over the ground†:

- each cell holds **how thick the lava stands** and **how hot it is**;
- lava moves between neighbours by the difference in the height of its surface, **only where it stands thicker than its strength allows on that slope**, and at a speed set by its stiffness†;
- each cell **loses heat from its surface by glowing**, and takes the heat of the lava that flows into it†;
- **stiffness and strength follow from the heat**†;
- a vent is a cell that lava is put into.

Such reckonings run faster than the lava†. The price is the grid: fine enough to show a flow's arms, over the few kilometres where lava is live. Ropes and toes are far smaller than any cell that can be afforded; they come from the ladder, cell by cell, as what the surface is drawn and shaped like.

## 6. What this would be in the engine

Today (`flows.rs`): a flow's whole path is worked out when the world is made; time only uncovers it. It cannot be turned aside, does not fill a hollow to a level, and its heat is a count of hours.

| # | Step | Gives |
|---|---|---|
| L1 | **A grid of cells laid over an eruption while it is live**, some kilometres across, tens of metres to a cell, on its own thread. Each cell: lava's thickness, heat, and how much of it has frozen. Fed at the vent by the eruption's amount over its time | Lava that goes where the ground sends it as the ground is *now*: over earlier lava, round what is built, into a trench |
| L2 | **Cooling as it moves**: glow from the surface, skin by the square root of time, stiffness and strength from heat | Flows that stop because they cooled, not because a table said so; length follows from the feed |
| L3 | **The ladder, cell by cell**: Ψ from the cell's speed, depth and skin. It picks the surface: open river, ropes, torn plates, toes, clinker where stiff lava is still torn | The owner's pictures, each where its cause is |
| L4 | **Break-outs and swelling**: a stalled front with lava behind it lifts and bursts | Flow fields that widen as real ones do; level plates; pools that are level |
| L5 | **What has frozen becomes ground**, as a sheet with the shape the cells left; the grid is let go | Land built by lava as it ran, kept for good |
| L6 | **Pipes**: a roof over moving lava, drained; holes in it | Needs more than one surface (tier 5) |

The same grid, with other rules for how the stuff moves and no freezing, is water over ground, mud, and glowing avalanches. It should be built once.

**What it costs, roughly reckoned‡:** 4 km by 4 km at 20 m is 40,000 cells; a step for each is some tens of numbers; a hundred steps a second is well within one thread. The ground near by is made anew as now.

## 7. The owner's pictures, one by one: what makes each pattern, how big it is, and how it spreads

Asked on 25 December 2026: "remember the lava pattern/flow images i sent you. look up the science behind that, including their spread, and so on".

### Ropes

- They are **folds**. The surface of the lava is stiffer than what is under it, and where that surface is made shorter, a faint waviness in it grows into folds of one even spacing†. The surface is made shorter wherever the lava ahead goes slower than the lava behind: before a hindrance, where the ground flattens, behind a front.
- **The spacing** follows from how thick the cooled skin is and how much stiffer it is than the inside†, and from how hard it is pushed against its own weight†. So the spacing is a record of the skin at the moment of folding, and the pull is in it.
- **Size:** the first folds are one to two centimetres from crest to crest and as high†. When the skin has grown thicker a second, larger set forms that carries the first on its back: about five times as wide in runny lava, three and a half in somewhat stiffer lava†. That is the "rope made of strands" in the owner's first and second pictures.
- **Bowed downstream** because the middle of a tongue runs faster than its sides‡, and drawn out along their length, which gives the braided look†.

### Toes

- **Size**, measured on 445 of them: about a metre long, three quarters of a metre wide, a fifth of a metre thick†. On gentler ground they are wider than long†. Those with ropes on them are larger and branch more than the smooth ones†; a toe that feeds three or more others is larger than one that feeds two or fewer†.
- **Four ways a toe is laid, by how fast it is fed**†, slowest first: it **swells**, smooth, under a dark skin with a glowing lip at its front; its soft skin **tears** at the place it broke out and most of it glows, smooth unless it meets a hindrance and folds; a thicker, brittle skin **cracks**, and it has ropes down its middle and smooth sides; fastest, an **open stream between banks**. This is the ladder of section 3 found again in the field, and it tallies with the wax at the size of one toe but not at the size of a whole field†.

### How a field of toes spreads

- One small lobe at the edge is fed some **six litres a second**†. It does not spread evenly: the ground it covers grows in **pulses, about every four minutes**, which is the time the push of the liquid inside needs to overcome the strength its edge has gained by cooling†.
- It advances by **break-outs, downhill and across the slope**: toes a fifth of a metre thick, which **run together and swell to lobes a metre thick**†.
- It is steered by **bumps of a few centimetres**: the ground just outside a lobe's final edge stood a few centimetres higher than what it covered. Lava lies thickest over the lowest spots and where the ground tilts back against it†.
- Reckoned by others as a walk by chance, in which a spot that has just broken out is the likeliest to break out next†.

### Sheets that swell

They arrive **20 to 30 cm thick** and end **1 to 5 m** thick, level on top over hundreds of metres, with their edges tilted up†. The push of the liquid is shared evenly through the whole inside, so the whole roof rises together: **to a metre in the first hour or two**, then ever slower as the roof thickens and as lava escapes at the edges†. A new lobe starts as an outbreak from the swollen front of the last, and runs fast at first†.

### Rivers that braid (the hillside at night)

- The net of streams follows the ground, and **how tangled it is goes with the slope under it**†.
- Streams **part round a hindrance** in the ground†. With more lava coming there are more partings, each a new stream beside the others†.
- **Parting slows and shortens** a flow, since each arm gets less; **joining speeds and lengthens** it†. Whether two arms stay apart past a hindrance goes with the slope and the feed, which also build the banks†.

### The hole with fire under it

A pipe comes about in four ways†: skin grows out from both banks of a stream until it meets; overflows and spatter build an arch over it; plates of skin floating down jam and weld; or toes creep on, fed from under their own skin. All four want a feed that is low to middling and steady for a long time†. The roof keeps the heat in, which is how lava reaches far down a gentle flank†. A hole is where the roof fell in; through it the stream loses heat, and skin grows at its edges inside†.

### What this means for the engine

| Pattern | Size | Where it must come from |
|---|---|---|
| Streams, their parting and joining, banks | Tens of metres and up | **The cells.** Needs ground as rough as the real ground at the size of a cell, or the lava runs as one tongue (as the first map of it did) |
| Sheets that swell, break-outs, pulses | Metres to hundreds of metres | **The cells**: a roof of set skin on each cell, liquid moving under it and lifting it, bursting where its push beats the roof's strength. The test: arrives 20 to 30 cm thick, a metre after one to two hours |
| Toes | A metre by three quarters by a fifth | **Smaller than a cell.** Shaped and drawn where the cell's form says toes, at this size, wider than long on gentle ground |
| Ropes | Centimetres, and five times that | **Drawn**, where the form says ropes: two sets of folds, bowed downstream, across the direction the cell's lava moves |
| Pipes and their holes | Metres | Needs a second surface (tier 5); until then a roofed stream that keeps its heat |

## Not looked up, and owed

How fast a surface darkens, in seconds, by its heat; the share of crystals at which strength begins; the values of Ψ at each step of the ladder for lava in air (those known are for wax under water); how stiffness goes with heat for each kind of melt, as a formula. All marked ‡ or named here.

## Sources

- The ladder of forms from wax under water, and the number: https://core.ac.uk/download/37771436.pdf ; https://www.cambridge.org/core/journals/journal-of-fluid-mechanics/article/radial-spreading-of-viscousgravity-currents-with-solidifying-crust/C4330D1B90946A15B935A52A9BA81FF3 ; https://pdxscholar.library.pdx.edu/geology_fac/63 ; https://pdxscholar.library.pdx.edu/geology_fac/68 ; https://pages.uoregon.edu/cashman/pdfs/afmctext%26Figs.pdf ; slope: https://works.bepress.com/jonathan_fink/15/ ; the number as now used: https://link.springer.com/article/10.1007/s00445-023-01693-6
- Cooling in an open river, and smooth turning rough: https://pages.uoregon.edu/cashman/pdfs/Cashmanetal1999.pdf ; stiffening in the laboratory: https://ui.adsabs.harvard.edu/abs/2014BVol...76..876S ; measured along a live flow: https://par.nsf.gov/servlets/purl/10599031 ; the first cooling of a toe: https://www.usgs.gov/publications/initial-cooling-pahoehoe-flow-lobes
- Heat, crystals, stiffness and strength reckoned together along a channel: https://www.soest.hawaii.edu/GG/FACULTY/ROWLAND/pdfs/FLOWGO.pdf
- Stalled fronts, swelling and break-outs: https://arxiv.org/pdf/2608.06199 ; skins, banks and pipes from uneven cooling: https://iris.unito.it/retrieve/e27ce42b-b272-2581-e053-d805fe0acbaa/Kolzenburg_et_al_2016.pdf
- Ropes as folds, and their spacing: https://pure.psu.edu/en/publications/ropy-pahoehoe-surface-folding-of-a-viscous-fluid/ ; their size and the two sets: https://core.ac.uk/download/223095905.pdf ; https://gsa.confex.com/gsa/2018NE/webprogram/Paper311084.html
- Toes measured: https://link.springer.com/article/10.1007/s004450050298 ; the four ways a toe is laid: https://pubs.usgs.gov/publication/70200852
- How a field of toes spreads: https://link.springer.com/doi/10.1007/s00445-013-0756-8 ; as a walk by chance: https://ntrs.nasa.gov/api/citations/20140016916/downloads/20140016916.pdf
- Sheets that swell: https://www.usgs.gov/publications/emplacement-and-inflation-pahoehoe-sheet-flows-observations-and-measurements-active ; https://synapsesocial.com/papers/W2153976186
- Nets of streams: https://research-information.bris.ac.uk/en/publications/channel-networks-within-lava-flows-formation-evolution-and-implic/ ; https://ui.adsabs.harvard.edu/abs/2011AGUFM.V41A2484D/abstract
- Pipes, four ways: https://pubs.usgs.gov/publication/70017657 ; holes in them: https://www.usgs.gov/media/images/west-kamokuna-skylight
- Reckoning on a grid of cells: https://link.springer.com/doi/10.1007/s00445-007-0168-8 ; https://riviste.unime.it/index.php/congress/article/view/55 ; pipes in it: https://meetings.copernicus.org/www.cosis.net/abstracts/EGU2008/02644/EGU2008-A-02644.pdf ; https://www.cambridge.org/core/books/modeling-volcanic-processes/lava-flows/208A866F93462EB1273B8ED337614D5D
