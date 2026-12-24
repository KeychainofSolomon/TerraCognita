# Research: volcanoes, impacts, caves, strange land, and the order they happen in

Looked up on 24 December 2026, after the owner asked for deep research into strange formations "here on earth and elsewhere", thought through "from a procedural standpoint", with "a logical order of priority for each to occur in the world creation process", remembering that "the world would start as a molten ball". Two things were added while it was written: how to cut geological simulation down to what a home computer can do, and what eruptions and impacts put into the air, with the way from ancient biomes to today's.

Figures marked † were checked against the sources at the end. The rest is textbook knowledge and must be checked again when it is built.

## Main conclusion

Every landform here is the same sentence with different words: **a kind of rock, worked on by something, for some time, in some climate.** A volcanic neck, a tower of limestone, a crater's ring of hills and a mesa are not four features to program. They are what is left when soft material goes and hard material stays.

So the engine needs three things, and gets nearly everything in this document from them:

1. **Things that are put down**, each with a date: a volcano, a sheet of lava, a crater, a layer of ash, a bed of limestone.
2. **Things that take away**, each a rule: rivers, solution, wind, ice, waves, falling.
3. **The order of history.** What happens later cuts through what was there before. The order of the code is the order of time.

A list of forty special features would be spaghetti. A table of what is put down and a table of what takes away is the same shape as the tables of ground covers and plants that the project already has.

## 1. The order, from a molten ball to today

The clock is the one agreed in `docs/astronomy.md`: years since the world began, today at 4,540 million.

| # | Stage | On our clock (million years) | What happens | What is left of it today | In the engine |
|---|---|---|---|---|---|
| 0 | **Molten ball** | 0 to about 150 | Iron sinks to the middle. The surface is a sea of melted rock. Earth's froze within a few million years† | Nothing to see. It fixes three numbers: how much heat is left (how volcanic the world is), how much water, how heavy the world is | Inputs of the world, not a simulation |
| 1 | **First crust, first rain** | 150 to 250 | A thin dark crust. The air is steam and carbon dioxide, far thicker than today†. It cools, the steam rains out, seas fill. Earth's oldest crystals, 4,400 million years old, already grew near water† | The seas. The salt in them | Sea level is an input today |
| 2 | **The great bombardment** | 250 to about 700 | What is left over from building the planets falls. Basins hundreds of kilometres across | On a living world: nothing, or ghosts in the oldest ground. On airless moons: everything | Moons: craters from this stage. The planet: none |
| 3 | **Plates begin; old cores of continents** | from about 700 | Light rock gathers into rafts that do not sink again. These are the oldest pieces | The low, level, oldest pieces of continents | Built: the terranes of step 2a, with their ages |
| 4 | **Life in the water changes the air** | about 1,000 to 2,200 | Mats of microbes make oxygen. First it rusts the iron out of the sea, in banded red and black rock. Then the air takes it: on Earth about 2,400 million years ago† | Banded iron. Red rock everywhere younger than this; none older. A blue sky | A rule for rock colour by age. The sky's colour in the history slider |
| 5 | **Continents gather and part, several times** | 700 to 4,290 | Each gathering raises ranges. Each parting leaves rifts and floods of lava | Stumps of old ranges along the seams; plateaus of old lava | Built: seams and stumps. Lava plateaus: step 2b |
| 6 | **Life takes the land** | about 4,000 to 4,400 | Crusts, then carpets, then knee-high plants, then forests, then flowers, then grass. Roots hold river banks, and rivers change from sheets of sand to single winding channels† | Soil, mud, coal, winding rivers, and every biome there is | Section 7 |
| 7 | **The supercontinent, the builders, the moon breaks, the two falls** | 4,285 to 4,290 | Already the story of this world. The two falls are impacts | **Two great worn craters, 250 million years old.** A layer of soot and glass around the world | Two fixed craters, placed before rivers are cut |
| 8 | **Today's plates** | 4,290 to 4,540 | The ranges, arcs, rifts and hot-spot trails of now | Everything high and sharp | Built, and step 2b |
| 9 | **The last few million years** | 4,535 to 4,540 | Valleys cut, ice comes and goes, caves open, dunes move, cones erupt, small things fall | Everything small and fresh | Steps 3 to 5 |

Three rules follow from the table.

