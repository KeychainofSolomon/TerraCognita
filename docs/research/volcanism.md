# Research: volcanoes that work, from the mantle to the ash on a leaf

Looked up and reckoned on 24 December 2026. Nothing here is built. Three things were measured for it and are marked so.

**Who:** the window of the astronomical line, which the owner gave volcanism on 24 December 2026 (see `working-together.md`). Branch `volcanism`.

**Asked by the owner:** "do the geometry math on volcanoes, their inner-workings, magma chambers, the sorts, connections to the mantle. we're gonna need a pressure building and releasing system for volcanoes too. one that works on both geological and on normal in-game play timeframes. a volcano should be able to spontaneously erupt and alter the landscape if it so desires. and it should be able to do so without lagging everything to shit". Then: research "whether other games have successfully done this exact thing before", "simulating lava flows in game, ash clouds and gaseous releases ... gases especially since they'll influence the climate". And after: "we can finally start filling in those flat textured circles with the stones/minerals"; "cliffs, craggy shores, basalt formations"; "keep in mind terrain elevations"; "make very, very sure that the engine can comfortably support volcanic eruptions and volcano creation"; "mechanisms for cooling as well on geological timescales"; "set up a sensible hierarchy for what does what and when"; "there are several volcano types! and account for the weather too!"; "i'd be ok with this taking between 3 to 10 gb ram".

It builds on `landforms-and-deep-time.md`, section 2, which already has the kinds of volcano, what is left of one at each age, and what comes out. That is not repeated. New here: the inside, the pressure, eruptions while playing, lava, ash, gases, cooling, rock, and what it costs.

Marks: a number with a source is in the list at the end. "(not looked up)" is general knowledge, to be checked before it becomes a constant.

## The answer in short

1. **Nobody has done this whole thing.** One game simulated lava that reshapes land, on one small island at a time. Games with whole planets have volcanoes as scenery or as scripted events. The pieces all exist, in games and in the tools that volcano observatories use; putting them on a streamed planet with one clock for a billion years and for an afternoon is new.
2. **One formula can run a volcano on both timescales.** Melt arrives at a steady rate; the chamber's walls hold until the pressure passes what rock can bear; what comes out is a fixed small share of the chamber; then it fills again. That gives a small basalt volcano an eruption every few years and a great sticky one every twenty thousand, from the same four numbers. Because it is a formula, any moment of history can be asked for without stepping through it.
3. **An eruption is an entry in a list, not a running simulation.** The world is its seed plus an ordered list of what erupted, when, and how much. Only an eruption near the player is worked out in detail, by one small grid on a side thread.
4. **It fits easily.** Measured: lava over a 10 km square at 20 m cells costs 0.15 thousandths of a second a step for an ordinary eruption and 2 for a flood, on one core. The ground under it is remade at 12 to 16 thousandths of a second a patch. Memory: well under 1 GB for all of volcanism, beside the 3.3 GB the engine was measured to use today. The one thing the engine cannot do today is change its ground while running; that is the real work (section 10).

## 1. What others have done

| Who | What they did | What it shows us |
|---|---|---|
| From Dust (2011) | A god game whose whole world is a simulation of sand, water, lava and plants, lava cooling to rock. The whole map is computed every frame whatever happens, at a steady 30 frames a second on the consoles of its day; two years of tuning | Lava that builds land in real time is old news on a small fixed map. Their rule "compute everything, always" is what a planet cannot do |
| Dwarf Fortress | Volcanoes are tall pipes of magma in obsidian. Its own wiki: they "do not explode, erupt, nor spew noxious fumes"; drained magma refills | Even the deepest world simulation left eruptions out |
| Outer Wilds | A volcanic moon throws lava bombs at the planet below on a fixed timetable; they break its crust | Scripted, and loved. A timetable the player can learn is good play |
| A WorldBox mod, "Living World" | Sleeping volcanoes that rumble for years before erupting; lava builds rock and fertile ground; it changes fewer tiles a second when the game runs slowly | Warning before eruption, and work that yields to the frame rate: both worth copying |
| A hobby "Volcano Simulator" | Lava on the graphics card: thickens as it cools, builds banks along its channel, crusts over, changes the ground for good | One person can do convincing lava in real time today |
| SimEarth (1990) | Volcanoes as events that put dust and gas into a simple climate model (from memory, not looked up) | Gases feeding climate in a game is thirty-five years old |
| Observatory tools: MOLASSES, MAGFLOW, Q-LavHA, MrLavaLoba | Lava over a height map by passing it from cell to cell under simple rules; used to forecast real flows, some in near real time | The method to use. Simple versions need only: the ground, the vent, the volume, how thick lava ends up |
| Graphics research: "virtual pipes" (1995, on the graphics card since 2007) | Water as columns joined by pipes; later given viscosity. The base of most real-time erosion | The alternative method, if lava should also slosh and pond like a liquid |

**So:** lava on a height map is solved. Eruptions that happen by themselves on a world one can walk, by a cause that also wrote the world's history, were not found anywhere.

## 2. The inside of a volcano

### Where the melt comes from: three sources

| Source | Why rock melts there | Melt | Engine has |
|---|---|---|---|
| **Hot spot** | A column of hot rock rises from deep in the mantle; less pressure, so it melts | Runny, dark (basalt). Steady for tens of millions of years | `plates::HotSpot`, with strength |
| **Where a plate dives** | The sinking plate carries water down; water lowers the melting point of the rock above | Sticky, pale, full of gas. Explosive | `Meeting` of plates; the belt behind a trench |
| **Where plates part** | Rock rises to fill the gap and melts | Runny. Long cracks, not mountains | Ridges and rifts |

### The plumbing, as geometry

From below upward, with the numbers a volcano is made from:

| Part | Shape | Size | What it does |
|---|---|---|---|
| **Source region** | Not drawn | 50 to 150 km down (not looked up) | Sets the supply: cubic kilometres of melt a year |
| **Deep store** | A wide flat lens at the base of the crust | Much larger than the chamber | Feeds the chamber; smooths the supply |
| **Chamber** | Most often flat, like a thick coin; also round or upright | Often some 3 km down; from under 1 km3 to thousands | Where pressure builds. The only part that needs a state |
| **Feeder** | A crack a metre or so wide that melt opens for itself (a dyke); round only near the top | Kilometres long | Decides whether an eruption reaches the surface at all |
| **Vent** | At the top, or on the flank along a line of weakness | | Where shapes of section 3 are put down |
| **Side stores and sheets** | Flat sheets between layers (sills), walls (dykes), a ring around a fallen roof | | The hard parts that stand as towers and walls when the cone is gone (already in `landforms-and-deep-time.md`) |

For the engine a volcano is a record of some twenty numbers: where; which source; supply; chamber volume, depth and flatness; how sticky and how gassy the melt; the height and kind of what stands above; when it began; and the list of its eruptions. All shapes follow from these.

### The outside, by kind: the geometry

Each is a height added to the ground as a function of distance from the vent, so it can be asked for any point (rule 4).

