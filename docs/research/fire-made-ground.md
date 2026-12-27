# Research: ground that fire makes. Lava flows, glowing avalanches, new land at the sea, the shapes they leave, and how soil comes to lie on them

Looked up and reckoned on 25 December 2026 by the planetary line. Nothing here is built.

**How to read it.** The owner: "i want it ACCURATE". So every statement carries its footing. † was read today in a source listed at the end. ‡ is from general knowledge and was not checked today: to be looked up before anything is built on it. "Reckoned" means worked out here from a formula that is named, with the numbers put in shown.

**Asked by the owner:** "we need lava flows, pyroclastic flows, cooling of lava into new terrain. do the maths on these for the geometry of such things, what patterns they form on the land. as an additional, determine how dirt etc gathers over such things over time, and under what conditions they do. this is all relevant to our world shaping so it's important to recognize, and the hierarchy of things"; "this should also be relevant to our interests for lava forming new islands", "or extending landmasses"; "make note of how it accomplishes this, whether these form shelves/overhangs"; and, for the rock shapes of the pictures sent earlier: "the ones brought about by volcanism alone anyway. the ones from wind and water erosion we can look at later".

**What exists already.** The window that has volcanism wrote `docs/research/volcanism.md` (on the `volcanism` branch until it is joined): a way to run lava over a grid of cells (its section 5, with speeds measured), four clocks of cooling (8), and rock and its shapes (9). `docs/research/stone-that-curls.md`, also there, is about why the ground cannot overhang and how it could. This page does not repeat them. It adds the geometry by formula, glowing avalanches, land made at the sea, which shapes are fire's own, and soil.

## The answer in short

1. **A lava flow's shape follows from two properties of the melt, the slope, and how fast it comes out.** A melt with some stiffness stops on a slope at a thickness that can be reckoned; that one rule gives a flow its depth, its banks and its steep front. How far it runs is set mostly by how fast it is fed and how well it keeps its heat†.
2. **Runny lava makes land in three ways that look unlike:** thin sheets that swell from within to flat plateaus†; rivers between banks they build themselves; and roofed pipes that carry it tens to hundreds of kilometres†.
3. **A glowing avalanche is not lava.** It is a hot cloud of ash and rock that runs along the ground. It fills valleys and leaves ridges nearly bare†. How far it runs can be reckoned from the height it falls and one number for its kind.
4. **Land made at the sea stands on rubble.** Lava shatters in water; the pieces pile up as a steep underwater slope, and the lava then walks out on top of its own pile†. That is why new coast falls into the sea in slabs†, and why an island of loose ash is gone in months while one capped with lava stays†.
5. **Overhangs: yes, fire makes them, in a few known ways** (section 6). None can be held by the ground as the engine has it; they are the first true cases for `stone-that-curls.md`.
6. **Soil on new rock does not begin as weathered rock.** It begins as what falls and blows onto it and what dies on it†. In wet warm country a forest can stand in under 150 years†; in dry country, thousands†.

## 1. Lava: the geometry

### What sets the thickness

Lava is not a plain liquid: it has a stiffness that must be overcome before it moves†, and for that reason a flow takes on a fixed depth and width soon after it starts, and stands with a high steep front where nothing holds it†.

**The rule (reckoned from the balance of weight against stiffness, the standard one‡):** a sheet stops when the pull along the slope equals its stiffness.

    thickness = stiffness / (density × gravity × sine of the slope)

With density 2600 kg/m³ and Earth's gravity:

| Stiffness | On 2° | On 5° | On 10° | On 20° | What melt (the stiffness figures‡) |
|---|---|---|---|---|---|
| 100 Pa | 0.11 m | 0.045 m | 0.023 m | 0.011 m | Hot basalt running in its channel (to 100 Pa there, read; see the check at the end) |
| 1,000 Pa | 1.1 m | 0.45 m | 0.23 m | 0.11 m | Basalt cooling towards its front‡ |
| 10,000 Pa | 11 m | 4.5 m | 2.3 m | 1.1 m | Cooler basalt, clinkery |
| 100,000 Pa | 112 m | 45 m | 23 m | 11 m | Sticky lava |
| 1,000,000 Pa | 1,100 m | 450 m | 226 m | 115 m | The stiffest: domes |

What follows at once:

- **Flows are thick on plains and thin on slopes.** The same lava that lies a metre deep on a mountainside ponds to ten on the plain below.
- **Gravity is in the rule.** On a world with a third of Earth's gravity the same lava lies three times as thick. Flows on small worlds are broader and deeper.
- **Banks.** At a flow's edges the lava is thinner than the rule allows to move, so it stands still and the middle runs on between two walls of its own making. The width of those banks follows from the same stiffness†.
- **The front** is the same rule seen from the end: a wall as high as the flow is thick.

### How fast

For a wide sheet of plain liquid (the rule‡; lava with crystals in it is slower):

    speed = density × gravity × sine of slope × thickness² / (3 × viscosity)

Reckoned: basalt of 1,000 Pa·s, 1 m thick on 5°: 0.74 m/s. The same, 3 m thick: 6.7 m/s. Sticky lava of a thousand million Pa·s, 50 m thick on 5°: 160 m in a day. (That figure is ten times stiffer than the stiffest plain melt read of, a cool rhyolite at a hundred million; with that the rule gives 1.6 km in a day, which no such flow does. So the liquid alone does not set the pace of a sticky flow: its crystals and its crust of blocks do. See the check at the end.) Speed goes with the square of thickness: a river of lava in a deep channel outruns a person; its spreading toes do not.

### How far