- **Old means large and worn. Young means small and sharp.** Nothing small survives from early stages. A worn-down range can be 300 million years old; a cinder cone cannot.
- **Each stage only needs what the stages before it made.** Rivers need land that stands up. Caves need rock and rivers. Soil needs life.
- **Stages 0 to 2 are not simulated at all.** Nothing of them is left on a world with plates and rain. They are told, as numbers and as the slider's first pictures.

## 2. Volcanoes

### What decides the kind

Four things, all of which the engine knows or can know:

| Question | Answers | Where it comes from |
|---|---|---|
| How runny is the melt? | Runny (dark, basalt) flows far and builds low. Sticky (pale) piles up and explodes | The setting: hot spots and rifts are runny; where a plate dives, sticky |
| How much, for how long? | A trickle makes a field of small cones. A steady supply makes a mountain. A flood makes a plateau | Strength of the hot spot or boundary, which `plates.rs` has |
| Does the ground move over the source? | Moving: a chain of volcanoes, each dying as it leaves. Still: one giant | Plate speed, which `plates.rs` has |
| Is there water or ice? | Water makes explosions and wide low rings. Ice makes flat-topped table mountains. Deep sea makes pillows and seamounts | Sea level, lakes of step 1, ice from the climate |

### The kinds

| Kind | Shape | Setting | Documented |
|---|---|---|---|
| **Shield** | Very wide, slopes of 2° to 10°, a sunken pit on top | Hot spot, rift | Mauna Loa, which stands about 10 km above the sea floor†; Olympus Mons on Mars, about 600 km wide and over 21 km high, its flanks sloping about 5%† |
| **Layered cone** (stratovolcano) | The classic mountain: gentle foot, steepening to about 30° at the top | Where a plate dives | Fuji, Mayon, Rainier |
| **Caldera** | A cone that emptied itself and fell in: a ring of cliffs 2 to 60 km across, often a lake, often a young cone inside | Late in the life of large sticky volcanoes | Crater Lake, Santorini, Toba, Yellowstone |
| **Cinder cone** | A small pile of loose cinders at the angle a heap lies at, about 30°; tens to a few hundred metres high; one eruption and done | In fields of tens to hundreds | Parícutin; over 1,100 along the Cameroon line† |
| **Maar and tuff ring** | Where rising melt met water: a hole wider than deep with a low rim, often a round lake | Wet ground within such fields | The Eifel lakes; about 50 beside those 1,100 cones† |
| **Lava dome** | A steep blunt lump of melt too sticky to flow | In craters and on flanks of layered cones | Mount St Helens after 1980 |
| **Fissure and flood of lava** | No mountain: a crack kilometres long, and sheets of lava stacked into stepped plateaus | Rifts; the head of a new hot spot | Iceland's Laki; the Deccan and Siberian "traps" (the word means stairs) |
| **Table mountain** (tuya) | Flat top, steep sides: it erupted under ice | Cold worlds and cold ages | Herðubreið in Iceland |
| **Seamount, flat-topped seamount, atoll** | A drowned volcano; one planed flat by waves and sunk; one crowned by a reef | Hot-spot trails at sea | The Emperor chain |

### Where they stand

A field of small volcanoes is not scattered evenly. The vents gather in clusters, and line up along faults or along the direction in which the crust is being squeezed, because melt rises as thin sheets through cracks†. For the engine: clusters, and within a cluster lines, turned by the stress that the plates already imply.

### Gravity

The lighter the world, the higher a volcano can stand before it sags, and the more lava it takes to erupt at all†. And where the crust does not move over the source, one volcano keeps all of it†. `plates::tallest(gravity)` already says the first half. The second half is a rule to add: slow plates make few and huge volcanoes; fast plates make long chains of small ones.

### What is left: one volcano at different ages

This is the important part procedurally. A volcano is one object with one more number, its age. The pile is loose and soft; the pipes that fed it are hard.

| Age | What you see | Documented |
|---|---|---|
| Active | Smooth cone, fresh black flows, steam | Any of the above |
| Thousands of years | Gullies down the flanks like the ribs of a parasol; plants on old flows | Most cones |
| Hundreds of thousands | Flanks cut into wedges; one side breached; landslide scars with fields of hummocks below | Mount St Helens' north side |
| Millions | The cone gone. The frozen pipe stands as a tower, with walls of rock running out from it like spokes | Ship Rock: 500 m across, standing about 500 to 600 m high, with six such walls; the land surface was 750 to 1,000 m higher when it formed† |
| Millions, lava flows | A flow that ran down a valley is harder than the valley's sides. The sides go, and the old valley floor stands as a long flat-topped ridge | Table mountains with lava caps |
| Tens of millions | Rings of hard rock where a caldera's edge was; round bodies of granite that were the chamber | Scotland's Ardnamurchan |
| Anywhere lava cooled thick and slow | Columns with six sides | Giant's Causeway, Devils Tower |