| Kind | Profile | Fixed ratios | Follows from |
|---|---|---|---|
| **Shield** | Nearly straight, 2 to 10 degrees, flattening at the top; a pit on top | Width some 20 times the height | Volume: a cone of volume V and slope s has height (3 V s² / π)^(1/3). Already how `plates::volcano` reckons |
| **Layered cone** | Hollow curve: a gentle foot rising to about 30 degrees near the top. Height falls with distance by an exponential plus a straight part (the form to be fitted; not looked up) | | Volume, and how explosive (more ash: steeper top) |
| **Cinder cone** | A straight-sided heap with the top cut off | Height 0.18 of the width; crater 0.40 of the width; about 30 degrees. With age the height falls to 0.08 of the width | One eruption's volume |
| **Caldera** | A flat floor inside a ring of cliffs | As wide as the chamber below; as deep as (what was erupted) / (its area) | Happens when one eruption empties too much of the chamber for its roof to stand |
| **Dome** | A steep blunt lump | Height about a third of the width (not looked up) | Sticky melt, small volume |
| **Crack and flood** | No mountain: sheets 10 to 50 m thick, stacked | | Very high rate, runny |
| **Ring of ash around a hole (maar)** | A hole wider than deep with a low rim | | Melt meets water in the ground |
| **Table mountain** | Flat top, steep sides | Top at the height the ice had | Erupts under ice |
| **Under the sea** | Pillows and steep-sided mounts; flat-topped once planed by waves | | Depth of water |

**Terrain heights.** Everything a volcano makes is added to, or cut from, the ground in the order it happened. Three things then follow by themselves and must be let to follow: the climate reads the new height (snow on a tall cone); the drainage of geology step 1 is run again (a flow dams a valley and a lake fills; a caldera holds a lake); and the tallest a volcano may stand is still `plates::tallest(gravity)`.

## 3. Pressure: building and letting go

### The physics, as found

- A chamber's walls fail when the melt presses harder than the weight of the rock above by more than the rock's strength in tension: 0.5 to 9 MPa measured in boreholes, most often about 3.
- What then comes out is: (chamber volume) × (the pressure above the weight of rock) × (how squeezable the melt and the chamber are). Without gas bubbles that is a thousandth of the chamber or less. With gas bubbles the melt is far more squeezable and eruptions are far larger: this is why gassy sticky volcanoes erupt rarely and hugely.
- During the eruption the pressure falls away exponentially, and with it the flow: fast at first, then tailing off.
- A chamber under about 0.01 to 10 km3 (by water content and depth) cannot erupt at all: the pressure is gone before the crack reaches the surface. So a young volcano grows unseen first.
- How often a chamber erupts is set by three times: how fast melt arrives, how fast the chamber cools, and how fast warm rock around it gives way without breaking. A large hot chamber swells quietly and seldom erupts; it stores, until something large happens.
- Over the whole Earth, the time between eruptions of one size is random with a fixed mean (an exponential spread), and each step up in size is about ten times the volume. Mean time between eruptions somewhere on Earth: of at least a million m3, 24 days; ten million, 80 days; a hundred million, 1.8 years; a cubic kilometre, 14 years; ten, 72 years; a hundred, 2,800 years.

### The model proposed: four numbers and a seed

For each volcano:

| Number | Meaning | Comes from |
|---|---|---|
| **Supply** Q | km3 of melt a year into the chamber | Strength of its source × how hot the planet still is (section 8) |
| **Chamber** V | km3 | Grows with what arrived and did not erupt |
| **Give** b | How squeezable: small for dry runny melt, some ten times more for gassy melt | Kind of source |
| **Hold** P | The pressure the walls bear: rock strength, plus the weight of the mountain above the chamber | Rock; height of the edifice. A taller volcano holds more, so it erupts less often and more at once |

Then:

- **One eruption gives** E = V × b × P.
- **Time to fill again** T = E / Q.
- **Only a share reaches the surface.** Most melt freezes below; a tenth to a fifth erupts (not looked up). The rest thickens the crust and is the hard plumbing found later.

Two worked cases, with round numbers:

| | Chamber | Give × hold | One eruption | Supply | Every |
|---|---|---|---|---|---|
| A runny volcano on a hot spot | 10 km3 | 0.001 | 0.01 km3 | 0.003 km3 a year | 3 years |
| A great gassy chamber behind a trench | 1,000 km3 | 0.02 | 20 km3 | 0.001 km3 a year | 20,000 years |

Both are of the size seen on Earth. Nothing is set by hand except the four numbers.

### What sets eruptions off: the ground's own movement

The owner on 24 December 2026, asked how often eruptions should come: "eruptions should be triggered by geological movements just like on earth. if it's an era where there's a lot of that, then yes. refer back to tectonic plate movement, for one. look into what other causes of volcanism might be."

So the rate is not a setting. It follows from causes, and there are two kinds: what makes melt, and what lets it out.

**What makes melt (the supply).**

| Cause | How | Follows in the engine from |
|---|---|---|
| **A plate dives** | Water carried down lowers the melting point above it | Which edges close, and how fast. Faster closing, more melt (the proportion: not looked up) |
| **Plates part** | Rock rises into the gap and melts as the pressure falls | Which edges open, and how fast |
| **A hot column from deep down** | Steady for tens of millions of years | Hot spots |
| **The head of a new column arriving** | A flood of lava, far beyond anything else, for under a million years. Many lie at the edges of continents and came with a continent's breaking; a few million years lie between the flood and the break | A dated event of the world's history. With plates through time (step 6): when a land splits |
| **The root of a mountain belt drops off** | Thickened crust has a heavy root; when it sinks, hot rock rises into its place. Volcanoes long after the mountains rose, with no plate edge near | Old seams between the pieces of continents (step 2a has them, with ages) |
| **The edge of thick old land beside thin crust** | A slow roll in the mantle at the step | The inner edges of continents |
| **Old cracks pulled open again** | Stretching far from any edge, along an old seam | Stress from the plates on old seams |
| **A great fall from the sky** | Proposed as a cause of melting; argued | The two falls |
| **A moon kneaded by its planet** | Tides heat it through | `heavens.rs`, already reckoned for each moon |

**What lets it out (triggers on a chamber that is nearly full).**

| Trigger | Found | In the engine |
|---|---|---|
| **A great quake nearby** | Within 750 km and a year of a great quake, eruptions are about a quarter more frequent than usual, perhaps for two to four years; an older count found four times the expected number within days. Along one coast of diving plate, more eruptions for months after the greatest quakes | A list of quakes by formula from the plates' edges, as eruptions have theirs. A quake shortens the wait of volcanoes near it that are already nearly full |
| **Weight taken off** | When the ice left Iceland, eruptions came 5 to 30 times as often as before, by some counts up to 100 times, and it was over within 2,000 years. Less weight means less pressure on the hot rock below, so more of it melts. Wear by ice adds to it | The ice ages of `sea::heat`: a world leaving an ice age has a burst of volcanism at its high latitudes. Also a volcano's own flank collapsing |
| **Weight put on** | Under the ice, melting is held down | The same, the other way |
| **The chamber's own life** | Three are named in one framework: fresh melt pushed in; gas coming out of the melt as it cools and crystals grow; and the lightness of the melt itself | Already the model: supply, give, hold |

**What changes in the model.** Supply is no longer one number for a volcano:

