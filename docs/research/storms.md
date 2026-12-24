# Research: the storm around the lightning. Its cloud through its life, how far it shows, its own winds

Looked up on 25 December 2026 by the planetary line, after `research/lightning.md`. Nothing here is built. † was read today in a source listed at the end; ‡ is from general knowledge, not checked today.

**Asked by the owner**, on being told what 0.38.0 leaves out: "well see to it it has a drawing code then", "make sure you can see lightning from as far away as you can irl", "that means keeping track of cloud changes too for the weather", "clouds darkening, etcetera, you get it. do the research", "localised wind changes to do with the storm".

## The answer in short

1. **A storm is made of cells, and a cell lives about half an hour to an hour**†. It has three stages that look different: a tower that grows, a mature cloud that rains and flashes, and a remnant that rains out under a spreading top†.
2. **The cloud darkens because it thickens**: more and larger drops, less light through†. Seen from below, a base is dark by how much water stands above it.
3. **Lightning is seen far beyond its thunder.** Thunder carries about 16 km (10 miles)†. By night flashes are seen at up to about 160 km (100 miles)†. At that distance one does not see the bolt: hills, trees or the curve of the world hide it, and what is seen is its light on higher cloud†.
4. **A storm makes its own wind.** Rain-cooled air falls, strikes the ground and runs out in all directions†; its edge is the gust front, where the wind turns, rises and the air turns cold at once†. It arrives before the rain†.

## 1. The life of a cell

| Stage | Lasts | The cloud | Rain | Lightning | Wind at the ground |
|---|---|---|---|---|---|
| **Tower** | 10 to 15 min‡ | A heap that grows upward into a tower, to perhaps 6 km†. Sharp, bright, cauliflower edges‡. Rising air only† | Little or none† | Now and then† | Drawn in towards it‡ |
| **Mature** | 15 to 30 min‡ | Top reaches freezing air and then the top of the weather, where it spreads flat into an anvil†. Base dark and level. Rising and falling air side by side† | The heaviest, sometimes hail† | Most: first inside the cloud, then to the ground as the ice comes down (see `lightning.md`) | Cold air comes down with the rain and runs out: the gust front† |
| **Dying** | 15 to 30 min‡ | The falling air cuts off the rising†. The tower goes soft and ragged; the anvil stays behind for a time† | Light, fading† | Dwindles | Weak outflow† |

**Storms that last hours are many cells in turn.** The outflow of one lifts warm air ahead of it and starts the next†; new storms come up along these edges, most of all where two meet†. So a storm moves as a row of cells of different ages, young ones on the side the warm air comes from.

**What the eye reads, in order of time**, for someone on the ground as a storm comes:

1. Far off: a tower with a flat top, bright in the sun; by night, flashes in it without sound.
2. The high veil of the anvil comes over first and takes the sun.
3. The base comes: level, dark, darkest where the rain stands. Under it a low arc of cloud on the front edge†.
4. The wind turns and comes cold out of the storm; then rain.
5. Behind: brightening from the edge, ragged cloud, the anvil going off downwind.

## 2. Darkening

- A cloud is white where sunlight comes back out of it and grey where little comes through. Thick cloud, with more and larger drops, lets less through†. A base under 10 km of cloud passes a few hundredths of the light‡.
- So the colour of a base is not a property of "storm": it follows from the depth of cloud above. The engine has thickness in the weather map and darkens bellies by it (`clouds.wgsl`). What is missing is depth: the top.
- Greenish light under great storms is reported with deep cloud holding much water or hail and a low red sun‡. Not looked up; not to be built on.

## 3. How far a storm shows

| What | How far | Why |
|---|---|---|
| Thunder | About 16 km† | |
| A bolt, by night, clear air | Some tens of kilometres‡ | Limited by haze and rain between, and by what stands in the way |
| Flashes on cloud, by night | To about 160 km†; reports of more | The bolt is below the horizon; its light on high cloud is not† |
| The storm's top, by day | A top at 12 km stands over the horizon out to about 390 km (reckoned: the square root of twice the world's radius times the height) | Haze decides long before that |
| A bolt's lower part, cloud base at 1.5 km | Over the horizon beyond about 140 km (reckoned likewise) | |