One rule produces the whole column: **wear the soft pile away at a rate set by climate and time, and leave the hard plumbing.** The plumbing has to be part of the volcano when it is made: a pipe, a few spokes, later a ring.

### What comes out besides rock

| What | Where it goes | What it does | For the engine |
|---|---|---|---|
| **Steam, carbon dioxide** | Stays in the air for centuries or longer | Warms slowly. A single eruption is nothing; a flood of lava lasting 100,000 years is a change of climate. The Siberian flood of lava coincides with strong warming and the worst dying known† | History: a warm, wet stage after each flood of lava |
| **Sulphur gases** | Become a thin bright haze high up, round the whole world within weeks | Cool for a few years. Pinatubo in 1991 put about 20 million tonnes up; the haze circled the world in about three weeks and the north cooled by about half a degree† | Today: paler sun and red dusks after an eruption. The astronomy line's air has the knob |
| **Ash** | Falls downwind, thick near, a dusting far | Buries plants; in a century it is the richest soil there is | A ground cover downwind of each active volcano, by the wind belts the weather already has. Later: a soil kind |
| **Plume and local cloud** | Above and downwind of the vent | A standing cloud; lightning in ash; a blue acid haze over lava | A cloud source in the weather, and a glow at night |
| **Soot** | From forests set alight by an impact or by lava | Darkens the sky; settles as one thin black layer | The layer of the two falls |

Haze and ash also give water something to condense on. More, smaller drops make clouds brighter and longer lived. A volcanic stage is a cloudier, paler-skied stage.

## 3. Impacts

### Size decides shape, and gravity sets the scale

As craters get bigger they pass through the same forms on every world: bowl, then a flat floor with a central peak, then a ring of peaks, then several rings†. The step from bowl to complex happens where the rock can no longer hold up the walls, and the size at which that happens grows as gravity falls†. On Earth it lies near 3 km†; on the Moon bowls reach about 15 to 20 km. The Moon's forms change again at about 200 km†.

| Form | What it looks like | Example |
|---|---|---|
| **Bowl** | Raised rim, depth about a fifth of the width | Meteor Crater, 1.2 km; about 50,000 years old† |
| **Central peak** | Flat floor, terraced walls that slumped in, a hill in the middle that sprang back | Tycho |
| **Ring of peaks** | The middle hill replaced by a ring about half as wide as the rim† | Schrödinger; Chicxulub |
| **Many rings** | A bullseye hundreds of kilometres across | Orientale; Valhalla on Callisto |

Around any of them: a blanket of thrown-out rock about one crater-radius wide, thinning outwards; beyond it, chains of small craters and bright rays, on worlds with no weather. A crater is round even when the hit came at a slant; only a very shallow graze makes it long.

How many of which size: many small, few large, each ten times in width some hundreds of times rarer.

### On a living world they are rare and worn

Earth has about 200 confirmed†. It was hit as often as the Moon. Moving plates, mountain building, lava and erosion removed the rest†. What an old crater looks like:

| Age | What is left | Example |
|---|---|---|
| Fresh | Rim, bowl, blanket | Meteor Crater |
| Millions of years | Filled with sediment; often a round lake | Many |
| Hundreds of millions | The rim gone. The harder rock of the middle stands as a ring of hills; rivers run in a circle round it; a ring-shaped lake | Gosses Bluff; Manicouagan |
| Billions | Arcs of ridges, where upturned beds are cut level | Vredefort, about 2,000 million years old, the oldest and at roughly 160 km or more the largest known† |

### For this world

- **The two falls** happened 250 million years ago. By the table they are today two structures of the third row: rings of hills, round or ring-shaped lakes, rivers bent into circles. If they are put into the land before rivers are cut (step 3), the circular rivers come without being programmed.
- **Old pieces keep more.** The terranes of step 2a have ages. A crater count and a wear by age follow from that: the oldest ground carries a few ghosts, young ground none.
- **A few fresh small ones**, anywhere, by a numbered scatter.
- **The moons** take the same shape function with no wear and far more of them, by the same sizes rule and their own gravity.