supply = (strength of its source) × (how fast its plates move there) × (how hot the planet still is) × (weight coming off or going on)

and the hold drops for a while after a great quake nearby. Everything else stands. Because each factor is itself a formula of time, the list can still be asked for any date.

**Eras then come out of the world's own history:**

- lands gathering: long belts of diving edges, many explosive volcanoes; later, where the mountains stood, the late volcanoes of fallen roots;
- a land breaking: floods of lava, then long cracks, then a new sea;
- fast plates: more of everything; slow ones: few, large volcanoes;
- the end of an ice age: a burst at high latitudes;
- a young hot planet: more throughout.

**What this needs that is not there:** a list of quakes; and, for true eras, plates that move through time (geology step 6). Until then a world has today's speeds for all of its past, and its written history's flood of lava and two falls as dated events. The model is built so that step 6 slots in.

### Chains: can one volcano set off another?

Asked by the owner on 24 December 2026: "look into chain reactions. can 1 volcano erupting cause another to erupt?"

**Yes, but only nearby, and as often it does the opposite.** What was found:

| Apart | What links them | What happens |
|---|---|---|
| **Up to about 10 km** | One store of melt under both, or a channel between two stores | They act as one. In 1912 a new vent in Alaska erupted 13 to 14 km3; the melt came from under a mountain 10 km away, which did not erupt but fell in on itself, leaving a hole a kilometre deep, with some fifty quakes, fourteen of them of size 6 to 7. In 1996 in Kamchatka a volcano and a lake in the neighbouring crater erupted together |
| **20 to 40 km** | Squeeze and stretch of the crust passed through the rock | Large eruptions can be coupled |
| **50 to 100 km** | Only a great sheet of melt travelling sideways, or a great quake | Rarely |
| **Hundreds of km and more** | Nothing known | The survey service of one country says there is no firm evidence for it |

**And the other way round.** Two neighbours in Hawaii stand on one deep supply. More supply swells both; but while one erupts, it draws pressure from the other, which stays quiet. So a neighbour can be a brake as well as a fuse.

**The real chains run through other things**, and each link is already in these pages:

- eruption → the emptied store's roof falls in → strong quakes → slides, toppled stones, and a push on other nearly full volcanoes;
- quake → a flank slides off a volcano → the weight is gone from the melt inside → it bursts sideways;
- eruption → ice melts or ash dams a valley → mudflows and floods; and less ice means less weight, so more melt in the centuries after;
- many eruptions in one era → haze and carbon → climate → ice comes or goes → weight on other volcanoes changes;
- a great sheet of melt along a rift → a row of vents opening one after another over days to years, which looks like a chain and is one event.

**In the model:**

1. Each volcano belongs to a **source** (a hot spot, a stretch of plate edge). Volcanoes of one source share its supply: what one takes, the others lack for a while.
2. Volcanoes within about 10 km of each other may share a **store**. Then an eruption of one lowers the other's pressure, and if it drains far enough, the other's top falls in. That is a way to make a caldera without an eruption there.
3. An eruption or a collapse makes **quakes**, sized by the volume that moved. They go into the list of quakes like any other and act on everything in reach, as in "what lets it out" above: by 20 to 40 km for large ones, never beyond about 100 km.
4. **Only nearly full volcanoes answer.** A push shortens a wait that was almost over; it never fills an empty chamber.

**That no chain runs away:** every link passes on less than it received. A triggered eruption is by its nature early, so smaller than it would have been, and its quakes are smaller in turn; the shared supply is spent once. A test: on any world, setting off the largest volcano by hand must not make the planet's eruption count for the following thousand years exceed the count without it by more than the handful that were about to go anyway.

### Any moment, without stepping

Pressure is a saw: it climbs straight for T years and drops. So "where is this volcano in its filling, at this moment?" is a division, not a simulation.

- **Real eruptions are not regular.** Each gap is T times a factor drawn from the volcano's own seed and the eruption's number, spread as found above.
- **To jump to any year:** gaps are grouped by the thousand, and each thousand is made to last exactly a thousand times T. The right thousand is found by dividing; inside it at most a thousand gaps are added up. A million years or a minute cost the same.
- **For world history** only the sums matter: in a span, (span / T) eruptions and (span × Q × share) of rock. A history frame reads those.
- **For play** the same list gives the next eruption's date to the second, and how far the saw has climbed gives the signs before it.

So one list serves the slider of geology step 6 and the afternoon at the foot of the mountain, and both always agree.

### Signs, so that "spontaneous" is fair

The climb of the saw is shown: the ground over the chamber swells by centimetres to metres (uplift goes with the volume added over the depth squared), small quakes come more often, vents steam, hot springs warm, snow melts on the summit. A walker who knows the signs can read them. The eruption itself comes at its own date whether anyone watches or not.

### What kind of eruption

| Melt | Gas | Water or ice near | Result |
|---|---|---|---|
| Runny | Little | No | Fountains and flows: lava (section 5) |
| Runny | Much | No | High fountains, a cinder cone, some ash |
| Sticky | Little | No | A dome; blocky short flows |
| Sticky | Much | No | A column of ash kilometres high; glowing avalanches (section 6) |
| Any | Any | Yes | Steam explosions: a wide hole, fine ash, floods of mud |
| Any, and the eruption takes a large share of the chamber | | | The roof falls in: a caldera |

### "Without spontaneously erupting": the safeguards

Read as: the engine itself must never blow up or surprise. Then:

1. **Eruptions come only from the list.** No number that drifts or overflows can set one off. The same seed gives the same eruptions on every computer.
2. **Tests to write before anything is drawn:** the same world twice gives the same list; rock erupted over a billion years equals supply × share; no volcano exceeds `tallest`; no gap is shorter than a floor; jumping to a date equals stepping to it.
3. **A setting:** eruptions while playing off, usual, or frequent. Off still leaves every volcano that history made.
4. **A rate that follows from causes** (above), not from a setting: a world of fast plates, or one leaving an ice age, erupts more. For a world like Earth that is an eruption of a million m3 somewhere every 24 days and a truly great one every few thousand years; in an afternoon a player sees none, or one far off.
5. **A limit of one detailed eruption at a time** near the player; others are reckoned by formula (section 5).

## 4. The hierarchy: what does what, and when

Six levels. Each reads only the level above it, by formula.

| # | Level | Is | Changes over | Set when | Owner today |
|---|---|---|---|---|---|
| 0 | **The planet's heat** | One curve: how much melt the mantle gives at an age | Thousand millions of years | The world is made | Volcanism, from the astronomical side's sun, history and tidal heat of moons |
| 1 | **Sources** | Hot spots, diving edges, parting edges, each with a strength | Tens to hundreds of millions | With the plates | `plates.rs`, handed to volcanism for this work |
| 2 | **Volcanoes** | A chamber and what stands above it; the four numbers | Tens of thousands to millions | With the plates; new ones as plates move (step 6) | Volcanism |
| 3 | **Eruptions** | The list: date, volume, kind, vent | Hours to years each | By formula from level 2 | Volcanism |
| 4 | **What an eruption makes** | Lava, ash, gas, cones, a caldera | Minutes to years | When it happens: in detail near the player, by formula elsewhere | Volcanism; the plume, ash fall, gas and light in the sky's and weather's files |
| 5 | **Afterwards** | Cooling, weathering, soil, plants returning, wear | Years to millions | By the clocks of section 8 | Cooling: volcanism. Soil, plants, sea life: their lines, through the dated list |