- A flow stops when its front has cooled too much to move, however much is still fed in. So length goes up with the rate of feeding†. But for one rate of feeding, lengths differ sevenfold†: the slope, the kind of melt and whether it is roofed all count.
- **A usual rule of thumb (checked on 25 December, see the end):** a channel-fed flow stops when (thickness² × speed) / (heat's rate of spreading in rock × length) falls to about 300. With heat spreading at 0.0000007 m²/s‡, reckoned: 3 m thick at 1 m/s runs 43 km; 2 m thick at 0.2 m/s runs 3.8 km.
- **Roofed lava hardly cools.** In pipes it runs tens to hundreds of kilometres†. This is how broad shield volcanoes and the great lava plains are built.
- **Sticky lavas** advance more slowly but, by one model, can end up longer for the same feeding rate than basalt†, since their thickness keeps the heat in.

### Three faces of runny lava

| Kind | When | Geometry | Footing |
|---|---|---|---|
| **Smooth sheets that swell** | Low rates of feeding and slow fronts† | Set out as sheets 20 to 30 cm thick†. The skin hardens, lava keeps coming in beneath, and the whole sheet rises evenly: to a metre in one to two hours, slower after†; in the end 1 to 5 m†. The top is level, up to some hundred metres across, and ends in steep bent-up edges†. New tongues break out from the swollen front† | † |
| **Rough clinker in channels** | High rates of feeding; open channels† | Needs both fast shearing, which keeps tearing the skin, and enough crystals to give stiffness†. A river between banks, a clinker front | † |
| **Pipes** | In the older parts of a swelling sheet, where the flow settles into chosen ways: within weeks† | A roofed channel; holes in the roof where it fell in; in the end a drained cave | † |

Smooth lava can turn rough on its way; rough never turns smooth again†. So down a volcano's flank the smooth is near the vent and the rough further down, or the smooth lies on gentle ground and the rough where it was steep and fast.

### The pattern on the land

- A field of flows is many tongues side by side and over each other, each taking the lowest way left by the last. A cone grows evenly only because each flow fills what the one before left low.
- Flows follow valleys and turn them into ridges: the lava is harder than what it filled, and later the valley's sides wear away first‡.
- Islands of old ground are left standing in a field, ringed by new rock‡. They keep their soil and their plants, and are where life comes back from.
- Each flow is a patch of one age. Seen from above, a volcano's flank is a quilt of ages; the plants on each tell its age†.

## 2. Cooling into ground

The clocks are in `volcanism.md`, section 8: a crust thickens with the square root of time (measured on Hawaii: metres = 0.0779 × √hours). What it leaves as ground:

| What cooled | Surface left | Whether it fits a ground of one height |
|---|---|---|
| A swollen smooth sheet | A level plate with a cracked, bent-up rim; humps that split open along their crests; pits where it did not swell‡ | Yes, but for the open cracks |
| A clinker flow | A field of loose spiny rubble, 1 to 15 m thick (the thickness: `volcanism.md`), over a solid core‡ | Yes |
| A sticky flow | Blocks the size of rooms; ridges bent like wrinkles across the flow‡ | Yes |
| A thick still body | Columns: `volcanism.md`, section 9 | No: upright faces |
| A drained pipe | A cave, a roof with holes | No |
| A pond that drained | A level floor with a ledge round its walls at the old level‡ | The ledge, if it overhangs: no |

## 3. Glowing avalanches

### What they are

A current of hot ash, rock and gas, heavier than air, that runs along the ground†. Two kinds matter, and one current can be both at once, a dense part below and a thin cloud above†:

| Kind | From | Size and reach | Leaves |
|---|---|---|---|
| **Of blocks and ash** | A dome or thick flow of sticky lava that breaks off and falls† | Small volumes†; kilometres | Rubble of angular blocks in ash, dense (1600 to 2000 kg/m³)† |
| **Of pumice and ash** | A column of eruption that falls back, or boils over | From under 0.1 to over 3,000 km³ in one flow†. One ran more than 170 km† | A sheet of ash and pumice. If hot enough it welds to solid rock, usually only in its thick middle† |

### The geometry

- **It goes where the ground is low.** Deposits are much thicker in valleys than on ridges†. At one volcano, flows that reached over 10 km left more than 60 m in narrow valleys†.
- **Two shapes of sheet†:** thick for its width, pooled in valleys (thickness to breadth a hundredth to a thousandth); and thin for its width, draped over everything as a veneer (a ten-thousandth to a hundred-thousandth). Most of the greatest sheets are of the thin kind†.
- **So a great one makes a plain.** It fills a country's valleys level and leaves a flat or gently sloping plateau, in which rivers later cut canyons with walls of welded rock‡.

### How far: the rule of the cone

The quickest rule in use, and a fair one for the runout†: draw a straight line sloping down from the top of the falling column; where it meets the ground, the avalanche stops.

    reach = height fallen / (the kind's number)

The number is the drop divided by the run. Small dense avalanches have a large number, the great thin ones a small number (about 0.2 was read for pyroclastic flows as the small end of the number, see the check at the end; the rest‡: to 0.4 for the smallest, 0.1 down to a few hundredths for the great). Reckoned: 1,000 m of fall at 0.3 gives 3.3 km; 3,000 m at 0.1 gives 30 km; 2,000 m at 0.05 gives 40 km. The rule does not know valleys by itself†: on real ground the line is drawn in every direction and the land cuts it off where it stands higher.

**What it can climb (reckoned from speed turned into height‡):** height = speed² / (2 × gravity). At 25 m/s, 32 m; at 50, 127 m; at 100, 510 m. So ridges of some hundred metres stop the slow and are overrun by the fast.

**How fast and hot, as found:** at one volcano 25 m/s four kilometres out, under 15 m/s at seven†, at 300 to 500 degrees, the later ones under 200†. The 170 km one is reckoned to have gone at only 5 to 20 m/s, fed for hours†: reach came from being fed long, not from speed. Half of all deaths by such currents were within 10 km of the volcano and nine tenths within 20†.

### Cooling

A welded sheet shrinks and cracks into columns as a thick lava does‡. An unwelded one stays soft: easily cut by water into gullies and towers (wind and water: later).

## 4. Land made at the sea

### How lava extends a coast

1. Lava reaching the sea shatters; the glassy pieces pile up as black sand and rubble and slide down as a steep underwater slope†.
2. The lava then flows out over its own pile and builds a level shelf of solid rock on top of it†.
3. The shelf grows seaward as long as lava comes†.

Measured after one eruption: deltas up to 250 m thick, reaching more than a kilometre out from the new shore and down to 750 m of water†.

**The shelf stands on loose rubble†, and can overhang deeper water†.** So it breaks off, in slabs, without warning†. Where it has, new lava builds out again a few metres lower than before, and what looks like an old sea cliff behind it is the scar of the break†. Sea water reaching hot rock or an open pipe sets off explosions of steam that throw rock over 100 m† and can build small cones of spatter at the shore, with no vent of their own under them†.

**What makes the most of it:** how the lava is built decides how fast the sea takes it back†. Over one new lava field the sea removed 9 parts in a hundred of what had been erupted, running water 1†.

### How an island is born, and whether it stays

- An eruption under shallow water is all explosions: sea water and melt make ash and cinders, and a cone of loose wet ash rises above the waves†.
- **Loose ash does not last.** Waves wash it away with every swash†. An islet beside the one below was gone within the year†. Of 24 islands made since 1963, some lasted years or decades, others weeks or months†.
- **An island stays if lava caps it.** Once the vent is cut off from the sea, the explosions stop and lava flows, laying hard rock over the loose pile† and building a delta of its own†.
- **And if its ash turns to stone.** In the warm wet inside of the pile the ash altered to a hard tuff within years: first seen 6 years after the start, and after 35 years eight parts in ten of the ash above the sea†.

The one island watched from birth: 3.5 years of eruption†; 2.65 km² when it ended, 1.47 km² 31 years later, 1.3 km² after 45†. What is left in the end is expected to be the stone core alone, a crag, about a century on†. A new island comes about twice a century on Earth†.

### What this means for coasts

New volcanic coast is: a low black shelf with a sharp edge and deep water close in; black sand in the bays; cliffs where the sea has cut back, cut fastest in the loose layers between flows. Old volcanic islands are what waves, rain and sinking have left of this.

## 5. Shapes that fire alone makes

Only those whose cause is volcanic. What wind and water carve out of volcanic rock is left for later, as asked.

| Shape | Made by | Size | Footing |
|---|---|---|---|
| **Cinder cone** | Cinders thrown from one vent, falling back and sliding to rest | Usually under 330 m high, built in one spell of months†; crater walls under 34° inside† | † |
| **Spatter cone, spatter wall** | Clots of melt that land still soft and stick; walls along a crack | Small, steep: inner slopes to 63°† | † |
| **Ash cone and ash ring** | Melt meeting water: explosions | Cone: rims 100 to 800 m above the floor, slopes over 25°†. Ring: low and wide‡ | † and ‡ |
| **Blast crater with a lake** | Explosions below ground level | To 2 km across in the ones measured; walls under 47°; near round† | † |
| **Pit** | The roof over an emptied space falls in | Walls from gentle to all but upright: 16 to 86°† | † |
| **Dome** | Lava too stiff to flow away piles over its vent | Section 1: hundreds of metres thick | Reckoned |
| **Swollen plate, hump, pit** | Section 1 | Plates to hundreds of metres across, 1 to 5 m high† | † |
| **Channel with banks; pipe; skylight** | Section 1 | | † |
| **Columns** | `volcanism.md`, 9 | | There |
| **Lava shelf at the sea; shore cone** | Section 4 | | † |
| **Pillows** | Lava under water, each tongue chilled to a sack‡ | About a metre‡ | ‡ |
| **Moulds of trees** | Lava sets around a trunk, which burns out‡ | A pipe the width of the tree‡ | ‡ |
| **Welded plateau** | Section 3 | To thousands of km³† | † |

## 6. Shelves and overhangs: which, and why

The owner's question, answered shape by shape. "Cannot be held" means the ground as the engine has it, one height for each spot.

| Shape | Overhangs? | Why | Lasts |
|---|---|---|---|
| The lava shelf at the sea | Yes: it can stand out over deeper water† | Solid rock laid on a pile that slumps away beneath it | Days to years; then it falls† |
| A pipe, a cave, a skylight's rim | Yes | The roof set while the lava beneath drained | Thousands of years, until the roof falls‡ |
| A ledge round a drained pond or inside a pipe | Yes, a little | Crust set at the lava's level and was left when the level fell‡ | Long |
| A hump split open | Hollow under the slabs | Lava drained from under a raised crust‡ | Long |
| A thin blistered crust over gas | Hollow, and breaks under a foot‡ | Gas gathered under the skin | Long, where no one walks |
| Spatter cones and chimneys | Steep to overhanging lips | Clots stick where they land | Long |
| A pit's rim | Upright to overhanging† (to 86° measured†) | The roof fell from under it | Until it crumbles back |
| Columns | Upright; overhang where the foot has fallen away | Cracks at right angles to the cooling face | Very long |
| A flow's front, a bank, a cone's side, a delta's underwater slope | No: all rest at the angle loose or stiff stuff stands at | | |
| A welded sheet's cliff, towers, arches, sea caves | These are water's and wind's work on fire's rock | | Later |

So fire's own overhangs are of three causes only: **a crust left when what was under it went away** (pipes, ledges, humps, blisters, pits), **solid rock built out over a loose pile** (the sea shelf), and **stuff that sticks where it lands** (spatter). All three can be reckoned from what the lava model already knows: where lava stood, how high, and where it drained.

## 7. How soil comes to lie on it

### What is found

- **First soil is not rotted rock.** On new lava it is fallen leaves, bark and dead roots turned by small life into a thin, rich, wholly organic layer†.
- **Rain decides the pace.** On one island, rain runs from 5 to over 500 inches a year†; on the wet side a forest can stand in under 150 years†, on the dry side the order of plants is still changing after thousands of years, and the oldest ground looked at there, tens of thousands of years, carries shrubs†.
- **The lava's surface decides who comes first.** Lichens sooner on rough clinker; ferns and trees sooner on smooth lava†, where cracks hold what gathers.
- **Nitrogen comes before soil.** On clinker flows 10, 52 and 142 years old: after 52 years what fixed nitrogen was mostly a blue-green alga, and all the nitrogen there could be accounted for by such fixing; after 142 years it was bacteria living on fallen leaves and twigs†. (Lightning's share: `lightning.md`.)
- **Ash from later eruptions** laid on a flow gives it a start that bare rock lacks‡; how much, on one much-studied volcano, is said to want more study†.

### Where it gathers, and under what conditions

| Condition | Effect | Footing |
|---|---|---|
| **Rain and warmth** | The more of both, the faster. Dry or cold: very slow | † for rain; ‡ for warmth |
| **The shape of the surface** | Cracks, hollows, the gaps in clinker and the lee of blocks catch dust, ash, seeds and water. Smooth bare plates shed them | †, and ‡ for the detail |
| **Slope** | Steep rock sheds what falls on it; level rock keeps it | ‡ |
| **What falls from the sky** | Ash from any eruption downwind; dust from dry country; salt and spray near the sea | ‡ |
| **Life near by** | Islands of old ground left in a flow, and the flow's edges, seed it. The middle of a wide field is last | ‡ |
| **What the rock is** | Glassy ash rots to clay in centuries to thousands of years and makes rich soil; solid lava takes far longer‡ | ‡ |
| **Burial** | A new flow or a glowing avalanche buries the soil and starts the clock again. The old soil stays as a red baked layer between flows‡ | ‡ |

### Ground that bears nothing yet (added by the volcanism line, 25 December 2026)

The owner: "keep in mind that dirt accumulates differently on terrain that doesn't already support vegetation. look into that before you start".

It does, and in nearly every way. Where plants stand, they make the dirt (litter), hold it (roots), catch more of it (stems slow the wind) and shield it from rain. Bare ground has none of the four, so three other things rule:

- **Bare rough rock catches dust by its roughness alone.** A lava flow is dark bare rock that plants cannot take at first, but its roughness lets it trap fines in its hollows quite fast†. The first soil is made of what came from outside the flow, so its pace is that of the dust and organic matter arriving†. In dry country the dust gathers tens of centimetres *below* the surface, in the gaps, where it holds the water a seed needs, and the rubble above shades the seedling†. So on bare lava the dirt is under the stones, not on them.
- **How much arrives decides it.** Measured in hollows and fallen pipes of dated flows in dry country: 4.8 to 8 mm in a thousand years†. Where there is no great source of dust, flows up to 13,000 years old carry only thin, wholly organic soil on at most a quarter of their surface†; with a source of dust, a mineral soil. Two ways to soil, by whether dust comes†.
- **A stony surface rises on its own dust.** In deserts a layer of stones traps dust that settles beneath it; the stones are lifted as the dust thickens, to a metre or more of stone-free dust under a skin of stones†. So bare stony ground does not stay as it was: it becomes a pavement of stones over fine earth.
- **Loose ash with nothing growing on it does not gather: it goes.** New ash and pumice are stripped first by wind, then by water, down to a coarse skin of the larger pieces, a pavement again†; gullies cut it within years†. Rain packs the surface, which slows the loss†. On gentle slopes most of the ash was still there after thirty years†: where plants came back, litter gathered and soil began; where it stayed bare, it was only splashed about and mixed†. What stops a seedling there is the ground moving under it more than any lack of food†.
- **Wind brings the start.** Dust, spores and small dead creatures blown in are the first food on such ground†.
- **Rough before smooth.** Rough clinker is taken sooner than smooth lava, because seeds and dust lodge in it†. (Section 7 above has smooth lava ahead for ferns and trees, from another source: cracks in smooth lava hold water. Both are read; they are about different plants and climates, and the engine should let roughness catch dust and cracks hold water as two things.)

**For the engine: two rates, not one.** Depth of loose cover grows

- on **bare** ground by what the wind brings × how well the surface catches it (roughness: clinker and blocks high, smooth plates and glass low, loose ash below nothing: it loses), kept only where it is sheltered (hollows, gaps, the lee), and lost on slopes to wind and rain;
- on **planted** ground by all of that, and by litter, which is far more, and with little lost.

Between the two is a threshold: once there is enough cover in enough places for plants to hold, the second rate takes over and the ground runs away from bareness. That is why young flows are bare for long and then green quite suddenly, and why a flow in dry country can stay black for thousands of years.

### The order in which cover comes

1. Dust, ash and salt in cracks: from the first year.
2. A film of the smallest life, lichens and mosses: years to decades.
3. Ferns and the first woody plants in cracks and hollows, each making its own pocket of litter: decades.
4. Litter joins into a layer; a wood stands: a century or two where wet†, thousands of years where dry†.
5. The rock under it rots into true mineral soil: thousands to hundreds of thousands of years‡.

For the engine this is one number for each place, **depth of loose cover**, which `ground-that-slides.md` already asks for, growing by a rate that is the product of rain, warmth, how well the surface holds what falls, and what falls there; set back to nothing by burial. The plant line then reads it: what can root in a crack, what needs a hand's depth, what needs a metre.

## 8. The hierarchy: what must be there before what

| # | What | Reads | Gives | Whose |
|---|---|---|---|---|
| 1 | **The melt's two numbers** (stiffness, runniness) by kind of volcano and by heat | The volcano's record (there) | Everything below | Volcanism |
| 2 | **A list of sheets**: for each flow or fall, where, how thick, of what, and when | 1, the eruption list (there), the ground | The ground's height as seed plus sheets; the rock at a place; its age | Volcanism; asked for by `volcanism.md` and `ground-that-slides.md` alike |
| 3 | **Lava over the ground**: thickness by the rule of section 1, banks, pipes, swelling | 1, 2 | Flows as sheets | Volcanism (its grid of cells; this page's rules are its checks) |
| 4 | **Glowing avalanches** by the rule of the cone, laid down thick in the low and thin on the high | 2, the column's height (there) | Sheets of ash; plains; buried valleys | Volcanism |
| 5 | **The sea's edge**: rubble slope, shelf, break-off, steam cones; islands that stay or go | 3, the sea's level and waves (there) | New coast, new islands | Volcanism with the planetary line (coast, tides) |
| 6 | **Surface kind of each sheet**: plate, clinker, blocks, ash, welded | 3, 4 | Colour, roughness, what holds cover | Volcanism; the ground's colours ("cover by cause") |
| 7 | **Depth of loose cover** growing with time | 2, 6, rain and warmth (there), ash fall (there) | Soil for plants; what slides | Planetary |
| 8 | **Plants returning** | 7, what grows near | Green on old flows, bare on young | Planetary |
| 9 | **Shapes with more than one surface**: pipes, ledges, shelves over water, pits, columns | 2, 3 and `stone-that-curls.md` | Caves and overhangs with a cause | After the ground can hold them |
| 10 | **What water and wind make of it** | All above | Canyons in welded sheets, towers, sea stacks | Later, as the owner said |

Two things in this table come before everything and are not built: the **list of sheets** (2) and, for anything that overhangs, a ground that can hold **more than one surface** (9). Lava that flows is rows 1 to 3; it needs no overhang to be worth having.

## What was not looked up, and is owed before building

The stiffness and runniness of each kind of melt, with their change by heat. The rule of thumb for a flow's length. The numbers for each kind of glowing avalanche. Humps, pits and ridges on swollen lava, in metres. Pillows. How fast ash rots to clay. How deep soil lies on flows of known age in more than one climate. All are marked ‡ above.

## Checked by the volcanism line, 25 December 2026

Asked by the handoff: the three things building leans on most. What each
search gave, and what is still owed.

| Claim | Outcome | What was read |
|---|---|---|
| **The rule of thumb for a flow's length** | **Holds, in the form used here.** Flows are found to stop when the number has fallen to about 300, for runny and for more sticky lavas alike. The number is written as (flow each second × thickness) / (heat's spreading × length × width), which is thickness² × speed / (heat's spreading × length), as on this page. The rule still leaves the sevenfold spread for one rate of feeding | Wilson and Pinkerton, a classification of flow fields; Gregg and Fink 1996; Pinkerton and Wilson 1994 |
| **Runniness (viscosity) by kind** | **Partly read; one figure here was too high.** Basalt: a hundred to a thousand Pa·s (course notes), about 3,500 at 1,200 °C and as low as 10 (an encyclopedia); in a channel on Hawaii and Etna a thousand to ten thousand. Rhyolite: a hundred thousand at 1,200 °C to a hundred million at 800 °C. Nothing read gives a thousand million for a plain melt; the page now says so. Andesite and dacite: not read as numbers, only as lying between | The course notes and encyclopedia below; Harris and Rowland's channel model |
| **Stiffness (yield strength) by kind** | **Mostly still owed.** Read: basalt in a channel has from next to nothing to 100 Pa, rising at the front. So the table's first row was ten times too stiff for running basalt; a row was added. The rows of 10,000 to 1,000,000 Pa are not confirmed by anything read | Harris and Rowland's channel model |
| **The number of the cone, by kind** | **One end read, the other still owed.** For pyroclastic flows the drop over the run is "as small as" about 0.2; for avalanches of rock the number falls as the volume grows; at one volcano the largest and finest-grained flows of blocks and ash ran furthest, and grain flows there needed ground steeper than 6 degrees (a number of 0.1) to keep moving. Nothing read gives the "few hundredths" of the great sheets, though the 170 km sheet in section 3 implies it | Hayashi and Self 1992; Charbonnier and Gertisser on Merapi; Bardintzeff 1984 |

What this means for building: the length rule and the cone can be used as
checks. The melt's two numbers cannot yet be a table by kind: runny basalt
is on firm ground, the sticky end is not, and there the crust and the
crystals matter more than the liquid. Until that is read up, sticky
flows should take their thickness and reach from what such flows are
measured to be (`fire-that-flows.md`, the table by kind), not from the
formula.

Still owed, unchanged: humps, pits and ridges in metres; pillows; how fast
ash rots to clay; depth of soil on flows of known age in more than one
climate.

The same night this line wrote `fire-that-flows.md` without knowing of
this page: lava, glowing clouds, mud and flying rocks as they look and
behave, with steps F1 to F7. The two agree. This page is the geometry and
the order; that one adds mud, flying rocks, the second cloud that rises
off a glowing avalanche, and what the engine has today. Where they give
steps, this page's order stands: the list of sheets first.

## Sources

- Added by the check: flows stop near 300. https://ntrs.nasa.gov/citations/19940016406 ; the number written out. https://core.ac.uk/download/37768351.pdf ; runniness. https://Wikipedia.com/wiki/Lava ; pyroclastic flows against avalanches of rock. https://earthref.org/ERR/39214/ ; Merapi. https://dx.doi.org/10.1007/BF00301144

- Hulme, "The Interpretation of Lava Flow Morphology" (1974): https://academic.oup.com/gji/article-pdf/39/2/361/1711595/39-2-361.pdf
- Harris and Rowland, "Effusion rate controls on lava flow length and the role of heat loss: a review": https://www.soest.hawaii.edu/GG/FACULTY/ROWLAND/pdfs/GPLW_Lavas.pdf ; on lengths differing for one rate: https://link.springer.com/doi/10.1007/s004450050020 ; a model of banks and channels: https://link.springer.com/doi/10.1007/BF00304106 ; sticky against runny: https://eprints.lancs.ac.uk/id/eprint/22512
- Hon, Kauahikaua, Denlinger and Mackay, "Emplacement and inflation of pahoehoe sheet flows" (1994): https://pubs.usgs.gov/publication/70017862 ; as quoted: https://geo.mtu.edu/KeweenawGeoheritage/IRKeweenawRift/Moving_lava/Moving_lava.html
- Cashman, Thornber and Kauahikaua on smooth turning rough (1999): https://pages.uoregon.edu/cashman/pdfs/Cashmanetal1999.pdf ; course notes: https://www.sfu.ca/earth-sciences/courses/ugrad/webpages/OLD/421/Lect_3_Effusive.pdf
- Glowing avalanches and their deposits: https://volcanology.geol.ucsb.edu/deposits.htm ; https://www.nps.gov/articles/000/pyroclastic-flows-and-ignimbrites-and-pyroclastic-surges.htm ; thick and thin sheets: https://www.ncbi.nlm.nih.gov/pmc/articles/PMC5493644/ ; the cone rule against fuller models: https://pubs.usgs.gov/publication/70197123 ; the 170 km sheet: https://link.springer.com/article/10.1038/ncomms10890 ; speeds and heat at one volcano: https://doi.org/10.1007/BF01073512 ; blocks and ash: https://en.wikipedia.com/wiki/Block_and_ash_flow ; deaths by distance: https://preventionweb.net/quick/78542 ; two layers: https://repository.dl.itc.u-tokyo.ac.jp/record/52829/files/A34648_summary.pdf
- Lava at the sea: Soule and others on the deltas of 2018: https://link.springer.com/10.1007/s00445-020-01424-1 ; a delta fed by clinker lava: https://link.springer.com/article/10.1007/s00445-024-01743-7 ; shelves, their fall and what is built after: https://hilo.hawaii.edu/csav/gallery/littoral.php ; https://www.usgs.gov/media/images/lower-bench-grows-seaward-again-after-lava-delta-collapse-kilauea ; https://www.usgs.gov/media/images/shore-parallel-lava-delta-cracks-kapoho-and-vacation-lots-areas-lava-del ; explosions and shore cones: https://volcanoes.usgs.gov/vsc/file_mngr/file-186/Mattox%20and%20Mangan_hydrovolcanic%20explosions.pdf ; https://www.soest.hawaii.edu/GG/FACULTY/ROWLAND/pdfs/Circular_Cones_BV.pdf ; sea against river on a new field: https://diposit.ub.edu/bitstreams/0b651c02-928a-4e93-baa2-ffcec272a2e5/download ; how the lava's build decides the coast's retreat: https://orca.cardiff.ac.uk/id/eprint/187292/1/esp.70318.pdf
- The island watched from birth: https://www.usgs.gov/publications/geological-monitoring-surtsey-iceland-1967-1998 ; https://surtsey.is/wp-content/uploads/2020/06/Surtsey-2020_14_63-77_GEOLOGY_Erosion-and-sedimentation-in-Surtsey.pdf ; https://doi.org/10.1038/SREP11498 ; https://en.wikipedia.org/wiki/Surtsey ; https://webarchive.unesco.org/web/20190903102254/http://whc.unesco.org/uploads/nominations/1267.pdf ; islands since 1963: https://www.usgs.gov/publications/growth-and-erosion-volcanic-islands-1963-analyzed-multi-sensor-satellite-data-and
- Small volcanic shapes measured: https://www.frontiersin.org/journals/earth-science/articles/10.3389/feart.2022.910107/full ; https://en.Wikipedia.com/wiki/Ash_cone ; https://www.nps.gov/subjects/volcanoes/anatomy-of-a-volcano.htm
- Soil and plants on lava: https://www.usgs.gov/news/volcano-watch-lava-flow-forest-primary-succession ; https://www.nps.gov/parkhistory/online_books/science/5/chap2.htm ; nitrogen on flows of three ages: https://doi.org/10.1023/A:1006441726650 ; the dry side: https://escholarship.org/content/qt60k69468/qt60k69468.pdf?t=nupq8v ; rain and soils of the island: https://archive.org/download/biostor-234259/biostor-234259.pdf ; another volcano, and ash: https://hira.hope.ac.uk/621/1/James%20et%20al%20Etna%20Soils%20-%20article.docx
- Added for bare ground: lava's roughness traps fines; dust under the surface. https://gsa.confex.com/gsa/2009AM/webprogram/Paper166562.html ; rates in hollows and pipes. https://www.osti.gov/biblio/5097640 ; two ways to soil on flows of 2 to 18 thousand years. https://pubs.usgs.gov/publication/70032389 ; stones rising on dust. https://gfzpublic.gfz-potsdam.de/pubman/item/item_1423173_9/component/file_1917907/1423173.pdf ; thirty years of ash on slopes. https://faculty.washington.edu/bcollins/publications_pdfs/Collins%20and%20Dunne%202019%20Thirty%20years%20of%20tephra%20erosion%20following%20the%201980%20eruption%20of%20Mount%20St%20Helens.pdf ; ash stripped to a pavement; what wind brings; rough before smooth. https://faculty.washington.edu/moral/pdf/Folio%2007.pdf ; https://faculty.washington.edu/moral/pdf/Folio%2002.pdf ; https://faculty.washington.edu/moral/pdf/Folio%2006.pdf ; ground that moves under seedlings. https://faculty.washington.edu/moral/publications/1997%20Tsuyuzaki%20et%20al.pdf
