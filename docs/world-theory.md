# World theory

How TerraCognita makes a world, why, and what it may cost. This guides Phases 1 to 5. Based on a survey of other games and engines and on measurements of our own generator, 22 December 2026.

## In one sentence

**Work out the causes once for the whole planet, let every closer view inherit from the one above it and add only what is new, and spend effort only where someone is looking.**

## What others do

| Project | Approach | What we take | What we avoid |
|---|---|---|---|
| **Star Citizen**, Planet Tech V5 (Nyx I) | Stored data such as height, temperature, rain, rock and soil. Plants compete for places instead of being assigned biomes. Much work moved to the graphics card, results reused across views | Causes first, biomes emerge. Far forests drawn from data, not from trees. Reuse of finished work | Built by a large studio with artist-made parts; we generate ours |
| **Dwarf Fortress** | Builds a world in layers: height, rain, drainage, biomes, rivers and erosion, history. Rejects worlds that fail its rules | The order of causes. Checking a world before accepting it. History as a later layer | Runs on a coarse grid, never seen from up close |
| **No Man's Sky** | Blocks of 3D cells generated around the player, six levels of detail, each block independent | Independent blocks with a small overlapping margin | Volumes everywhere; costly, and only needed for caves |
| **Elite Dangerous** (Horizons) | Cube-sphere patches, noise steered by simulated planet data, in high precision on the graphics card | Same patch layout as ours. Simulated properties steer the noise | |
| **Elite Dangerous** (Odyssey) | Large terrain shapes made in advance and blended in | | **Repetition.** Players recognised the same shapes on many planets |
| **Outerra** | Coarse data refined by fractals down to centimetres, whole planet visible | Proof that coarse data plus refinement works | |
| **Hyper-amplification** (Cortial et al. 2020) | A coarse planet refined by rules that keep rivers consistent, in real time | The closest match to our plan. Read in full before Phase 2 | |

## The eight rules

1. **Causes before appearance.** Store what a place *is* (rock, height, rain, warmth, soil). Work out what it *looks like* from that. A desert is never placed; it appears where rain does not.
2. **Whole planet once, coarsely.** Plates, large rivers and climate depend on everything else, so they are computed once, in the world atlas.
3. **Inherit, then add.** A closer patch starts from its parent's ground and adds only detail its parent could not show. A mountain keeps its shape, and each step costs about the same however deep it goes.
4. **Never stamp the same shape twice.** Ready-made pieces may only be small (stones, leaves), and always varied. Anything big enough to recognise is generated for its place.
5. **Truth on the processor, beauty on the graphics card.** Whatever can be stood on, saved or shared is computed on the processor, exactly. The graphics card may add grass movement, surface texture and ink. If the two disagree by a hair, nobody falls through the floor.
6. **Far away is a summary of the same facts.** A distant forest is coloured from its species and density, not from another picture. The world does not change its mind as you approach.
7. **Life competes.** Species have needs; places have conditions. Where several fit, they share by strength. Biomes are names we give to the result.
8. **Budgets are hard limits.** When time or memory runs out, detail arrives later. The picture never stops.

## Layers, in order

| Layer | Computed | Where |
|---|---|---|
| Star, gravity, tilt, water, air | From settings | Instantly |
| Plates, crust, sea-floor age | Once per world | Atlas |
| Height, erosion, main rivers | Once per world | Atlas |
| Climate, soil | Once per world | Atlas |
| History (later direction) | Once per world | Atlas |
| Valleys, streams, cliffs | When someone comes near | Patches, processor |
| Which plant grows where | When someone comes near | Patches, processor |
| Plants, stones, surface texture, ink | While looking | Graphics card |

## From plates to ground