And by the three kinds of time:

| Time | What runs | Cost |
|---|---|---|
| **Making the world** | Levels 0 to 3 for all history; level 4 as stamps by formula; gases into the climate of each history frame | Seconds: sums, no stepping |
| **A jump of the clock** (a night's sleep, a slider, a century) | The list is read from then to now; each eruption between is put down as a stamp; the newest lava's cooling is read off its age | Thousandths of a second for each eruption passed |
| **Playing** | The saw's climb as signs; at most one eruption in detail; its plume and ash in the weather; gases into the air | Section 10 |

## 5. Lava while playing

### The method

A grid of cells laid over the ground around the vent. Each cell knows the ground's height, how thick the lava on it is, and how hot. Each step: lava enters at the vent; a cell hands lava to lower neighbours, but only what it holds above the thickness it can keep on that slope (stiffer lava keeps more: this alone makes flows stop, pond, and build their own banks); the top loses heat; lava that has gone cold becomes ground, there, for good. This is how the observatory tools work.

| Lava | How thick it lies | How it looks (not looked up) |
|---|---|---|
| Runny, hot | 0.3 to 5 m | Smooth and ropy; tubes with roofs |
| Runny, cooler or fast | 2 to 15 m | Rough clinker; channels between banks |
| Sticky | 20 to 100 m and more | Blocks; short thick tongues; domes |

### Measured

A trial of exactly this, written for the purpose and thrown away, on one core of the workspace machine, ten days of eruption in steps of one minute:

| Grid over 10 km | Ordinary eruption, 50 m3 a second | A flood, 2,000 m3 a second |
|---|---|---|
| 256 a side (40 m cells) | 0.04 ms a step | 0.5 ms a step |
| 512 a side (20 m cells) | 0.15 ms a step | 2.1 ms a step |
| 1,024 a side (10 m cells) | 0.7 ms a step | 4.1 ms a step |

Only cells that hold lava are visited: about 17 thousand-millionths of a second each. A step stands for a minute of the world's time, so in play one step is due every minute: nothing. Even a jump of ten days at 20 m is two seconds on a side thread. The trial has no banks from crust and no tubes; those add rules, not a different order of cost.

### How it reaches the ground the player walks on

- The lava's field is kept as a **sheet**: for each cell, metres added and when. The ground's height at a place is the seed's height plus every sheet that covers it.
- Patches under the lava's edge are made again as it advances. Measured: **12 to 16 thousandths of a second a patch on one core**, at any fineness. A front moves at walking pace or slower away from the vent, so a few patches a second.
- **Glowing lava is not ground.** It is drawn as its own thin surface over the ground from the sheet's thickness and heat, so the ground need not be remade every frame, only where lava has set.
- **Far from the player** no grid runs. A flow is a tongue down the steepest way whose area is volume over thickness. When the player comes near a recent flow, the grid is run once from its start, unseen, and kept.
- **Kept for good:** the list entry (bytes) and the sheet (a few megabytes at 10 m, less packed). The base world from the seed never changes; a saved game is the list.

### Lava and the rest of the world

| Meets | Does | Whose |
|---|---|---|
| **Sea** | Steam; black sand; land grows as a fan with a cliffed front that breaks off; pillows below | Ground and ocean |
| **Lake or river** | Dams it; a lake fills behind; steam blasts | Ground, with step 1 |
| **Ice or snow** | Floods of meltwater; flat-topped mountains | Ground and weather |
| **Forest** | Burns it. Trees leave hollow moulds in the rock. Smoke | Plants and weather |
| **Rain** | Cools the crust faster; steam; with fresh ash, mudflows | Weather |

## 6. Ash, the column, and the weather

**How high.** The column's height follows from how fast rock comes out: H = 2.00 × V^0.241, H in km, V in m3 of dense rock a second. So 100 m3/s gives 6 km, 10,000 gives 18 km, a hundred thousand 32 km. Above about 12 to 17 km it is above the weather and spreads round the world.

**How much is fine dust.** Sticky eruptions: four to five tenths of what comes out is finer than 0.06 mm. Runny ones: one to five hundredths. Only fine dust travels.

**Typical eruptions** (from the table used for warning aircraft): a small runny one, 2 km high for 100 hours; a large runny one, 10 km for 5 hours; a middling sticky one, 11 km for 3 hours; a large sticky one, 15 km for 8 hours.

**Where it falls.** Thickness falls off exponentially with the square root of the area covered: T = T0 × exp(−k × √A). Each deposit has a distance over which it halves. The wind stretches the pattern downwind. So an ash fall is three numbers and a wind direction, and can be asked for any point: no simulation.

**What it means in the engine, all in the astronomical line's part:**

| Thing | How | Built on |
|---|---|---|
| The column and its spreading top | A cloud source in the painted clouds, at its height, bent by the wind at that height | `clouds.wgsl`, `weather.rs` |
| Ash falling | As snow falls, grey | `falling.wgsl`: flakes become ash |
| Ash lying | As snow lies, on ground and on leaves, by the formula above | `on_plant`, `wet_ground` |
| Dark at noon under the plume | The weather map's cover | Weather map |
| Lightning in the column | The bolts that storms have | `vs_bolt` |
| Glow on the cloud at night | A lamp at the vent | Lamps |
| Red dusks for a year or two | One number in the air's haze | `air.wgsl` has it |
| Mudflows when rain falls on fresh ash | The lava grid again, with mud's stiffness | Section 5 |
| Glowing avalanches | The same grid, with almost no friction: fast, and they climb low ridges | Section 5 |
| Its own weather | Steam makes cloud and rain over a long eruption | Weather map |

**The weather acts on the volcano too:** wind decides who is buried; rain makes the mudflows and cools lava; snow and ice on a summit make floods and decide whether an eruption is a steam blast; the season decides whether ash falls on leaves or on snow. Weight of ash on branches belongs with the snow load noted in `astronomy.md` under gravity.

### Ash as a gift, and the sky near a volcano

The owner on 24 December 2026: "ashfall should help plants take root (i dont know if it does the same for mycelia). so as a weather effect it might be a good thing to consider how volcanism alters the skies in its vicinity and when it erupts. but for now, keep working on volcanism proper".

A first ashfall was built the same day (see `CHANGELOG.md`): dim brown daylight, a veil, grey flakes, ash lying on ground and plants, from the eruption list and the weather's wind. Still kept here for V5 and V6, not looked up yet: a thin fall of ash as food for the ground and a thick one as burial; whether fungi gain as plants do; and the sky around a volcano at rest and in eruption: its plume and haze, the colour of the sun through it, dark at noon under a great column, lightning in the column, rain made muddy and sour.

**To do on ashfall**, noted at the owner's word on 24 December 2026 ("note the to-do on ashfall"):

| # | What | Waits for |
|---|---|---|
| 1 | Ash by place in the view, not for the camera alone: thick near the volcano, thin far off, in one picture | A small map of ash around the camera, as the weather has one |
| 2 | The column and its cloud standing over the volcano, seen from afar and from orbit; lightning in it | The clouds' own drawing |
| 3 | Ash that stays after the eruption, and is thicker the longer it fell | The dated list of changes to the ground (sheets) |
| 4 | Rain washes it off leaves and turns it to mud on the ground; wind lifts it again when dry | 3, and wetness of the ground |
| 5 | A thin fall feeds the ground, a thick one buries: plants gain or die by it; whether fungi gain too, to be looked up | 3; the plant line |
| 6 | The sun as a dim red disc through the ash, and red dusks for months after a great eruption anywhere on the world | The haze tank of section 7 |
| 7 | Softer shadows under an ashen sky: the sun is nearly gone, yet plants still throw dark shade | The lighting |
| 8 | Ash on water, on snow, on the sea's surface; rafts of floating stone | The ocean line |
| 9 | Looked at on the owner's own card, and its cost measured | A build for Windows |

### Inside a volcano, by the owner's pictures

On 24 December 2026 the owner sent eleven drawings from the sciences: a mound of stiff lava with its spines and its apron of rubble; a layered cone with its pipe, side vents and chamber; a volcano in eruption with all that it throws; the outline of a real cone from above; two fallen roofs with their hot waters and their young hills; the signs before an eruption; the rock altered by heat and water; the sea floor's small volcanoes; the plates and where each kind of volcano stands; and a steam blast where melt meets ground water. What each shows, and where the engine stands:

| Shown | Stands |
|---|---|
| Layers of lava and of ash, one on another | Not there: the ground has no rock yet. First step of `stone-that-curls.md` |
| Pipe, side vents, chamber | As numbers: `Mount::plumbing`. No shape |
| Eruption from a side vent | Reckoned: `Mount::way`. Not shown |
| Column, and its cloud going with the wind | Built, for the nearest volcano |
| Ash falling under the cloud | Built, for the camera's place; see the to-do above |
| Glowing avalanches down the flanks; mudflows in the valleys; a flank sliding off | Not there. `ground-that-slides.md` |
| A mound of stiff lava in the crater | Built as a smooth mound with fire in its cracks. Its spines, its rough blocks and its apron of rubble are not there |
| Steam vents on the flanks; hot springs far out along cracks | Not there |
| An outline that is no circle, a crater off the middle, lesser tops | Outline in lobes, and what lies in the crater is off its middle. No lesser tops |
| A fallen roof: ring of faults, sunken floor, a young hill, vents at the rim | Hole and young hill built. No ring faults, no rim vents, no lake |
| Signs from the depths up: slow quakes and a gas without smell; the ground rising; swarms of sharp quakes; sharp gas; springs changing; snow melting | As numbers: `Mount::signs`. Told in the weather note. Nothing to see or hear |
| Rock bleached and stained by hot water around the vent | Not there. Colours for the crater, with rock |
| Under the sea: rough hummocks, cones, flows, aprons, terraces | Shields along parting plates only |
| Which volcano stands where on the plates | Built: `Volcanoes::new` |
| Melt meeting ground water: a blast that digs a wide hole | In `fire-meets-water.md`; `Way::Steam` reckons when. No shape |

### Kinds of eruption and their clouds

The owner on 24 December 2026: "the plume should be allowed to be bigger,
look into what defines the shape of a volcanic plume, because real life
images are much more majestic", "the super explosive ones even get mushroom
clouds dont they?", and "look into various types of volcanic explosions,
the clouds they tend to form, and how the wind would affect their shape".

What shapes a plume. Three stretches, one above the other. At the vent a
jet, driven by the gas, a few hundred metres a second. It mixes air in,
heats it, and becomes lighter than the air around: from there it rises by
its lightness alone, widening by about a tenth of its height on each side.
High up the air no longer cools with height, so there is a level where the
column weighs what the air weighs. It overshoots that by its speed, falls
back, and spreads level to all sides, into the wind too: the cap. So yes,
the great ones are mushrooms, for the reason a thundercloud has an anvil.
The cap is level but not smooth: thick in the middle with a dome over the
column, thin at the rim, heaped above, ragged below. Its radius grows with
the time it is fed, to the power of about two thirds, to tens and then
hundreds of kilometres.

Wind. What counts is the wind against the speed of rising. A weak plume
(under some ten kilometres) is bent over from the vent on and never makes
a cap: it is a leaning column and a long flag. A strong one stands nearly
straight through any wind; the wind only pushes its cap off the middle and
draws it out downwind into a tongue.

| Kind (its name on Earth) | Melt, cause | Height | Lasts | The cloud |
|---|---|---|---|---|
| Fountain (Hawaiian) | runny, little gas | fire to 0.5 km, haze to a few km | days to years | thin pale gas haze, bent at once; glow |
| Bursts (Strombolian) | runny to middling, gas in big bubbles | 0.1 to 2 km | seconds each, for months | puffs, glowing lumps in arcs |
| Blast (Vulcanian) | sticky, plugged vent | 5 to 20 km | minutes to hours | one dark, tightly curled head on a stalk; blocks thrown kilometres |
| Column (Plinian) | sticky, gas-rich, steady jet | 20 to 35 km, the greatest past 40 | hours to a day | straight column and a cap |
| Glowing cloud (Peléan) | a dome or column falling down | hugs the ground; a cloud to 10 km rises off it | minutes | a boiling wall running downhill |
| Wet jets (Surtseyan) | melt into shallow water | 1 to 10 km | weeks | white steam with black, cypress-shaped jets |
| Steam blast (phreatic) | water flashed by hot rock, no new melt | 0.5 to 5 km | minutes | white to grey, no glow |

Built now: the first four, chosen by the volcano's melt and by how much
comes out (`Mount::burst`). An explosive eruption brings most of its rock
out in a height of hours (`Mount::climax`), which is what makes the columns
as high as the Earth's: 0.003 km³ gives about 7 km, 1 km³ about 23 km,
10 km³ about 35 km. Before, the same rock was spread over the whole
eruption and no column passed some ten kilometres. Not built: glowing
clouds, wet jets and steam blasts as clouds of their own.

### How ash spreads and falls

Asked by the owner the same night. The sums that are used for the Earth:

- Each grain falls at its own speed: blocks at tens of metres a second,
  sand-sized ash at one to a few, dust at centimetres. So the coarse falls
  near and the fine far.
- From the cap and the cloud drawn off it, the ash left aloft goes down
  with time like `exp(-fall speed × time / depth of the cloud)`.
- On the ground the layer thins with distance by a constant share: it
  halves every so many kilometres (a few for a blast, tens for a great
  column), measured along the root of the area it covers. Close to the
  vent it is thicker than that, from what falls off the column's sides.
- The wind carries the whole pattern downwind: range is about the wind's
  speed times the time a grain needs to fall from the cap. From 25 km at
  1 m/s that is 7 hours, so 250 km in a wind of 10 m/s; dust goes round
  the world.
- It lasts as long as the column, and hours to days more for the fine.
  Rain washes it out at once, as mud.

The engine's ash (`Volcanoes::ash`) has the exponential thinning and the
wind's stretch, and now follows the column as it sinks after its height. It
has no grain sizes, and the cap does not yet feed it: both are on the
to-do list above.

### Mountains that change while the world is played

The owner on 25 December 2026: "calderas should be able to form in the
middle of a gameplay session. same with shields, cones, etc."

Not built. Today every volcano has the shape it has as the world begins
(`Volcanoes::of` asks `Mount::shape(0.0, ..)`), and the ground is worked
out once from that. What it takes:

1. The shape asked for at the time of play, not at year 0: `Mount::shape`
   already takes a time, and `builds` already knows how much each eruption
   adds. A cone and a shield then grow with every eruption; a great
   eruption that empties the chamber drops the summit into a caldera.
2. The ground told that it changed: the patches around that volcano are
   worked out anew, over some seconds, not all at once. This is the same
   need as slides and new land in the sea (the dated ground changes).
3. The change shown as it happens: the summit sinking over the hours of
   the climax, not a jump between two frames.
4. Plants, snow and water on the changed ground set right; the stored
   check of the world kept to year 0, so that a world is still the same
   world.

### The blast in the air

The owner: "the shockwave of an eruption should also affect the climate /
weather systems". A great explosion sends a pressure wave through the air
at the speed of sound, some 310 m/s, round the whole world and back. As it
passes, the air is squeezed and warmed, then thinned and cooled, for
seconds to minutes: clouds dim and brighten, fog can lift, a ring of cloud
may flash out around the volcano, and the sea answers with small waves far
away. It does not change the weather that follows; the lasting change is
the gas and ash (section 7). To build: a ring that runs out from an
eruption of the greatest kind, flickering the clouds as it passes, and a
sound that arrives late by the distance. Not built.

## 7. Gases and the climate

### What is known

| Gas | Stays | Does | Numbers |
|---|---|---|---|
| **Sulphur gases** | Turn within days to weeks into a bright haze. In the weather layer it rains out in days to weeks; above it, it stays about a year (12 to 22 months measured for 1991) | Cools | 1991: about 20 million tonnes; the world cooled by up to half a degree for 18 to 36 months (one recent study says 0.2) |
| **Carbon dioxide** | Hundreds of thousands of years, until the weathering of rock has taken it up | Warms | One eruption: nothing. A flood of lava lasting a hundred thousand years: a changed climate. After the great floods of lava the warmth lasted 1 to 5 million years, up to 3 million past the last lava |
| **Steam** | Days | Local cloud and rain | |
| **Ash and soot** | Weeks | Dark and cold while it lasts | |

Two findings that change the design:

- **Over short times an eruption cools; over long times volcanism warms.** The haze falls out and the carbon dioxide stays. If volcanism stays high long enough, warming wins.
- **The two cannot simply be added up afterwards.** Cooling by haze changes how much carbon the sea holds for over a thousand years. For a first version adding is good enough; it is a known weakness.

**The thermostat.** Warmth and rain make rock weather faster, and weathering takes carbon dioxide out of the air and lays it down as lime. More volcanoes, more gas, warmer, faster weathering, until out equals in. Fresh lava weathers fastest of all: a flood of lava warms first and, over millions of years, cools the world below where it began.

### The model proposed: two tanks, both by formula

| Tank | Filled by | Empties | So at any moment |
|---|---|---|---|
| **Haze** | Each eruption whose column passes the weather layer, by its sulphur | By half in about ten months | The sum over recent eruptions of (amount × fading). Only the last few years count |
| **Carbon** | All volcanism, by its yearly volume | Towards balance over some 300,000 years (to be set; the sources say "a few hundred thousand") | For a history frame: balance with the mean volcanism of the time, lagging by that long |

- **Haze** gives: degrees colder (less than in proportion for huge eruptions, since the haze clumps and falls faster; not looked up), a paler sun, red dusks. All three are numbers the sky already takes.
- **Carbon** gives: degrees warmer by each doubling (a setting), and so the long ages of section 0.

**Where it plugs in.** The ocean line's `sea::heat` already has what it calls pulls: a cause with a size, an onset and a fading. Its long wander of climate is dice today and its page asks for exactly this: "volcanoes putting gas in, rock and life taking it out". The eruption list gives those pulls a cause. The plant line asked for "what befalls the land as a dated list": the same list.

**Ages of much volcanism** then come by themselves: a hot young planet (level 0) erupts more, has more carbon dioxide, and is warm under a fainter sun; a flood of lava brings a dark decade, then a warm million years, then a cool spell; and a world whose inside has cooled loses its thermostat.

## 8. Cooling: four clocks

| Clock | Rule | Numbers | Gives the engine |
|---|---|---|---|
| **A flow's crust** | Thickness grows with the square root of time | Measured on Hawaii: metres = 0.0779 × √hours. A flow 4.5 m thick takes over 130 days to fall to 200 degrees. A lake of lava 120 m deep took about 35 years to turn solid, and is still hot | Walkable after hours, glowing in cracks for weeks, steaming in rain for decades: all read from a sheet's age and thickness |
| **A chamber** | Time goes with the size squared (heat leaving by conduction) | A body 1 km across: some 30,000 years. 10 km: some 3 million (reckoned, not looked up) | If supply stops, the volcano sleeps, then is dead for good. Hot springs outlast eruptions by that long |
| **A source** | The plate carries the volcano off a hot spot; a diving edge stops when the ocean between two lands has closed | Already there for hot spots: `TRAIL_YEARS` | Chains of dead volcanoes; belts of old worn ones |
| **The planet** | Heat from the making of the world and from decaying elements, leaving through the surface | Earth loses about 47 million million watts. Decaying elements gave about five times as much heat when the world was young as now. The mantle cools by 50 to 100 degrees in a thousand million years | Level 0: the curve of supply. Volcanism was several times stronger early and fades |

**Small worlds cool faster:** heat held goes with the radius cubed, heat lost with the radius squared. A moon by itself is cold inside. **But a moon kneaded by its planet is kept hot from outside**: that is the fire moon, and `heavens.rs` already reckons each moon's heat from tides. The same four numbers then run its volcanoes, with tides as the supply.

## 9. Rock, minerals, and the shapes they make

The flat painted circles waited for rock. Volcanism is the first rock the world has a cause for.

### What there is to put down

| Rock or mineral | Where, and why | Looks |
|---|---|---|
| **Basalt** | Any runny lava | Black to grey; ropy, or clinker |
| **Cinder** | Cones | Loose, red or black, full of holes |
| **Pumice** | Fall from sticky eruptions | Pale, light enough to float |
| **Volcanic glass (obsidian)** | Sticky melt cooled too fast to grow crystals: dome skins, flow edges | Black, shiny, breaks in shells |
| **Welded ash (tuff)** | Sheets from glowing avalanches | Pale, soft; cliffs with caves and towers |
| **Sulphur** | Crystallises from gas at cracks | Yellow crusts round steaming vents |
| **Olivine** | Crystals in basalt | Green grains; green sand |
| **Filled bubbles** | Gas holes in old lava are filled, long after, by minerals from warm water: agate, amethyst, zeolites, often in rings | **The crystals' cause:** geodes in old lava country |
| **Black sand** | Lava shattered by the sea | Black beaches |
| **Hot spring crusts** | Where a chamber still warms the ground water | White and orange terraces, mud pots |

So crystals gain a rule: in gas-holed old lava and along the plumbing of dead volcanoes. Glass barrens: obsidian fields (and the two falls). Salt comes with step 3, not from here.

### Shapes

| Shape | Rule | Numbers |
|---|---|---|
| **Columns** | A thick still body of lava cracks as it cools; cracks grow inward from the cooling face, at right angles to it. The slower it cools, the wider the columns | 3 cm to 3 m across, to 30 m tall; mostly six-sided, three to seven. Straight ones below (cooled slowly from the base), a jumble above (cooled fast from the top, often by water) |
| **Stair cliffs** | Stacked flows: each a hard step with a soft rubbly layer between | The word for flood lavas, "traps", means stairs |
| **Craggy shores** | The sea cuts into layered lava: cliffs, stacks, arches, caves along the soft layers, benches at tide level | The tide's reach at each shore is now known: `Heavens::tide_course` |
| **New land at the sea** | A fan with a steep, unstable front | Section 5 |
| **Tubes** | The roof of a flow sets, the lava drains from under it | Caves with skylights; much wider under low gravity (in the other page) |
| **Towers and walls** | The plumbing stands when the pile is gone | In the other page |
| **Cliff rings** | A caldera's edge; fault steps along a rift | Section 2 |

Columns, stairs and stacks need what no height map holds: overhangs and upright faces. They are small shapes placed on the ground where the rock, its thickness and a cut face come together, as plants are placed. That is geology step 5's machinery; these would be its first rows.

## 10. Can the engine bear it?

### Measured and reckoned

| Part | Cost | Basis |
|---|---|---|
| The list for every volcano of a world, all history | Under a second; under 1 MB | Reckoned: thousands of volcanoes, sums |
| Finding a date in the list | Millionths of a second | Reckoned |
| One eruption in detail | 0.15 to 2 ms a step, one step a minute, on a side thread | **Measured** (section 5) |
| Remaking ground under lava | 12 to 16 ms a patch on one core | **Measured** today, levels 8 to 17 |
| Ash fall, haze, carbon | A few formulas a pixel or a frame | Reckoned |
| Drawing glowing lava, the column | Not measured | Like the sea's surface and a cloud; to be measured on the owner's card |

### Memory, against the 3 to 10 GB allowed

| What | Size |
|---|---|
| The engine today, drawing its seven test views in turn with 5,441 patches of ground loaded, on the software renderer (which keeps in ordinary memory what a graphics card would hold itself) | **3.3 GB at its highest, measured** on 24 December. On a PC with a card, part of that lies on the card |
| Volcano records and lists | Under 1 MB |
| The live grid, 1,024 a side | About 12 MB |
| Sheets kept, 100 eruptions at 10 m | Up to 400 MB unpacked; far less packed |
| History frames (from the geology plan) | 200 to 400 MB |
| **Volcanism in all** | **Well under 1 GB** |

So volcanism is not what fills memory: the ground that is kept loaded is. The engine already stands at the low end of the allowance before any of this, which is worth a look by itself: 5,441 patches cost some 3 GB, about half a megabyte each.

### What is not there yet, said plainly

1. **The ground cannot change while running.** Today a place's height is a pure function of the seed. Sheets, and remaking patches when a sheet changes, are new machinery in `terrain.rs`, `patch.rs` and the streaming. This is the largest piece and belongs to the planetary line. Everything else here hangs on it.
2. **Plants, shadows' maps and the drainage must be told** when ground changes. Each has a way to be made again; none has been asked to do it mid-game.
3. **Nothing of this has run in the engine.** The measurements are of a trial beside it.
4. **A real card's cost for the drawing** is unknown.
5. **Rain's sameness on every computer**, already owed before step 2, matters more once gases change the climate.

### The order to build in, so that each step proves the next

| # | Step | Proves |
|---|---|---|
| V1 | Levels 0 to 3 as numbers only: the heat curve, volcano records, the list, with the five tests of section 3. The list handed to the labs of life through `Land::events`. Nothing drawn | The pressure model; both timescales agree; the labs get causes for their catastrophes |
| V2 | Shapes by kind as stamps when the world is made, reading V1's volumes: arcs, cones, plateaus of lava, rifts; the two falls as craters. This is step 2b of `geology.md` | Volcanoes that look like their history |
| V3 | Gases into the climate through the ocean line's pulls; haze and red dusks in the sky | Climate with causes |
| V4 | Sheets: ground that changes while running, first with a test sheet put down by hand | The engine bears changing ground; measured on the owner's PC |
| V5 | The lava grid on a side thread, writing a sheet; glowing lava drawn | An eruption one can stand beside |
| V6 | The column, ash falling and lying, lightning, dark | The weather of an eruption |
| V7 | Signs before; the setting; cooling by age | Fair play |
| V8 | Rock rows and small shapes: columns, stairs, crusts, geodes | The circles filled (with step 5) |

V1 touches no file that exists. V2 is in `plates.rs`, `atlas.rs` and `terrain.rs`, which the planetary line has left to this work. V4 is the one that reaches into the streaming, and is to be agreed with the planetary line first.

## 11. The continents as they stand: a quick check

Asked alongside: "can you check whether the continents as they're presently shown in game are flawed in any way". Three worlds (seeds 1, 2, 3) were measured on a grid of 28 km and looked at as maps.

**Sound:** land covers 26 to 29% (Earth 29); the shelf 7 to 9% (Earth 5 to 7); deep sea 58% (Earth about 53); the highest point 7,800 to 9,100 m and the deepest 8,900 to 9,100 m; ranges, trenches and island arcs stand where plates meet; worlds differ (one has six continents, one a single land of 109 million km2).

**Flawed:**

| # | What | Measured or seen | Cause, and where it would be mended |
|---|---|---|---|
| 1 | **Coasts dissolve into a froth.** Every continent is rimmed by a band of specks of land and water | 650 to 790 pieces of land a world, 510 to 610 of them under 10,000 km2, and all along the coasts, none in open sea | The same fine noise is laid on the crust everywhere at the waterline. Coasts should differ: smooth where the sea builds, ragged where land drowned, straight along faults. With rivers (step 3) and the shore's own rules |
| 2 | **The land is flat.** | 67 to 80% of land slopes under 0.3 degrees from one point to the next; 23 to 36% lies under 200 m | Known and written in `geology.md`. Volcanoes (2b) and rivers (3) are the cure |
| 3 | **Ranges are thin straight lines**, some with a dark line down the middle | Seen on all three maps | They follow the plates' edges, which are arcs of circles, at one width. Real belts are hundreds of km wide, bent, and thicker where more was pushed together |
| 4 | **The sea floor shows the plates as straight-edged panes** of different depth | Seen on all three maps | Depth steps at a plate's edge where nothing should show. In `plates.rs` |
| 5 | **Continents are rounded blobs, unrelated to the plates** that carry them | Seen | Land is a pattern laid over the plates, not something the plates made. No two coasts fit that once were one. Only history (step 6) truly mends it |
| 6 | **Land at the poles runs along the map's edge** on two of three worlds: 67 and 80% of everything beyond 60 degrees north | Measured | Partly the map: a polar land is stretched. But two of three is worth a look, since land at a pole decides whether a world has ice ages |

None of these is a bug in the sense of a mistake in code. 1, 3 and 4 are the ones that show in the game today; 4 is the cheapest to mend and lies in a file this work holds.

## 12. Questions for the owner

1. **How often, while playing?** Answered on 24 December: by the ground's own movement, as on Earth; more in eras of much movement. See section 3.
2. **May an eruption destroy what a player cares about** (a place, later a base), with only the signs as warning?
3. **How long does the carbon stay?** Some 300,000 years is proposed; it sets how long ages of warmth last.
4. **The continents.** Answered in part on 24 December: "yes, frothy coasts are a flaw. as are the straight mountain ranges." And a seventh flaw, the owner's own and the greatest: "there's no 'curvature' possible in the landscape ... no overhangs, no curling of stone". That one has a page of its own: `stone-that-curls.md`.

## Sources

- Chains between volcanoes. Distances of coupling. https://research-information.bris.ac.uk/en/publications/the-lateral-extent-of-volcanic-interactions-during-unrest-and-eru/ ; no evidence at long range, and the examples. https://www.usgs.gov/faqs/can-eruption-one-volcano-trigger-eruption-another-volcano-0?page=1 ; the eruption of 1912. https://www.usgs.gov/publications/novarupta-katmai-eruption-1912-largest-eruption-twentieth-century-centennial ; the two neighbours in Hawaii. https://link.springer.com/article/10.1038/ngeo1612

- What sets eruptions off. Ice leaving Iceland. https://agris.fao.org/search/es/records/676586c4c0e94e3bc291a28e ; https://hal-insu.archives-ouvertes.fr/insu-03597790 ; wear by ice as well. https://cam.ac.uk/node/166422 . Quakes: a world-wide count, 2024. https://research-information.bris.ac.uk/en/publications/the-relationship-between-large-earthquakes-and-volcanic-eruptions/ ; within days. https://escholarship.org/content/qt56g272dg/qt56g272dg.pdf?t=pzffeu ; one coast. https://earth.web.ox.ac.uk/node/411456 . Volcanoes far from plate edges. https://en.wikipedia.org/wiki/Intraplate_volcanism ; fallen roots and the edge of old land. https://vtechworks.lib.vt.edu/items/f2497dcb-fe28-4394-af2f-0ed90f408e26 ; floods of lava and the breaking of continents. https://link.springer.com/10.1038/s43247-023-01191-9

- From Dust: how its world was built (report of a conference talk, 2010). https://www.engadget.com/2010/08/17/how-project-dusts-world-building-world-was-built/ ; the game. https://en.wikipedia.com/wiki/From_Dust
- Dwarf Fortress wiki, Volcano. https://dwarffortresswiki.org/index.php/DF2014:Volcano
- Outer Wilds, the volcanic moon (developer's note). https://www.mobiusdigitalgames.com/news/the-erupting-volcanic-moon
- "Living World", a mod for WorldBox. https://gamebanana.com/mods/728834
- Volcano Simulator. https://www.volcanosimulator.com/
- Lava flow models compared (course notes). https://victor.ldeo.columbia.edu/sites/victor.ldeo.columbia.edu/files/content/Lava%20flow%20modeling%20for%20VICTOR%20course.pdf ; a benchmark of them, 2017. https://appliedvolc.biomedcentral.com/articles/10.1186/s13617-017-0061-x ; MOLASSES. https://gscommunitycodes.usf.edu/geoscicommunitycodes/public/lavaC/lavaC.html ; MAGFLOW. https://link.springer.com/doi/10.1007/s00445-007-0168-8
- Virtual pipes on the graphics card: Mei and others 2007. https://core.ac.uk/download/52631892.pdf ; with viscosity, 2018. https://eld.bl.uk/catalog/100071834086_0x000001
- Chamber rupture, erupted volume, decay of pressure: Gudmundsson 2012. https://www.eri.u-tokyo.ac.jp/people/ichihara/vp2012plan/Gudmundsson2012jvgr.pdf
- Eruption frequency from injection, cooling and relaxation: Degruyter and Huber 2014. https://orca.cardiff.ac.uk/id/eprint/92457/
- A critical chamber size for eruptions: Townsend and Huber 2020. https://par.nsf.gov/servlets/purl/10178667
- Global rates by size, and exponential return times: Papale 2018. https://pmc.ncbi.nlm.nih.gov/articles/PMC5931572
- Cinder cone ratios: Wood 1980. https://people.wou.edu/~taylors/g407/wood_1980.pdf ; on Etna. https://people.wou.edu/~taylors/newberry/favalli_etal_jvgr%202009_cone_Lidar.pdf
- Column height, fine ash, typical eruptions: Mastin and others 2009. https://www.pages.mtu.edu/~raman/papers/MastinetalJVGR09.pdf
- Thinning of ash fall: Pyle 1989. https://link.springer.com/doi/10.1007/BF01086757 ; the formula as used. https://arxiv.org/pdf/2011.05956
- Haze: lifetime. https://acp.copernicus.org/articles/25/3821/2025/ ; volcanic winter. https://en.wikipedia.org/wiki/Volcanic_winter ; the 1991 cooling. https://egusphere.copernicus.org/preprints/2025/egusphere-2025-5915/egusphere-2025-5915.pdf
- Cooling first, warming later; the balance with weathering (course notes). https://courses.ems.psu.edu/earth104/node/1273
- Long warmth after floods of lava. https://eprints.whiterose.ac.uk/id/eprint/218614/8/Cryptic%20degassing%20and%20protracted%20greenhouse%20climates%20after%20flood%20basalt%20events.pdf ; haze and carbon cannot simply be added. https://par.nsf.gov/servlets/purl/10588060
- Cooling of lava flows. https://www.usgs.gov/center-news/volcano-watch-how-do-lava-flows-cool-and-how-long-does-it-take ; the lava lake. https://www.usgs.gov/observatories/hvo/news/volcano-watch-kilauea-ikis-lava-lake-has-finally-crystallized
- The planet's heat. https://www.physics.unlv.edu/~jeffery/astro/earth/radiogenic_heat.html ; https://ar5iv.labs.arxiv.org/html/2204.04243 ; cooling of the mantle. https://authors.library.caltech.edu/records/v1ca8-zj672/preview/Chapter_26._Terrestrial_heat_flow.pdf
- Columns. https://volcano.oregonstate.edu/columnar-jointing ; width against cooling. https://www.physics.utoronto.ca/nonlinear/abstracts/GM_JGR08abstract.html
- Filled gas holes. https://en.wikipedia.org/wiki/Amygdule ; sulphur at vents. https://ebsco.com/research-starters/mining-and-mineral-resources/volcanoes-and-mineral-resources
- Carey and Sparks 1986; Sparks, Bursik and others 1992; Pyle 1989, in the
  Bulletin of Volcanology: how ash falls from columns and caps, and how the
  layer thins with distance.
- Constantinescu and others 2021, Communications Earth and Environment: the
  radius of the cap.
- Wright and others 2022, Nature; Horváth and others 2026, Atmospheric
  Chemistry and Physics: the pressure wave of 15 January 2022 and what it
  did to clouds.
