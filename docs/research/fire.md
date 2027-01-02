# Fire: what is read, and what is taken from it

Asked by the owner on 31 December 2026: "forest fires and blackening should go in", "yes
obviously live fire too", "look into how spread of fire works in other games", "see to it
it's wired into our climate, weather, gravity systems", "slightly tweak far cry's burn time,
look into how long a thing realistically burns for", and of ash: "we already have ash rain
too".

## Three ways it is done

**A grid of cells that wear each other down (Far Cry 2).** The ground carries a grid; a cell
has a number of points; a burning cell takes points from its neighbours until they catch;
each kind of thing is given a time it burns. Its maker says plainly that realism was given
up for play. *Taken:* that each thing burns for its own time. *Not taken:* the grid that is
stepped. It exists only near the player, and this engine works by formula, not by stepping.

**Rules, not scripts (Breath of the Wild).** Three rules: elements change materials,
elements change each other, materials never change each other. Fire lights grass, water
puts fire out, everywhere and without exceptions; burning grass makes air rise. *Taken:*
the sameness. One rule for what burns, asked alike by grass, brush, trees, dead wood and
beasts; rain and water put it out by the same rule; the air over it rises.

**What fire services reckon with (Rothermel 1972, with Anderson 1969 and the timelag
classes).** The speed of a fire's front is a speed for what burns, times one more for the
wind and one more for the slope. From one spark it grows as a long egg: far before the wind
and uphill, a little against them. Slope counts as more wind. Past a threshold a fire on
the floor goes up into the crowns. *Taken:* this is the backbone, since it is a formula.

## How long a thing burns

Flame stays on a piece for a time that grows in a straight line with its thickness
(Anderson 1969); in use, some three minutes to the centimetre (to be checked against the
paper when live fire is built). So:

| what | flames for |
| --- | --- |
| grass, leaves, needles | seconds |
| twigs, brush | a few minutes |
| branches as thick as a wrist | a quarter to half an hour |
| trunks, logs | an hour and more, then glow for hours to days |
| deep leaf mould, peat | no flame; smoulders for days to weeks |
| living trees | foliage and bark scorch as the front passes; the stem mostly stands |

Thick wood must have been dry for long to burn at all: fine stuff follows the air within an
hour or two, logs take weeks (the classes of 1, 10, 100 and 1000 hours). After a shower
grass may burn the same afternoon while logs stay out of it.

So a fire has two parts: a narrow fast front of flame in the fine stuff, and behind it a
wide slow field of glowing logs and stumps under smoke.

## Where grass does not grow (for what carries a fire)

See `biome-variety.md` and the task of the dense ground: under some 250 mm of rain a year
it thins to clumps; above the line of closed turf and under lasting snow there is none;
under a closed canopy the floor is litter, moss and fern. Everywhere else the floor is
closed, and where it is dry it carries fire.

## What it answers to here

- **Climate** (`biome.rs`, `warmth.rs`): whether a country burns at all, and how often.
- **Weather** (`weather.rs`): the wind that drives and stretches it; dry spells that make
  it ready; rain that puts it out; storms with lightning that start it.
- **Gravity** (`gravity.rs`): how long a spark flies before it falls, how hard hot air
  rises, how high smoke stands.
- **Volcanoes** (`volcano.rs`): lava and hot ash start it; its ash is the same ash, in the
  same air, on the same ground, washed off by the same rain.
- **Erosion**: bare burnt slopes wash away faster. Not told yet.

## Built

**Old burns** (`burns.rs`): what a fire left. Whether a square has had one, by its climate;
its rim found once along 32 ways out, far before the wind, farther uphill, stopped by
water unless sparks carry over, by steep rock, by the sea; how hot, by lot and dryness. The
ground black with ash for a tenth of a tree's lifetime; the floor burnt off for a third of
that; trees killed where it was hot, back and young after; dead wood charred
(`deadwood.rs`); the far woods cleared.

**Fire that burns now** (`burns.rs` for where and when; `crates/app/src/fires.rs` and
`crates/render/src/fires.wgsl` for what is seen). A fire begins in its year and runs for
its hours; the share of its reach it has run is asked by the clock.