Once per world, the plates are asked about every point of a grid over the planet (about 26 km at Earth's size), and the answers are kept: the atlas. It holds how light the crust is, what the meetings of plates add or take away, how much mountains are being built, how volcanic a place is, and how much it is an old stable core. The grid is the same on every computer and at every setting of quality; it is part of what a seed means. The world's history will be stepped through time on this grid.

The ground then follows in one function. Crust from the atlas, with finer coasts added, gives ocean floor, shelf, shore and lowland by one rule. Relief from the atlas is added. Everything finer is noise that the atlas steers: crests in chains where plates build mountains, calm ground on old cores.

## Volcanoes over hot spots, and how tall a mountain can be

A hot spot deep below gives rock at a steady rate, and the plate above carries each volcano away from it. So how long the plate stays decides the size:

- **A fast plate** (several centimetres a year) carries a chain of modest volcanoes, as Hawaii's.
- **A plate that barely moves** lets one giant grow. A cone of a given slope holds rock by the cube of its height, so the height goes by the cube root of the time. Runny lava makes it flat and very wide: a giant of 10 km is over 300 km across.
- **The ceiling** is set by gravity: rock under a mountain gives way when the mountain is too heavy. About 10 km from foot to top at Earth's gravity (Mauna Kea, counted from the sea floor), and in inverse proportion to gravity: about 26 km at Mars's, which is why Olympus Mons can stand there and not here.

So an Olympus is not a switch. It follows from weak gravity and a still plate, both of which are settings or come from the seed.

## Water

The sea's level is a setting, in metres above or below the level the world was made for. It enters in one place, where heights are worked out, and every height is counted from the sea as it stands; so shore, climate and what grows follow without rules of their own.

The sea is a sum of several dozen waves. Each moves at the speed that physics gives its length, and the wind sets their heights after a measured spectrum of real seas. The waves belong to the planet, not to the camera, so the processor can work out the same water that the graphics card draws: needed for floating, and later for boats.

- **Rogue waves** arise by themselves where many waves peak together, and can be arranged on purpose.
- **Tsunamis** are a different kind of wave and need a coarse simulation of the ocean surface over our sea floor, run only while one lasts.
- **Tides** move the sea level with the sun and every piece of the moon: the textbook tide of two bulges per body, the same on the processor and the graphics card.
- **True fluid simulation** (splashing, flowing around rocks) is far too expensive for a planet and is not planned for open water.

## Biomes

A place is named by two words. The **zone** is the broad stroke and follows warmth (latitude and height): Arctic, Boreal, Temperate, Subtropical, Equatorial. The **cover** lies within it and follows rain and the lie of the land: ice, rock, desert, steppe, grassland, forest, swamp, and between them semi-desert, shrubland, open woodland, tidal flats and alpine meadow. About a quarter of the land is strange: fungal forest, glowmire, red weed, glass barrens, acid flats, and, in warm lowland on such soil, tar lakes with seep heath. Crystals have their own rare field, with six kinds by place.

Rules that hold it together: the ground is drawn from amounts, not from kinds (so many trees, so much snow), so there are no borders to hide, and a name is only a label; the numbers behind it are worked out once per ground point, not per pixel; a far view shows the average of the near view (smoothed mountains keep their average height, so snow does not vanish); strange things have a real counterpart where one exists (tar seeps for "methane lakes", sabkhas for crystals with quicksand, microbes inside salt crystals).

**One table.** What lies on the ground is one table (`ground.rs`): a row per cover with the ranges of warmth, rain, height, steepness and soil it lives in, its colours and its pattern. A cover's amount is the product of its ranges, each of which rises and falls smoothly. The drawing code and the name shown in the panel both read this table; neither has a rule about any single cover. A test walks lines across the planet and fails if any amount changes faster than a limit per kilometre.

**Strangeness is soil.** The alien biomes are not a second map laid over the world. One value says how far the soil's minerals are from ordinary; until geology provides bedrock it stands in for that. On odd soil, each ordinary kind of ground becomes its counterpart by the same rules of rain, warmth and terrain: desert turns to glass barrens, steppe and grassland to red weed, forest to fungal forest, swamp to glowmire, level basin floors to acid flats, and seeps of tar gather in warm lowland. Ordinary trees and bushes thin out as the soil turns. The map the soil is read from is bent by finer noise, so its regions are lobed and not round.

**Liquids are one table** (`liquid.rs`): sea water, swamp water, mire water, acid, quicksand, tar. A row gives colour, how well it mirrors, how thick it is, how much it bubbles and what its bubbles give off as light. How lively a liquid is follows from its thickness by one rule. The sea and every pool on the ground are drawn with one surface: a mirror for the sky, ripples, sparks, bubbles. Still to come: the body. A liquid is to fill a hollow to a level, with a depth everywhere and a shore; that needs hollows in the land, which the plates bring. Later also what a liquid does to who steps in.

## The builders and their cities

The intended history of the world. Nothing of it is drawn yet; it is written down now because the geology step has to be built to carry it.

**The problem.** Continents take some two hundred million years to drift apart. Nothing built lasts that long by being tough: on average, kilometres of rock are worn off the land in that time, and the ground a building stands on is gone. Materials can last (zircon, diamond, sapphire, gold, fired ceramic); a structure standing in the open cannot.

**The answer the builders found.** A city as a process, not an object: it repairs itself faster than the land wears. They built in the middle of the oldest, most stable parts of the supercontinent, where wear is slowest. A frame of diamond in small pieces that can be replaced; over it a living skin of stone, grown by organisms as coral grows a reef, which shields the frame from fire and air and regrows when damaged. Their carbon came from limestone.

**Why they are ruins all the same.** A ruin here is a place that lost its people and its purpose, not one that fell down. Drift alone breaks nothing; a plate moves as one slab. What comes with drift does:

| What happened to the ground | What remains |
|---|---|
| Nothing yet | **Kept**: still repairing to plan, far inland; looks new, and is empty |
| Repair drifting | **Overgrown**: the skin grows where it should not, sealing doors, bridging streets |
| Carried into desert or cold | **Bare**: the skin starved, the frame stands |
| A rift or fault opened under it | **Parted**: two halves, each fixed to its plate, with matching street plans on two coasts; torn edges with layer on layer of repair that stopped when the rift sank |
| Collision | Folded into a mountainside, or lifted onto a peak |
| Ice sheet | Scoured stumps, debris strewn in a line |
| Shallow sea | **Buried**: a band in limestone, seen in cliffs, with ceramic and gold intact |

One city can be several of these at once.

**Black shows through.** The frame is black diamond: many small crystals grown together, which is tougher than one clear crystal because a crack stops at the next grain. A healthy city is pale stone. Black is seen where the skin has lost ground:
- where other microbes contest the stone-growers (lichens and bacteria that dissolve limestone, and the acid of odd soil): mottled, creeping, with an edge that moves over years;
- where the skin was badly damaged in recent geological time (an impact, a quake, a landslide, ice) and has not grown back: a clean wound, with new pale growth at its rim.

So how much black a city shows tells its health, and the shape of the black tells why. Pale stone and black frame are also two inks, as the art direction asks.

**What follows for the natural world.** The stone-growing organisms escaped: crystal glades and crystal fields are their wild descendants. Odd soil is ground changed by what a dead city weathered into. So the strange biomes gather around old city sites, and have a cause.

**What the engine must record for every place**, from the plate history: which plate it belongs to and where it was when the cities stood; the age of its crust and whether it is an old stable core; whether a rift, a fault or a collision passed through it; when it lay under ice or sea; which climates it drifted through; whether it has limestone. A ruin's state is then worked out, not placed by hand.

## The moon's history

Decided on 23 December 2026, and newer than what the section on the sky says about a strike.

The moon was whole for most of the world's history and was not struck. Its orbit became unstable and was drawn out into a long oval; at each close pass the planet's pull stretched it, from a ball to an egg to an egg with a waist, until the waist pinched off into two or three bodies and a trail of rubble. Its inside melted from the kneading, and the planet felt vast tides. The broken look belongs to the time just after. Through the ages since, the large pieces pulled themselves round, the small ones stayed lumpy, and the rubble thinned to a faint ring: today the sky holds several lesser moons, each on a sound orbit, two of which may share one. Life on them developed after the break. Some of them are volcanic still: moons whose orbits are in step keep each other's orbits slightly oval, and the planet kneads them at every turn, as with Jupiter's Io. Their vents glow on the night side, and the gas they breathe out is part of how such small bodies keep their air.

Two of the pieces did not stay in the sky: they fell on the ancient world. Each left a basin hundreds of kilometres wide, with a ring of mountains, fused glass strewn far around, and a long winter after. The plates have since carried, split and worn those basins, so today they are landmarks to be read from the land, not fresh holes. **They fell in the builders' time, and that is why the builders are gone.** The cities were built to outlast such things, and many did. Their people were not.

| What the fall did | Where | To a city |
|---|---|---|
| The blast | Within about a thousand kilometres | Destroyed; wreckage in the glass fields |
| Ground shock | Everywhere, less with distance | A frame of small pieces bears it well: joints give, cracks stop |
| Fire from the sky, for hours | Much of the planet | The stone skin is the shield against it; where the skin was thin, the frame burned |
| Waves | Coasts of the struck sea | Scoured |
| Acid rain, for months to years | Everywhere | The skin dissolves thin; black shows through |
| Dark and cold, for years | Everywhere | The stone-growers lie dormant, and wake afterwards |

So near the basins nothing stands; at middle distance cities lost their skin and often the machines that mend the frame, and became the bare and the overgrown; far off, on stable ground, cities stood black for some decades and slowly turned pale again. Years without sunlight end harvests long before they end a diamond frame: the cities outlived the reason they were built. A city may also simply have been struck, which adds one more fate to the table above.

This is worked on as its own line; see `working-together.md`. Until it is merged, the program still shows the older, struck moon.

## Weather

Weather is not simulated step by step. The rules that such simulations obey are applied directly, from the planet's own numbers, so that any moment can be asked for without the ones before it (`weather.rs`).

- **Spin turns moving air aside** (Coriolis), by `2 x spin x sin(latitude)`: right in the north, left in the south, not at all on the equator. So air circles a low instead of filling it.
- **Storms have a natural width**, the Rossby radius: about 1,000 km at mid-latitudes for an Earth day. A shorter day gives smaller storms.
- **Belts.** Air rises at the equator, sinks a belt further (deserts), rises again, and so on to the pole. Earth has three belts per hemisphere; the number follows from the length of the day. Between them blow the steady winds.
- **Storms** are born, drift with the wind, grow and fade over days; the same seed and moment always give the same ones.

**One weather map.** All of this is drawn into one picture of the whole planet, refreshed as time passes. Clouds and their shadows read it now; rain, the roughness of the sea, and ocean currents are to read the same map later. Nothing else works out weather.

**Clouds** are drawn from that map as a volume: the view is stepped through the air between 1.5 and 10 km, and at each step the map says how much cloud there is and how tall it stands. Lumps and crumbs of noise shape it near the eye; light is worked out from how much cloud lies towards the sun.

Not yet: the weather does not know land from sea or mountain from plain, and the rain used for biomes is still its own formula. The two are to become one when currents arrive.

## The sky

Sun, moon and tides follow from a few settings and the time (`heavens.rs`); nothing is stored and nothing is animated by hand.

- **The strike.** A beam of given energy and width boils a pit into the moon. The vapour's recoil changes the moon's velocity, and Kepler's laws turn that into today's orbit: stretched, tilted, 30,000 km closer. The rest of the beam is a shock; if it exceeds the energy that holds the moon together (three fifths of G M² / R), the moon breaks.
- **The pieces** are the cells around a few points inside the moon, cut out of the sphere. A line of sight is cut against the ball and the flat fractures, which gives the exact shape for a few dozen operations per pixel. The ground pattern belongs to the unbroken moon, so it still fits across the pieces.
- **Staying together.** The large pieces share the orbit and circle the largest, each showing it the same face, as close companions do. Stray pieces follow orbits of their own.
- **Water on a piece** settles at one level around that piece's centre of gravity. Old seas near the edges are dry, and new seas lie on the cut faces.
- **The debris field** follows the rules of everything else: one description (a density along the moon's path, thick near the pieces, clumped), drawn as a glow from far and as single points in between, every rock from the number of its cell. Rings nearer the planet circle faster. Rocks to fly between are a third scale, not built yet.

Known simplifications: pieces that fly together would in truth merge again or spread into a ring; the orbits do not disturb each other or turn over the years; tides answer at once and do not pile up in bays; for eclipses of the sun every piece counts as a disc.

## Performance budget

Target: 60 frames per second on the development PC (Radeon RX 9060 XT, 16 GB of system memory). One frame is 16.7 ms.

| Graphics card, per frame | Limit |
|---|---|
| Ground | 3.0 ms |
| Plants | 4.0 ms |
| Sky, air, weather | 2.5 ms |
| Shadows | 2.0 ms |
| Style: hatching, lines, palette | 2.0 ms |
| Water | 1.0 ms |
| Reserve | 2.2 ms |

| Memory | Limit |
|---|---|
| Graphics card, everything | 4 GB, so that an 8 GB card has room |
| Program, everything | 4 GB |
| of which atlas | about 0.5 GB: 32 million points at 4 km, 16 bytes each |

| Processor | Limit |
|---|---|
| Main thread, per frame | 4 ms |
| Generation | All other cores, but never waited for |

These are decisions, not measurements. Each phase reports against them.

## What we measured

Today's noise terrain, one processor core of the build machine (not the development PC):

| Distance between points | Time per patch (4,225 points) |
|---|---|
| 10 km | 4.1 ms |
| 150 m | 7.2 ms |
| 0.6 m | 8.9 ms |

Patches needed for the ground in all directions, calculated for a 1440-pixel-high picture:

| Camera height | 8 pixels per square | 4 pixels per square |
|---|---|---|
| 2 m | 1,285 patches, 108 MB | 3,950 patches, 333 MB |
| 1 km | 1,006 | 3,218 |
| 100 km | 462 | 1,413 |
| 9,000 km | 44 | 150 |

**What this says**

- **Memory for the ground is no problem.** Even the finer setting needs a third of a gigabyte, and it barely depends on the size of the planet.
- **Landing is affordable now.** The coarser setting costs about 11 core-seconds from nothing. Spread over eight cores that would be about 1.5 seconds, and arriving gradually from orbit spreads it further.
- **Generation time is the bottleneck, not drawing.** Fine patches already cost twice as much as coarse ones, because each repeats all the coarse work. Erosion detail will add more.

**Order of attack, each only if measurements demand it**

1. Coarse ground first, refined as results arrive.
2. Keep recently used patches, up to a memory limit.
3. Compute several points at once on each core (SIMD).
4. Inherit heights from the parent patch (rule 3), so that only new detail is computed. Needed for erosion detail in Phase 2 in any case.
5. Move look-only work to the graphics card.

## How this could be wrong

| Risk | Test | When |
|---|---|---|
| Fast low flight outruns generation | Fly at 1 km height and rising speed; record how coarse the ground gets | Landing |
| Shapes shift between levels | Compare heights of parent and child patches | Landing |
| Rivers break where patches meet | Follow rivers from spring to sea across many patches | Phase 2 |
| World creation takes too long | Target: under 5 minutes on the development PC | Phase 2 |
| Everything looks alike anyway | Compare many places of one kind side by side | Phases 2 to 4 |
| Ink marks flicker while flying | Recorded flight from orbit to ground | End of Phase 1 |

## Notes on sources

Star Citizen's developers have not published a full technical description; the details here come from community summaries of their statements and patch notes. No Man's Sky details come partly from notes taken at a 2017 talk. Elite's come from interviews with its lead render programmer.

[Planet Tech v5](https://starcitizen.tools/Planet_Tech_v5), [Star Citizen Alpha 5.0](https://starcitizen.tools/Update:Star_Citizen_Alpha_5.0.0), [Starchitect and Planet Tech V5 explained](https://theimpound.com/pages/star-citizen-starchitect-planet-tech-v5), [Elite Dangerous: generating the universe](https://80.lv/articles/generating-the-universe-in-elite-dangerous/), [Elite's repeated tiles](https://massivelyop.com/?p=383220), [No Man's Sky: Continuous World Generation](https://www.gdcvault.com/play/1024265/Continuous_World_Generation_in__No_Man_s_Sky_), [Dwarf Fortress world generation](https://dwarffortresswiki.org/index.php/40d:World), [Outerra](https://www.moddb.com/company/outerra/engines), [Hyper-amplification of planets](https://link.springer.com/article/10.1007/s00371-020-01923-4)