One function serves all: a profile across the crater from its width, the world's gravity and its age.

## 4. Caves

Proposed in `docs/architecture.md` as phase 2B, with the rule that a cave exists only where something caused it. The causes:

| Kind | Cause | Pattern | Where to look from above | Documented |
|---|---|---|---|---|
| **Stream caves in limestone** | Rain with soil's acid sinks at points and dissolves its way to a spring | Branches joining downstream, like a river system underground† | Sinkholes, streams that vanish, big springs at the foot of the hills | Mammoth Cave |
| **Mazes** | Flood water forced into every crack at once, or water seeping evenly through a cap of sandstone | A grid along the cracks, or braided tubes along a bed† | Near rivers that back up in flood | Lilburn Cave in California, a maze kept open by snowmelt floods† |
| **Halls from below** | Water with sulphur rises from depth, meets air, becomes sulphuric acid, and eats out rooms at the water table | Huge rooms with branches going outward and blind ends; no relation to the land above† | Almost nothing at the surface: these are older than the landscape† | Carlsbad; Lechuguilla, over 170 km long and 475 m deep† |
| **Lava tubes** | A lava river roofs over, then drains | One long winding tunnel, sometimes stacked; skylights where the roof fell | Chains of pits down a lava flow | Hawaii, Lanzarote, Etna |
| **Sea caves** | Waves on a weak line in a cliff | Short, wedge-shaped; arches and stacks as they grow | Cliffed coasts | Fingal's Cave |
| **Ice caves** | Meltwater under a glacier | Tubes that change every year, blue | Glacier snouts | Iceland |
| **Caves in salt and gypsum** | The same as limestone, a thousand times faster | Short-lived | Dry country only; in rain the rock itself dissolves | Mount Sodom |
| **Cracks and boulder caves** | Rock pulled apart on a slope; gaps under fallen blocks | Narrow, straight | Any steep hard rock | Everywhere |

Facts that matter for building them:

- A limestone cave needs ten to a hundred thousand years to grow wide enough to walk in†. Caves are young things in old rock.
- The water that carries most grows fastest and takes the flow from its neighbours†. That is the same "winner takes all" as rivers on the surface, so the same kind of method works.
- **Levels.** A stream cave forms at the water table. When the valley outside cuts deeper, the water drops and a new level forms below. The dry upper levels are a record of how the valley was cut. Carlsbad's levels fall in age from about 12 to 4 million years as the water table dropped†. So caves want the valley history of step 3.
- **Gravity.** Tubes on the Moon and Mars are far larger than on Earth: a review of collapse chains puts them at 100 to 1,000 times wider, up to about a kilometre across and tens of kilometres long on the Moon, where low gravity lets such roofs stand†. On our moons, lava tubes are the caves to have.

### How others build them

Paris and others (2021) make limestone cave systems in two parts†. First a skeleton: paths from the places where water goes in to the places where it comes out, each path the cheapest one through rock in which cracks, bedding planes and the meeting of two rock kinds are cheap†. Then the shape: tunnels and halls laid round the skeleton as a field that says, for any point, how far it is from rock†. Their code is public†. An earlier paper from the same group adds arches, overhangs, slot canyons and hoodoos to a height map in the same way†.

This fits the engine: the skeleton is another network like the drainage of step 1, only underground; the shapes replace marked pieces of the surface, as the architecture document asks.

### Order for caves

1. **Signs on the surface** (sinkholes, vanishing streams, springs, pits in lava): with rock, step 5. No volumes needed.
2. **Lava tubes**: need only lava flows, so they could come with step 2b's flows as pits and skylights, and as volumes later.
3. **Volumes**: phase 2B, after steps 3 to 5.

## 5. Strange land, and the one sentence behind each

