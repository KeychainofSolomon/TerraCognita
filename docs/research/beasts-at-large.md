# The beasts at large

Asked for by the owner on 27 December 2026: "release the beasts into the
world. determine the temperatures they enjoy, and the conditions. allow free
travel for them, but instincts which nudge them away from places if the
conditions remain inhospitable for too long (say, they feel uncomfortable for
more than 5 minutes ...)".

## What each likes

The code is the measure: `crates/worldgen/src/beast/range.rs`. Degrees are
those of the moment, with the season and the hour. "Likes" is where it lacks
nothing; "bears" is where it can just live.

| Beast | Likes | Bears | Rain (0 to 1) | Steepest | Live together | Taken from |
|---|---|---|---|---|---|---|
| Burrow leopard | 0 to 25 | -14 to 34 | 0.25 to 0.85 | 30° | 1 | wombat, leopard |
| Croc leaper | 20 to 34 | 7 to 43 | 0.05 to 0.60 | 24° | 2 to 4 | crocodile, kangaroo |
| Cragwing | -2 to 22 | -18 to 33 | 0.20 to 0.90 | 40° | 3 to 6 | nuthatch |
| Rollback | 15 to 32 | 2 to 41 | 0.12 to 0.70 | 26° | 1 to 3 | armadillo |
| Condor (the walking one) | 3 to 28 | -12 to 38 | up to 0.80 | 34° | 2 to 5 | jackdaw |
| Bog horse | 2 to 18 | -7 to 26 | from 0.45 | 16° | 2 to 5 | salamander, cob |
| Silverleap | 8 to 24 | -4 to 33 | from 0.38 | 28° | 2 to 5 | mountain gorilla, wallaby |

What was looked up:

- Wombats cannot keep their warmth in order above 25 degrees and spend most of
  the day in burrows. <https://ielc.libguides.com/sdzg/factsheets/wombats/behavior>
- Crocodiles like a body of 30 to 33 degrees.
  <https://www.iucncsg.org/pages/Temperature-Regulation.html> Young ones take no
  food under 15.6 degrees and cannot move properly under 7.2.
  <https://www.fao.org/3/T0226E/t0226e03.htm>
- The armadillo's spread has stopped at about 50 cm of rain a year in the west
  and at a mean January low of -8 degrees in the north.
  <https://bearworks.missouristate.edu/articles-cnas/127>
- Salamanders like the cold, stay where it is always moist, and fire
  salamanders are out on mild nights. <https://peerj.com/articles/2072>,
  <https://animaldiversity.org/accounts/Salamandra_salamandra>
- Mountain gorillas live where days have about 20 degrees and nights 9, and go
  where it freezes at night. <https://safaribookings.com/mgahinga/climate>,
  <https://animaldiversity.org/accounts/Gorilla_beringei/>

Not looked up: the jackdaw, the nuthatch, the wallaby, the leopard. The exact
ends of every span are a judgement and not a measurement. There is no rule in
degrees for a beast that does not exist.

## How it works

- **Born by the climate.** The land is parted into squares of about 200 m. The
  seed says whether one has a band; the climate over the whole year says of
  what kind. The same world has the same beasts.
- **Free.** Each has a home that it stays about, goes round water and what is
  too steep, and otherwise goes where its nature takes it (`ways.rs`).
- **Ill at ease** is more than half way from what it likes to what it can just
  bear: warmth, rain, steepness. Patience: **300 seconds** of that, and at ease
  it comes back twice as fast. Then it looks round, at 150 m, 400 m, 1 km, 2.5
  km and 6 km, for the nearest place that suits it, and moves its home there
  bit by bit. If nowhere is better it goes anyway and looks again.
- **Far off** it is not alive in all it does. It is reckoned in steps of a
  minute, one or two beasts for each picture, and at most an hour back.

## Weak points

- Seven kinds. People and the lizard people are not beasts. The cliff squatter
  needs a wall it can climb, and the world's cliffs are not told to them yet.
  The horned beast has no bones to move by. The fish and those of the caves
  are not released: see below.
- They see no trees, no rocks and no caves, and may walk through a trunk.
- Where one has gone is forgotten when the program ends.
- Those of two bands meet and hunt each other; nobody is eaten or born.
- Warmth, season and hour come from the world's one temperature (`warmth.rs`)
  since volcanism was joined. A creature is given the open air of the country the
  watcher is in, not the shade or the wind of its own spot.
- Those of the caves need rooms with countries. These are here since volcanism
  was joined; nobody has put the two together yet.
