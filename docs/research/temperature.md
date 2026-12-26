# Temperature: one system for the whole world, and the sea's part of it

The owner on 24 December 2026: "we also need to implement the temperature system sooner rather than later to be congruent with the rest of the simulation. climate is one of the biggest factors alongside winds and later air composition (gases, volcanic ashclouds, etc)"; and on currents: "we already have wind patterns don't we".

**Status:** the sea's part is built and tested on the branch `ocean`, in `crates/worldgen/src/sea/heat.rs`. Nothing reads it yet. The rest is a proposal to the other lines, since their files hold it.

## What stands today

How warm a place is comes from one line in `biome.rs`: warm at the equator, colder by the square of the latitude, colder with height, plus two layers of blotches. It knows no tilt, no season, no sea, no wind and no air. The sea's warmth at depth (`sea/mod.rs`) starts from that same number. The winds (`weather.rs`) and the sun and tilt (`heavens`) exist and are used by neither.

## One temperature, from five things the world already has or will have

Each is a formula that can be asked for any place and moment; nothing is stepped (rule 4).

| # | What | From | Who has it |
|---|---|---|---|
| 1 | **Sunshine**: how much a place gets in a day | latitude, tilt, time of year: exact | built here (`heat::sunshine`); the sun and tilt are the astronomical line's |
| 2 | **Height**: colder the higher | the land | planetary; stands today |
| 3 | **Sea or land**: water is slow, land is quick. Near the sea, mild; far inland, hot summers and hard winters | how much sea lies around a place | built here for the sea, and `heat::sea_around` for the land to use |
| 4 | **What carries heat**: currents in the sea, winds in the air | the winds; the shape of the oceans | currents built here, read from `weather.rs`; winds carrying the sea's mildness inland: not built |
| 5 | **The air itself**: how much heat it holds in, how much sun it lets through | its gases; ash and dust after an eruption or a fall | not built. Planetary gives where, when and how much; astronomical what it does to light. Here it would be one number added to the whole world for a time, and a second that dims the sunshine of 1 |

## The sea's part, as built

- **Sunshine** by latitude and time of year, by the exact formula. An upright axis gives no seasons and a pole with almost no sun; a strong tilt gives a pole more sun on a midsummer day than the equator.
- **The sea is slow.** It makes about a seventh of the swing the sunshine alone would give, and is warmest about two months after midsummer.
- **Currents from the world's own winds.** Where the steady wind grows more westerly towards the pole, the water between is turned so that warm water runs up the west side of an ocean and cold water down the east; where the wind grows more easterly, the other way round. Which side of its ocean a place is on is found by looking for land to the east and west.
- **Never colder than freezing**; there it is ice.

What comes out, for a world with Earth's tilt and day, in mid ocean:

| Latitude | Coldest and warmest month |
|---|---|
| 0 | 27.7 to 28.3 |
| 30 | 18.1 to 22.9 |
| 45 | 9.1 to 15.9 |
| 60 | -0.7 to 7.4 |
| 80 | frozen, to 0.3 |

At 25 degrees: 22.6 on the west side of an ocean, 20.9 in the middle, 18.3 on the east side. At 58 degrees it is the reverse, the east side the warmer by about four degrees: why one coast at that latitude has harbours open all winter and the facing one has ice. **A world that spins four times as fast has six belts of wind instead of three, and its rings come out twice as many and turned the other way at 30 degrees, with nothing changed here.**

These are near Earth's sea, by general knowledge; they were not checked against measured tables.

## Finding the shores, and what used to fool it

The first version judged which side of an ocean a place lay on from three looks east and three west. A lone island counted as a coast, and a narrow sea got a current as if it were an ocean. The owner: "figure out the stuff about 'fooling it'". Now (`heat::shores`, `heat::side`):