| Formation | Rock | Worked on by | Time and climate | Documented |
|---|---|---|---|---|
| **Table mountains with cliffs all round** | Very old flat sandstone, hard as glass | Rivers and solution along cracks | Hundreds of millions of years, wet tropics | The tepuis of Venezuela, over 1,000 m above the lowland, with towers and caves dissolved in quartzite† |
| **Towers and cones of limestone** | Thick pure limestone, cracked upright | Solution | Long, warm and wet, slowly rising land† | Guilin; Ha Long Bay; cockpit country in Jamaica |
| **Forests of stone knives** | The same, bare | Rain straight onto rock | Seasonal tropics | Tsingy of Madagascar |
| **Lone domes on a plain** | Granite or sandstone with few cracks | Deep rotting under soil, then the rot washed away | Tens of millions of years, stable ground | Uluru, Sugarloaf |
| **Spires with caps** | Soft ash or mudstone under a harder layer | Rain and frost | Dry, with frost | Bryce Canyon; Cappadocia, in volcanic ash |
| **Badlands** | Soft clay, no plants | Every rainstorm | Dry | Dakota, Zhangye |
| **Striped hills** | Tilted beds of many colours | Cut level | Dry | Danxia |
| **Slot canyons** | Sandstone | Flash floods | Desert | Antelope Canyon |
| **Arches and bridges** | Sandstone fins | Seeping water, frost, falling | Dry | Utah |
| **Wind-carved hulls** | Soft rock or old lake beds | Wind with sand, always from one side | Very dry | The Lut desert |
| **A great eye** | A dome of beds pushed up from below | Cut level, hard beds standing as rings | Old | Richat, Sahara |
| **Salt rising through the ground** | Salt under heavier rock | Its own lightness | Dry, or it dissolves | Salt domes and salt glaciers of the Zagros |
| **Scoured rock and giant ripples** | Any | One flood from a broken ice dam | Days | Channeled Scablands |
| **Terraces of white stone, geysers** | Deposited by hot springs | Heat below | Volcanic country | Pamukkale, Yellowstone |
| **Fjords, bowls and horns** | Hard rock | Ice | Cold ages | Norway |
| **Ice-cored hills, stone circles and nets** | Frozen ground | Freezing and thawing | Cold | Pingos; patterned ground |
| **Seas of dunes; stars, crescents, lines** | Sand | Wind: the form says how many directions it blows from | Dry | Namib, Rub' al Khali |
| **Flat white pans with six-sided cracks** | Salt | Evaporation | Dry basins with no way out | Uyuni |

### Elsewhere

| Where | What | Why it matters to us |
|---|---|---|
| Mars | Olympus Mons; a canyon 4,000 km long that is a tear and not a river valley; jumbled "chaos" where ground ice left and the land fell in; dark fans where frozen gas bursts through in spring | What a world without moving plates and with thin air does |
| Venus | Flat pancake domes of sticky lava under heavy air; rings of ridges 100s of km across where a blob rose and sank back; no small craters at all, because thick air stops small bodies | Thick air changes both eruptions and impacts |
| Io | Hundreds of active volcanoes, sulphur yellow, plumes like umbrellas hundreds of km high; mountains that are tilted blocks, not volcanoes | A moon kneaded by its planet: our hot moon B |
| Europa, Enceladus, Triton | Ice as rock and water as lava: cracks, bands, geysers of water | Cold moons |
| Titan | Rain, rivers, lakes and dunes, with methane for water and ice for rock | The one sentence holds with other substances |
| Mercury | Cliffs hundreds of km long from a whole world shrinking as it cooled | A cooling world wrinkles |
| Miranda | A cliff about 20 km high | Low gravity lets relief stand |
| Pluto | A plain of frozen nitrogen that slowly boils in cells 30 km wide; mountains of water ice floating in it | Covers that flow |

Already in the engine as liquids and covers: the idea that other substances can play the part of water. This table says the land rules should take the substance as a parameter too.

## 6. Cutting geology down to a home computer

The owner's words: "quantising geological simulations on a home computer level". The machine is four to eight processor cores and 16 GB of memory, and the world must be ready in minutes.

Science does this in small steps over fine grids and needs big machines. Seven cuts bring it down without losing the causes.

| # | Cut | What it means | Saves |
|---|---|---|---|
| 1 | **Space in two tiers** | Only what is connected over long distances is worked out for the whole world, on coarse cells: plates, drainage, rain shadow. Step 1 does 1.57 million cells of 20 km in 4 seconds. Everything finer is made by rule where the observer is, steered by the coarse result | A factor of millions |
| 2 | **Time in few, long steps** | Rivers cutting into rising land can be solved with a method that stays stable at any step length and costs one pass over the cells per step (Braun and Willett 2013)†. Its authors use steps of ten thousand to a million years on grids of a million cells† | Hundreds of steps where a naive method needs millions |
| 3 | **Events as stamps** | A volcano, a crater, a lava sheet is not simulated. It is a formula for a shape, put down at its date, then worn by the same rivers as everything else | All of eruption and impact physics |
| 4 | **Jump to the balanced state** | A river that has had time settles into a profile where its slope depends only on how much water it carries and how fast the land rises. Where there has been time, compute that directly; simulate only what is young or was disturbed | Most of the time steps |
| 5 | **History as a short film** | Thirty to sixty frames between the molten ball and today, close together near today and far apart long ago. The slider blends between frames | Memory: early frames can be four times coarser |
| 6 | **Whole numbers where it counts** | Heights in millimetres, as step 1 already does; `libm` for the rest. The same world on every computer | Not time, but trust |
| 7 | **Work once, keep it** | The atlas of a world is made when the world is first opened, and kept on disk | Every later start |