- *Flames are streams of bodies.* The owner refused, in turn: flames painted on sheets
  ("extremely cheap and 2d"), sheets one behind the other ("literally 2d", "use 3d
  topology"), and bodies that stood and were bent and stretched ("like a bouncing jello").
  What tells a body from a picture of one: faces that differ by where they look, one thing
  before another, things going by each other as one walks. What tells fire from jelly:
  nothing in it stays; all of it is carried up. So a flame is a handful of small bodies of
  flat faces, each with a life: born at the foot small and white-hot, it rises ever
  faster, swells, is drawn out, leant by the wind, carried from side to side by arcs that
  climb the flame, cools to red, is eaten into at the end and is gone; then it is born
  anew. The bodies of one flame are out of step. Sparks are specks with a long life.
  (After patterns the owner gave: a flame that snakes in arcs of a circle, and fire as it
  is made for cartoons, of many small shapes that rise and are eaten away.)
- *A field, not a line.* Each place behind the front burns from when the front came by
  for as long as what stands there lasts (40 s open ground to 440 s closed wood, a few up
  to three times as long), and its flame sinks as it burns down. Sparks light spots up to
  25 m ahead. Gusts go through the field.
- *As tall as what burns gives.* Open ground 0.8 to 3.2 m. Trees carry the rest.
- *Fire climbs a tree, each for itself.* Where a kind's branches begin against how high the
  flames on the ground reach; needle trees crown readily, others seldom. Up the trunk at
  2.5 m a second, the crown in flames for 25 to 75 s, black and bare after; or only
  scorched at the foot, green above.
- *Behind the front* the ground is char and ash at once, with embers as deep as the field
  of flames; low plants burn away in seconds.
- *Light.* Each knot of flames close by is a lamp where it stands, trembling as the torch
  does; the front keeps lamps farther off. By night as an eye used to the dark sees it; by
  day two fifths of that, by eye (by measure it would be a ninth of the sun's beside a
  crown fire and a hundredth beside a grass fire).
- *Smoke goes the volcano's way.* The greatest fire near is told to the drawing as a
  volcano's vent is, so its smoke is the one soft smoke this world has: a column that bows
  before the wind, shades the land, darkens the weather under it and lets ash fall. Ash
  from volcanoes and from fires adds up.

Weak points, and what is not measured or checked, are in the CHANGELOG under the same day.

## Not built

Of fire that burns now: the sun and moon red under smoke (they are dimmed only); more than
one plume at a time (a volcano near by has it before a fire, and of two fires the greater); trees beyond some 40 m with flames of
their own; what starts a fire (lightning, dry spells, lava); rain that puts it out; beasts
that flee; its sound. Besides: burnt slopes told to erosion; burns on ground seen from
farther than some kilometres.

## How often it burns: for the owner to say

As it stands a square of 1.2 km in country that burns has a fire about once in the life of
its trees (`LIFETIME`, 80 years, times how readily its climate burns), and a fire lasts an
hour or so. Within ten kilometres of where one stands that is about three fires in four
years: one will walk for a very long time and not see one. Ways to mend that, which can be
had together:

1. *Seasons.* Keep the count, but let fires fall in the dry weeks of the warm half of the
   year, so that in those weeks the chance is several times as great and in the wet months
   nought. Nearest to what is.
2. *Starters one can see.* Lightning from a dry storm over dry country, lava and hot ash
   from a volcano, a long dry spell: when one of these is there, a fire begins there then.
   Fires are then told by the weather and the volcanoes, and one can go and look.
3. *Longer fires.* A great fire burns for days, not an hour: slower fronts at night and in
   damp air, flaring by day. More of the year has a fire somewhere.
4. *More of them.* Shorten `LIFETIME` for grassland (real grass burns every few years,
   woods every few decades to centuries): open country would burn ten times as often.

The fourth is also the truest to the world; the second makes fire a thing that happens for
a reason. Not built: any of them.

## Fire that burns now: the plan as it was (see Built for what came of it)

**One system with the old burns.** A burn is an event with a time. Time is cut into
seasons of fire; in each, a square has a fire or not, by its lot, its climate, and how dry
that season is there (`heavens::season_warmth`, the rain of the place). Over the lifetime
of a tree that gives as many as `burns.rs` has now. What `burn_in` gives for a square is
then its latest event before the clock: an old burn is a fire that is over, and how long
ago is read off the clock and no longer a lot. A fire that is burning is the same thing,
caught in the hours that it lasts.

**The front, by the clock.** The rim is found as now (32 ways out, wind, slope, water,
rock). While it burns the front stands at a share of the rim: the time since it began over
the time it takes, which is the farthest reach over the speed of what burns (grass fast,
wood slow, faster with wind; Rothermel). Nothing is stepped: any moment can be asked.
Behind the front lies a narrow belt of flame, as deep as the speed times the seconds that
fine stuff flames (Anderson: by thickness), and behind that a wide field where logs and
stumps glow for hours.

**What starts it.** A dry season by itself; a stroke of lightning in a thunderstorm of the
weather; lava and hot ash (`volcano.rs`). **What stops it.** Water, rock, the sea, old
burns with nothing left to burn; rain of the weather slows it and, if it stays, ends it.

**What is drawn.**
- The ground behind the front black, as now, with specks that glow in the field of embers.
- Flames along the front near the eye: flat tongues with hard edges, of few triangles, in
  three colours, set by formula along the front each frame, no more than some hundreds.
  Low in grass, as high as the trees where it is in the crowns. Trunks, beasts and people
  before them are black shapes.
- Plants where the front has passed: low ones gone, trees dark, by the same rule as for an
  old burn, asked with the clock.
- Smoke: a column by the code that volcanoes' plumes have, fed by how much burns; it leans
  with the wind and stands as high as the heat and the pull of the world let it.
- Ash: the fire is one more source of the ash that volcanoes make (`volcano::ash_with`,
  `lingers.rs`): in the air downwind, on the ground as a film, gone with rain. Sparks that
  land in what is dry start fires ahead of the front.

**Light** (to be shown to the owner first, each with a picture before and after):
1. Flames light what is near them, by the lamps that glowing fungi have already
   (`lamps_of`): warm, flickering, reaching as far as the flame is high. No new kind of
   light.
2. Under the smoke the sun is dimmer and redder, by the shade that a volcano's plume
   throws already.
3. At night the underside of the smoke glows over the fire, as a plume does over lava.
Nothing else of the light is touched: not the sky, not the eye's adapting, not the mist.

**Who answers.** Beasts within reach of heat or smoke are ill at ease and move on, by the
rule they have. The wind in grass, the weather, the erosion account (bare burnt slopes) and
the check that all systems tell one story (`congruence.rs`) are told.

**Cost.** Nothing where no fire is in view. For those in view (four at most are told to
the shaders): one formula each a frame, and the flames near the eye.

## Sources

- Jean-François Lévesque, "Far Cry: How the Fire Burns and Spreads" (2012), and the
  interview "How Far Cry 2's Fire Fuels, Spreads" (Gamasutra, 2008).
- Takuhiro Dohta and others, "Change and Constant: Breaking Conventions with The Legend of
  Zelda: Breath of the Wild" (GDC 2017), as reported.
- R. C. Rothermel, "A mathematical model for predicting fire spread in wildland fuels",
  USDA Forest Service Research Paper INT-115 (1972).
- H. E. Anderson, "Heat transfer and fire spread", USDA Forest Service Research Paper
  INT-69 (1969).
- M. A. Finney, "FARSITE: Fire Area Simulator", USDA Forest Service RMRS-RP-4 (1998).
- Oregon State University Extension, "Prescribed Fire Basics: Fuels" (EM 9386) and "Fire
  behavior" (EM 9341).

## Rain on a fire

Read for the owner's questions ("compare temperature vs volume of rain and look up how it works irl"):

- Dead fuel burns up to about 25 to 30 percent of its weight in water; fine fuel takes water up within minutes, a litter bed answers in about two days, 6-inch logs in about 36 days, and large logs may need a season of heavy rain (NWCG, Fire Weather, ch. 11).
- One rain does not wet large wood; several over time do (Mohr and Waldrop 2013).
- A little rain puts out parts of a fire and leaves others; what ends big forest fires is steady rain counted in inches (an Australian fire scientist in the press, 2020).
- Water boiled off takes about 2.6 MJ a kilogram: 1 mm of rain an hour is 0.72 kW to the square metre. Reckoned here, not read.

What is built from it is in `fires.rs` (`boils_off`, `rains_on`, `quenches`).

## A free fire effect for games, taken apart (given by the owner, 1 January)

"Stylized Flame FX" (free, CC0, for the Godot engine), read whole: three shaders, one scene, three scripts. How it is made:

- The flame's shape is one pattern of unevenness that lies in the world and streams upward at 1 m/s: cells, dark in their middles and bright on the ridges between, bent out of shape. It is not in the pieces.
- The pieces are 32 flat round patches that face the eye, rise ever faster (4 m/s²) and live 1 second. Each is only a soft round window: what is seen is the world's pattern times the window. All windows show the same pattern, so neighbours fit and are one fire. The author's note: the number of pieces hardly changes the look.
- The product is cut at a threshold with a narrow soft band (edge at 0.2, nine tenths hard): ragged, crisp edges that crawl upward; neither squares nor blur.
- Age gives colour and thinning: young, warm yellow (1, 0.72, 0.29) and solid in its middle (the window to the 4th power, times its fullness to the 8th); old, dark crimson (0.69, 0, 0.18), dimmed to black, its window shrunk so that the pattern eats it to wisps. Full within a twentieth of its life, full until 0.43, gone at 1.
- One more patch at the foot with a stronger window: a steady core. A warm lamp. A third shader lays the same streaming pattern round any object, most on faces that look down: a thing alight. One number shrinks all windows at once: the fire dies down or flares.
- Modular: torch, campfire, wall, burning thing are the same with other windows. Size, height, speed, density, colours, hardness of edge, wobble: one number each.

What it teaches against all that was built here before: no flame has a shape or a motion of its own. Mock-up of the make, done over: `tools/flame-bench/puffs.py`.

## What lights a fire (2 January)

The owner: "fires should be determined by a combination of factors; always, if in contact with a source of intense heat. sometimes, from lightning storms. look into other ones".

Read:
- Where nobody lives, fires are lit by lightning, by volcanoes, by sparks from falling rock and by things that heat themselves; also named: seams of coal that burn under the ground (thousands in the world, some for centuries) and, most seldom, what falls from the sky.
- Lightning by far the most. Of the strokes that reach the ground about one in a thousand leaves a fire that flames (Catalonia). It lights most when little rain falls with it: such "dry" lightning was counted as under 2.5 mm in a day, and a study of 4,600 fires in the American West found fires lit under as much as 7.7 mm. Some 15 in a hundred of them are holdovers: the struck place smoulders a day or two, sometimes a week or more, before it flames.
- Falling rock: dry grass and brush under the fall, every time; a tiny share of all fires.

Built (`burns.rs`: `Cause`, `starts`): the heat of a volcano always (whatever can burn within reach of one that erupts, wet country too); lightning by how ready the country is and how thundery its climate; falling rock under steep dry ground, a burning seam under one square in 2,500, and self-heating in great warmth, all seldom.
Not built: what falls from the sky; lava that runs far from its mountain lighting what it touches along its way (the reach is the mountain and what is thrown beyond it); a live stroke of the weather lighting a fire, and its smouldering first.

## Lightning that lights a fire while one watches: second look, against what was read

Read on 2 January (studies of fires in the western United States matched
to the strokes that lit them, 2015 to 2020 and 2020 to 22; Canadian and
Siberian work on fires that hold over):

- Nearly nine in ten of the strokes that lit a fire were strokes to
  ground. Here only strokes to ground light one.
- Fires are lit with little rain, not with none: the middle fire had some
  3 mm of rain on its day; those that held over had 3 to 8 mm. Here a
  stroke lights one in three in the readiest dry country and one in
  fifteen in soaking rain: the same way round, and never nought under
  rain. Not the same measure (here by how hard it rains at that moment,
  there by the day's sum).
- About 15 in 100 of such fires hold over: they smoulder, mostly for two
  to five days, in Siberia mostly one to two and at the most eight, before
  they flame. Here one in seven (14 in 100) smoulders long, which fits;
  and since the owner's word of 2 January for as long: a day to eight,
  mostly one to two.
- How many strokes light a fire differs much by country and cover, and is
  small everywhere. Here it is far more (see the code's own words): fire
  is to be met.

What the second look changed: nothing in the numbers. What it found
elsewhere tonight is in CHANGELOG.md: the fire lit this way left no black
ground (mended: the world is told of it), and a fire put out by rain took
its whole shape later (mended: the world is told where it stopped).

## How a fire lit in a thunderstorm outlives the storm

Read on 2 January (the study of 2015 to 2020 in the western United
States; a forest service's page on fires in the ground):

- Most of them are lit with little rain on them, not none: those found
  soon had some 2 to 5 mm on their day, those that held over 3 to 8 mm.
  A storm's rain falls in a narrow shaft, and strokes come to ground
  beside it as well as in it.
- What is lit is often not the grass but the layer of rotting needles
  and leaves under the litter, at the foot of a struck tree. Packed
  tight and short of air it does not flame; it glows, and creeps on
  without flame for days, even weeks, under cover from the rain.
- When the litter above has dried and the wind is up, the glowing ground
  lights it, and only then is there a fire to see.

Here: a stroke lights less under rain but never nothing; one in seven of
the fires holds over for a day to eight; while it does, a thread of
smoke stands over it. It holds over under trees (nearly half in closed
forest) and hardly in open grass (the owner's word of 2 January). Rain
in those days puts it out in the open, and hardly under a canopy.