What follows for the engine: three ranges. Near (tens of km): bolts with their shape. Middle (to some 60 km): a bolt as a bright line, and the cloud lit. Far (to 160 km and more, by night): no bolt at all, only the cloud's flash on the horizon, reddened by the air it crosses. Today the engine draws lightning in 27 cells of 8 km around the camera: about 17 km.

## 4. The storm's winds

| Wind | What | Numbers |
|---|---|---|
| **Inflow** | Warm moist air drawn towards the rising tower | Some m/s‡; towards the storm, so often against the way it moves |
| **Gust front** | The edge of the cold air running out from under the rain†. At its passing: the wind turns, rises sharply, and the air cools at once† | Gusts now and then over 28 m/s (55 knots)†. It can run tens to hundreds of kilometres from its storm and outlast it by a day† |
| **The arc of cloud on it** | Warm air lifted over the cold wedge makes a low shelf or roll of cloud along the edge† | It marks cold wind coming, and often rain after† |
| **Downburst** | A column of falling air that strikes the ground and bursts outward† | Small ones under 4 km across lasting 2 to 5 minutes; larger ones over 4 km, 5 to 20 minutes† |
| **Dry downburst** | Rain that dries on the way down cools the air more: strong wind, no rain at the ground‡ | Dry air under a high base; also the storm that sets fires |

What follows: for a place, the storm's wind is a sum of two simple fields around each cell. Towards the cell while it grows; away from the rain once it rains, strongest at a ring that widens with time, colder inside the ring. Both can be reckoned from the cell's place and age, without moving any air. `research/wind.md` (the astronomical line's) has the rest of the wind.

## What the engine needs for this, in the order of the hierarchy

| # | What | Why it comes at this place |
|---|---|---|
| 1 | **A storm cell as a thing with a place, a birth and a strength**, from which its stage follows at any moment. The weather has storms already (`tc_worldgen::weather`), hundreds of kilometres wide; cells are their small parts | Everything below reads it: cloud top, rain, flashes, wind. Without it each would invent its own timing |
| 2 | **A top to each cloud**: from the cell's stage, up to the top of the weather | Lightning's cause (0.38.0 uses a stand-in), darkening, the anvil, and how far it shows |
| 3 | **A map of heights the drawing code can read** | Strikes that seek high ground; clouds lifted where they are, not where the camera is; later, wind over land |
| 4 | **Storms drawn far**: the cloud's flash to 160 km by night, the tower by day | Follows from 1 and 2; cheap, since far flashes are light on cloud and no bolt |
| 5 | **The storm's wind at a place** | Follows from 1 |
| 6 | **The arc of cloud, rain shafts, torn bases** | Look; after the rest |

## Sources

- NOAA, life of a thunderstorm: https://www.noaa.gov/jetstream/thunderstorms/life-cycle-of-thunderstorm ; https://noaa.gov/node/10781 ; US National Weather Service spotter's guide: https://www.weather.gov/spotterguide/life
- Royal Meteorological Society: https://www.rmets.org/metmatters/life-cycle-thunderstorm ; UCAR: https://scied.ucar.edu/learning-zone/storms/how-thunderstorms-form ; SKYbrary: https://skybrary.aero/articles/lifecycle-thunderstorm ; https://open.maricopa.edu/hazards/chapter/9-3/
- On distant lightning: https://www.weather.gov/safety/lightning-heat ; https://en.wikipedia.org/wiki/Heat_lightning
- On gust fronts and downbursts: https://geo.libretexts.org/Bookshelves/Meteorology_and_Climate_Science/Atmospheric_Processes_and_Phenomena/14%3A_Thunderstorm_Hazards/14.03%3A_Gust_Fronts ; https://en.wikipedia.org/wiki/Outflow_boundary ; https://www.noaa.gov/jetstream/wind_damage ; https://star.nesdis.noaa.gov/data/star_docs/bios/Pryor_K/dburst_asta.pdf ; https://www.dtn.com/outflow-boundaries-and-gust-fronts/
