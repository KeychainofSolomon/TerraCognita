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

- *Flames are bodies.* The owner refused flames painted on sheets twice ("extremely cheap
  and 2d", "literally 2d", "use 3d topology"). What tells a body from a picture of one:
  faces that differ by where they look, one thing standing before another, things going by
  each other as one walks. Each tongue is a solid of flat faces at a place of its own. No
  two are alike: four to six sides, drawn out one way, a tip off to a side, a second tongue
  out of the flank; every corner moves apart from the rest, so the shape boils.
- *A field, not a line.* Each place behind the front burns from when the front came by
  for as long as what stands there lasts (40 s open ground to 440 s closed wood, a few up
  to three times as long), and its flame sinks as it burns down. Sparks light spots up to
  25 m ahead. Gusts go through the field.
- *As tall as what burns gives.* Open ground 0.8 to 3.2 m; where trees stand close a fire
  as hot as kills them climbs into the crowns, up to 15 m more.
- *Behind the front* the ground is char and ash at once, with embers close behind the
  flames; low plants are gone, tall ones charred.
- *Light.* Lamps along the front, trembling as the torch does. By night as an eye used to
  the dark sees it; by day by measure, about a ninth of the sun's beside a crown fire and a
  hundredth beside a grass fire.

Weak points, and what is not measured or checked, are in the CHANGELOG under the same day.

## Not built

Of fire that burns now: smoke, and the sun and moon red under it; ash on the wind; plants
that burn down (they are gone at once); embers as deep as the field of flames; far woods
charred while it burns; what starts a fire (lightning, dry spells, lava); rain that puts it
out; beasts that flee. Besides: trunks scorched at the foot only; burnt slopes told to
erosion; burns on ground seen from farther than some kilometres.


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