### What it would cost

| Part | Size | Time, estimated from step 1's four seconds |
|---|---|---|
| Drainage, once | 1.57 million cells | 4 s (measured) |
| River cutting, one step | the same, plus refilling hollows | about 5 to 8 s |
| A history of 50 frames, 2 steps each | | about 10 to 15 minutes on two cores, less on eight |
| Kept on disk | 50 frames, heights and a few bytes more per cell, early ones coarser | about 200 to 400 MB uncompressed |
| Today only, no history | 10 to 20 steps | 1 to 3 minutes |

So: **today's land from causes costs a couple of minutes once per world. The whole history costs a quarter of an hour once per world.** Both fit. Neither may ever run while the observer is moving; that is what tier 2 of cut 1 is for.

Three sizes are the "quanta" to fix, and to write down as constants:

- **Space:** 20 km for what is simulated (10 km if it can be afforded: four times the cost).
- **Time:** the frames of the film.
- **Value:** millimetres of height; rain in whole millimetres a year.

## 7. Air and biomes through time

### The air

| Stage | Air | Sky and light | Land |
|---|---|---|---|
| 0 to 1 | Steam and carbon dioxide, tens of times today's weight† | No sky: cloud from horizon to horizon, lit red from below | Black crust, glowing cracks |
| 1 to 4 | Carbon dioxide and nitrogen, some methane, no oxygen | Possibly an orange haze, as on Titan; a fainter young sun | Grey and black rock. No red anywhere. Iron stays dissolved in a green sea |
| 4 | Oxygen arrives | Haze clears to blue | The world rusts: red beds from here on |
| 6 on | Plants pull carbon dioxide down | As today | Soil, mud, green |

For the astronomy line: the air's make-up as a function of the clock is a small table, and their sky already takes such numbers.

### The ladder of life on land

Each rung is on Earth's record. Rooted plants reached land roughly 440 to 415 million years ago, tree-like plants about 390, and trees were shaping rivers by 360†.

| Rung | What grows | Where | What the land looks like |
|---|---|---|---|
| 0 | Nothing | | Bare rock, sand and dust. Rivers are wide shallow sheets of sand and gravel with no fixed bed; hardly any mud† |
| 1 | Crusts and mats of microbes | Wet rock, shores, river beds† | Dark stains, green films, layered domes in shallow water |
| 2 | Carpets a finger high: mosses and liverworts | Along water | Thin green lines along rivers in a brown world |
| 3 | Knee-high rooted plants | Wet lowlands | The first soil. Mud stays on floodplains; channels form† |
| 4 | Forests of spore trees, tree ferns, giant horsetails | Swamps and lowlands | Winding rivers with firm banks†. Coal |
| 5 | Seed plants: conifers and their kin | Dry ground and hills | Green reaches the uplands |
| 6 | Flowers | Everywhere, fast | Colour. Most of the present flora |
| 7 | Grass | Open dry country | Prairie and savanna in place of scrub; earth held by turf |

### How to get from ancient biomes to modern ones without two systems

The flora is a table of kinds, each with the climate it wants. The ground is a table of covers, each with ranges. Nothing needs replacing. Three additions:

1. **Each plant kind gets one more number: since when it exists.** At an earlier date it is left out. The places it would have stood go to an older kind that tolerates them, or stay bare. A rung of the ladder is then nothing but today's rules with a shorter list. The table needs a dozen or so ancient kinds for rungs 1 to 5 (mats, carpets, scale trees, tree ferns, horsetails, seed ferns, early conifers); several present kinds, such as ferns, horsetails and cycads, simply have an early date.
2. **Ground covers get the same number, or depend on what grows.** "Earth with a thin cover of plants" needs plants; before rung 3 the floor is rock waste and sand, which is a row the table would gain anyway with step 5.
3. **Rivers ask how firm their banks are.** Plant cover from the same rules gives the answer. Low cover: wide braided beds. High cover: one winding channel. That is one parameter of step 3, and it makes ancient rivers right for free.