- **It walks along the latitude** to the nearest shore each way, in steps of 120 km, up to 7,000 km or half way round.
- **Only a wall counts as a shore.** Land that is also there 200 km to the north or south, or a step further on. A lone island, or a chain of small ones, is walked past: water goes round it.
- **A ring needs room.** In a sea under about 800 km wide there is no current; it is whole from 4,000 km.
- **The two sides are not alike.** The turning of the planet presses every ring against the west shore of its ocean. So the warm current there is a narrow jet, a few hundred kilometres wide, and the cold return on the east side spreads over a thousand and more. (Known of Earth's oceans; general knowledge, not looked up.)

Tested: an island 150 km across and a chain of islets give nothing; the same spot with a real shore gives a current; a sea 600 km wide gives none; across an ocean the warm side is one step wide and the cold side several; and from one place to the next there is no seam. On the engine's own planet, of 2,190 places at sea 128 lie by a warm shore and 469 by a cold one, and an answer takes 0.06 thousandths of a second.

Still weak: it looks only along the latitude, so a shore that runs east to west is not seen as one; and a sea almost shut in by land (as the Mediterranean) is judged by its width alone.

## Hot ages and ice ages

The owner: "do implement cold and warm years/periods. ice ages, hot ages"; "do some science on when those would likely occur"; "take into account geological changes as well". Built as `heat::Ages` and `heat::Pull`. Any moment of the world's history can be asked for.

### What is known of when they come

| Finding | Source |
|---|---|
| A world is in one of two states for millions of years at a time: with no ice anywhere, or with ice sheets. Earth has been without ice for about 85% of its history, and has had five cold ages | Greenhouse and icehouse Earth |
| The comings and goings of ice **within** a cold age are another thing, and last under a million years each | the same |
| What sets the state: how much heat-holding gas the air has, above all; the path round the sun; the sun's slow brightening; where the lands lie | the same |
| The gas is put in by volcanoes and taken out by the weathering of rock, which buries it as lime; fresh rock in new mountains weathers fastest; plants draw it down too | Science Advances 2024 (Phanerozoic icehouses); Eos |
| Land plants spreading drove the gas down sharply and brought on the great cold age of the coal forests | Pre-Cenozoic ice ages |
| That cold age also had mountains rising as the lands gathered into one, and that land lay over the pole | Earth climate history (Columbia) |
| The hot age of the great reptiles: more volcanoes, more gas, no ice at the poles, 10 to 15 degrees warmer than now | the same |
| The beats within a cold age come from the sky: the stretch of the path, about 100 and 400 thousand years; the nodding of the axis, about 41; its wobble, about 19 and 23 | lecture notes on ice-age cycles |
| What counts is summer sunshine at high latitude, where the land is: a cool summer leaves last winter's snow lying | Milankovitch cycles; NASA |
| An ice sheet needs on the order of a hundred thousand years to build | Caballero and Lynch |
| A cold age begins with ice ages every 41 thousand years and, as the sheets grow great, goes over to one every 100, deeper and lopsided: slow to build, quick to end | Climate of the Past 2024; Pleistocene deglaciations (2015) |

### How it is built

- **The long age** wanders over some hundred and fifty million years by several degrees. This wander stands in for the gas in the air until the ground gives us its volcanoes and weathering. It is the one part that is chance and not cause.
- **Land at the poles** leans the whole history cold: ice sheets stand on land. Read from the planet as it is (`polar_land`). With seas at both poles ice sheets stand in 253 of 4,540 million years; with land at both, in 2,202; a world like Earth, in about 900, a fifth of its time.
- **What happens to the world pulls its warmth** (`Pull`), each with its own size, onset and fading: plants taking the land (4 degrees colder, coming on over 30 million years); mountains rising; a flood of lava (a dark winter of some years, then warmth for a million and more); a fall from the sky (a dark winter). `pulls_of` reads these from the history the world already has written: its flood of lava, its two falls, and the day plants came ashore.
- **The sun**: a third fainter when the world was young (from the astronomical line's sun). Alone that is 25 degrees colder; with a young world's thicker air making up four fifths, 5.
- **Within a cold age, ice ages**: at first with the nodding of the axis and mild; once the sheets are great, with the long beat, 5 degrees down, building for nine tenths of it and gone in one. In a hot age the same beats are ripples of a degree.
- **The poles change two and a half times as much as the equator.** At the depth of an ice age the sea stands up to 130 m lower, and winter ice reaches 43 degrees of latitude where in a hot age there is none at all.

### What is still chance, and should become cause

| Today | Should come from |
|---|---|
| The long wander | Volcanoes putting gas in, rock and life taking it out: the ground and both labs |
| Land at the poles as it is now, for all of history | The lands' drift through time, when the ground has it |
| Mountains rising: a pull no one hands in yet | Where and when lands met |
| The length of the beats: Earth's, as settings | The world's own path, tilt and moons: the astronomical line |
| No sea gates opening or shutting | The lands' drift |

## What reads it now (24 December, later)

Until today the sea's temperature stood beside the world and nothing used it. Now:

- **The sea floor and all that lives on it read the sea's own warmth.** For each planet a table is worked out once: 192 points round by 96 from pole to pole, the year's mean at the surface, from the sunshine of the latitude and the currents along the shores. It takes 0.6 seconds on two cores and is kept. Which biome lies on the floor, which kinds stand on it and what swims above all ask this table; before, they asked the air.
- **The drawing reads the same table,** as a small picture that the sea's own shader looks up by direction. The table is kept in steps of a 255th of its range (0.13 degrees) so that the picture and the table say exactly the same and bodies stand on the ground that is drawn for them.
- **The land is untouched.** The warmth that the ground carries for the land's biomes is still the air's. The first attempt changed that number for points under water; it was taken back, because a triangle of ground that straddles the shore would have blended the sea's warmth into the land's biome at the waterline, more so from far away.
- **The sea lab follows the world's ages** (below).

How much of the sea floor each biome covers hardly moved (in a hundred parts of the floor: coral reef 2.0 to 2.2, kelp forest 0.3 to 0.5, sponge garden 4.3 to 4.6, polar garden 1.5 to 0.8, the rest within two tenths). The reef and kelp viewpoints were looked at again and are right: 27 degrees over the reef, 13 in the kelp.

**Still not read by anything:** the seasons (the table holds the year's mean; `surface` gives any day of the year but nothing asks it yet), and the ages in the world itself (they run in the sea lab only). The sea ice that is drawn from above is still the sky's own rule and does not yet follow this table.

### The ages in the sea lab

The lab's strip had a climate of its own: a slow wave of a degree and a half, and an "ice age" that fell from the dice. Now it has the world's (`Ages`, by the lab's seed):

- Every step asks the ages for the warmth and the sea level of its time. A step is a hundred thousand years, as long as one ice age, so it takes the mean of eight moments within the step. Otherwise every step would catch the ice at the same point of its beat.
- The cold shore of the strip changes more than the warm one, as the poles do.
- Where the surface freezes, ice with snow on it lets a tenth of the light through.
- When the sea falls, the shelf narrows. The strip is measured from the shore as it stands, so nothing falls dry; there is less room in the shallows, down to a fifth when the sea has fallen 130 m to the shelf's edge. The first attempt let the shelf fall dry site by site. In a cold age that lasted 250 million years it killed every animal of the shallows again and again, which is not what the record shows: shallow life followed the shore down. It was replaced.
- Ice ages and hot seas no longer fall from the dice. Impacts and dead water still do. The two buttons in the lab's window still push the warmth by hand.

### More that the sea lab reads since (24 December, evening)

- **The world as settings** (`World`): how hard it pulls, the tilt of its axis, how bright its sun is and how deep that sun's light goes into water, and how old the world was when the lab begins. Earth's are the usual ones; the lab's window has sliders for the rest.
- **The sun through time**, from the astronomical line's `heavens::sun`: fainter at the start, brighter as the lab runs.
- **Light by latitude.** The strip runs from the equator to 55 degrees; its far sites get less sunshine through a year, by `sea::heat::sunshine_of_year`.
- **The swing of the year.** Each site's water swings by what `sea::heat::surface` gives for its latitude on a world of nothing but sea. A kind bears so many degrees about the warmth it is at home in, meets both ends of the swing, and pays for bearing more. So kinds of the far sites become tolerant and kinds of the equator narrow, without a rule that says so.
- **Breath.** Warm water holds less air and a warm body needs more, so thick bodies smother in warm water first. This is the best-supported cause of the giants of polar seas (`docs/research/movement-and-shore.md`, section 9).
- **Lime** is cheap to lay down in warm water, dear in cold, and dissolves in the deepest.

## Weak points

- The currents shift warmth sideways but do not yet flatten the difference between equator and pole; that is folded into two settings.
- No ice that lasts and cools its surroundings by itself; the poles' greater change stands in for it.
- `sea::warmth`, the beds of the sea floor and every kind in the sea still read the old number. The sea lab's own "ice age" strike is not yet tied to these ages.
- The sea level that falls in an ice age is reckoned but nothing lowers the sea by it.

## Asked of the other lines

- **Planetary (ground):** hand in pulls: every flood of lava and every range of mountains with its time; and in time the lands' drift, so that polar land is asked for a time.
- **Astronomical:** the lengths of the three beats from the world's own orbit; the sun's light at an age is already read.
- **Both labs:** the day plants take the land, from the lab's own outcome, in place of the written history's.

- **Planetary:** let `biome::climate` take warmth from sunshine (1), height (2) and `sea_around` (3) in place of latitude squared. That brings seasons to the land and makes coasts mild. It changes what a world looks like, so it is a new generator version and yours to do or to hand over.
- **Astronomical:** the time of year and the tilt, as the one source for 1; and in time, how the sun's history changes the sunshine over the world's age.
- **Both:** 5, when volcanoes and falls give their gases and ash.
- **All:** agree that warmth is asked with a time of year from now on. Everything that takes "warmth" today takes the year's mean until it is ready for more.

## Sources

- Greenhouse and icehouse Earth. https://en.wikipedia.org/wiki/Greenhouse_and_icehouse_Earth
- Phanerozoic icehouse climates as the result of multiple solid-Earth cooling mechanisms. Science Advances, 2024. https://eprints.soton.ac.uk/498440/2/sciadv.adm9798.pdf ; report: https://eos.org/articles/how-do-you-make-earth-into-an-icehouse
- Pre-Cenozoic ice ages. https://minnstate.pressbooks.pub/environmentalgeology/chapter/pre-ceonozoic-ice-ages
- Earth climate history (lecture notes). https://www.columbia.edu/~vjd1/climate_history.htm
- Ice-age cycles (lecture notes). https://courses.washington.edu/ess431/LECTURES/LECTURE_2018/W09a_IceAge_Cycles.pdf
- Milankovitch cycles. https://www.Wikipedia.org/wiki/Milankovic_cycles ; https://science.nasa.gov/earth/milankovitch-orbital-cycles-and-their-role-in-earths-climate/
- Toward generalized Milankovitch theory. Climate of the Past, 2024. https://cp.copernicus.org/articles/20/151/2024/
- Obliquity and precession as pacemakers of Pleistocene deglaciations. 2015. https://arxiv.org/pdf/1505.02183
- Caballero and Lynch, on time scales of the climate. https://maths.ucd.ie/~plynch/Publications/caballero_lynch_revised.pdf

## The land, the day, the shade and the rock (26 December 2026)

The owner: "is temperature also universal? make sure of it. temperature should matter. rock insulation should matter. temperature can fluctuate and be influenced by wind"; "shade should matter for temperature too"; "sunlight too"; "universal". Built as `crates/worldgen/src/warmth.rs`: whoever wants a temperature asks there, for a place and a moment.

| What | How it is taken | Source |
|---|---|---|
| Heat goes into the ground as a wave | It comes later and smaller with depth: by e at each sqrt(2 x spread / speed). In rock that is 17 cm for a day and some 3 m for a year | [Soil temperatures](https://open.library.okstate.edu/rainorshine/chapter/13-4-sub-surface-soil-temperatures/) |
| What the ground is of | The swing at its face goes down as its inertia goes up: dry sand swings most, water hardly | [Dry lands swing more, 2015](https://ui.adsabs.harvard.edu/abs/2015GeoRL..42.7572A) |
| Wind | Takes warmth off faster, and so evens ground and air out | general knowledge |
| Caves | Deep in, the mean of the year; near the mouth the outside comes in by the draught | [Cave air and rock, 2023](https://www.nature.com/articles/s41598-023-48014-7) |
| Holes that go down | Heavy winter air runs in and stays | [Ice caves, 2022](https://tc.copernicus.org/articles/16/3163/2022/) |
| What it feels like | Air, damp, wind and sun in one number | Steadman, 1994, from general knowledge |

The last day's sunshine on the very spot, with its shade, is split into seven waves, and the exact answer of a deep slab to each is summed. So a stone in the shade of a wall since noon is colder than one just shaded.

**Not done:** the shade of trees; snow on the ground, plants and frost still go by the year's mean; stones split by the day's heat ([Eppes and others](https://www.nature.com/articles/ncomms7712)), which ought to say how many stones lie on a plain.
