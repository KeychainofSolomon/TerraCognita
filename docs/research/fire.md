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

## Not built

Fire that burns now (front by the clock, flame, glow, smoke, ash on the wind, embers, light,
beasts that flee); trunks scorched at the foot only; burnt slopes told to erosion; burns on
ground seen from farther than some kilometres.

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
