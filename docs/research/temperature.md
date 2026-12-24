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

## Weak points

- Which side of an ocean a place is on is judged from three looks east and three west. A narrow sea or an island chain will fool it.
- The currents shift warmth sideways but do not yet flatten the difference between equator and pole; that is folded into two settings (the warmest and coldest sea).
- No ice that lasts and cools its surroundings; no warm or cold years.
- `sea::warmth`, the beds of the sea floor and every kind in the sea still read the old number.

## Asked of the other lines

- **Planetary:** let `biome::climate` take warmth from sunshine (1), height (2) and `sea_around` (3) in place of latitude squared. That brings seasons to the land and makes coasts mild. It changes what a world looks like, so it is a new generator version and yours to do or to hand over.
- **Astronomical:** the time of year and the tilt, as the one source for 1; and in time, how the sun's history changes the sunshine over the world's age.
- **Both:** 5, when volcanoes and falls give their gases and ash.
- **All:** agree that warmth is asked with a time of year from now on. Everything that takes "warmth" today takes the year's mean until it is ready for more.