So the transition is a filter by date over one system. That is what "congruent" has meant throughout this project.

### Catastrophes as pulses

An eruption flood or a great impact is an event on the clock with four effects that fade at different speeds:

| Effect | Lasts | Shows as |
|---|---|---|
| Dark and cold (dust, soot, sulphur haze) | Years | Dim red sun, frost in the tropics |
| Warm (carbon dioxide) | A hundred thousand years and more | Climate bands shifted towards the poles |
| A layer | Forever | One thin line in every cliff of the right age: ash, soot, glass beads |
| Kinds lost | Millions of years to refill | A stretch of the film with few plant kinds, dominated by ferns and other first comers |

The two falls are such an event. So is every flood of lava in stage 5.

## 8. Proposed order of building

The six steps of `docs/geology.md` stand. This research sorts into them as follows.

| When | What | Why here |
|---|---|---|
| **Step 2b, next** | Volcanoes as objects with kind, size, age and plumbing; fields of small cones in clusters and lines; plateaus of stacked lava; the gravity and plate-speed rules. **And the two falls**, as two worn craters | All of it must stand before rivers cut, so that rivers ring the craters, gully the cones and leave the necks |
| Step 2b, small | Ash downwind of active volcanoes as a ground cover; a plume | Cheap, and visible at once |
| **Step 3** | Valleys and rivers, with bank firmness from plant cover | Wears everything from 2b by one rule |
| Step 4 | Wetness; the water table | Needed by karst and caves |
| **Step 5** | Rock kinds with hardness, layering, cracks and solubility. From this one table: necks and lava-capped ridges, mesas and tepuis, towers of limestone, spires, badlands, domes; the signs of caves on the surface; a few fresh small craters; moss on rock | The "one sentence" needs the rock |
| Phase 2B | Caves as volumes: lava tubes first, then limestone systems after Paris and others | Needs steps 3 to 5 |
| **Step 6** | The film of history: frames, the air table, the date on every plant kind and ground cover, catastrophes as pulses | Last, because it replays all the others |
| With the moons | Craters by the same function without wear; giant lava tubes | When the moons get ground |

## 9. Questions for the owner

1. **The two falls:** should their craters be findable today, as rings of hills and round lakes, with the black layer in cliffs? This document assumes yes.
2. **How volcanic is this world?** Earth has roughly fifty eruptions a year, almost all small. More would mean a hazier, redder sky and more ash country.
3. **Ancient plants:** is a dozen invented-from-the-record kinds for the early rungs wanted, or should the early world stay nearly bare until today's kinds appear?

### Answers

- **Question 3, 24 December 2026:** "yeah have some early plant kinds. i kinda like the idea of plants evolving, but i'm not sure if that might be pushing it. we could end up with some fun, unique branches of plant life".

Proposed in reply, not yet agreed: **descent, not simulated evolution.** Every plant kind names the kind it came from and the date it split off, and differs from its parent by a few of the numbers it is already grown from (height, joints, leaf picture, the climate it wants). The family tree is drawn by the world's seed, under rules taken from the ladder above: a new branch appears when ground stands empty that an existing kind could nearly live on, and a catastrophe cuts branches off. Each world then has its own tree, with branches Earth never had, and every kind in it can still be traced back to the first mats. Selection acting on populations over millions of years is not simulated: it could not be steered, checked or kept the same on every computer.

## Sources

Checked this session:

- Impact forms and their order: [Complex crater](https://en.wikipedia.org/wiki/Complex_crater), [Peak ring](https://en.wikipedia.org/wiki/Peak_ring); gravity scaling: [Schmidt and Holsapple, NASA](https://ntrs.nasa.gov/api/citations/19940011776/downloads/19940011776.pdf), [Minton and others](https://arxiv.org/pdf/1408.5304); the Moon's change near 200 km: [Neumann and others 2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4646831); Earth's record and the 3 km transition: [Osinski and others 2022](https://ui.adsabs.harvard.edu/abs/2022ESRv..23204112O), [Schmieder and Kring 2020](https://pmc.ncbi.nlm.nih.gov/articles/PMC6987741), [Science News](https://www.sciencenews.org/article/erosion-has-erased-most-earth-impact-craters-here-are-survivors).
- Cave patterns and rates: [Palmer 1991, Origin and morphology of limestone caves](https://digitalcommons.usf.edu/kip_articles/4015); sulphuric acid caves: [Hill 2000](https://legacy.caves.org/pub/journal/PDF/V62/v62n2-Hill.pdf), [US National Park Service, Carlsbad](https://www.nps.gov/cave/learn/nature/cave.htm), [USGS, hypogenic karst](https://www.usgs.gov/publications/hypogenic-karst-great-basin); flood mazes: [National Park Service, solution caves](https://home.nps.gov/subjects/caves/solution-caves.htm).
- Building caves: [Paris and others 2021, Synthesizing Geologically Coherent Cave Networks](https://perso.liris.cnrs.fr/aparis/public_html/projects/paris2021_Karsts.html), [code](https://www.github.com/aparis69/Karst-Synthesis); [Paris and others 2019, Terrain Amplification with Implicit 3D Features](https://people.cs.uct.ac.za/~Jgain/wp-content/papercite-data/pdf/paris2019.pdf).
- Lava tubes and gravity: [Sauro and others 2020](https://digitalcommons.usf.edu/kip_articles/6191), [ESA summary](https://blogs.esa.int/caves/2020/08/20/take-refuge-in-a-cave-on-the-moon/).
- Volcanic fields: [Schmidt and others 2022, Cameroon line](https://hal-insu.archives-ouvertes.fr/insu-03748512), [Croll 2020 on vent alignment](https://www.geol.umd.edu/undergraduate/paper/croll.pdf), [National Park Service](https://www.nps.gov/articles/000/monogenetic-volcanic-fields.htm); necks: [USGS](https://pubs.usgs.gov/gip/volc/structures.html), [New Mexico Bureau of Geology, Ship Rock](https://geoinfo.nmt.edu/tour/landmarks/shiprock/home.html).
- Olympus Mons and gravity: [Wikipedia](https://www.wikipedia.org/wiki/Olympus_Mons), [Arizona State University](https://askanexpert.asu.edu/earthspace/secrets-alien-volcanoes), [Space.com](https://space.com/20133-olympus-mons-giant-mountain-of-mars.html).
- Gases and climate: [Self and others, USGS, Pinatubo](https://pubs.usgs.gov/pinatubo/self/), [NASA](https://science.nasa.gov/earth/earth-observatory/volcanos-and-climate-change/), [Earle, Environmental Geology](https://environmental-geol.pressbooks.tru.ca/chapter/volcanism-and-climate-change/), [review of large igneous provinces](https://hull-repository.worktribe.com/OutputFile/3816197).
- Early Earth: [Hadean](https://en.wikipedia.org/wiki/Hadean), [NASA Earth Observatory on the oldest zircons](https://science.nasa.gov/earth/earth-observatory/ancient-crystals-suggest-earlier-ocean); oxygen: [Lyons and others 2014](https://people.earth.yale.edu/sites/default/files/files/Planavsky/30_%20Lyons%20et%20al%20Nature%202014.pdf), [Lalonde and Konhauser 2015](https://pmc.ncbi.nlm.nih.gov/articles/PMC4313849).
- Plants and rivers: [Gibling and Davies 2012](https://www.nature.com/ngeo/journal/v5/n2/pdf/ngeo1376.pdf), [Cambridge Earth Sciences 2023](https://www.esc.cam.ac.uk/news/trees-have-been-shaping-landscape-devonian).
- Strange land: [Wray, quartzite karst of the Gran Sabana](https://rd.springer.com/chapter/10.1007/978-90-481-3055-9_9).
- Fast river cutting: [Braun and Willett 2013, cited in this abstract](https://meetingorganizer.copernicus.org/EGU2013/EGU2013-6718.pdf), [later improvements, 2018](https://meetingorganizer.copernicus.org/EGU2018/EGU2018-17723-1.pdf?pdf), [Cordonnier and others 2019 on filling hollows](https://esurf.copernicus.org/articles/7/549/2019/).

Not checked this session, from general knowledge: slopes and sizes of volcano kinds other than those marked; the tables of sections 5 and "Elsewhere"; the dune, ice and salt rows; the times of rungs 5 to 7 of the ladder; the cost estimates of section 6, which are extrapolated from one measurement.
